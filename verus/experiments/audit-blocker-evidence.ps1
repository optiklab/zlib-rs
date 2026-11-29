param(
    [Parameter(Mandatory)]
    [string]$EvidenceDirectory,
    [ValidateSet('full', 'qualified')]
    [string]$AcceptanceDirectoryPrefix = 'full',
    [ValidateSet('controls', 'controls-qualified', 'controls-reviewed', 'controls-corrected', 'controls-budget120', 'controls-retry', 'controls-final')]
    [string]$ControlDirectoryPrefix = 'controls-qualified',
    [ValidateSet('native-control-flow', 'native-control-flow-corrected')]
    [string]$NativeControlFlowDirectory = 'native-control-flow',
    [ValidateSet('x64', 'x86')]
    [string]$NativeAcceptanceTarget = 'x64',
    [switch]$ControlsUseInitialAcceptance,
    [switch]$WriterOwner,
    [switch]$WriterMatchBack,
    [switch]$WindowOwner,
    [switch]$WindowRelease,
    [switch]$WindowSetHave,
    [switch]$PointerCursor,
    [switch]$WindowInitialize,
    [switch]$WindowWriter,
    [switch]$PartialStore,
    [switch]$SharedRead,
    [switch]$RawChunkLoop,
    [switch]$WriterPaddedMatch,
    [switch]$WindowPaddedCopy,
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
    [switch]$StoredDecoderRecycling
)

$ErrorActionPreference = 'Stop'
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
if ($WindowInitialize -or $WindowWriter -or $PartialStore -or $SharedRead -or $RawChunkLoop -or $WriterPaddedMatch -or $WindowPaddedCopy -or $CpuDispatch) { $PointerCursor = $true }
if ($WindowRelease -or $WindowSetHave -or $PointerCursor) { $WindowOwner = $true }
if ($WriterMatchBack -or $WindowOwner) { $WriterOwner = $true }
$EvidenceDirectory = (Resolve-Path -LiteralPath $EvidenceDirectory).Path
if (Test-Path -LiteralPath (Join-Path $EvidenceDirectory 'audit.json')) {
    throw 'Refusing to overwrite evidence audit'
}

function Confirm-Hash([string]$Path, [string]$Expected) {
    if ($Expected -notmatch '^[0-9A-Fa-f]{64}$' -or
        (Get-FileHash -LiteralPath $Path).Hash -ne $Expected) {
        throw "Evidence hash mismatch: $Path"
    }
}

function Read-Record([string]$Directory) {
    Get-Content -LiteralPath (Join-Path $Directory 'results.json') -Raw | ConvertFrom-Json
}

function Confirm-Inventory([string]$Directory) {
    $inventory = @(Get-Content -LiteralPath (Join-Path $Directory 'inputs.json') -Raw | ConvertFrom-Json)
    foreach ($entry in $inventory) {
        Confirm-Hash (Join-Path (Join-Path $Directory 'source') $entry.path) $entry.sha256
    }
    return $inventory
}

$common = $null
$summary = foreach ($width in @('x64', 'x86')) {
    $acceptedDirectory = Join-Path $EvidenceDirectory "$AcceptanceDirectoryPrefix-$width"
    $accepted = Read-Record $acceptedDirectory
    $acceptedInputs = @(Confirm-Inventory $acceptedDirectory)
    $identities = @($acceptedInputs | ForEach-Object { "$($_.path):$($_.sha256)" })
    if ($null -ne $common -and (Compare-Object $common $identities)) {
        throw 'Target source snapshots differ'
    }
    $common = $identities
    $expectedVerified = if ($WindowClone) { 1961 } elseif ($CpuDispatch) { 1959 } elseif ($WindowPaddedCopy) { 1948 } elseif ($WriterPaddedMatch) { 1944 } elseif ($RawChunkLoop) { 1942 } elseif ($SharedRead) { 1937 } elseif ($PartialStore) { 1936 } elseif ($WindowWriter) { 1934 } elseif ($WindowInitialize) { 1931 } elseif ($PointerCursor) { 1930 } elseif ($WindowSetHave) { 1928 } elseif ($WindowRelease) { 1926 } elseif ($WindowOwner) { 1923 } elseif ($WriterMatchBack) { 1912 } elseif ($WriterOwner) { 1908 } else { 1888 }
    if ($EmptyOwner) { $expectedVerified = 1966 }
    if ($WriterHandoff) { $expectedVerified = 1969 }
    if ($OwnedEmpty) { $expectedVerified = 1974 }
    if ($WindowOwnedEmpty) { $expectedVerified = 1976 }
    if ($AllocationLayout) { $expectedVerified = 1981 }
    if ($AllocationPartition) { $expectedVerified = 1985 }
    if ($AllocationGeometry) { $expectedVerified = 1988 }
    if ($ResetState) { $expectedVerified = 1998 }
    if ($ReaderInput) { $expectedVerified = 2003 }
    if ($GzipStrings) { $expectedVerified = 2010 }
    if ($HeaderStorage) { $expectedVerified = 2015 }
    if ($ReaderOwner) { $expectedVerified = 2037 }
    if ($ReaderCursor) { $expectedVerified = 2041 }
    if ($ReaderRewind) { $expectedVerified = 2048 }
    if ($ReaderParsers) { $expectedVerified = 2054 }
    if ($ReaderChunks) { $expectedVerified = 2058 }
    if ($ReaderPayload) { $expectedVerified = 2065 }
    if ($ReaderHeader) { $expectedVerified = 2070 }
    if ($ReaderTables) { $expectedVerified = 2072 }
    if ($ResetKeep) { $expectedVerified = 2075 }
    if ($DictionaryInstall) { $expectedVerified = 2077 }
    if ($BackConfig) { $expectedVerified = 2079 }
    if ($ReaderSchedules) { $expectedVerified = 2081 }
    if ($EncoderWindow) { $expectedVerified = 2092 }
    if ($EncoderSlide) { $expectedVerified = 2094 }
    if ($SymbolOwner) { $expectedVerified = 2100 }
    if ($SymbolWrites) { $expectedVerified = 2106 }
    if ($SymbolMatches) { $expectedVerified = 2108 }
    if ($SymbolClone) { $expectedVerified = 2110 }
    if ($OwnedHuffman) { $expectedVerified = 2114 }
    if ($OwnedRle) { $expectedVerified = 2117 }
    if ($HashSlide) { $expectedVerified = 2120 }
    if ($HashChain) { $expectedVerified = 2129 }
    if ($HashHead) { $expectedVerified = 2139 }
    if ($HashInsert) { $expectedVerified = 2141 }
    if ($HashValue) { $expectedVerified = 2154 }
    if ($HashProducers) { $expectedVerified = 2158 }
    if ($HashInput) { $expectedVerified = 2161 }
    if ($HashBatch) { $expectedVerified = 2166 }
    if ($HashRollingBatch) { $expectedVerified = 2171 }
    if ($HashBatchRelease) { $expectedVerified = 2176 }
    if ($HashHistory) { $expectedVerified = 2183 }
    if ($PersistentWindow) { $expectedVerified = 2199 }
    if ($PersistentTables) { $expectedVerified = 2208 }
    if ($PersistentDecoder) { $expectedVerified = 2218 }
    if ($PersistentSymbols) { $expectedVerified = 2225 }
    if ($PendingOwner) { $expectedVerified = 2243 }
    if ($PendingBits) { $expectedVerified = 2248 }
    if ($BitWriterOwner) { $expectedVerified = 2261 }
    if ($StoredFrameOwner) { $expectedVerified = 2263 }
    if ($FixedFrameOwner) { $expectedVerified = 2265 }
    if ($DynamicFrameOwner) { $expectedVerified = 2267 }
    if ($BitWriterCodes) { $expectedVerified = 2278 }
    if ($BitWriterFrames) { $expectedVerified = 2280 }
    if ($BitWriterStored) { $expectedVerified = 2281 }
    if ($StateBlockReset) { $expectedVerified = 2282 }
    if ($PendingOutput) { $expectedVerified = 2284 }
    if ($PendingOutputAccounting) { $expectedVerified = 2285 }
    if ($PendingRawOutput) { $expectedVerified = 2287 }
    if ($BitWriterOutput) { $expectedVerified = 2289 }
    if ($BitWriterOutputSchedules) { $expectedVerified = 2291 }
    if ($BitWriterOutputProgress) { $expectedVerified = 2292 }
    if ($InputAccounting) { $expectedVerified = 2294 }
    if ($StoredDirectHeader) { $expectedVerified = 2297 }
    if ($StoredState) { $expectedVerified = 2304 }
    if ($StoredHistory) { $expectedVerified = 2310 }
    if ($StoredStream) { $expectedVerified = 2321 }
    if ($StoredDirectStream) { $expectedVerified = 2327 }
    if ($StoredDirectBatch) { $expectedVerified = 2330 }
    if ($StoredRawStream) { $expectedVerified = 2334 }
    if ($StoredControllerHistory) { $expectedVerified = 2347 }
    if ($StoredRoundtrip) { $expectedVerified = 2362 }
    if ($StoredDecoderState) { $expectedVerified = 2372 }
    if ($StoredDispatch) { $expectedVerified = 2377 }
    if ($StoredDecoderControl) { $expectedVerified = 2391 }
    if ($StoredDecoderSchedules) { $expectedVerified = 2406 }
    if ($StoredDecoderIo) { $expectedVerified = 2423 }
    if ($StoredDecoderCalls) { $expectedVerified = 2435 }
    if ($StoredDecoderCallIo) { $expectedVerified = 2440 }
    if ($StoredDecoderFrames) { $expectedVerified = 2450 }
    if ($StoredDecoderHistory) { $expectedVerified = 2454 }
    if ($StoredDecoderController) { $expectedVerified = 2467 }
    if ($StoredDecoderTerminal) { $expectedVerified = 2469 }
    if ($StoredDecoderCrossPhase) { $expectedVerified = 2479 }
    if ($StoredDecoderCrossPhaseHistory) { $expectedVerified = 2481 }
    if ($StoredDecoderCrossFrame) { $expectedVerified = 2496 }
    if ($StoredDecoderConstruction) { $expectedVerified = 2505 }
    if ($StoredDecoderRecycling) { $expectedVerified = 2514 }
    $expectedCandidateSources = if ($EmptyOwner) { 16 } elseif ($CpuDispatch) { 14 } else { 11 }
    $acceptanceNames = if ($PointerCursor -or -not $WriterOwner) {
        @("$AcceptanceDirectoryPrefix-$width", "pin-$AcceptanceDirectoryPrefix-$width")
    } else { @("$AcceptanceDirectoryPrefix-$width") }
    foreach ($name in $acceptanceNames) {
        $directory = Join-Path $EvidenceDirectory $name
        $record = Read-Record $directory
        $result = (Get-Content -LiteralPath (Join-Path $directory 'stdout.log') -Raw | ConvertFrom-Json).'verification-results'
        if ($record.focused -or $record.consumer_only -or $record.verifier_exit -ne 0 -or
            $record.verus_base_revision -notmatch '^[0-9a-f]{40}$' -or
            $record.runtime_exit -ne 0 -or $record.target -ne $accepted.target -or
            $record.rlimit -ne 40 -or $result.errors -ne 0 -or $result.verified -ne $expectedVerified -or
            ($WriterOwner -and -not $record.writer_owner) -or
            ($WindowOwner -and -not $record.window_owner) -or
            ($PointerCursor -and (-not $record.pointer_cursor -or $record.candidate_sources.Count -ne $expectedCandidateSources)) -or
            ($CpuDispatch -and (-not $record.cpu_dispatch -or 'feature="std"' -notin $record.arguments)) -or
            ($WindowClone -and -not $record.window_clone) -or
            ($EmptyOwner -and -not $record.empty_owner) -or
            ($WriterHandoff -and -not $record.writer_handoff) -or
            ($OwnedEmpty -and -not $record.owned_empty) -or
            ($WindowOwnedEmpty -and -not $record.window_owned_empty) -or
            ($AllocationLayout -and -not $record.allocation_layout) -or
            ($AllocationPartition -and -not $record.allocation_partition) -or
            ($AllocationGeometry -and -not $record.allocation_geometry) -or
            ($ResetState -and -not $record.reset_state) -or
            [bool]$record.reader_input -ne [bool]$ReaderInput -or
            [bool]$record.gzip_strings -ne [bool]$GzipStrings -or
            [bool]$record.header_storage -ne [bool]$HeaderStorage -or
            [bool]$record.reader_owner -ne [bool]$ReaderOwner -or
            [bool]$record.reader_cursor -ne [bool]$ReaderCursor -or
            [bool]$record.reader_rewind -ne [bool]$ReaderRewind -or
            [bool]$record.reader_parsers -ne [bool]$ReaderParsers -or
            [bool]$record.reader_chunks -ne [bool]$ReaderChunks -or
            [bool]$record.reader_payload -ne [bool]$ReaderPayload -or
            [bool]$record.reader_header -ne [bool]$ReaderHeader -or
            [bool]$record.reader_tables -ne [bool]$ReaderTables -or
            [bool]$record.reset_keep -ne [bool]$ResetKeep -or
            [bool]$record.dictionary_install -ne [bool]$DictionaryInstall -or
            [bool]$record.back_config -ne [bool]$BackConfig -or
            [bool]$record.reader_schedules -ne [bool]$ReaderSchedules -or
            [bool]$record.encoder_window -ne [bool]$EncoderWindow -or
            [bool]$record.encoder_slide -ne [bool]$EncoderSlide -or
            [bool]$record.symbol_owner -ne [bool]$SymbolOwner -or
            [bool]$record.symbol_writes -ne [bool]$SymbolWrites -or
            [bool]$record.symbol_matches -ne [bool]$SymbolMatches -or
            [bool]$record.symbol_clone -ne [bool]$SymbolClone -or
            [bool]$record.owned_huffman -ne [bool]$OwnedHuffman -or
            [bool]$record.owned_rle -ne [bool]$OwnedRle -or
            [bool]$record.rle_counter -ne [bool]$RleCounter -or
            [bool]$record.hash_slide -ne [bool]$HashSlide -or
            [bool]$record.hash_chain -ne [bool]$HashChain -or
            [bool]$record.hash_head -ne [bool]$HashHead -or
            [bool]$record.hash_insert -ne [bool]$HashInsert -or
            [bool]$record.hash_value -ne [bool]$HashValue -or
            [bool]$record.hash_producers -ne [bool]$HashProducers -or
            [bool]$record.hash_input -ne [bool]$HashInput -or
            [bool]$record.hash_batch -ne [bool]$HashBatch -or
            [bool]$record.hash_rolling_batch -ne [bool]$HashRollingBatch -or
            [bool]$record.hash_batches_final -ne [bool]$HashBatchesFinal -or
            [bool]$record.hash_batch_release -ne [bool]$HashBatchRelease -or
            [bool]$record.hash_history -ne [bool]$HashHistory -or
            [bool]$record.persistent_window -ne [bool]$PersistentWindow -or
            [bool]$record.persistent_tables -ne [bool]$PersistentTables -or
            [bool]$record.persistent_decoder -ne [bool]$PersistentDecoder -or
            [bool]$record.persistent_symbols -ne [bool]$PersistentSymbols -or
            [bool]$record.pending_owner -ne [bool]$PendingOwner -or
            [bool]$record.pending_bits -ne [bool]$PendingBits -or
            [bool]$record.bit_writer_owner -ne [bool]$BitWriterOwner -or
            [bool]$record.stored_frame_owner -ne [bool]$StoredFrameOwner -or
            [bool]$record.fixed_frame_owner -ne [bool]$FixedFrameOwner -or
            [bool]$record.dynamic_frame_owner -ne [bool]$DynamicFrameOwner -or
            [bool]$record.bit_writer_codes -ne [bool]$BitWriterCodes -or
            [bool]$record.bit_writer_frames -ne [bool]$BitWriterFrames -or
            [bool]$record.bit_writer_stored -ne [bool]$BitWriterStored -or
            [bool]$record.state_block_reset -ne [bool]$StateBlockReset -or
            [bool]$record.pending_output -ne [bool]$PendingOutput -or
            [bool]$record.pending_output_accounting -ne [bool]$PendingOutputAccounting -or
            [bool]$record.pending_raw_output -ne [bool]$PendingRawOutput -or
            [bool]$record.bit_writer_output -ne [bool]$BitWriterOutput -or
            [bool]$record.bit_writer_output_schedules -ne [bool]$BitWriterOutputSchedules -or
            [bool]$record.bit_writer_output_progress -ne [bool]$BitWriterOutputProgress -or
            [bool]$record.input_accounting -ne [bool]$InputAccounting -or
            [bool]$record.stored_direct_header -ne [bool]$StoredDirectHeader -or
            [bool]$record.stored_state -ne [bool]$StoredState -or
            [bool]$record.stored_history -ne [bool]$StoredHistory -or
            [bool]$record.stored_stream -ne [bool]$StoredStream -or
            [bool]$record.stored_direct_stream -ne [bool]$StoredDirectStream -or
            [bool]$record.stored_direct_batch -ne [bool]$StoredDirectBatch -or
            [bool]$record.stored_raw_stream -ne [bool]$StoredRawStream -or
            [bool]$record.stored_controller_history -ne [bool]$StoredControllerHistory -or
            [bool]$record.stored_roundtrip -ne [bool]$StoredRoundtrip -or
            [bool]$record.stored_decoder_state -ne [bool]$StoredDecoderState -or
            [bool]$record.stored_dispatch -ne [bool]$StoredDispatch -or
            [bool]$record.stored_decoder_control -ne [bool]$StoredDecoderControl -or
            [bool]$record.stored_decoder_schedules -ne [bool]$StoredDecoderSchedules -or
            [bool]$record.stored_decoder_io -ne [bool]$StoredDecoderIo -or
            [bool]$record.stored_decoder_calls -ne [bool]$StoredDecoderCalls -or
            [bool]$record.stored_decoder_call_io -ne [bool]$StoredDecoderCallIo -or
            [bool]$record.stored_decoder_frames -ne [bool]$StoredDecoderFrames -or
            [bool]$record.stored_decoder_history -ne [bool]$StoredDecoderHistory -or
            [bool]$record.stored_decoder_controller -ne [bool]$StoredDecoderController -or
            [bool]$record.stored_decoder_terminal -ne [bool]$StoredDecoderTerminal -or
            [bool]$record.stored_decoder_cross_phase -ne [bool]$StoredDecoderCrossPhase -or
            [bool]$record.stored_decoder_cross_phase_history -ne [bool]$StoredDecoderCrossPhaseHistory -or
            [bool]$record.stored_decoder_cross_frame -ne [bool]$StoredDecoderCrossFrame -or
            [bool]$record.stored_decoder_construction -ne [bool]$StoredDecoderConstruction -or
            [bool]$record.stored_decoder_recycling -ne [bool]$StoredDecoderRecycling -or
            -not $result.'is-verifying-entire-crate' -or $result.'encountered-vir-error' -or
            '--no-cheating' -notin $record.arguments) {
            throw "Not unrestricted acceptance: $name"
        }
        Confirm-Hash (Join-Path $directory 'stdout.log') $record.stdout_sha256
        Confirm-Hash (Join-Path $directory 'stderr.log') $record.stderr_sha256
        Confirm-Hash (Join-Path $directory 'verify-slice-writer.ps1') $record.runner_sha256
        $inventory = @(Confirm-Inventory $directory)
        if (Compare-Object $common @($inventory | ForEach-Object { "$($_.path):$($_.sha256)" })) {
            throw "Replay source differs: $name"
        }
        foreach ($tool in $record.tool_files) {
            Confirm-Hash $tool.path $tool.sha256
            $leaf = [IO.Path]::GetFileName($tool.path)
            if ($leaf -notin @('verus.exe', 'rust_verify.exe')) {
                Confirm-Hash (Join-Path (Join-Path $directory 'tool-libraries') $leaf) $tool.sha256
            }
        }
        foreach ($source in $record.candidate_sources) {
            Confirm-Hash (Join-Path (Join-Path $directory 'verus-change') $source.path) $source.sha256
        }
        if ($name.StartsWith('pin-')) {
            if ($record.candidate_pin -ne (Join-Path $acceptedDirectory 'results.json')) {
                throw "Wrong pin reference: $name"
            }
        }
        if ($record.candidate_pin) {
            Confirm-Hash $record.candidate_pin $record.candidate_pin_sha256
        }
    }

    $controlsName = if ($ReaderInput) { "$ControlDirectoryPrefix-$width" } elseif ($ResetState) { "controls-$width" } elseif ($EmptyOwner -or -not $WriterOwner) { "controls-final-$width" } else { "controls-$width" }
    $controlsDirectory = Join-Path $EvidenceDirectory $controlsName
    $controls = Read-Record $controlsDirectory
    $controlAcceptanceDirectory = if ($ResetState -and -not $ControlsUseInitialAcceptance) {
        Join-Path $EvidenceDirectory "pin-$AcceptanceDirectoryPrefix-$width"
    } else { $acceptedDirectory }
    if ($controls.acceptance -ne $controlAcceptanceDirectory) {
        throw "Wrong control acceptance reference: $width"
    }
    Confirm-Hash (Join-Path $controlAcceptanceDirectory 'results.json') $controls.acceptance_sha256
    Confirm-Hash (Join-Path $controlsDirectory 'check-blocker-controls.ps1') $controls.runner_sha256
    $expectedCases = @('equivalent-length-range', 'wrong-length-base', 'wrong-record-count')
    if ($WriterOwner) {
        $expectedCases = @('equivalent-writer-remaining', 'wrong-writer-initial-filled',
            'wrong-writer-literal', 'wrong-writer-borrow-extent',
            'overlapping-writer-owners', 'escaping-writer-filled-borrow')
    }
    $expectedSemantic = if ($WriterOwner) { 3 } else { 2 }
    if ($WriterMatchBack) {
        $expectedCases += @('wrong-writer-match-length', 'wrong-writer-match-distance')
        $expectedSemantic = 5
    }
    $expectedBorrow = if ($WriterOwner) { 2 } else { 0 }
    if ($WindowOwner) {
        $expectedCases = @('equivalent-window-size', 'wrong-window-initial-have',
            'wrong-window-clear', 'wrong-window-append', 'wrong-window-borrow-extent',
            'overlapping-window-owners', 'escaping-window-prefix-borrow')
        $expectedSemantic = 4
    }
    if ($WindowRelease) {
        $expectedCases = @('equivalent-window-release', 'wrong-window-release-pointer',
            'wrong-window-release-length', 'wrong-window-mutable-pointer', 'window-release-while-borrowed')
        $expectedSemantic = 3
        $expectedBorrow = 1
    }
    if ($WindowSetHave) {
        $expectedCases = @('equivalent-window-set-have', 'wrong-window-set-have',
            'wrong-window-set-have-cursor', 'missing-window-set-have-initialization')
        $expectedSemantic = 3
        $expectedBorrow = 0
    }
    if ($PointerCursor) {
        $expectedCases = @('equivalent-writer-cursor', 'wrong-writer-cursor-offset',
            'wrong-writer-cursor-pointer', 'wrong-writer-cursor-frame', 'paired-wrong-writer-cursor')
        $expectedSemantic = 4
        $expectedBorrow = 0
    }
    if ($WindowInitialize) {
        $expectedCases = @('equivalent-window-initialize', 'wrong-window-initialize-byte',
            'short-window-initialize-extent', 'wrong-window-initialize-cursor',
            'missing-window-initialize-call')
        $expectedSemantic = 4
        $expectedBorrow = 0
    }
    if ($WindowWriter) {
        $expectedCases = @('equivalent-window-writer-copy', 'wrong-window-writer-count',
            'wrong-window-writer-range', 'wrong-window-writer-frame',
            'paired-wrong-window-writer-copy', 'overlapping-window-writer')
        $expectedSemantic = 4
        $expectedBorrow = 1
    }
    if ($PartialStore) {
        $expectedCases = @('equivalent-partial-store', 'wrong-partial-store-values',
            'overwide-partial-store-borrow', 'paired-wrong-partial-store', 'partial-store-while-owned')
        $expectedSemantic = 3
        $expectedBorrow = 1
    }
    if ($SharedRead) {
        $expectedCases = @('equivalent-shared-read', 'wrong-shared-read-values',
            'overwide-shared-read', 'paired-wrong-shared-read', 'shared-read-while-owned')
        $expectedSemantic = 3
        $expectedBorrow = 1
    }
    if ($RawChunkLoop) {
        $expectedCases = @('equivalent-raw-copy-loop', 'short-raw-copy-store',
            'wrong-raw-copy-cursor', 'overwide-raw-copy-tail',
            'paired-noop-raw-copy', 'overlapping-raw-copy-permissions')
        $expectedSemantic = 4
        $expectedBorrow = 1
    }
    if ($WriterPaddedMatch) {
        $expectedCases = @('equivalent-padded-match', 'short-padded-overlap',
            'wrong-padded-match-source', 'missing-padded-match-read-space',
            'paired-noop-padded-match', 'padded-match-while-borrowed')
        $expectedSemantic = 4
        $expectedBorrow = 1
    }
    if ($WindowPaddedCopy) {
        $expectedCases = @('equivalent-padded-window', 'wrong-padded-window-source',
            'wrong-padded-window-filled', 'missing-padded-window-validity',
            'paired-noop-padded-window', 'window-release-with-shared-storage')
        $expectedSemantic = 4
        $expectedBorrow = 1
    }
    if ($CpuDispatch) {
        $expectedCases = @('equivalent-match-dispatch', 'wrong-match-dispatch-length',
            'wrong-window-dispatch-range', 'invalid-runtime-match-width',
            'paired-noop-public-match', 'dispatch-match-while-borrowed')
        $expectedSemantic = 4
        $expectedBorrow = 1
    }
    if ($WindowClone) {
        $expectedCases = @('equivalent-window-clone', 'wrong-window-clone-metadata',
            'wrong-window-clone-pointer', 'wrong-window-clone-contents',
            'paired-zero-window-clone', 'overlapping-window-clone')
        $expectedSemantic = 4
        $expectedBorrow = 1
    }
    if ($EmptyOwner) {
        $expectedCases = @('equivalent-empty-length', 'wrong-empty-length',
            'wrong-empty-window-next', 'empty-permission-nonempty-range',
            'paired-empty-window-next', 'overlapping-empty-owners')
        $expectedSemantic = 4
        $expectedBorrow = 1
    }
    if ($WriterHandoff) {
        $expectedCases = @('equivalent-writer-handoff', 'wrong-taken-writer-prefix',
            'wrong-restored-writer-prefix', 'missing-empty-restore-premise',
            'paired-reset-restored-prefix', 'writer-handoff-while-borrowed')
        $expectedSemantic = 4
        $expectedBorrow = 1
    }
    if ($OwnedEmpty) {
        $expectedCases += 'nonempty-as-owned-empty'
        $expectedSemantic = 5
    }
    if ($WindowOwnedEmpty) {
        $expectedCases = @('equivalent-window-take', 'wrong-taken-window-history',
            'wrong-taken-window-cursor', 'wrong-window-take-placeholder',
            'paired-reset-taken-window-cursor', 'window-take-while-borrowed',
            'nonempty-as-owned-empty')
        $expectedSemantic = 5
        $expectedBorrow = 1
    }
    if ($AllocationLayout) {
        $expectedCases += @('overlapping-allocation-ranges', 'missing-allocation-alignment-slack')
        $expectedSemantic += 2
    }
    if ($AllocationPartition) {
        $expectedCases += @('overlapping-partition-permissions', 'missing-reclaimed-padding',
            'reclaim-with-live-window')
        $expectedSemantic += 2
        $expectedBorrow += 1
    }
    if ($AllocationGeometry) {
        $expectedCases += @('missing-callback-header-extent', 'missing-callback-header-branch',
            'misaligned-callback-header-bump')
        $expectedSemantic += 3
    }
    $expectedEquivalent = 1
    if ($ResetState) {
        $expectedCases += @('equivalent-dictionary-tail', 'missing-dictionary-tail-copy',
            'missing-dictionary-head-copy', 'clobbered-dictionary-spare-cell',
            'paired-physical-dictionary-order', 'reject-accepted-zero-width',
            'mutate-rejected-configuration', 'clear-window-before-config-validation',
            'drop-reset-high-flags', 'retain-reset-reader-bits')
        $expectedSemantic += 9
        $expectedEquivalent = 2
    }
    if ($ReaderInput) {
        $expectedCases = @('equivalent-reader-empty', 'reader-clear-after-shared-borrow',
            'wrong-reader-borrow-offset', 'wrong-reader-empty-length', 'missing-reader-initialization',
            'skipped-reader-cursor', 'overadvanced-reader-cursor', 'empty-reader-requires-permission',
            'paired-noop-reader-fill', 'reader-clear-with-live-shared-borrow')
        $expectedEquivalent = 2
        $expectedSemantic = 7
        $expectedBorrow = 1
    }
    if ($GzipStrings) {
        $expectedCases = @('equivalent-gzip-zero', 'wrong-gzip-zero-predicate',
            'excluded-gzip-terminator', 'missing-gzip-unterminated-input',
            'overconsumed-gzip-input', 'paired-unbounded-gzip-prefix',
            'missing-gzip-prior-nonzero')
        $expectedEquivalent = 1
        $expectedSemantic = 6
        $expectedBorrow = 0
    }
    if ($HeaderStorage) {
        $expectedCases = @('equivalent-header-minimum', 'header-write-after-shared-borrow',
            'missing-header-copy', 'wrong-header-offset', 'overread-header-input',
            'missing-header-filled', 'overwide-header-borrow', 'paired-noop-header-append',
            'header-write-with-live-shared-borrow')
        $expectedEquivalent = 2
        $expectedSemantic = 6
        $expectedBorrow = 1
    }
    if ($ReaderOwner) {
        $expectedCases = @('equivalent-reader-owner-remaining', 'reader-owner-clear-after-use',
            'wrong-reader-owner-empty-count', 'wrong-reader-owner-end',
            'wrong-reader-owner-fill-target', 'stale-reader-owner-offset',
            'missing-reader-owner-consumption', 'paired-zero-reader-owner-peek',
            'reader-owner-clear-before-use')
        $expectedEquivalent = 2
        $expectedSemantic = 6
        $expectedBorrow = 1
    }
    if ($ReaderCursor) {
        $expectedCases = @('equivalent-wide-reader-cursor', 'equivalent-reader-advance-minimum',
            'skipped-wide-reader-cursor', 'short-wide-reader-borrow',
            'wrong-wide-reader-count', 'paired-noop-reader-advance', 'missing-wide-reader-cache')
        $expectedEquivalent = 2
        $expectedSemantic = 5
        $expectedBorrow = 0
    }
    if ($ReaderRewind) {
        $expectedCases = @('equivalent-reader-rewind-displacement', 'equivalent-reader-read-minimum',
            'wrong-reader-rewind-direction', 'missing-reader-retained-initialization',
            'missing-reader-rewind-correspondence', 'relaxed-reader-rewind-prime-budget',
            'wrong-reader-sync-length', 'missing-reader-output-copy', 'paired-noop-reader-rewind')
        $expectedEquivalent = 2
        $expectedSemantic = 7
        $expectedBorrow = 0
    }
    if ($ReaderParsers) {
        $expectedCases = @('equivalent-reader-block-return', 'equivalent-reader-length-validation',
            'skipped-reader-block-cursor', 'skipped-reader-stored-cursor',
            'wrong-reader-stored-outcome', 'wrong-reader-identifier-value',
            'ignored-reader-length-validation', 'paired-noop-reader-stored',
            'paired-noop-reader-identifier')
        $expectedEquivalent = 2
        $expectedSemantic = 7
        $expectedBorrow = 0
    }
    if ($ReaderChunks) {
        $expectedCases = @('equivalent-identifier-chunk-minimum', 'equivalent-length-chunk-minimum',
            'wrong-identifier-chunk-offset', 'reset-length-chunk-cache',
            'missing-length-consumption-contract', 'zero-identifier-chunk-budget',
            'wrong-length-consumption-limit')
        $expectedEquivalent = 2
        $expectedSemantic = 5
        $expectedBorrow = 0
    }
    if ($ReaderPayload) {
        $expectedCases = @('equivalent-reader-literal-return', 'equivalent-reader-distance-return',
            'wrong-reader-need-bits-status', 'skipped-reader-literal-cursor',
            'skipped-reader-distance-cursor', 'skipped-reader-length-extra-cursor',
            'skipped-reader-distance-extra-cursor', 'ignored-reader-distance-strictness',
            'paired-noop-reader-length-extra')
        $expectedEquivalent = 2
        $expectedSemantic = 7
        $expectedBorrow = 0
    }
    if ($ReaderHeader) {
        $expectedCases = @('equivalent-reader-header-return', 'equivalent-reader-buffered-byte-division',
            'wrong-reader-buffered-byte-budget', 'wrong-reader-header-allowed',
            'wrong-reader-header-checksum', 'missing-reader-header-limit-contract')
        $expectedEquivalent = 2
        $expectedSemantic = 4
        $expectedBorrow = 0
    }
    if ($ReaderTables) {
        $expectedCases = @('equivalent-reader-tables-return', 'equivalent-reader-tables-clamp',
            'skipped-reader-tables-cursor', 'overwritten-reader-literal-frame',
            'wrong-reader-tables-outcome', 'missing-reader-table-symbol-readiness')
        $expectedEquivalent = 2
        $expectedSemantic = 4
        $expectedBorrow = 0
    }
    if ($ResetKeep) {
        $expectedCases = @('equivalent-reset-keep-return', 'equivalent-reset-back-sentinel',
            'skipped-reset-totals', 'skipped-reset-metadata', 'skipped-reset-reader',
            'skipped-reset-header-detach', 'wrong-reset-back-sentinel', 'missing-reset-back-contract')
        $expectedEquivalent = 2
        $expectedSemantic = 6
        $expectedBorrow = 0
    }
    if ($DictionaryInstall) {
        $expectedCases = @('equivalent-dictionary-wrapper-check', 'equivalent-dictionary-flag',
            'skipped-dictionary-phase-check', 'skipped-dictionary-identifier-check',
            'skipped-dictionary-history-copy', 'wrong-dictionary-installed-flag',
            'changed-rejected-dictionary-flags', 'missing-installed-dictionary-history')
        $expectedEquivalent = 2
        $expectedSemantic = 6
        $expectedBorrow = 0
    }
    if ($BackConfig) {
        $expectedCases = @('equivalent-back-width-check', 'equivalent-back-window-size',
            'narrowed-back-width-check', 'accepted-invalid-back-width', 'wrong-back-window-size',
            'rejected-valid-back-width', 'premature-back-window-shift')
        $expectedEquivalent = 2
        $expectedSemantic = 5
        $expectedBorrow = 0
    }
    if ($ReaderSchedules) {
        $expectedCases = @('equivalent-schedule-loop-guard', 'equivalent-schedule-budget-clamp',
            'zero-schedule-offered-take', 'wrong-schedule-input-offset', 'reset-schedule-buffered-prefix',
            'early-schedule-budget-exhaustion', 'wrong-scheduled-length-validation')
        $expectedEquivalent = 2
        $expectedSemantic = 5
        $expectedBorrow = 0
    }
    if ($EncoderWindow) {
        $expectedCases = @('equivalent-encoder-capacity', 'equivalent-encoder-shared-length',
            'wrong-encoder-capacity', 'wrong-encoder-pointer', 'short-encoder-shared-borrow',
            'uninitialized-encoder-mutable-borrow', 'missing-encoder-mutable-frame',
            'overlapping-encoder-mutable-borrows')
        $expectedEquivalent = 2
        $expectedSemantic = 5
        $expectedBorrow = 1
    }
    if ($EncoderSlide) {
        $expectedCases = @('equivalent-encoder-slide-size', 'equivalent-encoder-slide-reborrow',
            'wrong-encoder-slide-size', 'swapped-encoder-slide-metadata', 'skipped-encoder-slide',
            'missing-encoder-slide-frame')
        $expectedEquivalent = 2
        $expectedSemantic = 4
        $expectedBorrow = 0
    }
    if ($SymbolOwner) {
        $expectedCases = @('equivalent-symbol-capacity', 'equivalent-symbol-prefix',
            'uninitialized-symbol-tail-borrow', 'wrong-symbol-initial-byte',
            'skipped-symbol-tree-initialization', 'wrong-symbol-fixed-cost',
            'missing-symbol-initial-content-frame', 'symbol-initialize-with-live-view')
        $expectedEquivalent = 2
        $expectedSemantic = 5
        $expectedBorrow = 1
    }
    if ($SymbolWrites) {
        $expectedCases = @('equivalent-symbol-write-extent', 'equivalent-symbol-clear-block',
            'wrong-symbol-literal-byte', 'short-symbol-write-extent', 'wrong-symbol-clear-byte',
            'missing-symbol-record-append', 'symbol-tally-with-live-view')
        $expectedEquivalent = 2
        $expectedSemantic = 4
        $expectedBorrow = 1
    }
    if ($SymbolMatches) {
        $expectedCases = @('equivalent-owned-match-distance', 'equivalent-owned-match-counter',
            'wrong-owned-match-length', 'discarded-owned-match-counter',
            'missing-owned-match-histogram', 'symbol-match-with-live-view')
        $expectedEquivalent = 2
        $expectedSemantic = 3
        $expectedBorrow = 1
    }
    if ($SymbolClone) {
        $expectedCases = @('equivalent-symbol-clone-capacity', 'equivalent-symbol-clone-prefix',
            'skipped-symbol-clone-copy', 'wrong-symbol-clone-prefix',
            'missing-symbol-clone-content-frame', 'overlapping-symbol-clone')
        $expectedEquivalent = 2
        $expectedSemantic = 3
        $expectedBorrow = 1
    }
    if ($OwnedHuffman) {
        $expectedCases = @('equivalent-owned-huff-tree', 'equivalent-owned-huff-start',
            'empty-owned-huff-source', 'swapped-owned-huff-cursors',
            'missing-owned-huff-input-prefix', 'owned-huff-with-live-view')
        $expectedEquivalent = 2
        $expectedSemantic = 3
        $expectedBorrow = 1
    }
    if ($OwnedRle) {
        $expectedCases = @('equivalent-owned-rle-size', 'equivalent-owned-rle-prior',
            'empty-owned-rle-source', 'zero-owned-rle-history',
            'missing-owned-rle-input-prefix', 'owned-rle-with-live-view')
        $expectedEquivalent = 2
        $expectedSemantic = 3
        $expectedBorrow = 1
    }
    if ($RleCounter) {
        $expectedCases = @('equivalent-owned-rle-size', 'equivalent-owned-rle-prior',
            'reset-rle-step-counter', 'missing-owned-rle-counter',
            'wrong-rle-initial-counter', 'owned-rle-with-live-view')
    }
    if ($HashSlide) {
        $expectedCases = @('equivalent-hash-slide-increment', 'equivalent-hash-slide-block',
            'zero-hash-slide-values', 'reversed-hash-slide-subtraction', 'skipped-final-hash-element')
        $expectedBorrow = 0
    }
    if ($HashChain) {
        $expectedCases = @('equivalent-hash-chain-capacity', 'equivalent-hash-chain-shared-length',
            'short-hash-chain-shared-length', 'shifted-hash-chain-mutable-pointer',
            'missing-hash-chain-mutable-frame', 'hash-chain-with-live-view')
        $expectedBorrow = 1
    }
    if ($HashHead) {
        $expectedCases = @('equivalent-hash-head-increment', 'equivalent-hash-head-shared-length',
            'short-hash-head-shared-length', 'wrong-hash-head-clear-value',
            'missing-hash-head-clear-frame', 'hash-head-with-live-view')
        $expectedBorrow = 1
    }
    if ($HashInsert) {
        $expectedCases = @('equivalent-hash-insert-condition', 'equivalent-hash-insert-index',
            'wrong-hash-insert-link', 'wrong-hash-insert-head',
            'missing-hash-insert-link-frame', 'hash-insert-with-live-view')
        $expectedBorrow = 1
    }
    if ($HashValue) {
        $expectedCases = @('equivalent-hash-factor', 'equivalent-rolling-mask',
            'zero-hash-for-one', 'unmasked-rolling-hash', 'unmasked-hash-link-index')
        $expectedBorrow = 0
    }
    if ($HashProducers) {
        $expectedCases = @('equivalent-standard-producer-value', 'equivalent-rolling-producer-value',
            'unmasked-standard-producer-index', 'reset-rolling-producer-history',
            'missing-standard-producer-head-frame')
        $expectedBorrow = 0
    }
    if ($HashInput) {
        $expectedCases = @('equivalent-hash-input-index', 'equivalent-rolling-input-offset',
            'wrong-hash-input-word', 'wrong-rolling-input-byte', 'missing-hash-input-word-contract')
        $expectedBorrow = 0
    }
    if ($HashBatch) {
        $expectedCases = @('equivalent-hash-batch-count', 'equivalent-hash-batch-position',
            'wrong-hash-batch-word', 'wrong-hash-batch-count', 'missing-hash-batch-table-contract')
        $expectedBorrow = 0
    }
    if ($HashRollingBatch) {
        $expectedCases = @('equivalent-rolling-batch-position', 'equivalent-rolling-batch-byte',
            'wrong-rolling-batch-history', 'wrong-rolling-batch-byte', 'missing-rolling-batch-table-contract')
        $expectedBorrow = 0
    }
    if ($HashBatchesFinal) {
        $expectedCases = @('equivalent-hash-batch-count', 'wrong-hash-batch-word',
            'wrong-hash-batch-count', 'missing-hash-batch-table-contract',
            'equivalent-rolling-batch-position', 'wrong-rolling-batch-history',
            'wrong-rolling-batch-byte', 'missing-rolling-batch-table-contract')
        $expectedSemantic = 6
    }
    if ($HashBatchRelease) {
        $expectedCases = @('equivalent-hash-batch-release-capacity', 'equivalent-hash-batch-release-mask',
            'wrong-hash-batch-release-mask', 'wrong-hash-batch-release-size',
            'wrong-hash-batch-release-history', 'hash-batch-reclaim-while-owned')
        $expectedSemantic = 3
        $expectedBorrow = 1
    }
    if ($HashHistory) {
        $expectedCases = @('equivalent-hash-history-order', 'equivalent-hash-history-bound',
            'wrong-hash-history-inclusive', 'missing-hash-history-zero',
            'missing-standard-history-contract', 'missing-rolling-history-contract')
        $expectedSemantic = 4
        $expectedBorrow = 0
    }
    if ($PersistentWindow) {
        $expectedCases = @('equivalent-persistent-window-capacity', 'equivalent-persistent-window-index',
            'wrong-persistent-window-write', 'wrong-persistent-window-size',
            'false-owned-storage-future', 'duplicate-owned-window-permission',
            'persistent-window-reclaim-with-live-view')
        $expectedSemantic = 3
        $expectedBorrow = 2
    }
    if ($PersistentTables) {
        $expectedCases = @('equivalent-persistent-table-size', 'equivalent-persistent-table-request',
            'wrong-persistent-head-size', 'wrong-persistent-prev-size',
            'false-owned-storage-future', 'wrong-persistent-table-request', 'missing-owned-batch-contract',
            'duplicate-owned-table-permission', 'persistent-tables-reclaim-with-live-view')
        $expectedSemantic = 5
        $expectedBorrow = 2
    }
    if ($PersistentDecoder) {
        $expectedCases = @('equivalent-decoder-owned-capacity', 'equivalent-storage-recovery',
            'discard-owned-storage-recovery', 'missing-borrowed-recovery-frame',
            'wrong-decoder-history-input', 'wrong-owned-decoder-clone',
            'duplicate-owned-decoder-permission', 'persistent-decoder-reclaim-with-live-view')
        $expectedSemantic = 4
        $expectedBorrow = 2
    }
    if ($PersistentSymbols) {
        $expectedCases = @('equivalent-symbol-owned-capacity', 'equivalent-symbol-owned-index',
            'wrong-symbol-owned-free-extent', 'wrong-symbol-owned-literal',
            'missing-symbol-tally-ownership', 'wrong-symbol-owned-clone',
            'duplicate-owned-symbol-permission', 'persistent-symbol-reclaim-with-live-view')
        $expectedSemantic = 4
        $expectedBorrow = 2
    }
    if ($PendingOwner) {
        $expectedCases = @('equivalent-pending-read-offset', 'equivalent-pending-schedule-index',
            'wrong-pending-read-offset', 'wrong-pending-append-input', 'wrong-pending-schedule-drain',
            'wrong-pending-owned-clone', 'missing-pending-release-extent',
            'duplicate-owned-pending-permission', 'pending-reclaim-with-live-view')
        $expectedSemantic = 5
        $expectedBorrow = 2
    }
    if ($PendingBits) {
        $expectedCases = @('equivalent-pending-bit-flush-offset', 'equivalent-pending-bit-field-index',
            'wrong-pending-bit-flush', 'wrong-pending-bit-alignment-used',
            'missing-pending-bit-send-ownership', 'missing-pending-bit-send-conservation',
            'wrong-pending-bit-field-order', 'pending-bit-flush-with-live-view')
        $expectedSemantic = 5
        $expectedBorrow = 1
    }
    if ($BitWriterOwner) {
        $expectedCases = @('equivalent-bit-writer-constructor', 'equivalent-bit-writer-field-index',
            'wrong-bit-writer-clean-register', 'wrong-bit-writer-alignment',
            'missing-bit-writer-ownership-frame', 'wrong-bit-writer-field-order',
            'missing-bit-writer-release-cells', 'duplicate-bit-writer-recovery',
            'bit-writer-free-with-live-view')
        $expectedSemantic = 5
        $expectedBorrow = 2
    }
    if ($StoredFrameOwner) {
        $expectedCases = @('equivalent-stored-owner-offset', 'equivalent-stored-owner-range',
            'wrong-stored-owner-last', 'wrong-stored-owner-offset',
            'missing-stored-owner-ownership', 'missing-stored-owner-wire',
            'stored-owner-source-after-free', 'stored-owner-write-with-live-view')
        $expectedSemantic = 4
        $expectedBorrow = 2
    }
    if ($FixedFrameOwner) {
        $expectedCases = @('equivalent-fixed-owner-offset', 'equivalent-fixed-owner-final-flag',
            'wrong-fixed-owner-last', 'wrong-fixed-owner-offset',
            'missing-fixed-owner-ownership', 'missing-fixed-owner-wire',
            'fixed-owner-source-after-free', 'fixed-owner-write-with-live-view')
        $expectedSemantic = 4
        $expectedBorrow = 2
    }
    if ($DynamicFrameOwner) {
        $expectedCases = @('equivalent-dynamic-owner-offset', 'equivalent-dynamic-owner-final-flag',
            'wrong-dynamic-owner-last', 'wrong-dynamic-owner-offset',
            'missing-dynamic-owner-ownership', 'missing-dynamic-owner-wire',
            'dynamic-owner-source-after-free', 'dynamic-owner-write-with-live-view')
        $expectedSemantic = 4
        $expectedBorrow = 2
    }
    if ($BitWriterCodes) {
        $expectedCases = @('equivalent-bit-writer-code-index', 'equivalent-bit-writer-tag-flag',
            'wrong-bit-writer-tag-flag', 'wrong-bit-writer-literal-width',
            'wrong-bit-writer-empty-final', 'missing-bit-writer-literal-ownership',
            'missing-bit-writer-end-wire', 'bit-writer-code-write-with-live-view')
        $expectedSemantic = 5
        $expectedBorrow = 1
    }
    if ($BitWriterFrames) {
        $expectedCases = @('equivalent-bit-writer-fixed-flag', 'equivalent-bit-writer-dynamic-flag',
            'wrong-bit-writer-fixed-flag', 'wrong-bit-writer-dynamic-flag',
            'missing-bit-writer-fixed-ownership', 'missing-bit-writer-dynamic-wire',
            'bit-writer-frame-source-after-free', 'bit-writer-frame-write-with-live-view')
        $expectedSemantic = 4
        $expectedBorrow = 2
    }
    if ($BitWriterStored) {
        $expectedCases = @('equivalent-bit-writer-stored-range', 'equivalent-bit-writer-stored-flag',
            'wrong-bit-writer-stored-flag', 'wrong-bit-writer-stored-used',
            'missing-bit-writer-stored-ownership', 'missing-bit-writer-stored-wire',
            'bit-writer-stored-source-after-free', 'bit-writer-stored-write-with-live-view')
        $expectedSemantic = 4
        $expectedBorrow = 2
    }
    if ($StateBlockReset) {
        $expectedCases = @('equivalent-state-block-reset-counter', 'equivalent-state-block-reset-reborrow',
            'wrong-state-block-reset-counter', 'missing-state-block-reset-initialization',
            'missing-state-block-reset-counter-contract', 'state-block-reset-with-live-view')
        $expectedSemantic = 3
        $expectedBorrow = 1
    }
    if ($PendingOutput) {
        $expectedCases = @('equivalent-pending-output-range', 'equivalent-pending-output-reborrow',
            'wrong-pending-output-count', 'wrong-pending-output-source',
            'missing-pending-output-copy', 'missing-pending-output-frame',
            'pending-output-source-after-free', 'pending-output-write-with-live-view')
        $expectedSemantic = 4
        $expectedBorrow = 2
    }
    if ($PendingOutputAccounting) {
        $expectedCases = @('equivalent-output-accounting-pointer', 'equivalent-output-accounting-drain',
            'wrong-output-accounting-pointer', 'wrong-output-accounting-total',
            'wrong-output-accounting-available', 'wrong-output-accounting-drain',
            'missing-output-accounting-total-contract', 'output-accounting-with-live-pending-view',
            'output-accounting-with-live-counter-view')
        $expectedSemantic = 5
        $expectedBorrow = 2
    }
    if ($PendingRawOutput) {
        $expectedCases = @('equivalent-raw-output-extent', 'equivalent-raw-output-reborrow',
            'overwide-raw-output-extent', 'empty-raw-output-copy',
            'missing-raw-output-accounting', 'missing-raw-output-cells',
            'raw-output-source-after-free', 'raw-output-with-live-output-view')
        $expectedSemantic = 4
        $expectedBorrow = 2
    }
    if ($BitWriterOutput) {
        $expectedCases = @('equivalent-bit-writer-output-minimum', 'equivalent-bit-writer-output-zero',
            'missing-bit-writer-output-cache-flush', 'unbounded-bit-writer-output',
            'missing-bit-writer-output-zero-guard', 'missing-bit-writer-output-conservation',
            'missing-bit-writer-output-total', 'bit-writer-output-source-after-free',
            'bit-writer-output-with-live-output-view')
        $expectedSemantic = 5
        $expectedBorrow = 2
    }
    if ($BitWriterOutputSchedules) {
        $expectedCases = @('equivalent-output-schedule-offer', 'equivalent-output-schedule-progress',
            'shifted-output-schedule-offset', 'wrong-output-schedule-progress',
            'wrong-output-schedule-total', 'missing-output-schedule-conservation',
            'output-schedule-source-after-free', 'output-schedule-with-live-output-view')
        $expectedSemantic = 4
        $expectedBorrow = 2
    }
    if ($BitWriterOutputProgress) {
        $expectedCases += @('wrong-output-schedule-supply', 'missing-output-schedule-supply-invariant')
        $expectedSemantic = 6
    }
    if ($InputAccounting) {
        $expectedCases = @('equivalent-input-pointer-count', 'equivalent-input-total-order',
            'lost-input-pointer', 'lost-input-total', 'missing-input-total-contract',
            'wrong-input-consumed-count')
        $expectedSemantic = 4
        $expectedBorrow = 0
    }
    if ($StoredDirectHeader) {
        $expectedCases = @('equivalent-direct-header-length', 'wrong-direct-header-length',
            'wrong-direct-header-final', 'lost-direct-header-complement',
            'wrong-direct-header-rewind', 'missing-direct-header-wire-contract')
        $expectedEquivalent = 1
        $expectedSemantic = 5
        $expectedBorrow = 0
    }
    if ($StoredState) {
        $expectedCases = @('equivalent-state-header-length', 'wrong-state-header-final',
            'clobbered-state-non-writer-field', 'wrong-state-output-count',
            'missing-state-header-frame', 'missing-state-output-conservation')
        $expectedEquivalent = 1
        $expectedSemantic = 5
        $expectedBorrow = 0
    }
    if ($StoredHistory) {
        $expectedCases = @('equivalent-history-replacement-start', 'wrong-history-match-marker',
            'wrong-history-insertion-count', 'wrong-history-block-cursor',
            'lost-history-replacement-tail', 'missing-history-input-initialization')
        $expectedEquivalent = 1
        $expectedSemantic = 5
        $expectedBorrow = 0
    }
    if ($StoredStream) {
        $expectedCases = @('equivalent-stream-refill-count', 'wrong-stream-refill-insert',
            'wrong-stream-window-cursor', 'lost-stream-input-accounting',
            'clobbered-stream-reserved', 'missing-stream-refill-initialization')
        $expectedEquivalent = 1
        $expectedSemantic = 5
        $expectedBorrow = 0
    }
    if ($StoredDirectStream) {
        $expectedCases = @('equivalent-direct-stream-length', 'wrong-direct-stream-consumed',
            'clobbered-direct-stream-adler', 'missing-direct-payload-output-frame',
            'missing-direct-payload-order', 'missing-direct-payload-input-settlement')
        $expectedEquivalent = 1
        $expectedSemantic = 5
        $expectedBorrow = 0
    }
    if ($StoredDirectBatch) {
        $expectedCases = @('equivalent-direct-batch-minimum', 'wrong-direct-batch-finished',
            'clobbered-direct-batch-adler', 'wrong-direct-batch-trace-final',
            'wrong-direct-batch-trace-input', 'missing-direct-batch-prefix-frame')
        $expectedEquivalent = 1
        $expectedSemantic = 5
        $expectedBorrow = 0
    }
    if ($StoredRawStream) {
        $expectedCases = @('equivalent-raw-driver-flush', 'wrong-raw-driver-complete-status',
            'wrong-raw-driver-pending-status', 'wrong-raw-driver-input-position',
            'wrong-raw-driver-output-position', 'clobbered-raw-driver-adler')
        $expectedEquivalent = 1
        $expectedSemantic = 5
        $expectedBorrow = 0
    }
    if ($StoredControllerHistory) {
        $expectedCases = @('equivalent-controller-no-flush', 'wrong-controller-pending-status',
            'wrong-controller-output-position', 'wrong-controller-last-flush',
            'clobbered-controller-adler', 'wrong-history-frame-order')
        $expectedEquivalent = 1
        $expectedSemantic = 5
        $expectedBorrow = 0
    }
    if ($StoredRoundtrip) {
        $expectedCases = @('equivalent-decoder-copy-condition', 'wrong-decoder-header-tail',
            'wrong-decoder-copy-status', 'wrong-roundtrip-final-flag',
            'wrong-roundtrip-payload-append', 'wrong-roundtrip-header-position')
        $expectedEquivalent = 1
        $expectedSemantic = 5
        $expectedBorrow = 0
    }
    if ($StoredDecoderState) {
        $expectedCases = @('equivalent-state-stored-length', 'wrong-state-bfinal',
            'wrong-state-header-drop', 'wrong-state-stored-length',
            'clobbered-state-checksum', 'missing-state-payload-copy')
        $expectedEquivalent = 1
        $expectedSemantic = 5
        $expectedBorrow = 0
    }
    if ($StoredDispatch) {
        $expectedCases = @('equivalent-dispatch-trees', 'wrong-dispatch-header-yield',
            'wrong-dispatch-invalid-yield', 'wrong-dispatch-complete-mode',
            'missing-final-block-alignment', 'clobbered-dispatch-offset')
        $expectedEquivalent = 1
        $expectedSemantic = 5
        $expectedBorrow = 0
    }
    if ($StoredDecoderControl) {
        $expectedCases = @('equivalent-fixed-root', 'wrong-fixed-root',
            'wrong-stored-type-transition', 'wrong-terminal-publication',
            'cleared-resupplied-cache', 'missing-output-swap')
        $expectedEquivalent = 1
        $expectedSemantic = 5
        $expectedBorrow = 0
    }
    if ($StoredDecoderSchedules) {
        $expectedCases = @('equivalent-fixed-root', 'wrong-terminal-publication',
            'cleared-resupplied-cache', 'missing-output-swap',
            'premature-header-completion', 'wrong-scheduled-payload-prefix')
    }
    if ($StoredDecoderIo) {
        $expectedCases = @('equivalent-fixed-root', 'wrong-terminal-publication',
            'cleared-resupplied-cache', 'missing-output-swap',
            'lost-stream-retired-owners', 'wrong-history-output-prefix')
    }
    if ($StoredDecoderCalls) {
        $expectedCases = @('equivalent-fixed-root', 'wrong-terminal-publication',
            'cleared-resupplied-cache', 'missing-output-swap',
            'wrong-call-finish-policy', 'missing-output-history-prefix')
    }
    if ($StoredDecoderCallIo) {
        $expectedCases = @('equivalent-fixed-root', 'wrong-terminal-publication',
            'cleared-resupplied-cache', 'missing-output-history-prefix',
            'wrong-stored-yield-publication', 'lost-call-schedule-progress')
    }
    if ($StoredDecoderFrames) {
        $expectedCases = @('equivalent-fixed-root', 'wrong-terminal-publication',
            'cleared-resupplied-cache', 'lost-call-schedule-progress',
            'wrong-frame-body-pointer', 'false-nonfinal-completion')
    }
    if ($StoredDecoderHistory) {
        $expectedCases = @('equivalent-fixed-root', 'wrong-terminal-publication',
            'cleared-resupplied-cache', 'lost-call-schedule-progress',
            'lost-crossing-resume-pointer', 'false-type-starvation-completion')
    }
    if ($StoredDecoderController) {
        $expectedCases += @('wrong-controller-continuation', 'wrong-stored-tree-resumption')
        $expectedSemantic += 2
    }
    if ($StoredDecoderTerminal) {
        $expectedCases += 'wrong-complete-history-entry'
        $expectedSemantic += 1
    }
    if ($StoredDecoderCrossPhase) {
        $expectedCases += @('wrong-frame-prefix-entry', 'lost-cross-phase-final-offer')
        $expectedSemantic += 2
    }
    if ($StoredDecoderCrossPhaseHistory) {
        $expectedCases += 'lost-cross-phase-history-progress'
        $expectedSemantic += 1
    }
    if ($StoredDecoderCrossFrame) {
        $expectedCases += 'lost-cross-frame-final-offer'
        $expectedSemantic += 1
    }
    if ($StoredDecoderConstruction) {
        $expectedCases += @('lost-raw-head-normalization', 'wrong-constructor-initial-total')
        $expectedSemantic += 2
    }
    if ($StoredDecoderRecycling) {
        $expectedCases += @('lost-recycled-final-byte', 'wrong-retired-writer')
        $expectedSemantic += 2
    }
    if ([bool]$controls.reader_input -ne [bool]$ReaderInput -or
        [bool]$controls.gzip_strings -ne [bool]$GzipStrings -or
        [bool]$controls.header_storage -ne [bool]$HeaderStorage -or
        [bool]$controls.reader_owner -ne [bool]$ReaderOwner -or
        [bool]$controls.reader_cursor -ne [bool]$ReaderCursor -or
        [bool]$controls.reader_rewind -ne [bool]$ReaderRewind -or
        [bool]$controls.reader_parsers -ne [bool]$ReaderParsers -or
        [bool]$controls.reader_chunks -ne [bool]$ReaderChunks -or
        [bool]$controls.reader_payload -ne [bool]$ReaderPayload -or
        [bool]$controls.reader_header -ne [bool]$ReaderHeader -or
        [bool]$controls.reader_tables -ne [bool]$ReaderTables -or
        [bool]$controls.reset_keep -ne [bool]$ResetKeep -or
        [bool]$controls.dictionary_install -ne [bool]$DictionaryInstall -or
        [bool]$controls.back_config -ne [bool]$BackConfig -or
        [bool]$controls.reader_schedules -ne [bool]$ReaderSchedules -or
        [bool]$controls.encoder_window -ne [bool]$EncoderWindow -or
        [bool]$controls.encoder_slide -ne [bool]$EncoderSlide -or
        [bool]$controls.symbol_owner -ne [bool]$SymbolOwner -or
        [bool]$controls.symbol_writes -ne [bool]$SymbolWrites -or
        [bool]$controls.symbol_matches -ne [bool]$SymbolMatches -or
        [bool]$controls.symbol_clone -ne [bool]$SymbolClone -or
        [bool]$controls.owned_huffman -ne [bool]$OwnedHuffman -or
        [bool]$controls.owned_rle -ne [bool]$OwnedRle -or
        [bool]$controls.rle_counter -ne [bool]$RleCounter -or
        [bool]$controls.hash_slide -ne [bool]$HashSlide -or
        [bool]$controls.hash_chain -ne [bool]$HashChain -or
        [bool]$controls.hash_head -ne [bool]$HashHead -or
        [bool]$controls.hash_insert -ne [bool]$HashInsert -or
        [bool]$controls.hash_value -ne [bool]$HashValue -or
        [bool]$controls.hash_producers -ne [bool]$HashProducers -or
        [bool]$controls.hash_input -ne [bool]$HashInput -or
        [bool]$controls.hash_batch -ne [bool]$HashBatch -or
        [bool]$controls.hash_rolling_batch -ne [bool]$HashRollingBatch -or
        [bool]$controls.hash_batches_final -ne [bool]$HashBatchesFinal -or
        [bool]$controls.hash_batch_release -ne [bool]$HashBatchRelease -or
        [bool]$controls.hash_history -ne [bool]$HashHistory -or
        [bool]$controls.persistent_window -ne [bool]$PersistentWindow -or
        [bool]$controls.persistent_tables -ne [bool]$PersistentTables -or
        [bool]$controls.persistent_decoder -ne [bool]$PersistentDecoder -or
        [bool]$controls.persistent_symbols -ne [bool]$PersistentSymbols -or
        [bool]$controls.pending_owner -ne [bool]$PendingOwner -or
        [bool]$controls.pending_bits -ne [bool]$PendingBits -or
        [bool]$controls.bit_writer_owner -ne [bool]$BitWriterOwner -or
        [bool]$controls.stored_frame_owner -ne [bool]$StoredFrameOwner -or
        [bool]$controls.fixed_frame_owner -ne [bool]$FixedFrameOwner -or
        [bool]$controls.dynamic_frame_owner -ne [bool]$DynamicFrameOwner -or
        [bool]$controls.bit_writer_codes -ne [bool]$BitWriterCodes -or
        [bool]$controls.bit_writer_frames -ne [bool]$BitWriterFrames -or
        [bool]$controls.bit_writer_stored -ne [bool]$BitWriterStored -or
        [bool]$controls.state_block_reset -ne [bool]$StateBlockReset -or
        [bool]$controls.pending_output -ne [bool]$PendingOutput -or
        [bool]$controls.pending_output_accounting -ne [bool]$PendingOutputAccounting -or
        [bool]$controls.pending_raw_output -ne [bool]$PendingRawOutput -or
        [bool]$controls.bit_writer_output -ne [bool]$BitWriterOutput -or
        [bool]$controls.bit_writer_output_schedules -ne [bool]$BitWriterOutputSchedules -or
        [bool]$controls.bit_writer_output_progress -ne [bool]$BitWriterOutputProgress -or
        [bool]$controls.input_accounting -ne [bool]$InputAccounting -or
        [bool]$controls.stored_direct_header -ne [bool]$StoredDirectHeader -or
        [bool]$controls.stored_state -ne [bool]$StoredState -or
        [bool]$controls.stored_history -ne [bool]$StoredHistory -or
        [bool]$controls.stored_stream -ne [bool]$StoredStream -or
        [bool]$controls.stored_direct_stream -ne [bool]$StoredDirectStream -or
        [bool]$controls.stored_direct_batch -ne [bool]$StoredDirectBatch -or
        [bool]$controls.stored_raw_stream -ne [bool]$StoredRawStream -or
        [bool]$controls.stored_controller_history -ne [bool]$StoredControllerHistory -or
        [bool]$controls.stored_roundtrip -ne [bool]$StoredRoundtrip -or
        [bool]$controls.stored_decoder_state -ne [bool]$StoredDecoderState -or
        [bool]$controls.stored_dispatch -ne [bool]$StoredDispatch -or
        [bool]$controls.stored_decoder_control -ne [bool]$StoredDecoderControl -or
        [bool]$controls.stored_decoder_schedules -ne [bool]$StoredDecoderSchedules -or
        [bool]$controls.stored_decoder_io -ne [bool]$StoredDecoderIo -or
        [bool]$controls.stored_decoder_calls -ne [bool]$StoredDecoderCalls -or
        [bool]$controls.stored_decoder_call_io -ne [bool]$StoredDecoderCallIo -or
        [bool]$controls.stored_decoder_frames -ne [bool]$StoredDecoderFrames -or
        [bool]$controls.stored_decoder_history -ne [bool]$StoredDecoderHistory -or
        [bool]$controls.stored_decoder_controller -ne [bool]$StoredDecoderController -or
        [bool]$controls.stored_decoder_terminal -ne [bool]$StoredDecoderTerminal -or
        [bool]$controls.stored_decoder_cross_phase -ne [bool]$StoredDecoderCrossPhase -or
        [bool]$controls.stored_decoder_cross_phase_history -ne [bool]$StoredDecoderCrossPhaseHistory -or
        [bool]$controls.stored_decoder_cross_frame -ne [bool]$StoredDecoderCrossFrame -or
        [bool]$controls.stored_decoder_construction -ne [bool]$StoredDecoderConstruction -or
        [bool]$controls.stored_decoder_recycling -ne [bool]$StoredDecoderRecycling -or
        $controls.target -ne $accepted.target -or $controls.cases.Count -ne $expectedCases.Count -or
        (Compare-Object $expectedCases @($controls.cases | ForEach-Object name)) -or
        @($controls.cases | Where-Object outcome -EQ 'verified').Count -ne $expectedEquivalent -or
        @($controls.cases | Where-Object outcome -EQ 'semantic-rejection').Count -ne $expectedSemantic -or
        @($controls.cases | Where-Object outcome -EQ 'borrow-rejection').Count -ne $expectedBorrow) {
        throw "Incorrect control set: $width"
    }
    $controlHashes = 0
    foreach ($case in $controls.cases) {
        if ($CpuDispatch -and 'feature="std"' -notin $case.arguments) {
            throw "Control omitted runtime detector configuration: $($case.name)"
        }
        $directory = Join-Path $controlsDirectory $case.name
        Confirm-Hash (Join-Path $directory 'stdout.log') $case.stdout_sha256
        Confirm-Hash (Join-Path $directory 'stderr.log') $case.stderr_sha256
        $inventory = @(Confirm-Inventory $directory)
        $difference = @(Compare-Object $acceptedInputs $inventory -Property path, sha256)
        if ($inventory.Count -ne $acceptedInputs.Count -or $difference.Count -ne 2 -or
            @($difference | Where-Object path -NE $case.changed_file).Count -ne 0) {
            throw "Unexpected control delta: $($case.name)"
        }
        $diagnostic = [IO.File]::ReadAllText((Join-Path $directory 'stderr.log'))
        $budgetOption = [array]::IndexOf($case.arguments, '--rlimit')
        $expectedBudget = if ($case.name -in @('missing-dynamic-owner-ownership',
            'missing-dynamic-owner-wire', 'missing-bit-writer-literal-ownership',
            'missing-bit-writer-fixed-ownership', 'missing-bit-writer-dynamic-wire',
            'missing-pending-output-frame', 'missing-bit-writer-stored-ownership',
            'missing-bit-writer-stored-wire', 'missing-bit-writer-end-wire',
            'missing-output-accounting-total-contract')) { '120' } else { '40' }
        if ($budgetOption -lt 0 -or $budgetOption + 1 -ge $case.arguments.Count -or
            $case.arguments[$budgetOption + 1] -ne $expectedBudget) {
            throw "Unexpected control proof budget: $($case.name)"
        }
        if ($case.name -in @('missing-dynamic-owner-ownership', 'missing-dynamic-owner-wire',
            'missing-bit-writer-fixed-ownership', 'missing-bit-writer-dynamic-wire',
            'missing-bit-writer-literal-ownership', 'missing-pending-output-frame',
            'missing-bit-writer-stored-ownership', 'missing-bit-writer-stored-wire',
            'missing-bit-writer-end-wire', 'missing-output-accounting-total-contract',
            'wrong-direct-batch-finished', 'clobbered-direct-batch-adler',
            'wrong-direct-batch-trace-final', 'wrong-direct-batch-trace-input',
            'missing-direct-batch-prefix-frame', 'wrong-raw-driver-complete-status',
            'wrong-raw-driver-pending-status', 'wrong-raw-driver-input-position',
            'wrong-raw-driver-output-position', 'clobbered-raw-driver-adler',
            'wrong-controller-pending-status', 'wrong-controller-output-position',
            'wrong-controller-last-flush', 'clobbered-controller-adler', 'wrong-history-frame-order')) {
            $diagnosticOption = [array]::IndexOf($case.arguments, '--multiple-errors')
            if ($diagnosticOption -lt 0 -or $diagnosticOption + 1 -ge $case.arguments.Count -or
                $case.arguments[$diagnosticOption + 1] -ne '0') {
                throw "Missing first-error diagnostic setting: $($case.name)"
            }
        }
        if ($case.outcome -eq 'borrow-rejection') {
            $expectedDiagnostic = if ($case.name -in @('overlapping-writer-owners', 'overlapping-window-owners', 'overlapping-window-writer', 'partial-store-while-owned', 'shared-read-while-owned', 'overlapping-raw-copy-permissions', 'padded-match-while-borrowed', 'dispatch-match-while-borrowed', 'overlapping-window-clone')) {
                'cannot borrow'
            } elseif ($case.name -in @('overlapping-empty-owners', 'writer-handoff-while-borrowed', 'window-take-while-borrowed', 'reader-clear-with-live-shared-borrow', 'header-write-with-live-shared-borrow', 'reader-owner-clear-before-use', 'overlapping-encoder-mutable-borrows', 'symbol-initialize-with-live-view', 'symbol-tally-with-live-view', 'symbol-match-with-live-view', 'overlapping-symbol-clone', 'owned-huff-with-live-view', 'owned-rle-with-live-view', 'hash-chain-with-live-view', 'hash-head-with-live-view', 'hash-insert-with-live-view', 'pending-bit-flush-with-live-view')) {
                'cannot borrow'
            } elseif ($case.name -in @('duplicate-owned-window-permission', 'duplicate-owned-table-permission', 'duplicate-owned-decoder-permission', 'duplicate-owned-symbol-permission', 'duplicate-owned-pending-permission', 'duplicate-bit-writer-recovery')) {
                'use of moved value'
            } elseif ($case.name -in @('window-release-while-borrowed', 'window-release-with-shared-storage', 'reclaim-with-live-window', 'hash-batch-reclaim-while-owned', 'persistent-window-reclaim-with-live-view', 'persistent-tables-reclaim-with-live-view', 'persistent-decoder-reclaim-with-live-view', 'persistent-symbol-reclaim-with-live-view', 'pending-reclaim-with-live-view', 'bit-writer-free-with-live-view')) {
                'cannot move out of'
            } else {
                'cannot return value referencing local variable'
            }
            if ($case.name -in @('stored-owner-source-after-free', 'fixed-owner-source-after-free', 'dynamic-owner-source-after-free', 'bit-writer-frame-source-after-free', 'bit-writer-stored-source-after-free', 'pending-output-source-after-free')) {
                $expectedDiagnostic = 'borrow of moved value'
            }
            if ($case.name -in @('stored-owner-write-with-live-view', 'fixed-owner-write-with-live-view', 'dynamic-owner-write-with-live-view', 'bit-writer-code-write-with-live-view', 'bit-writer-frame-write-with-live-view', 'bit-writer-stored-write-with-live-view', 'state-block-reset-with-live-view', 'pending-output-write-with-live-view')) {
                $expectedDiagnostic = 'cannot borrow'
            }
            if ($PendingOutputAccounting) { $expectedDiagnostic = 'cannot borrow' }
            if ($case.name -eq 'raw-output-source-after-free') { $expectedDiagnostic = 'borrow of moved value' }
            if ($case.name -eq 'bit-writer-output-source-after-free') { $expectedDiagnostic = 'borrow of moved value' }
            if ($case.name -eq 'output-schedule-source-after-free') { $expectedDiagnostic = 'borrow of moved value' }
            $expectedLocation = if ($case.name -in @('overlapping-encoder-mutable-borrows', 'symbol-initialize-with-live-view', 'symbol-tally-with-live-view', 'symbol-match-with-live-view', 'overlapping-symbol-clone', 'owned-huff-with-live-view', 'owned-rle-with-live-view', 'hash-chain-with-live-view', 'hash-head-with-live-view', 'hash-insert-with-live-view', 'hash-batch-reclaim-while-owned', 'duplicate-owned-window-permission', 'persistent-window-reclaim-with-live-view')) {
                'window_owner_cases.rs'
            } elseif ($case.name -in @('duplicate-owned-table-permission', 'persistent-tables-reclaim-with-live-view', 'duplicate-owned-decoder-permission', 'persistent-decoder-reclaim-with-live-view', 'duplicate-owned-symbol-permission', 'persistent-symbol-reclaim-with-live-view', 'duplicate-owned-pending-permission', 'pending-reclaim-with-live-view', 'pending-bit-flush-with-live-view', 'duplicate-bit-writer-recovery', 'bit-writer-free-with-live-view')) {
                'window_owner_cases.rs'
            } else { 'lib.rs' }
            if ($StoredFrameOwner) { $expectedLocation = 'window_owner_cases.rs' }
            if ($case.exit -eq 0 -or $diagnostic -notmatch 'error\[E\d+\]' -or
                -not $diagnostic.Contains($expectedDiagnostic) -or
                -not $diagnostic.Contains($expectedLocation) -or
                $diagnostic -match 'resource limit|not supported' -or
                '--no-cheating' -notin $case.arguments) {
                throw "Intended borrow rejection missing: $($case.name)"
            }
            $controlHashes += $inventory.Count
            continue
        }
        $result = (Get-Content -LiteralPath (Join-Path $directory 'stdout.log') -Raw | ConvertFrom-Json).'verification-results'
        if (-not $result.'is-verifying-entire-crate' -or $result.'encountered-vir-error' -or
            $diagnostic -match 'error\[E\d+\]|resource limit|not supported' -or
            $result.verified -ne $case.verified -or $result.errors -ne $case.errors -or
            '--no-cheating' -notin $case.arguments) {
            throw "Nonsemantic control result: $($case.name)"
        }
        if ($case.outcome -eq 'verified') {
            $positiveVerified = $expectedVerified
            if ($case.name -in @('reader-clear-after-shared-borrow', 'header-write-after-shared-borrow', 'reader-owner-clear-after-use')) { $positiveVerified += 1 }
            if ($case.exit -ne 0 -or $case.verified -ne $positiveVerified -or $case.errors -ne 0) {
                throw "Equivalent control failed: $($case.name)"
            }
        } else {
            $expectedDiagnostic = if ($case.name -in @('wrong-stored-owner-offset', 'wrong-fixed-owner-offset', 'wrong-dynamic-owner-offset', 'missing-bit-writer-literal-ownership', 'missing-state-block-reset-counter-contract', 'overwide-raw-output-extent', 'unbounded-bit-writer-output', 'missing-bit-writer-output-zero-guard', 'shifted-output-schedule-offset')) {
                'precondition not satisfied'
            } elseif ($case.name -in @('missing-bit-writer-end-wire',
                'missing-bit-writer-fixed-ownership', 'missing-bit-writer-dynamic-wire',
                'missing-bit-writer-stored-ownership', 'missing-bit-writer-stored-wire',
                'missing-pending-output-frame', 'missing-output-accounting-total-contract',
                'missing-raw-output-cells', 'missing-bit-writer-output-conservation',
                'missing-bit-writer-output-total', 'missing-output-schedule-conservation',
                'wrong-output-schedule-supply', 'missing-output-schedule-supply-invariant',
                'missing-input-total-contract', 'wrong-input-consumed-count')) {
                'assertion failed'
            } elseif ($case.name -in @('missing-stored-owner-ownership', 'missing-stored-owner-wire',
                'missing-fixed-owner-ownership', 'missing-fixed-owner-wire',
                'missing-dynamic-owner-ownership', 'missing-dynamic-owner-wire',
                'wrong-stored-owner-last', 'wrong-fixed-owner-last', 'wrong-dynamic-owner-last')) {
                'assertion failed'
            } elseif ($case.name -in @('wrong-symbol-owned-free-extent', 'wrong-pending-read-offset', 'missing-pending-release-extent')) {
                'precondition not satisfied'
            } elseif ($case.name -in @('missing-symbol-tally-ownership', 'missing-pending-bit-send-ownership', 'missing-pending-bit-send-conservation', 'wrong-pending-bit-field-order', 'missing-bit-writer-ownership-frame', 'wrong-bit-writer-field-order', 'wrong-output-schedule-progress', 'wrong-output-schedule-total')) {
                'invariant not satisfied at end of loop body'
            } elseif ($case.name -in @('wrong-symbol-owned-clone', 'wrong-symbol-owned-literal', 'wrong-pending-append-input', 'wrong-pending-schedule-drain', 'wrong-pending-bit-flush', 'missing-bit-writer-release-cells')) {
                'assertion failed'
            } elseif ($case.name -in @('wrong-writer-borrow-extent', 'wrong-window-borrow-extent', 'overwide-partial-store-borrow', 'overwide-shared-read', 'overwide-raw-copy-tail', 'wrong-padded-window-source', 'missing-padded-window-validity', 'paired-noop-padded-window', 'invalid-runtime-match-width')) {
                'precondition not satisfied'
            } elseif ($case.name -in @('paired-wrong-writer-cursor', 'missing-window-initialize-call', 'paired-wrong-window-writer-copy', 'wrong-reader-borrow-offset', 'missing-reader-initialization', 'empty-reader-requires-permission', 'paired-noop-reader-fill')) {
                'precondition not satisfied'
            } elseif ($case.name -in @('wrong-window-initialize-byte', 'short-window-initialize-extent', 'paired-wrong-partial-store', 'paired-wrong-shared-read', 'paired-noop-raw-copy', 'wrong-padded-match-source', 'missing-padded-match-read-space', 'paired-noop-padded-match', 'wrong-padded-window-filled', 'paired-noop-public-match', 'paired-zero-window-clone')) {
                'assertion failed'
            } elseif ($case.name -in @('paired-empty-window-next', 'paired-reset-restored-prefix', 'paired-unbounded-gzip-prefix')) {
                'precondition not satisfied'
            } elseif ($case.name -in @('wrong-header-offset', 'overread-header-input', 'overwide-header-borrow', 'short-wide-reader-borrow', 'missing-wide-reader-cache', 'paired-noop-reader-advance')) {
                'precondition not satisfied'
            } elseif ($case.name -in @('wrong-reader-rewind-direction', 'missing-reader-retained-initialization', 'relaxed-reader-rewind-prime-budget', 'paired-noop-reader-rewind')) {
                'precondition not satisfied'
            } elseif ($case.name -eq 'missing-reader-rewind-correspondence') {
                'assertion failed'
            } elseif ($case.name -eq 'paired-noop-reader-stored') {
                'assertion failed'
            } elseif ($case.name -eq 'paired-noop-reader-identifier') {
                'precondition not satisfied'
            } elseif ($case.name -eq 'paired-noop-reader-length-extra') {
                'precondition not satisfied'
            } elseif ($case.name -eq 'missing-reader-header-limit-contract') {
                'assertion failed'
            } elseif ($case.name -eq 'missing-reader-table-symbol-readiness') {
                'precondition not satisfied'
            } elseif ($case.name -eq 'missing-reset-back-contract') {
                'precondition not satisfied'
            } elseif ($case.name -eq 'missing-installed-dictionary-history') {
                'assertion failed'
            } elseif ($case.name -eq 'premature-back-window-shift') {
                'possible bit shift underflow/overflow'
            } elseif ($case.name -in @('zero-schedule-offered-take', 'reset-schedule-buffered-prefix')) {
                'invariant not satisfied at end of loop body'
            } elseif ($case.name -eq 'wrong-schedule-input-offset') {
                'precondition not satisfied'
            } elseif ($case.name -in @('uninitialized-encoder-mutable-borrow', 'wrong-encoder-slide-size', 'uninitialized-symbol-tail-borrow', 'short-symbol-write-extent', 'empty-owned-huff-source', 'swapped-owned-huff-cursors', 'empty-owned-rle-source', 'zero-owned-rle-history')) {
                'precondition not satisfied'
            } elseif ($case.name -in @('early-schedule-budget-exhaustion', 'missing-encoder-mutable-frame', 'missing-encoder-slide-frame', 'missing-symbol-initial-content-frame', 'missing-symbol-record-append', 'missing-owned-match-histogram', 'missing-symbol-clone-content-frame', 'skipped-symbol-clone-copy', 'missing-owned-huff-input-prefix', 'missing-owned-rle-input-prefix')) {
                'assertion failed'
            } elseif ($case.name -in @('missing-owned-rle-counter', 'wrong-rle-initial-counter')) {
                'assertion failed'
            } elseif ($case.name -in @('zero-hash-slide-values', 'reversed-hash-slide-subtraction', 'skipped-final-hash-element', 'wrong-hash-head-clear-value')) {
                'invariant not satisfied at end of loop body'
            } elseif ($case.name -in @('shifted-hash-chain-mutable-pointer', 'unmasked-hash-link-index', 'unmasked-standard-producer-index')) {
                'precondition not satisfied'
            } elseif ($case.name -eq 'missing-hash-input-word-contract') {
                'precondition not satisfied'
            } elseif ($case.name -in @('wrong-hash-batch-release-mask', 'wrong-hash-batch-release-size')) {
                'precondition not satisfied'
            } elseif ($case.name -eq 'wrong-hash-batch-release-history') {
                'assertion failed'
            } elseif ($case.name -in @('wrong-hash-batch-word', 'wrong-rolling-batch-history', 'wrong-rolling-batch-byte')) {
                'assertion failed'
            } elseif ($case.name -in @('missing-hash-chain-mutable-frame', 'missing-hash-head-clear-frame', 'missing-hash-insert-link-frame', 'missing-standard-producer-head-frame')) {
                'assertion failed'
            } elseif ($case.name -in @('wrong-identifier-chunk-offset', 'missing-length-consumption-contract')) {
                'precondition not satisfied'
            } elseif ($case.name -eq 'reset-length-chunk-cache') {
                'assertion failed'
            } elseif ($case.name -eq 'zero-identifier-chunk-budget') {
                'invariant not satisfied at end of loop body'
            } elseif ($case.name -in @('missing-gzip-prior-nonzero', 'missing-header-copy', 'paired-noop-header-append', 'stale-reader-owner-offset', 'paired-zero-reader-owner-peek', 'skipped-wide-reader-cursor')) {
                'assertion failed'
            } elseif ($case.name -in @('empty-permission-nonempty-range', 'nonempty-as-owned-empty', 'overlapping-partition-permissions', 'missing-dictionary-tail-copy', 'missing-dictionary-head-copy', 'paired-physical-dictionary-order')) {
                'assertion failed'
            } elseif ($case.name -in @('wrong-hash-history-inclusive', 'missing-hash-history-zero', 'wrong-persistent-window-write')) {
                'assertion failed'
            } elseif ($case.name -in @('wrong-persistent-window-size', 'wrong-persistent-head-size', 'wrong-persistent-prev-size')) {
                'precondition not satisfied'
            } elseif ($case.name -eq 'wrong-persistent-table-request') {
                'invariant not satisfied at end of loop body'
            } elseif ($case.name -in @('short-raw-copy-store', 'wrong-raw-copy-cursor', 'paired-reset-taken-window-cursor')) {
                'invariant not satisfied at end of loop body'
            } else {
                'postcondition not satisfied'
            }
            $expectedLocation = if ($case.name -in @('paired-wrong-writer-cursor', 'paired-wrong-partial-store', 'paired-wrong-shared-read', 'paired-noop-raw-copy', 'paired-noop-padded-match', 'paired-noop-public-match')) {
                'writer_owner_cases.rs'
            } elseif ($case.name -eq 'paired-reset-restored-prefix') {
                'writer_owner_cases.rs'
            } elseif ($case.name -in @('paired-wrong-window-writer-copy', 'paired-noop-padded-window', 'paired-zero-window-clone', 'paired-empty-window-next', 'paired-reset-taken-window-cursor', 'paired-physical-dictionary-order', 'empty-reader-requires-permission', 'paired-noop-reader-fill')) {
                'window_owner_cases.rs'
            } elseif ($case.name -eq 'paired-unbounded-gzip-prefix') {
                'gzip_string_cases.rs'
            } elseif ($case.name -eq 'paired-noop-header-append') {
                'header_storage_cases.rs'
            } elseif ($case.name -eq 'missing-reader-header-limit-contract') {
                'window_owner_cases.rs'
            } elseif ($case.name -eq 'missing-reader-table-symbol-readiness') {
                'window_owner_cases.rs'
            } elseif ($case.name -eq 'missing-reset-back-contract') {
                'window_owner_cases.rs'
            } elseif ($case.name -in @('missing-installed-dictionary-history', 'missing-encoder-mutable-frame', 'missing-encoder-slide-frame', 'missing-symbol-initial-content-frame', 'missing-symbol-record-append', 'missing-owned-match-histogram', 'missing-symbol-clone-content-frame', 'missing-owned-huff-input-prefix', 'missing-owned-rle-input-prefix')) {
                'window_owner_cases.rs'
            } elseif ($case.name -in @('missing-owned-rle-counter', 'missing-hash-chain-mutable-frame', 'missing-hash-head-clear-frame', 'missing-hash-insert-link-frame', 'unmasked-hash-link-index', 'missing-standard-producer-head-frame', 'missing-hash-input-word-contract', 'missing-hash-batch-table-contract', 'missing-rolling-batch-table-contract')) {
                'window_owner_cases.rs'
            } elseif ($case.name -in @('paired-zero-reader-owner-peek', 'paired-noop-reader-advance', 'paired-noop-reader-rewind', 'paired-noop-reader-stored', 'paired-noop-reader-identifier', 'missing-length-consumption-contract', 'paired-noop-reader-length-extra')) {
                'window_owner_cases.rs'
            } elseif ($case.name -in @('wrong-hash-history-inclusive', 'missing-hash-history-zero', 'missing-standard-history-contract', 'missing-rolling-history-contract')) {
                'window_owner_cases.rs'
            } elseif ($case.name -eq 'missing-owned-batch-contract') {
                'window_owner_cases.rs'
            } elseif ($case.name -eq 'missing-borrowed-recovery-frame') {
                'owned.rs'
            } elseif ($case.name -in @('missing-symbol-tally-ownership', 'missing-pending-release-extent', 'missing-pending-bit-send-ownership', 'missing-pending-bit-send-conservation', 'missing-bit-writer-ownership-frame', 'missing-bit-writer-release-cells')) {
                'window_owner_cases.rs'
            } else { [IO.Path]::GetFileName($case.changed_file) }
            if ($case.name -in @('missing-stored-owner-ownership', 'missing-stored-owner-wire',
                'missing-fixed-owner-ownership', 'missing-fixed-owner-wire',
                'missing-dynamic-owner-ownership', 'missing-dynamic-owner-wire',
                'missing-bit-writer-literal-ownership', 'missing-bit-writer-end-wire',
                'missing-bit-writer-fixed-ownership', 'missing-bit-writer-dynamic-wire',
                'missing-bit-writer-stored-ownership', 'missing-bit-writer-stored-wire',
                'missing-state-block-reset-counter-contract', 'missing-pending-output-frame',
                'missing-output-accounting-total-contract', 'missing-raw-output-cells',
                'missing-bit-writer-output-conservation', 'missing-bit-writer-output-total',
                'missing-input-total-contract')) {
                $expectedLocation = 'window_owner_cases.rs'
            }
            if ($StoredDirectHeader) {
                $expectedDiagnostic = if ($case.name -in @('wrong-direct-header-length',
                    'lost-direct-header-complement')) { 'assertion failed' }
                    else { 'precondition not satisfied' }
                if ($case.name -eq 'missing-direct-header-wire-contract') {
                    $expectedLocation = 'stored_direct_header_cases.rs'
                }
            }
            if ($StoredState) {
                $expectedDiagnostic = 'postcondition not satisfied'
                $expectedLocation = if ($case.name -in @('missing-state-header-frame',
                    'missing-state-output-conservation')) { 'stored_state_cases.rs' }
                    else { 'state.rs' }
            }
            if ($StoredHistory) {
                $expectedDiagnostic = if ($case.name -eq 'lost-history-replacement-tail') {
                    'assertion failed'
                } elseif ($case.name -eq 'missing-history-input-initialization') {
                    'precondition not satisfied'
                } else { 'postcondition not satisfied' }
                $expectedLocation = 'stored_history.rs'
            }
            if ($StoredStream) {
                $expectedDiagnostic = if ($case.name -eq 'missing-stream-refill-initialization') {
                    'precondition not satisfied'
                } else { 'postcondition not satisfied' }
                $expectedLocation = 'stream.rs'
            }
            if ($StoredDirectStream) {
                $expectedDiagnostic = if ($case.name -in @('missing-direct-payload-output-frame',
                    'missing-direct-payload-order')) { 'assertion failed' }
                    else { 'postcondition not satisfied' }
                $expectedLocation = 'stored_direct_stream.rs'
            }
            if ($StoredDirectBatch) {
                $expectedDiagnostic = if ($case.name -in @('wrong-direct-batch-trace-final',
                    'wrong-direct-batch-trace-input')) { 'precondition not satisfied' }
                    elseif ($case.name -eq 'missing-direct-batch-prefix-frame') { 'assertion failed' }
                    else { 'postcondition not satisfied' }
                $expectedLocation = 'stored_direct_stream.rs'
            }
            if ($StoredRawStream) {
                $expectedDiagnostic = if ($case.name -in @('wrong-raw-driver-input-position',
                    'wrong-raw-driver-output-position')) { 'precondition not satisfied' }
                    else { 'postcondition not satisfied' }
                $expectedLocation = 'stored_raw_stream.rs'
            }
            if ($StoredControllerHistory) {
                $expectedDiagnostic = if ($case.name -eq 'wrong-controller-output-position') {
                    'precondition not satisfied'
                } else { 'postcondition not satisfied' }
                $expectedLocation = if ($case.name -eq 'wrong-history-frame-order') {
                    'stored_stream_history.rs'
                } else { 'stored_controller.rs' }
            }
            if ($StoredRoundtrip) {
                $expectedDiagnostic = 'postcondition not satisfied'
                $expectedLocation = if ($case.name.StartsWith('wrong-decoder-')) {
                    'stored_decode.rs'
                } else { 'stored_roundtrip_cases.rs' }
            }
            if ($StoredDecoderState) {
                $expectedDiagnostic = if ($case.name -in @('wrong-state-header-drop',
                    'missing-state-payload-copy')) { 'assertion failed' }
                    else { 'postcondition not satisfied' }
                $expectedLocation = if ($case.name -eq 'missing-state-payload-copy') {
                    'stored_decoder_state_cases.rs'
                } else { 'stored_state.rs' }
            }
            if ($StoredDispatch) {
                $expectedDiagnostic = 'postcondition not satisfied'
                $expectedLocation = if ($case.name -eq 'missing-final-block-alignment') {
                    'stored_state.rs'
                } else { 'stored_dispatch.rs' }
            }
            if ($StoredDecoderControl) {
                $expectedDiagnostic = 'postcondition not satisfied'
                $expectedLocation = if ($case.name -in @('wrong-fixed-root', 'wrong-stored-type-transition')) {
                    'type_dispatch.rs'
                } elseif ($case.name -eq 'wrong-terminal-publication') {
                    'control_state.rs'
                } else { 'supplied_io.rs' }
            }
            if ($StoredDecoderSchedules -and $case.name -in @(
                'premature-header-completion', 'wrong-scheduled-payload-prefix')) {
                $expectedDiagnostic = 'postcondition not satisfied'
                $expectedLocation = 'stored_decoder_state_cases.rs'
            }
            if ($StoredDecoderIo -and $case.name -in @(
                'lost-stream-retired-owners', 'wrong-history-output-prefix')) {
                $expectedDiagnostic = if ($case.name -eq 'lost-stream-retired-owners') {
                    'assertion failed'
                } else { 'postcondition not satisfied' }
                $expectedLocation = 'stored_output_schedule_cases.rs'
            }
            if ($StoredDecoderCalls -and $case.name -in @(
                'wrong-call-finish-policy', 'missing-output-history-prefix')) {
                $expectedDiagnostic = 'postcondition not satisfied'
                $expectedLocation = if ($case.name -eq 'wrong-call-finish-policy') {
                    'stream_accounting.rs'
                } else { 'control_state.rs' }
            }
            if ($StoredDecoderCallIo -and $case.name -in @(
                'wrong-stored-yield-publication', 'lost-call-schedule-progress')) {
                $expectedDiagnostic = if ($case.name -eq 'lost-call-schedule-progress') {
                    'invariant not satisfied at end of loop'
                } else { 'postcondition not satisfied' }
                $expectedLocation = if ($case.name -eq 'lost-call-schedule-progress') {
                    'stored_output_schedule_cases.rs'
                } else { 'stored_dispatch.rs' }
            }
            if ($StoredDecoderFrames -and $case.name -in @(
                'wrong-frame-body-pointer', 'false-nonfinal-completion')) {
                $expectedDiagnostic = if ($case.name -eq 'wrong-frame-body-pointer') {
                    'precondition not satisfied'
                } else { 'postcondition not satisfied' }
                $expectedLocation = if ($case.name -eq 'wrong-frame-body-pointer') {
                    'stored_output_schedule_cases.rs'
                } else { 'stored_decoder_state_cases.rs' }
            }
            if ($StoredDecoderHistory -and $case.name -in @(
                'lost-crossing-resume-pointer', 'false-type-starvation-completion')) {
                $expectedDiagnostic = if ($case.name -eq 'lost-crossing-resume-pointer') {
                    'precondition not satisfied'
                } else { 'postcondition not satisfied' }
                $expectedLocation = if ($case.name -eq 'lost-crossing-resume-pointer') {
                    'stored_output_schedule_cases.rs'
                } else { 'type_dispatch.rs' }
            }
            if ($StoredDecoderController -and $case.name -in @(
                'wrong-controller-continuation', 'wrong-stored-tree-resumption')) {
                $expectedDiagnostic = 'postcondition not satisfied'
                $expectedLocation = 'stored_dispatch.rs'
            }
            if ($StoredDecoderTerminal -and $case.name -eq 'wrong-complete-history-entry') {
                $expectedDiagnostic = 'assertion failed'
                $expectedLocation = 'stored_decoder_state_cases.rs'
            }
            if ($StoredDecoderCrossPhase -and $case.name -in @('wrong-frame-prefix-entry', 'lost-cross-phase-final-offer')) {
                $expectedDiagnostic = 'assertion failed'
                $expectedLocation = if ($case.name -eq 'wrong-frame-prefix-entry') {
                    'stored_decoder_state_cases.rs'
                } else { 'stored_output_schedule_cases.rs' }
            }
            if ($StoredDecoderCrossPhaseHistory -and $case.name -eq 'lost-cross-phase-history-progress') {
                $expectedDiagnostic = 'invariant not satisfied at end of loop body'
                $expectedLocation = 'stored_output_schedule_cases.rs'
            }
            if ($StoredDecoderCrossFrame -and $case.name -eq 'lost-cross-frame-final-offer') {
                $expectedDiagnostic = 'assertion failed'
                $expectedLocation = 'stored_output_schedule_cases.rs'
            }
            if ($StoredDecoderConstruction -and $case.name -in @(
                'lost-raw-head-normalization', 'wrong-constructor-initial-total')) {
                $expectedDiagnostic = 'postcondition not satisfied'
                $expectedLocation = if ($case.name -eq 'lost-raw-head-normalization') {
                    'supplied_io.rs'
                } else { 'state.rs' }
            }
            if ($StoredDecoderRecycling -and $case.name -in @(
                'lost-recycled-final-byte', 'wrong-retired-writer')) {
                $expectedDiagnostic = if ($case.name -eq 'lost-recycled-final-byte') {
                    'assertion failed'
                } else { 'postcondition not satisfied' }
                $expectedLocation = if ($case.name -eq 'lost-recycled-final-byte') {
                    'stored_output_schedule_cases.rs'
                } else { 'stored_decoder_state_cases.rs' }
            }
            # The paired no-op removes three loop queries as well as failing the caller query.
            $expectedRejectedVerified = if ($case.name -eq 'paired-noop-raw-copy') {
                $expectedVerified - 4
            } elseif ($case.name -eq 'wrong-hash-history-inclusive') {
                $expectedVerified - 3
            } elseif ($case.name -eq 'false-owned-storage-future') {
                $expectedVerified - $(if ($PersistentTables) { 4 } else { 2 })
            } elseif ($case.name -in @('missing-symbol-tally-ownership', 'missing-bit-writer-ownership-frame', 'missing-stored-owner-wire', 'missing-bit-writer-stored-wire', 'wrong-scheduled-payload-prefix')) {
                $expectedVerified - 2
            } elseif ($case.name -eq 'nonempty-as-owned-empty') {
                $expectedVerified
            } elseif ($OwnedEmpty -and $case.name -eq 'paired-reset-restored-prefix') {
                $expectedVerified - 2
            } else { $expectedVerified - 1 }
            $expectedErrors = if ($case.name -eq 'wrong-hash-history-inclusive') { 3 }
                elseif ($case.name -in @('missing-symbol-tally-ownership', 'missing-bit-writer-ownership-frame', 'missing-stored-owner-wire', 'missing-bit-writer-stored-wire', 'wrong-scheduled-payload-prefix')) { 2 }
                elseif ($case.name -eq 'false-owned-storage-future' -and $PersistentTables) { 4 }
                elseif ($case.name -eq 'false-owned-storage-future' -or
                    ($OwnedEmpty -and $case.name -eq 'paired-reset-restored-prefix')) { 2 }
                else { 1 }
            if ($case.name -eq 'missing-symbol-tally-ownership' -and
                (-not $diagnostic.Contains('state.valid()') -or
                    -not $diagnostic.Contains('postcondition not satisfied') -or
                    -not $diagnostic.Contains('fn tally_lit('))) {
                throw 'Missing symbol ownership did not reach both producer and client checks'
            }
            if ($case.name -eq 'missing-bit-writer-ownership-frame' -and
                (-not $diagnostic.Contains('state.valid()') -or
                    -not $diagnostic.Contains('precondition not satisfied') -or
                    -not $diagnostic.Contains('persistent_bit_writer_free(state);'))) {
                throw 'Missing BitWriter ownership did not reach both schedule and recovery checks'
            }
            if ($case.name -in @('missing-stored-owner-wire', 'missing-bit-writer-stored-wire') -and
                (-not $diagnostic.Contains('postcondition not satisfied') -or
                    -not $diagnostic.Contains('bits::input_bits(emitted).len() >= 0') -or
                    -not $diagnostic.Contains('assert(exists|emitted: Seq<u8>, body: Seq<u8>|') -or
                    -not $diagnostic.Contains('bit_specs::octet_padded(incoming'))) {
                throw 'Stored-wire removal did not reach the changed witness and downstream wire assertion'
            }
            if ($case.name -eq 'missing-bit-writer-stored-wire' -and
                ($diagnostic -notmatch 'error: postcondition not satisfied\r?\n\s*--> [^\r\n]*[\\/]bit_writer\.rs:\d+:\d+' -or
                    $diagnostic -notmatch 'error: assertion failed\r?\n\s*--> [^\r\n]*[\\/]window_owner_cases\.rs:\d+:\d+')) {
                throw 'Stored-wrapper wire removal did not reject both the producer witness and its client'
            }
            if ($OwnedEmpty -and $case.name -eq 'paired-reset-restored-prefix' -and
                -not $diagnostic.Contains('invariant not satisfied at end of loop body')) {
                throw 'Paired restore mutation did not reach the repeated-handoff invariant'
            }
            if ($case.name -eq 'paired-noop-reader-advance' -and
                -not $diagnostic.Contains('assert!(saved.as_slice().is_empty());')) {
                throw 'Paired reader mutation did not reach the executable empty-suffix check'
            }
            if ($case.name -eq 'paired-noop-reader-rewind' -and
                -not $diagnostic.Contains('assert!(reader.bits_in_buffer() < 8);')) {
                throw 'Paired rewind mutation did not reach the executable cache-width check'
            }
            if ($case.name -eq 'paired-noop-reader-stored' -and
                -not $diagnostic.Contains('assert(length == crate::stored_start_specs::outcome(source.skip(3), 5));')) {
                throw 'Paired stored-parser mutation did not reach the exact outcome check'
            }
            if ($case.name -eq 'paired-noop-reader-identifier' -and
                -not $diagnostic.Contains('assert!(complete == (len >= 4));')) {
                throw 'Paired identifier mutation did not reach the completion check'
            }
            if ($case.name -eq 'paired-noop-reader-length-extra' -and
                -not $diagnostic.Contains('assert!(length_result.is_ok() == ready.is_ok());')) {
                throw 'Paired length-extra mutation did not reach the caller completion check'
            }
            if ($case.outcome -ne 'semantic-rejection' -or $case.exit -eq 0 -or
                $case.verified -ne $expectedRejectedVerified -or $case.errors -ne $expectedErrors -or
                -not $diagnostic.Contains($expectedDiagnostic) -or
                -not $diagnostic.Contains($expectedLocation)) {
                throw "Intended rejection missing: $($case.name)"
            }
        }
        $controlHashes += $inventory.Count
    }
    [ordered]@{
        target = $accepted.target
        source_inputs = $acceptedInputs.Count
        unrestricted_acceptances = $acceptanceNames.Count
        verified_per_acceptance = $expectedVerified
        equivalent_controls = $expectedEquivalent
        semantic_rejections = $expectedSemantic
        borrow_rejections = $expectedBorrow
        reconciled_control_input_hashes = $controlHashes
    }
}

$nativeSummary = @()
if ($ReaderInput) {
    $nativeAcceptances = @(
        (Join-Path $EvidenceDirectory "$AcceptanceDirectoryPrefix-$NativeAcceptanceTarget\results.json"),
        (Join-Path $EvidenceDirectory "pin-$AcceptanceDirectoryPrefix-$NativeAcceptanceTarget\results.json")
    )
    $nativeSummary = @(foreach ($name in @('native', $NativeControlFlowDirectory)) {
        $directory = Join-Path $EvidenceDirectory $name
        $record = Read-Record $directory
        $controlFlow = $name -eq $NativeControlFlowDirectory
        $expectedRuns = if ($controlFlow) { 2 } elseif ($StoredHistory) { 40 } elseif ($StoredState) { 38 } elseif ($StoredDirectHeader) { 36 } elseif ($InputAccounting) { 34 } elseif ($BitWriterOutputSchedules) { 32 } elseif ($BitWriterOutput) { 30 } elseif ($PendingOutputAccounting) { 28 } elseif ($BitWriterOwner) { 26 } elseif ($HashSlide) { 24 } elseif ($EncoderWindow) { 22 } elseif ($BackConfig) { 20 } elseif ($GzipStrings) { 18 } else { 16 }
        if ($StoredStream -and -not $controlFlow) { $expectedRuns = 42 }
        if ($StoredDecoderControl -and -not $controlFlow) { $expectedRuns = 46 }
        if ($StoredDecoderSchedules -and -not $controlFlow) { $expectedRuns = 48 }
        if ($StoredDecoderIo -and -not $controlFlow) { $expectedRuns = 50 }
        if ($StoredDecoderCalls -and -not $controlFlow) { $expectedRuns = 54 }
        if ($StoredDecoderCallIo -and -not $controlFlow) { $expectedRuns = 58 }
        if ($StoredDecoderFrames -and -not $controlFlow) { $expectedRuns = 62 }
        if ($StoredDecoderHistory -and -not $controlFlow) { $expectedRuns = 68 }
        if ($record.acceptance -notin $nativeAcceptances -or -not $record.reader_input -or
            [bool]$record.gzip_strings -ne [bool]$GzipStrings -or
            [bool]$record.header_storage -ne [bool]$HeaderStorage -or
            [bool]$record.reader_owner -ne [bool]$ReaderOwner -or
            [bool]$record.reader_cursor -ne [bool]$ReaderCursor -or
            [bool]$record.reader_rewind -ne [bool]$ReaderRewind -or
            [bool]$record.reader_parsers -ne [bool]$ReaderParsers -or
            [bool]$record.reader_chunks -ne [bool]$ReaderChunks -or
            [bool]$record.reader_payload -ne [bool]$ReaderPayload -or
            [bool]$record.reader_header -ne [bool]$ReaderHeader -or
            [bool]$record.reader_tables -ne [bool]$ReaderTables -or
            [bool]$record.reset_keep -ne [bool]$ResetKeep -or
            [bool]$record.dictionary_install -ne [bool]$DictionaryInstall -or
            [bool]$record.back_config -ne [bool]$BackConfig -or
            [bool]$record.reader_schedules -ne [bool]$ReaderSchedules -or
            [bool]$record.encoder_window -ne [bool]$EncoderWindow -or
            [bool]$record.encoder_slide -ne [bool]$EncoderSlide -or
            [bool]$record.symbol_owner -ne [bool]$SymbolOwner -or
            [bool]$record.symbol_writes -ne [bool]$SymbolWrites -or
            [bool]$record.symbol_matches -ne [bool]$SymbolMatches -or
            [bool]$record.symbol_clone -ne [bool]$SymbolClone -or
            [bool]$record.owned_huffman -ne [bool]$OwnedHuffman -or
            [bool]$record.owned_rle -ne [bool]$OwnedRle -or
            [bool]$record.rle_counter -ne [bool]$RleCounter -or
            [bool]$record.hash_slide -ne [bool]$HashSlide -or
            [bool]$record.hash_chain -ne [bool]$HashChain -or
            [bool]$record.hash_head -ne [bool]$HashHead -or
            [bool]$record.hash_insert -ne [bool]$HashInsert -or
            [bool]$record.hash_value -ne [bool]$HashValue -or
            [bool]$record.hash_producers -ne [bool]$HashProducers -or
            [bool]$record.hash_input -ne [bool]$HashInput -or
            [bool]$record.hash_batch -ne [bool]$HashBatch -or
            [bool]$record.hash_rolling_batch -ne [bool]$HashRollingBatch -or
            [bool]$record.hash_batches_final -ne [bool]$HashBatchesFinal -or
            [bool]$record.hash_batch_release -ne [bool]$HashBatchRelease -or
            [bool]$record.hash_history -ne [bool]$HashHistory -or
            [bool]$record.persistent_window -ne [bool]$PersistentWindow -or
            [bool]$record.persistent_tables -ne [bool]$PersistentTables -or
            [bool]$record.persistent_decoder -ne [bool]$PersistentDecoder -or
            [bool]$record.persistent_symbols -ne [bool]$PersistentSymbols -or
            [bool]$record.pending_owner -ne [bool]$PendingOwner -or
            [bool]$record.pending_bits -ne [bool]$PendingBits -or
            [bool]$record.bit_writer_owner -ne [bool]$BitWriterOwner -or
            [bool]$record.stored_frame_owner -ne [bool]$StoredFrameOwner -or
            [bool]$record.fixed_frame_owner -ne [bool]$FixedFrameOwner -or
            [bool]$record.dynamic_frame_owner -ne [bool]$DynamicFrameOwner -or
            [bool]$record.bit_writer_codes -ne [bool]$BitWriterCodes -or
            [bool]$record.bit_writer_frames -ne [bool]$BitWriterFrames -or
            [bool]$record.bit_writer_stored -ne [bool]$BitWriterStored -or
            [bool]$record.state_block_reset -ne [bool]$StateBlockReset -or
            [bool]$record.pending_output -ne [bool]$PendingOutput -or
            [bool]$record.pending_output_accounting -ne [bool]$PendingOutputAccounting -or
            [bool]$record.pending_raw_output -ne [bool]$PendingRawOutput -or
            [bool]$record.bit_writer_output -ne [bool]$BitWriterOutput -or
            [bool]$record.bit_writer_output_schedules -ne [bool]$BitWriterOutputSchedules -or
            [bool]$record.bit_writer_output_progress -ne [bool]$BitWriterOutputProgress -or
            [bool]$record.input_accounting -ne [bool]$InputAccounting -or
            [bool]$record.stored_direct_header -ne [bool]$StoredDirectHeader -or
            [bool]$record.stored_state -ne [bool]$StoredState -or
            [bool]$record.stored_history -ne [bool]$StoredHistory -or
            [bool]$record.stored_stream -ne [bool]$StoredStream -or
            [bool]$record.stored_direct_stream -ne [bool]$StoredDirectStream -or
            [bool]$record.stored_direct_batch -ne [bool]$StoredDirectBatch -or
            [bool]$record.stored_raw_stream -ne [bool]$StoredRawStream -or
            [bool]$record.stored_controller_history -ne [bool]$StoredControllerHistory -or
            [bool]$record.stored_roundtrip -ne [bool]$StoredRoundtrip -or
            [bool]$record.stored_decoder_state -ne [bool]$StoredDecoderState -or
            [bool]$record.stored_dispatch -ne [bool]$StoredDispatch -or
            [bool]$record.stored_decoder_control -ne [bool]$StoredDecoderControl -or
            [bool]$record.stored_decoder_schedules -ne [bool]$StoredDecoderSchedules -or
            [bool]$record.stored_decoder_io -ne [bool]$StoredDecoderIo -or
            [bool]$record.stored_decoder_calls -ne [bool]$StoredDecoderCalls -or
            [bool]$record.stored_decoder_call_io -ne [bool]$StoredDecoderCallIo -or
            [bool]$record.stored_decoder_frames -ne [bool]$StoredDecoderFrames -or
            [bool]$record.stored_decoder_history -ne [bool]$StoredDecoderHistory -or
            [bool]$record.stored_decoder_controller -ne [bool]$StoredDecoderController -or
            [bool]$record.stored_decoder_terminal -ne [bool]$StoredDecoderTerminal -or
            [bool]$record.stored_decoder_cross_phase -ne [bool]$StoredDecoderCrossPhase -or
            [bool]$record.stored_decoder_cross_phase_history -ne [bool]$StoredDecoderCrossPhaseHistory -or
            [bool]$record.stored_decoder_cross_frame -ne [bool]$StoredDecoderCrossFrame -or
            [bool]$record.stored_decoder_construction -ne [bool]$StoredDecoderConstruction -or
            [bool]$record.stored_decoder_recycling -ne [bool]$StoredDecoderRecycling -or
            [bool]$record.decoder_control_flow_only -ne $controlFlow -or
            $record.source_inputs -ne $common.Count -or $record.runs.Count -ne $expectedRuns) {
            throw "Incorrect native record: $name"
        }
        Confirm-Hash $record.acceptance $record.acceptance_sha256
        Confirm-Hash (Join-Path $directory 'check-owner-native.ps1') $record.runner_sha256
        foreach ($run in $record.runs) {
            if ($run.exit -ne 0) { throw "Failed native command: $name $($run.log)" }
            Confirm-Hash (Join-Path $directory $run.log) $run.sha256
        }
        [ordered]@{
            directory = $name
            acceptance_target = $NativeAcceptanceTarget
            successful_command_records = $expectedRuns
        }
    })
}

[ordered]@{
    scope = 'Experimental candidate evidence audit; not trusted-model soundness or whole-library verification'
    runner_sha256 = (Get-FileHash -LiteralPath $PSCommandPath).Hash
    targets = @($summary)
    native_checks = $nativeSummary
} | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $EvidenceDirectory 'audit.json')
$summary | Format-Table
