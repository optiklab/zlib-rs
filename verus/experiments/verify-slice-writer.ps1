param(
    [Parameter(Mandatory)]
    [string]$VerusRoot,
    [string]$BuildDirectory,
    [Parameter(Mandatory)]
    [string]$Solver,
    [Parameter(Mandatory)]
    [string]$EvidenceDirectory,
    [ValidateSet('x86_64-pc-windows-msvc', 'i686-pc-windows-msvc')]
    [string]$Target = 'x86_64-pc-windows-msvc',
    [ValidateRange(1, 120)]
    [int]$Rlimit = 10,
    [string]$CandidatePin,
    [switch]$WriterOwner,
    [switch]$WindowOwner,
    [switch]$PointerCursor,
    [switch]$CpuDispatch,
    [switch]$WindowClone,
    [switch]$EmptyOwner,
    [switch]$WriterHandoff,
    [switch]$OwnedEmpty,
    [switch]$WindowOwnedEmpty,
    [switch]$AllocationLayout,
    [switch]$AllocationPartition,
    [switch]$AllocationGeometry,
    [switch]$ResetState,
    [switch]$ReaderInput,
    [switch]$GzipStrings,
    [switch]$HeaderStorage,
    [switch]$ReaderOwner,
    [switch]$ReaderCursor,
    [switch]$ReaderRewind,
    [switch]$ReaderParsers,
    [switch]$ReaderChunks,
    [switch]$ReaderPayload,
    [switch]$ReaderHeader,
    [switch]$ReaderTables,
    [switch]$ResetKeep,
    [switch]$DictionaryInstall,
    [switch]$BackConfig,
    [switch]$ReaderSchedules,
    [switch]$EncoderWindow,
    [switch]$EncoderSlide,
    [switch]$SymbolOwner,
    [switch]$SymbolWrites,
    [switch]$SymbolMatches,
    [switch]$SymbolClone,
    [switch]$OwnedHuffman,
    [switch]$OwnedRle,
    [switch]$RleCounter,
    [switch]$HashSlide,
    [switch]$HashChain,
    [switch]$HashHead,
    [switch]$HashInsert,
    [switch]$HashValue,
    [switch]$HashProducers,
    [switch]$HashInput,
    [switch]$HashBatch,
    [switch]$HashRollingBatch,
    [switch]$HashBatchesFinal,
    [switch]$HashBatchRelease,
    [switch]$HashHistory,
    [switch]$PersistentWindow,
    [switch]$PersistentTables,
    [switch]$PersistentDecoder,
    [switch]$PersistentSymbols,
    [switch]$PendingOwner,
    [switch]$PendingBits,
    [switch]$BitWriterOwner,
    [switch]$StoredFrameOwner,
    [switch]$FixedFrameOwner,
    [switch]$DynamicFrameOwner,
    [switch]$BitWriterCodes,
    [switch]$BitWriterFrames,
    [switch]$BitWriterStored,
    [switch]$StateBlockReset,
    [switch]$PendingOutput,
    [switch]$PendingOutputAccounting,
    [switch]$PendingRawOutput,
    [switch]$BitWriterOutput,
    [switch]$BitWriterOutputSchedules,
    [switch]$BitWriterOutputProgress,
    [switch]$InputAccounting,
    [switch]$StoredDirectHeader,
    [switch]$StoredState,
    [switch]$StoredHistory,
    [switch]$StoredStream,
    [switch]$StoredDirectStream,
    [switch]$StoredDirectBatch,
    [switch]$StoredRawStream,
    [switch]$StoredControllerHistory,
    [switch]$StoredRoundtrip,
    [switch]$StoredDecoderState,
    [switch]$StoredDispatch,
    [switch]$StoredDecoderControl,
    [switch]$StoredDecoderSchedules,
    [switch]$StoredDecoderIo,
    [switch]$StoredDecoderCalls,
    [switch]$StoredDecoderCallIo,
    [switch]$StoredDecoderFrames,
    [switch]$StoredDecoderHistory,
    [switch]$StoredDecoderController,
    [switch]$StoredDecoderTerminal,
    [switch]$StoredDecoderCrossPhase,
    [switch]$StoredDecoderCrossPhaseHistory,
    [switch]$StoredDecoderCrossFrame,
    [switch]$StoredDecoderConstruction,
    [switch]$StoredDecoderRecycling,
    [switch]$ConsumerOnly,
    [string]$Module = 'slice_writer_experiment',
    [switch]$Focused
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
function Get-CandidateGitState([string]$Root) {
    $revision = (& git -C $Root rev-parse HEAD | Out-String).Trim()
    if ($LASTEXITCODE -ne 0 -or $revision -notmatch '^[0-9a-f]{40}$') {
        throw 'Cannot determine candidate Git revision'
    }
    $status = @(& git -C $Root status --porcelain)
    if ($LASTEXITCODE -ne 0) {
        throw 'Cannot determine candidate Git worktree status'
    }
    [pscustomobject]@{ revision = $revision; dirty = $status.Count -gt 0 }
}

if ($StoredDecoderRecycling) { $StoredDecoderConstruction = $true }
if ($StoredDecoderConstruction) { $StoredDecoderCrossFrame = $true }
if ($StoredDecoderCrossFrame) { $StoredDecoderCrossPhaseHistory = $true }
if ($StoredDecoderCrossPhaseHistory) { $StoredDecoderCrossPhase = $true }
if ($StoredDecoderCrossPhase) { $StoredDecoderTerminal = $true }
if ($StoredDecoderTerminal) { $StoredDecoderController = $true }
if ($StoredDecoderController) { $StoredDecoderHistory = $true }
if ($StoredDecoderHistory) { $StoredDecoderFrames = $true }
if ($StoredDecoderFrames) { $StoredDecoderCallIo = $true }
if ($StoredDecoderCallIo) { $StoredDecoderCalls = $true }
if ($StoredDecoderCalls) { $StoredDecoderIo = $true }
if ($StoredDecoderIo) { $StoredDecoderSchedules = $true }
if ($StoredDecoderSchedules) { $StoredDecoderControl = $true }
if ($StoredDecoderControl) { $StoredDispatch = $true }
if ($StoredDispatch) { $StoredDecoderState = $true }
if ($StoredDecoderState) { $StoredRoundtrip = $true }
if ($StoredRoundtrip) { $StoredControllerHistory = $true }
if ($StoredControllerHistory) { $StoredRawStream = $true }
if ($StoredRawStream) { $StoredDirectBatch = $true }
if ($StoredDirectBatch) { $StoredDirectStream = $true }
if ($StoredDirectStream) { $StoredStream = $true }
if ($StoredStream) { $StoredHistory = $true }
if ($StoredHistory) { $StoredState = $true }
if ($StoredState) { $StoredDirectHeader = $true }
if ($StoredDirectHeader) { $InputAccounting = $true }
if ($InputAccounting) { $BitWriterOutputProgress = $true }
if ($BitWriterOutputProgress) { $BitWriterOutputSchedules = $true }
if ($BitWriterOutputSchedules) { $BitWriterOutput = $true }
if ($BitWriterOutput) { $PendingRawOutput = $true }
if ($PendingRawOutput) { $PendingOutputAccounting = $true }
if ($PendingOutputAccounting) { $PendingOutput = $true }
if ($PendingOutput) { $StateBlockReset = $true }
if ($StateBlockReset) { $BitWriterStored = $true }
if ($BitWriterStored) { $BitWriterFrames = $true }
if ($BitWriterFrames) { $BitWriterCodes = $true }
if ($BitWriterCodes) { $DynamicFrameOwner = $true }
if ($DynamicFrameOwner) { $FixedFrameOwner = $true }
if ($FixedFrameOwner) { $StoredFrameOwner = $true }
if ($StoredFrameOwner) { $BitWriterOwner = $true }
if ($BitWriterOwner) { $PendingBits = $true }
if ($PendingBits) { $PendingOwner = $true }
if ($PendingOwner) { $PersistentSymbols = $true }
if ($PersistentSymbols) { $PersistentDecoder = $true }
if ($PersistentDecoder) { $PersistentTables = $true }
if ($PersistentTables) { $PersistentWindow = $true }
if ($PersistentWindow) { $HashHistory = $true }
if ($HashHistory) { $HashBatchRelease = $true }
if ($HashBatchRelease) { $HashBatchesFinal = $true }
if ($HashBatchesFinal) { $HashRollingBatch = $true }
if ($HashRollingBatch) { $HashBatch = $true }
if ($HashBatch) { $HashInput = $true }
if ($HashInput) { $HashProducers = $true }
if ($HashProducers) { $HashValue = $true }
if ($HashValue) { $HashInsert = $true }
if ($HashInsert) { $HashHead = $true }
if ($HashHead) { $HashChain = $true }
if ($HashChain) { $HashSlide = $true }
if ($HashSlide) { $RleCounter = $true }
if ($RleCounter) { $OwnedRle = $true }
if ($OwnedRle) { $OwnedHuffman = $true }
if ($OwnedHuffman) { $SymbolClone = $true }
if ($SymbolClone) { $SymbolMatches = $true }
if ($SymbolMatches) { $SymbolWrites = $true }
if ($SymbolWrites) { $SymbolOwner = $true }
if ($SymbolOwner) { $EncoderSlide = $true }
if ($EncoderSlide) { $EncoderWindow = $true }
if ($EncoderWindow) { $ReaderSchedules = $true }
if ($ReaderSchedules) { $BackConfig = $true }
if ($BackConfig) { $DictionaryInstall = $true }
if ($DictionaryInstall) { $ResetKeep = $true }
if ($ResetKeep) { $ReaderTables = $true }
if ($ReaderTables) { $ReaderHeader = $true }
if ($ReaderHeader) { $ReaderPayload = $true }
if ($ReaderPayload) { $ReaderChunks = $true }
if ($ReaderChunks) { $ReaderParsers = $true }
if ($ReaderParsers) { $ReaderRewind = $true }
if ($ReaderRewind) { $ReaderCursor = $true }
if ($ReaderCursor) { $ReaderOwner = $true }
if ($ReaderOwner) { $HeaderStorage = $true }
if ($HeaderStorage) { $GzipStrings = $true }
if ($GzipStrings) { $ReaderInput = $true }
if ($ReaderInput) { $ResetState = $true }
if ($ResetState) { $AllocationGeometry = $true }
if ($AllocationGeometry) { $AllocationPartition = $true }
if ($AllocationPartition) { $AllocationLayout = $true }
if ($AllocationLayout) { $WindowOwnedEmpty = $true }
if ($WindowOwnedEmpty) { $OwnedEmpty = $true }
if ($OwnedEmpty) { $WriterHandoff = $true }
if ($WriterHandoff) { $EmptyOwner = $true }
if ($EmptyOwner) { $WindowClone = $true }
if ($WindowClone) { $CpuDispatch = $true }
if ($CpuDispatch) { $WindowOwner = $true; $PointerCursor = $true }
if ($WindowOwner) { $WriterOwner = $true }
$repo = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
$VerusRoot = (Resolve-Path -LiteralPath $VerusRoot).Path
$Solver = (Resolve-Path -LiteralPath $Solver).Path
$EvidenceDirectory = [IO.Path]::GetFullPath($EvidenceDirectory)
if (Test-Path -LiteralPath $EvidenceDirectory) {
    throw "Refusing to overwrite evidence: $EvidenceDirectory"
}
if (-not $BuildDirectory) { $BuildDirectory = Join-Path $VerusRoot 'source\target-verus' }
$BuildDirectory = (Resolve-Path -LiteralPath $BuildDirectory).Path
$bin = Join-Path $BuildDirectory 'release'
$libraryBin = $bin
if ($Target -eq 'i686-pc-windows-msvc') {
    $libraryBin = Join-Path $BuildDirectory "$Target\release"
}
$toolFiles = @('verus.exe', 'rust_verify.exe', 'libvstd.rlib', 'vstd.vir',
    'libverus_builtin.rlib', 'verus_builtin_macros.dll', 'verus_state_machines_macros.dll')
$candidateFiles = @('source\vstd\raw_slice.rs', 'source\vstd\vstd.rs',
    'source\vstd\std_specs\iter.rs', 'source\rust_verify_test\tests\iterators.rs',
    'source\rust_verify_test\tests\raw_slices.rs',
    'source\rust_verify\src\cargo_verus_dep_tracker.rs',
    'source\rust_verify\src\driver.rs', 'source\rust_verify\src\verifier.rs',
    'source\rust_verify_test\tests\cargo.rs')
if ($PointerCursor) {
    $candidateFiles += @('source\vstd\raw_ptr.rs', 'source\rust_verify_test\tests\raw_ptrs.rs')
}
if ($CpuDispatch) {
    $candidateFiles += @('source\vstd\std_specs\mod.rs', 'source\vstd\std_specs\arch.rs',
        'source\rust_verify_test\tests\arch.rs')
}
if ($EmptyOwner) {
    $candidateFiles += @('source\vstd\std_specs\slice.rs',
        'source\rust_verify_test\tests\slice_pointers.rs')
}
$verifier = Join-Path $bin 'verus.exe'
$env:VERUS_Z3_PATH = $Solver
$env:RUSTUP_TOOLCHAIN = '1.100.0-x86_64-pc-windows-msvc'
$version = (& $verifier --version | Out-String).Trim()
if ($LASTEXITCODE -ne 0) { throw 'Cannot run candidate verifier' }
$solverVersion = (& $Solver --version | Out-String).Trim()
if ($LASTEXITCODE -ne 0) { throw 'Cannot run solver' }
$gitBefore = Get-CandidateGitState $VerusRoot
if ($CandidatePin) {
    $CandidatePin = (Resolve-Path -LiteralPath $CandidatePin).Path
    $pin = Get-Content -LiteralPath $CandidatePin -Raw | ConvertFrom-Json
    if ($pin.target -ne $Target -or $pin.focused -or $pin.consumer_only -or
        [bool]$pin.pointer_cursor -ne [bool]$PointerCursor -or
        [bool]$pin.cpu_dispatch -ne [bool]$CpuDispatch -or
        [bool]$pin.window_clone -ne [bool]$WindowClone -or
        [bool]$pin.empty_owner -ne [bool]$EmptyOwner -or
        [bool]$pin.writer_handoff -ne [bool]$WriterHandoff -or
        [bool]$pin.owned_empty -ne [bool]$OwnedEmpty -or
        [bool]$pin.window_owned_empty -ne [bool]$WindowOwnedEmpty -or
        [bool]$pin.allocation_layout -ne [bool]$AllocationLayout -or
        [bool]$pin.allocation_partition -ne [bool]$AllocationPartition -or
        [bool]$pin.allocation_geometry -ne [bool]$AllocationGeometry -or
        [bool]$pin.reset_state -ne [bool]$ResetState -or
        [bool]$pin.reader_input -ne [bool]$ReaderInput -or
        [bool]$pin.gzip_strings -ne [bool]$GzipStrings -or
        [bool]$pin.header_storage -ne [bool]$HeaderStorage -or
        [bool]$pin.reader_owner -ne [bool]$ReaderOwner -or
        [bool]$pin.reader_cursor -ne [bool]$ReaderCursor -or
        [bool]$pin.reader_rewind -ne [bool]$ReaderRewind -or
        [bool]$pin.reader_parsers -ne [bool]$ReaderParsers -or
        [bool]$pin.reader_chunks -ne [bool]$ReaderChunks -or
        [bool]$pin.reader_payload -ne [bool]$ReaderPayload -or
        [bool]$pin.reader_header -ne [bool]$ReaderHeader -or
        [bool]$pin.reader_tables -ne [bool]$ReaderTables -or
        [bool]$pin.reset_keep -ne [bool]$ResetKeep -or
        [bool]$pin.dictionary_install -ne [bool]$DictionaryInstall -or
        [bool]$pin.back_config -ne [bool]$BackConfig -or
        [bool]$pin.reader_schedules -ne [bool]$ReaderSchedules -or
        [bool]$pin.encoder_window -ne [bool]$EncoderWindow -or
        [bool]$pin.encoder_slide -ne [bool]$EncoderSlide -or
        [bool]$pin.symbol_owner -ne [bool]$SymbolOwner -or
        [bool]$pin.symbol_writes -ne [bool]$SymbolWrites -or
        [bool]$pin.symbol_matches -ne [bool]$SymbolMatches -or
        [bool]$pin.symbol_clone -ne [bool]$SymbolClone -or
        [bool]$pin.owned_huffman -ne [bool]$OwnedHuffman -or
        [bool]$pin.owned_rle -ne [bool]$OwnedRle -or
        [bool]$pin.rle_counter -ne [bool]$RleCounter -or
        [bool]$pin.hash_slide -ne [bool]$HashSlide -or
        [bool]$pin.hash_chain -ne [bool]$HashChain -or
        [bool]$pin.hash_head -ne [bool]$HashHead -or
        [bool]$pin.hash_insert -ne [bool]$HashInsert -or
        [bool]$pin.hash_value -ne [bool]$HashValue -or
        [bool]$pin.hash_producers -ne [bool]$HashProducers -or
        [bool]$pin.hash_input -ne [bool]$HashInput -or
        [bool]$pin.hash_batch -ne [bool]$HashBatch -or
        [bool]$pin.hash_rolling_batch -ne [bool]$HashRollingBatch -or
        [bool]$pin.hash_batches_final -ne [bool]$HashBatchesFinal -or
        [bool]$pin.hash_batch_release -ne [bool]$HashBatchRelease -or
        [bool]$pin.hash_history -ne [bool]$HashHistory -or
        [bool]$pin.persistent_window -ne [bool]$PersistentWindow -or
        [bool]$pin.persistent_tables -ne [bool]$PersistentTables -or
        [bool]$pin.persistent_decoder -ne [bool]$PersistentDecoder -or
        [bool]$pin.persistent_symbols -ne [bool]$PersistentSymbols -or
        [bool]$pin.pending_owner -ne [bool]$PendingOwner -or
        [bool]$pin.pending_bits -ne [bool]$PendingBits -or
        [bool]$pin.bit_writer_owner -ne [bool]$BitWriterOwner -or
        [bool]$pin.stored_frame_owner -ne [bool]$StoredFrameOwner -or
        [bool]$pin.fixed_frame_owner -ne [bool]$FixedFrameOwner -or
        [bool]$pin.dynamic_frame_owner -ne [bool]$DynamicFrameOwner -or
        [bool]$pin.bit_writer_codes -ne [bool]$BitWriterCodes -or
        [bool]$pin.bit_writer_frames -ne [bool]$BitWriterFrames -or
        [bool]$pin.bit_writer_stored -ne [bool]$BitWriterStored -or
        [bool]$pin.state_block_reset -ne [bool]$StateBlockReset -or
        [bool]$pin.pending_output -ne [bool]$PendingOutput -or
        [bool]$pin.pending_output_accounting -ne [bool]$PendingOutputAccounting -or
        [bool]$pin.pending_raw_output -ne [bool]$PendingRawOutput -or
        [bool]$pin.bit_writer_output -ne [bool]$BitWriterOutput -or
        [bool]$pin.bit_writer_output_schedules -ne [bool]$BitWriterOutputSchedules -or
        [bool]$pin.bit_writer_output_progress -ne [bool]$BitWriterOutputProgress -or
        [bool]$pin.input_accounting -ne [bool]$InputAccounting -or
        [bool]$pin.stored_direct_header -ne [bool]$StoredDirectHeader -or
        [bool]$pin.stored_state -ne [bool]$StoredState -or
        [bool]$pin.stored_history -ne [bool]$StoredHistory -or
        [bool]$pin.stored_stream -ne [bool]$StoredStream -or
        [bool]$pin.stored_direct_stream -ne [bool]$StoredDirectStream -or
        [bool]$pin.stored_direct_batch -ne [bool]$StoredDirectBatch -or
        [bool]$pin.stored_raw_stream -ne [bool]$StoredRawStream -or
        [bool]$pin.stored_controller_history -ne [bool]$StoredControllerHistory -or
        [bool]$pin.stored_roundtrip -ne [bool]$StoredRoundtrip -or
        [bool]$pin.stored_decoder_state -ne [bool]$StoredDecoderState -or
        [bool]$pin.stored_dispatch -ne [bool]$StoredDispatch -or
        [bool]$pin.stored_decoder_control -ne [bool]$StoredDecoderControl -or
        [bool]$pin.stored_decoder_schedules -ne [bool]$StoredDecoderSchedules -or
        [bool]$pin.stored_decoder_io -ne [bool]$StoredDecoderIo -or
        [bool]$pin.stored_decoder_calls -ne [bool]$StoredDecoderCalls -or
        [bool]$pin.stored_decoder_call_io -ne [bool]$StoredDecoderCallIo -or
        [bool]$pin.stored_decoder_frames -ne [bool]$StoredDecoderFrames -or
        [bool]$pin.stored_decoder_history -ne [bool]$StoredDecoderHistory -or
        [bool]$pin.stored_decoder_controller -ne [bool]$StoredDecoderController -or
        [bool]$pin.stored_decoder_terminal -ne [bool]$StoredDecoderTerminal -or
        [bool]$pin.stored_decoder_cross_phase -ne [bool]$StoredDecoderCrossPhase -or
        [bool]$pin.stored_decoder_cross_phase_history -ne [bool]$StoredDecoderCrossPhaseHistory -or
        [bool]$pin.stored_decoder_cross_frame -ne [bool]$StoredDecoderCrossFrame -or
        [bool]$pin.stored_decoder_construction -ne [bool]$StoredDecoderConstruction -or
        [bool]$pin.stored_decoder_recycling -ne [bool]$StoredDecoderRecycling -or
        $pin.verifier_exit -ne 0 -or $pin.runtime_exit -ne 0 -or
        $pin.tool_files.Count -ne $toolFiles.Count -or
        $pin.candidate_sources.Count -ne $candidateFiles.Count) {
        throw 'Candidate pin must identify a successful unrestricted run for this target'
    }
    if ((Get-FileHash -LiteralPath $Solver).Hash -ne $pin.solver_sha256) {
        throw 'Candidate pin mismatch: solver'
    }
    foreach ($file in $toolFiles) {
        $expected = @($pin.tool_files | Where-Object { [IO.Path]::GetFileName($_.path) -eq $file })
        $directory = if ($file -in @('verus.exe', 'rust_verify.exe')) { $bin } else { $libraryBin }
        if ($expected.Count -ne 1 -or
            (Get-FileHash -LiteralPath (Join-Path $directory $file)).Hash -ne $expected[0].sha256) {
            throw "Candidate pin mismatch: $file"
        }
    }
    foreach ($file in $candidateFiles) {
        $expected = @($pin.candidate_sources | Where-Object path -EQ $file)
        if ($expected.Count -ne 1 -or
            (Get-FileHash -LiteralPath (Join-Path $VerusRoot $file)).Hash -ne $expected[0].sha256) {
            throw "Candidate pin mismatch: $file"
        }
    }
    if ($gitBefore.revision -ne $pin.verus_base_revision) {
        throw 'Candidate pin mismatch: Verus base revision'
    }
    if (-not $PSBoundParameters.ContainsKey('Rlimit')) {
        if ($pin.rlimit -lt 1 -or $pin.rlimit -gt 120) { throw 'Invalid pinned resource budget' }
        $Rlimit = $pin.rlimit
    }
}

$source = Join-Path $EvidenceDirectory 'source'
New-Item -ItemType Directory -Path (Join-Path $source 'verus\experiments') -Force | Out-Null
New-Item -ItemType Directory -Path (Join-Path $source 'zlib-rs') | Out-Null
Copy-Item -LiteralPath (Join-Path $repo 'zlib-rs\src') -Destination (Join-Path $source 'zlib-rs') -Recurse
foreach ($directory in @('proofs', 'specs')) {
    Copy-Item -LiteralPath (Join-Path $repo $directory) -Destination $source -Recurse
}
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'slice_writer.rs') -Destination (Join-Path $source 'verus\experiments')
if ($WriterOwner) {
    if ($ConsumerOnly) { throw 'Writer owner acceptance requires the complete root' }
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'writer_owner_cases.rs') -Destination (Join-Path $source 'verus\experiments')
}
if ($WindowOwner) {
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'window_owner_cases.rs') -Destination (Join-Path $source 'verus\experiments')
}
if ($GzipStrings) {
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'gzip_string_cases.rs') -Destination (Join-Path $source 'verus\experiments')
}
if ($HeaderStorage) {
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'header_storage_cases.rs') -Destination (Join-Path $source 'verus\experiments')
}
if ($StoredDirectHeader) {
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'stored_direct_header_cases.rs') -Destination (Join-Path $source 'verus\experiments')
}
if ($StoredState) {
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'stored_state_cases.rs') -Destination (Join-Path $source 'verus\experiments')
}
if ($StoredHistory) {
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'stored_history_cases.rs') -Destination (Join-Path $source 'verus\experiments')
}
if ($StoredStream) {
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'stored_stream_cases.rs') -Destination (Join-Path $source 'verus\experiments')
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'raw_input_copy_cases.rs') -Destination (Join-Path $source 'verus\experiments')
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'raw_window_input_cases.rs') -Destination (Join-Path $source 'verus\experiments')
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'encoder_copy_state_cases.rs') -Destination (Join-Path $source 'verus\experiments')
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'stored_roundtrip_cases.rs') -Destination (Join-Path $source 'verus\experiments')
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'fixed_decoder_cases.rs') -Destination (Join-Path $source 'verus\experiments')
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'stored_decoder_state_cases.rs') -Destination (Join-Path $source 'verus\experiments')
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'stored_state_slot_cases.rs') -Destination (Join-Path $source 'verus\experiments')
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'stored_output_schedule_cases.rs') -Destination (Join-Path $source 'verus\experiments')
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'stored_allocator_cases.rs') -Destination (Join-Path $source 'verus\experiments')
    New-Item -ItemType Directory -Path (Join-Path $source 'verus\experiments\external-allocator') -Force | Out-Null
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'external-allocator\contracts.rs') -Destination (Join-Path $source 'verus\experiments\external-allocator')
    Copy-Item -LiteralPath (Join-Path $repo 'verus\c_api.rs') -Destination (Join-Path $source 'verus')
}
Copy-Item -LiteralPath (Join-Path $repo 'verus\crc32.rs') -Destination (Join-Path $source 'verus')
Copy-Item -LiteralPath (Join-Path $repo 'verus\verify.ps1') -Destination (Join-Path $source 'verus')
Copy-Item -LiteralPath $PSCommandPath -Destination $EvidenceDirectory
$originalRoot = [IO.File]::ReadAllText((Join-Path $repo 'verus\lib.rs'))
$proofRoot = $originalRoot
$selectedModules = @()
if ($ConsumerOnly) {
    # Keep whole source modules, including every proof body, in the dependency closure.
    $modules = [ordered]@{}
    foreach ($match in [regex]::Matches($originalRoot, '#\[path = "([^"]+)"\]\s*mod (\w+);')) {
        $modules[$match.Groups[2].Value] = $match.Groups[1].Value
    }
    $modules['crc32'] = 'crc32.rs'
    $selected = [Collections.Generic.HashSet[string]]::new()
    $pending = [Collections.Generic.Queue[string]]::new()
    foreach ($name in @('stored_copy', 'literal_output_specs', 'code', 'encoder_value', 'table_constants')) {
        $pending.Enqueue($name)
    }
    while ($pending.Count -gt 0) {
        $name = $pending.Dequeue()
        if (-not $selected.Add($name)) { continue }
        $modulePath = Join-Path (Join-Path $repo 'verus') $modules[$name]
        $text = [IO.File]::ReadAllText($modulePath)
        $children = Join-Path (Split-Path $modulePath -Parent) ([IO.Path]::GetFileNameWithoutExtension($modulePath))
        if (Test-Path -LiteralPath $children -PathType Container) {
            foreach ($child in Get-ChildItem -LiteralPath $children -Filter '*.rs' -File -Recurse) {
                $text += "`n" + [IO.File]::ReadAllText($child.FullName)
            }
        }
        $imports = ([regex]::Matches($text, '(?s)use\s+crate::.*?;') | ForEach-Object Value) -join "`n"
        foreach ($candidate in $modules.Keys) {
            if ($text -match "\b$([regex]::Escape($candidate))::" -or
                $imports -match "\b$([regex]::Escape($candidate))\b") {
                if (-not $selected.Contains($candidate)) { $pending.Enqueue($candidate) }
            }
        }
    }
    $selectedModules = @($modules.Keys | Where-Object { $selected.Contains($_) })
    $proofRoot = "#![feature(proc_macro_hygiene)]`n#![feature(cfg_eval)]`n"
    foreach ($name in $selectedModules) {
        $proofRoot += "#[path = `"$($modules[$name])`"]`nmod $name;`n"
    }
    $proofRoot += "pub(crate) use code::Code;`npub(crate) use encoder_value::Value;`n"
    $proofRoot += "pub(crate) use table_constants::{ENOUGH_DISTS, ENOUGH_LENS};`n"
}
$consumerRoot = @'

#[path = "experiments\\slice_writer.rs"]
mod slice_writer_experiment;
'@
if ($WriterOwner) {
    $consumerRoot += @'

#[path = "..\\zlib-rs\\src\\weak_slice\\parts.rs"]
mod weak_slice;
#[path = "..\\zlib-rs\\src\\cpu_features.rs"]
mod cpu_features;
#[path = "..\\zlib-rs\\src\\inflate\\writer\\owned.rs"]
mod writer_owned;
#[path = "..\\zlib-rs\\src\\inflate\\window\\owned.rs"]
mod window_owned;
#[path = "experiments\\writer_owner_cases.rs"]
mod writer_owner_cases;
fn main() {
    slice_writer_experiment::main();
    writer_owner_cases::main();
}
'@
} else {
    $consumerRoot += "`nfn main() { slice_writer_experiment::main(); }`n"
}
if ($WindowOwner) {
    $consumerRoot = $consumerRoot.Replace('    writer_owner_cases::main();',
        "    writer_owner_cases::main();`n    window_owner_cases::main();")
    $consumerRoot += @'

#[path = "experiments\\window_owner_cases.rs"]
mod window_owner_cases;
'@
}
if ($GzipStrings) {
    $consumerRoot = $consumerRoot.Replace('    window_owner_cases::main();',
        "    window_owner_cases::main();`n    gzip_string_cases::main();")
    $consumerRoot += @'

#[path = "experiments\\gzip_string_cases.rs"]
mod gzip_string_cases;
'@
}
if ($HeaderStorage) {
    $consumerRoot = $consumerRoot.Replace('    gzip_string_cases::main();',
        "    gzip_string_cases::main();`n    header_storage_cases::main();")
    $consumerRoot += @'

#[path = "experiments\\header_storage_cases.rs"]
mod header_storage_cases;
'@
}
if ($StoredDirectHeader) {
    $consumerRoot += @'

#[path = "experiments\\stored_direct_header_cases.rs"]
mod stored_direct_header_cases;
'@
}
if ($StoredState) {
    if ($StoredStream) {
        $consumerRoot += @'

#[path = "c_api.rs"]
mod c_api;
#[path = "../zlib-rs/src/allocate/callbacks.rs"]
mod allocate;
#[path = "../zlib-rs/src/deflate/output_cursor.rs"]
mod output_cursor;
'@
    } else {
    $consumerRoot += @'

#[path = "../zlib-rs/src/c_api/header.rs"]
mod c_api;
'@
    }
    if ($StoredHistory) {
        $consumerRoot += @'

#[path = "../zlib-rs/src/deflate/raw_input.rs"]
mod raw_input;
#[path = "../zlib-rs/src/deflate/input_tail.rs"]
mod input_tail;
'@
        if ($StoredStream) {
            $consumerRoot += "`n#[path = `"experiments/stored_stream_cases.rs`"]`nmod stored_stream_cases;`n"
            $consumerRoot += "`nuse encoder_window_owned as encoder_window;`n"
            foreach ($case in @('raw_input_copy_cases', 'raw_window_input_cases')) {
                $consumerRoot += "`n#[path = `"experiments/$case.rs`"]`nmod $case;`n"
            }
        } else {
            $consumerRoot += "`n#[path = `"experiments/stored_history_cases.rs`"]`nmod stored_history_cases;`n"
        }
        $windowPattern = '(?m)#\[path = "[^"]+"\]\r?\nmod encoder_window_owned;'
        if ([regex]::Matches($proofRoot, $windowPattern).Count -ne 1) {
            throw 'Expected one encoder Window module for State history assembly'
        }
        $windowRoot = @'
mod encoder_window_owned {
    include!("../zlib-rs/src/deflate/window/owned.rs");
    mod raw_input { include!("../zlib-rs/src/deflate/window/raw_input.rs"); }
    mod input_tail { include!("../zlib-rs/src/deflate/window/input_tail.rs"); }
}
'@
        if ($StoredStream) {
            $windowRoot = $windowRoot.Replace(
                '    mod input_tail { include!("../zlib-rs/src/deflate/window/input_tail.rs"); }',
                '    mod input_tail { include!("../zlib-rs/src/deflate/window/input_tail.rs"); }' +
                "`n    mod raw_output { include!(`"../zlib-rs/src/deflate/window/raw_output.rs`"); }")
        }
        $proofRoot = [regex]::Replace($proofRoot, $windowPattern, $windowRoot)
    } else {
        $consumerRoot += @'

#[path = "experiments/stored_state_cases.rs"]
mod stored_state_cases;
'@
    }
}
[IO.File]::WriteAllText((Join-Path $source 'verus\lib.rs'), $proofRoot + $consumerRoot)

$inventory = @(Get-ChildItem -LiteralPath $source -File -Recurse | Sort-Object FullName | ForEach-Object {
    [ordered]@{
        path = [IO.Path]::GetRelativePath($source, $_.FullName)
        sha256 = (Get-FileHash -LiteralPath $_.FullName).Hash
    }
})
$inventory | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath (Join-Path $EvidenceDirectory 'inputs.json')
$libraryRoot = Join-Path $EvidenceDirectory 'tool-libraries'
New-Item -ItemType Directory -Path $libraryRoot | Out-Null
$tools = @($toolFiles | ForEach-Object {
    $path = Join-Path $bin $_
    if ($_ -notin @('verus.exe', 'rust_verify.exe')) {
        $path = Join-Path $libraryBin $_
    }
    if ($_ -notin @('verus.exe', 'rust_verify.exe')) {
        Copy-Item -LiteralPath $path -Destination $libraryRoot
    }
    [ordered]@{ path = $path; sha256 = (Get-FileHash -LiteralPath $path).Hash }
})
$env:VERUS_ROOT = $libraryRoot
Remove-Item Env:\VARGO_TARGET_DIR -ErrorAction SilentlyContinue
$candidate = @($candidateFiles | ForEach-Object {
    $path = Join-Path $VerusRoot $_
    $destination = Join-Path (Join-Path $EvidenceDirectory 'verus-change') $_
    New-Item -ItemType Directory -Path (Split-Path $destination -Parent) -Force | Out-Null
    Copy-Item -LiteralPath $path -Destination $destination
    [ordered]@{ path = $_; sha256 = (Get-FileHash -LiteralPath $path).Hash }
})
$arguments = @((Join-Path $source 'verus\lib.rs'), '--output-json',
    '--compile', '--edition=2021', '--num-threads', '2',
    '--rlimit', $Rlimit.ToString(),
    '--target', $Target, '-o', (Join-Path $EvidenceDirectory 'slice-writer.exe'))
if ($CpuDispatch) { $arguments += @('--cfg', 'feature="std"') }
if ($Focused) { $arguments += @('--verify-module', $Module) }
else { $arguments += '--no-cheating' }
$stdout = Join-Path $EvidenceDirectory 'stdout.log'
$stderr = Join-Path $EvidenceDirectory 'stderr.log'
& $verifier @arguments 1> $stdout 2> $stderr
$verifyExit = $LASTEXITCODE
$runtimeExit = $null
if ($verifyExit -eq 0) {
    & (Join-Path $EvidenceDirectory 'slice-writer.exe') 1> (Join-Path $EvidenceDirectory 'runtime.stdout.log') 2> (Join-Path $EvidenceDirectory 'runtime.stderr.log')
    $runtimeExit = $LASTEXITCODE
}
foreach ($entry in $inventory) {
    if ((Get-FileHash -LiteralPath (Join-Path $source $entry.path)).Hash -ne $entry.sha256) {
        throw "Frozen input changed: $($entry.path)"
    }
}
foreach ($entry in $tools) {
    if ((Get-FileHash -LiteralPath $entry.path).Hash -ne $entry.sha256) {
        throw "Tool artifact changed during verification: $($entry.path)"
    }
}
foreach ($entry in $candidate) {
    if ((Get-FileHash -LiteralPath (Join-Path $VerusRoot $entry.path)).Hash -ne $entry.sha256) {
        throw "Candidate source changed during verification: $($entry.path)"
    }
}
if ((Get-FileHash -LiteralPath (Join-Path $EvidenceDirectory 'verify-slice-writer.ps1')).Hash -ne
    (Get-FileHash -LiteralPath $PSCommandPath).Hash) {
    throw 'Candidate runner changed during verification'
}
$gitAfter = Get-CandidateGitState $VerusRoot
if ($gitAfter.revision -ne $gitBefore.revision) {
    throw 'Candidate Git revision changed during verification'
}
[ordered]@{
    scope = 'Experimental consumer of a new trusted vstd API; not production qualification'
    focused = [bool]$Focused
    consumer_only = [bool]$ConsumerOnly
    writer_owner = [bool]$WriterOwner
    window_owner = [bool]$WindowOwner
    pointer_cursor = [bool]$PointerCursor
    cpu_dispatch = [bool]$CpuDispatch
    window_clone = [bool]$WindowClone
    empty_owner = [bool]$EmptyOwner
    writer_handoff = [bool]$WriterHandoff
    owned_empty = [bool]$OwnedEmpty
    window_owned_empty = [bool]$WindowOwnedEmpty
    allocation_layout = [bool]$AllocationLayout
    allocation_partition = [bool]$AllocationPartition
    allocation_geometry = [bool]$AllocationGeometry
    reset_state = [bool]$ResetState
    reader_input = [bool]$ReaderInput
    gzip_strings = [bool]$GzipStrings
    header_storage = [bool]$HeaderStorage
    reader_owner = [bool]$ReaderOwner
    reader_cursor = [bool]$ReaderCursor
    reader_rewind = [bool]$ReaderRewind
    reader_parsers = [bool]$ReaderParsers
    reader_chunks = [bool]$ReaderChunks
    reader_payload = [bool]$ReaderPayload
    reader_header = [bool]$ReaderHeader
    reader_tables = [bool]$ReaderTables
    reset_keep = [bool]$ResetKeep
    dictionary_install = [bool]$DictionaryInstall
    back_config = [bool]$BackConfig
    reader_schedules = [bool]$ReaderSchedules
    encoder_window = [bool]$EncoderWindow
    encoder_slide = [bool]$EncoderSlide
    symbol_owner = [bool]$SymbolOwner
    symbol_writes = [bool]$SymbolWrites
    symbol_matches = [bool]$SymbolMatches
    symbol_clone = [bool]$SymbolClone
    owned_huffman = [bool]$OwnedHuffman
    owned_rle = [bool]$OwnedRle
    rle_counter = [bool]$RleCounter
    hash_slide = [bool]$HashSlide
    hash_chain = [bool]$HashChain
    hash_head = [bool]$HashHead
    hash_insert = [bool]$HashInsert
    hash_value = [bool]$HashValue
    hash_producers = [bool]$HashProducers
    hash_input = [bool]$HashInput
    hash_batch = [bool]$HashBatch
    hash_rolling_batch = [bool]$HashRollingBatch
    hash_batches_final = [bool]$HashBatchesFinal
    hash_batch_release = [bool]$HashBatchRelease
    hash_history = [bool]$HashHistory
    persistent_window = [bool]$PersistentWindow
    persistent_tables = [bool]$PersistentTables
    persistent_decoder = [bool]$PersistentDecoder
    persistent_symbols = [bool]$PersistentSymbols
    pending_owner = [bool]$PendingOwner
    pending_bits = [bool]$PendingBits
    bit_writer_owner = [bool]$BitWriterOwner
    stored_frame_owner = [bool]$StoredFrameOwner
    fixed_frame_owner = [bool]$FixedFrameOwner
    dynamic_frame_owner = [bool]$DynamicFrameOwner
    bit_writer_codes = [bool]$BitWriterCodes
    bit_writer_frames = [bool]$BitWriterFrames
    bit_writer_stored = [bool]$BitWriterStored
    state_block_reset = [bool]$StateBlockReset
    pending_output = [bool]$PendingOutput
    pending_output_accounting = [bool]$PendingOutputAccounting
    pending_raw_output = [bool]$PendingRawOutput
    bit_writer_output = [bool]$BitWriterOutput
    bit_writer_output_schedules = [bool]$BitWriterOutputSchedules
    bit_writer_output_progress = [bool]$BitWriterOutputProgress
    input_accounting = [bool]$InputAccounting
    stored_direct_header = [bool]$StoredDirectHeader
    stored_state = [bool]$StoredState
    stored_history = [bool]$StoredHistory
    stored_stream = [bool]$StoredStream
    stored_direct_stream = [bool]$StoredDirectStream
    stored_direct_batch = [bool]$StoredDirectBatch
    stored_raw_stream = [bool]$StoredRawStream
    stored_controller_history = [bool]$StoredControllerHistory
    stored_roundtrip = [bool]$StoredRoundtrip
    stored_decoder_state = [bool]$StoredDecoderState
    stored_dispatch = [bool]$StoredDispatch
    stored_decoder_control = [bool]$StoredDecoderControl
    stored_decoder_schedules = [bool]$StoredDecoderSchedules
    stored_decoder_io = [bool]$StoredDecoderIo
    stored_decoder_calls = [bool]$StoredDecoderCalls
    stored_decoder_call_io = [bool]$StoredDecoderCallIo
    stored_decoder_frames = [bool]$StoredDecoderFrames
    stored_decoder_history = [bool]$StoredDecoderHistory
    stored_decoder_controller = [bool]$StoredDecoderController
    stored_decoder_terminal = [bool]$StoredDecoderTerminal
    stored_decoder_cross_phase = [bool]$StoredDecoderCrossPhase
    stored_decoder_cross_phase_history = [bool]$StoredDecoderCrossPhaseHistory
    stored_decoder_cross_frame = [bool]$StoredDecoderCrossFrame
    stored_decoder_construction = [bool]$StoredDecoderConstruction
    stored_decoder_recycling = [bool]$StoredDecoderRecycling
    build_directory = $BuildDirectory
    selected_modules = $selectedModules
    target = $Target
    rlimit = $Rlimit
    candidate_pin = $CandidatePin
    candidate_pin_sha256 = if ($CandidatePin) { (Get-FileHash -LiteralPath $CandidatePin).Hash } else { $null }
    verifier = $version
    solver = $solverVersion
    solver_sha256 = (Get-FileHash -LiteralPath $Solver).Hash
    verus_base_revision = $gitAfter.revision
    verus_worktree_dirty = $gitAfter.dirty
    tool_files = $tools
    candidate_sources = $candidate
    arguments = $arguments
    verifier_exit = $verifyExit
    runtime_exit = $runtimeExit
    stdout_sha256 = (Get-FileHash -LiteralPath $stdout).Hash
    stderr_sha256 = (Get-FileHash -LiteralPath $stderr).Hash
    runner_sha256 = (Get-FileHash -LiteralPath $PSCommandPath).Hash
    original_root_sha256 = (Get-FileHash -LiteralPath (Join-Path $repo 'verus\lib.rs')).Hash
} | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath (Join-Path $EvidenceDirectory 'results.json')
Get-Content -LiteralPath $stdout
Get-Content -LiteralPath $stderr
if ($verifyExit -ne 0) { throw "Experimental verification failed: $verifyExit" }
if ($runtimeExit -ne 0) { throw "Experimental native execution failed: $runtimeExit" }
exit 0
