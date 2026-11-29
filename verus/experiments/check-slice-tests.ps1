param(
    [Parameter(Mandatory)]
    [string]$VerusRoot,
    [Parameter(Mandatory)]
    [string]$Solver,
    [Parameter(Mandatory)]
    [string]$EvidenceDirectory,
    [ValidateSet('x86_64-pc-windows-msvc', 'i686-pc-windows-msvc')]
    [string]$Target = 'x86_64-pc-windows-msvc'
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$VerusRoot = (Resolve-Path -LiteralPath $VerusRoot).Path
$Solver = (Resolve-Path -LiteralPath $Solver).Path
$EvidenceDirectory = [IO.Path]::GetFullPath($EvidenceDirectory)
if (Test-Path -LiteralPath $EvidenceDirectory) {
    throw "Refusing to overwrite evidence: $EvidenceDirectory"
}
New-Item -ItemType Directory -Path $EvidenceDirectory | Out-Null
$bin = Join-Path $VerusRoot 'source\target-verus\release'
$libraryBin = $bin
if ($Target -eq 'i686-pc-windows-msvc') {
    $libraryBin = Join-Path $VerusRoot "source\target-verus\$Target\release"
}
$env:VERUS_Z3_PATH = $Solver
$env:RUSTUP_TOOLCHAIN = '1.100.0-x86_64-pc-windows-msvc'
$env:VERUS_ROOT = Join-Path $EvidenceDirectory 'tool-libraries'
Remove-Item Env:\VARGO_TARGET_DIR -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Path $env:VERUS_ROOT | Out-Null
$tools = foreach ($file in @('libvstd.rlib', 'vstd.vir', 'libverus_builtin.rlib',
    'verus_builtin_macros.dll', 'verus_state_machines_macros.dll')) {
    $path = Join-Path $libraryBin $file
    Copy-Item -LiteralPath $path -Destination $env:VERUS_ROOT
    [ordered]@{ path = $path; sha256 = (Get-FileHash -LiteralPath $path).Hash }
}
$verifier = Join-Path $bin 'verus.exe'
$version = (& $verifier --version | Out-String).Trim()
if ($LASTEXITCODE -ne 0) { throw 'Cannot run candidate verifier' }
$cases = @(
    @{ Name = 'initialization_subrange_and_frame'; Outcome = 'verified' },
    @{ Name = 'empty_range'; Outcome = 'verified' },
    @{ Name = 'shared_borrows_can_coexist'; Outcome = 'verified' },
    @{ Name = 'invalid_borrows'; Outcome = 'semantic-rejection'; Errors = 4 },
    @{ Name = 'invalid_raw_conversions'; Outcome = 'semantic-rejection'; Errors = 6 },
    @{ Name = 'null_empty_range'; Outcome = 'semantic-rejection'; Errors = 1 },
    @{ Name = 'initialization_can_be_revoked'; Outcome = 'semantic-rejection'; Errors = 1 },
    @{ Name = 'mutable_borrows_cannot_overlap'; Outcome = 'borrow-rejection'; Diagnostic = 'error[E0499]' },
    @{ Name = 'shared_borrow_prevents_mutation'; Outcome = 'borrow-rejection'; Diagnostic = 'error[E0502]' },
    @{ Name = 'borrow_prevents_reclaiming_permission'; Outcome = 'borrow-rejection'; Diagnostic = 'error[E0505]' },
    @{ Name = 'cannot_reuse_raw_permission'; Outcome = 'borrow-rejection'; Diagnostic = 'error[E0382]' },
    @{ Name = 'borrow_cannot_escape_permission'; Outcome = 'borrow-rejection'; Diagnostic = 'error[E0515]' }
)
$results = foreach ($case in $cases) {
    $matches = @(Get-ChildItem -LiteralPath (Join-Path $bin 'test_inputs') -Directory |
        Where-Object Name -Match ("^raw_slices-.+\.exe-" + [regex]::Escape($case.Name) + '$'))
    if ($matches.Count -ne 1) {
        throw "Run cargo test --release -p rust_verify_test --test raw_slices with VERUS_KEEP_TEST_DIR=1 first; expected one emitted input for $($case.Name), found $($matches.Count)"
    }
    $source = Join-Path $EvidenceDirectory ($case.Name + '.rs')
    Copy-Item -LiteralPath (Join-Path $matches[0].FullName 'test.rs') -Destination $source
    $stdout = Join-Path $EvidenceDirectory ($case.Name + '.stdout.log')
    $stderr = Join-Path $EvidenceDirectory ($case.Name + '.stderr.log')
    $arguments = @($source, '--crate-type=lib', '--edition=2021', '--target', $Target,
        '--no-cheating', '--output-json', '--num-threads', '2')
    if ($case.Outcome -eq 'verified') {
        $arguments += @('--compile', '-o', (Join-Path $EvidenceDirectory ($case.Name + '.rlib')))
    }
    & $verifier @arguments 1> $stdout 2> $stderr
    $code = $LASTEXITCODE
    $output = [IO.File]::ReadAllText($stderr)
    if ($case.Outcome -eq 'borrow-rejection') {
        if ($code -eq 0 -or -not $output.Contains($case.Diagnostic)) {
            throw "Incorrect borrow rejection: $($case.Name)`n$output"
        }
    } else {
        $verification = ([IO.File]::ReadAllText($stdout) | ConvertFrom-Json).'verification-results'
        if (-not $verification.'is-verifying-entire-crate' -or $verification.'encountered-vir-error') {
            throw "Not a complete semantic check: $($case.Name)"
        }
        if ($case.Outcome -eq 'verified') {
            if ($code -ne 0 -or $verification.errors -ne 0 -or $verification.verified -lt 1) {
                throw "Positive control failed: $($case.Name)`n$output"
            }
        } elseif ($code -eq 0 -or $verification.errors -ne $case.Errors -or
            -not $output.Contains('precondition not satisfied') -or
            $output -match 'error\[E\d+\]|not supported|resource limit') {
            throw "Incorrect semantic rejection: $($case.Name)`n$output"
        }
    }
    [ordered]@{
        name = $case.Name
        outcome = $case.Outcome
        exit = $code
        arguments = $arguments
        source_sha256 = (Get-FileHash -LiteralPath $source).Hash
        stdout_sha256 = (Get-FileHash -LiteralPath $stdout).Hash
        stderr_sha256 = (Get-FileHash -LiteralPath $stderr).Hash
    }
}
Copy-Item -LiteralPath $PSCommandPath -Destination $EvidenceDirectory
Copy-Item -LiteralPath (Join-Path $VerusRoot 'source\rust_verify_test\tests\raw_slices.rs') -Destination $EvidenceDirectory
[ordered]@{
    scope = 'Experimental vstd API regressions, not production coverage or a proof of trusted primitive soundness'
    target = $Target
    verifier = $version
    verifier_sha256 = (Get-FileHash -LiteralPath $verifier).Hash
    driver_sha256 = (Get-FileHash -LiteralPath (Join-Path $bin 'rust_verify.exe')).Hash
    solver_sha256 = (Get-FileHash -LiteralPath $Solver).Hash
    tool_files = @($tools)
    runner_sha256 = (Get-FileHash -LiteralPath $PSCommandPath).Hash
    test_definition_sha256 = (Get-FileHash -LiteralPath (Join-Path $EvidenceDirectory 'raw_slices.rs')).Hash
    cases = @($results)
} | ConvertTo-Json -Depth 7 | Set-Content -LiteralPath (Join-Path $EvidenceDirectory 'results.json')
$results | ForEach-Object { "$($_.name): $($_.outcome)" }
