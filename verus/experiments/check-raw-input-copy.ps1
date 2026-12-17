param(
    [Parameter(Mandatory)][string]$VerusRoot,
    [Parameter(Mandatory)][string]$BuildDirectory,
    [Parameter(Mandatory)][string]$Solver,
    [Parameter(Mandatory)][string]$EvidenceDirectory,
    [switch]$WindowInput,
    [switch]$WindowOutput,
    [switch]$InputTail
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
if ($InputTail) { $WindowOutput = $true }
if ($WindowOutput) { $WindowInput = $true }
$repo = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
$VerusRoot = (Resolve-Path -LiteralPath $VerusRoot).Path
$BuildDirectory = (Resolve-Path -LiteralPath $BuildDirectory).Path
$Solver = (Resolve-Path -LiteralPath $Solver).Path
$EvidenceDirectory = [IO.Path]::GetFullPath($EvidenceDirectory)
if (Test-Path -LiteralPath $EvidenceDirectory) { throw 'Refusing to overwrite raw-input evidence' }
New-Item -ItemType Directory -Path $EvidenceDirectory | Out-Null
Copy-Item -LiteralPath $PSCommandPath -Destination $EvidenceDirectory
$runnerHash = (Get-FileHash -LiteralPath $PSCommandPath).Hash
$sources = [ordered]@{
    encoder_match_prefix_specs = 'specs\encoder_match_prefix.rs'
    window_read = 'zlib-rs\src\deflate\window_read.rs'
    raw_input = 'zlib-rs\src\deflate\raw_input.rs'
    raw_input_copy_cases = 'verus\experiments\raw_input_copy_cases.rs'
}
if ($WindowInput) {
    $sources.crc_word_specs = 'specs\crc_word.rs'
    $sources.literal_output_specs = 'specs\literal_output.rs'
    $sources.match_copy_specs = 'specs\match_copy.rs'
    $sources.match_copy_proofs = 'proofs\match_copy.rs'
    $sources.encoder_match_prefix_proofs = 'proofs\encoder_match_prefix.rs'
    $sources.tree_parameters = 'zlib-rs\src\deflate\tree_parameters.rs'
    $sources.window_slide = 'zlib-rs\src\deflate\window_slide.rs'
    $sources.weak_slice = 'zlib-rs\src\weak_slice\parts.rs'
    $sources.encoder_window_owned = 'zlib-rs\src\deflate\window\owned.rs'
    $sources.encoder_window_raw_input = 'zlib-rs\src\deflate\window\raw_input.rs'
    $sources.raw_window_input_cases = 'verus\experiments\raw_window_input_cases.rs'
}
if ($WindowOutput) {
    $sources.output_cursor = 'zlib-rs\src\deflate\output_cursor.rs'
    $sources.encoder_window_raw_output = 'zlib-rs\src\deflate\window\raw_output.rs'
}
if ($InputTail) {
    $sources.input_tail = 'zlib-rs\src\deflate\input_tail.rs'
    $sources.encoder_window_input_tail = 'zlib-rs\src\deflate\window\input_tail.rs'
}
$snapshot = Join-Path $EvidenceDirectory 'sources'
New-Item -ItemType Directory -Path $snapshot | Out-Null
$sourceHashes = @($sources.GetEnumerator() | ForEach-Object {
    $path = Join-Path $repo $_.Value
    Copy-Item -LiteralPath $path -Destination (Join-Path $snapshot "$($_.Key).rs")
    [ordered]@{ path = $path; sha256 = (Get-FileHash -LiteralPath $path).Hash }
})
$baselinePath = Join-Path $repo 'verus\evidence\2026-11-27-input-accounting\full-x64\results.json'
$baseline = Get-Content -LiteralPath $baselinePath -Raw | ConvertFrom-Json
$candidateSources = @($baseline.candidate_sources | ForEach-Object {
    $path = Join-Path $VerusRoot $_.path
    $hash = (Get-FileHash -LiteralPath $path).Hash
    if ($_.path -notin @('source\vstd\raw_slice.rs', 'source\rust_verify_test\tests\raw_slices.rs') -and
        $hash -ne $_.sha256) { throw "Unexpected candidate change: $($_.path)" }
    $destination = Join-Path (Join-Path $EvidenceDirectory 'candidate-sources') $_.path
    New-Item -ItemType Directory -Path (Split-Path $destination) -Force | Out-Null
    Copy-Item -LiteralPath $path -Destination $destination
    [ordered]@{ path = $path; sha256 = $hash }
})
$cases = @(
    @{ name = 'positive'; verified = 5; errors = 0 },
    @{ name = 'equivalent-copy-count'; verified = 5; errors = 0; file = 'raw_input';
       before = "            len,`n"; after = "            len + 0,`n" },
    @{ name = 'lost-copy'; verified = 4; errors = 1; file = 'raw_input';
       diagnostic = 'postcondition not satisfied';
       before = "            len,`n"; after = "            0,`n" },
    @{ name = 'lost-input-settlement'; verified = 4; errors = 1; file = 'raw_input_copy_cases';
       diagnostic = 'postcondition not satisfied';
       before = '    crate::window_read::advance(next, total, len);'; after = '' },
    @{ name = 'wrong-source-offset'; verified = 4; errors = 1; file = 'raw_input_copy_cases';
       diagnostic = 'precondition not satisfied';
       before = '        Ghost(source_start),'; after = '        Ghost(source_start + 1),' }
)
if ($WindowInput) {
    foreach ($case in $cases) { $case.verified = 75 - $case.errors }
    $cases += @(
        @{ name = 'lost-window-copy'; verified = 74; errors = 1; file = 'encoder_window_raw_input';
           diagnostic = 'assertion failed';
           before = "                end - start,`n"; after = "                0,`n" },
        @{ name = 'wrong-window-offset'; verified = 74; errors = 1; file = 'encoder_window_raw_input';
           diagnostic = 'precondition not satisfied';
           before = '                verus_exec_expr!(Ghost(start as nat)),';
           after = '                verus_exec_expr!(Ghost(end as nat)),' },
        @{ name = 'lost-window-settlement'; verified = 74; errors = 1; file = 'raw_window_input_cases';
           diagnostic = 'postcondition not satisfied';
           before = '    crate::window_read::advance(next, total, len);'; after = '' }
    )
}
if ($WindowOutput) {
    foreach ($case in $cases) { $case.verified = 77 - $case.errors }
    $cases += @(
        @{ name = 'lost-window-output-copy'; verified = 76; errors = 1; file = 'encoder_window_raw_output';
           diagnostic = 'postcondition not satisfied';
           before = "                end - start,`n"; after = "                0,`n" },
        @{ name = 'lost-window-output-settlement'; verified = 76; errors = 1; file = 'encoder_window_raw_output';
           diagnostic = 'postcondition not satisfied';
           before = '        output_cursor::advance(next, total, available, end - start);'; after = '' },
        @{ name = 'lost-output-availability'; verified = 76; errors = 1; file = 'output_cursor';
           diagnostic = 'postcondition not satisfied';
           before = '    *available = available.wrapping_sub(count as core::ffi::c_uint);'; after = '' }
    )
}
if ($InputTail) {
    foreach ($case in $cases) { $case.verified = 79 - $case.errors }
    $cases += @(
        @{ name = 'forward-input-tail'; verified = 78; errors = 1; file = 'input_tail';
           diagnostic = 'postcondition not satisfied';
           before = '    let backwards = 0usize.wrapping_sub(count);';
           after = '    let backwards = count;' },
        @{ name = 'lost-input-tail-copy'; verified = 78; errors = 1; file = 'encoder_window_input_tail';
           diagnostic = 'postcondition not satisfied';
           before = '                offset..offset + count,'; after = '                offset..offset,' },
        @{ name = 'wrong-input-tail-position'; verified = 78; errors = 1; file = 'encoder_window_input_tail';
           diagnostic = 'precondition not satisfied';
           before = '                verus_exec_expr!(Ghost((position@ - count) as nat)),';
           after = '                verus_exec_expr!(Ghost(position@)),' }
    )
}
$env:RUSTUP_TOOLCHAIN = '1.100.0-x86_64-pc-windows-msvc'
$env:VERUS_Z3_PATH = $Solver
$verifier = Join-Path $BuildDirectory 'release\verus.exe'
$results = foreach ($target in @('x86_64-pc-windows-msvc', 'i686-pc-windows-msvc')) {
    $env:VERUS_ROOT = if ($target -eq 'i686-pc-windows-msvc') {
        Join-Path $BuildDirectory "$target\release"
    } else { Join-Path $BuildDirectory 'release' }
    $toolPaths = @($verifier, (Join-Path $BuildDirectory 'release\rust_verify.exe'), $Solver)
    foreach ($name in @('vstd.vir', 'libvstd.rlib', 'libverus_builtin.rlib',
        'verus_builtin_macros.dll', 'verus_state_machines_macros.dll')) {
        $toolPaths += Join-Path $env:VERUS_ROOT $name
    }
    $toolHashes = @($toolPaths | ForEach-Object {
        [ordered]@{ path = $_; sha256 = (Get-FileHash -LiteralPath $_).Hash }
    })
    foreach ($case in $cases) {
        $directory = Join-Path $EvidenceDirectory "$target-$($case.name)"
        New-Item -ItemType Directory -Path $directory | Out-Null
        $root = "#![feature(proc_macro_hygiene)]`n#![feature(cfg_eval)]`n"
        foreach ($module in $sources.Keys) {
            $text = [IO.File]::ReadAllText((Join-Path $snapshot "$module.rs")).Replace("`r`n", "`n")
            if ($case.file -eq $module) {
                if ([regex]::Matches($text, [regex]::Escape($case.before)).Count -ne 1) {
                    throw "Mutation must match exactly once: $($case.name)"
                }
                $text = $text.Replace($case.before, $case.after)
            }
            [IO.File]::WriteAllText((Join-Path $directory "$module.rs"), $text)
            if ($module -notin @('encoder_window_owned', 'encoder_window_raw_input',
                'encoder_window_raw_output', 'encoder_window_input_tail')) {
                $root += "mod $module;`n"
            }
        }
        if ($WindowInput) {
            $root += "mod encoder_window {`ninclude!(`"encoder_window_owned.rs`");`n"
            $root += "#[path = r`"$(Join-Path $directory 'encoder_window_raw_input.rs')`"]`nmod raw_input;`n"
            if ($WindowOutput) {
                $root += "#[path = r`"$(Join-Path $directory 'encoder_window_raw_output.rs')`"]`nmod raw_output;`n"
            }
            if ($InputTail) {
                $root += "#[path = r`"$(Join-Path $directory 'encoder_window_input_tail.rs')`"]`nmod input_tail;`n"
            }
            $root += "}`n"
        }
        $input = Join-Path $directory 'lib.rs'
        [IO.File]::WriteAllText($input, $root)
        $inputs = @(Get-ChildItem -LiteralPath $directory -File -Filter '*.rs' | ForEach-Object {
            [ordered]@{ path = $_.FullName; sha256 = (Get-FileHash -LiteralPath $_.FullName).Hash }
        })
        $stdout = Join-Path $directory 'stdout.log'
        $stderr = Join-Path $directory 'stderr.log'
        $arguments = @($input, '--edition=2021', '--crate-type', 'lib', '--target', $target,
            '--no-cheating', '--output-json', '--rlimit', '40', '--num-threads', '2')
        & $verifier @arguments 1> $stdout 2> $stderr
        $code = $LASTEXITCODE
        $diagnostic = [IO.File]::ReadAllText($stderr)
        $result = (Get-Content -LiteralPath $stdout -Raw | ConvertFrom-Json).'verification-results'
        if (-not $result.'is-verifying-entire-crate' -or $result.'encountered-vir-error' -or
            $diagnostic -match 'error\[E\d+\]|resource limit|not supported' -or
            $result.verified -ne $case.verified -or $result.errors -ne $case.errors -or
            (($code -eq 0) -ne ($case.errors -eq 0))) {
            throw "Unexpected raw-input result: $target $($case.name)"
        }
        if ($case.errors -gt 0 -and
            (-not $diagnostic.Contains($case.diagnostic) -or
             -not $diagnostic.Contains("$($case.file).rs:"))) {
            throw "Missing semantic rejection: $($case.name)"
        }
        foreach ($entry in @($sourceHashes) + @($candidateSources) + @($toolHashes) + @($inputs)) {
            if ((Get-FileHash -LiteralPath $entry.path).Hash -ne $entry.sha256) {
                throw "Source/tool/input changed during verification: $($entry.path)"
            }
        }
        if ((Get-FileHash -LiteralPath $PSCommandPath).Hash -ne $runnerHash) {
            throw 'Raw-input runner changed during verification'
        }
        Write-Host "$target $($case.name): $($result.verified)/$($result.errors)"
        [ordered]@{
            target = $target; name = $case.name; arguments = $arguments; exit = $code
            verified = $result.verified; errors = $result.errors
            expected_diagnostic = $case.diagnostic
            inputs = $inputs; tool_files = $toolHashes
            stdout_sha256 = (Get-FileHash -LiteralPath $stdout).Hash
            stderr_sha256 = (Get-FileHash -LiteralPath $stderr).Hash
        }
    }
}
[ordered]@{
    scope = if ($InputTail) {
        'Conditional raw input/output/history-tail root and dependencies, not State or whole-library verification'
    } elseif ($WindowOutput) {
        'Conditional direct/Window input and output root and dependencies, not State or whole-library verification'
    } elseif ($WindowInput) {
        'Conditional direct/Window raw-input root and dependencies, not State or whole-library verification'
    } else {
        'Five-function conditional raw-copy/input-accounting root, not State or whole-library verification'
    }
    window_input = [bool]$WindowInput
    window_output = [bool]$WindowOutput
    input_tail = [bool]$InputTail
    trusted_model_review = 'pending'
    runner_sha256 = $runnerHash
    baseline_sha256 = (Get-FileHash -LiteralPath $baselinePath).Hash
    source_files = $sourceHashes; candidate_sources = $candidateSources; cases = @($results)
} | ConvertTo-Json -Depth 7 | Set-Content -LiteralPath (Join-Path $EvidenceDirectory 'results.json')
exit 0
