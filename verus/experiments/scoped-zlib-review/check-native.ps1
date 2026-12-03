param(
    [Parameter(Mandatory)][string]$EvidenceDirectory,
    [Parameter(Mandatory)][string]$TargetDirectory
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$directory = Join-Path $EvidenceDirectory 'native'
if (Test-Path -LiteralPath $directory) { throw 'Refusing to overwrite native evidence' }
New-Item -ItemType Directory -Path $directory | Out-Null
Copy-Item -LiteralPath $PSCommandPath -Destination $directory
$runnerHash = (Get-FileHash -LiteralPath $PSCommandPath).Hash
$rootInputs = @(Get-Content -LiteralPath (Join-Path $EvidenceDirectory 'full-x64\inputs.json') -Raw |
    ConvertFrom-Json -AsHashtable)
$inputs = @($rootInputs | ForEach-Object {
    $hash = (Get-FileHash -LiteralPath $_.path).Hash
    if ($_.path -ne 'verus\lib.rs' -and $hash -ne $_.sha256) { throw "Initial native source drift: $($_.path)" }
    [ordered]@{ path = $_.path; sha256 = $hash }
})
$inputs | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath (Join-Path $directory 'inputs.json')
function CheckInputs {
    foreach ($entry in $inputs) {
        if ((Get-FileHash -LiteralPath $entry.path).Hash -ne $entry.sha256) { throw "Native source drift: $($entry.path)" }
    }
    if ((Get-FileHash -LiteralPath $PSCommandPath).Hash -ne $runnerHash) { throw 'Native runner drift' }
}
$env:CARGO_TARGET_DIR = $TargetDirectory
$env:CARGO_BUILD_JOBS = '2'
$records = @()
foreach ($target in @('x86_64-pc-windows-msvc', 'i686-pc-windows-msvc')) {
    foreach ($profile in @('debug', 'release')) {
        CheckInputs
        $arguments = @('+1.100.0', 'test', '-p', 'zlib-rs', '--lib', 'inflate::tests::zlib_',
            '--features', '__internal-api,ZLIB_DEBUG', '--locked', '--target', $target)
        if ($profile -eq 'release') { $arguments += '--release' }
        $log = Join-Path $directory "$target-$profile.log"
        & cargo @arguments *> $log
        $code = $LASTEXITCODE
        $text = [IO.File]::ReadAllText($log)
        $summary = [regex]::Matches($text, 'test result: ok\. (\d+) passed; 0 failed;')
        if ($code -ne 0 -or $summary.Count -ne 1 -or [int]$summary[0].Groups[1].Value -lt 2 -or
            -not $text.Contains('test inflate::tests::zlib_bad_state_resupply_preserves_buffers_and_counters ... ok') -or
            -not $text.Contains('test inflate::tests::zlib_rejected_headers_preserve_output_and_accounting ... ok') -or
            -not $text.Contains('test inflate::tests::zlib_stored_header_fragments_custom_allocator_lifecycle ... ok')) {
            throw "Native tests failed or selected no required test: $target $profile"
        }
        CheckInputs
        $records += [ordered]@{ kind = 'test'; target = $target; profile = $profile
            passed = [int]$summary[0].Groups[1].Value; command = 'cargo'; arguments = $arguments
            exit = $code; log = $log; sha256 = (Get-FileHash -LiteralPath $log).Hash }
        Write-Host "$target $profile : $($summary[0].Groups[1].Value) passed"
    }
}
foreach ($quality in @(
    @('format', '+1.100.0', 'fmt', '--all', '--check'),
    @('clippy', '+1.99.1', 'clippy', '-p', 'zlib-rs', '--lib', '--tests',
        '--features', '__internal-api', '--locked', '--', '-D', 'warnings', '-A', 'clippy::unnecessary_cast')
)) {
    CheckInputs
    $log = Join-Path $directory "$($quality[0]).log"
    $arguments = $quality[1..($quality.Count - 1)]
    & cargo @arguments *> $log
    $code = $LASTEXITCODE
    if ($code -ne 0) { throw "$($quality[0]) failed" }
    CheckInputs
    $records += [ordered]@{ kind = $quality[0]; command = 'cargo'; arguments = $arguments
        exit = $code; log = $log; sha256 = (Get-FileHash -LiteralPath $log).Hash }
}
[ordered]@{ scope = 'related-zlib-tests-and-quality-not-full-native-matrix'
    runner_sha256 = $runnerHash; records = $records
    inputs_sha256 = (Get-FileHash -LiteralPath (Join-Path $directory 'inputs.json')).Hash
} | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath (Join-Path $directory 'results.json')
exit 0
