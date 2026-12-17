param(
    [string]$VerusRoot = 'Q:\src\verus',
    [string]$BuildDirectory,
    [string]$TargetDirectory,
    [Parameter(Mandatory)]
    [string]$Solver,
    [string]$Module = 'writer_owned',
    [string]$Function,
    [switch]$WindowOwner,
    [switch]$GzipStrings,
    [switch]$HeaderStorage,
    [switch]$AllocationCallbackProbe,
    [switch]$RawInputCopy,
    [switch]$SpinoffAll,
    [ValidateSet('x86_64-pc-windows-msvc', 'i686-pc-windows-msvc')]
    [string]$Target = 'x86_64-pc-windows-msvc'
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
if ($RawInputCopy -and ($WindowOwner -or $GzipStrings -or $HeaderStorage -or $AllocationCallbackProbe)) {
    throw 'RawInputCopy selects a minimal independent root; do not combine root selectors'
}
$repo = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
$verus = Join-Path $repo 'verus'
$rootSelection = [Text.Encoding]::UTF8.GetBytes("$Module`n$Function`n$WindowOwner`n$GzipStrings`n$HeaderStorage`n$AllocationCallbackProbe`n$RawInputCopy`n$SpinoffAll`n$Target`n$VerusRoot")
if ($RawInputCopy) { $rootSelection += [Text.Encoding]::UTF8.GetBytes("`nminimal-raw-input-v1") }
$rootHash = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($rootSelection)).Substring(0, 16)
$generated = Join-Path $verus "target\writer-owner-dev-$rootHash"
New-Item -ItemType Directory -Force -Path $generated | Out-Null
$manifest = [IO.File]::ReadAllText((Join-Path $PSScriptRoot 'writer-owner\Cargo.toml'))
$manifest = $manifest.Replace("path = '..\..\target\writer-owner-dev\lib.rs'", "path = 'lib.rs'").
    Replace("path = '..\..\..\..\verus\source\vstd'", "path = '$(Join-Path $VerusRoot 'source\vstd')'")
$manifestPath = Join-Path $generated 'Cargo.toml'
[IO.File]::WriteAllText($manifestPath, $manifest)
$root = [IO.File]::ReadAllText((Join-Path $verus 'lib.rs'))
$root = [regex]::Replace($root, '#\[path = "([^"]+)"\]', {
    param($match)
    $path = [IO.Path]::GetFullPath((Join-Path $verus $match.Groups[1].Value))
    '#[path = r"' + $path + '"]'
})
$root = $root.Replace('mod crc32;', "#[path = r`"$(Join-Path $verus 'crc32.rs')`"]`nmod crc32;")
foreach ($modulePath in @(
    @('cpu_features', 'zlib-rs\src\cpu_features.rs'),
    @('weak_slice', 'zlib-rs\src\weak_slice\parts.rs'),
    @('writer_owned', 'zlib-rs\src\inflate\writer\owned.rs'),
    @('window_owned', 'zlib-rs\src\inflate\window\owned.rs'),
    @('writer_owner_cases', 'verus\experiments\writer_owner_cases.rs')
)) {
    $root += "`n#[path = r`"$(Join-Path $repo $modulePath[1])`"]`nmod $($modulePath[0]);`n"
}
if ($WindowOwner) {
    $root += "`n#[path = r`"$(Join-Path $repo 'verus\experiments\window_owner_cases.rs')`"]`nmod window_owner_cases;`n"
}
if ($AllocationCallbackProbe) {
    $root += "`n#[path = r`"$(Join-Path $repo 'verus\experiments\allocation_callback_probe.rs')`"]`nmod allocation_callback_probe;`n"
}
if ($Module -eq 'stored_direct_header_cases') {
    $root += "`n#[path = r`"$(Join-Path $repo 'verus\experiments\stored_direct_header_cases.rs')`"]`nmod stored_direct_header_cases;`n"
}
if ($Module -eq 'stored_state_cases' -or $Module.StartsWith('stored_state_cases::')) {
    $root += "`n#[path = r`"$(Join-Path $repo 'zlib-rs\src\c_api\header.rs')`"]`nmod c_api;`n"
    $root += "`n#[path = r`"$(Join-Path $repo 'verus\experiments\stored_state_cases.rs')`"]`nmod stored_state_cases;`n"
}
if ($Module -eq 'stored_history_cases' -or $Module.StartsWith('stored_history_cases::') -or
    $Module -eq 'stored_stream_cases' -or $Module.StartsWith('stored_stream_cases::') -or
    $Module -eq 'raw_window_input_cases') {
    $streamCase = $Module -eq 'stored_stream_cases' -or $Module.StartsWith('stored_stream_cases::') -or
        $Module -eq 'raw_window_input_cases'
    $caseName = if ($streamCase) { 'stored_stream_cases' } else { 'stored_history_cases' }
    $cApiPath = if ($streamCase) { 'verus\c_api.rs' } else { 'zlib-rs\src\c_api\header.rs' }
    $windowPattern = '(?m)#\[path = r"[^"]+"\]\r?\nmod encoder_window_owned;'
    if ([regex]::Matches($root, $windowPattern).Count -ne 1) {
        throw 'Expected one encoder Window module for State history assembly'
    }
    $windowRoot = "mod encoder_window_owned {`ninclude!(r`"$(Join-Path $repo 'zlib-rs\src\deflate\window\owned.rs')`");`n"
    foreach ($child in @('raw_input', 'input_tail')) {
        $windowRoot += "#[path = r`"$(Join-Path $repo "zlib-rs\src\deflate\window\$child.rs")`"]`nmod $child;`n"
    }
    if ($streamCase) {
        $windowRoot += "#[path = r`"$(Join-Path $repo 'zlib-rs\src\deflate\window\raw_output.rs')`"]`nmod raw_output;`n"
    }
    $windowRoot += "}`n"
    $root = [regex]::Replace($root, $windowPattern, $windowRoot)
    foreach ($modulePath in @(
        @('raw_input', 'zlib-rs\src\deflate\raw_input.rs'),
        @('input_tail', 'zlib-rs\src\deflate\input_tail.rs'),
        @('c_api', $cApiPath),
        @($caseName, "verus\experiments\$caseName.rs")
    )) {
        $root += "`n#[path = r`"$(Join-Path $repo $modulePath[1])`"]`nmod $($modulePath[0]);`n"
    }
    if ($streamCase) {
        $root += "`n#[path = r`"$(Join-Path $repo 'zlib-rs\src\allocate\callbacks.rs')`"]`nmod allocate;`n"
        $root += "`n#[path = r`"$(Join-Path $repo 'zlib-rs\src\deflate\output_cursor.rs')`"]`nmod output_cursor;`n"
        $root += "`nuse encoder_window_owned as encoder_window;`n"
        foreach ($case in @('raw_input_copy_cases', 'raw_window_input_cases')) {
            $root += "`n#[path = r`"$(Join-Path $PSScriptRoot "$case.rs")`"]`nmod $case;`n"
        }
    }
}
if ($Module -eq 'stored_state_probe') {
    $root = "#![feature(proc_macro_hygiene)]`n#![feature(cfg_eval)]`n"
    $root += "`n#[path = r`"$(Join-Path $repo 'verus\experiments\stored_state_probe.rs')`"]`nmod stored_state_probe;`n"
}
if ($RawInputCopy) {
    $root = "#![feature(proc_macro_hygiene)]`n#![feature(cfg_eval)]`n"
    $root += "`n#[path = r`"$(Join-Path $repo 'specs\encoder_match_prefix.rs')`"]`nmod encoder_match_prefix_specs;`n"
    $root += "`n#[path = r`"$(Join-Path $repo 'zlib-rs\src\deflate\window_read.rs')`"]`nmod window_read;`n"
    $root += "`n#[path = r`"$(Join-Path $repo 'zlib-rs\src\deflate\raw_input.rs')`"]`nmod raw_input;`n"
    $root += "`n#[path = r`"$(Join-Path $repo 'verus\experiments\raw_input_copy_cases.rs')`"]`nmod raw_input_copy_cases;`n"
    if ($Module -eq 'output_cursor' -or $Module.StartsWith('encoder_window::raw_output')) {
        $root += "`n#[path = r`"$(Join-Path $repo 'zlib-rs\src\deflate\output_cursor.rs')`"]`nmod output_cursor;`n"
    }
    if ($Module -eq 'input_tail' -or $Module.StartsWith('encoder_window::input_tail')) {
        $root += "`n#[path = r`"$(Join-Path $repo 'zlib-rs\src\deflate\input_tail.rs')`"]`nmod input_tail;`n"
    }
    if ($Module -eq 'raw_window_input_cases' -or
        $Module -eq 'encoder_window' -or $Module.StartsWith('encoder_window::')) {
        foreach ($modulePath in @(
            @('crc_word_specs', 'specs\crc_word.rs'),
            @('literal_output_specs', 'specs\literal_output.rs'),
            @('match_copy_specs', 'specs\match_copy.rs'),
            @('match_copy_proofs', 'proofs\match_copy.rs'),
            @('encoder_match_prefix_proofs', 'proofs\encoder_match_prefix.rs'),
            @('tree_parameters', 'zlib-rs\src\deflate\tree_parameters.rs'),
            @('window_slide', 'zlib-rs\src\deflate\window_slide.rs'),
            @('weak_slice', 'zlib-rs\src\weak_slice\parts.rs')
        )) {
            $root += "`n#[path = r`"$(Join-Path $repo $modulePath[1])`"]`nmod $($modulePath[0]);`n"
        }
        $root += "`nmod encoder_window {`ninclude!(r`"$(Join-Path $repo 'zlib-rs\src\deflate\window\owned.rs')`");`n"
        $root += "#[path = r`"$(Join-Path $repo 'zlib-rs\src\deflate\window\raw_input.rs')`"]`nmod raw_input;`n"
        if ($Module.StartsWith('encoder_window::raw_output')) {
            $root += "#[path = r`"$(Join-Path $repo 'zlib-rs\src\deflate\window\raw_output.rs')`"]`nmod raw_output;`n"
        }
        if ($Module.StartsWith('encoder_window::input_tail')) {
            $root += "#[path = r`"$(Join-Path $repo 'zlib-rs\src\deflate\window\input_tail.rs')`"]`nmod input_tail;`n"
        }
        $root += "}`n"
        $root += "`n#[path = r`"$(Join-Path $repo 'verus\experiments\raw_window_input_cases.rs')`"]`nmod raw_window_input_cases;`n"
    }
}
if ($GzipStrings) {
    $root += "`n#[path = r`"$(Join-Path $repo 'verus\experiments\gzip_string_cases.rs')`"]`nmod gzip_string_cases;`n"
}
if ($HeaderStorage) {
    $root += "`n#[path = r`"$(Join-Path $repo 'verus\experiments\header_storage_cases.rs')`"]`nmod header_storage_cases;`n"
}
[IO.File]::WriteAllText((Join-Path $generated 'lib.rs'), $root)
if (-not $BuildDirectory) { $BuildDirectory = Join-Path $VerusRoot 'source\target-verus' }
$bin = Join-Path $BuildDirectory 'release'
$libraryBin = if ($Target -eq 'i686-pc-windows-msvc') {
    Join-Path $BuildDirectory "$Target\release"
} else { $bin }
$env:PATH = $bin + ';' + $env:PATH
$env:VERUS_ROOT = $libraryBin
$env:RUSTUP_TOOLCHAIN = '1.100.0-x86_64-pc-windows-msvc'
$env:VERUS_Z3_PATH = (Resolve-Path -LiteralPath $Solver).Path
$driverHash = (Get-FileHash -LiteralPath (Join-Path $bin 'rust_verify.exe')).Hash
$libraryHash = (Get-FileHash -LiteralPath (Join-Path $libraryBin 'vstd.vir')).Hash
$solverHash = (Get-FileHash -LiteralPath $env:VERUS_Z3_PATH).Hash
$selection = [Text.Encoding]::UTF8.GetBytes("$Module`n$Function`n$WindowOwner`n$GzipStrings`n$HeaderStorage`n$AllocationCallbackProbe`n$RawInputCopy`n$SpinoffAll`n$driverHash`n$libraryHash`n$solverHash")
$selectionHash = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($selection)).Substring(0, 16)
if (-not $TargetDirectory) {
    $TargetDirectory = Join-Path $verus "target\writer-focus-$selectionHash"
}
$moduleFlag = if ($Function) { '--verify-only-module' } else { '--verify-module' }
$arguments = @($moduleFlag, $Module, '--rlimit', '40', '--num-threads', '2')
if ($Function) { $arguments += @('--verify-function', $Function) }
if ($SpinoffAll) { $arguments += @('-V', 'spinoff-all') }
& cargo verus focus --manifest-path $manifestPath --offline --target-dir $TargetDirectory --target $Target -- @arguments
exit $LASTEXITCODE
