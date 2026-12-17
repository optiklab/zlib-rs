$ErrorActionPreference = 'Stop'
$tokens = $null
$errors = $null
$ast = [Management.Automation.Language.Parser]::ParseFile(
    (Join-Path $PSScriptRoot 'verify-slice-writer.ps1'), [ref]$tokens, [ref]$errors)
if ($errors.Count -ne 0) { throw 'Candidate runner has parse errors' }
$definition = $ast.Find({
    param($node)
    $node -is [Management.Automation.Language.FunctionDefinitionAst] -and
        $node.Name -eq 'Get-CandidateGitState'
}, $true)
if ($null -eq $definition) { throw 'Candidate Git-state helper not found' }
. ([scriptblock]::Create($definition.Extent.Text))

function git {
    if ('rev-parse' -in $args) {
        $global:LASTEXITCODE = $script:case.RevisionExit
        $script:case.Revision
    } elseif ('status' -in $args) {
        $global:LASTEXITCODE = $script:case.StatusExit
        $script:case.Status
    } else {
        throw 'Unexpected mocked Git invocation'
    }
}

$revision = 'bb65579233a294e19c1fea003f22c324bc8f498a'
$cases = @(
    @{ Name = 'clean'; Revision = $revision; RevisionExit = 0; StatusExit = 0; Status = @(); Dirty = $false },
    @{ Name = 'dirty'; Revision = $revision; RevisionExit = 0; StatusExit = 0; Status = @(' M source\vstd\vstd.rs'); Dirty = $true },
    @{ Name = 'revision-failure'; Revision = $revision; RevisionExit = 1; StatusExit = 0; Status = @(); Error = 'Cannot determine candidate Git revision' },
    @{ Name = 'empty-revision'; Revision = ''; RevisionExit = 0; StatusExit = 0; Status = @(); Error = 'Cannot determine candidate Git revision' },
    @{ Name = 'status-failure'; Revision = $revision; RevisionExit = 0; StatusExit = 1; Status = @(); Error = 'Cannot determine candidate Git worktree status' }
)
foreach ($script:case in $cases) {
    $result = $null
    $failure = $null
    try { $result = Get-CandidateGitState 'unused-mocked-root' }
    catch { $failure = $_.Exception.Message }
    if ($case.ContainsKey('Error')) {
        if ($failure -ne $case.Error -or $null -ne $result) {
            throw "Expected fail-closed result missing: $($case.Name)"
        }
    } elseif ($failure -or $result.revision -ne $revision -or $result.dirty -ne $case.Dirty) {
        throw "Incorrect Git state: $($case.Name)"
    }
    Write-Output "$($case.Name): passed"
}
exit 0
