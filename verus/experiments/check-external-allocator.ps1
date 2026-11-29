param(
    [Parameter(Mandatory)][string]$CandidatePin,
    [Parameter(Mandatory)][string]$Solver,
    [Parameter(Mandatory)][string]$EvidenceDirectory,
    [string]$VerusRoot = 'Q:\src\verus',
    [switch]$Focused,
    [string]$Module = 'contracts',
    [string]$Function
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$repo = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
$CandidatePin = (Resolve-Path $CandidatePin).Path
$pin = Get-Content $CandidatePin -Raw | ConvertFrom-Json
if ($pin.focused -or $pin.consumer_only -or $pin.verifier_exit -ne 0 -or
    $pin.runtime_exit -ne 0 -or $pin.candidate_sources.Count -ne 16) {
    throw 'Require a successful unrestricted sixteen-file candidate pin'
}
$EvidenceDirectory = [IO.Path]::GetFullPath($EvidenceDirectory)
if (Test-Path $EvidenceDirectory) { throw 'Refusing to overwrite evidence' }
$bin = Join-Path $pin.build_directory 'release'
$env:PATH = "$bin;$env:PATH"
$env:VERUS_ROOT = if ($pin.target -eq 'i686-pc-windows-msvc') {
    Join-Path $pin.build_directory "$($pin.target)\release"
} else { $bin }
$env:RUSTUP_TOOLCHAIN = '1.100.0-x86_64-pc-windows-msvc'
$env:VERUS_Z3_PATH = (Resolve-Path $Solver).Path
$sourcePaths = @(
    'zlib-rs\src\inflate\allocation_layout.rs',
    'zlib-rs\src\inflate\allocation_partition.rs',
    'verus\experiments\external-allocator\lib.rs',
    'verus\experiments\external-allocator\contracts.rs',
    'verus\experiments\external-allocator\cases.rs',
    'verus\experiments\external-allocator\Cargo.toml',
    'verus\experiments\external-allocator\Cargo.lock'
)
$inputs = @($sourcePaths | ForEach-Object {
    [ordered]@{ path = $_; sha256 = (Get-FileHash (Join-Path $repo $_)).Hash }
})
$pinHash = (Get-FileHash $CandidatePin).Hash
$runnerHash = (Get-FileHash $PSCommandPath).Hash
function Confirm-Inputs {
    if ((Get-FileHash $CandidatePin).Hash -ne $pinHash -or
        (Get-FileHash $PSCommandPath).Hash -ne $runnerHash) { throw 'Pin or runner changed' }
    $revision = (& git -C $VerusRoot rev-parse HEAD | Out-String).Trim()
    if ($LASTEXITCODE -ne 0 -or $revision -ne $pin.verus_base_revision) { throw 'Verus base changed' }
    if ((Get-FileHash $env:VERUS_Z3_PATH).Hash -ne $pin.solver_sha256) { throw 'Solver changed' }
    foreach ($entry in $pin.tool_files) {
        if ((Get-FileHash $entry.path).Hash -ne $entry.sha256) { throw "Tool changed: $($entry.path)" }
    }
    foreach ($entry in $pin.candidate_sources) {
        if ((Get-FileHash (Join-Path $VerusRoot $entry.path)).Hash -ne $entry.sha256) {
            throw "Candidate source changed: $($entry.path)"
        }
    }
    foreach ($entry in $inputs) {
        if ((Get-FileHash (Join-Path $repo $entry.path)).Hash -ne $entry.sha256) {
            throw "Contract input changed: $($entry.path)"
        }
    }
}
Confirm-Inputs
New-Item -ItemType Directory -Path $EvidenceDirectory | Out-Null
Copy-Item $PSCommandPath $EvidenceDirectory
$cases = @(
    @{ name = 'baseline'; outcome = 'verified' },
    @{ name = 'equivalent-positive-size'; outcome = 'verified'; file = 'contracts.rs'
        from = '&& 0 < size <= isize::MAX'; to = '&& size > 0 && size <= isize::MAX' },
    @{ name = 'missing-call-premise'; outcome = 'semantic-rejection'; file = 'contracts.rs'
        from = 'call_requires(allocate, (size,))'; to = 'true'
        diagnostic = 'Call to non-static function fails to satisfy' },
    @{ name = 'missing-result-resource'; outcome = 'semantic-rejection'; file = 'contracts.rs'
        from = '==> output.is_some() ==> output.unwrap().valid(owner, size)'
        to = '==> output.is_some() ==> true'; diagnostic = 'postcondition not satisfied' },
    @{ name = 'wrong-allocator'; outcome = 'semantic-rejection'; file = 'cases.rs'
        from = 'prefix_allocate, prefix_free, Ghost((1, 7)), &layout, value)'
        to = 'prefix_allocate, prefix_free, Ghost((2, 7)), &layout, value)'
        diagnostic = 'precondition not satisfied' },
    @{ name = 'wrong-opaque-context'; outcome = 'semantic-rejection'; file = 'cases.rs'
        from = 'prefix_allocate, prefix_free, Ghost((1, 7)), &layout, value)'
        to = 'prefix_allocate, prefix_free, Ghost((1, 8)), &layout, value)'
        diagnostic = 'precondition not satisfied' },
    @{ name = 'wrong-free-base'; outcome = 'semantic-rejection'; file = 'cases.rs'
        from = 'deallocate(block.base, block.size + 64, 1, Tracked(raw), Tracked(ticket.dealloc));'
        to = 'deallocate(block.ptr, block.size + 64, 1, Tracked(raw), Tracked(ticket.dealloc));'
        diagnostic = 'precondition not satisfied' },
    @{ name = 'missing-retained-prefix'; outcome = 'semantic-rejection'; file = 'cases.rs'
        from = 'ticket.prefix.join(block.raw.get())'; to = 'block.raw.get()'
        diagnostic = 'assertion failed' },
    @{ name = 'wrong-returned-extent'; outcome = 'semantic-rejection'; file = 'cases.rs'
        from = 'Some(Block { ptr, base: ptr, size, raw, release: Tracked(ticket) })'
        to = 'Some(Block { ptr, base: ptr, size: size - 1, raw, release: Tracked(ticket) })'
        diagnostic = 'postcondition not satisfied' },
    @{ name = 'always-fail-success'; outcome = 'semantic-rejection'; file = 'contracts.rs'
        from = '(value, true)'; to = '(value, false)'
        diagnostic = 'postcondition not satisfied' },
    @{ name = 'missing-typed-write'; outcome = 'semantic-rejection'; file = 'contracts.rs'
        from = 'ptr_mut_write(parts.state, Tracked(&mut permission.state), value);'
        to = '// Intentionally omit the initializing write.'
        diagnostic = 'precondition not satisfied' },
    @{ name = 'reuse-released-resource'; outcome = 'borrow-rejection'; file = 'contracts.rs'
        from = '    free(block);'
        to = "    free(block);`n    let tracked reused = block.raw.get();"
        diagnostic = 'error[E0382]' }
)
$borrowFrom = '            let tracked raw = permission.reclaim(block.ptr, block.size);'
$borrowStart = @'
            let bytes = vstd::raw_slice::slice_uninit_ref(
                parts.window as *const core::mem::MaybeUninit<u8>, 32832,
                Ghost(0), Tracked(&permission.window));
'@
$cases += @(
    @{ name = 'reclaim-while-borrowed'; outcome = 'borrow-rejection'; file = 'contracts.rs'
        from = $borrowFrom
        to = $borrowStart + "`n$borrowFrom`n            assert!(bytes.len() == 32832);"
        diagnostic = 'error[E0505]' },
    @{ name = 'borrow-ends-before-reclaim'; outcome = 'verified'; file = 'contracts.rs'
        from = $borrowFrom
        to = $borrowStart + "`n            assert!(bytes.len() == 32832);`n$borrowFrom" },
    @{ name = 'address-without-resource'; outcome = 'semantic-rejection'; file = 'cases.rs'
        from = 'pub tracked struct GlobalRelease {'
        to = @'
proof fn address_without_resource(ptr: *mut u8, size: usize)
    requires size > 0,
{
    let tracked raw = PointsToRaw::empty(ptr@.provenance);
    assert(raw.is_range(ptr.addr() as int, size as int));
}

pub tracked struct GlobalRelease {
'@
        diagnostic = 'assertion failed'; added_query = $true }
)
if ($Focused) { $cases = @($cases[0]) }
$baselineVerified = $null
$results = foreach ($case in $cases) {
    Confirm-Inputs
    $directory = Join-Path $EvidenceDirectory $case.name
    $source = Join-Path $directory 'source'
    foreach ($entry in $inputs) {
        $destination = Join-Path $source $entry.path
        New-Item -ItemType Directory -Path (Split-Path $destination -Parent) -Force | Out-Null
        Copy-Item (Join-Path $repo $entry.path) $destination
    }
    $project = Join-Path $source 'verus\experiments\external-allocator'
    if ($case.file) {
        $path = Join-Path $project $case.file
        $text = [IO.File]::ReadAllText($path).Replace("`r`n", "`n")
        if ([regex]::Matches($text, [regex]::Escape($case.from)).Count -ne 1) {
            throw "Expected one mutation anchor: $($case.name)"
        }
        [IO.File]::WriteAllText($path, $text.Replace($case.from, $case.to))
    }
    $manifestPath = Join-Path $project 'Cargo.toml'
    $manifest = [IO.File]::ReadAllText($manifestPath)
    $manifest = $manifest.Replace('..\..\..\..\verus\source\vstd', "$VerusRoot\source\vstd")
    [IO.File]::WriteAllText($manifestPath, $manifest)
    $inventory = @($inputs | ForEach-Object {
        [ordered]@{ path = $_.path; sha256 = (Get-FileHash (Join-Path $source $_.path)).Hash }
    })
    $inventory | ConvertTo-Json -Depth 4 | Set-Content (Join-Path $directory 'inputs.json')
    $stdout = Join-Path $directory 'stdout.log'
    $stderr = Join-Path $directory 'stderr.log'
    $runtimeExit = $null
    if ($Focused) {
        $selector = "$($pin.target)-$Module-$Function"
        $arguments = @('verus', 'focus', '--manifest-path', $manifestPath,
            '--offline', '--locked', '--target-dir', (Join-Path $repo "verus\target\external-allocator-$selector"),
            '--target', $pin.target, '--')
        $arguments += if ($Function) { @('--verify-only-module', $Module, '--verify-function', $Function) }
            else { @('--verify-module', $Module) }
        $arguments += @('--rlimit', '40', '--num-threads', '2')
        & cargo @arguments 1> $stdout 2> $stderr
        $code = $LASTEXITCODE
        $text = [IO.File]::ReadAllText($stdout) + [IO.File]::ReadAllText($stderr)
        $match = [regex]::Match($text, 'verification results:: (\d+) verified, (\d+) errors')
        if ($code -ne 0 -or -not $match.Success -or $match.Groups[2].Value -ne '0') {
            Get-Content $stderr -Tail 60
            throw 'Focused development check failed'
        }
        $verified = [int]$match.Groups[1].Value
        $errors = 0
    } else {
        $arguments = @((Join-Path $project 'lib.rs'), '--edition=2021', '--crate-type=bin',
            '--target', $pin.target, '--no-cheating', '--output-json', '--rlimit', '40',
            '--num-threads', '2')
        if ($case.outcome -eq 'verified') {
            $arguments += @('--compile', '-o', (Join-Path $directory 'consumer.exe'))
        }
        & (Join-Path $bin 'verus.exe') @arguments 1> $stdout 2> $stderr
        $code = $LASTEXITCODE
        $diagnostic = [IO.File]::ReadAllText($stderr)
        $verified = $null
        $errors = $null
        if ($case.outcome -eq 'borrow-rejection') {
            if ($code -eq 0 -or -not $diagnostic.Contains($case.diagnostic) -or
                $diagnostic -match 'not supported|resource limit') {
                throw "Expected borrow rejection missing: $($case.name)"
            }
        } else {
            $summary = (Get-Content $stdout -Raw | ConvertFrom-Json).'verification-results'
            $verified = $summary.verified
            $errors = $summary.errors
            if (-not $summary.'is-verifying-entire-crate' -or $summary.'encountered-vir-error' -or
                $diagnostic -match 'error\[E\d+\]|not supported|resource limit') {
                Get-Content $stderr -Tail 60
                throw "Not an unrestricted semantic result: $($case.name)"
            }
            if ($case.outcome -eq 'verified') {
                if ($code -ne 0 -or $errors -ne 0 -or $verified -le 0) {
                    Get-Content $stderr -Tail 60
                    throw "Positive case failed: $($case.name)"
                }
                if ($null -eq $baselineVerified) { $baselineVerified = $verified }
                if ($verified -ne $baselineVerified) { throw 'Positive query count changed' }
                & (Join-Path $directory 'consumer.exe') *> (Join-Path $directory 'runtime.log')
                $runtimeExit = $LASTEXITCODE
                if ($runtimeExit -ne 0) { throw "Native consumer failed: $($case.name)" }
            } else {
                $expectedVerified = if ($case.added_query) { $baselineVerified } else { $baselineVerified - 1 }
                if ($code -eq 0 -or $errors -ne 1 -or $verified -ne $expectedVerified -or
                    -not $diagnostic.Contains($case.diagnostic) -or
                    -not $diagnostic.Contains($case.file)) {
                    Get-Content $stderr -Tail 60
                    throw "Expected semantic rejection missing: $($case.name)"
                }
            }
        }
    }
    foreach ($entry in $inventory) {
        if ((Get-FileHash (Join-Path $source $entry.path)).Hash -ne $entry.sha256) {
            throw "Frozen input changed: $($entry.path)"
        }
    }
    Confirm-Inputs
    Write-Host "$($case.name): $($case.outcome), $verified/$errors"
    [ordered]@{
        name = $case.name; outcome = $case.outcome; arguments = $arguments
        exit = $code; verified = $verified; errors = $errors; runtime_exit = $runtimeExit
        changed_file = $case.file; from = $case.from; to = $case.to
        stdout_sha256 = (Get-FileHash $stdout).Hash; stderr_sha256 = (Get-FileHash $stderr).Hash
        inventory_sha256 = (Get-FileHash (Join-Path $directory 'inputs.json')).Hash
        runtime_sha256 = if ($null -ne $runtimeExit) { (Get-FileHash (Join-Path $directory 'runtime.log')).Hash } else { $null }
    }
}
Confirm-Inputs
[ordered]@{
    scope = 'Conditional external allocator contract model; not C ABI linkage or whole-library verification'
    focused = [bool]$Focused; target = $pin.target; candidate_pin = $CandidatePin
    candidate_pin_sha256 = $pinHash; runner_sha256 = $runnerHash
    solver_sha256 = $pin.solver_sha256; candidate_sources = $pin.candidate_sources
    tool_files = $pin.tool_files; inputs = $inputs; cases = @($results)
} | ConvertTo-Json -Depth 8 | Set-Content (Join-Path $EvidenceDirectory 'results.json')
