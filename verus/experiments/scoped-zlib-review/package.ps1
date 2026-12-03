param(
    [Parameter(Mandatory)][string]$EvidenceDirectory,
    [Parameter(Mandatory)][string]$PriorEvidenceDirectory,
    [Parameter(Mandatory)][string]$FailedEvidenceDirectory,
    [Parameter(Mandatory)][string]$OutputDirectory,
    [Parameter(Mandatory)][string]$Solver
)
$ErrorActionPreference = 'Stop'
$repo = (Resolve-Path (Join-Path $PSScriptRoot '..\..\..')).Path
$evidence = (Resolve-Path -LiteralPath $EvidenceDirectory).Path
$prior = (Resolve-Path -LiteralPath $PriorEvidenceDirectory).Path
$failed = (Resolve-Path -LiteralPath $FailedEvidenceDirectory).Path
$destination = [IO.Path]::GetFullPath($OutputDirectory)
$archive = "$destination.zip"
if ((Test-Path -LiteralPath $destination) -or (Test-Path -LiteralPath $archive) -or
    (Test-Path -LiteralPath "$archive.sha256")) { throw 'Refusing to overwrite review artifacts' }
function ReadJson([string]$path) {
    Get-Content -LiteralPath $path -Raw | ConvertFrom-Json -AsHashtable
}
$audit = ReadJson (Join-Path $evidence 'scoped-zlib-retry-audit.json')
if ($audit.inputs -ne 511 -or $audit.controls.Count -ne 32 -or
    $audit.control_input_hashes -ne 16352 -or $audit.native_records -ne 6) {
    throw 'Expected accepted scoped qualification'
}
New-Item -ItemType Directory -Path $destination | Out-Null
$entries = [Collections.Generic.List[object]]::new()
function AddFile([string]$source, [string]$relative, [string]$expected = '') {
    $hash = (Get-FileHash -LiteralPath $source).Hash
    if ($expected -and $hash -ne $expected) { throw "Source hash mismatch: $source" }
    $target = [IO.Path]::GetFullPath((Join-Path $destination $relative))
    if (!$target.StartsWith("$destination\", [StringComparison]::OrdinalIgnoreCase) -or
        (Test-Path -LiteralPath $target)) { throw "Invalid or duplicate destination: $relative" }
    New-Item -ItemType Directory -Force -Path (Split-Path $target -Parent) | Out-Null
    Copy-Item -LiteralPath $source -Destination $target
    if ((Get-FileHash -LiteralPath $target).Hash -ne $hash) { throw "Copy drift: $relative" }
    $entries.Add([ordered]@{ path = $relative; sha256 = $hash })
}
function AddInventory([string]$source, [string]$relative) {
    AddFile (Join-Path $source 'inputs.json') "$relative\inputs.json"
    foreach ($entry in @(ReadJson (Join-Path $source 'inputs.json'))) {
        if ($entry.path -notmatch '^(proofs|specs|verus|zlib-rs)\\' -or
            $entry.path -match '(^|\\)\.\.(\\|$)') { throw 'Unexpected snapshot path' }
        AddFile (Join-Path $source "source\$($entry.path)") "$relative\source\$($entry.path)" $entry.sha256
    }
}
AddFile (Join-Path $evidence 'scoped-zlib-retry-audit.json') 'evidence\scoped-zlib-retry-audit.json'
foreach ($root in $audit.roots) {
    $name = $root.name
    if ($name -notin @('full-x64', 'full-x86', 'pin-x64', 'pin-x86')) { throw 'Unexpected root' }
    $source = Join-Path $evidence $name
    $relative = "evidence\$name"
    AddFile (Join-Path $source 'results.json') "$relative\results.json" $root.results_sha256
    $record = ReadJson (Join-Path $source 'results.json')
    AddFile (Join-Path $source 'stdout.log') "$relative\stdout.log" $record.stdout_sha256
    AddFile (Join-Path $source 'stderr.log') "$relative\stderr.log" $record.stderr_sha256
    AddFile (Join-Path $source 'verify-slice-writer.ps1') "$relative\verify-slice-writer.ps1" $record.runner_sha256
    foreach ($log in 'runtime.stdout.log', 'runtime.stderr.log') {
        AddFile (Join-Path $source $log) "$relative\$log"
    }
    AddInventory $source $relative
    foreach ($entry in $record.candidate_sources) {
        AddFile (Join-Path $source "verus-change\$($entry.path)") "$relative\verus-change\$($entry.path)" $entry.sha256
    }
    if ($name.StartsWith('full-')) {
        $width = $name.Substring(5)
        foreach ($tool in $record.tool_files) {
            $file = [IO.Path]::GetFileName($tool.path)
            AddFile $tool.path "tools\$width\$file" $tool.sha256
        }
    }
}
AddFile $Solver 'tools\z3.exe' $record.solver_sha256
foreach ($width in 'x64', 'x86') {
    $source = Join-Path $evidence "controls-$width"
    $relative = "evidence\controls-$width"
    $record = ReadJson (Join-Path $source 'results.json')
    AddFile (Join-Path $source 'results.json') "$relative\results.json"
    AddFile (Join-Path $source 'check-controls.ps1') "$relative\check-controls.ps1" $record.runner_sha256
    foreach ($case in $record.controls) {
        if ($case.name -notmatch '^(equivalent|wrong)-[a-z-]+$') { throw 'Unexpected control name' }
        $caseSource = Join-Path $source $case.name
        $caseRelative = "$relative\$($case.name)"
        AddInventory $caseSource $caseRelative
        AddFile (Join-Path $caseSource 'stdout.log') "$caseRelative\stdout.log" $case.stdout_sha256
        AddFile (Join-Path $caseSource 'stderr.log') "$caseRelative\stderr.log" $case.stderr_sha256
    }
}
$native = ReadJson (Join-Path $evidence 'native\results.json')
AddFile (Join-Path $evidence 'native\results.json') 'evidence\native\results.json'
AddFile (Join-Path $evidence 'native\inputs.json') 'evidence\native\inputs.json' $native.inputs_sha256
AddFile (Join-Path $evidence 'native\check-native.ps1') 'evidence\native\check-native.ps1' $native.runner_sha256
foreach ($item in $native.records) {
    AddFile $item.log "evidence\native\$([IO.Path]::GetFileName($item.log))" $item.sha256
}
AddFile (Join-Path $prior 'header-rejection-focused-delta-audit.json') `
    'predecessor\header-rejection-focused-delta-audit.json' $audit.prior_receipt_sha256
AddFile (Join-Path $prior 'full-x86\inputs.json') 'predecessor\full-x86\inputs.json' `
    '61885D01EC51A9EB5D5AF20A7A12AC41C157EA442E681614E387BC69DB676CCC'
foreach ($name in 'results.json', 'inputs.json', 'stdout.log', 'stderr.log') {
    AddFile (Join-Path $failed "full-x86\$name") "failed-first-attempt\full-x86\$name"
}
foreach ($name in 'check-controls.ps1', 'check-native.ps1', 'audit.ps1', 'package.ps1') {
    AddFile (Join-Path $PSScriptRoot $name) "runners\$name"
}
foreach ($name in 'docs\verification-scoped-theorem.md', 'docs\verification-plan.md',
    'docs\verus-upstream-fixes.md', 'verus\README.md') {
    AddFile (Join-Path $repo $name) "review\$name"
}
[ordered]@{
    scope = 'Portable scoped review evidence; not independent approval or a complete verifier source build'
    source_commit = '931b9c0ffd88b742a54b71335ca6c674f5e786c9'
    source_delta = 'Proof-only spinoff_prover on control_prefix_header; root inputs pin exact source'
    files = @($entries.ToArray())
} | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath (Join-Path $destination 'manifest.json')
[IO.Compression.ZipFile]::CreateFromDirectory($destination, $archive)
$zip = [IO.Compression.ZipFile]::OpenRead($archive)
try {
    if ($zip.Entries.Count -ne $entries.Count + 1) { throw 'Unexpected archive contents' }
    $manifestEntry = $zip.GetEntry('manifest.json')
    $reader = [IO.StreamReader]::new($manifestEntry.Open())
    try { $manifest = $reader.ReadToEnd() | ConvertFrom-Json -AsHashtable }
    finally { $reader.Dispose() }
    foreach ($entry in $manifest.files) {
        $item = $zip.GetEntry($entry.path.Replace('\', '/'))
        if ($null -eq $item) { throw "Missing archive entry: $($entry.path)" }
        $stream = $item.Open()
        try { $hash = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($stream)) }
        finally { $stream.Dispose() }
        if ($hash -ne $entry.sha256) { throw "Archive hash mismatch: $($entry.path)" }
    }
} finally { $zip.Dispose() }
$digest = (Get-FileHash -LiteralPath $archive).Hash
"$digest  $([IO.Path]::GetFileName($archive))" | Set-Content -LiteralPath "$archive.sha256" -Encoding ascii
Write-Host "Verified $($entries.Count) archived files"
Write-Host "$archive SHA256 $digest"
