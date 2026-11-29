param(
    [Parameter(Mandatory)][string]$BuildDirectory,
    [Parameter(Mandatory)][string]$InputsDirectory,
    [Parameter(Mandatory)][string]$Solver,
    [Parameter(Mandatory)][string]$EvidenceDirectory,
    [switch]$SharedUninit,
    [switch]$CpuDispatch,
    [switch]$SlicePointer,
    [switch]$RawByteCopy
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$BuildDirectory = (Resolve-Path -LiteralPath $BuildDirectory).Path
$InputsDirectory = (Resolve-Path -LiteralPath $InputsDirectory).Path
$Solver = (Resolve-Path -LiteralPath $Solver).Path
$EvidenceDirectory = [IO.Path]::GetFullPath($EvidenceDirectory)
if (Test-Path -LiteralPath $EvidenceDirectory) { throw 'Refusing to overwrite pointer evidence' }
New-Item -ItemType Directory -Path $EvidenceDirectory | Out-Null
Copy-Item -LiteralPath $PSCommandPath -Destination $EvidenceDirectory
$runnerHash = (Get-FileHash -LiteralPath (Join-Path $EvidenceDirectory 'check-pointer-cursor.ps1')).Hash
$env:RUSTUP_TOOLCHAIN = '1.100.0-x86_64-pc-windows-msvc'
$env:VERUS_Z3_PATH = $Solver
$verifier = Join-Path $BuildDirectory 'release\verus.exe'
$cases = [ordered]@{
    wrapping_add_preserves_address_and_provenance = $null
    wrapping_add_wrong_scale = 'assertion failed'
    wrapping_add_does_not_change_provenance = 'assertion failed'
    wrapping_add_does_not_grant_access = 'precondition not satisfied'
}
$suite = 'raw_ptrs'
$positiveCount = 5
if ($SharedUninit) {
    $suite = 'raw_slices'
    $positiveCount = 2
    $cases = [ordered]@{
        shared_uninit_state_and_copy = $null
        shared_uninit_invalid_borrows = 'precondition not satisfied'
        shared_uninit_prevents_mutation = 'cannot borrow'
        shared_uninit_prevents_reclaim = 'cannot move out'
        shared_uninit_cannot_escape = 'cannot return value referencing'
    }
}
if ($CpuDispatch) {
    if ($SharedUninit) { throw 'Select only one candidate API suite' }
    $suite = 'arch'
    $positiveCount = 1
    $cases = [ordered]@{
        detected_width_selection = $null
        detection_does_not_assert_avx2 = 'assertion failed'
        detection_does_not_deny_avx2 = 'assertion failed'
        detection_does_not_assert_repeatability = 'assertion failed'
    }
}
if ($SlicePointer) {
    if ($SharedUninit -or $CpuDispatch) { throw 'Select only one candidate API suite' }
    $suite = 'slice_pointers'
    $positiveCount = 2
    $cases = [ordered]@{
        slice_mut_pointer_shape = $null
        slice_mut_pointer_not_null = 'assertion failed'
        slice_mut_pointer_no_fixed_address = 'assertion failed'
        slice_mut_pointer_no_nonempty_permission = 'precondition not satisfied'
    }
}
if ($RawByteCopy) {
    if ($SharedUninit -or $CpuDispatch -or $SlicePointer) {
        throw 'Select only one candidate API suite'
    }
    $suite = 'raw_slices'
    $positiveCount = 2
    $cases = [ordered]@{
        byte_copy_subrange_and_empty_frame = $null
        byte_copy_invalid_access = 'precondition not satisfied'
        byte_copy_rejects_live_destination_borrow = 'cannot borrow'
    }
}
$results = foreach ($target in @('x86_64-pc-windows-msvc', 'i686-pc-windows-msvc')) {
    $env:VERUS_ROOT = if ($target -eq 'i686-pc-windows-msvc') {
        Join-Path $BuildDirectory "$target\release"
    } else { Join-Path $BuildDirectory 'release' }
    $tools = @($verifier, (Join-Path $BuildDirectory 'release\rust_verify.exe'), $Solver)
    foreach ($name in @('vstd.vir', 'libvstd.rlib', 'libverus_builtin.rlib',
        'verus_builtin_macros.dll', 'verus_state_machines_macros.dll')) {
        $tools += Join-Path $env:VERUS_ROOT $name
    }
    $hashes = @($tools | ForEach-Object {
        [ordered]@{ path = $_; sha256 = (Get-FileHash -LiteralPath $_).Hash }
    })
    foreach ($case in $cases.GetEnumerator()) {
        $input = @(Get-ChildItem -LiteralPath $InputsDirectory -Directory -Filter "$suite-*-$($case.Key)")
        if ($input.Count -ne 1) { throw "Expected one retained test: $($case.Key)" }
        $directory = Join-Path $EvidenceDirectory "$target-$($case.Key)"
        New-Item -ItemType Directory -Path $directory | Out-Null
        $source = Join-Path $directory 'test.rs'
        Copy-Item -LiteralPath (Join-Path $input[0].FullName 'test.rs') -Destination $source
        $sourceHash = (Get-FileHash -LiteralPath $source).Hash
        $stdout = Join-Path $directory 'stdout.log'
        $stderr = Join-Path $directory 'stderr.log'
        $arguments = @($source, '--edition=2021', '--crate-type', 'lib', '--target', $target,
            '--no-cheating', '--output-json', '--rlimit', '40', '--num-threads', '2')
        & $verifier @arguments 1> $stdout 2> $stderr
        $code = $LASTEXITCODE
        $diagnostic = [IO.File]::ReadAllText($stderr)
        $borrow = ($SharedUninit -or $RawByteCopy) -and $case.Value -in @(
            'cannot borrow', 'cannot move out', 'cannot return value referencing')
        $result = $null
        if ($borrow) {
            if ($code -eq 0 -or $diagnostic -notmatch 'error\[E\d+\]' -or
                -not $diagnostic.Contains($case.Value) -or
                $diagnostic -match 'resource limit|not supported') {
                throw "Expected borrow rejection missing: $($case.Key)"
            }
            $outcome = 'borrow-rejection'
        } else {
            $result = (Get-Content -LiteralPath $stdout -Raw | ConvertFrom-Json).'verification-results'
            if (-not $result.'is-verifying-entire-crate' -or $result.'encountered-vir-error' -or
                $diagnostic -match 'error\[E\d+\]|resource limit|not supported') {
                throw "Not a semantic pointer result: $($case.Key)"
            }
            $expectedErrors = if ($RawByteCopy) { 6 } elseif ($SharedUninit) { 4 } else { 1 }
            if ($null -eq $case.Value) {
                if ($code -ne 0 -or $result.errors -ne 0 -or $result.verified -lt $positiveCount) {
                    throw 'Positive pointer regression failed'
                }
                $outcome = 'verified'
            } else {
                if ($code -eq 0 -or $result.errors -ne $expectedErrors -or -not $diagnostic.Contains($case.Value)) {
                    throw "Expected pointer rejection missing: $($case.Key)"
                }
                if ($RawByteCopy -and (
                    [regex]::Matches($diagnostic, 'error: precondition not satisfied').Count -ne 5 -or
                    [regex]::Matches($diagnostic, 'error: assertion failed').Count -ne 1)) {
                    throw 'Raw byte copy must reject five invalid accesses and one wrong value'
                }
                $outcome = 'semantic-rejection'
            }
        }
        if ((Get-FileHash -LiteralPath $source).Hash -ne $sourceHash) {
            throw 'Pointer test source changed'
        }
        foreach ($tool in $hashes) {
            if ((Get-FileHash -LiteralPath $tool.path).Hash -ne $tool.sha256) {
                throw "Pointer tool changed: $($tool.path)"
            }
        }
        if ((Get-FileHash -LiteralPath $PSCommandPath).Hash -ne $runnerHash) {
            throw 'Pointer/slice regression runner changed during verification'
        }
        [ordered]@{
            target = $target; name = $case.Key; arguments = $arguments
            exit = $code; verified = $result.verified; errors = $result.errors; outcome = $outcome
            expected_diagnostic = $case.Value; source_sha256 = $sourceHash; tool_files = $hashes
            stdout_sha256 = (Get-FileHash -LiteralPath $stdout).Hash
            stderr_sha256 = (Get-FileHash -LiteralPath $stderr).Hash
        }
    }
}
[ordered]@{
    scope = 'Both-width regressions for proposed trusted contracts; not soundness or ISA review'
    runner_sha256 = $runnerHash
    cases = @($results)
} | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath (Join-Path $EvidenceDirectory 'results.json')
$results | ForEach-Object { "$($_.target) $($_.name): $($_.verified)/$($_.errors)" }
exit 0
