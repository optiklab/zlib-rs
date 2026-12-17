param(
    [Parameter(Mandatory)]
    [string]$AcceptanceDirectory,
    [Parameter(Mandatory)]
    [string]$Solver,
    [Parameter(Mandatory)]
    [string]$EvidenceDirectory,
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
$PSNativeCommandUseErrorActionPreference = $false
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
if ($WriterMatchBack) { $WriterOwner = $true }
if ($WindowRelease -or $WindowSetHave -or $PointerCursor) { $WindowOwner = $true }
$AcceptanceDirectory = (Resolve-Path -LiteralPath $AcceptanceDirectory).Path
$Solver = (Resolve-Path -LiteralPath $Solver).Path
$EvidenceDirectory = [IO.Path]::GetFullPath($EvidenceDirectory)
if (Test-Path -LiteralPath $EvidenceDirectory) {
    throw "Refusing to overwrite evidence: $EvidenceDirectory"
}
$acceptance = Get-Content -LiteralPath (Join-Path $AcceptanceDirectory 'results.json') -Raw | ConvertFrom-Json
if ([bool]$acceptance.reader_input -ne [bool]$ReaderInput) {
    throw 'Reader-input control selection must match the acceptance record'
}
if ([bool]$acceptance.gzip_strings -ne [bool]$GzipStrings) {
    throw 'Gzip-string control selection must match the acceptance record'
}
if ([bool]$acceptance.header_storage -ne [bool]$HeaderStorage) {
    throw 'Header-storage control selection must match the acceptance record'
}
if ([bool]$acceptance.reader_owner -ne [bool]$ReaderOwner) {
    throw 'Reader-owner control selection must match the acceptance record'
}
if ([bool]$acceptance.reader_cursor -ne [bool]$ReaderCursor) {
    throw 'Reader-cursor control selection must match the acceptance record'
}
if ([bool]$acceptance.reader_rewind -ne [bool]$ReaderRewind) {
    throw 'Reader-rewind control selection must match the acceptance record'
}
if ([bool]$acceptance.reader_parsers -ne [bool]$ReaderParsers) {
    throw 'Reader-parser control selection must match the acceptance record'
}
if ([bool]$acceptance.reader_chunks -ne [bool]$ReaderChunks) {
    throw 'Reader-chunk control selection must match the acceptance record'
}
if ([bool]$acceptance.reader_payload -ne [bool]$ReaderPayload) {
    throw 'Reader-payload control selection must match the acceptance record'
}
if ([bool]$acceptance.reader_header -ne [bool]$ReaderHeader) {
    throw 'Reader-header control selection must match the acceptance record'
}
if ([bool]$acceptance.reader_tables -ne [bool]$ReaderTables) {
    throw 'Reader-tables control selection must match the acceptance record'
}
if ([bool]$acceptance.reset_keep -ne [bool]$ResetKeep) {
    throw 'Reset-keep control selection must match the acceptance record'
}
if ([bool]$acceptance.dictionary_install -ne [bool]$DictionaryInstall) {
    throw 'Dictionary-install control selection must match the acceptance record'
}
if ([bool]$acceptance.back_config -ne [bool]$BackConfig) {
    throw 'Back-config control selection must match the acceptance record'
}
if ([bool]$acceptance.symbol_owner -ne [bool]$SymbolOwner) {
    throw 'Symbol owner configuration differs from acceptance'
}
if ([bool]$acceptance.symbol_writes -ne [bool]$SymbolWrites) {
    throw 'Symbol write configuration differs from acceptance'
}
if ([bool]$acceptance.symbol_matches -ne [bool]$SymbolMatches -or
    [bool]$acceptance.symbol_clone -ne [bool]$SymbolClone -or
    [bool]$acceptance.owned_huffman -ne [bool]$OwnedHuffman -or
    [bool]$acceptance.owned_rle -ne [bool]$OwnedRle -or
    [bool]$acceptance.rle_counter -ne [bool]$RleCounter -or
    [bool]$acceptance.hash_slide -ne [bool]$HashSlide -or
    [bool]$acceptance.hash_chain -ne [bool]$HashChain -or
    [bool]$acceptance.hash_head -ne [bool]$HashHead -or
    [bool]$acceptance.hash_insert -ne [bool]$HashInsert -or
    [bool]$acceptance.hash_value -ne [bool]$HashValue -or
    [bool]$acceptance.hash_producers -ne [bool]$HashProducers -or
    [bool]$acceptance.hash_input -ne [bool]$HashInput -or
    [bool]$acceptance.hash_batch -ne [bool]$HashBatch -or
    [bool]$acceptance.hash_rolling_batch -ne [bool]$HashRollingBatch -or
    [bool]$acceptance.hash_batches_final -ne [bool]$HashBatchesFinal -or
    [bool]$acceptance.hash_batch_release -ne [bool]$HashBatchRelease -or
    [bool]$acceptance.hash_history -ne [bool]$HashHistory -or
    [bool]$acceptance.persistent_window -ne [bool]$PersistentWindow -or
    [bool]$acceptance.persistent_tables -ne [bool]$PersistentTables -or
    [bool]$acceptance.persistent_decoder -ne [bool]$PersistentDecoder -or
    [bool]$acceptance.persistent_symbols -ne [bool]$PersistentSymbols -or
    [bool]$acceptance.pending_owner -ne [bool]$PendingOwner -or
    [bool]$acceptance.pending_bits -ne [bool]$PendingBits -or
    [bool]$acceptance.bit_writer_owner -ne [bool]$BitWriterOwner -or
    [bool]$acceptance.stored_frame_owner -ne [bool]$StoredFrameOwner -or
    [bool]$acceptance.fixed_frame_owner -ne [bool]$FixedFrameOwner -or
    [bool]$acceptance.dynamic_frame_owner -ne [bool]$DynamicFrameOwner -or
    [bool]$acceptance.bit_writer_codes -ne [bool]$BitWriterCodes -or
    [bool]$acceptance.bit_writer_frames -ne [bool]$BitWriterFrames -or
    [bool]$acceptance.bit_writer_stored -ne [bool]$BitWriterStored -or
    [bool]$acceptance.state_block_reset -ne [bool]$StateBlockReset -or
    [bool]$acceptance.pending_output -ne [bool]$PendingOutput -or
    [bool]$acceptance.pending_output_accounting -ne [bool]$PendingOutputAccounting -or
    [bool]$acceptance.pending_raw_output -ne [bool]$PendingRawOutput -or
    [bool]$acceptance.bit_writer_output -ne [bool]$BitWriterOutput -or
    [bool]$acceptance.bit_writer_output_schedules -ne [bool]$BitWriterOutputSchedules -or
    [bool]$acceptance.bit_writer_output_progress -ne [bool]$BitWriterOutputProgress -or
    [bool]$acceptance.input_accounting -ne [bool]$InputAccounting -or
    [bool]$acceptance.stored_direct_header -ne [bool]$StoredDirectHeader -or
    [bool]$acceptance.stored_state -ne [bool]$StoredState -or
    [bool]$acceptance.stored_history -ne [bool]$StoredHistory -or
    [bool]$acceptance.stored_stream -ne [bool]$StoredStream -or
    [bool]$acceptance.stored_direct_stream -ne [bool]$StoredDirectStream -or
    [bool]$acceptance.stored_direct_batch -ne [bool]$StoredDirectBatch -or
    [bool]$acceptance.stored_raw_stream -ne [bool]$StoredRawStream -or
    [bool]$acceptance.stored_controller_history -ne [bool]$StoredControllerHistory -or
    [bool]$acceptance.stored_roundtrip -ne [bool]$StoredRoundtrip -or
    [bool]$acceptance.stored_decoder_state -ne [bool]$StoredDecoderState -or
    [bool]$acceptance.stored_dispatch -ne [bool]$StoredDispatch -or
    [bool]$acceptance.stored_decoder_control -ne [bool]$StoredDecoderControl -or
    [bool]$acceptance.stored_decoder_schedules -ne [bool]$StoredDecoderSchedules -or
    [bool]$acceptance.stored_decoder_io -ne [bool]$StoredDecoderIo -or
    [bool]$acceptance.stored_decoder_calls -ne [bool]$StoredDecoderCalls -or
    [bool]$acceptance.stored_decoder_call_io -ne [bool]$StoredDecoderCallIo -or
    [bool]$acceptance.stored_decoder_frames -ne [bool]$StoredDecoderFrames -or
    [bool]$acceptance.stored_decoder_history -ne [bool]$StoredDecoderHistory -or
    [bool]$acceptance.stored_decoder_controller -ne [bool]$StoredDecoderController -or
    [bool]$acceptance.stored_decoder_terminal -ne [bool]$StoredDecoderTerminal -or
    [bool]$acceptance.stored_decoder_cross_phase -ne [bool]$StoredDecoderCrossPhase -or
    [bool]$acceptance.stored_decoder_cross_phase_history -ne [bool]$StoredDecoderCrossPhaseHistory -or
    [bool]$acceptance.stored_decoder_cross_frame -ne [bool]$StoredDecoderCrossFrame -or
    [bool]$acceptance.stored_decoder_construction -ne [bool]$StoredDecoderConstruction -or
    [bool]$acceptance.stored_decoder_recycling -ne [bool]$StoredDecoderRecycling) {
    throw 'Symbol match/clone configuration differs from acceptance'
}
if ([bool]$acceptance.encoder_slide -ne [bool]$EncoderSlide) {
    throw 'Encoder sliding configuration differs from acceptance'
}
if ([bool]$acceptance.encoder_window -ne [bool]$EncoderWindow) {
    throw 'Encoder Window configuration differs from acceptance'
}
if ([bool]$acceptance.reader_schedules -ne [bool]$ReaderSchedules) {
    throw 'Reader-schedules control selection must match the acceptance record'
}
$baseline = (Get-Content -LiteralPath (Join-Path $AcceptanceDirectory 'stdout.log') -Raw | ConvertFrom-Json).'verification-results'
if ($acceptance.verifier_exit -ne 0 -or $acceptance.runtime_exit -ne 0 -or
    $acceptance.verus_base_revision -notmatch '^[0-9a-f]{40}$' -or
    $acceptance.focused -or $acceptance.consumer_only -or $baseline.errors -ne 0 -or
    -not $baseline.'is-verifying-entire-crate') {
    throw 'Controls require successful unrestricted full-root acceptance and native execution'
}
foreach ($tool in $acceptance.tool_files) {
    if ((Get-FileHash -LiteralPath $tool.path).Hash -ne $tool.sha256) {
        throw "Candidate tool changed: $($tool.path)"
    }
}
if ((Get-FileHash -LiteralPath $Solver).Hash -ne $acceptance.solver_sha256) {
    throw 'Solver differs from acceptance'
}
$inputs = Get-Content -LiteralPath (Join-Path $AcceptanceDirectory 'inputs.json') -Raw | ConvertFrom-Json
foreach ($entry in $inputs) {
    if ((Get-FileHash -LiteralPath (Join-Path (Join-Path $AcceptanceDirectory 'source') $entry.path)).Hash -ne $entry.sha256) {
        throw "Accepted source changed: $($entry.path)"
    }
}
$verifier = @($acceptance.tool_files | Where-Object { [IO.Path]::GetFileName($_.path) -eq 'verus.exe' })
if ($verifier.Count -ne 1) { throw 'Expected one pinned verifier' }
$env:VERUS_Z3_PATH = $Solver
$env:RUSTUP_TOOLCHAIN = '1.100.0-x86_64-pc-windows-msvc'
$env:VERUS_ROOT = Join-Path $AcceptanceDirectory 'tool-libraries'
Remove-Item Env:\VARGO_TARGET_DIR -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Path $EvidenceDirectory | Out-Null
Copy-Item -LiteralPath $PSCommandPath -Destination $EvidenceDirectory
$runnerHash = (Get-FileHash -LiteralPath (Join-Path $EvidenceDirectory 'check-blocker-controls.ps1')).Hash
$cases = @(
    @{
        Name = 'equivalent-length-range'; Outcome = 'verified'
        File = 'zlib-rs\src\inflate\inftrees\entries.rs'
        From = 'if 8 <= index < 28 {'; To = 'if index >= 8 && index < 28 {'
    },
    @{
        Name = 'wrong-length-base'; Outcome = 'semantic-rejection'
        File = 'zlib-rs\src\inflate\inftrees\entries.rs'
        From = '    3, 4, 5, 6, 7, 8, 9, 10, 11, 13,'
        To = '    4, 4, 5, 6, 7, 8, 9, 10, 11, 13,'
        Diagnostic = 'postcondition not satisfied'; Location = 'entries.rs'
    },
    @{
        Name = 'wrong-record-count'; Outcome = 'semantic-rejection'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        From = "fn count(self) -> usize {`n        self.remaining.len() / 3`n    }"
        To = "fn count(self) -> usize {`n        self.remaining.len() / 2`n    }"
        Diagnostic = 'postcondition not satisfied'; Location = 'symbol_buffer.rs'
    }
)
if ($WriterOwner) {
    if (-not $acceptance.writer_owner) { throw 'Writer controls require Writer-owner acceptance' }
    $cases = @(
        @{
            Name = 'equivalent-writer-remaining'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = 'self.capacity() - self.filled'; To = 'self.buf.len() - self.filled'
        },
        @{
            Name = 'wrong-writer-initial-filled'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = '            filled: 0,'; To = '            filled: len,'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-writer-literal'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = 'literal_output::push(buffer, &mut self.filled, byte);'
            To = 'literal_output::push(buffer, &mut self.filled, byte.wrapping_add(1));'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-writer-borrow-extent'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = "                self.filled,`n"; To = "                self.buf.len(),`n"
            Diagnostic = 'precondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'overlapping-writer-owners'; Outcome = 'borrow-rejection'
            File = 'verus\lib.rs'; From = 'mod writer_owner_cases;'
            Diagnostic = 'cannot borrow'; Location = 'lib.rs'
            To = @'
mod writer_owner_cases;
vstd::prelude::verus! {
    use vstd::prelude::*;
    fn overlapping_writer_owners(
        ptr: *mut u8, Tracked(perm): Tracked<&mut vstd::raw_slice::PointsToSlice<u8>>,
    )
        requires perm.matches_range(ptr, 0, 1), perm.len() == 1,
    {
        let mut first = unsafe { writer_owned::Writer::new_uninit(ptr, 1, Tracked(&mut *perm)) };
        let mut second = unsafe { writer_owned::Writer::new_uninit(ptr, 1, Tracked(&mut *perm)) };
        first.push(17);
        second.push(23);
    }
}
'@
        },
        @{
            Name = 'escaping-writer-filled-borrow'; Outcome = 'borrow-rejection'
            File = 'verus\lib.rs'; From = 'mod writer_owner_cases;'
            Diagnostic = 'cannot return value referencing local variable'; Location = 'lib.rs'
            To = @'
mod writer_owner_cases;
vstd::prelude::verus! {
    use vstd::prelude::*;
    fn escaping_writer_filled_borrow<'a>(
        ptr: *mut u8, Tracked(perm): Tracked<&'a mut vstd::raw_slice::PointsToSlice<u8>>,
    ) -> &'a [u8]
        requires perm.matches_range(ptr, 0, 1), perm.len() == 1,
    {
        let mut writer = unsafe { writer_owned::Writer::new_uninit(ptr, 1, Tracked(perm)) };
        writer.push(17);
        writer.filled()
    }
}
'@
        }
    )
}
if ($WriterMatchBack) {
    $cases += @(
        @{
            Name = 'wrong-writer-match-length'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = '1 => match_fill::append(buf, &mut self.filled, length),'
            To = '1 => match_fill::append(buf, &mut self.filled, 0),'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-writer-match-distance'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = '_ => match_append::copy_forward(buf, &mut self.filled, offset_from_end, length),'
            To = '_ => match_append::copy_forward(buf, &mut self.filled, 1, length),'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        }
    )
}
if ($WindowOwner) {
    if (-not $acceptance.window_owner) { throw 'Window controls require Window-owner acceptance' }
    $cases = @(
        @{
            Name = 'equivalent-window-size'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = 'self.buf.len().saturating_sub(Self::padding())'
            To = 'self.buf.len().saturating_sub(64)'
        },
        @{
            Name = 'wrong-window-initial-have'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = "            have,`n"; To = "            have: len,`n"
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-window-clear'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = 'window_metadata::clear(&mut self.have, &mut self.next);'
            To = 'self.next = 0;'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-window-append'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = 'window_append::append(buffer, &mut self.have, &mut self.next, size, input);'
            To = 'window_append::append(buffer, &mut self.have, &mut self.next, size, &[]);'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-window-borrow-extent'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = "                self.have,`n"; To = "                self.buf.len(),`n"
            Diagnostic = 'precondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'overlapping-window-owners'; Outcome = 'borrow-rejection'
            File = 'verus\lib.rs'; From = 'mod window_owner_cases;'
            Diagnostic = 'cannot borrow'; Location = 'lib.rs'
            To = @'
mod window_owner_cases;
vstd::prelude::verus! {
    use vstd::prelude::*;
    fn overlapping_window_owners(
        ptr: *mut u8, Tracked(perm): Tracked<&mut vstd::raw_slice::PointsToSlice<u8>>,
    )
        requires perm.matches_range(ptr, 0, 65), perm.len() == 65,
    {
        let mut first = unsafe { window_owned::Window::from_raw_parts(ptr, 65, Tracked(&mut *perm)) };
        let mut second = unsafe { window_owned::Window::from_raw_parts(ptr, 65, Tracked(&mut *perm)) };
        first.clear();
        second.clear();
    }
}
'@
        },
        @{
            Name = 'escaping-window-prefix-borrow'; Outcome = 'borrow-rejection'
            File = 'verus\lib.rs'; From = 'mod window_owner_cases;'
            Diagnostic = 'cannot return value referencing local variable'; Location = 'lib.rs'
            To = @'
mod window_owner_cases;
vstd::prelude::verus! {
    use vstd::prelude::*;
    fn escaping_window_prefix_borrow<'a>(
        ptr: *mut u8, Tracked(perm): Tracked<&'a mut vstd::raw_slice::PointsToSlice<u8>>,
    ) -> &'a [u8]
        requires perm.matches_range(ptr, 0, 65), perm.len() == 65,
    {
        let window = unsafe { window_owned::Window::from_raw_parts(ptr, 65, Tracked(perm)) };
        window.as_slice()
    }
}
'@
        }
    )
}
if ($WindowRelease) {
    $cases = @(
        @{
            Name = 'equivalent-window-release'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = '        self.buf.into_raw_parts()'
            To = '        let parts = self.buf.into_raw_parts(); parts'
        },
        @{
            Name = 'wrong-window-release-pointer'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = '        self.buf.into_raw_parts()'
            To = '        let (_, len) = self.buf.into_raw_parts(); (core::ptr::null_mut(), len)'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-window-release-length'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = '        self.buf.into_raw_parts()'
            To = '        let (ptr, len) = self.buf.into_raw_parts(); (ptr, len.saturating_sub(1))'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-window-mutable-pointer'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = "        self.buf.as_mut_ptr()`n"
            To = "        core::ptr::null_mut()`n"
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'window-release-while-borrowed'; Outcome = 'borrow-rejection'
            File = 'verus\lib.rs'; From = 'mod window_owner_cases;'
            Diagnostic = 'cannot move out of'; Location = 'lib.rs'
            To = @'
mod window_owner_cases;
vstd::prelude::verus! {
    use vstd::prelude::*;
    fn window_release_while_borrowed(
        ptr: *mut u8, Tracked(perm): Tracked<&mut vstd::raw_slice::PointsToSlice<u8>>,
    )
        requires perm.matches_range(ptr, 0, 65), perm.len() == 65,
    {
        let window = unsafe { window_owned::Window::from_raw_parts(ptr, 65, Tracked(perm)) };
        let prefix = window.as_slice();
        let _parts = window.into_raw_parts();
        assert!(prefix.len() == 0);
    }
}
'@
        }
    )
}
if ($WindowSetHave) {
    $cases = @(
        @{
            Name = 'equivalent-window-set-have'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = '        self.have = have;'
            To = '        let prefix_len = have; self.have = prefix_len;'
        },
        @{
            Name = 'wrong-window-set-have'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = '        self.have = have;'; To = '        self.have = 0;'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-window-set-have-cursor'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = '        self.have = have;'
            To = '        self.have = have; self.next = 0;'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'missing-window-set-have-initialization'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = '        requires old(self).valid(), old(self).prefix_initialized(have as nat),'
            To = '        requires old(self).valid(),'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        }
    )
}
if ($PointerCursor) {
    if (-not $acceptance.pointer_cursor) { throw 'Cursor controls require pointer-candidate acceptance' }
    $ownerPath = Join-Path $AcceptanceDirectory 'source\zlib-rs\src\inflate\writer\owned.rs'
    $ownerText = [IO.File]::ReadAllText($ownerPath).Replace("`r`n", "`n")
    $cursor = [regex]::Matches($ownerText,
        '(?s)    /// Pointer to where the next byte will be written\.\n.*?\n    \}\n')
    if ($cursor.Count -ne 1) { throw 'Expected one cursor method for paired control' }
    $paired = $cursor[0].Value.Replace('old(self).filled_spec()', 'old(self).capacity_spec()').
        Replace('ptr.wrapping_add(self.filled)', 'ptr.wrapping_add(self.capacity())').
        Replace('self.filled as nat', 'self.buf.length() as nat')
    $cases = @(
        @{
            Name = 'equivalent-writer-cursor'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = '        ptr.wrapping_add(self.filled)'
            To = '        ptr.wrapping_add(self.len())'
        },
        @{
            Name = 'wrong-writer-cursor-offset'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = '        ptr.wrapping_add(self.filled)'; To = '        ptr.wrapping_add(0)'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-writer-cursor-pointer'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = '        ptr.wrapping_add(self.filled)'; To = '        core::ptr::null_mut()'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-writer-cursor-frame'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = '        ptr.wrapping_add(self.filled)'
            To = '        self.filled = 0; ptr.wrapping_add(self.filled)'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'paired-wrong-writer-cursor'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = $cursor[0].Value; To = $paired
            Diagnostic = 'precondition not satisfied'; Location = 'writer_owner_cases.rs'
        }
    )
}
if ($WindowInitialize) {
    $cases = @(
        @{
            Name = 'equivalent-window-initialize'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = '        match_fill::fill_region(storage, MaybeUninit::new(0));'
            To = '        match_fill::fill_region(storage, MaybeUninit::new(0u8));'
        },
        @{
            Name = 'wrong-window-initialize-byte'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = '        match_fill::fill_region(storage, MaybeUninit::new(0));'
            To = '        match_fill::fill_region(storage, MaybeUninit::new(1));'
            Diagnostic = 'assertion failed'; Location = 'owned.rs'
        },
        @{
            Name = 'short-window-initialize-extent'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = '        match_fill::fill_region(storage, MaybeUninit::new(0));'
            To = '        match_fill::fill_region(&mut storage[..0], MaybeUninit::new(0));'
            Diagnostic = 'assertion failed'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-window-initialize-cursor'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = '        match_fill::fill_region(storage, MaybeUninit::new(0));'
            To = '        match_fill::fill_region(storage, MaybeUninit::new(0)); self.next = 1;'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'missing-window-initialize-call'; Outcome = 'semantic-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = '        window.initialize_storage();'
            To = ''
            Diagnostic = 'precondition not satisfied'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($WindowWriter) {
    $ownerPath = Join-Path $AcceptanceDirectory 'source\zlib-rs\src\inflate\writer\owned.rs'
    $ownerText = [IO.File]::ReadAllText($ownerPath).Replace("`r`n", "`n")
    $copy = [regex]::Matches($ownerText,
        '(?s)    #\[inline\(always\)\]\n    #\[cfg_attr\(verus_keep_ghost, verus_spec\(\n        requires old\(self\)\.valid\(\), window\.valid\(\),.*?\n    \}\n')
    if ($copy.Count -ne 1) { throw 'Expected one Window copy method for paired control' }
    $paired = $copy[0].Value.Replace(' + range.end - range.start', ' + range.start - range.start').
        Replace('range.end as int)', 'range.start as int)').
        Replace('window.as_slice()[range]', 'window.as_slice()[range.start..range.start]')
    $cases = @(
        @{
            Name = 'equivalent-window-writer-copy'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = '        self.copy_stored(bytes, bytes.len());'
            To = '        let count = bytes.len(); self.copy_stored(bytes, count);'
        },
        @{
            Name = 'wrong-window-writer-count'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = '        self.copy_stored(bytes, bytes.len());'
            To = '        self.copy_stored(bytes, 0);'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-window-writer-range'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = '        let bytes = &window.as_slice()[range];'
            To = '        let bytes = &window.as_slice()[range.start..range.start];'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-window-writer-frame'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = '        self.copy_stored(bytes, bytes.len());'
            To = '        self.copy_stored(bytes, bytes.len()); self.filled = 0;'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'paired-wrong-window-writer-copy'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = $copy[0].Value; To = $paired
            Diagnostic = 'precondition not satisfied'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'overlapping-window-writer'; Outcome = 'borrow-rejection'
            File = 'verus\lib.rs'; From = 'mod window_owner_cases;'
            Diagnostic = 'cannot borrow'; Location = 'lib.rs'
            To = @'
mod window_owner_cases;
vstd::prelude::verus! {
    use vstd::prelude::*;
    fn overlapping_window_writer(
        ptr: *mut u8, Tracked(perm): Tracked<&mut vstd::raw_slice::PointsToSlice<u8>>,
    )
        requires perm.matches_range(ptr, 0, 65), perm.len() == 65,
    {
        let window = unsafe { window_owned::Window::from_raw_parts(ptr, 65, Tracked(&mut *perm)) };
        let mut writer = unsafe { writer_owned::Writer::new_uninit(ptr, 65, Tracked(&mut *perm)) };
        writer.extend_from_window_unpadded(&window, 0..0);
    }
}
'@
        }
    )
}
if ($PartialStore) {
    $ownerPath = Join-Path $AcceptanceDirectory 'source\zlib-rs\src\inflate\writer\owned.rs'
    $ownerText = [IO.File]::ReadAllText($ownerPath).Replace("`r`n", "`n")
    $store = [regex]::Matches($ownerText,
        '(?s)#\[inline\(always\)\]\n#\[cfg_attr\(verus_keep_ghost, verus_verify\)\].*?\n}\n')
    if ($store.Count -ne 1) { throw 'Expected one partial-store method for paired control' }
    $paired = $store[0].Value.Replace('chunk@[i - start@].mem_contents()', 'MemContents::Init(0u8)').
        Replace('buffer.copy_from_slice(&chunk[..count]);', 'match_fill::fill_region(buffer, MaybeUninit::new(0));')
    $cases = @(
        @{
            Name = 'equivalent-partial-store'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = '    buffer.copy_from_slice(&chunk[..count]);'
            To = '    let source = &chunk[..count]; buffer.copy_from_slice(source);'
        },
        @{
            Name = 'wrong-partial-store-values'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = '    buffer.copy_from_slice(&chunk[..count]);'
            To = '    match_fill::fill_region(buffer, MaybeUninit::new(0));'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'overwide-partial-store-borrow'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = "            out,`n            count,"
            To = "            out,`n            N,"
            Diagnostic = 'precondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'paired-wrong-partial-store'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = $store[0].Value; To = $paired
            Diagnostic = 'assertion failed'; Location = 'writer_owner_cases.rs'
        },
        @{
            Name = 'partial-store-while-owned'; Outcome = 'borrow-rejection'
            File = 'verus\lib.rs'; From = 'mod writer_owner_cases;'
            Diagnostic = 'cannot borrow'; Location = 'lib.rs'
            To = @'
mod writer_owner_cases;
vstd::prelude::verus! {
    use vstd::prelude::*;
    fn partial_store_while_owned(
        ptr: *mut u8, permission: &mut Tracked<vstd::raw_slice::PointsToSlice<u8>>,
    )
        requires old(permission)@.matches_range(ptr, 0, 65), old(permission)@.len() == 65,
    {
        let mut writer = unsafe {
            writer_owned::Writer::new_uninit(ptr, 65, Tracked(permission.borrow_mut()))
        };
        unsafe {
            writer_owned::store_chunk_prefix(
                ptr as *mut core::mem::MaybeUninit<u8>, [core::mem::MaybeUninit::new(0u8)],
                1, Ghost(0), permission);
        }
        writer.push(23);
    }
}
'@
        }
    )
}
if ($SharedRead) {
    $ownerPath = Join-Path $AcceptanceDirectory 'source\zlib-rs\src\inflate\writer\owned.rs'
    $ownerText = [IO.File]::ReadAllText($ownerPath).Replace("`r`n", "`n")
    $load = @([regex]::Matches($ownerText,
        '(?s)#\[inline\(always\)\]\n#\[cfg_attr\(verus_keep_ghost, verus_verify\)\].*?\n}\n') |
        Where-Object { $_.Value.Contains('pub(super) unsafe fn load_chunk') })
    if ($load.Count -ne 1) { throw 'Expected one shared-load method for paired control' }
    $paired = $load[0].Value.Replace('permission@.view().contents[start@ + i]', 'MemContents::Init(0u8)').
        Replace("    chunk`n}", "    [MaybeUninit::new(0u8); N]`n}")
    $cases = @(
        @{
            Name = 'equivalent-shared-read'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = '    chunk.copy_from_slice(bytes);'
            To = '    chunk[..].copy_from_slice(bytes);'
        },
        @{
            Name = 'wrong-shared-read-values'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = "    chunk.copy_from_slice(bytes);`n    chunk"
            To = "    chunk.copy_from_slice(bytes);`n    [MaybeUninit::new(0u8); N]"
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'overwide-shared-read'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = "            from,`n            N,"
            To = "            from,`n            N + 1,"
            Diagnostic = 'precondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'paired-wrong-shared-read'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = $load[0].Value; To = $paired
            Diagnostic = 'assertion failed'; Location = 'writer_owner_cases.rs'
        },
        @{
            Name = 'shared-read-while-owned'; Outcome = 'borrow-rejection'
            File = 'verus\lib.rs'; From = 'mod writer_owner_cases;'
            Diagnostic = 'cannot borrow'; Location = 'lib.rs'
            To = @'
mod writer_owner_cases;
vstd::prelude::verus! {
    use vstd::prelude::*;
    fn shared_read_while_owned(
        ptr: *mut u8, permission: &mut Tracked<vstd::raw_slice::PointsToSlice<u8>>,
    )
        requires old(permission)@.matches_range(ptr, 0, 65), old(permission)@.len() == 65,
    {
        let mut writer = unsafe {
            writer_owned::Writer::new_uninit(ptr, 65, Tracked(permission.borrow_mut()))
        };
        let _chunk = unsafe {
            writer_owned::load_chunk::<1>(
                ptr as *const core::mem::MaybeUninit<u8>, Ghost(0),
                Tracked(permission.borrow()))
        };
        writer.push(23);
    }
}
'@
        }
    )
}
if ($RawChunkLoop) {
    $ownerPath = Join-Path $AcceptanceDirectory 'source\zlib-rs\src\inflate\writer\owned.rs'
    $ownerText = [IO.File]::ReadAllText($ownerPath).Replace("`r`n", "`n")
    $loop = @([regex]::Matches($ownerText,
        '(?s)#\[inline\(always\)\]\n#\[cfg_attr\(verus_keep_ghost, verus_verify\)\].*?\n}\n') |
        Where-Object { $_.Value.Contains('pub(super) unsafe fn copy_chunk_unchecked') })
    if ($loop.Count -ne 1) { throw 'Expected one raw copy loop for paired control' }
    $body = $loop[0].Value.IndexOf(") {`n")
    if ($body -lt 0) { throw 'Raw copy loop body anchor missing' }
    $paired = $loop[0].Value.Substring(0, $body + 4).
        Replace('copy_source(input@, permission@)[source@ + i - destination@]',
            'permission@.view().contents[i]') + "}`n"
    $cases = @(
        @{
            Name = 'equivalent-raw-copy-loop'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = '    while remaining > 0 {'; To = '    while remaining != 0 {'
        },
        @{
            Name = 'short-raw-copy-store'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = "                chunk,`n                N,"
            To = "                chunk,`n                N - 1,"
            Diagnostic = 'invariant not satisfied at end of loop body'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-raw-copy-cursor'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = '            src = src.wrapping_add(N);'
            To = '            src = src.wrapping_add(1);'
            Diagnostic = 'invariant not satisfied at end of loop body'; Location = 'owned.rs'
        },
        @{
            Name = 'overwide-raw-copy-tail'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = "                    chunk,`n                    remaining,"
            To = "                    chunk,`n                    N,"
            Diagnostic = 'precondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'paired-noop-raw-copy'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = $loop[0].Value; To = $paired
            Diagnostic = 'assertion failed'; Location = 'writer_owner_cases.rs'
        },
        @{
            Name = 'overlapping-raw-copy-permissions'; Outcome = 'borrow-rejection'
            File = 'verus\lib.rs'; From = 'mod writer_owner_cases;'
            Diagnostic = 'cannot borrow'; Location = 'lib.rs'
            To = @'
mod writer_owner_cases;
vstd::prelude::verus! {
    use vstd::prelude::*;
    fn overlapping_raw_copy_permissions(
        ptr: *mut u8, permission: &mut Tracked<vstd::raw_slice::PointsToSlice<u8>>,
    )
        requires old(permission)@.matches_range(ptr, 0, 65), old(permission)@.len() == 65,
    {
        let dst = ptr.wrapping_add(8);
        unsafe {
            writer_owned::copy_chunk_unchecked::<8>(
                ptr as *const core::mem::MaybeUninit<u8>,
                dst as *mut core::mem::MaybeUninit<u8>, 8, Ghost(0), Ghost(8),
                Tracked(Some(permission.borrow())), Tracked(permission.borrow_mut()));
        }
    }
}
'@
        }
    )
}
if ($WriterPaddedMatch) {
    $ownerPath = Join-Path $AcceptanceDirectory 'source\zlib-rs\src\inflate\writer\owned.rs'
    $ownerText = [IO.File]::ReadAllText($ownerPath).Replace("`r`n", "`n")
    $method = @([regex]::Matches($ownerText,
        '(?s)    #\[inline\(always\)\]\n    #\[cfg_attr\(verus_keep_ghost, verus_spec\(.*?\n    }\n') |
        Where-Object { $_.Value.Contains('pub(super) fn copy_match_help') })
    if ($method.Count -ne 1) { throw 'Expected one padded match dispatcher for paired control' }
    $body = $method[0].Value.IndexOf(' {', $method[0].Value.IndexOf('pub(super) fn copy_match_help'))
    if ($body -lt 0) { throw 'Padded match dispatcher body anchor missing' }
    $paired = $method[0].Value.Substring(0, $body + 2).
        Replace('old(self).filled_spec() + length', 'old(self).filled_spec()').
        Replace("old(self).bytes()`n                + matches::repeated(old(self).bytes(), offset_from_end as nat, length as nat)",
            'old(self).bytes()') + "`n    }`n"
    $cases = @(
        @{
            Name = 'equivalent-padded-match'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = '        if length > offset_from_end {'
            To = '        if offset_from_end < length {'
        },
        @{
            Name = 'short-padded-overlap'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = '            self.copy_match_back(offset_from_end, length);'
            To = '            self.copy_match_back(offset_from_end, length - 1);'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-padded-match-source'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = '            let source = ptr.wrapping_add(start) as *const MaybeUninit<u8>;'
            To = '            let source = ptr.wrapping_add(current) as *const MaybeUninit<u8>;'
            Diagnostic = 'assertion failed'; Location = 'owned.rs'
        },
        @{
            Name = 'missing-padded-match-read-space'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = '        if current + length + N < capacity {'
            To = '        if current + length <= capacity {'
            Diagnostic = 'assertion failed'; Location = 'owned.rs'
        },
        @{
            Name = 'paired-noop-padded-match'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = $method[0].Value; To = $paired
            Diagnostic = 'assertion failed'; Location = 'writer_owner_cases.rs'
        },
        @{
            Name = 'padded-match-while-borrowed'; Outcome = 'borrow-rejection'
            File = 'verus\lib.rs'; From = 'mod writer_owner_cases;'
            Diagnostic = 'cannot borrow'; Location = 'lib.rs'
            To = @'
mod writer_owner_cases;
vstd::prelude::verus! {
    use vstd::prelude::*;
    fn padded_match_while_borrowed(
        ptr: *mut u8, permission: &mut Tracked<vstd::raw_slice::PointsToSlice<u8>>,
    )
        requires old(permission)@.matches_range(ptr, 0, 65), old(permission)@.len() == 65,
    {
        let mut writer = unsafe {
            writer_owned::Writer::new_uninit(ptr, 65, Tracked(permission.borrow_mut()))
        };
        writer.push(23);
        let bytes = writer.filled();
        writer.copy_match_help::<8>(1, 1);
        assert!(bytes[0] == 23);
    }
}
'@
        }
    )
}
if ($WindowPaddedCopy) {
    $ownerPath = Join-Path $AcceptanceDirectory 'source\zlib-rs\src\inflate\writer\owned.rs'
    $ownerText = [IO.File]::ReadAllText($ownerPath).Replace("`r`n", "`n")
    $method = @([regex]::Matches($ownerText,
        '(?s)    #\[inline\(always\)\]\n    #\[cfg_attr\(verus_keep_ghost, cfg_eval\)\]\n    #\[cfg_attr\(verus_keep_ghost, verus_spec\(.*?\n    }\n') |
        Where-Object { $_.Value.Contains('pub(super) fn extend_from_window_help') })
    if ($method.Count -ne 1) { throw 'Expected one padded Window dispatcher for paired control' }
    $body = $method[0].Value.IndexOf(' {', $method[0].Value.IndexOf('pub(super) fn extend_from_window_help'))
    if ($body -lt 0) { throw 'Padded Window dispatcher body anchor missing' }
    $paired = $method[0].Value.Substring(0, $body + 2).
        Replace('old(self).filled_spec() + range.end - range.start', 'old(self).filled_spec()').
        Replace("old(self).bytes()`n                + window.prefix_bytes().subrange(range.start as int, range.end as int)",
            'old(self).bytes()') + "`n    }`n"
    $cases = @(
        @{
            Name = 'equivalent-padded-window'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = '        if self.remaining() >= len + N {'
            To = '        if len + N <= self.remaining() {'
        },
        @{
            Name = 'wrong-padded-window-source'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = '            let source = ptr.wrapping_add(range.start) as *const MaybeUninit<u8>;'
            To = '            let source = ptr.wrapping_add(range.end) as *const MaybeUninit<u8>;'
            Diagnostic = 'precondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-padded-window-filled'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = '            self.filled += len;'
            To = '            self.filled += 0;'
            Diagnostic = 'assertion failed'; Location = 'owned.rs'
        },
        @{
            Name = 'missing-padded-window-validity'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = '        requires old(self).valid(), window.valid(), 0 < N <= 64,'
            To = '        requires old(self).valid(), 0 < N <= 64,'
            Diagnostic = 'precondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'paired-noop-padded-window'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = $method[0].Value; To = $paired
            Diagnostic = 'precondition not satisfied'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'window-release-with-shared-storage'; Outcome = 'borrow-rejection'
            File = 'verus\lib.rs'; From = 'mod window_owner_cases;'
            Diagnostic = 'cannot move out of'; Location = 'lib.rs'
            To = @'
mod window_owner_cases;
vstd::prelude::verus! {
    use vstd::prelude::*;
    fn window_release_with_shared_storage(
        ptr: *mut u8, permission: &mut Tracked<vstd::raw_slice::PointsToSlice<u8>>,
    )
        requires old(permission)@.matches_range(ptr, 0, 65), old(permission)@.len() == 65,
    {
        let window = unsafe {
            window_owned::Window::from_raw_parts(ptr, 65, Tracked(permission.borrow_mut()))
        };
        let input = window.borrow_storage();
        let _ = window.into_raw_parts();
        let _chunk = unsafe {
            writer_owned::load_chunk::<1>(
                ptr as *const core::mem::MaybeUninit<u8>, Ghost(0),
                Tracked(*input.borrow()))
        };
    }
}
'@
        }
    )
}
if ($CpuDispatch) {
    if (-not $acceptance.cpu_dispatch) { throw 'Dispatch controls require std-enabled dispatch acceptance' }
    $ownerPath = Join-Path $AcceptanceDirectory 'source\zlib-rs\src\inflate\writer\owned.rs'
    $ownerText = [IO.File]::ReadAllText($ownerPath).Replace("`r`n", "`n")
    $method = @([regex]::Matches($ownerText,
        '(?s)    #\[inline\(always\)\]\n    #\[cfg_attr\(verus_keep_ghost, verus_spec\(.*?\n    }\n') |
        Where-Object { $_.Value.Contains('pub fn copy_match(') })
    if ($method.Count -ne 1) { throw 'Expected one public match method for paired control' }
    $body = $method[0].Value.IndexOf(' {', $method[0].Value.IndexOf('pub fn copy_match('))
    if ($body -lt 0) { throw 'Public match method body anchor missing' }
    $paired = $method[0].Value.Substring(0, $body + 2).
        Replace('old(self).filled_spec() + length', 'old(self).filled_spec()').
        Replace("old(self).bytes()`n                + matches::repeated(old(self).bytes(), offset_from_end as nat, length as nat)",
            'old(self).bytes()') + "`n    }`n"
    $cases = @(
        @{
            Name = 'equivalent-match-dispatch'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = 'self.copy_match_with_features::<{ CpuFeatures::NONE }>(offset_from_end, length)'
            To = 'self.copy_match_with_features::<0>(offset_from_end, length)'
        },
        @{
            Name = 'wrong-match-dispatch-length'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = '_ => self.copy_match_runtime_dispatch(offset_from_end, length),'
            To = '_ => self.copy_match_runtime_dispatch(offset_from_end, 0),'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-window-dispatch-range'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = '_ => self.extend_from_window_runtime_dispatch(window, range),'
            To = '_ => self.extend_from_window_runtime_dispatch(window, range.start..range.start),'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'invalid-runtime-match-width'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = '        self.copy_match_help::<8>(offset_from_end, length)'
            To = '        self.copy_match_help::<0>(offset_from_end, length)'
            Diagnostic = 'precondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'paired-noop-public-match'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = $method[0].Value; To = $paired
            Diagnostic = 'assertion failed'; Location = 'writer_owner_cases.rs'
        },
        @{
            Name = 'dispatch-match-while-borrowed'; Outcome = 'borrow-rejection'
            File = 'verus\lib.rs'; From = 'mod writer_owner_cases;'
            Diagnostic = 'cannot borrow'; Location = 'lib.rs'
            To = @'
mod writer_owner_cases;
vstd::prelude::verus! {
    use vstd::prelude::*;
    fn dispatch_match_while_borrowed(
        ptr: *mut u8, permission: &mut Tracked<vstd::raw_slice::PointsToSlice<u8>>,
    )
        requires old(permission)@.matches_range(ptr, 0, 65), old(permission)@.len() == 65,
    {
        let mut writer = unsafe {
            writer_owned::Writer::new_uninit(ptr, 65, Tracked(permission.borrow_mut()))
        };
        writer.push(23);
        let bytes = writer.filled();
        writer.copy_match(1, 1);
        assert!(bytes[0] == 23);
    }
}
'@
        }
    )
}
if ($WindowClone) {
    if (-not $acceptance.window_clone) { throw 'Clone controls require Window-clone acceptance' }
    $ownerPath = Join-Path $AcceptanceDirectory 'source\zlib-rs\src\inflate\window\owned.rs'
    $ownerText = [IO.File]::ReadAllText($ownerPath).Replace("`r`n", "`n")
    $method = @([regex]::Matches($ownerText,
        '(?s)    #\[cfg_attr\(verus_keep_ghost, cfg_eval\)\]\n    #\[cfg_attr\(verus_keep_ghost, verus_spec\(result =>.*?\n    }\n') |
        Where-Object { $_.Value.Contains('pub unsafe fn clone_to(') })
    if ($method.Count -ne 1) { throw 'Expected one Window clone method for paired control' }
    $paired = $method[0].Value.
        Replace('result.contents() == self.contents(), result.prefix_bytes() == self.prefix_bytes(),', '').
        Replace('result.storage_initialized() == self.storage_initialized(),', '').
        Replace('result.history() == self.history(),', '').
        Replace('destination.copy_from_slice(source);',
            'match_fill::fill_region(destination, MaybeUninit::new(0));')
    $cases = @(
        @{
            Name = 'equivalent-window-clone'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = '            destination.copy_from_slice(source);'
            To = '            destination[..].copy_from_slice(source);'
        },
        @{
            Name = 'wrong-window-clone-metadata'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = '            have: self.have,'; To = '            have: 0,'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-window-clone-pointer'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = "            buf: unsafe { WeakSliceMut::from_raw_parts_mut(ptr, len) },`n            have: self.have,"
            To = "            buf: unsafe { WeakSliceMut::from_raw_parts_mut(self.buf.as_ptr() as *mut u8, len) },`n            have: self.have,"
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-window-clone-contents'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = '            destination.copy_from_slice(source);'
            To = '            match_fill::fill_region(destination, MaybeUninit::new(0));'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'paired-zero-window-clone'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = $method[0].Value; To = $paired
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'overlapping-window-clone'; Outcome = 'borrow-rejection'
            File = 'verus\lib.rs'; From = 'mod window_owner_cases;'
            Diagnostic = 'cannot borrow'; Location = 'lib.rs'
            To = @'
mod window_owner_cases;
vstd::prelude::verus! {
    use vstd::prelude::*;
    fn overlapping_window_clone(
        ptr: *mut u8, permission: &mut Tracked<vstd::raw_slice::PointsToSlice<u8>>,
    )
        requires old(permission)@.matches_range(ptr, 0, 65), old(permission)@.len() == 65,
    {
        let window = unsafe {
            window_owned::Window::from_raw_parts(ptr, 65, Tracked(permission.borrow_mut()))
        };
        let cloned = unsafe {
            window.clone_to(ptr, 65, Tracked(permission.borrow_mut()))
        };
        assert!(window.have() == cloned.have());
    }
}
'@
        }
    )
}
if ($EmptyOwner) {
    if (-not $acceptance.empty_owner) { throw 'Empty-owner controls require empty-owner acceptance' }
    $ownerPath = Join-Path $AcceptanceDirectory 'source\zlib-rs\src\inflate\window\owned.rs'
    $ownerText = [IO.File]::ReadAllText($ownerPath).Replace("`r`n", "`n")
    $method = @([regex]::Matches($ownerText,
        '(?s)    #\[cfg_attr\(verus_keep_ghost, cfg_eval\)\]\n    #\[cfg_attr\(verus_keep_ghost, verus_spec\(result =>.*?\n    }\n') |
        Where-Object { $_.Value.Contains('pub fn empty(') })
    if ($method.Count -ne 1) { throw 'Expected one empty Window constructor for paired control' }
    $wrongNext = $method[0].Value.Replace("            next,`n", "            next: 1,`n")
    $paired = $wrongNext.
        Replace('result.next_spec() == 0, result.ring_valid(),', 'result.next_spec() == 1,').
        Replace('result.history() == Seq::<u8>::empty(),', '')
    $cases = @(
        @{
            Name = 'equivalent-empty-length'; Outcome = 'verified'
            File = 'zlib-rs\src\weak_slice\parts.rs'
            From = '            len: buf.len(),'; To = '            len: 0,'
        },
        @{
            Name = 'wrong-empty-length'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\weak_slice\parts.rs'
            From = '            len: buf.len(),'; To = '            len: 1,'
            Diagnostic = 'postcondition not satisfied'; Location = 'parts.rs'
        },
        @{
            Name = 'wrong-empty-window-next'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = $method[0].Value; To = $wrongNext
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'empty-permission-nonempty-range'; Outcome = 'semantic-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = '    assert(permission.matches_range(returned.0, 0, 0));'
            To = '    assert(permission.matches_range(returned.0, 0, 1));'
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'paired-empty-window-next'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = $method[0].Value; To = $paired
            Diagnostic = 'precondition not satisfied'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'overlapping-empty-owners'; Outcome = 'borrow-rejection'
            File = 'verus\lib.rs'; From = 'mod window_owner_cases;'
            Diagnostic = 'cannot borrow'; Location = 'lib.rs'
            To = @'
mod window_owner_cases;
vstd::prelude::verus! {
    use vstd::prelude::*;
    fn overlapping_empty_owners(
        Tracked(permission): Tracked<&mut vstd::raw_slice::PointsToSlice<u8>>,
    )
        requires permission.len() == 0,
    {
        let first = window_owned::Window::empty(Tracked(&mut *permission));
        let second = window_owned::Window::empty(Tracked(&mut *permission));
        assert!(first.have() == second.have());
    }
}
'@
        }
    )
}
if ($WriterHandoff) {
    if (-not $acceptance.writer_handoff) { throw 'Handoff controls require Writer-handoff acceptance' }
    $ownerPath = Join-Path $AcceptanceDirectory 'source\zlib-rs\src\inflate\writer\owned.rs'
    $ownerText = [IO.File]::ReadAllText($ownerPath).Replace("`r`n", "`n")
    $method = @([regex]::Matches($ownerText,
        '(?s)    #\[inline\]\n    #\[cfg_attr\(verus_keep_ghost, cfg_eval\)\]\n    #\[cfg_attr\(verus_keep_ghost, verus_spec\(.*?\n    }\n') |
        Where-Object { $_.Value.Contains('pub fn restore(') })
    if ($method.Count -ne 1) { throw 'Expected one Writer restore method for paired control' }
    $paired = $method[0].Value.
        Replace('ensures *final(self) == writer,',
            'ensures final(self).valid(), final(self).filled_spec() == 0,
            final(self).capacity_spec() == writer.capacity_spec(),
            final(self).pointer_spec() == writer.pointer_spec(),
            final(self).contents() == writer.contents(),
            final(self).released() == writer.released(),').
        Replace('        *self = writer;', "        *self = writer;`n        self.filled = 0;")
    $cases = @(
        @{
            Name = 'equivalent-writer-handoff'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = '        core::mem::swap(self, &mut writer);'
            To = '        core::mem::swap(&mut writer, self);'
        },
        @{
            Name = 'wrong-taken-writer-prefix'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = '        core::mem::swap(self, &mut writer);'
            To = "        core::mem::swap(self, &mut writer);`n        writer.filled = 0;"
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-restored-writer-prefix'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = '        *self = writer;'
            To = "        *self = writer;`n        self.filled = 0;"
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'missing-empty-restore-premise'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = '        requires old(self).valid(), old(self).capacity_spec() == 0, writer.valid(),'
            To = '        requires old(self).valid(), writer.valid(),'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'paired-reset-restored-prefix'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\writer\owned.rs'
            From = $method[0].Value; To = $paired
            Diagnostic = 'precondition not satisfied'; Location = 'writer_owner_cases.rs'
        },
        @{
            Name = 'writer-handoff-while-borrowed'; Outcome = 'borrow-rejection'
            File = 'verus\lib.rs'; From = 'mod writer_owner_cases;'
            Diagnostic = 'cannot borrow'; Location = 'lib.rs'
            To = @'
mod writer_owner_cases;
vstd::prelude::verus! {
    use vstd::prelude::*;
    fn writer_handoff_while_borrowed<'a>(
        ptr: *mut u8,
        Tracked(permission): Tracked<&'a mut vstd::raw_slice::PointsToSlice<u8>>,
        Tracked(empty): Tracked<&'a mut vstd::raw_slice::PointsToSlice<u8>>,
    )
        requires permission.matches_range(ptr, 0, 1), permission.len() == 1, empty.len() == 0,
    {
        let mut writer = unsafe { writer_owned::Writer::new_uninit(ptr, 1, Tracked(permission)) };
        writer.push(17);
        let bytes = writer.filled();
        let working = writer.take(Tracked(empty));
        assert!(bytes[0] == 17);
        writer.restore(working);
    }
}
'@
        }
    )
}
if ($OwnedEmpty) {
    if (-not $acceptance.owned_empty) { throw 'Owned-empty controls require owned-empty acceptance' }
    $borrow = @($cases | Where-Object Name -EQ 'writer-handoff-while-borrowed')
    if ($borrow.Count -ne 1) { throw 'Expected the handoff borrow control' }
    $borrow[0].To = $borrow[0].To.Replace('writer.take(Tracked(empty))', 'writer.take()')
    $cases += @{
        Name = 'nonempty-as-owned-empty'; Outcome = 'semantic-rejection'
        File = 'verus\lib.rs'; From = 'mod writer_owner_cases;'
        Diagnostic = 'assertion failed'; Location = 'lib.rs'
        To = @'
mod writer_owner_cases;
vstd::prelude::verus! {
    use vstd::prelude::*;
    proof fn nonempty_as_owned_empty(
        tracked permission: vstd::raw_slice::PointsToSlice<u8>,
    )
        requires permission.well_formed(), permission.len() == 1,
    {
        let tracked owner = weak_slice::SlicePermission::Empty(permission);
        assert(owner.valid());
    }
}
'@
    }
}
if ($WindowOwnedEmpty) {
    if (-not $acceptance.window_owned_empty) { throw 'Window controls require owned-empty Window acceptance' }
    $nonempty = @($cases | Where-Object Name -EQ 'nonempty-as-owned-empty')
    if ($nonempty.Count -ne 1) { throw 'Expected the nonempty permission control' }
    $ownerPath = Join-Path $AcceptanceDirectory 'source\zlib-rs\src\inflate\window\owned.rs'
    $ownerText = [IO.File]::ReadAllText($ownerPath).Replace("`r`n", "`n")
    $method = @([regex]::Matches($ownerText,
        '(?s)    #\[inline\]\n    #\[cfg_attr\(verus_keep_ghost, cfg_eval\)\]\n    #\[cfg_attr\(verus_keep_ghost, verus_spec\(.*?\n    }\n') |
        Where-Object { $_.Value.Contains('pub fn take(') })
    if ($method.Count -ne 1) { throw 'Expected one Window take method for paired control' }
    $paired = $method[0].Value.
        Replace('ensures result == *old(self), result.valid(),',
            'ensures result.valid(), result.have_spec() == old(self).have_spec(),
            result.next_spec() == 0,
            result.capacity_spec() == old(self).capacity_spec(),
            result.pointer_spec() == old(self).pointer_spec(),
            result.contents() == old(self).contents(),
            result.released() == old(self).released(),').
        Replace('        core::mem::swap(self, &mut window);',
            "        core::mem::swap(self, &mut window);`n        window.next = 0;")
    $cases = @(
        @{
            Name = 'equivalent-window-take'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = '        core::mem::swap(self, &mut window);'
            To = '        core::mem::swap(&mut window, self);'
        },
        @{
            Name = 'wrong-taken-window-history'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = '        core::mem::swap(self, &mut window);'
            To = "        core::mem::swap(self, &mut window);`n        window.have = 0;"
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-taken-window-cursor'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = '        core::mem::swap(self, &mut window);'
            To = "        core::mem::swap(self, &mut window);`n        window.next = 0;"
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-window-take-placeholder'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = '        core::mem::swap(self, &mut window);'
            To = "        core::mem::swap(self, &mut window);`n        self.next = 1;"
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'paired-reset-taken-window-cursor'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = $method[0].Value; To = $paired
            Diagnostic = 'invariant not satisfied at end of loop body'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'window-take-while-borrowed'; Outcome = 'borrow-rejection'
            File = 'verus\lib.rs'; From = 'mod window_owner_cases;'
            Diagnostic = 'cannot borrow'; Location = 'lib.rs'
            To = @'
mod window_owner_cases;
vstd::prelude::verus! {
    use vstd::prelude::*;
    fn window_take_while_borrowed<'a>(
        ptr: *mut u8,
        Tracked(permission): Tracked<&'a mut vstd::raw_slice::PointsToSlice<u8>>,
    )
        requires permission.matches_range(ptr, 0, 1), permission.len() == 1,
            permission.initialized(0, 1),
    {
        let mut window = unsafe { window_owned::Window::from_raw_parts(ptr, 1, Tracked(permission)) };
        proof { window.initialized_prefix(1); }
        unsafe { window.set_have(1); }
        let bytes = window.as_slice();
        let taken = window.take();
        assert!(bytes.len() == 1);
        let _ = taken.into_raw_parts();
    }
}
'@
        }
    ) + $nonempty
}
if ($AllocationLayout) {
    if (-not $acceptance.allocation_layout) { throw 'Layout controls require allocation-layout acceptance' }
    $cases += @(
        @{
            Name = 'overlapping-allocation-ranges'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\allocation_layout.rs'
            From = '    let window_pos = state_size + alignment_offset(state_size);'
            To = '    let window_pos = state_size - state_size;'
            Diagnostic = 'postcondition not satisfied'; Location = 'allocation_layout.rs'
        },
        @{
            Name = 'missing-allocation-alignment-slack'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\allocation_layout.rs'
            From = '    let total_size = window_pos + WINDOW_SIZE + ALIGN_SIZE;'
            To = '    let total_size = window_pos + WINDOW_SIZE;'
            Diagnostic = 'postcondition not satisfied'; Location = 'allocation_layout.rs'
        }
    )
}
if ($AllocationPartition) {
    if (-not $acceptance.allocation_partition) { throw 'Partition controls require resource-backed acceptance' }
    $cases += @(
        @{
            Name = 'overlapping-partition-permissions'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\allocation_partition.rs'
            From = '    let window = (state as *mut u8).wrapping_add(layout.window_pos);'
            To = '    let window = (state as *mut u8).wrapping_add(0);'
            Diagnostic = 'assertion failed'; Location = 'allocation_partition.rs'
        },
        @{
            Name = 'missing-reclaimed-padding'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\allocation_partition.rs'
            From = '        self.padding.join(state).join(window)'
            To = '        state.join(window)'
            Diagnostic = 'postcondition not satisfied'; Location = 'allocation_partition.rs'
        },
        @{
            Name = 'reclaim-with-live-window'; Outcome = 'borrow-rejection'
            File = 'verus\lib.rs'; From = 'mod window_owner_cases;'
            Diagnostic = 'cannot move out of'; Location = 'lib.rs'
            To = @'
mod window_owner_cases;
vstd::prelude::verus! {
    use vstd::prelude::*;
    fn reclaim_with_live_window(
        ptr: *mut u8, Tracked(raw): Tracked<vstd::raw_ptr::PointsToRaw>,
    )
        requires ptr.addr() != 0, ptr.addr() + 32960 <= usize::MAX,
            raw.is_range(ptr.addr() as int, 32960),
            raw.provenance() == ptr@.provenance,
    {
        let layout = allocation_layout::for_state_size(1);
        proof { broadcast use vstd::layout::align_of_u8; }
        let parts = unsafe { allocation_partition::partition::<u8>(ptr, &layout, Tracked(raw)) };
        let tracked mut permission = parts.permission.get();
        let window = unsafe {
            window_owned::Window::from_raw_parts(parts.window, 32832, Tracked(&mut permission.window))
        };
        let tracked reclaimed = permission.reclaim(ptr, layout.total_size);
        let _ = window.into_raw_parts();
    }
}
'@
        }
    )
}
if ($AllocationGeometry) {
    if (-not $acceptance.allocation_geometry) { throw 'Geometry controls require adapter acceptance' }
    $cases += @(
        @{
            Name = 'missing-callback-header-extent'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\allocate\geometry.rs'
            From = '    size + HEADER_SIZE + alignment'
            To = '    size + alignment'
            Diagnostic = 'postcondition not satisfied'; Location = 'geometry.rs'
        },
        @{
            Name = 'missing-callback-header-branch'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\allocate\geometry.rs'
            From = '    if align_diff < HEADER_SIZE {'
            To = '    if align_diff < 0 {'
            Diagnostic = 'postcondition not satisfied'; Location = 'geometry.rs'
        },
        @{
            Name = 'misaligned-callback-header-bump'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\allocate\geometry.rs'
            From = '        align_diff + core::cmp::max(HEADER_SIZE, alignment)'
            To = '        align_diff + HEADER_SIZE'
            Diagnostic = 'postcondition not satisfied'; Location = 'geometry.rs'
        }
    )
}
if ($ResetState) {
    if (-not $acceptance.reset_state) { throw 'Reset controls require reset-state acceptance' }
    $dictionarySource = [IO.File]::ReadAllText((Join-Path $AcceptanceDirectory 'source\zlib-rs\src\inflate\window\owned.rs')).Replace("`r`n", "`n")
    $dictionaryMethod = [regex]::Match($dictionarySource,
        '(?s)    #\[cfg_attr\(verus_keep_ghost, cfg_eval\)\]\n    #\[cfg_attr\(verus_keep_ghost, verus_spec\(result =>\n        requires self.valid\(\), self.ring_valid\(\), old\(destination\).*?\n    \}').Value
    if (-not $dictionaryMethod) { throw 'Missing dictionary extraction method' }
    $physicalDictionary = $dictionaryMethod.Replace('MemContents::Init(self.history()[i])',
        'MemContents::Init(self.prefix_bytes()[i])')
    $physicalDictionary = [regex]::Replace($physicalDictionary,
        '(?s)        let tail = self.have - self.next;.*?        self.have\n    \}',
        "        destination[..self.have].copy_from_slice(source);`n        self.have`n    }")
    $cases += @(
        @{
            Name = 'equivalent-dictionary-tail'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = '        let tail = self.have - self.next;'
            To = '        let tail = self.have() - self.next();'
        },
        @{
            Name = 'missing-dictionary-tail-copy'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = '        destination[..tail].copy_from_slice(&source[self.next..]);'
            To = ''
            Diagnostic = 'assertion failed'; Location = 'owned.rs'
        },
        @{
            Name = 'missing-dictionary-head-copy'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = '        destination[tail..self.have].copy_from_slice(&source[..self.next]);'
            To = ''
            Diagnostic = 'assertion failed'; Location = 'owned.rs'
        },
        @{
            Name = 'clobbered-dictionary-spare-cell'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = '        destination[tail..self.have].copy_from_slice(&source[..self.next]);'
            To = '        destination[tail..self.have].copy_from_slice(&source[..self.next]); if self.have < destination.len() { destination[self.have].write(0); }'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'paired-physical-dictionary-order'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = $dictionaryMethod; To = $physicalDictionary
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'reject-accepted-zero-width'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\reset_config.rs'
            From = '    if window_bits != 0 && !(8..=15).contains(&window_bits) {'
            To = '    if !(8..=15).contains(&window_bits) {'
            Diagnostic = 'postcondition not satisfied'; Location = 'reset_config.rs'
        },
        @{
            Name = 'mutate-rejected-configuration'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\reset_config.rs'
            From = '            return Err(false);'
            To = '            *wrap = 0; return Err(false);'
            Diagnostic = 'postcondition not satisfied'; Location = 'reset_config.rs'
        },
        @{
            Name = 'clear-window-before-config-validation'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\reset_state.rs'
            From = '    match reset_config::configure(bits, wrap, wbits) {'
            To = '    window(history, error); match reset_config::configure(bits, wrap, wbits) {'
            Diagnostic = 'postcondition not satisfied'; Location = 'reset_state.rs'
        },
        @{
            Name = 'drop-reset-high-flags'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\reset_state.rs'
            From = '    *flags |= 4;'
            To = '    *flags = 4;'
            Diagnostic = 'postcondition not satisfied'; Location = 'reset_state.rs'
        },
        @{
            Name = 'retain-reset-reader-bits'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\reset_state.rs'
            From = '    buffer::reset_bits(word, count);'
            To = '    *count = 0;'
            Diagnostic = 'postcondition not satisfied'; Location = 'reset_state.rs'
        }
    )
}
if ($ReaderInput) {
    $inputSource = [IO.File]::ReadAllText((Join-Path $AcceptanceDirectory 'source\zlib-rs\src\inflate\bitreader\input.rs')).Replace("`r`n", "`n")
    $fillMethod = $inputSource.Substring($inputSource.IndexOf("#[inline]`n"))
    $pairedFill = [regex]::Replace($fillMethod, '(?s)    ensures result\.0 <= len,.*?\)\)\]',
        @'
    ensures result.0 == 0, result.1 == (*old(count) >= target),
        *final(ptr) == *old(ptr), *final(word) == *old(word),
        *final(count) == *old(count),
))]
'@)
    $pairedFill = [regex]::Replace($pairedFill, '(?s)\) -> \(usize, bool\) \{.*\}\s*$',
        ") -> (usize, bool) {`n    (0, *count as usize >= target)`n}`n")
    $readerSharedBorrow = @'
mod window_owner_cases;
vstd::prelude::verus! {
    use vstd::prelude::*;
    fn reader_input_shared_clear(window: &mut window_owned::Window<'_>)
        requires old(window).valid(),
    {
        let len = window.have();
        let ptr = window.as_ptr();
        let Tracked(permission) = window.borrow_storage();
        let bytes = unsafe {
            reader_input::borrow(ptr, len, Ghost(0), Tracked(Some(permission)))
        };
        assert!(bytes.len() == len);
        window.clear();
    }
}
'@
    $cases = @(
        @{
            Name = 'equivalent-reader-empty'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\bitreader\input.rs'
            From = "    if len == 0 {`n        return &[];"
            To = "    if 0 == len {`n        return &[];"
        },
        @{
            Name = 'reader-clear-after-shared-borrow'; Outcome = 'verified'
            File = 'verus\lib.rs'; From = 'mod window_owner_cases;'; To = $readerSharedBorrow
            VerifiedDelta = 1
        },
        @{
            Name = 'wrong-reader-borrow-offset'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\input.rs'
            From = "        slice_ref(`n            ptr,`n            len,`n            #[cfg(verus_keep_ghost)]`n            start,"
            To = "        slice_ref(`n            ptr,`n            len,`n            #[cfg(verus_keep_ghost)]`n            verus_exec_expr!(Ghost(start@ + 1)),"
            Diagnostic = 'precondition not satisfied'; Location = 'input.rs'
        },
        @{
            Name = 'wrong-reader-empty-length'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\input.rs'
            From = '        return &[];'; To = '        return &[0];'
            Diagnostic = 'postcondition not satisfied'; Location = 'input.rs'
        },
        @{
            Name = 'missing-reader-initialization'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\input.rs'
            From = '        && permission.unwrap().initialized(start, len as nat)'
            To = ''
            Diagnostic = 'precondition not satisfied'; Location = 'input.rs'
        },
        @{
            Name = 'skipped-reader-cursor'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\input.rs'
            From = '    *ptr = ptr.wrapping_add(result.0);'; To = ''
            Diagnostic = 'postcondition not satisfied'; Location = 'input.rs'
        },
        @{
            Name = 'overadvanced-reader-cursor'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\input.rs'
            From = '    *ptr = ptr.wrapping_add(result.0);'
            To = '    *ptr = ptr.wrapping_add(result.0).wrapping_add(1);'
            Diagnostic = 'postcondition not satisfied'; Location = 'input.rs'
        },
        @{
            Name = 'empty-reader-requires-permission'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\input.rs'
            From = '    len == 0 || permission.is_some()'
            To = '    permission.is_some()'
            Diagnostic = 'precondition not satisfied'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'paired-noop-reader-fill'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\input.rs'
            From = $fillMethod; To = $pairedFill
            Diagnostic = 'precondition not satisfied'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'reader-clear-with-live-shared-borrow'; Outcome = 'borrow-rejection'
            File = 'verus\lib.rs'; From = 'mod window_owner_cases;'
            To = $readerSharedBorrow.Replace('        let bytes = unsafe {',
                "        window.clear();`n        let bytes = unsafe {").
                Replace("        window.clear();`n    }", "    }")
            Diagnostic = 'cannot borrow'; Location = 'lib.rs'
        }
    )
}
if ($GzipStrings) {
    $headerSource = [IO.File]::ReadAllText((Join-Path $AcceptanceDirectory 'source\zlib-rs\src\inflate\gzip_header.rs')).Replace("`r`n", "`n")
    $scanner = [regex]::Match($headerSource,
        '(?s)#\[inline\]\n#\[cfg_attr\(verus_keep_ghost, cfg_eval\)\].*?\n\}\n').Value
    if (-not $scanner) { throw 'Missing gzip scanner mutation anchor' }
    $unboundedScanner = @'
#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result@ == input@,
))]
pub(crate) fn string_prefix(input: &[u8]) -> &[u8] {
    input
}

'@
    $cases = @(
        @{
            Name = 'equivalent-gzip-zero'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\gzip_header.rs'
            From = '    *byte == 0'; To = '    0 == *byte'
        },
        @{
            Name = 'wrong-gzip-zero-predicate'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\gzip_header.rs'
            From = '    *byte == 0'; To = '    *byte != 0'
            Diagnostic = 'postcondition not satisfied'; Location = 'gzip_header.rs'
        },
        @{
            Name = 'excluded-gzip-terminator'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\gzip_header.rs'
            From = 'Some(index) => &input[..=index],'; To = 'Some(index) => &input[..index],'
            Diagnostic = 'postcondition not satisfied'; Location = 'gzip_header.rs'
        },
        @{
            Name = 'missing-gzip-unterminated-input'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\gzip_header.rs'
            From = 'None => input,'; To = 'None => &[],'
            Diagnostic = 'postcondition not satisfied'; Location = 'gzip_header.rs'
        },
        @{
            Name = 'overconsumed-gzip-input'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\gzip_header.rs'
            From = 'Some(index) => &input[..=index],'; To = 'Some(_index) => input,'
            Diagnostic = 'postcondition not satisfied'; Location = 'gzip_header.rs'
        },
        @{
            Name = 'paired-unbounded-gzip-prefix'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\gzip_header.rs'
            From = $scanner; To = $unboundedScanner
            Diagnostic = 'precondition not satisfied'; Location = 'gzip_string_cases.rs'
        },
        @{
            Name = 'missing-gzip-prior-nonzero'; Outcome = 'semantic-rejection'
            File = 'proofs\gzip_header.rs'
            From = '    requires forall|i: int| 0 <= i < prior.len() ==> #[trigger] prior[i] != 0,'
            To = '    requires'
            Diagnostic = 'assertion failed'; Location = 'gzip_header.rs'
        }
    )
}
if ($HeaderStorage) {
    $storageSource = [IO.File]::ReadAllText((Join-Path $AcceptanceDirectory 'source\zlib-rs\src\inflate\header_storage.rs')).Replace("`r`n", "`n")
    $appendDocumentation = $storageSource.IndexOf('/// `out` must designate storage')
    if ($appendDocumentation -lt 0) { throw 'Missing header append documentation anchor' }
    $appendStart = $storageSource.IndexOf('#[inline]', $appendDocumentation)
    $appendEnd = $storageSource.IndexOf('#[cfg(test)]', $appendStart)
    if ($appendStart -lt 0 -or $appendEnd -lt $appendStart) { throw 'Missing header append mutation anchor' }
    $appendMethod = $storageSource.Substring($appendStart, $appendEnd - $appendStart)
    $noopAppend = @'
#[inline]
#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires *old(filled) as int + free <= usize::MAX,
        permission@.matches_range(out, start@, *old(filled) as nat + free as nat),
    ensures result == 0, *final(filled) == *old(filled),
        mut_ref_future(permission@).ptr() == permission@.ptr(),
        mut_ref_future(permission@).len() == permission@.len(),
        mut_ref_future(permission@).view().contents == permission@.view().contents,
))]
pub(super) unsafe fn append(
    out: *mut u8,
    free: usize,
    filled: &mut usize,
    input: &[u8],
    #[cfg(verus_keep_ghost)] start: Ghost<nat>,
    #[cfg(verus_keep_ghost)] permission: Tracked<&mut PointsToSlice<u8>>,
) -> usize {
    0
}

'@
    $sharedStorage = @'
mod header_storage_cases;
mod header_storage_borrow_probe {
vstd::prelude::verus! {
    use crate::header_storage;
    use vstd::prelude::*;
    fn header_write_after_read(
        ptr: *mut u8, Tracked(permission): Tracked<&mut vstd::raw_slice::PointsToSlice<u8>>,
    )
        requires permission.matches_range(ptr, 0, 1), permission.initialized(0, 1),
    {
        let bytes = vstd::raw_slice::slice_ref(ptr as *const u8, 1, Ghost(0), Tracked(&*permission));
        assert!(bytes.len() == 1);
        unsafe { header_storage::copy(ptr, &[23u8], Ghost(0), Tracked(&mut *permission)); }
    }
}
}
'@
    $cases = @(
        @{
            Name = 'equivalent-header-minimum'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\header_storage.rs'
            From = 'Ord::min(input.len(), free)'; To = 'Ord::min(free, input.len())'
        },
        @{
            Name = 'header-write-after-shared-borrow'; Outcome = 'verified'
            File = 'verus\lib.rs'; From = 'mod header_storage_cases;'; To = $sharedStorage
            VerifiedDelta = 1
        },
        @{
            Name = 'missing-header-copy'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\header_storage.rs'
            From = 'stored_copy::append(buffer, &mut filled, input, input.len());'
            To = 'stored_copy::append(buffer, &mut filled, &[], input.len());'
            Diagnostic = 'assertion failed'; Location = 'header_storage.rs'
        },
        @{
            Name = 'wrong-header-offset'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\header_storage.rs'
            From = 'out.wrapping_add(*filled),'; To = 'out.wrapping_add(*filled).wrapping_add(1),'
            Diagnostic = 'precondition not satisfied'; Location = 'header_storage.rs'
        },
        @{
            Name = 'overread-header-input'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\header_storage.rs'
            From = 'let count = Ord::min(input.len(), free);'; To = 'let count = free;'
            Diagnostic = 'precondition not satisfied'; Location = 'header_storage.rs'
        },
        @{
            Name = 'missing-header-filled'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\header_storage.rs'
            From = '    *filled += count;'; To = ''
            Diagnostic = 'postcondition not satisfied'; Location = 'header_storage.rs'
        },
        @{
            Name = 'overwide-header-borrow'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\header_storage.rs'
            From = "            input.len(),"; To = "            input.len() + 1,"
            Diagnostic = 'precondition not satisfied'; Location = 'header_storage.rs'
        },
        @{
            Name = 'paired-noop-header-append'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\header_storage.rs'
            From = $appendMethod; To = $noopAppend
            Diagnostic = 'assertion failed'; Location = 'header_storage_cases.rs'
        },
        @{
            Name = 'header-write-with-live-shared-borrow'; Outcome = 'borrow-rejection'
            File = 'verus\lib.rs'; From = 'mod header_storage_cases;'
            To = $sharedStorage.Replace("        assert!(bytes.len() == 1);`n", '').
                Replace('        unsafe { header_storage::copy(ptr, &[23u8], Ghost(0), Tracked(&mut *permission)); }',
                    "        unsafe { header_storage::copy(ptr, &[23u8], Ghost(0), Tracked(&mut *permission)); }`n        assert!(bytes.len() == 1);")
            Diagnostic = 'cannot borrow'; Location = 'lib.rs'
        }
    )
}
if ($ReaderOwner) {
    $readerSource = [IO.File]::ReadAllText((Join-Path $AcceptanceDirectory 'source\zlib-rs\src\inflate\bitreader\owned.rs')).Replace("`r`n", "`n")
    $peekMethod = [regex]::Match($readerSource,
        '(?s)    #\[inline\(always\)\]\n    #\[cfg_attr\(verus_keep_ghost, verus_spec\(result =>\n        requires old\(self\)\.valid\(\), n < 64,.*?\n    \}').Value
    if (-not $peekMethod) { throw 'Missing reader peek mutation anchor' }
    $zeroPeek = @'
    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).valid(), n < 64,
        ensures *final(self) == *old(self), result == 0,
    ))]
    pub fn bits(&mut self, n: usize) -> u64 {
        0
    }
'@
    $sharedReader = @'
mod window_owner_cases;
vstd::prelude::verus! {
    use vstd::prelude::*;
    fn reader_owner_then_clear(window: &mut window_owned::Window<'_>)
        requires old(window).valid(),
    {
        let len = window.have();
        let ptr = window.as_ptr();
        let Tracked(permission) = window.borrow_storage();
        let mut reader = bitreader_owned::BitReader::empty();
        unsafe { reader.update_slice(ptr, len, Ghost(0), Tracked(Some(permission))); }
        assert!(reader.as_slice().len() == len);
        window.clear();
    }
}
'@
    $cases = @(
        @{
            Name = 'equivalent-reader-owner-remaining'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = 'self.end as usize - self.ptr as usize'
            To = 'self.end.addr() - self.ptr.addr()'
        },
        @{
            Name = 'reader-owner-clear-after-use'; Outcome = 'verified'
            File = 'verus\lib.rs'; From = 'mod window_owner_cases;'; To = $sharedReader
            VerifiedDelta = 1
        },
        @{
            Name = 'wrong-reader-owner-empty-count'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = '            bits_used: count,'; To = '            bits_used: count.wrapping_add(1),'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-reader-owner-end'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = '        let end = ptr.wrapping_add(len);'
            To = '        let end = ptr.wrapping_add(len).wrapping_add(1);'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-reader-owner-fill-target'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = "                target,`n"; To = "                0,`n"
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'stale-reader-owner-offset'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = 'Ghost(self.start@ + _consumed as nat)'; To = 'Ghost(self.start@)'
            Diagnostic = 'assertion failed'; Location = 'owned.rs'
        },
        @{
            Name = 'missing-reader-owner-consumption'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = 'buffer::consume_bits(&mut self.bit_buffer, &mut self.bits_used, n);'
            To = 'buffer::consume_bits(&mut self.bit_buffer, &mut self.bits_used, 0);'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'paired-zero-reader-owner-peek'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $peekMethod; To = $zeroPeek
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'reader-owner-clear-before-use'; Outcome = 'borrow-rejection'
            File = 'verus\lib.rs'; From = 'mod window_owner_cases;'
            To = $sharedReader.Replace("        window.clear();`n", '').
                Replace('        assert!(reader.as_slice().len() == len);',
                    "        window.clear();`n        assert!(reader.as_slice().len() == len);")
            Diagnostic = 'cannot borrow'; Location = 'lib.rs'
        }
    )
}
if ($ReaderCursor) {
    $advancePosition = $readerSource.IndexOf('    pub fn advance(')
    if ($advancePosition -lt 0) { throw 'Missing reader advance mutation anchor' }
    $advanceStart = $readerSource.LastIndexOf('    #[inline(always)]', $advancePosition)
    $advanceEnd = $readerSource.IndexOf('    #[inline(always)]', $advancePosition)
    if ($advanceStart -lt 0 -or $advanceEnd -lt $advancePosition) { throw 'Missing reader advance method bounds' }
    $advanceMethod = $readerSource.Substring($advanceStart, $advanceEnd - $advanceStart)
    $noopAdvance = @'
    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(),
        ensures *final(self) == *old(self),
    ))]
    pub fn advance(&mut self, bytes: usize) {
    }

'@
    $cases = @(
        @{
            Name = 'equivalent-wide-reader-cursor'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = 'self.ptr = self.ptr.wrapping_add(increment as usize);'
            To = 'self.ptr = self.ptr.wrapping_add(usize::from(increment));'
        },
        @{
            Name = 'equivalent-reader-advance-minimum'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = 'let advanced = Ord::min(bytes, self.bytes_remaining());'
            To = 'let advanced = Ord::min(self.bytes_remaining(), bytes);'
        },
        @{
            Name = 'skipped-wide-reader-cursor'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = '        self.ptr = self.ptr.wrapping_add(increment as usize);'; To = ''
            Diagnostic = 'assertion failed'; Location = 'owned.rs'
        },
        @{
            Name = 'short-wide-reader-borrow'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = "                self.bytes_remaining(),`n"; To = "                7,`n"
            Diagnostic = 'precondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-wide-reader-count'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = 'let increment = buffer::refill_from_slice(&mut self.bit_buffer, &mut self.bits_used, input);'
            To = 'let increment = buffer::refill_from_slice(&mut self.bit_buffer, &mut self.bits_used, input); self.bits_used = 0;'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'paired-noop-reader-advance'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $advanceMethod; To = $noopAdvance
            Diagnostic = 'precondition not satisfied'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'missing-wide-reader-cache'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = 'requires old(self).cache_valid(), old(self).remaining() >= 8, old(self).count() < 64,'
            To = 'requires old(self).valid(), old(self).remaining() >= 8, old(self).count() < 64,'
            Diagnostic = 'precondition not satisfied'; Location = 'owned.rs'
        }
    )
}
if ($ReaderRewind) {
    $rewindPosition = $readerSource.IndexOf('    pub fn return_unused_bytes(')
    if ($rewindPosition -lt 0) { throw 'Missing reader rewind mutation anchor' }
    $rewindStart = $readerSource.LastIndexOf('    #[inline(always)]', $rewindPosition)
    $rewindEnd = $readerSource.IndexOf('    #[inline(always)]', $rewindPosition)
    if ($rewindStart -lt 0 -or $rewindEnd -lt $rewindPosition) { throw 'Missing reader rewind method bounds' }
    $rewindMethod = $readerSource.Substring($rewindStart, $rewindEnd - $rewindStart)
    $noopRewind = @'
    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).rewind_ready(),
        ensures *final(self) == *old(self),
    ))]
    pub fn return_unused_bytes(&mut self) {
    }

'@
    $cases = @(
        @{
            Name = 'equivalent-reader-rewind-displacement'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = 'let backwards = 0usize.wrapping_sub(len as usize);'
            To = 'let backwards = 0usize.wrapping_sub(usize::from(len));'
        },
        @{
            Name = 'equivalent-reader-read-minimum'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = 'let count = Ord::min(out.len(), self.bytes_remaining());'
            To = 'let count = Ord::min(self.bytes_remaining(), out.len());'
        },
        @{
            Name = 'wrong-reader-rewind-direction'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = 'let backwards = 0usize.wrapping_sub(len as usize);'
            To = 'let backwards = len as usize;'
            Diagnostic = 'precondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'missing-reader-retained-initialization'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = 'self.origin@, self.consumed() + self.remaining()))'
            To = 'self.start@, self.remaining()))'
            Diagnostic = 'precondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'missing-reader-rewind-correspondence'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = '        requires old(self).rewind_ready(),'
            To = '        requires old(self).valid(), old(self).count() as nat / 8 <= old(self).consumed(),'
            Diagnostic = 'assertion failed'; Location = 'owned.rs'
        },
        @{
            Name = 'relaxed-reader-rewind-prime-budget'; Outcome = 'semantic-rejection'
            File = 'proofs\reader_state.rs'
            From = 'requires count <= 64, advanced <= original.len(), prefix.len() < 8,'
            To = 'requires count <= 64, advanced <= original.len(), prefix.len() <= 32,'
            Diagnostic = 'precondition not satisfied'; Location = 'reader_state.rs'
        },
        @{
            Name = 'wrong-reader-sync-length'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = '        sync_buffer::drain_sync_buffer(&mut self.bit_buffer, &mut self.bits_used)'
            To = '        let (bytes, count) = sync_buffer::drain_sync_buffer(&mut self.bit_buffer, &mut self.bits_used); (bytes, count + 1)'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'missing-reader-output-copy'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = '        out[..count].copy_from_slice(&self.as_slice()[..count]);'
            To = ''
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'paired-noop-reader-rewind'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $rewindMethod; To = $noopRewind
            Diagnostic = 'precondition not satisfied'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($ReaderParsers) {
    function Get-ReaderParserMethod([string]$Name) {
        $position = $readerSource.IndexOf("    pub(crate) fn $Name(")
        if ($position -lt 0) { throw "Missing reader parser: $Name" }
        $start = $readerSource.LastIndexOf('    #[inline]', $position)
        $end = $readerSource.IndexOf('    #[inline', $position)
        if ($start -lt 0 -or $end -lt $position) { throw "Missing reader parser bounds: $Name" }
        return $readerSource.Substring($start, $end - $start)
    }
    $blockMethod = Get-ReaderParserMethod 'read_block_header'
    $storedMethod = Get-ReaderParserMethod 'read_stored_length'
    $identifierMethod = Get-ReaderParserMethod 'read_zlib_identifier'
    $lengthMethod = Get-ReaderParserMethod 'read_gzip_length'
    $noopStored = @'
    #[inline]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).cache_valid(),
        ensures *final(self) == *old(self), result == stored_start::StoredOutcome::NeedInput,
    ))]
    pub(crate) fn read_stored_length(&mut self) -> stored_start::StoredOutcome {
        stored_start::StoredOutcome::NeedInput
    }

'@
    $noopIdentifier = @'
    #[inline]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).cache_valid(),
        ensures *final(self) == *old(self), *final(identifier) == *old(identifier), !result,
    ))]
    pub(crate) fn read_zlib_identifier(&mut self, identifier: &mut u32) -> bool {
        false
    }

'@
    $cases = @(
        @{
            Name = 'equivalent-reader-block-return'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $blockMethod; To = $blockMethod.Replace("        outcome`n", "        return outcome;`n")
        },
        @{
            Name = 'equivalent-reader-length-validation'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $lengthMethod; To = $lengthMethod.Replace("            validate,`n", "            validate != false,`n")
        },
        @{
            Name = 'skipped-reader-block-cursor'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $blockMethod; To = $blockMethod.Replace('self.advance(consumed);', 'self.advance(0);')
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'skipped-reader-stored-cursor'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $storedMethod; To = $storedMethod.Replace('self.advance(consumed);', 'self.advance(0);')
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-reader-stored-outcome'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $storedMethod; To = $storedMethod.Replace("        outcome`n", "        stored_start::StoredOutcome::NeedInput`n")
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-reader-identifier-value'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $identifierMethod; To = $identifierMethod.Replace("        complete`n", "        *identifier = 0;`n        complete`n")
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'ignored-reader-length-validation'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $lengthMethod; To = $lengthMethod.Replace("            validate,`n", "            false,`n")
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'paired-noop-reader-stored'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $storedMethod; To = $noopStored
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'paired-noop-reader-identifier'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $identifierMethod; To = $noopIdentifier
            Diagnostic = 'precondition not satisfied'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($ReaderChunks) {
    $chunkSource = [IO.File]::ReadAllText((Join-Path $AcceptanceDirectory 'source\verus\experiments\window_owner_cases.rs')).Replace("`r`n", "`n")
    function Get-ChunkClient([string]$Name) {
        $start = $chunkSource.IndexOf("fn $Name(")
        if ($start -lt 0) { throw "Missing chunk client: $Name" }
        $end = $chunkSource.IndexOf("`nfn ", $start)
        if ($end -lt $start) { throw "Missing chunk client boundary: $Name" }
        return $chunkSource.Substring($start, $end - $start)
    }
    $identifierClient = Get-ChunkClient 'read_chunked_window_identifier'
    $lengthClient = Get-ChunkClient 'read_chunked_window_length'
    $exactConsumption = @'
            old(self).remaining() - final(self).remaining()
                == if old(self).remaining() < bit_specs::needed_bytes(old(self).count(), 32) {
                    old(self).remaining()
                } else { bit_specs::needed_bytes(old(self).count(), 32) },
'@
    $exactConsumption = $exactConsumption.Replace("`r`n", "`n")
    $cases = @(
        @{
            Name = 'equivalent-identifier-chunk-minimum'; Outcome = 'verified'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $identifierClient
            To = $identifierClient.Replace('core::cmp::min(chunks[index], len - position)', 'core::cmp::min(len - position, chunks[index])')
        },
        @{
            Name = 'equivalent-length-chunk-minimum'; Outcome = 'verified'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $lengthClient
            To = $lengthClient.Replace('core::cmp::min(chunks[index], len - position)', 'core::cmp::min(len - position, chunks[index])')
        },
        @{
            Name = 'wrong-identifier-chunk-offset'; Outcome = 'semantic-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $identifierClient; To = $identifierClient.Replace('Ghost(position as nat)', 'Ghost(0)')
            Diagnostic = 'precondition not satisfied'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'reset-length-chunk-cache'; Outcome = 'semantic-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $lengthClient
            To = $lengthClient.Replace('        let next = ptr.wrapping_add(position);', "        reader.init_bits();`n        let next = ptr.wrapping_add(position);")
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'missing-length-consumption-contract'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $lengthMethod; To = $lengthMethod.Replace($exactConsumption, '')
            Diagnostic = 'precondition not satisfied'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'zero-identifier-chunk-budget'; Outcome = 'semantic-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $identifierClient
            To = $identifierClient.Replace('#[trigger] chunks@[i] > 0,', '#[trigger] chunks@[i] >= 0,')
            Diagnostic = 'invariant not satisfied at end of loop body'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'wrong-length-consumption-limit'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $lengthMethod
            To = $lengthMethod.Replace('old(self).remaining() - final(self).remaining() <= 4,', 'old(self).remaining() - final(self).remaining() <= 3,')
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        }
    )
}
if ($ReaderPayload) {
    $literalMethod = Get-ReaderParserMethod 'read_payload_literal'
    $distanceMethod = Get-ReaderParserMethod 'read_payload_distance'
    $lengthExtraMethod = Get-ReaderParserMethod 'read_payload_length_extra'
    $distanceExtraMethod = Get-ReaderParserMethod 'read_payload_distance_extra'
    $needBitsPosition = $readerSource.IndexOf('    pub fn need_bits(')
    if ($needBitsPosition -lt 0) { throw 'Missing need_bits mutation anchor' }
    $needBitsStart = $readerSource.LastIndexOf('    #[inline(always)]', $needBitsPosition)
    $needBitsEnd = $readerSource.IndexOf('    #[inline', $needBitsPosition)
    if ($needBitsStart -lt 0 -or $needBitsEnd -lt $needBitsPosition) { throw 'Missing need_bits method bounds' }
    $needBitsMethod = $readerSource.Substring($needBitsStart, $needBitsEnd - $needBitsStart)
    $noopLengthExtra = @'
    #[inline]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).cache_valid(), width <= 15, *old(length) <= 65535, *old(back) <= 15,
        ensures *final(self) == *old(self), *final(length) == *old(length),
            *final(back) == *old(back), *final(was) == *old(was), result == Err(ReturnCode::Ok),
    ))]
    pub(crate) fn read_payload_length_extra(
        &mut self, width: usize, length: &mut usize, back: &mut usize, was: &mut usize,
    ) -> Result<(), ReturnCode> {
        Err(ReturnCode::Ok)
    }

'@
    $cases = @(
        @{
            Name = 'equivalent-reader-literal-return'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $literalMethod
            To = $literalMethod.Replace('        mode.ok_or(ReturnCode::Ok)', '        return mode.ok_or(ReturnCode::Ok);')
        },
        @{
            Name = 'equivalent-reader-distance-return'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $distanceMethod
            To = $distanceMethod.Replace('        mode.ok_or(ReturnCode::Ok)', '        return mode.ok_or(ReturnCode::Ok);')
        },
        @{
            Name = 'wrong-reader-need-bits-status'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $needBitsMethod
            To = $needBitsMethod.Replace('            Err(ReturnCode::Ok)', '            Err(ReturnCode::BufError)')
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'skipped-reader-literal-cursor'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $literalMethod; To = $literalMethod.Replace('self.advance(consumed);', 'self.advance(0);')
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'skipped-reader-distance-cursor'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $distanceMethod; To = $distanceMethod.Replace('self.advance(consumed);', 'self.advance(0);')
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'skipped-reader-length-extra-cursor'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $lengthExtraMethod; To = $lengthExtraMethod.Replace('self.advance(consumed);', 'self.advance(0);')
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'skipped-reader-distance-extra-cursor'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $distanceExtraMethod; To = $distanceExtraMethod.Replace('self.advance(consumed);', 'self.advance(0);')
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'ignored-reader-distance-strictness'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $distanceExtraMethod
            To = $distanceExtraMethod.Replace("            strict,`n", "            false,`n")
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'paired-noop-reader-length-extra'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $lengthExtraMethod; To = $noopLengthExtra
            Diagnostic = 'precondition not satisfied'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($ReaderHeader) {
    $headerMethod = Get-ReaderParserMethod 'start_zlib_header'
    $budgetPosition = $readerSource.IndexOf('    pub fn bytes_remaining_including_buffer(')
    if ($budgetPosition -lt 0) { throw 'Missing buffered-byte mutation anchor' }
    $budgetStart = $readerSource.LastIndexOf('    #[inline(always)]', $budgetPosition)
    $budgetEnd = $readerSource.IndexOf('    #[inline', $budgetPosition)
    if ($budgetStart -lt 0 -or $budgetEnd -lt $budgetPosition) { throw 'Missing buffered-byte method bounds' }
    $budgetMethod = $readerSource.Substring($budgetStart, $budgetEnd - $budgetStart)
    $cases = @(
        @{
            Name = 'equivalent-reader-header-return'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $headerMethod; To = $headerMethod.Replace('        result', '        return result;')
        },
        @{
            Name = 'equivalent-reader-buffered-byte-division'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $budgetMethod; To = $budgetMethod.Replace('+ (count >> 3)', '+ (count / 8)')
        },
        @{
            Name = 'wrong-reader-buffered-byte-budget'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $budgetMethod; To = $budgetMethod.Replace('+ (count >> 3)', '+ (count >> 3) + 1')
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-reader-header-allowed'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $headerMethod
            To = $headerMethod.Replace("            configuration,`n", "            (false, configuration.1),`n")
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-reader-header-checksum'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $headerMethod
            To = $headerMethod.Replace("            configuration,`n", "            (configuration.0, configuration.1.wrapping_add(1)),`n")
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'missing-reader-header-limit-contract'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $headerMethod
            To = $headerMethod.Replace('&& *final(limit) == (1usize << length)', '&& *final(limit) <= (1usize << length)')
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($ReaderTables) {
    $tablesMethod = Get-ReaderParserMethod 'read_header_and_tables'
    $symbolReady = @'
            result == header_tables::HeaderResult::Tables(header_tables::InstallOutcome::Complete) ==>
                crate::payload_symbol_specs::ready(final(literals)@, final(len_table).bits, true)
                    && crate::payload_symbol_specs::ready(final(distances)@, final(dist_table).bits, false),
'@
    $symbolReady = $symbolReady.Replace("`r`n", "`n")
    $cases = @(
        @{
            Name = 'equivalent-reader-tables-return'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $tablesMethod; To = $tablesMethod.Replace('        outcome', '        return outcome;')
        },
        @{
            Name = 'equivalent-reader-tables-clamp'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $tablesMethod
            To = $tablesMethod.Replace('self.advance(consumed);', 'self.advance(core::cmp::min(consumed, input.len()));')
        },
        @{
            Name = 'skipped-reader-tables-cursor'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $tablesMethod; To = $tablesMethod.Replace('self.advance(consumed);', 'self.advance(0);')
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'overwritten-reader-literal-frame'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $tablesMethod
            To = $tablesMethod.Replace('        outcome', "        literals[0].val = 0;`n        outcome")
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-reader-tables-outcome'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $tablesMethod
            To = $tablesMethod.Replace('        outcome', '        header_tables::HeaderResult::Reading(crate::header_state::HeaderAction::NeedInput)')
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'missing-reader-table-symbol-readiness'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\bitreader\owned.rs'
            From = $tablesMethod; To = $tablesMethod.Replace($symbolReady, '')
            Diagnostic = 'precondition not satisfied'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($ResetKeep) {
    $resetSource = [IO.File]::ReadAllText(
        (Join-Path $AcceptanceDirectory 'source\zlib-rs\src\inflate\reset_state.rs')).Replace("`r`n", "`n")
    $keepPosition = $resetSource.IndexOf('pub(crate) fn keep<')
    if ($keepPosition -lt 0) { throw 'Missing reset-keep mutation anchor' }
    $keepStart = $resetSource.LastIndexOf('#[inline]', $keepPosition)
    $keepEnd = $resetSource.IndexOf('#[inline]', $keepPosition)
    if ($keepStart -lt 0 -or $keepEnd -lt $keepPosition) { throw 'Missing reset-keep method bounds' }
    $keepMethod = $resetSource.Substring($keepStart, $keepEnd - $keepStart)
    $cases = @(
        @{
            Name = 'equivalent-reset-keep-return'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\reset_state.rs'
            From = $keepMethod; To = $keepMethod.Replace('    ReturnCode::Ok', '    return ReturnCode::Ok;')
        },
        @{
            Name = 'equivalent-reset-back-sentinel'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\reset_state.rs'
            From = $keepMethod; To = $keepMethod.Replace('*back = usize::MAX;', '*back = usize::MAX - 0;')
        },
        @{
            Name = 'skipped-reset-totals'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\reset_state.rs'
            From = $keepMethod; To = $keepMethod.Replace('    totals(total_in, total_out, total, message);', '')
            Diagnostic = 'postcondition not satisfied'; Location = 'reset_state.rs'
        },
        @{
            Name = 'skipped-reset-metadata'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\reset_state.rs'
            From = $keepMethod; To = [regex]::Replace($keepMethod, '(?s)    metadata\(\s*wrap,.*?\);', '')
            Diagnostic = 'postcondition not satisfied'; Location = 'reset_state.rs'
        },
        @{
            Name = 'skipped-reset-reader'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\reset_state.rs'
            From = $keepMethod; To = $keepMethod.Replace('    input.reset();', '')
            Diagnostic = 'postcondition not satisfied'; Location = 'reset_state.rs'
        },
        @{
            Name = 'skipped-reset-header-detach'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\reset_state.rs'
            From = $keepMethod; To = $keepMethod.Replace('    *head = None;', '')
            Diagnostic = 'postcondition not satisfied'; Location = 'reset_state.rs'
        },
        @{
            Name = 'wrong-reset-back-sentinel'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\reset_state.rs'
            From = $keepMethod; To = $keepMethod.Replace('*back = usize::MAX;', '*back = 0;')
            Diagnostic = 'postcondition not satisfied'; Location = 'reset_state.rs'
        },
        @{
            Name = 'missing-reset-back-contract'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\reset_state.rs'
            From = $keepMethod; To = $keepMethod.Replace(' *final(back) == usize::MAX,', '')
            Diagnostic = 'precondition not satisfied'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($DictionaryInstall) {
    $historyContract = @'
            && final(window).history() == (old(window).history() + dictionary@)
                .skip(old(window).have_spec() as int + dictionary.len() as int - final(window).have_spec())
'@
    $historyContract = $historyContract.Replace("`r`n", "`n")
    $cases = @(
        @{
            Name = 'equivalent-dictionary-wrapper-check'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\dictionary.rs'
            From = '    if wrap != 0 && !matches!(mode, Mode::Dict) {'
            To = '    if wrap > 0 && !matches!(mode, Mode::Dict) {'
        },
        @{
            Name = 'equivalent-dictionary-flag'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\dictionary.rs'
            From = '    *flags |= 2;'; To = '    *flags = *flags | 2;'
        },
        @{
            Name = 'skipped-dictionary-phase-check'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\dictionary.rs'
            From = '    if wrap != 0 && !matches!(mode, Mode::Dict) {'
            To = '    if false {'
            Diagnostic = 'postcondition not satisfied'; Location = 'dictionary.rs'
        },
        @{
            Name = 'skipped-dictionary-identifier-check'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\dictionary.rs'
            From = '    if matches!(mode, Mode::Dict) && identifier != expected {'
            To = '    if false {'
            Diagnostic = 'postcondition not satisfied'; Location = 'dictionary.rs'
        },
        @{
            Name = 'skipped-dictionary-history-copy'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\dictionary.rs'
            From = '    window.append_without_checksum(dictionary);'; To = ''
            Diagnostic = 'postcondition not satisfied'; Location = 'dictionary.rs'
        },
        @{
            Name = 'wrong-dictionary-installed-flag'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\dictionary.rs'
            From = '    *flags |= 2;'; To = '    *flags |= 1;'
            Diagnostic = 'postcondition not satisfied'; Location = 'dictionary.rs'
        },
        @{
            Name = 'changed-rejected-dictionary-flags'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\dictionary.rs'
            From = '        return ReturnCode::DataError;'
            To = "        *flags |= 2;`n        return ReturnCode::DataError;"
            Diagnostic = 'postcondition not satisfied'; Location = 'dictionary.rs'
        },
        @{
            Name = 'missing-installed-dictionary-history'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\dictionary.rs'
            From = $historyContract; To = ''
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($BackConfig) {
    $configSource = [IO.File]::ReadAllText(
        (Join-Path $AcceptanceDirectory 'source\zlib-rs\src\inflate\reset_config.rs')).Replace("`r`n", "`n")
    $backPosition = $configSource.IndexOf('pub(crate) fn back_window_size')
    if ($backPosition -lt 0) { throw 'Missing back-config mutation anchor' }
    $backMethod = $configSource.Substring($backPosition)
    $cases = @(
        @{
            Name = 'equivalent-back-width-check'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\reset_config.rs'
            From = $backMethod; To = $backMethod.Replace('!(8..=15).contains(&bits)', 'bits < 8 || bits > 15')
        },
        @{
            Name = 'equivalent-back-window-size'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\reset_config.rs'
            From = $backMethod; To = $backMethod.Replace('Some((1u32 << shift) as usize)', 'Some((1u32 << shift) as usize + 0)')
        },
        @{
            Name = 'narrowed-back-width-check'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\reset_config.rs'
            From = $backMethod; To = $backMethod.Replace('!(8..=15).contains(&bits)', '!(8..=14).contains(&bits)')
            Diagnostic = 'postcondition not satisfied'; Location = 'reset_config.rs'
        },
        @{
            Name = 'accepted-invalid-back-width'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\reset_config.rs'
            From = $backMethod; To = $backMethod.Replace('return None;', 'return Some(256);')
            Diagnostic = 'postcondition not satisfied'; Location = 'reset_config.rs'
        },
        @{
            Name = 'wrong-back-window-size'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\reset_config.rs'
            From = $backMethod; To = $backMethod.Replace('Some((1u32 << shift) as usize)', 'Some((1u32 << shift) as usize + 1)')
            Diagnostic = 'postcondition not satisfied'; Location = 'reset_config.rs'
        },
        @{
            Name = 'rejected-valid-back-width'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\reset_config.rs'
            From = $backMethod; To = $backMethod.Replace('Some((1u32 << shift) as usize)', 'None')
            Diagnostic = 'postcondition not satisfied'; Location = 'reset_config.rs'
        },
        @{
            Name = 'premature-back-window-shift'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\reset_config.rs'
            From = $backMethod
            To = $backMethod.Replace('    if !(8..=15).contains(&bits) {',
                "    let _premature = 1u32 << (bits as u32);`n    if !(8..=15).contains(&bits) {")
            Diagnostic = 'possible bit shift underflow/overflow'; Location = 'reset_config.rs'
        }
    )
}
if ($ReaderSchedules) {
    $scheduleSource = [IO.File]::ReadAllText(
        (Join-Path $AcceptanceDirectory 'source\verus\experiments\window_owner_cases.rs')).Replace("`r`n", "`n")
    $identifierStart = $scheduleSource.IndexOf('fn read_chunked_window_identifier')
    $lengthStart = $scheduleSource.IndexOf('fn read_chunked_window_length')
    $lengthEnd = $scheduleSource.IndexOf('fn parse_window_extra_fields')
    if ($identifierStart -lt 0 -or $lengthStart -le $identifierStart -or $lengthEnd -le $lengthStart) {
        throw 'Missing finite-schedule mutation bounds'
    }
    $identifierMethod = $scheduleSource.Substring($identifierStart, $lengthStart - $identifierStart)
    $lengthMethod = $scheduleSource.Substring($lengthStart, $lengthEnd - $lengthStart)
    $cases = @(
        @{
            Name = 'equivalent-schedule-loop-guard'; Outcome = 'verified'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $identifierMethod
            To = $identifierMethod.Replace('while position < len && index < chunks.len()',
                'while index < chunks.len() && position < len')
        },
        @{
            Name = 'equivalent-schedule-budget-clamp'; Outcome = 'verified'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $identifierMethod
            To = $identifierMethod.Replace('core::cmp::min(budget, len - position)',
                'core::cmp::min(len - position, budget)')
        },
        @{
            Name = 'zero-schedule-offered-take'; Outcome = 'semantic-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $identifierMethod
            To = $identifierMethod.Replace('let take = core::cmp::min(budget, len - position);',
                'let take = 0usize;')
            Diagnostic = 'invariant not satisfied at end of loop body'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'wrong-schedule-input-offset'; Outcome = 'semantic-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $identifierMethod
            To = $identifierMethod.Replace('Ghost(position as nat)', 'Ghost(position as nat + 1)')
            Diagnostic = 'precondition not satisfied'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'reset-schedule-buffered-prefix'; Outcome = 'semantic-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $identifierMethod
            To = $identifierMethod.Replace('        let complete = reader.read_zlib_identifier',
                "        reader.init_bits();`n        let complete = reader.read_zlib_identifier")
            Diagnostic = 'invariant not satisfied at end of loop body'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'early-schedule-budget-exhaustion'; Outcome = 'semantic-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $identifierMethod
            To = $identifierMethod.Replace('while position < len && index < chunks.len()',
                'while position < len && index < chunks.len() / 2')
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'wrong-scheduled-length-validation'; Outcome = 'semantic-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $lengthMethod
            To = $lengthMethod.Replace('reader.read_gzip_length(total, validate)',
                'reader.read_gzip_length(total, true)')
            Diagnostic = 'postcondition not satisfied'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($EncoderWindow) {
    $ownerSource = [IO.File]::ReadAllText(
        (Join-Path $AcceptanceDirectory 'source\zlib-rs\src\deflate\window\owned.rs')).Replace("`r`n", "`n")
    $sharedStart = $ownerSource.IndexOf('    pub fn filled(&self)')
    $sharedEnd = $ownerSource.IndexOf('    /// Returns the full initialized window allocation', $sharedStart)
    if ($sharedStart -lt 0 -or $sharedEnd -le $sharedStart) {
        throw 'Missing encoder shared-borrow mutation bounds'
    }
    $shared = $ownerSource.Substring($sharedStart, $sharedEnd - $sharedStart)
    $mutableFrame = @'
            forall|i: int| 0 <= i < old(self).capacity_spec() ==>
                #[trigger] final(self).contents()[i] == MemContents::Init(final(result)@[i]),
'@
    $cases = @(
        @{
            Name = 'equivalent-encoder-capacity'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\window\owned.rs'
            From = 'let len = half * 2;'; To = 'let len = half + half;'
        },
        @{
            Name = 'equivalent-encoder-shared-length'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\window\owned.rs'
            From = $shared; To = $shared.Replace('self.buf.len(),', 'self.buf.len() + 0,')
        },
        @{
            Name = 'wrong-encoder-capacity'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\window\owned.rs'
            From = 'let len = half * 2;'; To = 'let len = half;'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-encoder-pointer'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\window\owned.rs'
            From = "pub fn as_ptr(&self) -> *const u8 {`n        self.buf.as_ptr()"
            To = "pub fn as_ptr(&self) -> *const u8 {`n        self.buf.as_ptr().wrapping_add(1)"
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'short-encoder-shared-borrow'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\window\owned.rs'
            From = $shared; To = $shared.Replace('self.buf.len(),', 'self.buf.len() - 1,')
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'uninitialized-encoder-mutable-borrow'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\window\owned.rs'
            From = 'requires old(self).valid(), old(self).storage_initialized(),'
            To = 'requires old(self).valid(),'
            Diagnostic = 'precondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'missing-encoder-mutable-frame'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\window\owned.rs'
            From = $mutableFrame; To = ''
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'overlapping-encoder-mutable-borrows'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = '            let bytes = window.filled_mut();'
            To = "            let bytes = window.filled_mut();`n            let other = window.filled_mut();`n            assert!(bytes.len() == other.len());"
            Diagnostic = 'cannot borrow'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($EncoderSlide) {
    $slideCall = @'
            window_slide::shift(
                bytes,
                wsize,
                match_start,
                prev_length,
                start,
                block_start,
                insert,
            );
'@
    $slideFrame = @'
            final(self).values().take(wsize as int)
                == old(self).values().subrange(wsize as int, 2 * wsize as int),
            final(self).values().skip(wsize as int) == old(self).values().skip(wsize as int),
'@
    $cases = @(
        @{
            Name = 'equivalent-encoder-slide-size'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\window\owned.rs'
            From = $slideCall; To = $slideCall.Replace('                wsize,', '                wsize + 0,')
        },
        @{
            Name = 'equivalent-encoder-slide-reborrow'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\window\owned.rs'
            From = $slideCall; To = $slideCall.Replace('                start,', '                &mut *start,')
        },
        @{
            Name = 'wrong-encoder-slide-size'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\window\owned.rs'
            From = $slideCall; To = $slideCall.Replace('                wsize,', '                wsize - 1,')
            Diagnostic = 'precondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'swapped-encoder-slide-metadata'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\window\owned.rs'
            From = $slideCall
            To = $slideCall.Replace('                match_start,', '                __swap__,').
                Replace('                prev_length,', '                match_start,').
                Replace('                __swap__,', '                prev_length,')
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'skipped-encoder-slide'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\window\owned.rs'
            From = $slideCall; To = ''
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'missing-encoder-slide-frame'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\window\owned.rs'
            From = $slideFrame; To = ''
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($SymbolOwner) {
    $initialContents = @'
            forall|i: int| 0 <= i < final(self).capacity_spec() ==>
                #[trigger] final(self).contents()[i] == MemContents::Init(0u8),
'@
    $borrowAnchor = @'
        assert!(buffer.is_empty() && buffer.as_bytes().is_empty());
        buffer.initialize_block(&mut literal[..], &mut distance[..], &mut codes[..], &mut optimal, &mut fixed);
'@
    $borrowReplacement = @'
        let shared = buffer.as_bytes();
        buffer.initialize_block(&mut literal[..], &mut distance[..], &mut codes[..], &mut optimal, &mut fixed);
        assert!(shared.is_empty());
'@
    $cases = @(
        @{
            Name = 'equivalent-symbol-capacity'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = 'WeakSliceMut::from_raw_parts_mut(ptr, lit_bufsize * 3)'
            To = 'WeakSliceMut::from_raw_parts_mut(ptr, 3 * lit_bufsize)'
        },
        @{
            Name = 'equivalent-symbol-prefix'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = '                self.filled,'; To = '                self.filled + 0,'
        },
        @{
            Name = 'uninitialized-symbol-tail-borrow'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = '                self.filled,'; To = '                self.buf.len(),'
            Diagnostic = 'precondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-symbol-initial-byte'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = 'fill_region(bytes, MaybeUninit::new(0));'
            To = 'fill_region(bytes, MaybeUninit::new(1));'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'skipped-symbol-tree-initialization'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = '        tree_tally::initialize(literal, distance, bit_lengths);'; To = ''
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-symbol-fixed-cost'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = '        *fixed = 0;'; To = '        *fixed = 1;'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'missing-symbol-initial-content-frame'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = $initialContents; To = ''
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'symbol-initialize-with-live-view'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $borrowAnchor; To = $borrowReplacement
            Diagnostic = 'cannot borrow'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($SymbolWrites) {
    $writeExtent = @'
            slice_mut(
                self.buf.as_mut_ptr(),
                self.buf.len(),
'@
    $literalCall = '            let flush = buffer.tally_lit(tree, input[index]);'
    $borrowReplacement = @'
            let shared = buffer.as_bytes();
            let flush = buffer.tally_lit(tree, input[index]);
            assert!(shared.len() == 3 * index);
'@
    $cases = @(
        @{
            Name = 'equivalent-symbol-write-extent'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = $writeExtent; To = $writeExtent.Replace('self.buf.len(),', 'self.buf.len() + 0,')
        },
        @{
            Name = 'equivalent-symbol-clear-block'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = '        self.clear();'; To = '        { self.clear(); }'
        },
        @{
            Name = 'wrong-symbol-literal-byte'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = 'symbol_tally::literal(bytes, &mut self.filled, tree, byte)'
            To = 'symbol_tally::literal(bytes, &mut self.filled, tree, 0)'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'short-symbol-write-extent'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = $writeExtent; To = $writeExtent.Replace('self.buf.len(),', 'self.buf.len() - 3,')
            Diagnostic = 'precondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-symbol-clear-byte'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = 'fill_region(bytes, MaybeUninit::new(0));'
            To = 'fill_region(bytes, MaybeUninit::new(1));'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'missing-symbol-record-append'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = '            final(self).records() == old(self).records().push((0u16, byte)),'
            To = ''
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'symbol-tally-with-live-view'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $literalCall; To = $borrowReplacement
            Diagnostic = 'cannot borrow'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($SymbolMatches) {
    $matchHistogram = @'
            storage::distance_histogram(old(distance)@, old(self).records())
                ==> storage::distance_histogram(final(distance)@, final(self).records()),
'@
    $matchCall = '        let flush = buffer.tally_match(literal_tree, distance_tree, &mut matches, 32768, dist, len);'
    $borrowReplacement = @'
        let shared = buffer.as_bytes();
        let flush = buffer.tally_match(literal_tree, distance_tree, &mut matches, 32768, dist, len);
        assert!(shared.is_empty());
'@
    $cases = @(
        @{
            Name = 'equivalent-owned-match-distance'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = '            (dist, len),'; To = '            (dist + 0, len),'
        },
        @{
            Name = 'equivalent-owned-match-counter'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = '            matches,'; To = '            &mut *matches,'
        },
        @{
            Name = 'wrong-owned-match-length'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = '            (dist, len),'; To = '            (dist, 0),'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'discarded-owned-match-counter'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = '            matches,'; To = '            &mut 0u8,'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'missing-owned-match-histogram'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = $matchHistogram; To = ''
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'symbol-match-with-live-view'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $matchCall; To = $borrowReplacement
            Diagnostic = 'cannot borrow'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($SymbolClone) {
    $cases = @(
        @{
            Name = 'equivalent-symbol-clone-capacity'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = 'WeakSliceMut::from_raw_parts_mut(ptr, self.buf.len())'
            To = 'WeakSliceMut::from_raw_parts_mut(ptr, self.buf.len() + 0)'
        },
        @{
            Name = 'equivalent-symbol-clone-prefix'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = '            filled: self.filled,'; To = '            filled: self.filled + 0,'
        },
        @{
            Name = 'skipped-symbol-clone-copy'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = '            destination.copy_from_slice(source);'
            To = '            let _ = (source, destination);'
            Diagnostic = 'assertion failed'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-symbol-clone-prefix'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = '            filled: self.filled,'; To = '            filled: 0,'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'missing-symbol-clone-content-frame'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = '            result.contents() == self.contents(), result.bytes() == self.bytes(),'
            To = '            result.bytes() == self.bytes(),'
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'overlapping-symbol-clone'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = '        let mut copy = unsafe { buffer.clone_to(copy_ptr, Tracked(&mut copy_permission)) };'
            To = '        let mut copy = unsafe { buffer.clone_to(ptr, Tracked(&mut permission)) };'
            Diagnostic = 'cannot borrow'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($OwnedHuffman) {
    $call = 'huff_token::batch(window, bytes, &mut self.filled, tree, lookahead, start)'
    $prefixContract = @'
            forall|input: Seq<u8>, origin: nat, position: nat|
                #[trigger] tokens::prefix(input, origin, old(self).records(), position)
                    && window_model::window_input(input, window@, *old(start) as nat, position, *old(lookahead) as nat) ==>
                    tokens::prefix(input, origin, final(self).records(), (position + *final(start) - *old(start)) as nat)
                    && window_model::window_input(input, window@, *final(start) as nat,
                        (position + *final(start) - *old(start)) as nat, *final(lookahead) as nat),
'@
    $clientCall = '        let flush = buffer.huff_batch(source, tree, &mut remaining, &mut start);'
    $borrowReplacement = @'
        let shared = buffer.as_bytes();
        let flush = buffer.huff_batch(source, tree, &mut remaining, &mut start);
        assert!(shared.is_empty());
'@
    $cases = @(
        @{
            Name = 'equivalent-owned-huff-tree'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = $call; To = $call.Replace(', tree,', ', &mut *tree,')
        },
        @{
            Name = 'equivalent-owned-huff-start'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = $call; To = $call.Replace(', start)', ', &mut *start)')
        },
        @{
            Name = 'empty-owned-huff-source'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = $call; To = $call.Replace('(window,', '(&window[..0],')
            Diagnostic = 'precondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'swapped-owned-huff-cursors'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = $call; To = $call.Replace('lookahead, start)', 'start, lookahead)')
            Diagnostic = 'precondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'missing-owned-huff-input-prefix'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = $prefixContract; To = ''
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'owned-huff-with-live-view'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $clientCall; To = $borrowReplacement
            Diagnostic = 'cannot borrow'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($OwnedRle) {
    $call = @'
            flush = rle_token::batch(
                window,
                window_size,
                history_size,
'@
    $prefixContract = @'
            forall|input: Seq<u8>, origin: nat, position: nat|
                #[trigger] tokens::prefix(input, origin, old(self).records(), position)
                    && window_model::window_input(input, window@, *old(start) as nat, position, *old(lookahead) as nat)
                    && (*old(start) == 0 || position > 0) ==>
                    tokens::prefix(input, origin, final(self).records(), (position + *final(start) - *old(start)) as nat)
                    && window_model::window_input(input, window@, *final(start) as nat,
                        (position + *final(start) - *old(start)) as nat, *final(lookahead) as nat),
'@
    $clientCall = @'
        let flush = buffer.rle_batch(
            source, 512, 32768, literal_tree, distance_tree, &mut matches,
            &mut remaining, &mut start, &mut prior);
'@
    $borrowReplacement = @'
        let shared = buffer.as_bytes();
        let flush = buffer.rle_batch(
            source, 512, 32768, literal_tree, distance_tree, &mut matches,
            &mut remaining, &mut start, &mut prior);
        assert!(shared.is_empty());
'@
    $cases = @(
        @{
            Name = 'equivalent-owned-rle-size'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = $call; To = $call.Replace('window_size,', 'window_size + 0,')
        },
        @{
            Name = 'equivalent-owned-rle-prior'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = '                prior,'; To = '                &mut *prior,'
        },
        @{
            Name = 'empty-owned-rle-source'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = $call; To = $call.Replace('                window,', '                &window[..0],')
            Diagnostic = 'precondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'zero-owned-rle-history'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = $call; To = $call.Replace('history_size,', '0,')
            Diagnostic = 'precondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'missing-owned-rle-input-prefix'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = $prefixContract; To = ''
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'owned-rle-with-live-view'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $clientCall; To = $borrowReplacement
            Diagnostic = 'cannot borrow'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($RleCounter) {
    $counterContract = @'
            *final(matches) as int == if *old(matches) as int
                + frequency::frequency_sum(final(distance)@, 30)
                - frequency::frequency_sum(old(distance)@, 30) < 255 {
                *old(matches) as int + frequency::frequency_sum(final(distance)@, 30)
                    - frequency::frequency_sum(old(distance)@, 30)
            } else { 255 },
'@
    $stepReturn = @'
    bflush
}
'@
    $cases = @($cases[0], $cases[1],
        @{
            Name = 'reset-rle-step-counter'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\rle_token.rs'
            From = $stepReturn; To = $stepReturn.Replace('    bflush', "    *matches = 0;`n    bflush")
            Diagnostic = 'postcondition not satisfied'; Location = 'rle_token.rs'
        },
        @{
            Name = 'missing-owned-rle-counter'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = $counterContract; To = ''
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'wrong-rle-initial-counter'; Outcome = 'semantic-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = '    let mut matches = initial_matches;'; To = '    let mut matches = 0u8;'
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        $cases[-1])
}
if ($HashSlide) {
    $cases = @(
        @{
            Name = 'equivalent-hash-slide-increment'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\hash_slide.rs'
            From = '                i += 1;'; To = '                i = i + 1;'
        },
        @{
            Name = 'equivalent-hash-slide-block'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\hash_slide.rs'
            From = '        offset = end;'; To = '        offset += N;'
        },
        @{
            Name = 'zero-hash-slide-values'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\hash_slide.rs'
            From = '                chunk[i] = chunk[i].saturating_sub(wsize);'
            To = '                chunk[i] = 0;'
            Diagnostic = 'invariant not satisfied at end of loop body'; Location = 'hash_slide.rs'
        },
        @{
            Name = 'reversed-hash-slide-subtraction'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\hash_slide.rs'
            From = '                chunk[i] = chunk[i].saturating_sub(wsize);'
            To = '                chunk[i] = chunk[i].saturating_add(wsize);'
            Diagnostic = 'invariant not satisfied at end of loop body'; Location = 'hash_slide.rs'
        },
        @{
            Name = 'skipped-final-hash-element'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\hash_slide.rs'
            From = '            while i < N {'; To = '            while i < N - 1 {'
            Diagnostic = 'invariant not satisfied at end of loop body'; Location = 'hash_slide.rs'
        }
    )
}
if ($HashChain) {
    $shared = @'
            slice_ref(
                self.buf.as_ptr(),
                self.buf.len(),
'@
    $mutable = @'
            slice_mut(
                self.buf.as_mut_ptr(),
'@
    $frame = @'
            forall|i: int| 0 <= i < old(self).capacity_spec() ==>
                #[trigger] final(self).contents()[i] == MemContents::Init(final(result)@[i]),
'@
    $client = @'
        {
            let table = chain.as_mut_slice();
            crate::hash_slide::generic_slide_hash_chain::<32>(table, wsize);
        }
'@
    $cases = @(
        @{
            Name = 'equivalent-hash-chain-capacity'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\hash_chain.rs'
            From = '            buf: unsafe { WeakSliceMut::from_raw_parts_mut(ptr, len) },'
            To = '            buf: unsafe { WeakSliceMut::from_raw_parts_mut(ptr, len + 0) },'
        },
        @{
            Name = 'equivalent-hash-chain-shared-length'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\hash_chain.rs'
            From = $shared; To = $shared.Replace('self.buf.len(),', 'self.buf.len() + 0,')
        },
        @{
            Name = 'short-hash-chain-shared-length'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\hash_chain.rs'
            From = $shared; To = $shared.Replace('self.buf.len(),', 'self.buf.len() - 1,')
            Diagnostic = 'postcondition not satisfied'; Location = 'hash_chain.rs'
        },
        @{
            Name = 'shifted-hash-chain-mutable-pointer'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\hash_chain.rs'
            From = $mutable; To = $mutable.Replace('self.buf.as_mut_ptr(),', 'self.buf.as_mut_ptr().wrapping_add(1),')
            Diagnostic = 'precondition not satisfied'; Location = 'hash_chain.rs'
        },
        @{
            Name = 'missing-hash-chain-mutable-frame'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\hash_chain.rs'
            From = $frame; To = ''
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'hash-chain-with-live-view'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $client
            To = "        let shared = chain.as_slice();`n" + $client + "`n        assert!(shared.len() == capacity);"
            Diagnostic = 'cannot borrow'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($HashHead) {
    $shared = @'
            slice_ref(
                self.ptr as *const u16,
                N,
'@
    $frame = @'
            forall|i: int| 0 <= i < N ==> #[trigger] final(self).contents()[i] == MemContents::Init(0u16),
            forall|i: int| 0 <= i < N ==> #[trigger] final(self).values()[i] == 0,
'@
    $cases = @(
        @{
            Name = 'equivalent-hash-head-increment'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\hash_head.rs'
            From = '                i += 1;'; To = '                i += 1usize;'
        },
        @{
            Name = 'equivalent-hash-head-shared-length'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\hash_head.rs'
            From = $shared; To = $shared.Replace('                N,', '                N + 0,')
        },
        @{
            Name = 'short-hash-head-shared-length'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\hash_head.rs'
            From = $shared; To = $shared.Replace('                N,', '                N - 1,')
            Diagnostic = 'postcondition not satisfied'; Location = 'hash_head.rs'
        },
        @{
            Name = 'wrong-hash-head-clear-value'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\hash_head.rs'
            From = '                table[i] = 0;'; To = '                table[i] = 1;'
            Diagnostic = 'invariant not satisfied at end of loop body'; Location = 'hash_head.rs'
        },
        @{
            Name = 'missing-hash-head-clear-frame'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\hash_head.rs'
            From = $frame; To = ''
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'hash-head-with-live-view'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = '        head.clear();'
            To = "        let shared = head.as_slice();`n        head.clear();`n        assert!(shared.len() == N);"
            Diagnostic = 'cannot borrow'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($HashInsert) {
    $frame = @'
        forall|i: int| 0 <= i < old(prev).capacity_spec() ==> #[trigger] final(prev).values()[i] ==
            if result != position && i == index { result } else { old(prev).values()[i] },
'@
    $client = '    let previous = crate::hash_insert::insert(head, prev, hash, index, position);'
    $cases = @(
        @{
            Name = 'equivalent-hash-insert-condition'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\hash_insert.rs'
            From = '    if previous != position {'; To = '    if position != previous {'
        },
        @{
            Name = 'equivalent-hash-insert-index'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\hash_insert.rs'
            From = '            heads[hash] = position;'; To = '            heads[hash + 0] = position;'
        },
        @{
            Name = 'wrong-hash-insert-link'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\hash_insert.rs'
            From = '            links[index] = previous;'; To = '            links[index] = position;'
            Diagnostic = 'postcondition not satisfied'; Location = 'hash_insert.rs'
        },
        @{
            Name = 'wrong-hash-insert-head'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\hash_insert.rs'
            From = '            heads[hash] = position;'; To = '            heads[hash] = previous;'
            Diagnostic = 'postcondition not satisfied'; Location = 'hash_insert.rs'
        },
        @{
            Name = 'missing-hash-insert-link-frame'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\hash_insert.rs'
            From = $frame; To = ''
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'hash-insert-with-live-view'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $client
            To = "    let shared = prev.as_slice();`n" + $client + "`n    assert!(shared.len() == prev.len());"
            Diagnostic = 'cannot borrow'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($HashValue) {
    $cases = @(
        @{
            Name = 'equivalent-hash-factor'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\hash_value.rs'
            From = '    let mixed = value.wrapping_mul(2654435761);'
            To = '    let mixed = value.wrapping_mul(0x9E3779B1);'
        },
        @{
            Name = 'equivalent-rolling-mask'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\hash_value.rs'
            From = '    mixed & ((1 << 15) - 1)'; To = '    mixed & 32767'
        },
        @{
            Name = 'zero-hash-for-one'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\hash_value.rs'
            From = '    let mixed = value.wrapping_mul(2654435761);'
            To = '    let mixed = if value == 1 { 0 } else { value.wrapping_mul(2654435761) };'
            Diagnostic = 'postcondition not satisfied'; Location = 'hash_value.rs'
        },
        @{
            Name = 'unmasked-rolling-hash'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\hash_value.rs'
            From = '    mixed & ((1 << 15) - 1)'; To = '    mixed'
            Diagnostic = 'postcondition not satisfied'; Location = 'hash_value.rs'
        },
        @{
            Name = 'unmasked-hash-link-index'; Outcome = 'semantic-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = '    let index = position & mask;'; To = '    let index = position;'
            Diagnostic = 'precondition not satisfied'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($HashProducers) {
    $frame = @'
        forall|i: int| 0 <= i < 65536 ==> #[trigger] final(head).values()[i] ==
            if result != position as u16 && i == ((value as int * 2654435761) % 4294967296) / 65536 {
                position as u16
            } else { old(head).values()[i] },
'@
    $cases = @(
        @{
            Name = 'equivalent-standard-producer-value'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\hash_insert.rs'
            From = '    let hash = super::hash_value::standard_index(value) as usize;'
            To = '    let hash = super::hash_value::standard_index(value + 0) as usize;'
        },
        @{
            Name = 'equivalent-rolling-producer-value'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\hash_insert.rs'
            From = '    *history = super::hash_value::rolling_index(*history, value);'
            To = '    *history = super::hash_value::rolling_index(*history, value + 0);'
        },
        @{
            Name = 'unmasked-standard-producer-index'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\hash_insert.rs'
            From = '    insert(head, prev, hash, position & mask, position as u16)'
            To = '    insert(head, prev, hash, position, position as u16)'
            Diagnostic = 'precondition not satisfied'; Location = 'hash_insert.rs'
        },
        @{
            Name = 'reset-rolling-producer-history'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\hash_insert.rs'
            From = '    *history = super::hash_value::rolling_index(*history, value);'
            To = '    *history = super::hash_value::rolling_index(0, value);'
            Diagnostic = 'postcondition not satisfied'; Location = 'hash_insert.rs'
        },
        @{
            Name = 'missing-standard-producer-head-frame'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\hash_insert.rs'
            From = $frame; To = ''
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($HashInput) {
    $wordContract = @'
    ensures result as int ==
        window.values()[position as int] as int
        + 256 * window.values()[position as int + 1] as int
        + 65536 * window.values()[position as int + 2] as int
        + 16777216 * window.values()[position as int + 3] as int,
'@
    $cases = @(
        @{
            Name = 'equivalent-hash-input-index'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\hash_input.rs'
            From = '    let a = bytes[0];'; To = '    let a = bytes[0usize];'
        },
        @{
            Name = 'equivalent-rolling-input-offset'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\hash_input.rs'
            From = '    window.filled()[position + STD_MIN_MATCH - 1] as u32'
            To = '    window.filled()[position + (STD_MIN_MATCH - 1)] as u32'
        },
        @{
            Name = 'wrong-hash-input-word'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\hash_input.rs'
            From = "    word`n}"; To = "    if word == 0 { 1 } else { word }`n}"
            Diagnostic = 'postcondition not satisfied'; Location = 'hash_input.rs'
        },
        @{
            Name = 'wrong-rolling-input-byte'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\hash_input.rs'
            From = '    window.filled()[position + STD_MIN_MATCH - 1] as u32'
            To = '    window.filled()[position + STD_MIN_MATCH - 2] as u32'
            Diagnostic = 'postcondition not satisfied'; Location = 'hash_input.rs'
        },
        @{
            Name = 'missing-hash-input-word-contract'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\hash_input.rs'
            From = $wordContract; To = ''
            Diagnostic = 'precondition not satisfied'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($HashBatch) {
    $batchContract = @'
        (final(head).values(), final(prev).values()) == prefix(
            window.values(), position as int, mask,
            old(head).values(), old(prev).values(), result as nat),
'@
    $cases = @(
        @{
            Name = 'equivalent-hash-batch-count'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\hash_batch.rs'
            From = '    let length = core::cmp::min(available, count + 3);'
            To = '    let length = core::cmp::min(available, 3 + count);'
        },
        @{
            Name = 'equivalent-hash-batch-position'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\hash_batch.rs'
            From = '        let current = position + i;'
            To = '        let current = i + position;'
        },
        @{
            Name = 'wrong-hash-batch-word'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\hash_batch.rs'
            From = '        let value = super::hash_input::standard_value(window, current);'
            To = "        let value = super::hash_input::standard_value(window, current);`n        let value = if value == 0 { 1 } else { value };"
            Diagnostic = 'assertion failed'; Location = 'hash_batch.rs'
        },
        @{
            Name = 'wrong-hash-batch-count'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\hash_batch.rs'
            From = "    total`n}"; To = "    if total == 0 { 1 } else { total }`n}"
            Diagnostic = 'postcondition not satisfied'; Location = 'hash_batch.rs'
        },
        @{
            Name = 'missing-hash-batch-table-contract'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\hash_batch.rs'
            From = $batchContract; To = ''
            Diagnostic = 'postcondition not satisfied'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($HashBatchesFinal) { $standardBatchCases = $cases }
if ($HashRollingBatch) {
    $rollingBatchContract = @'
        (final(head).values(), final(prev).values(), *final(history)) == prefix(
            window.values(), position as int, mask,
            old(head).values(), old(prev).values(), *old(history), count as nat),
'@
    $rollingCall = '        super::hash_insert::insert_rolling(head, prev, history, current, mask, value);'
    $cases = @(
        @{
            Name = 'equivalent-rolling-batch-position'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\hash_roll_batch.rs'
            From = '        let current = position + i;'; To = '        let current = i + position;'
        },
        @{
            Name = 'equivalent-rolling-batch-byte'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\hash_roll_batch.rs'
            From = '        let value = input[i] as u32;'; To = '        let value = (input[i]) as u32;'
        },
        @{
            Name = 'wrong-rolling-batch-history'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\hash_roll_batch.rs'
            From = $rollingCall
            To = "        if i == 0 && *history == 1 && value == 0 { *history = 0; }`n$rollingCall"
            Diagnostic = 'assertion failed'; Location = 'hash_roll_batch.rs'
        },
        @{
            Name = 'wrong-rolling-batch-byte'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\hash_roll_batch.rs'
            From = '        let value = input[i] as u32;'
            To = '        let value = if input[i] == 0 { 1 } else { input[i] as u32 };'
            Diagnostic = 'assertion failed'; Location = 'hash_roll_batch.rs'
        },
        @{
            Name = 'missing-rolling-batch-table-contract'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\hash_roll_batch.rs'
            From = $rollingBatchContract; To = ''
            Diagnostic = 'postcondition not satisfied'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($HashBatchesFinal) {
    $cases = @($standardBatchCases | Where-Object name -NE 'equivalent-hash-batch-position') +
        @($cases | Where-Object name -NE 'equivalent-rolling-batch-byte')
}
if ($HashBatchRelease) {
    $liveHead = @'
        let mut head = unsafe {
            crate::hash_head::HashHead::<65536>::from_ptr(
                typed_head as *mut [u16; 65536], Tracked(&mut head_permission))
        };
'@
    $cases = @(
        @{
            Name = 'equivalent-hash-batch-release-capacity'; Outcome = 'verified'
            File = 'verus\experiments\window_owner_cases.rs'
            From = '    let capacity = prev_capacity * 2;'; To = '    let capacity = 2 * prev_capacity;'
        },
        @{
            Name = 'equivalent-hash-batch-release-mask'; Outcome = 'verified'
            File = 'verus\experiments\window_owner_cases.rs'
            From = '    let mask = prev_capacity - 1;'; To = '    let mask = prev_capacity.saturating_sub(1);'
        },
        @{
            Name = 'wrong-hash-batch-release-mask'; Outcome = 'semantic-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = '    let mask = prev_capacity - 1;'; To = '    let mask = prev_capacity;'
            Diagnostic = 'precondition not satisfied'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'wrong-hash-batch-release-size'; Outcome = 'semantic-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = '    deallocate(head_ptr, 131072, alignment, Tracked(head_permission.into_raw()), Tracked(head_dealloc));'
            To = '    deallocate(head_ptr, 65536, alignment, Tracked(head_permission.into_raw()), Tracked(head_dealloc));'
            Diagnostic = 'precondition not satisfied'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'wrong-hash-batch-release-history'; Outcome = 'semantic-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = '        let mut history = initial;'; To = '        let mut history = initial.wrapping_add(1);'
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'hash-batch-reclaim-while-owned'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $liveHead; To = "$liveHead`n        let tracked premature = head_permission.into_raw();"
            Diagnostic = 'cannot move out of'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($HashHistory) {
    $past = '        #[trigger] values[i] == 0 || (values[i] as int) < position'
    $standardHistory = @'
        past(old(head).values(), position as int) && past(old(prev).values(), position as int)
            ==> past(final(head).values(), position as int + result)
                && past(final(prev).values(), position as int + result),
'@
    $rollingHistory = $standardHistory.Replace('+ result)', '+ count)')
    $cases = @(
        @{
            Name = 'equivalent-hash-history-order'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\hash_batch.rs'; From = $past
            To = '        #[trigger] values[i] == 0 || position > (values[i] as int)'
        },
        @{
            Name = 'equivalent-hash-history-bound'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\hash_batch.rs'; From = $past
            To = '        #[trigger] values[i] == 0 || (values[i] as int) + 1 <= position'
        },
        @{
            Name = 'wrong-hash-history-inclusive'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\hash_batch.rs'; From = $past
            To = '        #[trigger] values[i] == 0 || (values[i] as int) <= position'
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'missing-hash-history-zero'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\hash_batch.rs'; From = $past
            To = '        #[trigger] values[i] < position'
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'missing-standard-history-contract'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\hash_batch.rs'; From = $standardHistory; To = ''
            Diagnostic = 'postcondition not satisfied'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'missing-rolling-history-contract'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\hash_roll_batch.rs'; From = $rollingHistory; To = ''
            Diagnostic = 'postcondition not satisfied'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($PersistentWindow) {
    $ownedWindow = @'
    let window = unsafe {
        crate::encoder_window_owned::Window::from_owned_raw_parts(ptr, bits, Tracked(permission))
    };
'@
    $recoverWindow = @'
    let mut recovered = Tracked(None);
    let (ptr, capacity) = state.window.into_owned_raw_parts(&mut recovered);
'@
    $liveRecoverWindow = @'
    let mut recovered = Tracked(None);
    let view = state.window.filled();
    let (ptr, capacity) = state.window.into_owned_raw_parts(&mut recovered);
    assert!(view.len() == capacity);
'@
    $cases = @(
        @{
            Name = 'equivalent-persistent-window-capacity'; Outcome = 'verified'
            File = 'verus\experiments\window_owner_cases.rs'
            From = '    let capacity = half * 2;'; To = '    let capacity = 2 * half;'
        },
        @{
            Name = 'equivalent-persistent-window-index'; Outcome = 'verified'
            File = 'verus\experiments\window_owner_cases.rs'
            From = '        bytes[index] = value;'; To = '        bytes[index + 0] = value;'
        },
        @{
            Name = 'wrong-persistent-window-write'; Outcome = 'semantic-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = '        bytes[index] = value;'; To = '        bytes[index] = value.wrapping_add(1);'
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'wrong-persistent-window-size'; Outcome = 'semantic-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = '    deallocate(ptr, capacity, 1, Tracked(permission.into_raw()), state.release);'
            To = '    deallocate(ptr, capacity / 2, 1, Tracked(permission.into_raw()), state.release);'
            Diagnostic = 'precondition not satisfied'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'false-owned-storage-future'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\weak_slice\parts.rs'
            From = '            Self::Owned(_) => None,'
            To = '            Self::Owned(permission) => Some(permission@),'
            Diagnostic = 'postcondition not satisfied'; Location = 'parts.rs'
        },
        @{
            Name = 'duplicate-owned-window-permission'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $ownedWindow; To = "$ownedWindow`n    let tracked duplicate = permission;"
            Diagnostic = 'use of moved value'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'persistent-window-reclaim-with-live-view'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $recoverWindow; To = $liveRecoverWindow
            Diagnostic = 'cannot move out of'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($PersistentTables) {
    $ownedTable = @'
    let head = unsafe {
        crate::hash_head::HashHead::<65536>::from_ptr(
            typed_head as *mut [u16; 65536], Tracked(StoragePermission::Owned(head_permission)))
    };
'@
    $recoverTable = '    let (prev_ptr, prev_capacity) = state.prev.into_owned_raw_parts(&mut recovered_prev);'
    $ownedBatch = @'
        final(head).owns_storage() == old(head).owns_storage(),
        final(prev).owns_storage() == old(prev).owns_storage(),
'@
    $cases = @(
        @{
            Name = 'equivalent-persistent-table-size'; Outcome = 'verified'
            File = 'verus\experiments\window_owner_cases.rs'
            From = '    deallocate(head_ptr as *mut u8, head_capacity * 2, alignment,'
            To = '    deallocate(head_ptr as *mut u8, 2 * head_capacity, alignment,'
        },
        @{
            Name = 'equivalent-persistent-table-request'; Outcome = 'verified'
            File = 'verus\experiments\window_owner_cases.rs'
            From = '        let count = core::cmp::min(requests[i], input.len() - position - 3);'
            To = '        let count = core::cmp::min(requests[i + 0], input.len() - position - 3);'
        },
        @{
            Name = 'wrong-persistent-head-size'; Outcome = 'semantic-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = '    deallocate(head_ptr as *mut u8, head_capacity * 2, alignment,'
            To = '    deallocate(head_ptr as *mut u8, head_capacity, alignment,'
            Diagnostic = 'precondition not satisfied'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'wrong-persistent-prev-size'; Outcome = 'semantic-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = '    deallocate(prev_ptr as *mut u8, prev_capacity * 2, alignment,'
            To = '    deallocate(prev_ptr as *mut u8, prev_capacity, alignment,'
            Diagnostic = 'precondition not satisfied'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'false-owned-storage-future'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\weak_slice\parts.rs'
            From = '            Self::Owned(_) => None,'
            To = '            Self::Owned(permission) => Some(permission@),'
            Diagnostic = 'postcondition not satisfied'; Location = 'parts.rs'
        },
        @{
            Name = 'wrong-persistent-table-request'; Outcome = 'semantic-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = '        let count = core::cmp::min(requests[i], input.len() - position - 3);'
            To = '        let count = core::cmp::min(requests[i].saturating_sub(1), input.len() - position - 3);'
            Diagnostic = 'invariant not satisfied at end of loop body'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'missing-owned-batch-contract'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\hash_batch.rs'; From = $ownedBatch; To = ''
            Diagnostic = 'postcondition not satisfied'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'duplicate-owned-table-permission'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $ownedTable; To = "$ownedTable`n    let tracked duplicate = head_permission;"
            Diagnostic = 'use of moved value'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'persistent-tables-reclaim-with-live-view'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $recoverTable
            To = "    let view = state.prev.as_slice();`n$recoverTable`n    assert!(view.len() == prev_capacity);"
            Diagnostic = 'cannot move out of'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($PersistentDecoder) {
    $decoderCapacity = @'
        requires 8 <= bits <= 15, size == 1usize << bits;
    let capacity = size + 64;
'@
    $ownedDecoder = @'
    let mut window = unsafe {
        Window::from_raw_parts(ptr, capacity, Tracked(StoragePermission::Owned(permission)))
    };
'@
    $borrowedRecovery = @'
            !self.owned() ==> self.released().is_some()
                && self.released().unwrap() == self.current()@,
'@
    $recoverDecoder = '    let (ptr, capacity) = state.window.into_raw_parts(&mut recovered);'
    $cases = @(
        @{
            Name = 'equivalent-decoder-owned-capacity'; Outcome = 'verified'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $decoderCapacity; To = $decoderCapacity.Replace('size + 64', '64 + size')
        },
        @{
            Name = 'equivalent-storage-recovery'; Outcome = 'verified'
            File = 'zlib-rs\src\weak_slice\parts.rs'
            From = '            Self::Owned(permission) => Some(permission),'
            To = '            Self::Owned(permission) => Option::Some(permission),'
        },
        @{
            Name = 'discard-owned-storage-recovery'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\weak_slice\parts.rs'
            From = '            Self::Owned(permission) => Some(permission),'
            To = '            Self::Owned(permission) => None,'
            Diagnostic = 'postcondition not satisfied'; Location = 'parts.rs'
        },
        @{
            Name = 'missing-borrowed-recovery-frame'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\weak_slice\parts.rs'
            From = $borrowedRecovery; To = ''
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-decoder-history-input'; Outcome = 'semantic-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = '    working.append_without_checksum(input);'
            To = '    working.append_without_checksum(&input[..0]);'
            Diagnostic = 'postcondition not satisfied'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'wrong-owned-decoder-clone'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\inflate\window\owned.rs'
            From = '            destination.copy_from_slice(source);'
            To = '            if len == 0 { destination.copy_from_slice(source); }'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'duplicate-owned-decoder-permission'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $ownedDecoder; To = "$ownedDecoder`n    let tracked duplicate = permission;"
            Diagnostic = 'use of moved value'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'persistent-decoder-reclaim-with-live-view'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $recoverDecoder
            To = "    let view = state.window.as_slice();`n$recoverDecoder`n    assert!(view.len() == capacity);"
            Diagnostic = 'cannot move out of'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($PersistentSymbols) {
    $symbolFree = @'
    deallocate(ptr, capacity, 1, Tracked(permission.into_raw()), state.release);
}

fn persistent_symbols_across_calls(input: &[u8]) -> bool
'@
    $symbolTallyFrame = @'
            final(self).released() == old(self).released(),
            final(self).owns_storage() == old(self).owns_storage(),
            final(self).filled_spec() == old(self).filled_spec() + 3,
            final(self).filled_spec() + 3 <= final(self).capacity_spec(),
            final(self).values() == old(self).values().update(old(self).filled_spec() as int + 2, byte),
'@
    $ownedSymbols = @'
    let mut buffer = unsafe {
        crate::symbol_buffer_owned::SymBuf::from_raw_parts(
            ptr, lit_bufsize, Tracked(StoragePermission::Owned(permission)))
    };
'@
    $recoverSymbols = '    let (ptr, capacity) = state.buffer.into_owned_raw_parts(&mut recovered);'
    $cases = @(
        @{
            Name = 'equivalent-symbol-owned-capacity'; Outcome = 'verified'
            File = 'verus\experiments\window_owner_cases.rs'
            From = '    let mut state = match persistent_symbols_allocate(input.len() + 1) {'
            To = '    let mut state = match persistent_symbols_allocate(1 + input.len()) {'
        },
        @{
            Name = 'equivalent-symbol-owned-index'; Outcome = 'verified'
            File = 'verus\experiments\window_owner_cases.rs'
            From = '        let flush = state.buffer.tally_lit(tree, input[i]);'
            To = '        let flush = state.buffer.tally_lit(tree, input[i + 0]);'
        },
        @{
            Name = 'wrong-symbol-owned-free-extent'; Outcome = 'semantic-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $symbolFree; To = $symbolFree.Replace('ptr, capacity, 1', 'ptr, capacity / 3, 1')
            Diagnostic = 'precondition not satisfied'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'wrong-symbol-owned-literal'; Outcome = 'semantic-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = '        let flush = state.buffer.tally_lit(tree, input[i]);'
            To = '        let flush = state.buffer.tally_lit(tree, input[i].wrapping_add(1));'
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'missing-symbol-tally-ownership'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = $symbolTallyFrame
            To = $symbolTallyFrame.Replace('            final(self).owns_storage() == old(self).owns_storage(),', '')
            Diagnostic = 'invariant not satisfied at end of loop body'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'wrong-symbol-owned-clone'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = '            destination.copy_from_slice(source);'
            To = '            if self.buf.len() == 0 { destination.copy_from_slice(source); }'
            Diagnostic = 'assertion failed'; Location = 'owned.rs'
        },
        @{
            Name = 'duplicate-owned-symbol-permission'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $ownedSymbols; To = "$ownedSymbols`n    let tracked duplicate = permission;"
            Diagnostic = 'use of moved value'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'persistent-symbol-reclaim-with-live-view'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $recoverSymbols
            To = "    let view = state.buffer.as_bytes();`n$recoverSymbols`n    assert!(view.len() == capacity);"
            Diagnostic = 'cannot move out of'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($PendingOwner) {
    $ownedPending = @'
    let buffer = unsafe {
        crate::pending_owned::Pending::from_raw_parts(
            ptr as *mut MaybeUninit<u8>, capacity, Tracked(StoragePermission::Owned(permission)))
    };
'@
    $recoverPending = @'
    let ghost expected = state.buffer.contents();
    let mut recovered = Tracked(None);
    let (ptr, capacity) = state.buffer.into_owned_raw_parts(&mut recovered);
    let tracked mut permission = match recovered.get() {
        Some(permission) => permission,
        None => proof_from_false(),
    };
    assert(permission.view().contents == expected);
    proof { permission.leak_contents(); }
    deallocate(ptr as *mut u8, capacity, 1, Tracked(permission.into_raw()), state.release);
'@
    $cases = @(
        @{
            Name = 'equivalent-pending-read-offset'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = '                ptr.wrapping_add(self.out),'
            To = '                ptr.wrapping_add(self.out + 0),'
        },
        @{
            Name = 'equivalent-pending-schedule-index'; Outcome = 'verified'
            File = 'verus\experiments\window_owner_cases.rs'
            From = '        let consumed = core::cmp::min(drains[i], state.buffer.pending().len());'
            To = '        let consumed = core::cmp::min(drains[i + 0], state.buffer.pending().len());'
        },
        @{
            Name = 'wrong-pending-read-offset'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = '                ptr.wrapping_add(self.out),'; To = '                ptr,'
            Diagnostic = 'precondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-pending-append-input'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = '            pending_storage::extend(storage, self.out, &mut self.pending, buf);'
            To = '            pending_storage::extend(storage, self.out, &mut self.pending, &buf[..0]);'
            Diagnostic = 'assertion failed'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-pending-schedule-drain'; Outcome = 'semantic-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = '        state.buffer.advance(consumed);'; To = '        state.buffer.advance(0);'
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'wrong-pending-owned-clone'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = '            destination.copy_from_slice(source);'
            To = '            if self.buf.len() == 0 { destination.copy_from_slice(source); }'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'missing-pending-release-extent'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = '        ensures self.contents().len() == self.capacity_spec(),'; To = '        ensures'
            Diagnostic = 'precondition not satisfied'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'duplicate-owned-pending-permission'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $ownedPending; To = "$ownedPending`n    let tracked duplicate = permission;"
            Diagnostic = 'use of moved value'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'pending-reclaim-with-live-view'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $recoverPending
            To = $recoverPending.Replace('    let (ptr, capacity) = state.buffer.into_owned_raw_parts(&mut recovered);',
                "    let view = state.buffer.pending();`n    let (ptr, capacity) = state.buffer.into_owned_raw_parts(&mut recovered);`n    assert!(view.len() == capacity);")
            Diagnostic = 'cannot move out of'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($PendingBits) {
    $flushBits = '            bit_flush::flush_pending(storage, self.out, &mut self.pending, word, count);'
    $alignBits = '            bit_flush::align_pending(storage, self.out, &mut self.pending, word, count, used);'
    $fieldCall = '        state.buffer.send_bits(&mut word, &mut count, fields[i].0, fields[i].1);'
    $sendOwnership = @'
            final(self).owns_storage() == old(self).owns_storage(),
            final(self).pending_spec() == old(self).pending_spec()
                + if *old(count) as int + len as int >= 64 { 8int } else { 0int },
'@
    $sendConservation = @'
            bits::input_bits(final(self).bytes()) + bits::buffered_bits(*final(word), *final(count))
                == bits::input_bits(old(self).bytes()) + bits::buffered_bits(*old(word), *old(count))
                    + bits::buffered_bits(value, len),
'@
    $cases = @(
        @{
            Name = 'equivalent-pending-bit-flush-offset'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = $flushBits; To = $flushBits.Replace('self.out,', 'self.out + 0,')
        },
        @{
            Name = 'equivalent-pending-bit-field-index'; Outcome = 'verified'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $fieldCall; To = $fieldCall.Replace('fields[i].0', 'fields[i + 0].0')
        },
        @{
            Name = 'wrong-pending-bit-flush'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = $flushBits; To = "            if *count == 0 {`n$flushBits`n            }"
            Diagnostic = 'assertion failed'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-pending-bit-alignment-used'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = $alignBits; To = "$alignBits`n            *used = 8;"
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'missing-pending-bit-send-ownership'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = $sendOwnership
            To = $sendOwnership.Replace('            final(self).owns_storage() == old(self).owns_storage(),', '')
            Diagnostic = 'invariant not satisfied at end of loop body'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'missing-pending-bit-send-conservation'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = $sendConservation; To = ''
            Diagnostic = 'invariant not satisfied at end of loop body'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'wrong-pending-bit-field-order'; Outcome = 'semantic-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $fieldCall; To = $fieldCall.Replace('fields[i]', 'fields[fields.len() - 1]')
            Diagnostic = 'invariant not satisfied at end of loop body'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'pending-bit-flush-with-live-view'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = '    state.buffer.flush_bits(&mut word, &mut count);'
            To = @'
    let retained = state.buffer.pending();
    state.buffer.flush_bits(&mut word, &mut count);
    assert!(retained.is_empty());
'@
            Diagnostic = 'cannot borrow'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($BitWriterOwner) {
    $writerField = '        state.writer.send_bits(fields[i].0, fields[i].1);'
    $writerAlign = @'
        self.pending.align_bits(
            &mut self.bit_buffer,
            &mut self.bits_valid,
            &mut self.bits_used,
        );
'@
    $releaseCells = @'
            forall|i: int| 0 <= i < self.pending_spec() ==>
                #[trigger] self.contents()[self.out_spec() as int + i] == MemContents::Init(self.bytes()[i]),
'@
    $writerRead = @'
    assert(crate::bit_specs::input_bits(bytes@) == crate::bit_specs::octet_padded(
        prefix + crate::encoder_symbol_specs::field_bits(fields@)));
    persistent_bit_writer_free(state);
'@
    $cases = @(
        @{
            Name = 'equivalent-bit-writer-constructor'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = '            bits_used: 0,'; To = '            bits_used: 0 + 0,'
        },
        @{
            Name = 'equivalent-bit-writer-field-index'; Outcome = 'verified'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $writerField; To = $writerField.Replace('fields[i].0', 'fields[i + 0].0')
        },
        @{
            Name = 'wrong-bit-writer-clean-register'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = '            bit_buffer: 0,'; To = '            bit_buffer: 1,'
            Diagnostic = 'postcondition not satisfied'; Location = 'bit_writer.rs'
        },
        @{
            Name = 'wrong-bit-writer-alignment'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = $writerAlign; To = "        if self.bits_valid == 0 {`n$writerAlign`n        }"
            Diagnostic = 'postcondition not satisfied'; Location = 'bit_writer.rs'
        },
        @{
            Name = 'missing-bit-writer-ownership-frame'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = '            && self.pending.owns_storage() == before.pending.owns_storage()'; To = ''
            Diagnostic = 'invariant not satisfied at end of loop body'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'wrong-bit-writer-field-order'; Outcome = 'semantic-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $writerField; To = $writerField.Replace('fields[i]', 'fields[fields.len() - 1]')
            Diagnostic = 'invariant not satisfied at end of loop body'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'missing-bit-writer-release-cells'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = $releaseCells; To = ''
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'duplicate-bit-writer-recovery'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = '    let buffer = state.writer.into_pending();'
            To = "    let buffer = state.writer.into_pending();`n    let duplicate = state.writer.into_pending();"
            Diagnostic = 'use of moved value'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'bit-writer-free-with-live-view'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $writerRead; To = "$writerRead`n    assert!(bytes.is_empty());"
            Diagnostic = 'cannot move out of'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($StoredFrameOwner) {
    $frameKind = if ($DynamicFrameOwner) { 'dynamic' } elseif ($FixedFrameOwner) { 'fixed' } else { 'stored' }
    $frameCall = if ($DynamicFrameOwner) {
@'
            dynamic_frame::emit(
                storage,
                self.out,
                &mut self.pending,
                word,
                count,
                bytes,
                literal,
                distance,
                codes,
                lcodes,
                dcodes,
                blcodes,
                last,
'@
    } elseif ($FixedFrameOwner) {
@'
            fixed_frame::emit(
                storage,
                self.out,
                &mut self.pending,
                word,
                count,
                bytes,
                last,
'@
    } else {
@'
            stored_frame::emit(
                storage,
                self.out,
                &mut self.pending,
                word,
                count,
                used,
                window,
                range,
                last,
'@
    }
    $frameOwnership = if ($DynamicFrameOwner) {
@'
            final(self).owns_storage() == old(self).owns_storage(),
            *final(count) < 64,
            bits::cached_suffix(*final(word), *final(count), Seq::<bool>::empty()),
            exists|schedules: (Seq<int>, Seq<int>), emitted: Seq<u8>, fields: Seq<(u64, u8)>|
'@
    } elseif ($FixedFrameOwner) {
@'
            final(self).owns_storage() == old(self).owns_storage(),
            *final(count) < 64,
'@
    } else {
@'
            final(self).owns_storage() == old(self).owns_storage(),
            final(self).pending_spec() == old(self).pending_spec()
                + (*old(count) as int + 10) / 8 + 4 + range.end - range.start,
'@
    }
    $frameWire = if ($DynamicFrameOwner) {
@'
                && #[trigger] bits::input_bits(emitted) + bits::buffered_bits(*final(word), *final(count))
                    == bits::buffered_bits(*old(word), *old(count))
                        + crate::block_header_specs::bits(crate::block_header::BlockType::DynamicTrees, last)
                        + header::wire_bits(codes@, lcodes as nat, dcodes as nat, blcodes as nat,
                            runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat), schedules)
                        + records::field_bits(fields) + payload::codeword(tree::lengths(literal@, lcodes as nat), 256),
'@
    } elseif ($FixedFrameOwner) {
@'
                && #[trigger] bits::input_bits(emitted) + bits::buffered_bits(*final(word), *final(count))
                    == bits::buffered_bits(*old(word), *old(count))
                        + crate::block_header_specs::bits(crate::block_header::BlockType::StaticTrees, last)
                        + records::field_bits(fields)
                        + bits::buffered_bits(crate::encoder_fixed_specs::literal(256).a as u64, 7),
'@
    } else {
@'
                && #[trigger] bits::input_bits(emitted)
                    == bits::octet_padded(bits::buffered_bits(*old(word), *old(count))
                        + crate::block_header_specs::bits(crate::block_header::BlockType::StoredBlock, last))
                        + bits::input_bits(body),
'@
    }
    $frameClient = if ($DynamicFrameOwner) {
@'
    state.writer.pending.emit_dynamic_frame(
        &mut state.writer.bit_buffer, &mut state.writer.bits_valid, source, literal, distance,
        codes, lcodes, dcodes, blcodes, last);
'@
    } elseif ($FixedFrameOwner) {
@'
    state.writer.pending.emit_fixed_frame(
        &mut state.writer.bit_buffer, &mut state.writer.bits_valid, source, last);
'@
    } else {
@'
    state.writer.pending.emit_stored_frame(
        &mut state.writer.bit_buffer, &mut state.writer.bits_valid, &mut state.writer.bits_used,
        window.window.filled(), range, last);
'@
    }
    $sourceAnchor = if ($DynamicFrameOwner) {
@'
    let ghost right = runs::lengths(distance@, dcodes as nat);
    let source = symbols.buffer.as_bytes();
'@
    } elseif ($FixedFrameOwner) {
@'
    assert(records.len() == input.len());
    let source = symbols.buffer.as_bytes();
'@
    } else { $frameClient }
    $sourceFreed = if ($FixedFrameOwner) {
        $sourceAnchor.Replace('    let source = symbols.buffer.as_bytes();',
            "    persistent_symbols_free(symbols);`n    let source = symbols.buffer.as_bytes();")
    } else { "    persistent_window_free(window);`n$frameClient" }
    $equivalentName = if ($FixedFrameOwner) { "equivalent-$frameKind-owner-final-flag" } else { 'equivalent-stored-owner-range' }
    $equivalentClient = if ($DynamicFrameOwner) { $frameClient.Replace('blcodes, last)', 'blcodes, last || false)') }
        elseif ($FixedFrameOwner) { $frameClient.Replace('source, last)', 'source, last || false)') }
        else { $frameClient.Replace('range, last)', 'range.start + 0..range.end, last)') }
    $cases = @(
        @{
            Name = "equivalent-$frameKind-owner-offset"; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = $frameCall; To = $frameCall.Replace('                self.out,', '                self.out + 0,')
        },
        @{
            Name = $equivalentName; Outcome = 'verified'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $frameClient; To = $equivalentClient
        },
        @{
            Name = "wrong-$frameKind-owner-last"; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = $frameCall; To = $frameCall.Replace('                last,', '                !last,')
            Diagnostic = 'assertion failed'; Location = 'owned.rs'
        },
        @{
            Name = "wrong-$frameKind-owner-offset"; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = $frameCall; To = $frameCall.Replace('                self.out,', '                self.out + 1,')
            Diagnostic = 'precondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = "missing-$frameKind-owner-ownership"; Outcome = 'semantic-rejection'
            FirstErrorOnly = [bool]$DynamicFrameOwner
            Rlimit = if ($DynamicFrameOwner) { 120 } else { 0 }
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = $frameOwnership
            To = $frameOwnership.Replace('            final(self).owns_storage() == old(self).owns_storage(),', '')
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = "missing-$frameKind-owner-wire"; Outcome = 'semantic-rejection'
            FirstErrorOnly = [bool]$DynamicFrameOwner
            Rlimit = if ($DynamicFrameOwner) { 120 } else { 0 }
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = $frameWire; To = '                && #[trigger] bits::input_bits(emitted).len() >= 0,'
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = "$frameKind-owner-source-after-free"; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $sourceAnchor; To = $sourceFreed
            Diagnostic = 'borrow of moved value'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = "$frameKind-owner-write-with-live-view"; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $frameClient
            To = "    let retained = state.writer.pending.pending();`n$frameClient`n    assert!(retained.is_empty());"
            Diagnostic = 'cannot borrow'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($BitWriterCodes) {
    $codeTag = '        let header_bits = block_header::encode(block_type, is_last_block);'
    $literalOwnership = @'
        ensures final(self).valid(), final(self).same_storage(old(self)),
            final(self).bits_used == old(self).bits_used, result == ltree@[c as int].b,
'@
    $endWire = @'
            final(self).stream_bits() == if is_last_block {
                bits::octet_padded(old(self).stream_bits()
                    + bits::buffered_bits(ltree@[256].a as u64, ltree@[256].b as u8))
            } else {
                old(self).stream_bits() + bits::buffered_bits(ltree@[256].a as u64, ltree@[256].b as u8)
            },
'@
    $literalCall = '    let width = state.writer.emit_lit(tree, literal);'
    $cases = @(
        @{
            Name = 'equivalent-bit-writer-code-index'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = '        let node = tree[code];'; To = '        let node = tree[code + 0];'
        },
        @{
            Name = 'equivalent-bit-writer-tag-flag'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = $codeTag; To = $codeTag.Replace('is_last_block);', 'is_last_block || false);')
        },
        @{
            Name = 'wrong-bit-writer-tag-flag'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = $codeTag; To = $codeTag.Replace('is_last_block);', '!is_last_block);')
            Diagnostic = 'postcondition not satisfied'; Location = 'bit_writer.rs'
        },
        @{
            Name = 'wrong-bit-writer-literal-width'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = '        ltree[c as usize].len()'; To = '        ltree[c as usize].len() + 1'
            Diagnostic = 'postcondition not satisfied'; Location = 'bit_writer.rs'
        },
        @{
            Name = 'wrong-bit-writer-empty-final'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = '        self.emit_tree(BlockType::StaticTrees, false);'
            To = '        self.emit_tree(BlockType::StaticTrees, true);'
            Diagnostic = 'postcondition not satisfied'; Location = 'bit_writer.rs'
        },
        @{
            Name = 'missing-bit-writer-literal-ownership'; Outcome = 'semantic-rejection'
            Rlimit = 120; FirstErrorOnly = $true
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = $literalOwnership
            To = $literalOwnership.Replace(', final(self).same_storage(old(self))', '')
            Diagnostic = 'precondition not satisfied'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'missing-bit-writer-end-wire'; Outcome = 'semantic-rejection'
            Rlimit = 120; FirstErrorOnly = $true
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = $endWire; To = ''
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'bit-writer-code-write-with-live-view'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $literalCall
            To = "    let retained = state.writer.pending.pending();`n$literalCall`n    assert!(retained.is_empty());"
            Diagnostic = 'cannot borrow'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($BitWriterFrames) {
    $fixedCall = @'
        self.pending.emit_fixed_frame(
            &mut self.bit_buffer,
            &mut self.bits_valid,
            bytes,
            last,
'@
    $dynamicCall = @'
        self.pending.emit_dynamic_frame(
            &mut self.bit_buffer,
            &mut self.bits_valid,
            bytes,
            literal,
            distance,
            codes,
            lcodes,
            dcodes,
            blcodes,
            last,
'@
    $fixedOwnership = @'
        ensures final(self).valid(), final(self).same_storage(old(self)),
            final(self).bits_used == old(self).bits_used,
            final(self).bits_valid < 64,
'@
    $dynamicWire = @'
                && #[trigger] bits::input_bits(emitted)
                    + bits::buffered_bits(final(self).bit_buffer, final(self).bits_valid)
                    == bits::buffered_bits(old(self).bit_buffer, old(self).bits_valid)
                        + crate::block_header_specs::bits(BlockType::DynamicTrees, last)
                        + header::wire_bits(codes@, lcodes as nat, dcodes as nat, blcodes as nat,
                            runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat), schedules)
                        + records::field_bits(fields) + payload::codeword(tree::lengths(literal@, lcodes as nat), 256),
'@
    $frameSource = @'
    let ghost right = runs::lengths(distance@, dcodes as nat);
    let source = symbols.buffer.as_bytes();
'@
    $frameClient = '    state.writer.emit_fixed_frame(source, last);'
    $cases = @(
        @{
            Name = 'equivalent-bit-writer-fixed-flag'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = $fixedCall; To = $fixedCall.Replace('            last,', '            last || false,')
        },
        @{
            Name = 'equivalent-bit-writer-dynamic-flag'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = $dynamicCall; To = $dynamicCall.Replace('            last,', '            last || false,')
        },
        @{
            Name = 'wrong-bit-writer-fixed-flag'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = $fixedCall; To = $fixedCall.Replace('            last,', '            !last,')
            Diagnostic = 'postcondition not satisfied'; Location = 'bit_writer.rs'
        },
        @{
            Name = 'wrong-bit-writer-dynamic-flag'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = $dynamicCall; To = $dynamicCall.Replace('            last,', '            !last,')
            Diagnostic = 'postcondition not satisfied'; Location = 'bit_writer.rs'
        },
        @{
            Name = 'missing-bit-writer-fixed-ownership'; Outcome = 'semantic-rejection'
            FirstErrorOnly = $true
            Rlimit = 120
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = $fixedOwnership; To = $fixedOwnership.Replace(', final(self).same_storage(old(self))', '')
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'missing-bit-writer-dynamic-wire'; Outcome = 'semantic-rejection'
            FirstErrorOnly = $true
            Rlimit = 120
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = $dynamicWire; To = '                && #[trigger] bits::input_bits(emitted).len() >= 0,'
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'bit-writer-frame-source-after-free'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $frameSource
            To = $frameSource.Replace('    let source = symbols.buffer.as_bytes();',
                "    persistent_symbols_free(symbols);`n    let source = symbols.buffer.as_bytes();")
            Diagnostic = 'borrow of moved value'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'bit-writer-frame-write-with-live-view'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $frameClient
            To = "    let retained = state.writer.pending.pending();`n$frameClient`n    assert!(retained.is_empty());"
            Diagnostic = 'cannot borrow'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($BitWriterStored) {
    $storedCall = @'
        self.pending.emit_stored_frame(
            &mut self.bit_buffer,
            &mut self.bits_valid,
            &mut self.bits_used,
            window,
            range,
            last,
'@
    $storedEnd = @'
            &mut self.compressed_len,
            #[cfg(feature = "ZLIB_DEBUG")]
            &mut self.bits_sent,
        );
'@
    $storedOwnership = @'
            ensures final(self).valid(), final(self).same_storage(old(self)),
                final(self).pending.pending_spec() == old(self).pending.pending_spec()
                    + (old(self).bits_valid as int + 10) / 8 + 4 + range.end - range.start,
'@
    $storedWire = @'
                    && #[trigger] bits::input_bits(emitted)
                        == bits::octet_padded(bits::buffered_bits(old(self).bit_buffer, old(self).bits_valid)
                            + crate::block_header_specs::bits(BlockType::StoredBlock, last))
                            + bits::input_bits(body),
'@
    $storedClient = '    state.writer.emit_stored_frame(window.window.filled(), range, last);'
    $cases = @(
        @{
            Name = 'equivalent-bit-writer-stored-range'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = $storedCall; To = $storedCall.Replace('            range,', '            range.start..range.end,')
        },
        @{
            Name = 'equivalent-bit-writer-stored-flag'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = $storedCall; To = $storedCall.Replace('            last,', '            last || false,')
        },
        @{
            Name = 'wrong-bit-writer-stored-flag'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = $storedCall; To = $storedCall.Replace('            last,', '            !last,')
            Diagnostic = 'postcondition not satisfied'; Location = 'bit_writer.rs'
        },
        @{
            Name = 'wrong-bit-writer-stored-used'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = $storedEnd; To = "$storedEnd`n        self.bits_used = 0;"
            Diagnostic = 'postcondition not satisfied'; Location = 'bit_writer.rs'
        },
        @{
            Name = 'missing-bit-writer-stored-ownership'; Outcome = 'semantic-rejection'
            Rlimit = 120; FirstErrorOnly = $true
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = $storedOwnership; To = $storedOwnership.Replace(', final(self).same_storage(old(self))', '')
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'missing-bit-writer-stored-wire'; Outcome = 'semantic-rejection'
            Rlimit = 120; FirstErrorOnly = $true
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = $storedWire; To = '                && #[trigger] bits::input_bits(emitted).len() >= 0,'
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'bit-writer-stored-source-after-free'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $storedClient; To = "    persistent_window_free(window);`n$storedClient"
            Diagnostic = 'borrow of moved value'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'bit-writer-stored-write-with-live-view'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $storedClient
            To = "    let retained = state.writer.pending.pending();`n$storedClient`n    assert!(retained.is_empty());"
            Diagnostic = 'cannot borrow'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($StateBlockReset) {
    $resetCall = '        self.initialize_block(literal, distance, bit_lengths, optimal, fixed);'
    $resetClient = @'
        buffer.initialize_state_block(
            &mut literal[..], &mut distance[..], &mut codes[..], &mut optimal, &mut fixed, &mut matches);
        assert!(buffer.is_empty() && buffer.as_bytes().is_empty() && optimal == 0 && fixed == 0 && matches == 0);
'@
    $cases = @(
        @{
            Name = 'equivalent-state-block-reset-counter'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = '        *matches = 0;'; To = '        *matches = 0 + 0;'
        },
        @{
            Name = 'equivalent-state-block-reset-reborrow'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = $resetCall; To = $resetCall.Replace('(literal,', '(&mut *literal,')
        },
        @{
            Name = 'wrong-state-block-reset-counter'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = '        *matches = 0;'; To = '        *matches = 1;'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'missing-state-block-reset-initialization'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = $resetCall; To = ''
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'missing-state-block-reset-counter-contract'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\sym_buf\owned.rs'
            From = '            *final(optimal) == 0, *final(fixed) == 0, *final(matches) == 0,'
            To = '            *final(optimal) == 0, *final(fixed) == 0,'
            Diagnostic = 'precondition not satisfied'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'state-block-reset-with-live-view'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $resetClient
            To = "        let retained = buffer.as_bytes();`n$resetClient`n        assert!(retained.is_empty());"
            Diagnostic = 'cannot borrow'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($PendingOutput) {
    $outputCopy = '        pending_storage::append(output, 0, &bytes[..amount]);'
    $outputFrame = @'
            forall|i: int| 0 <= i < old(output).len() ==>
                #[trigger] final(output)@[i].mem_contents() == if i < result {
                    MemContents::Init(self.bytes()[i])
                } else { old(output)@[i].mem_contents() },
'@
    $outputClient = '    let copied = state.buffer.copy_into(output);'
    $outputRecovery = @'
    persistent_pending_free(state);
    assert(crate::pending_specs::initialized_contents(output@, 0, expected.take(copied as int)));
'@
    $cases = @(
        @{
            Name = 'equivalent-pending-output-range'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = $outputCopy; To = $outputCopy.Replace('&bytes[..amount]', '&bytes[0..amount]')
        },
        @{
            Name = 'equivalent-pending-output-reborrow'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = $outputCopy; To = $outputCopy.Replace('(output,', '(&mut *output,')
        },
        @{
            Name = 'wrong-pending-output-count'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = "$outputCopy`n        amount"; To = "$outputCopy`n        0"
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-pending-output-source'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = $outputCopy; To = $outputCopy.Replace('&bytes[..amount]', '&bytes[bytes.len() - amount..]')
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'missing-pending-output-copy'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = $outputCopy; To = ''
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'missing-pending-output-frame'; Outcome = 'semantic-rejection'
            Rlimit = 120; FirstErrorOnly = $true
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = $outputFrame; To = ''
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'pending-output-source-after-free'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $outputRecovery
            To = "$outputRecovery`n    assert!(state.buffer.pending().is_empty());"
            Diagnostic = 'borrow of moved value'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'pending-output-write-with-live-view'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $outputClient
            To = "    let retained = &output[..];`n$outputClient`n    assert!(retained.is_empty());"
            Diagnostic = 'cannot borrow'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($PendingOutputAccounting) {
    $accountingClient = '    state.buffer.advance_output(&mut next, &mut total, &mut available, copied);'
    $cases = @(
        @{
            Name = 'equivalent-output-accounting-pointer'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = '        *next = next.wrapping_add(number_of_bytes);'
            To = '        *next = next.wrapping_add(number_of_bytes + 0);'
        },
        @{
            Name = 'equivalent-output-accounting-drain'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = '        self.advance(number_of_bytes);'
            To = '        self.advance(number_of_bytes + 0);'
        },
        @{
            Name = 'wrong-output-accounting-pointer'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = '        *next = next.wrapping_add(number_of_bytes);'
            To = '        *next = next.wrapping_add(0);'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-output-accounting-total'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = '        *total += number_of_bytes as core::ffi::c_ulong;'
            To = '        *total += 0;'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-output-accounting-available'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = '        *available -= number_of_bytes as core::ffi::c_uint;'
            To = '        *available -= 0;'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'wrong-output-accounting-drain'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = '        self.advance(number_of_bytes);'
            To = '        self.advance(0);'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'missing-output-accounting-total-contract'; Outcome = 'semantic-rejection'
            Rlimit = 120; FirstErrorOnly = $true
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = '            *final(total) == *old(total) as int + number_of_bytes,'
            To = ''
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'output-accounting-with-live-pending-view'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $accountingClient
            To = "    let retained = state.buffer.pending();`n$accountingClient`n    assert!(retained.is_empty());"
            Diagnostic = 'cannot borrow'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'output-accounting-with-live-counter-view'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $accountingClient
            To = "    let retained = &total;`n$accountingClient`n    assert!(*retained == 0);"
            Diagnostic = 'cannot borrow'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($PendingRawOutput) {
    $rawExtent = @'
                *next as *mut MaybeUninit<u8>,
                number_of_bytes,
'@
    $rawCells = @'
            mut_ref_future(permission@).initialized(start@, number_of_bytes as nat),
            mut_ref_future(permission@).values(start@, number_of_bytes as nat)
                == old(self).bytes().take(number_of_bytes as int),
            forall|i: int| 0 <= i < permission@.len() ==>
                #[trigger] mut_ref_future(permission@).view().contents[i] ==
                    if start@ <= i < start@ + number_of_bytes {
                        MemContents::Init(old(self).bytes()[i - start@])
                    } else { permission@.view().contents[i] },
'@
    $rawClient = @'
    unsafe {
        state.buffer.flush_to_raw_output(
            &mut next, &mut total, &mut available, amount,
            Ghost(start as nat), Tracked(&mut permission));
    }
'@
    $rawRecovery = @'
    persistent_pending_free(state);
    assert forall|i: int| 0 <= i < capacity && !(start <= i < start + amount) implies
'@
    $cases = @(
        @{
            Name = 'equivalent-raw-output-extent'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = $rawExtent; To = $rawExtent.Replace('number_of_bytes,', 'number_of_bytes + 0,')
        },
        @{
            Name = 'equivalent-raw-output-reborrow'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = '        let copied = self.copy_into(output);'
            To = '        let copied = self.copy_into(&mut *output);'
        },
        @{
            Name = 'overwide-raw-output-extent'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = $rawExtent; To = $rawExtent.Replace('number_of_bytes,', 'number_of_bytes + 1,')
            Diagnostic = 'precondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'empty-raw-output-copy'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = '        let copied = self.copy_into(output);'
            To = '        let copied = self.copy_into(&mut output[..0]);'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'missing-raw-output-accounting'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = '        self.advance_output(next, total, available, copied);'
            To = '        self.advance_output(next, total, available, 0);'
            Diagnostic = 'postcondition not satisfied'; Location = 'owned.rs'
        },
        @{
            Name = 'missing-raw-output-cells'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\pending\owned.rs'
            From = $rawCells; To = ''
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'raw-output-source-after-free'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $rawRecovery
            To = $rawRecovery.Replace('    assert forall', "    assert!(state.buffer.pending().is_empty());`n    assert forall")
            Diagnostic = 'borrow of moved value'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'raw-output-with-live-output-view'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $rawClient
            To = "    let retained = slice_uninit_ref(ptr as *const MaybeUninit<u8>, capacity, Ghost(0), Tracked(&permission));`n$rawClient`n    assert!(retained.is_empty());"
            Diagnostic = 'cannot borrow'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($BitWriterOutput) {
    $writerFlush = @'
        self.flush_bits();
        let pending = self.pending.pending();
'@
    $writerMinimum = '        let len = core::cmp::min(pending.len(), *available as usize);'
    $writerZero = @'
        if len == 0 {
            #[cfg(verus_keep_ghost)]
            proof! {
                vstd::arithmetic::div_mod::lemma_small_mod(
                    (*next).addr() as nat, usize::MAX as nat + 1);
            }
            return 0;
        }
'@
    $writerConservation = @'
                && bits::input_bits(mut_ref_future(permission@).values(start@, result as nat))
                    + final(self).stream_bits() == old(self).stream_bits(),
'@
    $writerClient = @'
    let copied = unsafe {
        state.writer.flush_to_raw_output(
            &mut next, &mut total, &mut available, Ghost(start as nat), Tracked(&mut permission))
    };
'@
    $cases = @(
        @{
            Name = 'equivalent-bit-writer-output-minimum'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = $writerMinimum
            To = '        let len = core::cmp::min(*available as usize, pending.len());'
        },
        @{
            Name = 'equivalent-bit-writer-output-zero'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = $writerZero; To = $writerZero.Replace('len == 0', '0 == len')
        },
        @{
            Name = 'missing-bit-writer-output-cache-flush'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = $writerFlush; To = '        let pending = self.pending.pending();'
            Diagnostic = 'postcondition not satisfied'; Location = 'bit_writer.rs'
        },
        @{
            Name = 'unbounded-bit-writer-output'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = $writerMinimum; To = '        let len = pending.len();'
            Diagnostic = 'precondition not satisfied'; Location = 'bit_writer.rs'
        },
        @{
            Name = 'missing-bit-writer-output-zero-guard'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = $writerZero; To = ''
            Diagnostic = 'precondition not satisfied'; Location = 'bit_writer.rs'
        },
        @{
            Name = 'missing-bit-writer-output-conservation'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = $writerConservation; To = ','
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'missing-bit-writer-output-total'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = '            *final(total) == *old(total) as int + result,'; To = ''
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'bit-writer-output-source-after-free'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $writerClient; To = "    persistent_bit_writer_free(state);`n$writerClient"
            Diagnostic = 'borrow of moved value'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'bit-writer-output-with-live-output-view'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $writerClient
            To = "    let retained = slice_uninit_ref(ptr as *const MaybeUninit<u8>, capacity, Ghost(0), Tracked(&permission));`n$writerClient`n    assert!(retained.is_empty());"
            Diagnostic = 'cannot borrow'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($BitWriterOutputSchedules) {
    $scheduleOffer = '        let offered = core::cmp::min(offers[i], capacity - written);'
    $scheduleProgress = '        written = next_written;'
    $scheduleConservation = @'
            crate::bit_specs::input_bits(permission.values(0, written as nat))
                + state.writer.stream_bits() == original,
'@
    $scheduleClient = @'
        let copied = unsafe {
            state.writer.flush_to_raw_output(
                &mut next, &mut total, &mut available,
                Ghost(written as nat), Tracked(&mut permission))
        };
'@
    $scheduleRecovery = @'
    let ghost remaining = state.writer.stream_bits();
    persistent_bit_writer_free(state);
    {
'@
    $cases = @(
        @{
            Name = 'equivalent-output-schedule-offer'; Outcome = 'verified'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $scheduleOffer
            To = '        let offered = core::cmp::min(capacity - written, offers[i]);'
        },
        @{
            Name = 'equivalent-output-schedule-progress'; Outcome = 'verified'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $scheduleProgress; To = '        written = next_written + 0;'
        },
        @{
            Name = 'shifted-output-schedule-offset'; Outcome = 'semantic-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $scheduleClient; To = $scheduleClient.Replace('Ghost(written as nat)', 'Ghost(0)')
            Diagnostic = 'precondition not satisfied'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'wrong-output-schedule-progress'; Outcome = 'semantic-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $scheduleProgress; To = '        written = 0;'
            Diagnostic = 'invariant not satisfied at end of loop body'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'wrong-output-schedule-total'; Outcome = 'semantic-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $scheduleProgress; To = "$scheduleProgress`n        total = 0;"
            Diagnostic = 'invariant not satisfied at end of loop body'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'missing-output-schedule-conservation'; Outcome = 'semantic-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $scheduleConservation; To = ''
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'output-schedule-source-after-free'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $scheduleRecovery
            To = $scheduleRecovery.Replace('    persistent_bit_writer_free(state);',
                "    persistent_bit_writer_free(state);`n    assert!(state.writer.pending.pending().is_empty());")
            Diagnostic = 'borrow of moved value'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'output-schedule-with-live-output-view'; Outcome = 'borrow-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = $scheduleClient
            To = "        let retained = slice_uninit_ref(ptr as *const MaybeUninit<u8>, capacity, Ghost(0), Tracked(&permission));`n$scheduleClient`n        assert!(retained.is_empty());"
            Diagnostic = 'cannot borrow'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($BitWriterOutputProgress) {
    $cases += @(
        @{
            Name = 'wrong-output-schedule-supply'; Outcome = 'semantic-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = '            supplied = supplied + offers[i as int] as nat;'
            To = '            supplied = supplied;'
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'missing-output-schedule-supply-invariant'; Outcome = 'semantic-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = '            supplied == output_offer_total(offers@.take(i as int)),'
            To = ''
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($InputAccounting) {
    $cases = @(
        @{
            Name = 'equivalent-input-pointer-count'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\window_read.rs'
            From = '    *next = next.wrapping_add(count);'
            To = '    *next = next.wrapping_add(count + 0);'
        },
        @{
            Name = 'equivalent-input-total-order'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\window_read.rs'
            From = '    *total = total.wrapping_add(count as core::ffi::c_ulong);'
            To = '    *total = (count as core::ffi::c_ulong).wrapping_add(*total);'
        },
        @{
            Name = 'lost-input-pointer'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\window_read.rs'
            From = '    *next = next.wrapping_add(count);'
            To = '    *next = next.wrapping_add(0);'
            Diagnostic = 'postcondition not satisfied'; Location = 'window_read.rs'
        },
        @{
            Name = 'lost-input-total'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\window_read.rs'
            From = '    *total = total.wrapping_add(count as core::ffi::c_ulong);'
            To = '    *total = total.wrapping_add(0);'
            Diagnostic = 'postcondition not satisfied'; Location = 'window_read.rs'
        },
        @{
            Name = 'missing-input-total-contract'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\window_read.rs'
            From = '        *final(total) == (*old(total) as int + count) % (core::ffi::c_ulong::MAX as int + 1),'
            To = ''
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        },
        @{
            Name = 'wrong-input-consumed-count'; Outcome = 'semantic-rejection'
            File = 'verus\experiments\window_owner_cases.rs'
            From = '    crate::window_read::advance(&mut next_after, &mut total_after, consumed);'
            To = '    crate::window_read::advance(&mut next_after, &mut total_after, 0);'
            Diagnostic = 'assertion failed'; Location = 'window_owner_cases.rs'
        }
    )
}
if ($StoredDirectHeader) {
    $cases = @(
        @{
            Name = 'equivalent-direct-header-length'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = '        let (first, second) = super::stored_block::lengths(length);'
            To = '        let (first, second) = super::stored_block::lengths(length + 0);'
        },
        @{
            Name = 'wrong-direct-header-length'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = '        let (first, second) = super::stored_block::lengths(length);'
            To = '        let (first, second) = super::stored_block::lengths(length.wrapping_add(1));'
            Diagnostic = 'assertion failed'; Location = 'bit_writer.rs'
        },
        @{
            Name = 'wrong-direct-header-final'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = '        self.emit_stored_frame(empty, 0..0, last);'
            To = '        self.emit_stored_frame(empty, 0..0, !last);'
            Diagnostic = 'precondition not satisfied'; Location = 'bit_writer.rs'
        },
        @{
            Name = 'lost-direct-header-complement'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = '        self.pending.extend(&second);'
            To = ''
            Diagnostic = 'assertion failed'; Location = 'bit_writer.rs'
        },
        @{
            Name = 'wrong-direct-header-rewind'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = '        self.pending.rewind(4);'
            To = '        self.pending.rewind(3);'
            Diagnostic = 'precondition not satisfied'; Location = 'bit_writer.rs'
        },
        @{
            Name = 'missing-direct-header-wire-contract'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\bit_writer.rs'
            From = @'
            exists|wire: Seq<u8>| #[trigger] crate::stored_block_specs::direct_header(
                    wire, bits::buffered_bits(old(self).bit_buffer, old(self).bits_valid),
                    last, length as nat)
                && final(self).pending.bytes() == old(self).pending.bytes() + wire,
'@
            To = ''
            Diagnostic = 'precondition not satisfied'; Location = 'stored_direct_header_cases.rs'
        }
    )
}
if ($StoredState) {
    $cases = @(
        @{
            Name = 'equivalent-state-header-length'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\state.rs'
            From = '        self.bit_writer.emit_stored_direct_header(length, last);'
            To = '        self.bit_writer.emit_stored_direct_header(length + 0, last);'
        },
        @{
            Name = 'wrong-state-header-final'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\state.rs'
            From = '        self.bit_writer.emit_stored_direct_header(length, last);'
            To = '        self.bit_writer.emit_stored_direct_header(length, !last);'
            Diagnostic = 'postcondition not satisfied'; Location = 'state.rs'
        },
        @{
            Name = 'clobbered-state-non-writer-field'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\state.rs'
            From = '        self.bit_writer.emit_stored_direct_header(length, last);'
            To = "        self.bit_writer.emit_stored_direct_header(length, last);`n        self.wrap = 1;"
            Diagnostic = 'postcondition not satisfied'; Location = 'state.rs'
        },
        @{
            Name = 'wrong-state-output-count'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\state.rs'
            From = @'
                permission,
            )
        }
'@
            To = @'
                permission,
            )
        }.wrapping_add(1)
'@
            Diagnostic = 'postcondition not satisfied'; Location = 'state.rs'
        },
        @{
            Name = 'missing-state-header-frame'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\state.rs'
            From = @'
        ensures final(self).same_non_writer_state(old(self)),
            final(self).bit_writer.valid(), final(self).bit_writer.same_storage(&old(self).bit_writer),
'@
            To = @'
        ensures final(self).bit_writer.valid(), final(self).bit_writer.same_storage(&old(self).bit_writer),
'@
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_state_cases.rs'
        },
        @{
            Name = 'missing-state-output-conservation'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\state.rs'
            From = @'
                && crate::bit_specs::input_bits(mut_ref_future(permission@).values(start@, result as nat))
                    + final(self).bit_writer.stream_bits() == old(self).bit_writer.stream_bits(),
'@
            To = ','
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_state_cases.rs'
        }
    )
}
if ($StoredHistory) {
    $cases = @(
        @{
            Name = 'equivalent-history-replacement-start'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\stored_history.rs'
            From = '            self.strstart = self.w_size;'
            To = '            self.strstart = self.w_size + 0;'
        },
        @{
            Name = 'wrong-history-match-marker'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\stored_history.rs'
            From = '            self.matches = 2;'; To = '            self.matches = 1;'
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_history.rs'
        },
        @{
            Name = 'wrong-history-insertion-count'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\stored_history.rs'
            From = '            self.insert = self.strstart;'; To = '            self.insert = 0;'
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_history.rs'
        },
        @{
            Name = 'wrong-history-block-cursor'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\stored_history.rs'
            From = '        self.block_start = self.strstart as isize;'
            To = '        self.block_start = (self.strstart as isize).wrapping_sub(1);'
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_history.rs'
        },
        @{
            Name = 'lost-history-replacement-tail'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\stored_history.rs'
            From = @'
                    next,
                    self.w_size,
                    0,
'@
            To = @'
                    next,
                    0,
                    0,
'@
            Diagnostic = 'assertion failed'; Location = 'stored_history.rs'
        },
        @{
            Name = 'missing-history-input-initialization'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\stored_history.rs'
            From = @'
            input@.initialized(
                (position@ - vstd::math::min(used as int, old(self).w_size as int)) as nat,
                vstd::math::min(used as int, old(self).w_size as int) as nat),
'@
            To = ''
            Diagnostic = 'precondition not satisfied'; Location = 'stored_history.rs'
        }
    )
}
if ($StoredStream) {
    $cases = @(
        @{
            Name = 'equivalent-stream-refill-count'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\stream.rs'
            From = '        self.state.strstart += count;'
            To = '        self.state.strstart += count + 0;'
        },
        @{
            Name = 'wrong-stream-refill-insert'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\stream.rs'
            From = '        self.state.insert += Ord::min(count, self.state.w_size - self.state.insert);'
            To = '        self.state.insert = 0;'
            Diagnostic = 'postcondition not satisfied'; Location = 'stream.rs'
        },
        @{
            Name = 'wrong-stream-window-cursor'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\stream.rs'
            From = '        self.state.block_start += count as isize;'
            To = '        self.state.block_start += 0;'
            Diagnostic = 'postcondition not satisfied'; Location = 'stream.rs'
        },
        @{
            Name = 'lost-stream-input-accounting'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\stream.rs'
            From = '        window_read::advance(&mut self.next_in, &mut self.total_in, len);'
            To = '        window_read::advance(&mut self.next_in, &mut self.total_in, 0);'
            Diagnostic = 'postcondition not satisfied'; Location = 'stream.rs'
        },
        @{
            Name = 'clobbered-stream-reserved'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\stream.rs'
            From = '        let len = window_read::take(&mut self.avail_in, size);'
            To = "        self.reserved = 0;`n        let len = window_read::take(&mut self.avail_in, size);"
            Diagnostic = 'postcondition not satisfied'; Location = 'stream.rs'
        },
        @{
            Name = 'missing-stream-refill-initialization'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\stream.rs'
            From = '            input@.initialized(source_start@, count as nat),'
            To = ''
            Diagnostic = 'precondition not satisfied'; Location = 'stream.rs'
        }
    )
}
if ($StoredDirectStream) {
    $cases = @(
        @{
            Name = 'equivalent-direct-stream-length'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\stored_direct_stream.rs'
            From = '                length as u16,'
            To = '                (length + 0) as u16,'
        },
        @{
            Name = 'wrong-direct-stream-consumed'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\stored_direct_stream.rs'
            From = "        consumed`n    }"
            To = "        consumed.wrapping_add(1)`n    }"
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_direct_stream.rs'
        },
        @{
            Name = 'clobbered-direct-stream-adler'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\stored_direct_stream.rs'
            From = "        consumed`n    }"
            To = "        self.adler = 0;`n        consumed`n    }"
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_direct_stream.rs'
        },
        @{
            Name = 'missing-direct-payload-output-frame'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\stream.rs'
            From = @'
            forall|i: int| 0 <= i < output@.len() && !(destination_start@ <= i < destination_start@ + length) ==>
                #[trigger] mut_ref_future(output@).view().contents[i] == output@.view().contents[i],
'@
            To = ''
            Diagnostic = 'assertion failed'; Location = 'stored_direct_stream.rs'
        },
        @{
            Name = 'missing-direct-payload-order'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\stream.rs'
            From = @'
            mut_ref_future(output@).values(destination_start@, length as nat) ==
                old(self).state.window.values().subrange(
                    old(self).state.block_start as int, old(self).state.block_start + length - result)
                    + if result > 0 { input@.values(source_start@, result as nat) } else { Seq::<u8>::empty() },
'@
            To = ''
            Diagnostic = 'assertion failed'; Location = 'stored_direct_stream.rs'
        },
        @{
            Name = 'missing-direct-payload-input-settlement'; Outcome = 'semantic-rejection'
            File = 'zlib-rs\src\deflate\stream.rs'
            From = @'
            final(self).avail_out as int + length == old(self).avail_out,
            final(self).total_in == (old(self).total_in as int + result) % (core::ffi::c_ulong::MAX as int + 1),
            final(self).total_out == old(self).total_out as int + length,
'@
            To = @'
            final(self).avail_out as int + length == old(self).avail_out,
            final(self).total_out == old(self).total_out as int + length,
'@
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_direct_stream.rs'
        }
    )
}
if ($StoredDirectBatch) {
    $cases = @(
        @{
            Name = 'equivalent-direct-batch-minimum'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\stored_direct_stream.rs'
            From = "                minimum,`n                no_flush,"
            To = "                minimum + 0,`n                no_flush,"
        },
        @{
            Name = 'wrong-direct-batch-finished'; Outcome = 'semantic-rejection'
            FirstErrorOnly = $true
            File = 'zlib-rs\src\deflate\stored_direct_stream.rs'
            From = "            if last {`n                return true;"
            To = "            if last {`n                return false;"
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_direct_stream.rs'
        },
        @{
            Name = 'clobbered-direct-batch-adler'; Outcome = 'semantic-rejection'
            FirstErrorOnly = $true
            File = 'zlib-rs\src\deflate\stored_direct_stream.rs'
            From = "            ) else {`n                return false;"
            To = "            ) else {`n                self.adler = 0;`n                return false;"
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_direct_stream.rs'
        },
        @{
            Name = 'wrong-direct-batch-trace-final'; Outcome = 'semantic-rejection'
            FirstErrorOnly = $true
            File = 'zlib-rs\src\deflate\stored_direct_stream.rs'
            From = '                    window_end: self.state.block_start as int, last, body,'
            To = '                    window_end: self.state.block_start as int, last: false, body,'
            Diagnostic = 'precondition not satisfied'; Location = 'stored_direct_stream.rs'
        },
        @{
            Name = 'wrong-direct-batch-trace-input'; Outcome = 'semantic-rejection'
            FirstErrorOnly = $true
            File = 'zlib-rs\src\deflate\stored_direct_stream.rs'
            From = '                    output_end: out_end, input_end: in_end,'
            To = '                    output_end: out_end, input_end: in_start,'
            Diagnostic = 'precondition not satisfied'; Location = 'stored_direct_stream.rs'
        },
        @{
            Name = 'missing-direct-batch-prefix-frame'; Outcome = 'semantic-rejection'
            FirstErrorOnly = $true
            File = 'zlib-rs\src\deflate\stored_direct_stream.rs'
            From = @'
            forall|i: int| 0 <= i < output@.len() && !(destination_start@ <= i < destination_start@ + length + 5) ==>
                #[trigger] mut_ref_future(output@).view().contents[i] == output@.view().contents[i],
'@
            To = ''
            Diagnostic = 'assertion failed'; Location = 'stored_direct_stream.rs'
        }
    )
}
if ($StoredRawStream) {
    $cases = @(
        @{
            Name = 'equivalent-raw-driver-flush'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\stored_raw_stream.rs'
            From = "            self.emit_stored_buffered_input(`n                !finish,"
            To = "            self.emit_stored_buffered_input(`n                finish == false,"
        },
        @{
            Name = 'wrong-raw-driver-complete-status'; Outcome = 'semantic-rejection'
            FirstErrorOnly = $true
            File = 'zlib-rs\src\deflate\stored_raw_stream.rs'
            From = '            return BlockState::FinishDone;'
            To = '            return BlockState::BlockDone;'
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_raw_stream.rs'
        },
        @{
            Name = 'wrong-raw-driver-pending-status'; Outcome = 'semantic-rejection'
            FirstErrorOnly = $true
            File = 'zlib-rs\src\deflate\stored_raw_stream.rs'
            From = "            BlockState::FinishStarted`n"
            To = "            BlockState::FinishDone`n"
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_raw_stream.rs'
        },
        @{
            Name = 'wrong-raw-driver-input-position'; Outcome = 'semantic-rejection'
            FirstErrorOnly = $true
            File = 'zlib-rs\src\deflate\stored_raw_stream.rs'
            From = '                verus_exec_expr!(Ghost(source_start@ + direct_input)),'
            To = '                verus_exec_expr!(Ghost(source_start@)),'
            Diagnostic = 'precondition not satisfied'; Location = 'stored_raw_stream.rs'
        },
        @{
            Name = 'wrong-raw-driver-output-position'; Outcome = 'semantic-rejection'
            FirstErrorOnly = $true
            File = 'zlib-rs\src\deflate\stored_raw_stream.rs'
            From = '                verus_exec_expr!(Ghost(destination_start@ + direct_count)),'
            To = '                verus_exec_expr!(Ghost(destination_start@)),'
            Diagnostic = 'precondition not satisfied'; Location = 'stored_raw_stream.rs'
        },
        @{
            Name = 'clobbered-raw-driver-adler'; Outcome = 'semantic-rejection'
            FirstErrorOnly = $true
            File = 'zlib-rs\src\deflate\stored_raw_stream.rs'
            From = "            BlockState::NeedMore`n"
            To = "            self.adler = 0;`n            BlockState::NeedMore`n"
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_raw_stream.rs'
        }
    )
}
if ($StoredControllerHistory) {
    $cases = @(
        @{
            Name = 'equivalent-controller-no-flush'; Outcome = 'verified'
            File = 'zlib-rs\src\deflate\stored_controller.rs'
            From = '        if flush != 4 {'
            To = '        if flush == 0 {'
        },
        @{
            Name = 'wrong-controller-pending-status'; Outcome = 'semantic-rejection'
            FirstErrorOnly = $true
            File = 'zlib-rs\src\deflate\stored_controller.rs'
            From = "                self.state.last_flush = -1;`n                return ReturnCode::Ok;"
            To = "                self.state.last_flush = -1;`n                return ReturnCode::StreamEnd;"
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_controller.rs'
        },
        @{
            Name = 'wrong-controller-output-position'; Outcome = 'semantic-rejection'
            FirstErrorOnly = $true
            File = 'zlib-rs\src\deflate\stored_controller.rs'
            From = '                    verus_exec_expr!(Ghost(destination_start@ + drained)),'
            To = '                    verus_exec_expr!(Ghost(destination_start@)),'
            Diagnostic = 'precondition not satisfied'; Location = 'stored_controller.rs'
        },
        @{
            Name = 'wrong-controller-last-flush'; Outcome = 'semantic-rejection'
            FirstErrorOnly = $true
            File = 'zlib-rs\src\deflate\stored_controller.rs'
            From = "        if matches!(block, BlockState::NeedMore | BlockState::FinishStarted) {`n            if self.avail_out == 0 {`n                self.state.last_flush = -1;"
            To = "        if matches!(block, BlockState::NeedMore | BlockState::FinishStarted) {`n            if self.avail_out == 0 {`n                self.state.last_flush = 0;"
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_controller.rs'
        },
        @{
            Name = 'clobbered-controller-adler'; Outcome = 'semantic-rejection'
            FirstErrorOnly = $true
            File = 'zlib-rs\src\deflate\stored_controller.rs'
            From = '        let old_flush = self.state.last_flush;'
            To = "        self.adler = 0;`n        let old_flush = self.state.last_flush;"
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_controller.rs'
        },
        @{
            Name = 'wrong-history-frame-order'; Outcome = 'semantic-rejection'
            FirstErrorOnly = $true
            File = 'zlib-rs\src\deflate\stored_stream_history.rs'
            From = "    frames + addition`n"
            To = "    addition + frames`n"
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_stream_history.rs'
        }
    )
}
if ($StoredRoundtrip) {
    $cases = @(
        @{
            Name = 'equivalent-decoder-copy-condition'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\stored_decode.rs'
            From = '    while *left > 0 {'
            To = '    while *left != 0 {'
        },
        @{
            Name = 'wrong-decoder-header-tail'; Outcome = 'semantic-rejection'
            FirstErrorOnly = $true
            File = 'zlib-rs\src\inflate\stored_decode.rs'
            From = '        reader.init_bits();'
            To = "        reader.init_bits();`n        reader.advance(1);"
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_decode.rs'
        },
        @{
            Name = 'wrong-decoder-copy-status'; Outcome = 'semantic-rejection'
            FirstErrorOnly = $true
            File = 'zlib-rs\src\inflate\stored_decode.rs'
            From = "    }`n    true`n}"
            To = "    }`n    false`n}"
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_decode.rs'
        },
        @{
            Name = 'wrong-roundtrip-final-flag'; Outcome = 'semantic-rejection'
            FirstErrorOnly = $true
            File = 'verus\experiments\stored_roundtrip_cases.rs'
            From = "    last`n}"
            To = "    !last`n}"
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_roundtrip_cases.rs'
        },
        @{
            Name = 'wrong-roundtrip-payload-append'; Outcome = 'semantic-rejection'
            FirstErrorOnly = $true
            File = 'verus\experiments\stored_roundtrip_cases.rs'
            From = '        final(writer).bytes() == old(writer).bytes() + accepted@,'
            To = '        final(writer).bytes() == accepted@ + old(writer).bytes(),'
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_roundtrip_cases.rs'
        },
        @{
            Name = 'wrong-roundtrip-header-position'; Outcome = 'semantic-rejection'
            FirstErrorOnly = $true
            File = 'verus\experiments\stored_roundtrip_cases.rs'
            From = '    seq![if frame.last { 1u8 } else { 0u8 }] + frame.body'
            To = '    frame.body + seq![if frame.last { 1u8 } else { 0u8 }]'
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_roundtrip_cases.rs'
        }
    )
}
if ($StoredDecoderState) {
    $cases = @(
        @{
            Name = 'equivalent-state-stored-length'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\stored_state.rs'
            From = '            self.length = length;'
            To = '            self.length = length + 0;'
        },
        @{
            Name = 'wrong-state-bfinal'; Outcome = 'semantic-rejection'
            FirstErrorOnly = $true
            File = 'zlib-rs\src\inflate\stored_state.rs'
            From = '            self.flags.update(Flags::IS_LAST_BLOCK, last);'
            To = '            self.flags.update(Flags::IS_LAST_BLOCK, !last);'
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_state.rs'
        },
        @{
            Name = 'wrong-state-header-drop'; Outcome = 'semantic-rejection'
            FirstErrorOnly = $true
            File = 'zlib-rs\src\inflate\stored_state.rs'
            From = '            self.bit_reader.drop_bits(1);'
            To = '            self.bit_reader.drop_bits(0);'
            Diagnostic = 'assertion failed'; Location = 'stored_state.rs'
        },
        @{
            Name = 'wrong-state-stored-length'; Outcome = 'semantic-rejection'
            FirstErrorOnly = $true
            File = 'zlib-rs\src\inflate\stored_state.rs'
            From = '            self.length = length;'
            To = '            self.length = length + 1;'
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_state.rs'
        },
        @{
            Name = 'clobbered-state-checksum'; Outcome = 'semantic-rejection'
            FirstErrorOnly = $true
            File = 'zlib-rs\src\inflate\stored_state.rs'
            From = '        stored_decode::copy_block(&mut self.bit_reader, &mut self.writer, &mut self.length)'
            To = "        self.checksum = 0;`n        stored_decode::copy_block(&mut self.bit_reader, &mut self.writer, &mut self.length)"
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_state.rs'
        },
        @{
            Name = 'missing-state-payload-copy'; Outcome = 'semantic-rejection'
            FirstErrorOnly = $true
            File = 'verus\experiments\stored_decoder_state_cases.rs'
            From = '    let complete = state.copy_stored_block();'
            To = '    let complete = true;'
            Diagnostic = 'assertion failed'; Location = 'stored_decoder_state_cases.rs'
        }
    )
}
if ($StoredDispatch) {
    $cases = @(
        @{
            Name = 'equivalent-dispatch-trees'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\stored_dispatch.rs'
            From = '                    if matches!(self.flush, InflateFlush::Trees) {'
            To = '                    if !matches!(self.flush, InflateFlush::NoFlush | InflateFlush::SyncFlush | InflateFlush::Finish | InflateFlush::Block) {'
        },
        @{
            Name = 'wrong-dispatch-header-yield'; Outcome = 'semantic-rejection'
            FirstErrorOnly = $true
            File = 'zlib-rs\src\inflate\stored_dispatch.rs'
            From = '                StoredOutcome::NeedInput => StoredAction::NeedHeader,'
            To = '                StoredOutcome::NeedInput => StoredAction::Yield,'
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_dispatch.rs'
        },
        @{
            Name = 'wrong-dispatch-invalid-yield'; Outcome = 'semantic-rejection'
            FirstErrorOnly = $true
            File = 'zlib-rs\src\inflate\stored_dispatch.rs'
            From = '                StoredOutcome::InvalidLength => StoredAction::InvalidLength,'
            To = '                StoredOutcome::InvalidLength => StoredAction::Yield,'
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_dispatch.rs'
        },
        @{
            Name = 'wrong-dispatch-complete-mode'; Outcome = 'semantic-rejection'
            FirstErrorOnly = $true
            File = 'zlib-rs\src\inflate\stored_dispatch.rs'
            From = '                    StoredAction::Advance(Mode::Type)'
            To = '                    StoredAction::Advance(Mode::CopyBlock)'
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_dispatch.rs'
        },
        @{
            Name = 'missing-final-block-alignment'; Outcome = 'semantic-rejection'
            FirstErrorOnly = $true
            File = 'zlib-rs\src\inflate\stored_state.rs'
            From = '            self.bit_reader.next_byte_boundary();'
            To = '            self.bit_reader.drop_bits(0);'
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_state.rs'
        },
        @{
            Name = 'clobbered-dispatch-offset'; Outcome = 'semantic-rejection'
            FirstErrorOnly = $true
            File = 'zlib-rs\src\inflate\stored_dispatch.rs'
            From = "        match mode {`n"
            To = "        self.offset = 0;`n        match mode {`n"
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_dispatch.rs'
        }
    )
}
if ($StoredDecoderControl) {
    $cases = @(
        @{
            Name = 'equivalent-fixed-root'; Outcome = 'verified'
            File = 'zlib-rs\src\inflate\type_dispatch.rs'
            From = '                    bits: 9,'
            To = '                    bits: 0b1001,'
        },
        @{
            Name = 'wrong-fixed-root'; Outcome = 'semantic-rejection'; FirstErrorOnly = $true
            File = 'zlib-rs\src\inflate\type_dispatch.rs'
            From = '                    bits: 9,'
            To = '                    bits: 8,'
            Diagnostic = 'postcondition not satisfied'; Location = 'type_dispatch.rs'
        },
        @{
            Name = 'wrong-stored-type-transition'; Outcome = 'semantic-rejection'; FirstErrorOnly = $true
            File = 'zlib-rs\src\inflate\type_dispatch.rs'
            From = "            0b00 => TypeAction::Advance {`n                next: Mode::Stored,"
            To = "            0b00 => TypeAction::Advance {`n                next: Mode::Table,"
            Diagnostic = 'postcondition not satisfied'; Location = 'type_dispatch.rs'
        },
        @{
            Name = 'wrong-terminal-publication'; Outcome = 'semantic-rejection'; FirstErrorOnly = $true
            File = 'zlib-rs\src\inflate\control_state.rs'
            From = '        self.publish_dispatch(Mode::Done, ReturnCode::StreamEnd)'
            To = '        self.publish_dispatch(Mode::Length, ReturnCode::StreamEnd)'
            Diagnostic = 'postcondition not satisfied'; Location = 'control_state.rs'
        },
        @{
            Name = 'cleared-resupplied-cache'; Outcome = 'semantic-rejection'; FirstErrorOnly = $true
            File = 'zlib-rs\src\inflate\supplied_io.rs'
            From = "                permission,`n            );"
            To = "                permission,`n            );`n            self.bit_reader.init_bits();"
            Diagnostic = 'postcondition not satisfied'; Location = 'supplied_io.rs'
        },
        @{
            Name = 'missing-output-swap'; Outcome = 'semantic-rejection'; FirstErrorOnly = $true
            File = 'zlib-rs\src\inflate\supplied_io.rs'
            From = '        core::mem::swap(&mut self.writer, &mut writer);'
            To = '        let _ = &mut self.writer;'
            Diagnostic = 'postcondition not satisfied'; Location = 'supplied_io.rs'
        }
    )
}
if ($StoredDecoderSchedules) {
    $cases = @($cases | Where-Object { $_.Name -notin @('wrong-fixed-root', 'wrong-stored-type-transition') })
    $cases += @(
        @{
            Name = 'premature-header-completion'; Outcome = 'semantic-rejection'; FirstErrorOnly = $true
            File = 'verus\experiments\stored_decoder_state_cases.rs'
            From = '        positive_offers(offers@) >= 4 ==> result.0 == 4,'
            To = '        positive_offers(offers@) >= 3 ==> result.0 == 4,'
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_decoder_state_cases.rs'
        },
        @{
            Name = 'wrong-scheduled-payload-prefix'; Outcome = 'semantic-rejection'; FirstErrorOnly = $true
            File = 'verus\experiments\stored_decoder_state_cases.rs'
            From = '        final(state).writer.bytes() == old(state).writer.bytes() + permission@.values(start@, offered as nat),'
            To = '        final(state).writer.bytes() == permission@.values(start@, offered as nat) + old(state).writer.bytes(),'
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_decoder_state_cases.rs'
        }
    )
}
if ($StoredDecoderIo) {
    $cases = @($cases | Where-Object { $_.Name -notin @('premature-header-completion', 'wrong-scheduled-payload-prefix') })
    $cases += @(
        @{
            Name = 'lost-stream-retired-owners'; Outcome = 'semantic-rejection'; FirstErrorOnly = $true
            File = 'verus\experiments\stored_output_schedule_cases.rs'
            From = "        retired.append(&mut part);`n        outputs = remaining;`n        last = is_last;"
            To = "        retired = part;`n        outputs = remaining;`n        last = is_last;"
            Diagnostic = 'assertion failed'; Location = 'stored_output_schedule_cases.rs'
        },
        @{
            Name = 'wrong-history-output-prefix'; Outcome = 'semantic-rejection'; FirstErrorOnly = $true
            File = 'verus\experiments\stored_output_schedule_cases.rs'
            From = '        output_bytes(result.2@) + final(state).writer.bytes() == old(state).writer.bytes() + accepted@,'
            To = '        output_bytes(result.2@) + final(state).writer.bytes() == accepted@ + old(state).writer.bytes(),'
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_output_schedule_cases.rs'
        }
    )
}
if ($StoredDecoderCalls) {
    $cases = @($cases | Where-Object { $_.Name -notin @('lost-stream-retired-owners', 'wrong-history-output-prefix') })
    $cache = $cases | Where-Object Name -EQ 'cleared-resupplied-cache'
    $cache.From = "            self.bit_reader.update_slice(`n                ptr,`n                len,`n                #[cfg(verus_keep_ghost)]`n                start,`n                #[cfg(verus_keep_ghost)]`n                permission,`n            );"
    $cache.To = $cache.From + "`n            self.bit_reader.init_bits();"
    $cases += @(
        @{
            Name = 'wrong-call-finish-policy'; Outcome = 'semantic-rejection'; FirstErrorOnly = $true
            File = 'zlib-rs\src\inflate\stream_accounting.rs'
            From = "        ReturnCode::BufError`n    } else {`n        code"
            To = "        ReturnCode::Ok`n    } else {`n        code"
            Diagnostic = 'postcondition not satisfied'; Location = 'stream_accounting.rs'
        },
        @{
            Name = 'missing-output-history-prefix'; Outcome = 'semantic-rejection'; FirstErrorOnly = $true
            File = 'zlib-rs\src\inflate\control_state.rs'
            From = '            .append_without_checksum(&self.writer.filled()[..written]);'
            To = '            .append_without_checksum(&self.writer.filled()[..0]);'
            Diagnostic = 'postcondition not satisfied'; Location = 'control_state.rs'
        }
    )
}
if ($StoredDecoderCallIo) {
    $cases = @($cases | Where-Object { $_.Name -notin @('missing-output-swap', 'wrong-call-finish-policy') })
    $cases += @(
        @{
            Name = 'wrong-stored-yield-publication'; Outcome = 'semantic-rejection'; FirstErrorOnly = $true
            File = 'zlib-rs\src\inflate\stored_dispatch.rs'
            From = "                let result = self.inflate_leave(ReturnCode::Ok);`n                StoredStep::Return(self.publish_dispatch(mode, result))"
            To = "                let result = self.inflate_leave(ReturnCode::Ok);`n                StoredStep::Return(self.publish_dispatch(Mode::Bad, result))"
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_dispatch.rs'
        },
        @{
            Name = 'lost-call-schedule-progress'; Outcome = 'semantic-rejection'; FirstErrorOnly = $true
            File = 'verus\experiments\stored_output_schedule_cases.rs'
            From = "        consumed += copied;`n    }`n    proof {`n        assert(done);"
            To = "        consumed += 0;`n    }`n    proof {`n        assert(done);"
            Diagnostic = 'invariant not satisfied at end of loop'; Location = 'stored_output_schedule_cases.rs'
        }
    )
}
if ($StoredDecoderFrames) {
    $cases = @($cases | Where-Object { $_.Name -notin @('wrong-stored-yield-publication', 'missing-output-history-prefix') })
    $cases += @(
        @{
            Name = 'wrong-frame-body-pointer'; Outcome = 'semantic-rejection'; FirstErrorOnly = $true
            File = 'verus\experiments\stored_output_schedule_cases.rs'
            From = "    let next = ptr.wrapping_add(1);`n    let (tag_writer, retired, unused, final_in, final_out) = supplied_body_calls("
            To = "    let next = ptr.wrapping_add(0);`n    let (tag_writer, retired, unused, final_in, final_out) = supplied_body_calls("
            Diagnostic = 'precondition not satisfied'; Location = 'stored_output_schedule_cases.rs'
        },
        @{
            Name = 'false-nonfinal-completion'; Outcome = 'semantic-rejection'; FirstErrorOnly = $true
            File = 'verus\experiments\stored_decoder_state_cases.rs'
            From = "`n                state.publish_dispatch(Mode::TypeDo, crate::ReturnCode::Ok)"
            To = "`n                state.publish_dispatch(Mode::Done, crate::ReturnCode::Ok)"
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_decoder_state_cases.rs'
        }
    )
}
if ($StoredDecoderHistory) {
    $cases = @($cases | Where-Object { $_.Name -notin @('wrong-frame-body-pointer', 'false-nonfinal-completion') })
    $cases += @(
        @{
            Name = 'lost-crossing-resume-pointer'; Outcome = 'semantic-rejection'; FirstErrorOnly = $true
            File = 'verus\experiments\stored_output_schedule_cases.rs'
            From = '    let next = ptr.wrapping_add(4 + copied);'
            To = '    let next = ptr.wrapping_add(4);'
            Diagnostic = 'precondition not satisfied'; Location = 'stored_output_schedule_cases.rs'
        },
        @{
            Name = 'false-type-starvation-completion'; Outcome = 'semantic-rejection'; FirstErrorOnly = $true
            File = 'zlib-rs\src\inflate\type_dispatch.rs'
            From = '                TypeStep::Return(self.publish_dispatch(Mode::TypeDo, ReturnCode::Ok))'
            To = '                TypeStep::Return(self.publish_dispatch(Mode::Done, ReturnCode::Ok))'
            Diagnostic = 'postcondition not satisfied'; Location = 'type_dispatch.rs'
        }
    )
}
if ($StoredDecoderController) {
    $cases += @(
        @{
            Name = 'wrong-controller-continuation'; Outcome = 'semantic-rejection'; FirstErrorOnly = $true
            File = 'zlib-rs\src\inflate\stored_dispatch.rs'
            From = '                        step => return step,'
            To = '                        step => return match step { TypeStep::Next(Mode::Check) => TypeStep::Next(Mode::Table), other => other },'
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_dispatch.rs'
        },
        @{
            Name = 'wrong-stored-tree-resumption'; Outcome = 'semantic-rejection'; FirstErrorOnly = $true
            File = 'zlib-rs\src\inflate\stored_dispatch.rs'
            From = '                StoredStep::Return(self.publish_dispatch(Mode::CopyBlock, result))'
            To = '                StoredStep::Return(self.publish_dispatch(Mode::Stored, result))'
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_dispatch.rs'
        }
    )
}
if ($StoredDecoderTerminal) {
    $cases += @{
        Name = 'wrong-complete-history-entry'; Outcome = 'semantic-rejection'; FirstErrorOnly = $true
        File = 'verus\experiments\stored_decoder_state_cases.rs'
        From = "    let step = state.dispatch_stored_modes(Mode::TypeDo);`n    assert(matches!(step, type_dispatch::TypeStep::Next(Mode::Check)));"
        To = "    let step = state.dispatch_stored_modes(Mode::CopyBlock);`n    assert(matches!(step, type_dispatch::TypeStep::Next(Mode::Check)));"
        Diagnostic = 'assertion failed'; Location = 'stored_decoder_state_cases.rs'
    }
}
if ($StoredDecoderCrossPhase) {
    $cases += @(
        @{
            Name = 'wrong-frame-prefix-entry'; Outcome = 'semantic-rejection'; FirstErrorOnly = $true
            File = 'verus\experiments\stored_decoder_state_cases.rs'
            From = "    let step = state.dispatch_stored_modes(Mode::TypeDo);`n    proof {`n        state.bit_reader.input_frame();`n        state.writer.storage_len();`n        let copied = frame_prefix_output"
            To = "    let step = state.dispatch_stored_modes(Mode::CopyBlock);`n    proof {`n        state.bit_reader.input_frame();`n        state.writer.storage_len();`n        let copied = frame_prefix_output"
            Diagnostic = 'assertion failed'; Location = 'stored_decoder_state_cases.rs'
        },
        @{
            Name = 'lost-cross-phase-final-offer'; Outcome = 'semantic-rejection'; FirstErrorOnly = $true
            File = 'verus\experiments\stored_output_schedule_cases.rs'
            From = '    while outputs.len() > 0 && consumed < length'
            To = '    while outputs.len() > 1 && consumed < length'
            Diagnostic = 'assertion failed'; Location = 'stored_output_schedule_cases.rs'
        }
    )
}
if ($StoredDecoderCrossPhaseHistory) {
    $cases += @{
        Name = 'lost-cross-phase-history-progress'; Outcome = 'semantic-rejection'; FirstErrorOnly = $true
        File = 'verus\experiments\stored_output_schedule_cases.rs'
        From = "        consumed += length;`n        produced += length - 5;"
        To = "        consumed += length - 1;`n        produced += length - 5;"
        Diagnostic = 'invariant not satisfied at end of loop body'; Location = 'stored_output_schedule_cases.rs'
    }
}
if ($StoredDecoderCrossFrame) {
    $cases += @{
        Name = 'lost-cross-frame-final-offer'; Outcome = 'semantic-rejection'; FirstErrorOnly = $true
        File = 'verus\experiments\stored_output_schedule_cases.rs'
        From = "    while outputs.len() > 0 && consumed < len`n"
        To = "    while outputs.len() > 1 && consumed < len`n"
        Diagnostic = 'assertion failed'; Location = 'stored_output_schedule_cases.rs'
    }
}
if ($StoredDecoderConstruction) {
    $cases += @(
        @{
            Name = 'lost-raw-head-normalization'; Outcome = 'semantic-rejection'; FirstErrorOnly = $true
            File = 'zlib-rs\src\inflate\supplied_io.rs'
            From = '    if matches!(*mode, Mode::Type) || (wrap == 0 && matches!(*mode, Mode::Head)) {'
            To = '    if matches!(*mode, Mode::Type) {'
            Diagnostic = 'postcondition not satisfied'; Location = 'supplied_io.rs'
        },
        @{
            Name = 'wrong-constructor-initial-total'; Outcome = 'semantic-rejection'; FirstErrorOnly = $true
            File = 'zlib-rs\src\inflate\state.rs'
            From = '            total: 0,'
            To = '            total: 1,'
            Diagnostic = 'postcondition not satisfied'; Location = 'state.rs'
        }
    )
}
if ($StoredDecoderRecycling) {
    $cases += @(
        @{
            Name = 'lost-recycled-final-byte'; Outcome = 'semantic-rejection'; FirstErrorOnly = $true
            File = 'verus\experiments\stored_output_schedule_cases.rs'
            From = "    while consumed < len`n"
            To = "    while consumed < len - 1`n"
            Diagnostic = 'assertion failed'; Location = 'stored_output_schedule_cases.rs'
        },
        @{
            Name = 'wrong-retired-writer'; Outcome = 'semantic-rejection'; FirstErrorOnly = $true
            File = 'verus\experiments\stored_decoder_state_cases.rs'
            From = "    let previous = state.writer;`n    let retained = State {"
            To = "    let previous = Writer::new(&mut []);`n    let retained = State {"
            Diagnostic = 'postcondition not satisfied'; Location = 'stored_decoder_state_cases.rs'
        }
    )
}
foreach ($case in $cases) {
    $case.From = $case.From.Replace("`r`n", "`n")
    $case.To = $case.To.Replace("`r`n", "`n")
    $text = [IO.File]::ReadAllText(
        (Join-Path (Join-Path $AcceptanceDirectory 'source') $case.File)).Replace("`r`n", "`n")
    if ($case.From -ceq $case.To -or
        [regex]::Matches($text, [regex]::Escape($case.From)).Count -ne 1) {
        throw "Expected one changed mutation anchor before running controls: $($case.Name)"
    }
}
$results = foreach ($case in $cases) {
    if ($case.From -ceq $case.To) { throw "Control mutation is unchanged: $($case.Name)" }
    $directory = Join-Path $EvidenceDirectory $case.Name
    New-Item -ItemType Directory -Path $directory | Out-Null
    $source = Join-Path $directory 'source'
    Copy-Item -LiteralPath (Join-Path $AcceptanceDirectory 'source') -Destination $source -Recurse
    $file = Join-Path $source $case.File
    $text = [IO.File]::ReadAllText($file).Replace("`r`n", "`n")
    if ([regex]::Matches($text, [regex]::Escape($case.From)).Count -ne 1) {
        throw "Expected one exact mutation anchor: $($case.Name)"
    }
    [IO.File]::WriteAllText($file, $text.Replace($case.From, $case.To))
    $inventory = @($inputs | ForEach-Object {
        $hash = (Get-FileHash -LiteralPath (Join-Path $source $_.path)).Hash
        if ($_.path -ne $case.File -and $hash -ne $_.sha256) {
            throw "Unrelated source changed: $($case.Name) $($_.path)"
        }
        [ordered]@{ path = $_.path; sha256 = $hash }
    })
    $inventory | ConvertTo-Json -Depth 3 | Set-Content -LiteralPath (Join-Path $directory 'inputs.json')
    $controlRlimit = if ($case.Rlimit) { [int]$case.Rlimit } else { [int]$acceptance.rlimit }
    $arguments = @((Join-Path $source 'verus\lib.rs'), '--no-cheating', '--output-json',
        '--edition=2021', '--num-threads', '2', '--rlimit', $controlRlimit.ToString(),
        '--target', $acceptance.target)
    if ($acceptance.cpu_dispatch) { $arguments += @('--cfg', 'feature="std"') }
    if ($case.FirstErrorOnly) { $arguments += @('--multiple-errors', '0') }
    $stdout = Join-Path $directory 'stdout.log'
    $stderr = Join-Path $directory 'stderr.log'
    & $verifier[0].path @arguments 1> $stdout 2> $stderr
    $code = $LASTEXITCODE
    $result = $null
    if ($case.Outcome -ne 'borrow-rejection') {
        $result = (Get-Content -LiteralPath $stdout -Raw | ConvertFrom-Json).'verification-results'
    }
    $diagnostic = [IO.File]::ReadAllText($stderr)
    if ($case.Outcome -eq 'borrow-rejection') {
        if ($code -eq 0 -or -not $diagnostic.Contains($case.Diagnostic) -or
            -not $diagnostic.Contains($case.Location) -or $diagnostic -notmatch 'error\[E\d+\]' -or
            $diagnostic -match 'resource limit|not supported') {
            throw "Expected Rust borrow rejection missing: $($case.Name)"
        }
    } else {
        if (-not $result.'is-verifying-entire-crate' -or $result.'encountered-vir-error' -or
            $diagnostic -match 'error\[E\d+\]|resource limit|not supported') {
            throw "Not an unrestricted semantic result: $($case.Name)"
        }
        if ($case.Outcome -eq 'verified') {
            if ($code -ne 0 -or $result.errors -ne 0 -or
                $result.verified -ne ($baseline.verified + [int]$case.VerifiedDelta)) {
                throw "Equivalent control failed: $($case.Name)"
            }
        } elseif ($code -eq 0 -or $result.errors -lt 1 -or
            -not $diagnostic.Contains($case.Diagnostic) -or -not $diagnostic.Contains($case.Location)) {
            throw "Expected semantic failure missing: $($case.Name)"
        }
    }
    foreach ($entry in $inventory) {
        if ((Get-FileHash -LiteralPath (Join-Path $source $entry.path)).Hash -ne $entry.sha256) {
            throw "Control source changed during verification: $($case.Name) $($entry.path)"
        }
    }
    [ordered]@{
        name = $case.Name; outcome = $case.Outcome; changed_file = $case.File
        arguments = $arguments; exit = $code
        verified = $result.verified; errors = $result.errors
        stdout_sha256 = (Get-FileHash -LiteralPath $stdout).Hash
        stderr_sha256 = (Get-FileHash -LiteralPath $stderr).Hash
    }
}
foreach ($tool in $acceptance.tool_files) {
    if ((Get-FileHash -LiteralPath $tool.path).Hash -ne $tool.sha256) {
        throw "Candidate tool changed during controls: $($tool.path)"
    }
}
if ((Get-FileHash -LiteralPath $Solver).Hash -ne $acceptance.solver_sha256) {
    throw 'Solver changed during controls'
}
if ((Get-FileHash -LiteralPath $PSCommandPath).Hash -ne $runnerHash) {
    throw 'Control runner changed during verification'
}
[ordered]@{
    scope = "$($cases.Count) selected full-context controls of the local candidate; not whole-library verification"
    acceptance = $AcceptanceDirectory
    acceptance_sha256 = (Get-FileHash -LiteralPath (Join-Path $AcceptanceDirectory 'results.json')).Hash
    target = $acceptance.target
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
    runner_sha256 = $runnerHash
    cases = @($results)
} | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath (Join-Path $EvidenceDirectory 'results.json')
$results | ForEach-Object { "$($_.name): $($_.outcome) (verified=$($_.verified), errors=$($_.errors))" }
exit 0
