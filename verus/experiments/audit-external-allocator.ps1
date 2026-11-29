param(
    [Parameter(Mandatory)][string]$EvidenceDirectory,
    [string]$VerusRoot = 'Q:\src\verus'
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
$EvidenceDirectory = (Resolve-Path $EvidenceDirectory).Path
function Confirm-Hash([string]$Path, [string]$Expected) {
    if ($Expected -notmatch '^[A-Fa-f0-9]{64}$' -or (Get-FileHash $Path).Hash -ne $Expected) {
        throw "Hash mismatch: $Path"
    }
}
$expectedNames = @('baseline', 'equivalent-positive-size', 'missing-call-premise',
    'missing-result-resource', 'wrong-allocator', 'wrong-opaque-context', 'wrong-free-base',
    'missing-retained-prefix', 'wrong-returned-extent', 'always-fail-success',
    'missing-typed-write', 'reuse-released-resource', 'reclaim-while-borrowed',
    'borrow-ends-before-reclaim', 'address-without-resource')
$common = $null
$summaries = foreach ($width in 'x64', 'x86') {
    $directory = Join-Path $EvidenceDirectory "qualification-$width"
    $record = Get-Content (Join-Path $directory 'results.json') -Raw | ConvertFrom-Json
    $target = if ($width -eq 'x64') { 'x86_64-pc-windows-msvc' } else { 'i686-pc-windows-msvc' }
    if ($record.focused -or $record.target -ne $target -or $record.inputs.Count -ne 7 -or
        $record.cases.Count -ne 15 -or (Compare-Object $expectedNames @($record.cases.name))) {
        throw "Unexpected qualification shape: $width"
    }
    Confirm-Hash $record.candidate_pin $record.candidate_pin_sha256
    Confirm-Hash (Join-Path $directory 'check-external-allocator.ps1') $record.runner_sha256
    Confirm-Hash (Join-Path $PSScriptRoot 'check-external-allocator.ps1') $record.runner_sha256
    $pin = Get-Content $record.candidate_pin -Raw | ConvertFrom-Json
    if ($pin.target -ne $target -or $pin.focused -or $pin.consumer_only -or
        $pin.verifier_exit -ne 0 -or $pin.runtime_exit -ne 0 -or
        $pin.candidate_sources.Count -ne 16 -or $pin.tool_files.Count -ne 7 -or
        $record.solver_sha256 -ne $pin.solver_sha256) {
        throw 'Invalid candidate identity'
    }
    foreach ($entry in $pin.candidate_sources) { Confirm-Hash (Join-Path $VerusRoot $entry.path) $entry.sha256 }
    foreach ($entry in $pin.tool_files) { Confirm-Hash $entry.path $entry.sha256 }
    $identities = @($record.inputs | ForEach-Object { "$($_.path):$($_.sha256)" })
    if ($null -ne $common -and (Compare-Object $common $identities)) {
        throw 'Width-specific contract sources differ'
    }
    $common = $identities
    foreach ($entry in $record.inputs) { Confirm-Hash (Join-Path $repo $entry.path) $entry.sha256 }
    $verifiedCases = 0
    $semanticCases = 0
    $borrowCases = 0
    $hashes = 0
    foreach ($case in $record.cases) {
        $caseDirectory = Join-Path $directory $case.name
        Confirm-Hash (Join-Path $caseDirectory 'stdout.log') $case.stdout_sha256
        Confirm-Hash (Join-Path $caseDirectory 'stderr.log') $case.stderr_sha256
        Confirm-Hash (Join-Path $caseDirectory 'inputs.json') $case.inventory_sha256
        $inventory = @(Get-Content (Join-Path $caseDirectory 'inputs.json') -Raw | ConvertFrom-Json)
        if ($inventory.Count -ne 7 -or
            (Compare-Object @($record.inputs.path) @($inventory.path))) { throw 'Incorrect case inventory' }
        foreach ($entry in $inventory) {
            $path = Join-Path (Join-Path $caseDirectory 'source') $entry.path
            Confirm-Hash $path $entry.sha256
            $expected = [IO.File]::ReadAllText((Join-Path $repo $entry.path))
            if ($case.changed_file -and [IO.Path]::GetFileName($entry.path) -eq $case.changed_file) {
                $expected = $expected.Replace("`r`n", "`n")
                if ([regex]::Matches($expected, [regex]::Escape($case.from)).Count -ne 1) {
                    throw "Mutation anchor changed: $($case.name)"
                }
                $expected = $expected.Replace($case.from, $case.to)
            }
            if ([IO.Path]::GetFileName($entry.path) -eq 'Cargo.toml') {
                $expected = $expected.Replace('..\..\..\..\verus\source\vstd', "$VerusRoot\source\vstd")
            }
            if ([IO.File]::ReadAllText($path) -cne $expected) {
                throw "Unexpected source delta: $($case.name) $($entry.path)"
            }
            $hashes++
        }
        if ('--no-cheating' -notin $case.arguments -or
            '--verify-module' -in $case.arguments -or '--verify-function' -in $case.arguments) {
            throw 'Qualification used a focused selector'
        }
        $diagnostic = [IO.File]::ReadAllText((Join-Path $caseDirectory 'stderr.log'))
        if ($diagnostic -match 'not supported|resource limit') { throw 'Unsupported or exhausted control' }
        if ($case.name -in @('reuse-released-resource', 'reclaim-while-borrowed')) {
            $code = if ($case.name -eq 'reuse-released-resource') { 'error[E0382]' } else { 'error[E0505]' }
            if ($case.outcome -ne 'borrow-rejection' -or $case.exit -eq 0 -or
                -not $diagnostic.Contains($code)) { throw 'Wrong borrow-control outcome' }
            $borrowCases++
            continue
        }
        $result = (Get-Content (Join-Path $caseDirectory 'stdout.log') -Raw | ConvertFrom-Json).'verification-results'
        if (-not $result.'is-verifying-entire-crate' -or $result.'encountered-vir-error' -or
            $diagnostic -match 'error\[E\d+\]' -or
            $result.verified -ne $case.verified -or $result.errors -ne $case.errors) {
            throw 'Nonsemantic verification outcome'
        }
        if ($case.name -in @('baseline', 'equivalent-positive-size', 'borrow-ends-before-reclaim')) {
            if ($case.outcome -ne 'verified' -or $case.exit -ne 0 -or
                $case.verified -ne 22 -or $case.errors -ne 0 -or $case.runtime_exit -ne 0) {
                throw 'Positive contract case failed'
            }
            Confirm-Hash (Join-Path $caseDirectory 'runtime.log') $case.runtime_sha256
            $verifiedCases++
        } else {
            $count = if ($case.name -eq 'address-without-resource') { 22 } else { 21 }
            $expectedDiagnostic = switch ($case.name) {
                'missing-call-premise' { 'Call to non-static function fails to satisfy' }
                { $_ -in @('missing-result-resource', 'wrong-returned-extent', 'always-fail-success') } { 'postcondition not satisfied' }
                { $_ -in @('missing-retained-prefix', 'address-without-resource') } { 'assertion failed' }
                default { 'precondition not satisfied' }
            }
            if ($case.outcome -ne 'semantic-rejection' -or $case.exit -eq 0 -or
                $case.verified -ne $count -or $case.errors -ne 1 -or
                -not $diagnostic.Contains($expectedDiagnostic) -or
                -not $diagnostic.Contains($case.changed_file)) { throw 'Wrong semantic-control outcome' }
            $semanticCases++
        }
    }
    if ($verifiedCases -ne 3 -or $semanticCases -ne 10 -or $borrowCases -ne 2) {
        throw 'Incomplete contract controls'
    }
    [ordered]@{
        target = $target; positive_verified = 22; positive_cases = $verifiedCases
        semantic_rejections = $semanticCases; borrow_rejections = $borrowCases
        source_inputs = 7; reconciled_case_input_hashes = $hashes
        results_sha256 = (Get-FileHash (Join-Path $directory 'results.json')).Hash
    }
}
[ordered]@{
    scope = 'Conditional allocator model audit, not independent review or actual C callback linkage'
    runner_sha256 = (Get-FileHash $PSCommandPath).Hash; targets = @($summaries)
} | ConvertTo-Json -Depth 6 | Set-Content (Join-Path $EvidenceDirectory 'audit.json')
$summaries | Format-Table
