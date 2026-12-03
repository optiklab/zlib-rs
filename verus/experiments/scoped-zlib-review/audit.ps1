param(
    [Parameter(Mandatory)][string]$EvidenceDirectory,
    [Parameter(Mandatory)][string]$PriorEvidenceDirectory,
    [string]$VerusRoot = 'Q:\src\verus-shared-slice',
    [string]$Solver = 'Q:\src\verus\source\z3.exe'
)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path -LiteralPath $EvidenceDirectory).Path
$output = Join-Path $root 'scoped-zlib-retry-audit.json'
if (Test-Path -LiteralPath $output) { throw 'Refusing to overwrite audit' }
function ReadJson([string]$path) { Get-Content -LiteralPath $path -Raw | ConvertFrom-Json -AsHashtable }
function CheckHash([string]$path, [string]$expected) {
    if (!$expected -or (Get-FileHash -LiteralPath $path).Hash -ne $expected) { throw "Hash mismatch: $path" }
}
$baselineEntries = @(ReadJson (Join-Path $root 'full-x64\inputs.json'))
$baseline = @{}
foreach ($entry in $baselineEntries) {
    if ($baseline.ContainsKey($entry.path)) { throw 'Duplicate input' }
    $baseline[$entry.path] = $entry.sha256
}
if ($baseline.Count -ne 511) { throw 'Unexpected input inventory' }
function Inventory([string]$directory, [string]$changedFile = '') {
    $entries = @(ReadJson (Join-Path $directory 'inputs.json'))
    if ($entries.Count -ne $baseline.Count) { throw 'Input count drift' }
    $seen = @{}
    $changed = @()
    foreach ($entry in $entries) {
        if ($seen.ContainsKey($entry.path) -or !$baseline.ContainsKey($entry.path)) { throw 'Input path drift' }
        $seen[$entry.path] = $true
        CheckHash (Join-Path $directory "source\$($entry.path)") $entry.sha256
        if ($entry.sha256 -ne $baseline[$entry.path]) { $changed += $entry.path }
    }
    if ($changedFile) {
        if ($changed.Count -ne 1 -or $changed[0] -ne $changedFile) { throw 'Unexpected mutation extent' }
    } elseif ($changed.Count) { throw 'Root input drift' }
}
$prior = (Resolve-Path -LiteralPath $PriorEvidenceDirectory).Path
$priorReceipt = Join-Path $prior 'header-rejection-focused-delta-audit.json'
$priorInputs = Join-Path $prior 'full-x86\inputs.json'
CheckHash $priorReceipt '4B26BE6DF25FF8FE9EA3312CCB12BA36D61844BD1E51FA65C01376E3F0032E19'
CheckHash $priorInputs '61885D01EC51A9EB5D5AF20A7A12AC41C157EA442E681614E387BC69DB676CCC'
$priorMap = @{}
foreach ($entry in @(ReadJson $priorInputs)) { $priorMap[$entry.path] = $entry.sha256 }
$allowed = @('verus\experiments\stored_decoder_state_cases.rs', 'verus\experiments\stored_state_slot_cases.rs',
    'verus\experiments\stored_allocator_cases.rs', 'zlib-rs\src\inflate.rs')
$delta = @($baseline.Keys | Where-Object { $baseline[$_] -ne $priorMap[$_] } | Sort-Object)
if ($priorMap.Count -ne $baseline.Count -or
    @($baseline.Keys | Where-Object { !$priorMap.ContainsKey($_) }).Count -ne 0 -or
    (($delta | Sort-Object) -join "`n") -cne (($allowed | Sort-Object) -join "`n")) { throw 'Unexpected source delta' }
$roots = @()
$candidate = $null
foreach ($name in @('full-x64', 'full-x86', 'pin-x64', 'pin-x86')) {
    $directory = Join-Path $root $name
    $record = ReadJson (Join-Path $directory 'results.json')
    $proof = (ReadJson (Join-Path $directory 'stdout.log')).'verification-results'
    $width = if ($name.EndsWith('x86')) { 'x86' } else { 'x64' }
    $target = if ($width -eq 'x86') { 'i686-pc-windows-msvc' } else { 'x86_64-pc-windows-msvc' }
    $expected = if ($width -eq 'x86') { 2874 } else { 2690 }
    if ($record.target -ne $target -or $record.focused -or $record.consumer_only -or $record.rlimit -ne 40 -or
        $record.verifier_exit -ne 0 -or $record.runtime_exit -ne 0 -or
        $proof.errors -ne 0 -or $proof.verified -ne $expected -or !$proof.'is-verifying-entire-crate' -or
        $proof.'encountered-vir-error' -or '--no-cheating' -notin $record.arguments) { throw "Invalid root: $name" }
    CheckHash (Join-Path $directory 'stdout.log') $record.stdout_sha256
    CheckHash (Join-Path $directory 'stderr.log') $record.stderr_sha256
    CheckHash (Join-Path $directory 'verify-slice-writer.ps1') $record.runner_sha256
    CheckHash '.\verus\experiments\verify-slice-writer.ps1' $record.runner_sha256
    CheckHash $Solver $record.solver_sha256
    foreach ($tool in $record.tool_files) {
        CheckHash $tool.path $tool.sha256
        $file = [IO.Path]::GetFileName($tool.path)
        if ($file -notin @('verus.exe', 'rust_verify.exe')) {
            CheckHash (Join-Path $directory "tool-libraries\$file") $tool.sha256
        }
    }
    foreach ($source in $record.candidate_sources) {
        CheckHash (Join-Path $VerusRoot $source.path) $source.sha256
    }
    $candidateJson = $record.candidate_sources | ConvertTo-Json -Depth 5 -Compress
    if ($null -eq $candidate) { $candidate = $candidateJson }
    elseif ($candidate -cne $candidateJson) { throw 'Candidate source drift' }
    Inventory $directory
    foreach ($entry in $baselineEntries) {
        $hash = if ($entry.path -eq 'verus\lib.rs') { $record.original_root_sha256 } else { $entry.sha256 }
        CheckHash $entry.path $hash
    }
    if ($name.StartsWith('pin-')) {
        $fullPath = Join-Path $root "full-$width\results.json"
        CheckHash $fullPath $record.candidate_pin_sha256
        $full = ReadJson $fullPath
        if (($full.tool_files | ConvertTo-Json -Depth 4 -Compress) -cne
            ($record.tool_files | ConvertTo-Json -Depth 4 -Compress)) { throw 'Replay tool drift' }
    }
    $roots += [ordered]@{ name = $name; verified = $proof.verified; errors = $proof.errors
        results_sha256 = (Get-FileHash -LiteralPath (Join-Path $directory 'results.json')).Hash
        inputs_sha256 = (Get-FileHash -LiteralPath (Join-Path $directory 'inputs.json')).Hash }
}
$decoder = 'stored_stream_cases::stored_decoder_state_cases'
$pairs = @{
    'reader-fill' = @('zlib-rs\src\inflate\bitreader\owned.rs', 'bitreader_owned', '*fill_bits', 1)
    'reader-need' = @('zlib-rs\src\inflate\bitreader\owned.rs', 'bitreader_owned', '*need_bits', 1)
    'header-mode' = @('verus\experiments\stored_decoder_state_cases.rs', $decoder, 'reject_zlib_header', 3)
    'header-message' = @('verus\experiments\stored_decoder_state_cases.rs', $decoder, 'reject_zlib_header', 3)
    'header-output' = @('verus\experiments\stored_decoder_state_cases.rs', $decoder, 'reject_zlib_header', 3)
    'slot-write' = @('verus\experiments\stored_state_slot_cases.rs', "$decoder`::stored_state_slot_cases", 'construct_and_reclaim_rejected_zlib_header', 4)
    'slot-message' = @('verus\experiments\stored_state_slot_cases.rs', "$decoder`::stored_state_slot_cases", 'construct_and_reclaim_rejected_zlib_header', 4)
    'allocation-failure' = @('verus\experiments\stored_allocator_cases.rs', "$decoder`::stored_output_schedule_cases::stored_allocator_cases", 'allocated_rejected_zlib_header', 1)
    'allocation-release' = @('verus\experiments\stored_allocator_cases.rs', "$decoder`::stored_output_schedule_cases::stored_allocator_cases", 'allocated_rejected_zlib_header', 1)
    'retry-message' = @('verus\experiments\stored_decoder_state_cases.rs', $decoder, 'retry_bad_zlib_stream', 2)
    'retry-status' = @('verus\experiments\stored_decoder_state_cases.rs', $decoder, 'retry_bad_zlib_stream', 2)
    'retry-execution' = @('verus\experiments\stored_state_slot_cases.rs', "$decoder`::stored_state_slot_cases", 'construct_and_reclaim_rejected_zlib_header', 4)
    'valid-member-failure' = @('verus\experiments\stored_allocator_cases.rs', "$decoder`::stored_output_schedule_cases::stored_allocator_cases", 'allocated_zlib_headers', 1)
    'valid-member-result' = @('verus\experiments\stored_allocator_cases.rs', "$decoder`::stored_output_schedule_cases::stored_allocator_cases", 'allocated_zlib_headers', 1)
}
$controlRecords = @()
foreach ($width in @('x64', 'x86')) {
    $directory = Join-Path $root "controls-$width"
    $record = ReadJson (Join-Path $directory 'results.json')
    $accepted = ReadJson (Join-Path $root "full-$width\results.json")
    $selected = if ($width -eq 'x64') { @('reader-fill', 'reader-need') } else { @($pairs.Keys) }
    $names = @($selected | ForEach-Object { "equivalent-$_"; "wrong-$_" } | Sort-Object)
    if ($record.target -ne $accepted.target -or
        (($record.controls.name | Sort-Object) -join "`n") -cne ($names -join "`n")) { throw 'Wrong control selection' }
    CheckHash (Join-Path $root "full-$width\results.json") $record.acceptance_sha256
    CheckHash (Join-Path $root "full-$width\inputs.json") $record.inputs_sha256
    CheckHash (Join-Path $directory 'check-controls.ps1') $record.runner_sha256
    CheckHash (Join-Path $PSScriptRoot 'check-controls.ps1') $record.runner_sha256
    foreach ($case in $record.controls) {
        $negative = $case.name.StartsWith('wrong-')
        $key = $case.name -replace '^(wrong|equivalent)-', ''
        $shape = $pairs[$key]
        $caseDirectory = Join-Path $directory $case.name
        Inventory $caseDirectory $shape[0]
        $arguments = @((Join-Path $caseDirectory 'source\verus\lib.rs'), '--output-json', '--edition=2021',
            '--num-threads', '2', '--rlimit', '40', '--target', $accepted.target,
            '--verify-only-module', $shape[1], '--verify-function', $shape[2], '--cfg', 'feature="std"')
        if (($case.arguments -join "`n") -cne ($arguments -join "`n")) { throw 'Control command drift' }
        CheckHash (Join-Path $caseDirectory 'stdout.log') $case.stdout_sha256
        CheckHash (Join-Path $caseDirectory 'stderr.log') $case.stderr_sha256
        $proof = (ReadJson (Join-Path $caseDirectory 'stdout.log')).'verification-results'
        $diagnostic = [IO.File]::ReadAllText((Join-Path $caseDirectory 'stderr.log'))
        if ($proof.errors -ne [int]$negative -or $proof.verified -ne ($shape[3] - [int]$negative) -or
            $proof.'encountered-vir-error' -or $proof.'is-verifying-entire-crate' -or
            $case.errors -ne $proof.errors -or $case.verified -ne $proof.verified -or
            $diagnostic -match 'error\[E\d+\]|resource limit|not supported|panicked' -or
            (!$negative -and $case.exit -ne 0) -or ($negative -and ($case.exit -eq 0 -or
                $case.diagnostic -notin @('precondition not satisfied', 'postcondition not satisfied') -or
                !$diagnostic.Contains($case.diagnostic)))) { throw 'Invalid semantic control' }
        $controlRecords += [ordered]@{ target = $accepted.target; name = $case.name; errors = $proof.errors }
    }
}
$nativeDirectory = Join-Path $root 'native'
$native = ReadJson (Join-Path $nativeDirectory 'results.json')
CheckHash (Join-Path $nativeDirectory 'check-native.ps1') $native.runner_sha256
CheckHash (Join-Path $PSScriptRoot 'check-native.ps1') $native.runner_sha256
CheckHash (Join-Path $nativeDirectory 'inputs.json') $native.inputs_sha256
$nativeInputs = @(ReadJson (Join-Path $nativeDirectory 'inputs.json'))
if ($nativeInputs.Count -ne $baseline.Count -or
    @($nativeInputs.path | Sort-Object -Unique).Count -ne $baseline.Count) { throw 'Native input inventory drift' }
foreach ($entry in $nativeInputs) {
    if (!$baseline.ContainsKey($entry.path)) { throw 'Unexpected native input' }
    CheckHash $entry.path $entry.sha256
}
if ($native.records.Count -ne 6) { throw 'Expected four test commands and two quality commands' }
foreach ($record in $native.records) {
    CheckHash $record.log $record.sha256
    if ($record.exit -ne 0 -or $record.command -ne 'cargo') { throw 'Native command failure' }
    if ($record.kind -eq 'test') {
        $arguments = @('+1.100.0', 'test', '-p', 'zlib-rs', '--lib', 'inflate::tests::zlib_',
            '--features', '__internal-api,ZLIB_DEBUG', '--locked', '--target', $record.target)
        if ($record.profile -eq 'release') { $arguments += '--release' }
        $text = [IO.File]::ReadAllText($record.log)
        if ($record.passed -ne 13 -or !$text.Contains('test result: ok. 13 passed; 0 failed;') -or
            !$text.Contains('test inflate::tests::zlib_bad_state_resupply_preserves_buffers_and_counters ... ok') -or
            !$text.Contains('test inflate::tests::zlib_rejected_headers_preserve_output_and_accounting ... ok') -or
            !$text.Contains('test inflate::tests::zlib_stored_header_fragments_custom_allocator_lifecycle ... ok')) {
            throw 'Required native cases missing'
        }
    } elseif ($record.kind -eq 'format') {
        $arguments = @('+1.100.0', 'fmt', '--all', '--check')
    } elseif ($record.kind -eq 'clippy') {
        $arguments = @('+1.99.1', 'clippy', '-p', 'zlib-rs', '--lib', '--tests',
            '--features', '__internal-api', '--locked', '--', '-D', 'warnings', '-A', 'clippy::unnecessary_cast')
    } else { throw 'Unexpected native command kind' }
    if (($record.arguments -join "`n") -cne ($arguments -join "`n")) { throw 'Native arguments drift' }
}
$nativeSelections = @($native.records | Where-Object kind -eq 'test' | ForEach-Object { "$($_.target):$($_.profile)" } | Sort-Object)
$expectedNative = @('x86_64-pc-windows-msvc:debug', 'x86_64-pc-windows-msvc:release',
    'i686-pc-windows-msvc:debug', 'i686-pc-windows-msvc:release') | Sort-Object
if (($nativeSelections -join "`n") -cne ($expectedNative -join "`n") -or
    @($native.records | Where-Object kind -eq 'format').Count -ne 1 -or
    @($native.records | Where-Object kind -eq 'clippy').Count -ne 1) { throw 'Native command selection drift' }
[ordered]@{
    scope = 'Conditional scoped zlib member/rejected-header/retry integration, not whole-library verification or a cumulative sweep'
    source_view = $PWD.Path; inputs = $baseline.Count; source_delta = $delta; roots = $roots
    prior_receipt = $priorReceipt; prior_receipt_sha256 = (Get-FileHash -LiteralPath $priorReceipt).Hash
    controls = $controlRecords; control_input_hashes = $controlRecords.Count * $baseline.Count
    native_records = $native.records.Count; native_test_commands = $nativeSelections.Count
    cases_per_native_command = 13; auditor_sha256 = (Get-FileHash -LiteralPath $PSCommandPath).Hash
    limitations = @('C-header ownership/layout and actual foreign callback binding remain unproved',
        'Allocator contracts and candidate Verus primitives still require independent review',
        'Prior cumulative controls and full native matrix are not rerun',
        'Composed malformed-header ownership proof is x86; x64 checks reader primitives and native behavior')
} | ConvertTo-Json -Depth 9 | Set-Content -LiteralPath $output
Write-Host "Accepted: 511 inputs, $($controlRecords.Count) controls, six native/quality records"
