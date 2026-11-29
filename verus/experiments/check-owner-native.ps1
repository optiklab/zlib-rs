param(
    [Parameter(Mandatory)][string]$AcceptanceDirectory,
    [Parameter(Mandatory)][string]$EvidenceDirectory,
    [switch]$ControlFlowOnly
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$repo = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
$AcceptanceDirectory = (Resolve-Path -LiteralPath $AcceptanceDirectory).Path
$EvidenceDirectory = [IO.Path]::GetFullPath($EvidenceDirectory)
if (Test-Path -LiteralPath $EvidenceDirectory) { throw 'Refusing to overwrite native evidence' }
$recordPath = Join-Path $AcceptanceDirectory 'results.json'
$record = Get-Content -LiteralPath $recordPath -Raw | ConvertFrom-Json
if ($record.focused -or $record.consumer_only -or $record.verifier_exit -ne 0 -or
    $record.runtime_exit -ne 0) { throw 'Native replay requires unrestricted acceptance' }
$recordHash = (Get-FileHash -LiteralPath $recordPath).Hash
$inputs = @(Get-Content -LiteralPath (Join-Path $AcceptanceDirectory 'inputs.json') -Raw | ConvertFrom-Json)
$extraPaths = @('Cargo.toml', 'Cargo.lock', 'zlib-rs\Cargo.toml', 'libz-rs-sys\Cargo.toml',
    'verus\experiments\output-frame\Cargo.toml', 'verus\experiments\output-frame\Cargo.lock',
    'verus\experiments\output-frame\src\main.rs')
$extraPaths += @(Get-ChildItem -LiteralPath (Join-Path $repo 'libz-rs-sys\src'),
    (Join-Path $repo 'libz-rs-sys\tests') -File -Recurse |
    ForEach-Object { [IO.Path]::GetRelativePath($repo, $_.FullName) })
$extra = @($extraPaths | Sort-Object -Unique | ForEach-Object {
    [ordered]@{ path = $_; sha256 = (Get-FileHash -LiteralPath (Join-Path $repo $_)).Hash }
})
$runnerHash = (Get-FileHash -LiteralPath $PSCommandPath).Hash
function Confirm-Sources {
    foreach ($input in $inputs) {
        $expected = if ($input.path -eq 'verus\lib.rs') { $record.original_root_sha256 } else { $input.sha256 }
        if ((Get-FileHash -LiteralPath (Join-Path $repo $input.path)).Hash -ne $expected) {
            throw "Live source differs from accepted proof: $($input.path)"
        }
    }
    foreach ($input in $extra) {
        if ((Get-FileHash -LiteralPath (Join-Path $repo $input.path)).Hash -ne $input.sha256) {
            throw "Native harness changed: $($input.path)"
        }
    }
    if ((Get-FileHash -LiteralPath $recordPath).Hash -ne $recordHash -or
        (Get-FileHash -LiteralPath $PSCommandPath).Hash -ne $runnerHash) {
        throw 'Acceptance record or runner changed'
    }
}
Confirm-Sources
New-Item -ItemType Directory -Path $EvidenceDirectory | Out-Null
Copy-Item -LiteralPath $PSCommandPath -Destination $EvidenceDirectory
$commands = @(
    @{ name = 'format'; args = @('+1.100.0', 'fmt', '--all', '--check') },
    @{ name = 'clippy'; args = @('+1.99.1', 'clippy', '-p', 'zlib-rs', '--lib', '--tests',
        '--features', '__internal-api', '--locked', '--', '-D', 'warnings', '-A', 'clippy::unnecessary_cast') }
)
if ($ControlFlowOnly) { $commands = @() }
foreach ($target in @('x86_64-pc-windows-msvc', 'i686-pc-windows-msvc')) {
    if ($ControlFlowOnly) {
        $commands += @{ name = "c-api-control-flow-$target"; args = @('+1.100.0', 'test',
            '-p', 'libz-rs-sys', '--test', 'inflate_sync', '--test', 'inflate_mark',
            '--locked', '--target', $target) }
        continue
    }
    $commands += @{ name = "inflate-$target"; args = @('+1.100.0', 'test', '-p', 'zlib-rs',
        '--lib', 'inflate::', '--features', '__internal-api', '--locked', '--target', $target) }
    if ($record.encoder_window) {
        $commands += @{ name = "deflate-$target"; args = @('+1.100.0', 'test', '-p', 'zlib-rs',
            '--lib', 'deflate::', '--features', '__internal-api', '--locked', '--target', $target) }
    }
    if ($record.bit_writer_owner) {
        $commands += @{ name = "deflate-debug-$target"; args = @('+1.100.0', 'test', '-p', 'zlib-rs',
            '--lib', 'deflate::', '--features', '__internal-api,ZLIB_DEBUG', '--locked', '--target', $target) }
    }
    if ($record.hash_slide) {
        $commands += @{ name = "hash-slide-release-$target"; args = @('+1.100.0', 'test',
            '-p', 'zlib-rs', '--lib', 'slide_hash::', '--release', '--features', '__internal-api',
            '--locked', '--target', $target) }
    }
    if ($record.pending_output_accounting) {
        $commands += @{ name = "pending-output-accounting-release-$target"; args = @('+1.100.0', 'test',
            '-p', 'zlib-rs', '--lib', 'pending_output_accounting_preserves_drain_and_overflow_order',
            '--release', '--features', '__internal-api,ZLIB_DEBUG', '--locked', '--target', $target) }
    }
    if ($record.bit_writer_output) {
        $commands += @{ name = "bit-writer-output-release-$target"; args = @('+1.100.0', 'test',
            '-p', 'zlib-rs', '--lib', 'bit_writer_output_flush_preserves_cache_and_zero_output',
            '--release', '--features', '__internal-api,ZLIB_DEBUG', '--locked', '--target', $target) }
    }
    if ($record.bit_writer_output_schedules) {
        $commands += @{ name = "bit-writer-output-schedules-release-$target"; args = @('+1.100.0', 'test',
            '-p', 'zlib-rs', '--lib', 'bit_writer_output_schedules_preserve_prefix_and_remaining_stream',
            '--release', '--features', '__internal-api,ZLIB_DEBUG', '--locked', '--target', $target) }
    }
    if ($record.input_accounting) {
        $commands += @{ name = "input-accounting-release-$target"; args = @('+1.100.0', 'test',
            '-p', 'zlib-rs', '--lib', 'input_settlement_preserves_zero_and_wraps_totals',
            '--release', '--features', '__internal-api,ZLIB_DEBUG', '--locked', '--target', $target) }
    }
    if ($record.stored_direct_header) {
        $commands += @{ name = "stored-direct-header-release-$target"; args = @('+1.100.0', 'test',
            '-p', 'zlib-rs', '--lib', 'stored_direct_headers_match_wire_and_original_patching',
            '--release', '--features', '__internal-api,ZLIB_DEBUG', '--locked', '--target', $target) }
    }
    if ($record.stored_state) {
        $commands += @{ name = "state-layout-library-$target"; args = @('+1.100.0', 'test',
            '-p', 'zlib-rs', '--lib', '--features', '__internal-api,__internal-test,ZLIB_DEBUG',
            '--locked', '--target', $target) }
    }
    if ($record.stored_history) {
        $commands += @{ name = "stored-state-history-release-$target"; args = @('+1.100.0', 'test',
            '-p', 'zlib-rs', '--lib', 'stored_state_', '--release',
            '--features', '__internal-api,ZLIB_DEBUG', '--locked', '--target', $target) }
    }
    if ($record.stored_stream) {
        $commands += @{ name = "stored-stream-release-$target"; args = @('+1.100.0', 'test',
            '-p', 'zlib-rs', '--lib', 'stored_', '--release',
            '--features', '__internal-api,ZLIB_DEBUG', '--locked', '--target', $target) }
    }
    if ($record.stored_decoder_control) {
        foreach ($module in @('type_dispatch', 'control_state')) {
            $commands += @{ name = "$module-release-$target"; args = @('+1.100.0', 'test',
                '-p', 'zlib-rs', '--lib', "$module`::", '--release',
                '--features', '__internal-api,ZLIB_DEBUG', '--locked', '--target', $target) }
        }
    }
    if ($record.stored_decoder_schedules) {
        $commands += @{ name = "stored-decoder-schedules-release-$target"; args = @('+1.100.0', 'test',
            '-p', 'zlib-rs', '--lib', 'input_schedules_preserve', '--release',
            '--features', '__internal-api,ZLIB_DEBUG', '--locked', '--target', $target) }
    }
    if ($record.stored_decoder_io) {
        $commands += @{ name = "stored-decoder-io-release-$target"; args = @('+1.100.0', 'test',
            '-p', 'zlib-rs', '--lib', 'schedules_preserve_', '--release',
            '--features', '__internal-api,ZLIB_DEBUG', '--locked', '--target', $target) }
    }
    if ($record.stored_decoder_call_io) {
        foreach ($selector in @('stored_action_publication_preserves_payload_and_exact_exit_state', 'stored_public_call')) {
            $commands += @{ name = "$selector-release-$target"; args = @('+1.100.0', 'test',
                '-p', 'zlib-rs', '--lib', $selector, '--release',
                '--features', '__internal-api,ZLIB_DEBUG', '--locked', '--target', $target) }
        }
    }
    if ($record.stored_decoder_frames) {
        foreach ($selector in @('stored_header_calls_preserve_cached_prefix_and_account_only_new_input',
            'stored_frame_calls_account_tag_header_and_fragmented_payload')) {
            $commands += @{ name = "$selector-release-$target"; args = @('+1.100.0', 'test',
                '-p', 'zlib-rs', '--lib', $selector, '--release',
                '--features', '__internal-api,ZLIB_DEBUG', '--locked', '--target', $target) }
        }
    }
    if ($record.stored_decoder_calls) {
        if ($record.stored_decoder_history) {
            foreach ($selector in @('stored_header_payload_calls_count_only_new_header_and_copied_payload',
                'stored_history_calls_preserve_multiframe_output_and_modular_totals', 'type_dispatch::tests')) {
                $name = $selector.Replace('::', '-')
                $commands += @{ name = "$name-release-$target"; args = @('+1.100.0', 'test',
                    '-p', 'zlib-rs', '--lib', $selector, '--release',
                    '--features', '__internal-api,ZLIB_DEBUG', '--locked', '--target', $target) }
            }
        }
        foreach ($selector in @('stream_accounting::tests', 'public_call_setup_preserves_cache_and_returns_previous_output')) {
            $name = $selector.Replace('::', '-')
            $commands += @{ name = "$name-release-$target"; args = @('+1.100.0', 'test',
                '-p', 'zlib-rs', '--lib', $selector, '--release',
                '--features', '__internal-api,ZLIB_DEBUG', '--locked', '--target', $target) }
        }
    }
    if ($record.back_config) {
        $commands += @{ name = "back-config-release-$target"; args = @('+1.100.0', 'test',
            '-p', 'zlib-rs', '--lib', 'back_init_', '--release', '--features', '__internal-api',
            '--locked', '--target', $target) }
    }
    if ($record.allocation_geometry) {
        $commands += @{ name = "allocate-$target"; args = @('+1.100.0', 'test', '-p', 'zlib-rs',
            '--lib', 'allocate::', '--features', '__internal-api', '--locked', '--target', $target) }
    }
    $commands += @{ name = "c-api-$target"; args = @('+1.100.0', 'test', '-p', 'libz-rs-sys',
        '--test', 'inflate_match', '--locked', '--target', $target) }
    if ($record.reset_state) {
        $commands += @{ name = "c-api-reset-$target"; args = @('+1.100.0', 'test', '-p', 'libz-rs-sys',
            '--test', 'inflate_reset', '--locked', '--target', $target) }
    }
    if ($record.gzip_strings) {
        $commands += @{ name = "c-api-gzip-$target"; args = @('+1.100.0', 'test', '-p', 'libz-rs-sys',
            '--test', 'gzip_header', '--locked', '--target', $target) }
    }
    $commands += @{ name = "no-std-$target"; args = @('+1.100.0', 'check', '-p', 'zlib-rs',
        '--lib', '--no-default-features', '--features', 'c-allocator', '--locked', '--target', $target) }
    foreach ($profile in @('debug', 'release')) {
        $arguments = @('+1.100.0', 'run', '--quiet', '--manifest-path',
            'verus\experiments\output-frame\Cargo.toml', '--locked', '--target', $target)
        if ($profile -eq 'release') { $arguments += '--release' }
        $arguments += @('--', '--require-unused-preserved')
        $commands += @{ name = "frame-$target-$profile"; args = $arguments }
    }
}
Push-Location $repo
try {
    $runs = foreach ($command in $commands) {
        Confirm-Sources
        $log = Join-Path $EvidenceDirectory "$($command.name).log"
        $arguments = $command.args
        & cargo @arguments *> $log
        $code = $LASTEXITCODE
        Confirm-Sources
        if ($code -ne 0) { Get-Content -LiteralPath $log -Tail 60; throw "Native check failed: $($command.name)" }
        Write-Host "$($command.name): passed"
        [ordered]@{ command = @('cargo') + $arguments; exit = $code
            log = [IO.Path]::GetFileName($log); sha256 = (Get-FileHash -LiteralPath $log).Hash }
    }
} finally {
    Pop-Location
}
[ordered]@{
    scope = 'Native/quality checks guarded against accepted source and additional harness inputs'
    decoder_control_flow_only = [bool]$ControlFlowOnly
    reader_input = [bool]$record.reader_input
    gzip_strings = [bool]$record.gzip_strings
    header_storage = [bool]$record.header_storage
    reader_owner = [bool]$record.reader_owner
    reader_cursor = [bool]$record.reader_cursor
    reader_rewind = [bool]$record.reader_rewind
    reader_parsers = [bool]$record.reader_parsers
    reader_chunks = [bool]$record.reader_chunks
    reader_payload = [bool]$record.reader_payload
    reader_header = [bool]$record.reader_header
    reader_tables = [bool]$record.reader_tables
    reset_keep = [bool]$record.reset_keep
    dictionary_install = [bool]$record.dictionary_install
    back_config = [bool]$record.back_config
    reader_schedules = [bool]$record.reader_schedules
    encoder_window = [bool]$record.encoder_window
    encoder_slide = [bool]$record.encoder_slide
    symbol_owner = [bool]$record.symbol_owner
    symbol_writes = [bool]$record.symbol_writes
    symbol_matches = [bool]$record.symbol_matches
    symbol_clone = [bool]$record.symbol_clone
    owned_huffman = [bool]$record.owned_huffman
    owned_rle = [bool]$record.owned_rle
    rle_counter = [bool]$record.rle_counter
    hash_slide = [bool]$record.hash_slide
    hash_chain = [bool]$record.hash_chain
    hash_head = [bool]$record.hash_head
    hash_insert = [bool]$record.hash_insert
    hash_value = [bool]$record.hash_value
    hash_producers = [bool]$record.hash_producers
    hash_input = [bool]$record.hash_input
    hash_batch = [bool]$record.hash_batch
    hash_rolling_batch = [bool]$record.hash_rolling_batch
    hash_batches_final = [bool]$record.hash_batches_final
    hash_batch_release = [bool]$record.hash_batch_release
    hash_history = [bool]$record.hash_history
    persistent_window = [bool]$record.persistent_window
    persistent_tables = [bool]$record.persistent_tables
    persistent_decoder = [bool]$record.persistent_decoder
    persistent_symbols = [bool]$record.persistent_symbols
    pending_owner = [bool]$record.pending_owner
    pending_bits = [bool]$record.pending_bits
    bit_writer_owner = [bool]$record.bit_writer_owner
    stored_frame_owner = [bool]$record.stored_frame_owner
    fixed_frame_owner = [bool]$record.fixed_frame_owner
    dynamic_frame_owner = [bool]$record.dynamic_frame_owner
    bit_writer_codes = [bool]$record.bit_writer_codes
    bit_writer_frames = [bool]$record.bit_writer_frames
    bit_writer_stored = [bool]$record.bit_writer_stored
    state_block_reset = [bool]$record.state_block_reset
    pending_output = [bool]$record.pending_output
    pending_output_accounting = [bool]$record.pending_output_accounting
    pending_raw_output = [bool]$record.pending_raw_output
    bit_writer_output = [bool]$record.bit_writer_output
    bit_writer_output_schedules = [bool]$record.bit_writer_output_schedules
    bit_writer_output_progress = [bool]$record.bit_writer_output_progress
    input_accounting = [bool]$record.input_accounting
    stored_direct_header = [bool]$record.stored_direct_header
    stored_state = [bool]$record.stored_state
    stored_history = [bool]$record.stored_history
    stored_stream = [bool]$record.stored_stream
    stored_direct_stream = [bool]$record.stored_direct_stream
    stored_direct_batch = [bool]$record.stored_direct_batch
    stored_raw_stream = [bool]$record.stored_raw_stream
    stored_controller_history = [bool]$record.stored_controller_history
    stored_roundtrip = [bool]$record.stored_roundtrip
    stored_decoder_state = [bool]$record.stored_decoder_state
    stored_dispatch = [bool]$record.stored_dispatch
    stored_decoder_control = [bool]$record.stored_decoder_control
    stored_decoder_schedules = [bool]$record.stored_decoder_schedules
    stored_decoder_io = [bool]$record.stored_decoder_io
    stored_decoder_calls = [bool]$record.stored_decoder_calls
    stored_decoder_call_io = [bool]$record.stored_decoder_call_io
    stored_decoder_frames = [bool]$record.stored_decoder_frames
    stored_decoder_history = [bool]$record.stored_decoder_history
    stored_decoder_controller = [bool]$record.stored_decoder_controller
    stored_decoder_terminal = [bool]$record.stored_decoder_terminal
    stored_decoder_cross_phase = [bool]$record.stored_decoder_cross_phase
    stored_decoder_cross_phase_history = [bool]$record.stored_decoder_cross_phase_history
    stored_decoder_cross_frame = [bool]$record.stored_decoder_cross_frame
    stored_decoder_construction = [bool]$record.stored_decoder_construction
    stored_decoder_recycling = [bool]$record.stored_decoder_recycling
    acceptance = $recordPath; acceptance_sha256 = $recordHash; runner_sha256 = $runnerHash
    source_inputs = $inputs.Count; additional_native_inputs = $extra; runs = @($runs)
} | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath (Join-Path $EvidenceDirectory 'results.json')
