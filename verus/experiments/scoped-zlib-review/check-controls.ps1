param(
    [Parameter(Mandatory)][string]$AcceptanceDirectory,
    [Parameter(Mandatory)][string]$EvidenceDirectory,
    [string]$Solver = 'Q:\src\verus\source\z3.exe'
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
if (Test-Path -LiteralPath $EvidenceDirectory) { throw 'Refusing to overwrite evidence' }
$AcceptanceDirectory = (Resolve-Path -LiteralPath $AcceptanceDirectory).Path
$acceptancePath = Join-Path $AcceptanceDirectory 'results.json'
$acceptanceHash = (Get-FileHash -LiteralPath $acceptancePath).Hash
$accepted = Get-Content -LiteralPath $acceptancePath -Raw | ConvertFrom-Json -AsHashtable
$root = (Get-Content -LiteralPath (Join-Path $AcceptanceDirectory 'stdout.log') -Raw |
    ConvertFrom-Json -AsHashtable).'verification-results'
if ($accepted.verifier_exit -ne 0 -or $accepted.runtime_exit -ne 0 -or
    $accepted.focused -or $accepted.consumer_only -or $root.errors -ne 0 -or
    -not $root.'is-verifying-entire-crate' -or $accepted.rlimit -ne 40) {
    throw 'Successful unrestricted rlimit40 root required'
}
$inputsPath = Join-Path $AcceptanceDirectory 'inputs.json'
$inputsHash = (Get-FileHash -LiteralPath $inputsPath).Hash
$inputs = @(Get-Content -LiteralPath $inputsPath -Raw | ConvertFrom-Json -AsHashtable)
$runnerHash = (Get-FileHash -LiteralPath $PSCommandPath).Hash
function CheckAuthority {
    foreach ($tool in $accepted.tool_files) {
        if ((Get-FileHash -LiteralPath $tool.path).Hash -ne $tool.sha256) { throw "Tool drift: $($tool.path)" }
    }
    if ((Get-FileHash -LiteralPath $Solver).Hash -ne $accepted.solver_sha256 -or
        (Get-FileHash -LiteralPath $acceptancePath).Hash -ne $acceptanceHash -or
        (Get-FileHash -LiteralPath $inputsPath).Hash -ne $inputsHash -or
        (Get-FileHash -LiteralPath $PSCommandPath).Hash -ne $runnerHash) { throw 'Authority drift' }
    foreach ($entry in $inputs) {
        if ((Get-FileHash -LiteralPath (Join-Path $AcceptanceDirectory "source\$($entry.path)")).Hash -ne $entry.sha256) {
            throw "Source drift: $($entry.path)"
        }
    }
}
CheckAuthority
$verifier = @($accepted.tool_files | Where-Object { [IO.Path]::GetFileName($_.path) -eq 'verus.exe' })
if ($verifier.Count -ne 1) { throw 'Expected one verifier' }
$env:VERUS_Z3_PATH = $Solver
$env:RUSTUP_TOOLCHAIN = '1.100.0-x86_64-pc-windows-msvc'
$env:VERUS_ROOT = Join-Path $AcceptanceDirectory 'tool-libraries'
Remove-Item Env:\VARGO_TARGET_DIR -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Path $EvidenceDirectory | Out-Null
Copy-Item -LiteralPath $PSCommandPath -Destination $EvidenceDirectory
$decoder = 'stored_stream_cases::stored_decoder_state_cases'
$pairs = @(
    @('reader-fill', 'zlib-rs\src\inflate\bitreader\owned.rs', 'bitreader_owned', '*fill_bits', 1,
        'if self.bits_used as usize >= target {',
        'if self.bits_used as usize >= (target) {',
        'if true {', 'postcondition not satisfied'),
    @('reader-need', 'zlib-rs\src\inflate\bitreader\owned.rs', 'bitreader_owned', '*need_bits', 1,
        'if self.fill_bits(n) {', 'if self.fill_bits((n)) {',
        'if self.fill_bits(0) {', 'postcondition not satisfied')
)
if ($accepted.target -eq 'i686-pc-windows-msvc') {
    $pairs += @(
        @('header-mode', 'verus\experiments\stored_decoder_state_cases.rs', $decoder, 'reject_zlib_header', 3,
            'let code = stream.state.publish_dispatch(Mode::Bad, code);',
            'let code = stream.state.publish_dispatch((Mode::Bad), code);',
            'let code = stream.state.publish_dispatch(Mode::Head, code);', 'postcondition not satisfied'),
        @('header-message', 'verus\experiments\stored_decoder_state_cases.rs', $decoder, 'reject_zlib_header', 3,
            'Err(message) => stream.state.bad(message),',
            'Err(message) => stream.state.bad((message)),',
            'Err(message) => stream.state.bad("wrong header error\0"),', 'postcondition not satisfied'),
        @('header-output', 'verus\experiments\stored_decoder_state_cases.rs', $decoder, 'reject_zlib_header', 3,
            'let previous = stream.state.install_call_output(output, len, capacity);',
            'let previous = stream.state.install_call_output((output), len, capacity);',
            "let previous = stream.state.install_call_output(output, len, capacity);`n    stream.state.writer.push(0);",
            'precondition not satisfied'),
        @('slot-write', 'verus\experiments\stored_state_slot_cases.rs', "$decoder`::stored_state_slot_cases",
            'construct_and_reclaim_rejected_zlib_header', 4,
            'ptr_mut_write(typed_ptr, Tracked(&mut state_owner), initial_state);',
            'ptr_mut_write((typed_ptr), Tracked(&mut state_owner), initial_state);',
            'ptr_mut_write(typed_ptr.wrapping_add(1), Tracked(&mut state_owner), initial_state);',
            'precondition not satisfied'),
        @('slot-message', 'verus\experiments\stored_state_slot_cases.rs', "$decoder`::stored_state_slot_cases",
            'construct_and_reclaim_rejected_zlib_header', 4,
            'message = state.error_message;', 'message = (state.error_message);',
            'message = None;', 'postcondition not satisfied'),
        @('allocation-failure', 'verus\experiments\stored_allocator_cases.rs',
            "$decoder`::stored_output_schedule_cases::stored_allocator_cases", 'allocated_rejected_zlib_header', 1,
            'code: ReturnCode::MemError, metadata: None', 'code: (ReturnCode::MemError), metadata: None',
            'code: ReturnCode::DataError, metadata: None', 'postcondition not satisfied'),
        @('allocation-release', 'verus\experiments\stored_allocator_cases.rs',
            "$decoder`::stored_output_schedule_cases::stored_allocator_cases", 'allocated_rejected_zlib_header', 1,
            'base: block.base,', 'base: (block.base),', 'base: block.ptr,', 'precondition not satisfied'),
        @('retry-message', 'verus\experiments\stored_decoder_state_cases.rs', $decoder, 'retry_bad_zlib_stream', 2,
            'let code = stream.state.bad("repeated call with bad state\0");',
            'let code = stream.state.bad(("repeated call with bad state\0"));',
            'let code = stream.state.bad("incorrect header check\0");', 'postcondition not satisfied'),
        @('retry-status', 'verus\experiments\stored_decoder_state_cases.rs', $decoder, 'retry_bad_zlib_stream', 2,
            'let code = stream.finish_status(code, flush, consumed, written);',
            'let code = stream.finish_status((code), flush, consumed, written);',
            'let code = stream.finish_status(crate::ReturnCode::Ok, flush, consumed, written);',
            'postcondition not satisfied'),
        @('retry-execution', 'verus\experiments\stored_state_slot_cases.rs', "$decoder`::stored_state_slot_cases",
            'construct_and_reclaim_rejected_zlib_header', 4,
            'let code = if retry {', 'let code = if (retry) {', 'let code = if false {',
            'postcondition not satisfied'),
        @('valid-member-failure', 'verus\experiments\stored_allocator_cases.rs',
            "$decoder`::stored_output_schedule_cases::stored_allocator_cases", 'allocated_zlib_headers', 1,
            'code: ReturnCode::MemError, metadata: None', 'code: (ReturnCode::MemError), metadata: None',
            'code: ReturnCode::DataError, metadata: None', 'postcondition not satisfied'),
        @('valid-member-result', 'verus\experiments\stored_allocator_cases.rs',
            "$decoder`::stored_output_schedule_cases::stored_allocator_cases", 'allocated_zlib_headers', 1,
            'code: result.3.0, metadata: Some(result.3),', 'code: (result.3.0), metadata: Some(result.3),',
            'code: ReturnCode::Ok, metadata: Some(result.3),', 'postcondition not satisfied')
    )
}
$results = foreach ($pair in $pairs) {
    if ($pair.Count -ne 9) { throw 'Malformed mutation tuple' }
    $text = [IO.File]::ReadAllText((Join-Path $AcceptanceDirectory "source\$($pair[1])")).Replace("`r`n", "`n")
    $name = $pair[3].TrimStart('*')
    $match = [regex]::Match($text, "(?m)^(?<indent> *)(?:pub(?:\(super\))? )?fn $name\b")
    if (-not $match.Success) { throw "Missing function $name" }
    $end = [regex]::Match($text.Substring($match.Index), "(?m)^$($match.Groups['indent'].Value)}")
    if (-not $end.Success) { throw "Missing function end $name" }
    $body = $text.Substring($match.Index, $end.Index + $end.Length)
    if ([regex]::Matches($body, [regex]::Escape($pair[5])).Count -ne 1) { throw "Nonunique anchor $name" }
    foreach ($kind in @('equivalent', 'wrong')) {
        $replacement = if ($kind -eq 'equivalent') { $pair[6] } else { $pair[7] }
        if ($replacement -ceq $pair[5]) { throw 'Unchanged mutation' }
        $caseName = "$kind-$($pair[0])"
        $directory = Join-Path $EvidenceDirectory $caseName
        New-Item -ItemType Directory -Path $directory | Out-Null
        $source = Join-Path $directory 'source'
        Copy-Item -LiteralPath (Join-Path $AcceptanceDirectory 'source') -Destination $source -Recurse
        $changed = $text.Substring(0, $match.Index) + $body.Replace($pair[5], $replacement) +
            $text.Substring($match.Index + $body.Length)
        [IO.File]::WriteAllText((Join-Path $source $pair[1]), $changed)
        $inventory = @($inputs | ForEach-Object {
            $hash = (Get-FileHash -LiteralPath (Join-Path $source $_.path)).Hash
            if ($_.path -ne $pair[1] -and $hash -ne $_.sha256) { throw 'Unrelated source mutation' }
            [ordered]@{ path = $_.path; sha256 = $hash }
        })
        $inventory | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath (Join-Path $directory 'inputs.json')
        $arguments = @((Join-Path $source 'verus\lib.rs'), '--output-json', '--edition=2021',
            '--num-threads', '2', '--rlimit', '40', '--target', $accepted.target,
            '--verify-only-module', $pair[2], '--verify-function', $pair[3], '--cfg', 'feature="std"')
        $stdout = Join-Path $directory 'stdout.log'
        $stderr = Join-Path $directory 'stderr.log'
        & $verifier[0].path @arguments 1> $stdout 2> $stderr
        $code = $LASTEXITCODE
        $verification = (Get-Content -LiteralPath $stdout -Raw | ConvertFrom-Json -AsHashtable).'verification-results'
        $diagnostic = [IO.File]::ReadAllText($stderr)
        if ($verification.'is-verifying-entire-crate' -or $verification.'encountered-vir-error' -or
            $diagnostic -match 'error\[E\d+\]|resource limit|not supported|panicked') { throw "Nonsemantic failure: $caseName" }
        if ($kind -eq 'equivalent') {
            if ($code -ne 0 -or $verification.errors -ne 0 -or $verification.verified -ne $pair[4]) {
                throw "Equivalent failed: $caseName"
            }
        } elseif ($code -eq 0 -or $verification.errors -ne 1 -or $verification.verified -ne ($pair[4] - 1) -or
            -not $diagnostic.Contains($pair[8]) -or -not $diagnostic.Contains([IO.Path]::GetFileName($pair[1]))) {
            throw "Expected semantic rejection missing: $caseName"
        }
        foreach ($entry in $inventory) {
            if ((Get-FileHash -LiteralPath (Join-Path $source $entry.path)).Hash -ne $entry.sha256) { throw 'Control drift' }
        }
        Write-Host "$caseName : $($verification.verified)/$($verification.errors)"
        [ordered]@{ name = $caseName; verified = $verification.verified; errors = $verification.errors
            exit = $code; arguments = $arguments; diagnostic = if ($kind -eq 'wrong') { $pair[8] } else { '' }
            stdout_sha256 = (Get-FileHash -LiteralPath $stdout).Hash
            stderr_sha256 = (Get-FileHash -LiteralPath $stderr).Hash }
    }
}
CheckAuthority
[ordered]@{
    scope = 'scoped-zlib-and-error-retry-controls-not-cumulative-audit'
    target = $accepted.target; acceptance_sha256 = $acceptanceHash; inputs_sha256 = $inputsHash
    runner_sha256 = $runnerHash; controls = @($results)
} | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath (Join-Path $EvidenceDirectory 'results.json')
exit 0
