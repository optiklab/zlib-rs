param(
    [string]$EvidenceDirectory,
    [string[]]$Controls = @(),
    [ValidateSet('x86_64-pc-windows-msvc', 'i686-pc-windows-msvc')]
    [string]$Target = 'x86_64-pc-windows-msvc'
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$env:CARGO_BUILD_TARGET = $Target
function Test-NonsemanticFailure([string]$Output) {
    if ($Output -match 'error\[E\d+\]|resource limit|could not execute') { return $true }
    $knownCloneWarning = 'warning: Verus does not currently support autoderive Clone impl when the clone is not a copy; continuing, but without adding a specification for the derived Clone impl'
    foreach ($line in ($Output -split '\r?\n')) {
        if ($line.Contains('Verus does not currently support') -and $line -ne $knownCloneWarning) {
            return $true
        }
    }
    return $false
}

$root = Split-Path $PSScriptRoot -Parent
if (-not $EvidenceDirectory) {
    $EvidenceDirectory = Join-Path $PSScriptRoot ("target\controls-" + [guid]::NewGuid().ToString('N'))
}
$EvidenceDirectory = [IO.Path]::GetFullPath($EvidenceDirectory)
if (Test-Path -LiteralPath $EvidenceDirectory) {
    throw "Controls require a new evidence directory: $EvidenceDirectory"
}
New-Item -ItemType Directory -Path $EvidenceDirectory | Out-Null
$build = Join-Path $EvidenceDirectory 'dependency-build'

$files = @(
    'proofs\output_count.rs',
    'zlib-rs\src\inflate\output_count.rs',
    'proofs\input_count.rs',
    'zlib-rs\src\inflate\input_count.rs',
    'zlib-rs\src\inflate\wrapper_word.rs', 'specs\wrapper_word.rs', 'proofs\wrapper_word.rs',
    'libz-rs-sys\tests\gzip_header.rs',
    'zlib-rs\src\inflate\gzip_header.rs', 'specs\gzip_header.rs', 'proofs\gzip_header.rs',
    'libz-rs-sys\tests\zlib_header.rs',
    'zlib-rs\src\inflate\zlib_header.rs', 'specs\zlib_header.rs', 'proofs\zlib_header.rs',
    'zlib-rs\src\inflate\block_start.rs', 'specs\block_start.rs', 'proofs\block_start.rs',
    'zlib-rs\src\inflate\stored_copy.rs',
    'zlib-rs\src\inflate\stored_start.rs', 'specs\stored_start.rs', 'proofs\stored_start.rs',
    'zlib-rs\src\deflate\stored_frame.rs',
    'specs\stored_block.rs', 'specs\stored_length.rs', 'proofs\stored_block.rs',
    'zlib-rs\src\deflate\stored_block.rs', 'zlib-rs\src\inflate\stored_length.rs',
    'zlib-rs\src\deflate\algorithm\stored.rs',
    'proofs\reader_state.rs',
    'specs\header_tables.rs',
    'specs\header_transition.rs',
    'specs\payload_root.rs',
    'proofs\payload_root.rs',
    'zlib-rs\src\inflate\payload_root.rs',
    'specs\payload_child.rs',
    'proofs\payload_child.rs',
    'zlib-rs\src\inflate\payload_child.rs',
    'specs\payload_symbol.rs',
    'proofs\payload_symbol.rs',
    'zlib-rs\src\inflate\payload_symbol.rs',
    'specs\payload_decode.rs',
    'proofs\payload_decode.rs',
    'zlib-rs\src\inflate\payload_decode.rs',
    'specs\payload_state.rs',
    'proofs\payload_state.rs',
    'zlib-rs\src\inflate\payload_state.rs',
    'specs\payload_extra.rs',
    'proofs\payload_extra.rs',
    'zlib-rs\src\inflate\payload_extra.rs',
    'specs\payload_distance.rs',
    'proofs\payload_distance.rs',
    'zlib-rs\src\inflate\payload_distance.rs',
    'specs\payload_distance_extra.rs',
    'proofs\payload_distance_extra.rs',
    'zlib-rs\src\inflate\payload_distance_extra.rs',
    'specs\payload_match.rs',
    'proofs\payload_match.rs',
    'zlib-rs\src\inflate\payload_match.rs',
    'specs\literal_output.rs',
    'proofs\literal_output.rs',
    'zlib-rs\src\inflate\literal_output.rs',
    'specs\match_copy.rs',
    'proofs\match_copy.rs',
    'zlib-rs\src\inflate\match_copy.rs',
    'proofs\match_append.rs',
    'zlib-rs\src\inflate\match_append.rs',
    'proofs\match_progress.rs',
    'zlib-rs\src\inflate\match_progress.rs',
    'zlib-rs\src\inflate\match_fill.rs',
    'proofs\match_nonoverlap.rs',
    'zlib-rs\src\inflate\match_nonoverlap.rs',
    'specs\output_copy.rs',
    'proofs\output_copy.rs',
    'zlib-rs\src\inflate\output_copy.rs',
    'zlib-rs\src\inflate\output_append.rs',
    'specs\window_metadata.rs',
    'proofs\window_metadata.rs',
    'zlib-rs\src\inflate\window_metadata.rs',
    'specs\window_copy.rs',
    'proofs\window_copy.rs',
    'zlib-rs\src\inflate\window_copy.rs',
    'zlib-rs\src\inflate\window_append.rs',
    'zlib-rs\src\inflate\window.rs',
    'zlib-rs\src\inflate\writer.rs',
    'libz-rs-sys\tests\inflate_match.rs',
    'zlib-rs\src\inflate\header_tables.rs',
    'specs\capacity_bound.rs', 'proofs\capacity_bound.rs',
    'specs\group_closing.rs', 'proofs\group_closing.rs',
    'specs\closing_cost.rs', 'proofs\closing_cost.rs',
    'specs\histogram_cost.rs', 'proofs\histogram_cost.rs',
    'specs\constructor_cost.rs', 'proofs\constructor_cost.rs',
    'specs\constructor_table.rs', 'proofs\constructor_table.rs',
    'specs\constructor_pages.rs', 'proofs\constructor_pages.rs',
    'specs\page_source.rs', 'proofs\page_source.rs',
    'specs\table_pages.rs', 'proofs\table_pages.rs',
    'specs\subtable_coverage.rs', 'proofs\subtable_coverage.rs',
    'proofs\child_emission.rs',
    'specs\linked_table.rs', 'proofs\linked_table.rs',
    'zlib-rs\src\inflate\inffixed_tbl.rs',
    'specs\fixed_trees.rs', 'proofs\fixed_trees.rs',
    'specs\root_table.rs', 'proofs\root_table.rs',
    'specs\table_emission.rs', 'proofs\table_emission.rs',
    'zlib-rs\src\inflate\inftrees\emission.rs',
    'specs\table_preparation.rs', 'proofs\table_preparation.rs',
    'zlib-rs\src\inflate\inftrees\preparation.rs',
    'specs\dynamic_start.rs', 'proofs\dynamic_start.rs',
    'zlib-rs\src\inflate\inftrees\dynamic_resume.rs',
    'zlib-rs\src\inflate\inftrees\header_phase.rs',
    'zlib-rs\src\inflate\header_state.rs',
    'zlib-rs\src\inflate\inftrees\dynamic_start.rs',
    'zlib-rs\src\inflate\inftrees\dynamic_tables.rs',
    'verus\Cargo.toml', 'verus\Cargo.lock', 'verus\rust-toolchain.toml', 'verus\lib.rs',
    'zlib-rs\src\code.rs', 'zlib-rs\src\table_constants.rs',
    'specs\adler32.rs', 'proofs\adler32.rs',
    'zlib-rs\src\adler32\constants.rs', 'zlib-rs\src\adler32\short.rs',
    'zlib-rs\src\adler32\combine.rs', 'zlib-rs\src\adler32\generic.rs',
    'verus\crc32.rs', 'specs\crc32.rs', 'proofs\crc32.rs', 'proofs\crc_generator.rs',
    'proofs\crc_word.rs', 'zlib-rs\src\crc32.rs', 'zlib-rs\src\crc32\braid.rs',
    'specs\crc_word.rs', 'proofs\crc_word_seed.rs',
    'proofs\crc_word_bytes.rs', 'zlib-rs\src\crc32\word_bytes.rs',
    'specs\crc_word_stream.rs', 'proofs\crc_word_stream.rs',
    'zlib-rs\src\crc32\word_stream.rs',
    'proofs\crc_braid.rs', 'zlib-rs\src\crc32\braid_step.rs',
    'zlib-rs\src\crc32\braid_table.rs',
    'specs\crc_braid.rs', 'proofs\crc_braid_block.rs', 'zlib-rs\src\crc32\braid_block.rs',
    'proofs\crc_braid_stream.rs', 'zlib-rs\src\crc32\braid_stream.rs',
    'proofs\crc_braid_fragments.rs', 'zlib-rs\src\crc32\braid_fragments.rs',
    'proofs\encoder_prime.rs', 'zlib-rs\src\deflate\prime_bits.rs',
    'proofs\bit_flush.rs', 'zlib-rs\src\deflate\bit_flush.rs',
    'zlib-rs\src\deflate\bit_flush_tests.rs',
    'proofs\bit_append.rs', 'zlib-rs\src\deflate\bit_append.rs',
    'zlib-rs\src\deflate\bit_append_tests.rs',
    'proofs\bit_overflow.rs', 'zlib-rs\src\deflate\bit_overflow.rs',
    'zlib-rs\src\deflate\bit_overflow_tests.rs',
    'zlib-rs\src\deflate\bit_send.rs',
    'zlib-rs\src\deflate\bit_send_tests.rs',
    'zlib-rs\src\deflate\pending_state.rs',
    'zlib-rs\src\deflate\pending_storage.rs',
    'specs\pending.rs', 'proofs\pending.rs',
    'specs\encoder_code.rs', 'proofs\encoder_code.rs',
    'specs\encoder_tree.rs', 'proofs\encoder_tree.rs',
    'specs\encoder_heap.rs', 'proofs\encoder_heap.rs',
    'specs\encoder_heap_order.rs', 'proofs\encoder_heap_order.rs',
    'specs\encoder_heap_mass.rs', 'proofs\encoder_heap_mass.rs',
    'proofs\encoder_heap_remove.rs', 'zlib-rs\src\deflate\heap_operations_tests.rs',
    'zlib-rs\src\deflate\heap_remove.rs', 'zlib-rs\src\deflate\heap_parent.rs',
    'specs\encoder_heap_projection.rs', 'proofs\encoder_heap_projection.rs',
    'zlib-rs\src\deflate\heap_merge.rs', 'zlib-rs\src\deflate\heap_merge_tests.rs',
    'zlib-rs\src\deflate\heap_construct.rs', 'proofs\encoder_heap_construct.rs',
    'zlib-rs\src\deflate\heap_finish.rs',
    'specs\encoder_heap_archive.rs', 'proofs\encoder_heap_archive.rs',
    'specs\encoder_heap_inventory.rs', 'proofs\encoder_heap_inventory.rs',
    'specs\encoder_heap_frequency_order.rs', 'proofs\encoder_heap_frequency_order.rs',
    'specs\encoder_heap_initial.rs', 'proofs\encoder_heap_initial.rs',
    'specs\encoder_heap_padding.rs', 'proofs\encoder_heap_padding.rs',
    'specs\encoder_heap_preparation.rs', 'zlib-rs\src\deflate\heap_prepare.rs',
    'proofs\encoder_heap_build_ready.rs', 'zlib-rs\src\deflate\heap_build.rs',
    'proofs\encoder_length_completion_ready.rs', 'proofs\encoder_length_assignment_ready.rs',
    'zlib-rs\src\deflate\length_complete.rs',
    'zlib-rs\src\deflate\tree_finish.rs',
    'proofs\encoder_tree_entry_ready.rs', 'zlib-rs\src\deflate\tree_build.rs',
    'proofs\encoder_scan_frequency.rs', 'zlib-rs\src\deflate\tree_scan.rs',
    'zlib-rs\src\deflate\tree_scan_tests.rs',
    'zlib-rs\src\deflate\tree_frequencies.rs',
    'specs\encoder_tree_runs.rs', 'proofs\encoder_tree_runs.rs',
    'zlib-rs\src\deflate\tree_run.rs', 'zlib-rs\src\deflate\tree_run_tests.rs',
    'specs\encoder_tree_cursor.rs', 'proofs\encoder_tree_cursor.rs',
    'zlib-rs\src\deflate\tree_cursor.rs', 'zlib-rs\src\deflate\tree_cursor_tests.rs',
    'proofs\encoder_tally.rs', 'zlib-rs\src\deflate\tree_tally.rs',
    'zlib-rs\src\deflate\tree_tally_tests.rs',
    'specs\encoder_symbols.rs', 'proofs\encoder_symbols.rs', 'zlib-rs\src\deflate\symbol_buffer.rs',
    'zlib-rs\src\deflate\symbol_buffer_tests.rs', 'zlib-rs\src\deflate\sym_buf.rs',
    'zlib-rs\src\deflate\symbol_tally.rs',
    'zlib-rs\src\deflate\static_distance.rs', 'zlib-rs\src\deflate\trees_tbl.rs',
    'zlib-rs\src\deflate\match_tables.rs', 'zlib-rs\src\deflate\match_codes.rs',
    'zlib-rs\src\deflate\match_code_tests.rs', 'specs\encoder_match.rs', 'proofs\encoder_match.rs',
    'specs\encoder_match_words.rs', 'proofs\encoder_match_words.rs',
    'zlib-rs\src\deflate\match_words.rs', 'zlib-rs\src\deflate\fixed_block.rs',
    'zlib-rs\src\deflate\dynamic_block.rs',
    'zlib-rs\src\deflate\header_words.rs',
    'zlib-rs\src\deflate\header_token.rs',
    'zlib-rs\src\deflate\header_run.rs',
    'zlib-rs\src\deflate\header_tree.rs',
    'zlib-rs\src\deflate\header_counts.rs',
    'zlib-rs\src\deflate\header_prefix.rs',
    'zlib-rs\src\deflate\header_stream.rs', 'specs\encoder_header_stream.rs',
    'zlib-rs\src\deflate\dynamic_stream.rs', 'specs\encoder_dynamic_stream.rs',
    'zlib-rs\src\deflate\dynamic_frame.rs',
    'zlib-rs\src\deflate\fixed_frame.rs',
    'zlib-rs\src\deflate\match_prefix.rs', 'zlib-rs\src\deflate\compare256.rs',
    'zlib-rs\src\deflate\longest_match.rs',
    'zlib-rs\src\deflate\algorithm\rle.rs',
    'specs\encoder_match_prefix.rs', 'proofs\encoder_match_prefix.rs',
    'specs\encoder_payload.rs', 'proofs\encoder_payload.rs',
    'specs\encoder_header_prefix.rs',
    'proofs\encoder_header_prefix.rs',
    'zlib-rs\src\deflate\static_literal.rs', 'specs\encoder_fixed.rs',
    'proofs\encoder_fixed.rs',
    'zlib-rs\src\deflate\tree_extra.rs',
    'zlib-rs\src\deflate\static_tables.rs',
    'zlib-rs\src\deflate\static_tree_desc.rs', 'zlib-rs\src\deflate\tree_parameters.rs',
    'zlib-rs\src\deflate\tree_desc.rs', 'zlib-rs\src\deflate\tree_heap.rs',
    'zlib-rs\src\deflate\tree_sequence.rs', 'proofs\encoder_tree_sequence.rs',
    'zlib-rs\src\trace.rs',
    'zlib-rs\src\deflate\tree_header.rs',
    'zlib-rs\src\deflate\heap_build_tests.rs',
    'proofs\encoder_length_balance_floor.rs', 'proofs\encoder_length_strict_prefix.rs',
    'proofs\encoder_length_product_bounds.rs', 'proofs\encoder_length_rank_product.rs',
    'zlib-rs\src\deflate\heap_seed.rs', 'zlib-rs\src\deflate\heap_dummy.rs',
    'zlib-rs\src\deflate\heap_padding.rs', 'zlib-rs\src\deflate\heap_order.rs',
    'zlib-rs\src\deflate\heap_prepare_tests.rs',
    'specs\encoder_heap_lengths.rs', 'proofs\encoder_heap_lengths.rs',
    'specs\encoder_length_balance.rs', 'proofs\encoder_length_balance.rs',
    'specs\encoder_length_cost.rs', 'proofs\encoder_length_cost.rs',
    'specs\encoder_length_encoded_cost.rs', 'proofs\encoder_length_encoded_cost.rs',
    'proofs\encoder_length_cost_ready.rs', 'proofs\encoder_length_ready.rs',
    'specs\encoder_length_pipeline.rs',
    'specs\encoder_length_reassign.rs', 'proofs\encoder_length_reassign.rs',
    'zlib-rs\src\deflate\length_finish.rs', 'zlib-rs\src\deflate\length_finish_tests.rs',
    'zlib-rs\src\deflate\length_leaf.rs', 'zlib-rs\src\deflate\length_leaf_tests.rs',
    'zlib-rs\src\deflate\length_pipeline.rs', 'zlib-rs\src\deflate\length_pipeline_tests.rs',
    'zlib-rs\src\deflate\length_reassign.rs', 'zlib-rs\src\deflate\length_reassign_tests.rs',
    'specs\encoder_length_entry.rs', 'proofs\encoder_length_entry.rs',
    'specs\encoder_length_histogram.rs', 'proofs\encoder_length_histogram.rs',
    'specs\encoder_tree_weight.rs', 'proofs\encoder_tree_weight.rs',
    'zlib-rs\src\deflate\tree_length.rs', 'zlib-rs\src\deflate\tree_length_tests.rs',
    'zlib-rs\src\deflate\length_balance.rs', 'zlib-rs\src\deflate\length_balance_tests.rs',
    'zlib-rs\src\deflate\length_histogram.rs', 'zlib-rs\src\deflate\length_histogram_tests.rs',
    'zlib-rs\src\deflate\length_generate.rs',
    'zlib-rs\src\deflate\heap_sift.rs', 'zlib-rs\src\deflate\heap_sift_tests.rs',
    'zlib-rs\src\deflate\heap_init.rs', 'zlib-rs\src\deflate\heap_init_tests.rs',
    'zlib-rs\src\deflate\value.rs', 'zlib-rs\src\deflate\code_assign.rs',
    'zlib-rs\src\deflate\code_assign_tests.rs',
    'zlib-rs\src\deflate\code_bits.rs', 'zlib-rs\src\deflate\code_starts.rs',
    'zlib-rs\src\deflate\code_bits_tests.rs', 'zlib-rs\src\deflate\code_starts_tests.rs',
    'zlib-rs\src\deflate\pending.rs', 'zlib-rs\src\deflate\pending_tests.rs',
    'libz-rs-sys\tests\deflate_reset_pending.rs',
    'specs\block_header.rs', 'proofs\block_header.rs',
    'specs\encoder_block_cost.rs', 'proofs\encoder_block_cost.rs',
    'zlib-rs\src\deflate\block_cost.rs', 'zlib-rs\src\deflate\block_cost_tests.rs',
    'zlib-rs\src\deflate\block_header.rs', 'zlib-rs\src\deflate\block_header_tests.rs',
    'zlib-rs\src\deflate.rs', 'libz-rs-sys\tests\deflate_prime.rs',
    'zlib-rs\src\deflate\window_slide.rs',
    'zlib-rs\src\deflate\window_read.rs',
    'zlib-rs\src\deflate\window_cursor.rs',
    'zlib-rs\src\deflate\rle_token.rs',
    'zlib-rs\src\deflate\huff_token.rs',
    'zlib-rs\src\deflate\algorithm\huff.rs',
    'specs\encoder_history.rs',
    'proofs\encoder_history.rs',
    'specs\payload_history.rs', 'proofs\encoder_payload_history.rs',
    'proofs\encoder_fixed_history.rs',
    'zlib-rs\src\crc32\word.rs',
    'zlib-rs\src\crc32\constants.rs', 'zlib-rs\src\crc32\combine.rs',
    'zlib-rs\src\crc32\tables.rs', 'zlib-rs\src\crc32\byte.rs',
    'specs\bitreader.rs', 'proofs\bitreader.rs', 'specs\huffman.rs', 'proofs\huffman.rs',
    'proofs\canonical_intervals.rs',
    'proofs\huffman_decode.rs',
    'proofs\huffman_lookahead.rs',
    'specs\dynamic_header.rs', 'proofs\dynamic_header.rs',
    'specs\header_loop.rs', 'proofs\header_loop.rs',
    'specs\header_producer.rs', 'proofs\header_producer.rs',
    'zlib-rs\src\inflate\inftrees\header_start.rs',
    'zlib-rs\src\inflate\inftrees\header_loop.rs',
    'zlib-rs\src\inflate\header_lengths.rs',
    'zlib-rs\src\inflate\bitreader\sync_buffer.rs', 'zlib-rs\src\inflate\inftrees\slots.rs',
    'zlib-rs\src\inflate\bitreader\buffer.rs',
    'zlib-rs\src\inflate\inftrees.rs', 'zlib-rs\src\inflate\inftrees\histogram.rs',
    'zlib-rs\src\inflate\inftrees\analysis.rs', 'zlib-rs\src\inflate\inftrees\sorting.rs',
    'zlib-rs\src\inflate\inftrees\codes.rs', 'zlib-rs\src\inflate\inftrees\replicate.rs',
    'zlib-rs\src\inflate\inftrees\progress.rs', 'zlib-rs\src\inflate\inftrees\entries.rs',
    'zlib-rs\src\inflate\inftrees\lookahead.rs', 'zlib-rs\src\inflate\inftrees\layout.rs',
    'zlib-rs\src\lib.rs', 'zlib-rs\src\inflate.rs', 'zlib-rs\src\inflate\bitreader.rs',
    'libz-rs-sys\tests\inflate_sync.rs', 'libz-rs-sys\tests\dynamic_header.rs',
    'libz-rs-sys\tests\inflate_mark.rs',
    'Cargo.toml', 'zlib-rs\Cargo.toml',
    'verus\verify.ps1', 'verus\check-negative-controls.ps1'
)
$cases = @(
    @{
        Name = 'equivalent-output-settlement-written'
        File = 'zlib-rs\src\inflate\output_count.rs'
        Old = '    (next, written)'
        New = '    (next, written + 0)'
        Failure = $null
    },
    @{
        Name = 'wrong-output-settlement-double-count'
        File = 'zlib-rs\src\inflate\output_count.rs'
        Old = '    (next, written)'
        New = '    (next, filled)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-output-settlement-total'
        File = 'zlib-rs\src\inflate\output_count.rs'
        Old = '    (next, written)'
        New = '    (current, written)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-output-settlement-checkpoint'
        File = 'zlib-rs\src\inflate\output_count.rs'
        Old = '    (next, capacity - filled)'
        New = '    (next, capacity)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-output-count-identity'
        File = 'zlib-rs\src\inflate\output_count.rs'
        Old = "    result`r`n}"
        New = "    result + 0`r`n}"
        Failure = $null
    },
    @{
        Name = 'equivalent-output-count-zero'
        File = 'zlib-rs\src\inflate\output_count.rs'
        Old = "    result`r`n}"
        New = "    if written == 0 { current } else { result }`r`n}"
        Failure = $null
    },
    @{
        Name = 'wrong-output-count-unchanged'
        File = 'zlib-rs\src\inflate\output_count.rs'
        Old = "    result`r`n}"
        New = "    current`r`n}"
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-output-count-extra-byte'
        File = 'zlib-rs\src\inflate\output_count.rs'
        Old = "    result`r`n}"
        New = "    result.wrapping_add(1)`r`n}"
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-output-count-checked-increment'
        File = 'zlib-rs\src\inflate\output_count.rs'
        Old = "    result`r`n}"
        New = "    current + written`r`n}"
        Failure = 'possible arithmetic underflow/overflow'
    },
    @{
        Name = 'wrong-output-count-append'
        File = 'proofs\output_count.rs'
        Old = 'next as nat == (total + written as nat) % (usize::MAX as nat + 1),'
        New = 'next as nat == (total + written as nat + 1) % (usize::MAX as nat + 1),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-output-count-length-projection'
        File = 'proofs\output_count.rs'
        Old = 'ensures current as nat % 4294967296 == total % 4294967296,'
        New = 'ensures current as nat % 4294967296 == (total + 1) % 4294967296,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-wrapper-reader-refill'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = 'buffer::fill_from_slice(word, count, input, 32);'
        New = 'buffer::fill_from_slice(word, count, input, 16 + 16);'
        Failure = $null
    },
    @{
        Name = 'equivalent-wrapper-reader-identifier'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '    (advanced, true)'
        New = '    (advanced + 0, true)'
        Failure = $null
    },
    @{
        Name = 'equivalent-wrapper-reader-length'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = 'if validate && !length_matches(*word, total) {'
        New = 'if !length_matches(*word, total) && validate {'
        Failure = $null
    },
    @{
        Name = 'wrong-wrapper-reader-identifier-exhaustion'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = 'return (advanced, false);'
        New = 'return (advanced, true);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-wrapper-reader-identifier-frame'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = 'return (advanced, false);'
        New = '*identifier = 0; return (advanced, false);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-wrapper-reader-identifier-consumption'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '    (advanced, true)'
        New = '    (0, true)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-wrapper-reader-identifier-decode'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '    read_identifier(word, count, identifier);'
        New = '    buffer::reset_bits(word, count);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-wrapper-reader-identifier-paired-order'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '    read_identifier(word, count, identifier);'
        New = '    *identifier = *word as u32; buffer::reset_bits(word, count);'
        Additional = @(@{
            File = 'specs\wrapper_word.rs'
            Old = 'Some(decode(crate::bit_specs::low_first_value(source.take(32)) as u32))'
            New = 'Some(crate::bit_specs::low_first_value(source.take(32)) as u32)'
        })
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\wrapper_word.rs'
    },
    @{
        Name = 'wrong-wrapper-reader-length-exhaustion'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = 'return (advanced, LengthOutcome::NeedInput);'
        New = 'return (advanced, LengthOutcome::Complete);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-wrapper-reader-length-mismatch'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = 'if validate && !length_matches(*word, total) {'
        New = 'if false && !length_matches(*word, total) {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-wrapper-reader-length-disabled-validation'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = 'if validate && !length_matches(*word, total) {'
        New = 'if !length_matches(*word, total) {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-wrapper-reader-length-error-frame'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = 'return (advanced, LengthOutcome::InvalidLength);'
        New = 'buffer::reset_bits(word, count); return (advanced, LengthOutcome::InvalidLength);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-wrapper-reader-length-success-reset'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = "    buffer::reset_bits(word, count);`n    (advanced, LengthOutcome::Complete)"
        New = '    (advanced, LengthOutcome::Complete)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-wrapper-reader-length-consumption'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '    (advanced, LengthOutcome::Complete)'
        New = '    (0, LengthOutcome::Complete)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-wrapper-reader-length-paired-validation'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = 'if validate && !length_matches(*word, total) {'
        New = 'if !length_matches(*word, total) {'
        Additional = @(@{
            File = 'specs\wrapper_word.rs'
            Old = 'else if validate && !length_matches('
            New = 'else if !length_matches('
        })
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\wrapper_word.rs'
    },
    @{
        Name = 'equivalent-input-count-chunking'
        File = 'proofs\input_count.rs'
        Old = '== (total + first + second) % (c_ulong::MAX as nat + 1),'
        New = '== (second + first + total) % (c_ulong::MAX as nat + 1),'
        Failure = $null
    },
    @{
        Name = 'wrong-input-count-append'
        File = 'proofs\input_count.rs'
        Old = 'next as nat == (total + consumed as nat) % (c_ulong::MAX as nat + 1),'
        New = 'next as nat == (total + consumed as nat + 1) % (c_ulong::MAX as nat + 1),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-input-count-chunking'
        File = 'proofs\input_count.rs'
        Old = '== (total + first + second) % (c_ulong::MAX as nat + 1),'
        New = '== (total + first) % (c_ulong::MAX as nat + 1),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-input-count-identity'
        File = 'zlib-rs\src\inflate\input_count.rs'
        Old = '    result'
        New = '    result + 0'
        Failure = $null
    },
    @{
        Name = 'equivalent-input-count-zero'
        File = 'zlib-rs\src\inflate\input_count.rs'
        Old = '    result'
        New = '    if consumed == 0 { current } else { result }'
        Failure = $null
    },
    @{
        Name = 'wrong-input-count-zero'
        File = 'zlib-rs\src\inflate\input_count.rs'
        Old = '    result'
        New = '    0'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-input-count-unchanged'
        File = 'zlib-rs\src\inflate\input_count.rs'
        Old = '    result'
        New = '    current'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-input-count-extra-byte'
        File = 'zlib-rs\src\inflate\input_count.rs'
        Old = '    result'
        New = '    result.wrapping_add(1)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-input-count-replaced'
        File = 'zlib-rs\src\inflate\input_count.rs'
        Old = '    result'
        New = '    consumed as c_ulong'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-input-count-checked-increment'
        File = 'zlib-rs\src\inflate\input_count.rs'
        Old = '    result'
        New = '    current + consumed as c_ulong'
        Failure = 'possible arithmetic underflow/overflow'
    },
    @{
        Name = 'equivalent-wrapper-length-equality'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '    word as u32 == total as u32'
        New = '    !(word as u32 != total as u32)'
        Failure = $null
    },
    @{
        Name = 'equivalent-wrapper-length-symmetric'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '    word as u32 == total as u32'
        New = '    total as u32 == word as u32'
        Failure = $null
    },
    @{
        Name = 'equivalent-wrapper-length-paired-symmetric'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '    word as u32 == total as u32'
        New = '    total as u32 == word as u32'
        Additional = @(
            @{
                File = 'specs\wrapper_word.rs'
                Old = 'word as nat % 4294967296 == total as nat % 4294967296'
                New = 'total as nat % 4294967296 == word as nat % 4294967296'
            }
        )
        Failure = $null
    },
    @{
        Name = 'wrong-wrapper-length-inverted'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '    word as u32 == total as u32'
        New = '    word as u32 != total as u32'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-wrapper-length-truncated'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '    word as u32 == total as u32'
        New = '    word as u16 == total as u16'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-wrapper-length-full-word'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '    word as u32 == total as u32'
        New = '    word == total as u32 as u64'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-wrapper-length-network-order'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '    word as u32 == total as u32'
        New = '    zswap32(word as u32) == total as u32'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-wrapper-length-always-accept'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '    word as u32 == total as u32'
        New = '    true'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-wrapper-length-upper-half'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '    word as u32 == total as u32'
        New = '    (word >> 32) as u32 == total as u32'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-wrapper-length-paired-inverted'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '    word as u32 == total as u32'
        New = '    word as u32 != total as u32'
        Additional = @(
            @{
                File = 'specs\wrapper_word.rs'
                Old = 'word as nat % 4294967296 == total as nat % 4294967296'
                New = 'word as nat % 4294967296 != total as nat % 4294967296'
            }
        )
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\wrapper_word.rs'
    },
    @{
        Name = 'equivalent-wrapper-trailer-zero-test'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '    if flags != 0 {'
        New = '    if !(flags == 0) {'
        Failure = $null
    },
    @{
        Name = 'equivalent-wrapper-trailer-signed-test'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '    if flags != 0 {'
        New = '    if flags < 0 || flags > 0 {'
        Failure = $null
    },
    @{
        Name = 'equivalent-wrapper-trailer-paired-branches'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = "    if flags != 0 {`n        word as u32`n    } else {`n        zswap32(word as u32)`n    }"
        New = "    if flags == 0 {`n        zswap32(word as u32)`n    } else {`n        word as u32`n    }"
        Additional = @(
            @{
                File = 'specs\wrapper_word.rs'
                Old = 'if flags == 0 { decode(word as u32) } else { word as u32 }'
                New = 'if flags != 0 { word as u32 } else { decode(word as u32) }'
            }
        )
        Failure = $null
    },
    @{
        Name = 'wrong-wrapper-trailer-reversed-family'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '    if flags != 0 {'
        New = '    if flags == 0 {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-wrapper-trailer-signed-family'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '    if flags != 0 {'
        New = '    if flags > 0 {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-wrapper-trailer-gzip-order'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '        word as u32'
        New = '        zswap32(word as u32)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-wrapper-trailer-zlib-order'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '        zswap32(word as u32)'
        New = '        word as u32'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-wrapper-trailer-upper-half'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '        word as u32'
        New = '        (word >> 32) as u32'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-wrapper-trailer-zero'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '        word as u32'
        New = '        0'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-wrapper-trailer-truncated'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '        zswap32(word as u32)'
        New = '        zswap32(word as u16 as u32)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-wrapper-trailer-paired-signed-family'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '    if flags != 0 {'
        New = '    if flags > 0 {'
        Additional = @(
            @{
                File = 'specs\wrapper_word.rs'
                Old = 'if flags == 0 { decode(word as u32) } else { word as u32 }'
                New = 'if flags <= 0 { decode(word as u32) } else { word as u32 }'
            }
        )
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\wrapper_word.rs'
    },
    @{
        Name = 'equivalent-dictionary-word-zero'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '*identifier = zswap32(*word as u32);'
        New = 'if *word as u32 == 0 { *identifier = 0; } else { *identifier = zswap32(*word as u32); }'
        Failure = $null
    },
    @{
        Name = 'equivalent-dictionary-word-maximum'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '*identifier = zswap32(*word as u32);'
        New = 'if *word as u32 == u32::MAX { *identifier = u32::MAX; } else { *identifier = zswap32(*word as u32); }'
        Failure = $null
    },
    @{
        Name = 'equivalent-dictionary-word-temporary'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '*identifier = zswap32(*word as u32);'
        New = 'let decoded = zswap32(*word as u32); *identifier = decoded;'
        Failure = $null
    },
    @{
        Name = 'wrong-dictionary-word-order'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '*identifier = zswap32(*word as u32);'
        New = '*identifier = *word as u32;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-dictionary-word-upper-half'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '*identifier = zswap32(*word as u32);'
        New = '*identifier = zswap32((*word >> 32) as u32);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-dictionary-word-zero'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '*identifier = zswap32(*word as u32);'
        New = '*identifier = 0;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-dictionary-word-reset-word'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = "    }`n}`n`n#[inline]`n#[cfg_attr(verus_keep_ghost, verus_spec(result =>`n    requires *old(count) <= 64,"
        New = "    }`n    *word = 1;`n}`n`n#[inline]`n#[cfg_attr(verus_keep_ghost, verus_spec(result =>`n    requires *old(count) <= 64,"
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-dictionary-word-reset-count'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = "    }`n}`n`n#[inline]`n#[cfg_attr(verus_keep_ghost, verus_spec(result =>`n    requires *old(count) <= 64,"
        New = "    }`n    *count = 1;`n}`n`n#[inline]`n#[cfg_attr(verus_keep_ghost, verus_spec(result =>`n    requires *old(count) <= 64,"
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-dictionary-word-payload-frame'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '#[trigger] (bit_specs::buffered_bits(*old(word), *old(count)) + pending).skip(32)'
        New = '#[trigger] (bit_specs::buffered_bits(*old(word), *old(count)) + pending).skip(31)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-dictionary-word-early-reset'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = "    *identifier = zswap32(*word as u32);`n    buffer::reset_bits(word, count);"
        New = "    buffer::reset_bits(word, count);`n    *identifier = zswap32(*word as u32);"
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-dictionary-word-truncated'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '*identifier = zswap32(*word as u32);'
        New = '*identifier = zswap32(*word as u16 as u32);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-dictionary-word-complement'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = '*identifier = zswap32(*word as u32);'
        New = '*identifier = !zswap32(*word as u32);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-zlib-state-dictionary'
        File = 'zlib-rs\src\inflate\zlib_header.rs'
        Old = '    Ok(dictionary)'
        New = '    Ok(!(!dictionary))'
        Failure = $null
    },
    @{
        Name = 'equivalent-zlib-state-family'
        File = 'zlib-rs\src\inflate\zlib_header.rs'
        Old = '*flags = 0;'
        New = '*flags = 1 - 1;'
        Failure = $null
    },
    @{
        Name = 'equivalent-zlib-state-checksum'
        File = 'zlib-rs\src\inflate\zlib_header.rs'
        Old = '*checksum = configuration.1;'
        New = '*checksum = configuration.1 + 0;'
        Failure = $null
    },
    @{
        Name = 'wrong-zlib-state-distance-limit'
        File = 'zlib-rs\src\inflate\zlib_header.rs'
        Old = '*limit = 1usize << length;'
        New = '*limit = 1usize << (length - 1);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-zlib-state-family'
        File = 'zlib-rs\src\inflate\zlib_header.rs'
        Old = '*flags = 0;'
        New = '*flags = 1;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-zlib-state-checksum'
        File = 'zlib-rs\src\inflate\zlib_header.rs'
        Old = '*checksum = configuration.1;'
        New = '*checksum = 0;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-zlib-state-dictionary'
        File = 'zlib-rs\src\inflate\zlib_header.rs'
        Old = '    Ok(dictionary)'
        New = '    Ok(!dictionary)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-zlib-state-reset'
        File = 'zlib-rs\src\inflate\zlib_header.rs'
        Old = 'buffer::reset_bits(word, count);'
        New = 'buffer::consume_bits(word, count, 0);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-zlib-state-error-family'
        File = 'zlib-rs\src\inflate\zlib_header.rs'
        Old = 'let (length, dictionary) = parse(word, count, window, configuration.0)?;'
        New = '*flags = 0; let (length, dictionary) = parse(word, count, window, configuration.0)?;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-zlib-state-error-checksum'
        File = 'zlib-rs\src\inflate\zlib_header.rs'
        Old = 'let (length, dictionary) = parse(word, count, window, configuration.0)?;'
        New = '*checksum = configuration.1; let (length, dictionary) = parse(word, count, window, configuration.0)?;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-zlib-state-error-limit'
        File = 'zlib-rs\src\inflate\zlib_header.rs'
        Old = 'let (length, dictionary) = parse(word, count, window, configuration.0)?;'
        New = '*limit = 0; let (length, dictionary) = parse(word, count, window, configuration.0)?;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-zlib-state-payload-frame'
        File = 'zlib-rs\src\inflate\zlib_header.rs'
        Old = '#[trigger] (bit_specs::buffered_bits(*old(word), *old(count)) + pending).skip(16)'
        New = '#[trigger] (bit_specs::buffered_bits(*old(word), *old(count)) + pending).skip(15)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-wrapper-word-zero'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = 'let result = (first << 24) | (second << 16) | (third << 8) | fourth;'
        New = 'let result = (first << 24) | (second << 16) | (third << 8) | fourth; if q == 0 { return 0; }'
        Failure = $null
    },
    @{
        Name = 'equivalent-wrapper-word-maximum'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = 'let result = (first << 24) | (second << 16) | (third << 8) | fourth;'
        New = 'let result = (first << 24) | (second << 16) | (third << 8) | fourth; if q == u32::MAX { return u32::MAX; }'
        Failure = $null
    },
    @{
        Name = 'equivalent-wrapper-word-paired-first'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = 'let first = q as u8 as u32;'
        New = 'let first = (q >> 0) as u8 as u32;'
        Additional = @(
            @{
                File = 'zlib-rs\src\inflate\wrapper_word.rs'
                Old = 'requires first == q as u8 as u32,'
                New = 'requires first == (q >> 0) as u8 as u32,'
            },
            @{
                File = 'specs\wrapper_word.rs'
                Old = 'let first = value as nat % 256;'
                New = 'let first = (value as nat / 1) % 256;'
            }
        )
        Failure = $null
    },
    @{
        Name = 'wrong-wrapper-word-zero'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = 'let result = (first << 24) | (second << 16) | (third << 8) | fourth;'
        New = 'let result = (first << 24) | (second << 16) | (third << 8) | fourth; if q == 0 { return 1; }'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-wrapper-word-maximum'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = 'let result = (first << 24) | (second << 16) | (third << 8) | fourth;'
        New = 'let result = (first << 24) | (second << 16) | (third << 8) | fourth; if q == u32::MAX { return 0; }'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-wrapper-word-first-octet'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = 'let first = q as u8 as u32;'
        New = 'let first = (q >> 1) as u8 as u32;'
        Failure = 'first == q as u8 as u32'
    },
    @{
        Name = 'wrong-wrapper-word-second-octet'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = 'let second = (q >> 8) as u8 as u32;'
        New = 'let second = (q >> 16) as u8 as u32;'
        Failure = 'second == (q >> 8) as u8 as u32'
    },
    @{
        Name = 'wrong-wrapper-word-third-octet'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = 'let third = (q >> 16) as u8 as u32;'
        New = 'let third = (q >> 8) as u8 as u32;'
        Failure = 'third == (q >> 16) as u8 as u32'
    },
    @{
        Name = 'wrong-wrapper-word-fourth-octet'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = 'let fourth = q >> 24;'
        New = 'let fourth = q >> 16;'
        Failure = 'fourth == q >> 24'
    },
    @{
        Name = 'wrong-wrapper-word-packing'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = 'let result = (first << 24) | (second << 16) | (third << 8) | fourth;'
        New = 'let result = (first << 16) | (second << 16) | (third << 8) | fourth;'
        Failure = 'result == (first << 24) | (second << 16) | (third << 8) | fourth'
    },
    @{
        Name = 'wrong-wrapper-word-paired-outer-octets'
        File = 'zlib-rs\src\inflate\wrapper_word.rs'
        Old = 'let first = q as u8 as u32;'
        New = 'let first = (q >> 24) as u8 as u32;'
        Additional = @(
            @{
                File = 'zlib-rs\src\inflate\wrapper_word.rs'
                Old = 'let fourth = q >> 24;'
                New = 'let fourth = q & 0xff;'
            },
            @{
                File = 'zlib-rs\src\inflate\wrapper_word.rs'
                Old = 'assert(first == q % 256'
                New = 'assert(first == q / 16777216'
            },
            @{
                File = 'zlib-rs\src\inflate\wrapper_word.rs'
                Old = '&& fourth == q / 16777216'
                New = '&& fourth == q % 256'
            },
            @{
                File = 'zlib-rs\src\inflate\wrapper_word.rs'
                Old = 'requires first == q as u8 as u32,'
                New = 'requires first == (q >> 24) as u8 as u32,'
            },
            @{
                File = 'zlib-rs\src\inflate\wrapper_word.rs'
                Old = 'fourth == q >> 24,'
                New = 'fourth == q & 0xff,'
            },
            @{
                File = 'specs\wrapper_word.rs'
                Old = 'let first = value as nat % 256;'
                New = 'let first = value as nat / 16777216;'
            },
            @{
                File = 'specs\wrapper_word.rs'
                Old = 'let fourth = value as nat / 16777216;'
                New = 'let fourth = value as nat % 256;'
            }
        )
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\wrapper_word.rs'
    },
    @{
        Name = 'equivalent-gzip-header-marker'
        File = 'zlib-rs\src\inflate\gzip_header.rs'
        Old = 'word == 0x8b1f'
        New = 'word >= 0x8b1f && word <= 0x8b1f'
        Failure = $null
    },
    @{
        Name = 'equivalent-gzip-header-reserved'
        File = 'zlib-rs\src\inflate\gzip_header.rs'
        Old = 'if flags & 0xe000 != 0 {'
        New = 'if flags & 57344 != 0 {'
        Failure = $null
    },
    @{
        Name = 'equivalent-gzip-header-paired-marker'
        File = 'zlib-rs\src\inflate\gzip_header.rs'
        Old = 'word == 0x8b1f'
        New = 'word == 35615'
        Additional = @(
            @{
                File = 'specs\gzip_header.rs'
                Old = 'word as nat == 31 + 256 * 139'
                New = 'word as nat == 31 + 139 * 256'
            }
        )
        Failure = $null
    },
    @{
        Name = 'wrong-gzip-header-marker'
        File = 'zlib-rs\src\inflate\gzip_header.rs'
        Old = 'word == 0x8b1f'
        New = 'word == 0x8b1e'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-gzip-header-marker-frame'
        File = 'zlib-rs\src\inflate\gzip_header.rs'
        Old = 'word == 0x8b1f'
        New = 'word as u16 == 0x8b1f'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-gzip-header-method'
        File = 'zlib-rs\src\inflate\gzip_header.rs'
        Old = 'if flags & 0xff != 8 {'
        New = 'if flags & 0xff != 9 {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-gzip-header-reserved-bit'
        File = 'zlib-rs\src\inflate\gzip_header.rs'
        Old = 'if flags & 0xe000 != 0 {'
        New = 'if flags & 0xc000 != 0 {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-gzip-header-comment-bit'
        File = 'zlib-rs\src\inflate\gzip_header.rs'
        Old = 'if flags & 0xe000 != 0 {'
        New = 'if flags & 0xf000 != 0 {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-gzip-header-success-frame'
        File = 'zlib-rs\src\inflate\gzip_header.rs'
        Old = '(flags, Ok(()))'
        New = '(0, Ok(()))'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-gzip-header-error-frame'
        File = 'zlib-rs\src\inflate\gzip_header.rs'
        Old = 'return (flags, Err("unknown compression method\0"));'
        New = 'return (0, Err("unknown compression method\0"));'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-gzip-header-method-priority'
        File = 'zlib-rs\src\inflate\gzip_header.rs'
        Old = 'if flags & 0xff != 8 {'
        New = 'if flags & 0xff != 8 && flags & 0xe000 == 0 {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-gzip-header-reserved-priority'
        File = 'zlib-rs\src\inflate\gzip_header.rs'
        Old = 'if flags & 0xff != 8 {'
        New = 'if flags & 0xe000 != 0 { return (flags, Err("unknown header flags set\0")); } if flags & 0xff != 8 {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-gzip-header-raw-frame'
        File = 'zlib-rs\src\inflate\gzip_header.rs'
        Old = 'let flags = word as i32;'
        New = 'let flags = (word as u16) as i32;'
        Failure = 'flags == word as i32'
    },
    @{
        Name = 'wrong-gzip-header-paired-marker'
        File = 'zlib-rs\src\inflate\gzip_header.rs'
        Old = 'word == 0x8b1f'
        New = 'word == 0x8b1e'
        Additional = @(
            @{
                File = 'specs\gzip_header.rs'
                Old = 'word as nat == 31 + 256 * 139'
                New = 'word as nat == 30 + 256 * 139'
            }
        )
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\gzip_header.rs'
    },
    @{
        Name = 'wrong-gzip-header-paired-reserved'
        File = 'zlib-rs\src\inflate\gzip_header.rs'
        Old = 'if flags & 0xe000 != 0 {'
        New = 'if flags & 0xc000 != 0 {'
        Additional = @(
            @{
                File = 'zlib-rs\src\inflate\gzip_header.rs'
                Old = '(flags & 0xe000 != 0) == ((word / 8192) % 8 != 0)'
                New = '(flags & 0xc000 != 0) == ((word / 16384) % 4 != 0)'
            },
            @{
                File = 'specs\gzip_header.rs'
                Old = '(word as nat / 8192) % 8 != 0'
                New = '(word as nat / 16384) % 4 != 0'
            }
        )
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\gzip_header.rs'
    },
    @{
        Name = 'equivalent-zlib-header-check'
        File = 'zlib-rs\src\inflate\zlib_header.rs'
        Old = 'if !allowed || check % 31 != 0 {'
        New = 'if !allowed || check % 31u64 != 0 {'
        Failure = $null
    },
    @{
        Name = 'equivalent-zlib-header-window'
        File = 'zlib-rs\src\inflate\zlib_header.rs'
        Old = 'if length > 15 || length > *window {'
        New = 'if length >= 16 || length > *window {'
        Failure = $null
    },
    @{
        Name = 'equivalent-zlib-header-paired-dictionary'
        File = 'zlib-rs\src\inflate\zlib_header.rs'
        Old = 'let dictionary = *word & 0x200 != 0;'
        New = 'let dictionary = *word & 512u64 != 0;'
        Additional = @(
            @{
                File = 'zlib-rs\src\inflate\zlib_header.rs'
                Old = 'dictionary == (*word & 0x200 != 0);'
                New = 'dictionary == (*word & 512u64 != 0);'
            },
            @{
                File = 'specs\zlib_header.rs'
                Old = '(word as nat / 8192) % 2 == 1'
                New = '(word as nat / (8192 + 0)) % 2 == 1'
            }
        )
        Failure = $null
    },
    @{
        Name = 'wrong-zlib-header-permission'
        File = 'zlib-rs\src\inflate\zlib_header.rs'
        Old = 'if !allowed || check % 31 != 0 {'
        New = 'if check % 31 != 0 {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-zlib-header-check'
        File = 'zlib-rs\src\inflate\zlib_header.rs'
        Old = 'if !allowed || check % 31 != 0 {'
        New = 'if !allowed || check % 30 != 0 {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-zlib-header-method'
        File = 'zlib-rs\src\inflate\zlib_header.rs'
        Old = 'if method != 8 {'
        New = 'if method != 9 {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-zlib-header-default-window'
        File = 'zlib-rs\src\inflate\zlib_header.rs'
        Old = '*window = length;'
        New = '*window = 0;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-zlib-header-maximum-window'
        File = 'zlib-rs\src\inflate\zlib_header.rs'
        Old = 'if length > 15 || length > *window {'
        New = 'if length > 16 || length > *window {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-zlib-header-configured-window'
        File = 'zlib-rs\src\inflate\zlib_header.rs'
        Old = 'if length > 15 || length > *window {'
        New = 'if length > 15 || length >= *window {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-zlib-header-window-offset'
        File = 'zlib-rs\src\inflate\zlib_header.rs'
        Old = 'let length = width as u8 + 8;'
        New = 'let length = width as u8 + 7;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-zlib-header-error-frame'
        File = 'zlib-rs\src\inflate\zlib_header.rs'
        Old = 'return Err("incorrect header check\0");'
        New = '*count = 0; return Err("incorrect header check\0");'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-zlib-header-consumption'
        File = 'zlib-rs\src\inflate\zlib_header.rs'
        Old = 'buffer::consume_bits(word, count, 4);'
        New = 'buffer::consume_bits(word, count, 3);'
        Failure = '*word == hold >> 4'
    },
    @{
        Name = 'wrong-zlib-header-dictionary'
        File = 'zlib-rs\src\inflate\zlib_header.rs'
        Old = 'let dictionary = *word & 0x200 != 0;'
        New = 'let dictionary = *word & 0x100 != 0;'
        Failure = 'dictionary == (*word & 0x200 != 0)'
    },
    @{
        Name = 'wrong-zlib-header-paired-dictionary'
        File = 'zlib-rs\src\inflate\zlib_header.rs'
        Old = 'let dictionary = *word & 0x200 != 0;'
        New = 'let dictionary = *word & 0x100 != 0;'
        Additional = @(
            @{
                File = 'zlib-rs\src\inflate\zlib_header.rs'
                Old = 'dictionary == (*word & 0x200 != 0);'
                New = 'dictionary == (*word & 0x100 != 0);'
            },
            @{
                File = 'zlib-rs\src\inflate\zlib_header.rs'
                Old = 'assert(dictionary == ((hold / 8192) % 2 == 1))'
                New = 'assert(dictionary == ((hold / 4096) % 2 == 1))'
            },
            @{
                File = 'specs\zlib_header.rs'
                Old = '(word as nat / 8192) % 2 == 1'
                New = '(word as nat / 4096) % 2 == 1'
            }
        )
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\zlib_header.rs'
    },
    @{
        Name = 'equivalent-decoder-prime-width'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = 'if bits > 16 || *count + bits as u8 > 32 {'
        New = 'if bits >= 17 || *count + bits as u8 > 32 {'
        Failure = $null
    },
    @{
        Name = 'equivalent-decoder-prime-negative'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = 'if bits < 0 {'
        New = 'if bits <= -1 {'
        Failure = $null
    },
    @{
        Name = 'wrong-decoder-prime-width'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = 'if bits > 16 || *count + bits as u8 > 32 {'
        New = 'if bits > 15 || *count + bits as u8 > 32 {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-decoder-prime-capacity'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = 'if bits > 16 || *count + bits as u8 > 32 {'
        New = 'if bits > 16 || *count + bits as u8 > 31 {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-decoder-prime-negative-priority'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = 'if bits == 0 {'
        New = 'if bits <= 0 {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-decoder-prime-reset'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = 'reset_bits(word, count);'
        New = '*word = 0;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-decoder-prime-error-frame'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = 'return false;'
        New = '*count = 0; return false;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-decoder-prime-low-bits'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = 'prime_bits(word, count, bits as u8, value as u64);'
        New = 'prime_bits(word, count, bits as u8, (value as u64) ^ 1u64);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-decoder-prime-count'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = 'prime_bits(word, count, bits as u8, value as u64);'
        New = 'prime_bits(word, count, bits as u8 - 1, value as u64);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-decoder-cache-bulk-remainder'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = '*final(count) <= *old(count) || *final(count) <= 7,'
        New = '*final(count) <= *old(count) || *final(count) < 8,'
        Failure = $null
    },
    @{
        Name = 'wrong-decoder-cache-bulk-remainder'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = '*final(count) <= *old(count) || *final(count) <= 7,'
        New = '*final(count) <= *old(count) || *final(count) <= 6,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-decoder-cache-refill-bound'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = '*final(count) == *old(count) || (*final(count) as int) < target as int + 8,'
        New = '*final(count) == *old(count) || *final(count) as int <= target as int + 7,'
        Failure = $null
    },
    @{
        Name = 'wrong-decoder-cache-refill-bound'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = '*final(count) == *old(count) || (*final(count) as int) < target as int + 8,'
        New = '*final(count) == *old(count) || (*final(count) as int) < target as int + 7,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-decoder-cache-root-bound'
        File = 'zlib-rs\src\inflate\payload_root.rs'
        Old = '        *final(count) <= *old(count) || *final(count) <= 22,'
        New = '        *final(count) <= *old(count) || *final(count) <= 0,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-decoder-cache-root-induction'
        File = 'zlib-rs\src\inflate\payload_root.rs'
        Old = '            *count <= original_count || *count <= 22,'
        New = '            *count <= original_count || *count <= 0,'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'equivalent-decoder-cache-root-induction'
        File = 'zlib-rs\src\inflate\payload_root.rs'
        Old = '            *count <= original_count || *count <= 22,'
        New = '            *count <= original_count || *count < 23,'
        Failure = $null
    },
    @{
        Name = 'wrong-decoder-cache-child-bound'
        File = 'zlib-rs\src\inflate\payload_child.rs'
        Old = '        *final(count) <= *old(count) || *final(count) <= 22,'
        New = '        *final(count) <= *old(count) || *final(count) <= 0,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-decoder-cache-child-induction'
        File = 'zlib-rs\src\inflate\payload_child.rs'
        Old = '            *count <= original_count || *count <= 22,'
        New = '            *count <= original_count || *count <= 0,'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'equivalent-decoder-cache-child-bound'
        File = 'zlib-rs\src\inflate\payload_child.rs'
        Old = '        *final(count) <= *old(count) || *final(count) <= 22,'
        New = '        *final(count) <= *old(count) || *final(count) < 23,'
        Failure = $null
    },
    @{
        Name = 'wrong-decoder-cache-symbol-bound'
        File = 'zlib-rs\src\inflate\payload_symbol.rs'
        Old = '        *final(count) <= *old(count) || *final(count) <= 22,'
        New = '        *final(count) <= *old(count) || *final(count) <= 0,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-block-start-width'
        File = 'zlib-rs\src\inflate\block_start.rs'
        Old = 'buffer::fill_from_slice(word, count, input, 3);'
        New = 'buffer::fill_from_slice(word, count, input, 3usize);'
        Failure = $null
    },
    @{
        Name = 'wrong-block-start-width'
        File = 'zlib-rs\src\inflate\block_start.rs'
        Old = 'buffer::fill_from_slice(word, count, input, 3);'
        New = 'buffer::fill_from_slice(word, count, input, 2);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-block-start-empty-accounting'
        File = 'zlib-rs\src\inflate\block_start.rs'
        Old = 'return (advanced, None);'
        New = 'return (0, None);'
        Failure = $null
    },
    @{
        Name = 'wrong-block-start-input-accounting'
        File = 'zlib-rs\src\inflate\block_start.rs'
        Old = '    (advanced, Some((last, kind)))'
        New = '    (0, Some((last, kind)))'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-block-start-last'
        File = 'zlib-rs\src\inflate\block_start.rs'
        Old = 'let last = header & 1 != 0;'
        New = 'let last = header & 2 != 0;'
        Failure = 'requires not satisfied'
    },
    @{
        Name = 'wrong-block-start-kind'
        File = 'zlib-rs\src\inflate\block_start.rs'
        Old = 'let kind = (header >> 1) as u8;'
        New = 'let kind = (header >> 2) as u8;'
        Failure = 'requires not satisfied'
    },
    @{
        Name = 'wrong-block-start-reserved'
        File = 'zlib-rs\src\inflate\block_start.rs'
        Old = 'let kind = (header >> 1) as u8;'
        New = 'let kind = ((header >> 1) & 1) as u8;'
        Failure = 'requires not satisfied'
    },
    @{
        Name = 'wrong-block-start-ready'
        File = 'zlib-rs\src\inflate\block_start.rs'
        Old = 'if !complete {'
        New = 'if *count < 2 {'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-block-start-premature-consume'
        File = 'zlib-rs\src\inflate\block_start.rs'
        Old = '    let kind = (header >> 1) as u8;'
        New = "    let kind = (header >> 1) as u8;`n    buffer::consume_bits(word, count, 3);"
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-block-start-model-last'
        File = 'specs\block_start.rs'
        Old = 'Some((source[0],'
        New = 'Some((source[1],'
        DiagnosticFile = 'zlib-rs\src\inflate\block_start.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-block-start-paired-last'
        File = 'zlib-rs\src\inflate\block_start.rs'
        Old = 'let last = header & 1 != 0;'
        New = 'let last = (header & 1) != 0;'
        Additional = @(
            @{
                File = 'specs\block_start.rs'
                Old = 'Some((source[0],'
                New = 'Some((source[0] == true,'
            }
        )
        Failure = $null
    },
    @{
        Name = 'wrong-block-start-paired-last'
        File = 'zlib-rs\src\inflate\block_start.rs'
        Old = 'let last = header & 1 != 0;'
        New = 'let last = header & 2 != 0;'
        Additional = @(
            @{
                File = 'zlib-rs\src\inflate\block_start.rs'
                Old = 'last == (header & 1 != 0), kind == (header >> 1) as u8;'
                New = 'last == (header & 2 != 0), kind == (header >> 1) as u8;'
            },
            @{
                File = 'zlib-rs\src\inflate\block_start.rs'
                Old = '&& last == ((header >> 0u64) & 1u64 == 1)'
                New = '&& last == ((header >> 1u64) & 1u64 == 1)'
            },
            @{
                File = 'zlib-rs\src\inflate\block_start.rs'
                Old = 'assert(source[0] == last);'
                New = 'assert(source[1] == last);'
            },
            @{
                File = 'specs\block_start.rs'
                Old = 'Some((source[0],'
                New = 'Some((source[1],'
            }
        )
        DiagnosticFile = 'proofs\block_start.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-stored-copy-cursor'
        File = 'zlib-rs\src\inflate\stored_copy.rs'
        Old = '    (copy, remaining)'
        New = '    (0, remaining)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-stored-copy-transfer-remaining'
        File = 'zlib-rs\src\inflate\stored_copy.rs'
        Old = '    (copy, remaining)'
        New = '    (copy, left)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-stored-copy-budget'
        File = 'zlib-rs\src\inflate\stored_copy.rs'
        Old = 'let count = Ord::min(left, free);'
        New = 'let count = Ord::min(free, left);'
        Failure = $null
    },
    @{
        Name = 'wrong-stored-copy-output-budget'
        File = 'zlib-rs\src\inflate\stored_copy.rs'
        Old = 'let count = Ord::min(left, free);'
        New = 'let count = left;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-stored-copy-input-budget'
        File = 'zlib-rs\src\inflate\stored_copy.rs'
        Old = 'Ord::min(count, available)'
        New = 'count'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-stored-copy-block-budget'
        File = 'zlib-rs\src\inflate\stored_copy.rs'
        Old = 'let count = Ord::min(left, free);'
        New = 'let count = free;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-stored-copy-byte'
        File = 'zlib-rs\src\inflate\stored_copy.rs'
        Old = 'super::literal_output::push(buffer, filled, bytes[index]);'
        New = 'super::literal_output::push(buffer, filled, bytes[index + 0]);'
        Failure = $null
    },
    @{
        Name = 'wrong-stored-copy-byte'
        File = 'zlib-rs\src\inflate\stored_copy.rs'
        Old = 'super::literal_output::push(buffer, filled, bytes[index]);'
        New = 'super::literal_output::push(buffer, filled, bytes[index] ^ 1);'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-stored-copy-truncated'
        File = 'zlib-rs\src\inflate\stored_copy.rs'
        Old = 'while index < bytes.len() {'
        New = 'while index < bytes.len().saturating_sub(1) {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-stored-copy-remaining'
        File = 'zlib-rs\src\inflate\stored_copy.rs'
        Old = '    left - bytes.len()'
        New = '    left'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-stored-start-align'
        File = 'zlib-rs\src\inflate\stored_start.rs'
        Old = 'buffer::align_to_byte(word, count);'
        New = 'buffer::align_to_byte(word, &mut *count);'
        Failure = $null
    },
    @{
        Name = 'wrong-stored-start-align'
        File = 'zlib-rs\src\inflate\stored_start.rs'
        Old = 'buffer::align_to_byte(word, count);'
        New = 'if false { buffer::align_to_byte(word, count); }'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-stored-start-width'
        File = 'zlib-rs\src\inflate\stored_start.rs'
        Old = 'buffer::fill_from_slice(word, count, input, 32);'
        New = 'buffer::fill_from_slice(word, count, input, 32usize);'
        Failure = $null
    },
    @{
        Name = 'wrong-stored-start-width'
        File = 'zlib-rs\src\inflate\stored_start.rs'
        Old = 'buffer::fill_from_slice(word, count, input, 32);'
        New = 'buffer::fill_from_slice(word, count, input, 24);'
        Failure = 'assert(*count == 32)'
    },
    @{
        Name = 'wrong-stored-start-accounting'
        File = 'zlib-rs\src\inflate\stored_start.rs'
        Old = 'return (advanced, StoredOutcome::NeedInput);'
        New = 'return (0, StoredOutcome::NeedInput);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-stored-start-word'
        File = 'zlib-rs\src\inflate\stored_start.rs'
        Old = 'match stored_length::decode(hold) {'
        New = 'match stored_length::decode(hold ^ 1u32) {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-stored-start-length'
        File = 'zlib-rs\src\inflate\stored_start.rs'
        Old = 'Some(length) => StoredOutcome::Length(length),'
        New = 'Some(_length) => StoredOutcome::Length(0),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-stored-start-invalid'
        File = 'zlib-rs\src\inflate\stored_start.rs'
        Old = 'None => StoredOutcome::InvalidLength,'
        New = 'None => StoredOutcome::Length(0),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-stored-start-readiness'
        File = 'zlib-rs\src\inflate\stored_start.rs'
        Old = 'if !complete {'
        New = 'if *count < 32 {'
        Failure = $null
    },
    @{
        Name = 'equivalent-stored-frame-header'
        File = 'zlib-rs\src\deflate\stored_frame.rs'
        Old = 'block_header::encode(BlockType::StoredBlock, last);'
        New = 'block_header::encode(BlockType::StoredBlock, last) as u64;'
        Failure = $null
    },
    @{
        Name = 'wrong-stored-frame-header'
        File = 'zlib-rs\src\deflate\stored_frame.rs'
        Old = 'block_header::encode(BlockType::StoredBlock, last);'
        New = 'block_header::encode(BlockType::StaticTrees, last);'
        Failure = 'choose'
    },
    @{
        Name = 'wrong-stored-frame-final'
        File = 'zlib-rs\src\deflate\stored_frame.rs'
        Old = 'block_header::encode(BlockType::StoredBlock, last);'
        New = 'block_header::encode(BlockType::StoredBlock, !last);'
        Failure = 'choose'
    },
    @{
        Name = 'equivalent-stored-frame-body'
        File = 'zlib-rs\src\deflate\stored_frame.rs'
        Old = 'let bytes = &window[range.start..range.end];'
        New = 'let bytes = &window[range.start + 0..range.end];'
        Failure = $null
    },
    @{
        Name = 'wrong-stored-frame-range'
        File = 'zlib-rs\src\deflate\stored_frame.rs'
        Old = 'let bytes = &window[range.start..range.end];'
        New = 'let bytes = &window[0..range.end];'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-stored-frame-empty'
        File = 'zlib-rs\src\deflate\stored_frame.rs'
        Old = 'let bytes = &window[range.start..range.end];'
        New = 'let bytes = &window[range.start..range.start];'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-stored-frame-align'
        File = 'zlib-rs\src\deflate\stored_frame.rs'
        Old = 'bit_flush::align_pending(storage, out, pending, word, count, used);'
        New = 'if false { bit_flush::align_pending(storage, out, pending, word, count, used); }'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-stored-frame-capacity'
        File = 'zlib-rs\src\deflate\stored_frame.rs'
        Old = '+ 4 + range.end - range.start <= old(storage).len(),'
        New = '+ 3 + range.end - range.start <= old(storage).len(),'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'equivalent-stored-body-length'
        File = 'zlib-rs\src\deflate\stored_block.rs'
        Old = 'lengths(length);'
        New = 'lengths(length as u16);'
        Failure = $null
    },
    @{
        Name = 'wrong-stored-body-low'
        File = 'zlib-rs\src\deflate\stored_block.rs'
        Old = 'let first = [length as u8, (length >> 8) as u8];'
        New = 'let first = [0u8, (length >> 8) as u8];'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-stored-body-high'
        File = 'zlib-rs\src\deflate\stored_block.rs'
        Old = 'let first = [length as u8, (length >> 8) as u8];'
        New = 'let first = [length as u8, (length >> 7) as u8];'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-stored-body-complement'
        File = 'zlib-rs\src\deflate\stored_block.rs'
        Old = 'let complement = !length;'
        New = 'let complement = length;'
        Failure = 'requires not satisfied'
    },
    @{
        Name = 'equivalent-stored-body-append'
        File = 'zlib-rs\src\deflate\stored_block.rs'
        Old = 'super::pending_storage::extend(storage, out, pending, bytes);'
        New = 'super::pending_storage::extend(storage, out, pending, &bytes[..]);'
        Failure = $null
    },
    @{
        Name = 'wrong-stored-body-length-field'
        File = 'zlib-rs\src\deflate\stored_block.rs'
        Old = 'super::pending_storage::extend(storage, out, pending, &first);'
        New = 'super::pending_storage::extend(storage, out, pending, &second);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-stored-body-complement-field'
        File = 'zlib-rs\src\deflate\stored_block.rs'
        Old = 'super::pending_storage::extend(storage, out, pending, &second);'
        New = 'super::pending_storage::extend(storage, out, pending, &first);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-stored-body-payload'
        File = 'zlib-rs\src\deflate\stored_block.rs'
        Old = 'super::pending_storage::extend(storage, out, pending, bytes);'
        New = 'super::pending_storage::extend(storage, out, pending, &bytes[..0]);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-stored-body-output'
        File = 'zlib-rs\src\deflate\stored_block.rs'
        Old = 'super::pending_storage::extend(storage, out, pending, &first);'
        New = 'super::pending_storage::extend(storage, 0, pending, &first);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-stored-body-decode'
        File = 'zlib-rs\src\inflate\stored_length.rs'
        Old = 'if word as u16 != !((word >> 16) as u16) {'
        New = 'if !((word as u16) == !((word >> 16) as u16)) {'
        Failure = $null
    },
    @{
        Name = 'wrong-stored-body-decode-accept'
        File = 'zlib-rs\src\inflate\stored_length.rs'
        Old = 'if word as u16 != !((word >> 16) as u16) {'
        New = 'if false {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-stored-body-decode-length'
        File = 'zlib-rs\src\inflate\stored_length.rs'
        Old = 'Some(word as usize & 0xFFFF)'
        New = 'Some((word >> 16) as usize)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-stored-body-paired-complement'
        File = 'zlib-rs\src\deflate\stored_block.rs'
        Old = 'let complement = !length;'
        New = 'let complement = !(length + 0);'
        Additional = @(@{
            File = 'specs\stored_block.rs'
            Old = 'second[0] as nat + 256 * second[1] as nat + length == 65535'
            New = 'second[0] as nat + 256 * second[1] as nat + length == 65535 + 0'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-stored-body-paired-complement'
        File = 'zlib-rs\src\deflate\stored_block.rs'
        Old = 'let complement = !length;'
        New = 'let complement = length;'
        Additional = @(
            @{
                File = 'specs\stored_block.rs'
                Old = 'second[0] as nat + 256 * second[1] as nat + length == 65535'
                New = 'second[0] as nat + 256 * second[1] as nat == length'
            },
            @{
                File = 'zlib-rs\src\deflate\stored_block.rs'
                Old = @'
            && (complement as u8) as int + 256 * ((complement >> 8) as u8) as int
                + length as int == 65535)
            by (bit_vector) requires complement == !length;
'@
                New = @'
            && (complement as u8) as int + 256 * ((complement >> 8) as u8) as int
                == length as int)
            by (bit_vector) requires complement == length;
'@
            }
        )
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\stored_block.rs'
    },
    @{
        Name = 'equivalent-huff-history-batch-stop'
        File = 'zlib-rs\src\deflate\huff_token.rs'
        Old = 'if flush || *lookahead == 0 {'
        New = 'if *lookahead == 0 || flush {'
        Failure = $null
    },
    @{
        Name = 'wrong-huff-history-batch-tail'
        File = 'zlib-rs\src\deflate\huff_token.rs'
        Old = 'if flush || *lookahead == 0 {'
        New = 'if flush || *lookahead <= 1 {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-huff-history-batch-full'
        File = 'zlib-rs\src\deflate\huff_token.rs'
        Old = 'if flush || *lookahead == 0 {'
        New = 'if *lookahead == 0 {'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-huff-history-batch-flush'
        File = 'zlib-rs\src\deflate\huff_token.rs'
        Old = 'return flush;'
        New = 'return !flush;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-huff-history-read'
        File = 'zlib-rs\src\deflate\huff_token.rs'
        Old = 'super::rle_token::literal(window, *start)'
        New = 'super::rle_token::literal(window, *start + 0)'
        Failure = $null
    },
    @{
        Name = 'wrong-huff-history-read'
        File = 'zlib-rs\src\deflate\huff_token.rs'
        Old = 'super::rle_token::literal(window, *start)'
        New = 'super::rle_token::literal(window, 0)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-huff-history-tally'
        File = 'zlib-rs\src\deflate\huff_token.rs'
        Old = 'super::symbol_tally::literal(bytes, filled, tree, byte)'
        New = 'super::symbol_tally::literal(bytes, filled, tree, byte as u8)'
        Failure = $null
    },
    @{
        Name = 'wrong-huff-history-tally'
        File = 'zlib-rs\src\deflate\huff_token.rs'
        Old = 'super::symbol_tally::literal(bytes, filled, tree, byte)'
        New = 'super::symbol_tally::literal(bytes, filled, tree, byte ^ 1u8)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-huff-history-consume'
        File = 'zlib-rs\src\deflate\huff_token.rs'
        Old = 'super::window_cursor::consume(lookahead, start, 1);'
        New = 'super::window_cursor::consume(lookahead, start, 1usize);'
        Failure = $null
    },
    @{
        Name = 'wrong-huff-history-consume'
        File = 'zlib-rs\src\deflate\huff_token.rs'
        Old = 'super::window_cursor::consume(lookahead, start, 1);'
        New = 'super::window_cursor::consume(lookahead, start, 0);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-huff-history-flush'
        File = 'zlib-rs\src\deflate\huff_token.rs'
        Old = '    flush'
        New = '    !flush'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-huff-history-paired-progress'
        File = 'zlib-rs\src\deflate\huff_token.rs'
        Old = 'super::window_cursor::consume(lookahead, start, 1);'
        New = 'super::window_cursor::consume(lookahead, start, 1 + 0);'
        Additional = @(
            @{
                File = 'zlib-rs\src\deflate\huff_token.rs'
                Old = '*final(start) == *old(start) + 1,'
                New = '*final(start) == *old(start) + (1 + 0),'
            },
            @{
                File = 'zlib-rs\src\deflate\huff_token.rs'
                Old = '*final(lookahead) == *old(lookahead) - 1,'
                New = '*final(lookahead) == *old(lookahead) - (1 + 0),'
            }
        )
        Failure = $null
    },
    @{
        Name = 'wrong-huff-history-paired-progress'
        File = 'zlib-rs\src\deflate\huff_token.rs'
        Old = 'super::window_cursor::consume(lookahead, start, 1);'
        New = 'super::window_cursor::consume(lookahead, start, 0);'
        Additional = @(
            @{
                File = 'zlib-rs\src\deflate\huff_token.rs'
                Old = '*final(start) == *old(start) + 1,'
                New = '*final(start) == *old(start),'
            },
            @{
                File = 'zlib-rs\src\deflate\huff_token.rs'
                Old = '*final(lookahead) == *old(lookahead) - 1,'
                New = '*final(lookahead) == *old(lookahead),'
            }
        )
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-fixed-history-literal'
        File = 'specs\encoder_symbols.rs'
        Old = 'field.0 == crate::encoder_fixed_specs::literal(record.1 as int).a as u64'
        New = 'field.0 == crate::encoder_fixed_specs::literal(record.1 as int + 0).a as u64'
        Failure = $null
    },
    @{
        Name = 'wrong-fixed-history-literal'
        File = 'specs\encoder_symbols.rs'
        Old = 'field.0 == crate::encoder_fixed_specs::literal(record.1 as int).a as u64'
        New = 'field.0 == (crate::encoder_fixed_specs::literal(record.1 as int).a as u64 ^ 1u64)'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\encoder_fixed_history.rs'
    },
    @{
        Name = 'equivalent-fixed-history-length'
        File = 'specs\encoder_match_words.rs'
        Old = '        offset, value, word, width,'
        New = '        (offset as nat + 0) as u8, value, word, width,'
        Failure = $null
    },
    @{
        Name = 'wrong-fixed-history-length'
        File = 'specs\encoder_match_words.rs'
        Old = '        offset, value, word, width,'
        New = '        offset ^ 1u8, value, word, width,'
        Failure = 'precondition not satisfied'
        DiagnosticFile = 'proofs\encoder_fixed_history.rs'
    },
    @{
        Name = 'equivalent-fixed-history-origin'
        File = 'zlib-rs\src\deflate\fixed_frame.rs'
        Old = 'token_history::prefix(input, origin, records::records(bytes@, bytes@.len()), position)'
        New = 'token_history::prefix(input, origin + 0, records::records(bytes@, bytes@.len()), position)'
        Failure = $null
    },
    @{
        Name = 'wrong-fixed-history-position'
        File = 'zlib-rs\src\deflate\fixed_frame.rs'
        Old = 'token_history::prefix(input, origin, records::records(bytes@, bytes@.len()), position)'
        New = 'token_history::prefix(input, origin, records::records(bytes@, bytes@.len()), position + 1)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-fixed-history-callee'
        File = 'zlib-rs\src\deflate\fixed_block.rs'
        Old = 'token_history::prefix(input, origin, records::records(bytes@, bytes@.len()), position) ==>'
        New = 'token_history::prefix(input, origin, records::records(bytes@, bytes@.len()), position) ==> false ||'
        Failure = $null
    },
    @{
        Name = 'wrong-fixed-history-callee'
        File = 'zlib-rs\src\deflate\fixed_block.rs'
        Old = 'token_history::prefix(input, origin, records::records(bytes@, bytes@.len()), position) ==>'
        New = 'token_history::prefix(input, origin, records::records(bytes@, bytes@.len()), position) ==> true ||'
        Failure = 'precondition not satisfied'
        DiagnosticFile = 'zlib-rs\src\deflate\fixed_frame.rs'
    },
    @{
        Name = 'equivalent-framed-history-origin'
        File = 'zlib-rs\src\deflate\dynamic_frame.rs'
        Old = 'token_history::prefix(input, origin, records::records(bytes@, bytes@.len()), position)'
        New = 'token_history::prefix(input, origin + 0, records::records(bytes@, bytes@.len()), position)'
        Failure = $null
    },
    @{
        Name = 'wrong-framed-history-position'
        File = 'zlib-rs\src\deflate\dynamic_frame.rs'
        Old = 'token_history::prefix(input, origin, records::records(bytes@, bytes@.len()), position)'
        New = 'token_history::prefix(input, origin, records::records(bytes@, bytes@.len()), position + 1)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-framed-history-callee'
        File = 'zlib-rs\src\deflate\dynamic_stream.rs'
        Old = 'token_history::prefix(input, origin, records::records(bytes@, bytes@.len()), position) ==>'
        New = 'token_history::prefix(input, origin, records::records(bytes@, bytes@.len()), position) ==> false ||'
        Failure = $null
    },
    @{
        Name = 'wrong-framed-history-callee'
        File = 'zlib-rs\src\deflate\dynamic_stream.rs'
        Old = 'token_history::prefix(input, origin, records::records(bytes@, bytes@.len()), position) ==>'
        New = 'token_history::prefix(input, origin, records::records(bytes@, bytes@.len()), position) ==> true ||'
        Failure = 'precondition not satisfied'
        DiagnosticFile = 'zlib-rs\src\deflate\dynamic_frame.rs'
    },
    @{
        Name = 'equivalent-payload-history-literal'
        File = 'specs\payload_history.rs'
        Old = 'before.push(symbol as u8)'
        New = 'before.push((symbol + 0) as u8)'
        Failure = $null
    },
    @{
        Name = 'equivalent-payload-history-concat'
        File = 'specs\payload_history.rs'
        Old = 'source == left + right'
        New = 'left + right == source'
        Failure = $null
    },
    @{
        Name = 'wrong-payload-history-literal'
        File = 'specs\payload_history.rs'
        Old = 'before.push(symbol as u8)'
        New = 'before.push((symbol as u8) ^ 1u8)'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\encoder_payload_history.rs'
    },
    @{
        Name = 'wrong-payload-history-discard'
        File = 'specs\payload_history.rs'
        Old = 'before.push(symbol as u8)'
        New = 'Seq::<u8>::empty().push(symbol as u8)'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\encoder_payload_history.rs'
    },
    @{
        Name = 'wrong-payload-history-distance'
        File = 'specs\payload_history.rs'
        Old = 'repeated(before, offset, count)'
        New = 'repeated(before, offset + 1, count)'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\encoder_payload_history.rs'
    },
    @{
        Name = 'wrong-payload-history-length'
        File = 'specs\payload_history.rs'
        Old = 'repeated(before, offset, count)'
        New = 'repeated(before, offset, (count - 1) as nat)'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\encoder_payload_history.rs'
    },
    @{
        Name = 'wrong-payload-history-eob'
        File = 'specs\payload_history.rs'
        Old = 'decode::source_prefix(literals, 256, source.skip'
        New = 'decode::source_prefix(literals, 257, source.skip'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\encoder_payload_history.rs'
    },
    @{
        Name = 'wrong-payload-history-empty'
        File = 'specs\payload_history.rs'
        Old = 'if source.len() == 0 { after == before }'
        New = 'if source.len() == 0 { after == Seq::<u8>::empty() }'
        Failure = 'assertion failed'
        DiagnosticFile = 'proofs\encoder_payload_history.rs'
    },
    @{
        Name = 'equivalent-payload-history-paired-literal'
        File = 'specs\payload_history.rs'
        Old = 'before.push(symbol as u8)'
        New = 'before.push((symbol + 0) as u8)'
        Additional = @(
            @{
                File = 'specs\encoder_history.rs'
                Old = 'history.push(record.1)'
                New = 'history.push((record.1 as int + 0) as u8)'
            }
        )
        Failure = $null
    },
    @{
        Name = 'wrong-payload-history-paired-literal'
        File = 'specs\payload_history.rs'
        Old = 'before.push(symbol as u8)'
        New = 'before.push((symbol as u8) ^ 1u8)'
        Additional = @(
            @{
                File = 'specs\encoder_history.rs'
                Old = 'history.push(record.1)'
                New = 'history.push(record.1 ^ 1u8)'
            }
        )
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\encoder_history.rs'
    },
    @{
        Name = 'equivalent-rle-batch-stop-order'
        File = 'zlib-rs\src\deflate\rle_token.rs'
        Old = 'if flush || *lookahead < super::tree_parameters::MIN_LOOKAHEAD {'
        New = 'if *lookahead < super::tree_parameters::MIN_LOOKAHEAD || flush {'
        Failure = $null
    },
    @{
        Name = 'equivalent-rle-batch-stop-bound'
        File = 'zlib-rs\src\deflate\rle_token.rs'
        Old = 'if flush || *lookahead < super::tree_parameters::MIN_LOOKAHEAD {'
        New = 'if flush || super::tree_parameters::MIN_LOOKAHEAD > *lookahead {'
        Failure = $null
    },
    @{
        Name = 'wrong-rle-batch-ignore-flush'
        File = 'zlib-rs\src\deflate\rle_token.rs'
        Old = 'if flush || *lookahead < super::tree_parameters::MIN_LOOKAHEAD {'
        New = 'if *lookahead < super::tree_parameters::MIN_LOOKAHEAD {'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-rle-batch-ignore-lookahead'
        File = 'zlib-rs\src\deflate\rle_token.rs'
        Old = 'if flush || *lookahead < super::tree_parameters::MIN_LOOKAHEAD {'
        New = 'if flush {'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-rle-batch-boundary'
        File = 'zlib-rs\src\deflate\rle_token.rs'
        Old = 'if flush || *lookahead < super::tree_parameters::MIN_LOOKAHEAD {'
        New = 'if flush || *lookahead <= super::tree_parameters::MIN_LOOKAHEAD {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-rle-batch-single-step'
        File = 'zlib-rs\src\deflate\rle_token.rs'
        Old = 'if flush || *lookahead < super::tree_parameters::MIN_LOOKAHEAD {'
        New = 'if true {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-rle-batch-skip-tail'
        File = 'zlib-rs\src\deflate\rle_token.rs'
        Old = '        let flush = step('
        New = "        if *lookahead == 1 { return false; }`r`n        let flush = step("
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-rle-step-guard'
        File = 'zlib-rs\src\deflate\rle_token.rs'
        Old = 'if *prior >= super::tree_parameters::STD_MIN_MATCH {'
        New = 'if super::tree_parameters::STD_MIN_MATCH <= *prior {'
        Failure = $null
    },
    @{
        Name = 'equivalent-rle-step-flush'
        File = 'zlib-rs\src\deflate\rle_token.rs'
        Old = "    bflush`r`n}"
        New = "    !(!bflush)`r`n}"
        Failure = $null
    },
    @{
        Name = 'wrong-rle-step-match-consume'
        File = 'zlib-rs\src\deflate\rle_token.rs'
        Old = 'super::window_cursor::consume(lookahead, start, *prior);'
        New = 'super::window_cursor::consume(lookahead, start, 1);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-rle-step-prior'
        File = 'zlib-rs\src\deflate\rle_token.rs'
        Old = '        *prior = 0;'
        New = '        *prior = 3;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-rle-step-literal'
        File = 'zlib-rs\src\deflate\rle_token.rs'
        Old = 'let byte = literal(window, *start);'
        New = 'let byte = literal(window, *start) ^ 1;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-rle-step-flush'
        File = 'zlib-rs\src\deflate\rle_token.rs'
        Old = "    bflush`r`n}"
        New = "    !bflush`r`n}"
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-rle-step-progress'
        File = 'zlib-rs\src\deflate\rle_token.rs'
        Old = 'super::window_cursor::consume(lookahead, start, 1);'
        New = 'super::window_cursor::consume(lookahead, start, 0);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-rle-step-paired-progress'
        File = 'zlib-rs\src\deflate\rle_token.rs'
        Old = 'super::window_cursor::consume(lookahead, start, 1);'
        New = 'super::window_cursor::consume(lookahead, start, 1 + 0);'
        Additional = @(
            @{
                File = 'zlib-rs\src\deflate\rle_token.rs'
                Old = '1 <= *final(start) - *old(start) <= 258'
                New = '1 + 0 <= *final(start) - *old(start) <= 258'
            }
        )
        Failure = $null
    },
    @{
        Name = 'wrong-rle-step-paired-progress'
        File = 'zlib-rs\src\deflate\rle_token.rs'
        Old = 'super::window_cursor::consume(lookahead, start, 1);'
        New = 'super::window_cursor::consume(lookahead, start, 0);'
        Additional = @(
            @{
                File = 'zlib-rs\src\deflate\rle_token.rs'
                Old = '1 <= *final(start) - *old(start) <= 258'
                New = '0 <= *final(start) - *old(start) <= 258'
            },
            @{
                File = 'zlib-rs\src\deflate\rle_token.rs'
                Old = "*final(lookahead) < *old(lookahead),`r`n        *final(start) + *final(lookahead) == *old(start) + *old(lookahead),`r`n        *final(filled) == *old(filled) + 3,"
                New = "*final(lookahead) <= *old(lookahead),`r`n        *final(start) + *final(lookahead) == *old(start) + *old(lookahead),`r`n        *final(filled) == *old(filled) + 3,"
            }
        )
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-rle-discover-guard'
        File = 'zlib-rs\src\deflate\rle_token.rs'
        Old = 'lookahead >= super::tree_parameters::STD_MIN_MATCH && start > 0'
        New = 'start > 0 && lookahead >= super::tree_parameters::STD_MIN_MATCH'
        Failure = $null
    },
    @{
        Name = 'equivalent-rle-discover-bound'
        File = 'zlib-rs\src\deflate\rle_token.rs'
        Old = 'assert!(start - 1 + length < window_size, "wild scan");'
        New = 'assert!(start + length <= window_size, "wild scan");'
        Failure = $null
    },
    @{
        Name = 'wrong-rle-discover-skip'
        File = 'zlib-rs\src\deflate\rle_token.rs'
        Old = 'lookahead >= super::tree_parameters::STD_MIN_MATCH && start > 0'
        New = 'false'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-rle-discover-boundary'
        File = 'zlib-rs\src\deflate\rle_token.rs'
        Old = 'lookahead >= super::tree_parameters::STD_MIN_MATCH && start > 0'
        New = 'lookahead > super::tree_parameters::STD_MIN_MATCH && start > 0'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-rle-discover-origin'
        File = 'zlib-rs\src\deflate\rle_token.rs'
        Old = 'lookahead >= super::tree_parameters::STD_MIN_MATCH && start > 0'
        New = 'lookahead >= super::tree_parameters::STD_MIN_MATCH && start > 1'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-rle-discover-retained'
        File = 'zlib-rs\src\deflate\rle_token.rs'
        Old = "    } else {`r`n        prior`r`n    }"
        New = "    } else {`r`n        0`r`n    }"
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-rle-discover-bound'
        File = 'zlib-rs\src\deflate\rle_token.rs'
        Old = 'assert!(start - 1 + length < window_size, "wild scan");'
        New = 'assert!(start + length < window_size, "wild scan");'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'equivalent-rle-token-literal'
        File = 'zlib-rs\src\deflate\rle_token.rs'
        Old = '    window[start]'
        New = '    window[start + 0]'
        Failure = $null
    },
    @{
        Name = 'wrong-rle-token-literal'
        File = 'zlib-rs\src\deflate\rle_token.rs'
        Old = '    window[start]'
        New = '    0u8'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-rle-token-offset'
        File = 'zlib-rs\src\deflate\rle_token.rs'
        Old = 'let record = (1, length - super::tree_parameters::STD_MIN_MATCH);'
        New = 'let record = (1, length + 1 - (super::tree_parameters::STD_MIN_MATCH + 1));'
        Failure = $null
    },
    @{
        Name = 'wrong-rle-token-distance'
        File = 'zlib-rs\src\deflate\rle_token.rs'
        Old = 'let record = (1, length - super::tree_parameters::STD_MIN_MATCH);'
        New = 'let record = (2, length - super::tree_parameters::STD_MIN_MATCH);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-rle-token-offset'
        File = 'zlib-rs\src\deflate\rle_token.rs'
        Old = 'let record = (1, length - super::tree_parameters::STD_MIN_MATCH);'
        New = 'let record = (1, (length - super::tree_parameters::STD_MIN_MATCH) / 2);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'equivalent-rle-token-paired-literal'
        File = 'zlib-rs\src\deflate\rle_token.rs'
        Old = '    window[start]'
        New = '    window[start + 0]'
        Additional = @(@{
            File = 'zlib-rs\src\deflate\rle_token.rs'
            Old = 'result == window@[start as int]'
            New = 'result == window@[(start + 0) as int]'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-rle-token-paired-literal'
        File = 'zlib-rs\src\deflate\rle_token.rs'
        Old = '    window[start]'
        New = '    0u8'
        Additional = @(@{
            File = 'zlib-rs\src\deflate\rle_token.rs'
            Old = 'result == window@[start as int]'
            New = 'result == 0'
        })
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-rle-token-paired-offset'
        File = 'zlib-rs\src\deflate\rle_token.rs'
        Old = 'let record = (1, length - super::tree_parameters::STD_MIN_MATCH);'
        New = 'let record = (1, length + 1 - (super::tree_parameters::STD_MIN_MATCH + 1));'
        Additional = @(@{
            File = 'zlib-rs\src\deflate\rle_token.rs'
            Old = 'result.1 + 3 == length'
            New = 'length == 3 + result.1'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-rle-token-paired-offset'
        File = 'zlib-rs\src\deflate\rle_token.rs'
        Old = 'let record = (1, length - super::tree_parameters::STD_MIN_MATCH);'
        New = 'let record = (1, (length - super::tree_parameters::STD_MIN_MATCH) / 2);'
        Additional = @(@{
            File = 'zlib-rs\src\deflate\rle_token.rs'
            Old = 'result.1 + 3 == length'
            New = 'result.1 == (length - 3) / 2'
        })
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'equivalent-token-history-length'
        File = 'specs\encoder_history.rs'
        Old = 'record.1 as nat + 3'
        New = '3 + record.1 as nat'
        Failure = $null
    },
    @{
        Name = 'wrong-token-history-length'
        File = 'specs\encoder_history.rs'
        Old = 'record.1 as nat + 3'
        New = 'record.1 as nat + 4'
        DiagnosticFile = 'proofs\encoder_history.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-token-history-literal'
        File = 'specs\encoder_history.rs'
        Old = 'history.push(record.1)'
        New = 'history.push(0u8)'
        DiagnosticFile = 'proofs\encoder_history.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-token-history-origin'
        File = 'specs\encoder_history.rs'
        Old = 'if records.len() == 0 { history }'
        New = 'if records.len() == 0 { Seq::empty() }'
        DiagnosticFile = 'proofs\encoder_history.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-token-history-paired-literal'
        File = 'zlib-rs\src\deflate\symbol_tally.rs'
        Old = 'symbol_buffer::literal(bytes, filled, byte);'
        New = 'symbol_buffer::literal(bytes, filled, byte ^ 0);'
        Additional = @(@{
            File = 'specs\encoder_history.rs'
            Old = 'history.push(record.1)'
            New = 'history.push(record.1 ^ 0)'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-token-history-paired-literal'
        File = 'zlib-rs\src\deflate\symbol_tally.rs'
        Old = 'symbol_buffer::literal(bytes, filled, byte);'
        New = 'symbol_buffer::literal(bytes, filled, 0);'
        Additional = @(@{
            File = 'specs\encoder_history.rs'
            Old = 'history.push(record.1)'
            New = 'history.push(0u8)'
        })
        DiagnosticFile = 'proofs\encoder_history.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-token-history-paired-match'
        File = 'zlib-rs\src\deflate\symbol_tally.rs'
        Old = 'symbol_buffer::matched(bytes, filled, dist as u16, len as u8);'
        New = 'symbol_buffer::matched(bytes, filled, dist as u16, (len + 0) as u8);'
        Additional = @(@{
            File = 'specs\encoder_history.rs'
            Old = 'record.1 as nat + 3'
            New = '3 + record.1 as nat'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-token-history-paired-match'
        File = 'zlib-rs\src\deflate\symbol_tally.rs'
        Old = 'symbol_buffer::matched(bytes, filled, dist as u16, len as u8);'
        New = 'symbol_buffer::matched(bytes, filled, dist as u16, (len ^ 1) as u8);'
        Additional = @(@{
            File = 'specs\encoder_history.rs'
            Old = 'record.1 as nat + 3'
            New = '(record.1 ^ 1) as nat + 3'
        })
        DiagnosticFile = 'proofs\encoder_history.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-window-consume-cursor'
        File = 'zlib-rs\src\deflate\window_cursor.rs'
        Old = '*start += count;'
        New = '*start = count + *start;'
        Failure = $null
    },
    @{
        Name = 'equivalent-window-consume-lookahead'
        File = 'zlib-rs\src\deflate\window_cursor.rs'
        Old = '*lookahead -= count;'
        New = '*lookahead = *lookahead - count;'
        Failure = $null
    },
    @{
        Name = 'wrong-window-consume-cursor'
        File = 'zlib-rs\src\deflate\window_cursor.rs'
        Old = '*start += count;'
        New = '*start += 0;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-window-consume-lookahead'
        File = 'zlib-rs\src\deflate\window_cursor.rs'
        Old = '*lookahead -= count;'
        New = '*lookahead -= 0;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-window-consume-paired-cursor'
        File = 'zlib-rs\src\deflate\window_cursor.rs'
        Old = '*start += count;'
        New = '*start = count + *start;'
        Additional = @(@{
            File = 'zlib-rs\src\deflate\window_cursor.rs'
            Old = '*final(start) == *old(start) + count'
            New = '*final(start) == count + *old(start)'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-window-consume-paired-half'
        File = 'zlib-rs\src\deflate\window_cursor.rs'
        Old = '*start += count;'
        New = '*start += count / 2;'
        Additional = @(
            @{
                File = 'zlib-rs\src\deflate\window_cursor.rs'
                Old = '*lookahead -= count;'
                New = '*lookahead -= count / 2;'
            },
            @{
                File = 'zlib-rs\src\deflate\window_cursor.rs'
                Old = '*final(start) == *old(start) + count'
                New = '*final(start) == *old(start) + count / 2'
            },
            @{
                File = 'zlib-rs\src\deflate\window_cursor.rs'
                Old = '*final(lookahead) == *old(lookahead) - count'
                New = '*final(lookahead) == *old(lookahead) - count / 2'
            },
            @{
                File = 'zlib-rs\src\deflate\window_cursor.rs'
                Old = 'count > 0 ==> *final(lookahead) < *old(lookahead) && *final(start) > *old(start)'
                New = 'count / 2 > 0 ==> *final(lookahead) < *old(lookahead) && *final(start) > *old(start)'
            }
        )
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-window-consume-input-bound'
        File = 'specs\encoder_match_prefix.rs'
        Old = '-1 <= index < lookahead'
        New = 'index >= -1 && index < lookahead'
        Failure = $null
    },
    @{
        Name = 'wrong-window-consume-input-predecessor'
        File = 'specs\encoder_match_prefix.rs'
        Old = '-1 <= index < lookahead'
        New = '0 <= index < lookahead'
        DiagnosticFile = 'encoder_match_prefix.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-window-consume-input-tail'
        File = 'specs\encoder_match_prefix.rs'
        Old = '-1 <= index < lookahead'
        New = '-1 <= index < (if lookahead < 258 { lookahead } else { 258 })'
        DiagnosticFile = 'encoder_match_prefix.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-window-read-min'
        File = 'zlib-rs\src\deflate\window_read.rs'
        Old = 'Ord::min(*available as usize, size)'
        New = 'Ord::min(size, *available as usize)'
        Failure = $null
    },
    @{
        Name = 'wrong-window-read-capacity'
        File = 'zlib-rs\src\deflate\window_read.rs'
        Old = 'Ord::min(*available as usize, size)'
        New = '*available as usize'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-window-read-zero'
        File = 'zlib-rs\src\deflate\window_read.rs'
        Old = 'Ord::min(*available as usize, size)'
        New = '0usize'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-window-read-consumption'
        File = 'zlib-rs\src\deflate\window_read.rs'
        Old = '*available -= len as u32;'
        New = '*available -= 0;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-window-read-extension'
        File = 'zlib-rs\src\deflate\window_read.rs'
        Old = '*lookahead += count;'
        New = '*lookahead = count + *lookahead;'
        Failure = $null
    },
    @{
        Name = 'wrong-window-read-extension'
        File = 'zlib-rs\src\deflate\window_read.rs'
        Old = '*lookahead += count;'
        New = '*lookahead += 0;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-window-read-paired-min'
        File = 'zlib-rs\src\deflate\window_read.rs'
        Old = 'Ord::min(*available as usize, size)'
        New = 'Ord::min(size, *available as usize)'
        Additional = @(@{
            File = 'zlib-rs\src\deflate\window_read.rs'
            Old = 'if *old(available) as usize <= size { *old(available) as usize } else { size }'
            New = 'if size >= *old(available) as usize { *old(available) as usize } else { size }'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-window-read-paired-zero'
        File = 'zlib-rs\src\deflate\window_read.rs'
        Old = 'Ord::min(*available as usize, size)'
        New = '0usize'
        Additional = @(@{
            File = 'zlib-rs\src\deflate\window_read.rs'
            Old = 'result == (if *old(available) as usize <= size { *old(available) as usize } else { size })'
            New = 'result == 0'
        })
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-window-read-paired-extension'
        File = 'zlib-rs\src\deflate\window_read.rs'
        Old = '*lookahead += count;'
        New = '*lookahead = count + *lookahead;'
        Additional = @(@{
            File = 'zlib-rs\src\deflate\window_read.rs'
            Old = '*final(lookahead) == *old(lookahead) + count'
            New = '*final(lookahead) == count + *old(lookahead)'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-window-read-paired-extension'
        File = 'zlib-rs\src\deflate\window_read.rs'
        Old = '*lookahead += count;'
        New = '*lookahead += count / 2;'
        Additional = @(
            @{
                File = 'zlib-rs\src\deflate\window_read.rs'
                Old = '*final(lookahead) == *old(lookahead) + count'
                New = '*final(lookahead) == *old(lookahead) + count / 2'
            },
            @{
                File = 'zlib-rs\src\deflate\window_read.rs'
                Old = 'count > 0 ==> *final(lookahead) > *old(lookahead)'
                New = 'count / 2 > 0 ==> *final(lookahead) > *old(lookahead)'
            }
        )
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-window-space-order'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = 'window_size - lookahead - start'
        New = 'window_size - start - lookahead'
        Failure = $null
    },
    @{
        Name = 'wrong-window-space-lookahead'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = 'window_size - lookahead - start'
        New = 'window_size - start'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-window-space-cursor'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = 'window_size - lookahead - start'
        New = 'window_size - lookahead'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-window-space-reclaim'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = '*more += wsize;'
        New = '*more = wsize + *more;'
        Failure = $null
    },
    @{
        Name = 'wrong-window-space-reclaim-zero'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = '*more += wsize;'
        New = '*more += 0;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-window-space-reclaim-double'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = '*more += wsize;'
        New = '*more += 2 * wsize;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-window-space-paired-reclaim'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = '*more += wsize;'
        New = '*more = wsize + *more;'
        Additional = @(@{
            File = 'zlib-rs\src\deflate\window_slide.rs'
            Old = '*final(more) == *old(more) + wsize'
            New = '*final(more) == wsize + *old(more)'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-window-space-paired-reclaim'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = '*more += wsize;'
        New = '*more += wsize + 1;'
        Additional = @(
            @{
                File = 'zlib-rs\src\deflate\window_slide.rs'
                Old = '*final(more) == *old(more) + wsize'
                New = '*final(more) == *old(more) + wsize + 1'
            },
            @{
                File = 'zlib-rs\src\deflate\window_slide.rs'
                Old = 'wsize <= *final(more) <= 2 * wsize'
                New = 'wsize + 1 <= *final(more) <= 2 * wsize + 1'
            }
        )
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-window-space-model'
        File = 'specs\encoder_match_prefix.rs'
        Old = 'start + lookahead + free == size'
        New = 'free + lookahead + start == size'
        Failure = $null
    },
    @{
        Name = 'wrong-window-space-model'
        File = 'specs\encoder_match_prefix.rs'
        DiagnosticFile = 'zlib-rs\src\deflate\window_slide.rs'
        Old = 'start + lookahead + free == size'
        New = 'start + lookahead + free + 1 == size'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-window-slide-guard-threshold'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = 'start >= wsize + (wsize - super::tree_parameters::MIN_LOOKAHEAD)'
        New = 'start >= 2 * wsize - super::tree_parameters::MIN_LOOKAHEAD'
        Failure = $null
    },
    @{
        Name = 'equivalent-window-slide-guard-order'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = 'start >= wsize + (wsize - super::tree_parameters::MIN_LOOKAHEAD)'
        New = 'wsize + (wsize - super::tree_parameters::MIN_LOOKAHEAD) <= start'
        Failure = $null
    },
    @{
        Name = 'wrong-window-slide-guard-boundary'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = 'start >= wsize + (wsize - super::tree_parameters::MIN_LOOKAHEAD)'
        New = 'start > wsize + (wsize - super::tree_parameters::MIN_LOOKAHEAD)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-window-slide-guard-never'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = 'start >= wsize + (wsize - super::tree_parameters::MIN_LOOKAHEAD)'
        New = 'false'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-window-slide-guard-always'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = 'start >= wsize + (wsize - super::tree_parameters::MIN_LOOKAHEAD)'
        New = 'true'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-window-slide-guard-half'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = 'start >= wsize + (wsize - super::tree_parameters::MIN_LOOKAHEAD)'
        New = 'start >= wsize - super::tree_parameters::MIN_LOOKAHEAD'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-window-slide-guard-paired-threshold'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = 'start >= wsize + (wsize - super::tree_parameters::MIN_LOOKAHEAD)'
        New = 'start >= 2 * wsize - super::tree_parameters::MIN_LOOKAHEAD'
        Additional = @(@{
            File = 'zlib-rs\src\deflate\window_slide.rs'
            Old = 'result == (start >= 2 * wsize - 262)'
            New = 'result == (2 * wsize - 262 <= start)'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-window-slide-guard-paired-threshold'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = 'start >= wsize + (wsize - super::tree_parameters::MIN_LOOKAHEAD)'
        New = 'start > wsize + (wsize - super::tree_parameters::MIN_LOOKAHEAD)'
        Additional = @(@{
            File = 'zlib-rs\src\deflate\window_slide.rs'
            Old = 'result == (start >= 2 * wsize - 262)'
            New = 'result == (start > 2 * wsize - 262)'
        })
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-rle-shift-insert'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = '*insert = Ord::min(*insert, *start);'
        New = '*insert = Ord::min(*start, *insert);'
        Failure = $null
    },
    @{
        Name = 'equivalent-rle-shift-match'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = 'if *match_start >= wsize as u16 {'
        New = 'if !(*match_start < wsize as u16) {'
        Failure = $null
    },
    @{
        Name = 'equivalent-rle-shift-block'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = '(*block_start).wrapping_sub(wsize as isize)'
        New = '(*block_start).wrapping_add(-(wsize as isize))'
        Failure = $null
    },
    @{
        Name = 'wrong-rle-shift-match-boundary'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = 'if *match_start >= wsize as u16 {'
        New = 'if *match_start > wsize as u16 {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-rle-shift-previous'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = '*prev_length = 0;'
        New = '*prev_length = 1;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-rle-shift-match-offset'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = '*match_start -= wsize as u16;'
        New = '*match_start -= 1;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-rle-shift-cursor'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = '*start -= wsize;'
        New = '*start -= wsize - 1;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-rle-shift-block'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = '(*block_start).wrapping_sub(wsize as isize)'
        New = '(*block_start).wrapping_add(wsize as isize)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-rle-shift-insert'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = '*insert = Ord::min(*insert, *start);'
        New = '*insert = Ord::max(*insert, *start);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-rle-shift-copy'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = 'slide(window, wsize);'
        New = 'let _ = wsize;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-rle-shift-paired-cursor'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = '*start -= wsize;'
        New = '*start = *start - wsize;'
        Additional = @(@{
            File = 'zlib-rs\src\deflate\window_slide.rs'
            Old = '*final(start) == *old(start) - wsize'
            New = '*old(start) == *final(start) + wsize'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-rle-shift-paired-cursor'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = '*start -= wsize;'
        New = '*start -= wsize - 1;'
        Additional = @(
            @{
                File = 'zlib-rs\src\deflate\window_slide.rs'
                Old = '*final(start) == *old(start) - wsize'
                New = '*final(start) == *old(start) - (wsize - 1)'
            },
            @{
                File = 'zlib-rs\src\deflate\window_slide.rs'
                Old = '0 < *final(start) <= wsize,'
                New = '0 < *final(start) <= wsize + 1,'
            }
        )
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-rle-slide-copy'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = 'old.copy_from_slice(new);'
        New = 'old.copy_from_slice(&new[..]);'
        Failure = $null
    },
    @{
        Name = 'equivalent-rle-slide-extent'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = 'window[..2 * wsize].split_at_mut(wsize)'
        New = 'window[..wsize * 2].split_at_mut(wsize)'
        Failure = $null
    },
    @{
        Name = 'wrong-rle-slide-direction'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = 'old.copy_from_slice(new);'
        New = 'new.copy_from_slice(old);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-rle-slide-extent'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = 'window[..2 * wsize].split_at_mut(wsize)'
        New = 'window[..2 * wsize - 1].split_at_mut(wsize)'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-rle-slide-tail'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = 'old.copy_from_slice(new);'
        New = 'old[..wsize - 1].copy_from_slice(&new[..wsize - 1]);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-rle-slide-previous'
        File = 'specs\encoder_match_prefix.rs'
        Old = "window.subrange((start - 1) as int, (start + readable) as int)`r`n            == input.subrange((position - 1) as int, (position + readable) as int)"
        New = "window.subrange(start as int, (start + readable) as int)`r`n            == input.subrange(position as int, (position + readable) as int)"
        DiagnosticFile = 'proofs\encoder_match_prefix.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-rle-slide-empty'
        File = 'specs\encoder_match_prefix.rs'
        Old = "let readable = if lookahead < 258 { lookahead } else { 258 };`r`n    0 < start && start + lookahead <= window.len()"
        New = "let readable: nat = if lookahead < 258 { 0 } else { 258 };`r`n    0 < start && start + lookahead <= window.len()"
        DiagnosticFile = 'proofs\encoder_match_prefix.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-rle-slide-paired-origin'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = 'old.copy_from_slice(new);'
        New = 'old.copy_from_slice(&new[..]);'
        Additional = @(@{
            File = 'specs\encoder_match_prefix.rs'
            Old = 'window.subrange((start - 1) as int, (start + readable) as int)'
            New = 'window.subrange((start - 1) as int, (readable + start) as int)'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-rle-slide-paired-origin'
        File = 'zlib-rs\src\deflate\window_slide.rs'
        Old = 'old.copy_from_slice(new);'
        New = 'old[..wsize - 1].copy_from_slice(&new[1..]);'
        Additional = @(@{
            File = 'specs\encoder_match_prefix.rs'
            Old = 'window.subrange((start - 1) as int, (start + readable) as int)'
            New = 'window.subrange(start as int, (start + readable + 1) as int)'
        })
        DiagnosticFile = 'proofs\encoder_match_prefix.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-rle-window-range'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'let scan = &window[start - 1..][..3 + 256];'
        New = 'let scan = &window[start - 1..][..259];'
        Failure = $null
    },
    @{
        Name = 'wrong-rle-window-start'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'let scan = &window[start - 1..][..3 + 256];'
        New = 'let scan = &window[start..][..3 + 256];'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-rle-window-size'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'let scan = &window[start - 1..][..3 + 256];'
        New = 'let scan = &window[start - 1..][..258];'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-rle-window-lookahead'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'let result = rle_probe(scan, lookahead, prior);'
        New = 'let result = rle_probe(scan, 258, prior);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-rle-window-prior'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'let result = rle_probe(scan, lookahead, prior);'
        New = 'let result = rle_probe(scan, lookahead, 0);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-rle-window-previous'
        File = 'specs\encoder_match_prefix.rs'
        Old = 'forall|index: int| -1 <= index < readable'
        New = 'forall|index: int| 0 <= index < readable'
        DiagnosticFile = 'proofs\encoder_match_prefix.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-rle-window-paired-origin'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'let scan = &window[start - 1..][..3 + 256];'
        New = 'let scan = &window[start - 1 + 0..][..3 + 256];'
        Additional = @(@{
            File = 'specs\encoder_match_prefix.rs'
            Old = "-1 <= index < readable ==>`r`n            #[trigger] input[position + index] == window[start + index]"
            New = "-1 <= index < readable ==>`r`n            #[trigger] input[position + index] == window[index + start]"
        })
        Failure = $null
    },
    @{
        Name = 'wrong-rle-window-paired-origin'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'let scan = &window[start - 1..][..3 + 256];'
        New = 'let scan = &window[start..][..3 + 256];'
        Additional = @(@{
            File = 'specs\encoder_match_prefix.rs'
            Old = "-1 <= index < readable ==>`r`n            #[trigger] input[position + index] == window[start + index]"
            New = "-1 <= index < readable ==>`r`n            #[trigger] input[position + index] == window[start + index + 1]"
        })
        DiagnosticFile = 'proofs\encoder_match_prefix.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-rle-available-bound'
        File = 'specs\encoder_match_prefix.rs'
        Old = "let readable = if lookahead < 258 { lookahead } else { 258 };`r`n    0 < start && start + lookahead <= input.len()"
        New = "let readable = if lookahead <= 258 { lookahead } else { 258 };`r`n    0 < start && start + lookahead <= input.len()"
        Failure = $null
    },
    @{
        Name = 'equivalent-rle-available-orientation'
        File = 'specs\encoder_match_prefix.rs'
        Old = "scan.take((readable + 1) as int)`r`n            == input.subrange((start - 1) as int, (start + readable) as int)"
        New = "input.subrange((start - 1) as int, (start + readable) as int)`r`n            == scan.take((readable + 1) as int)"
        Failure = $null
    },
    @{
        Name = 'wrong-rle-available-empty'
        File = 'specs\encoder_match_prefix.rs'
        Old = "let readable = if lookahead < 258 { lookahead } else { 258 };`r`n    0 < start && start + lookahead <= input.len()"
        New = "let readable: nat = if lookahead < 258 { 0 } else { 258 };`r`n    0 < start && start + lookahead <= input.len()"
        DiagnosticFile = 'proofs\encoder_match_prefix.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-rle-available-origin'
        File = 'specs\encoder_match_prefix.rs'
        Old = 'input.subrange((start - 1) as int, (start + readable) as int)'
        New = 'input.subrange(start as int, (start + readable + 1) as int)'
        DiagnosticFile = 'proofs\encoder_match_prefix.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-rle-available-previous'
        File = 'specs\encoder_match_prefix.rs'
        Old = "scan.take((readable + 1) as int)`r`n            == input.subrange((start - 1) as int, (start + readable) as int)"
        New = "scan.skip(1).take(readable as int)`r`n            == input.subrange(start as int, (start + readable) as int)"
        DiagnosticFile = 'proofs\encoder_match_prefix.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-rle-probe-prefix'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'if scan[0] == scan[1] && scan[1] == scan[2] {'
        New = 'if scan[1] == scan[0] && scan[2] == scan[1] {'
        Failure = $null
    },
    @{
        Name = 'equivalent-rle-probe-tail'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'let bytes = &scan[3..];'
        New = 'let bytes = &scan[3..259];'
        Failure = $null
    },
    @{
        Name = 'equivalent-rle-probe-clamp'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'let result = rle_finish(tail, lookahead);'
        New = 'let result = rle_finish(tail, lookahead + 0);'
        Failure = $null
    },
    @{
        Name = 'wrong-rle-probe-prefix'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'if scan[0] == scan[1] && scan[1] == scan[2] {'
        New = 'if scan[0] == scan[1] || scan[1] == scan[2] {'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-rle-probe-tail'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'let bytes = &scan[3..];'
        New = 'let bytes = &scan[2..];'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-rle-probe-byte'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'let tail = rle(scan[0], bytes);'
        New = 'let tail = rle(0, bytes);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-rle-probe-clamp'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'let result = rle_finish(tail, lookahead);'
        New = 'let result = rle_finish(tail, 258);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-rle-probe-prior'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = "        prior`n    }"
        New = "        0`n    }"
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-rle-probe-window-offset'
        File = 'specs\encoder_match_prefix.rs'
        Old = 'input.subrange((start - 1) as int, (start + 258) as int)'
        New = 'input.subrange(start as int, (start + 259) as int)'
        DiagnosticFile = 'zlib-rs\src\deflate\match_prefix.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-rle-probe-window-empty'
        File = 'specs\encoder_match_prefix.rs'
        Old = '0 < start && start + 258 <= input.len()'
        New = '0 <= start && start + 258 <= input.len()'
        DiagnosticFile = 'zlib-rs\src\deflate\match_prefix.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-rle-finish-prefix'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'let length = tail + 2;'
        New = 'let length = 2 + tail;'
        Failure = $null
    },
    @{
        Name = 'equivalent-rle-finish-clamp'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'let length = Ord::min(length, lookahead);'
        New = 'let length = Ord::min(lookahead, length);'
        Failure = $null
    },
    @{
        Name = 'wrong-rle-finish-prefix'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'let length = tail + 2;'
        New = 'let length = tail + 1;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-rle-finish-clamp'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'let length = Ord::min(length, lookahead);'
        New = 'let length = length;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-rle-finish-cap'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'Ord::min(length, super::tree_parameters::STD_MAX_MATCH)'
        New = 'Ord::min(length, super::tree_parameters::STD_MAX_MATCH - 1)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-rle-finish-history-first'
        File = 'specs\encoder_match_prefix.rs'
        Old = 'input[position as int - 1] == byte && input[position as int] == byte'
        New = 'input[position as int - 1] == byte'
        DiagnosticFile = 'proofs\encoder_match_prefix.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-rle-finish-history-second'
        File = 'specs\encoder_match_prefix.rs'
        Old = '&& input[position as int + 1] == byte'
        New = '&& true'
        DiagnosticFile = 'proofs\encoder_match_prefix.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-rle-finish-history-previous'
        File = 'specs\encoder_match_prefix.rs'
        Old = 'input[position as int - 1] == byte && input[position as int] == byte'
        New = 'input[position as int] == byte'
        DiagnosticFile = 'proofs\encoder_match_prefix.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-rle-finish-history-offset'
        File = 'specs\encoder_match_prefix.rs'
        Old = 'input.subrange((position + 2) as int, (position + 258) as int)'
        New = 'input.subrange((position + 1) as int, (position + 257) as int)'
        DiagnosticFile = 'proofs\encoder_match_prefix.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-match-rle-stride'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = '        offset += 8;'
        New = '        offset = offset + 8;'
        Failure = $null
    },
    @{
        Name = 'equivalent-match-rle-difference'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'if difference != 0 {'
        New = 'if 0 != difference {'
        Failure = $null
    },
    @{
        Name = 'equivalent-match-rle-word-index'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'let b = bytes[1];'
        New = 'let b = bytes[1usize];'
        Failure = $null
    },
    @{
        Name = 'wrong-match-rle-limit'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'while offset < 256 {'
        New = 'while offset < 248 {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-match-rle-stride'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = '        offset += 8;'
        New = '        offset += 7;'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-match-rle-result'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'return offset + count;'
        New = 'return offset + count + 1;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-match-rle-difference'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'if difference != 0 {'
        New = 'if difference == 0 {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-match-rle-word-index'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'let b = bytes[1];'
        New = 'let b = bytes[0];'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-match-rle-history-source'
        File = 'specs\encoder_match_prefix.rs'
        Old = 'position + src.len() <= input.len() && input[position as int - 1] == byte'
        New = 'position + src.len() <= input.len() && byte == input[position as int - 1]'
        Failure = $null
    },
    @{
        Name = 'wrong-match-rle-history-source'
        File = 'specs\encoder_match_prefix.rs'
        Old = 'position + src.len() <= input.len() && input[position as int - 1] == byte'
        New = 'position + src.len() <= input.len() && input[position as int] == byte'
        DiagnosticFile = 'proofs\encoder_match_prefix.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-match-rle-history-empty'
        File = 'specs\encoder_match_prefix.rs'
        Old = '0 < position && position + src.len() <= input.len()'
        New = '0 <= position && position + src.len() <= input.len()'
        DiagnosticFile = 'proofs\encoder_match_prefix.rs'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'equivalent-block-cost-capacity-selected-branch'
        File = 'specs\encoder_block_cost.rs'
        Old = 'if selected == fixed { fixed_bits } else { dynamic_bits }'
        New = 'if selected != fixed { dynamic_bits } else { fixed_bits }'
        Failure = $null
    },
    @{
        Name = 'wrong-block-cost-capacity-fixed-body'
        File = 'specs\encoder_block_cost.rs'
        Old = 'if selected == fixed { fixed_bits } else { dynamic_bits }'
        New = 'if selected == fixed { fixed_bits + 64 } else { dynamic_bits }'
        DiagnosticFile = 'proofs\encoder_block_cost.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-match-word-xor-commute'
        File = 'specs\encoder_match_prefix.rs'
        Old = '    word == left ^ right'
        New = '    word == right ^ left'
        Failure = $null
    },
    @{
        Name = 'equivalent-match-word-xor-identity'
        File = 'specs\encoder_match_prefix.rs'
        Old = '    word == left ^ right'
        New = '    word == (left ^ right) ^ 0u64'
        Failure = $null
    },
    @{
        Name = 'wrong-match-word-xor-or'
        File = 'specs\encoder_match_prefix.rs'
        Old = '    word == left ^ right'
        New = '    word == left | right'
        Failure = 'precondition not satisfied'
        DiagnosticFile = 'zlib-rs\src\deflate\match_prefix.rs'
    },
    @{
        Name = 'wrong-match-word-xor-and'
        File = 'specs\encoder_match_prefix.rs'
        Old = '    word == left ^ right'
        New = '    word == left & right'
        Failure = 'precondition not satisfied'
        DiagnosticFile = 'zlib-rs\src\deflate\match_prefix.rs'
    },
    @{
        Name = 'wrong-match-word-xor-offset'
        File = 'specs\encoder_match_prefix.rs'
        Old = '    word == left ^ right'
        New = '    word == (left ^ right) >> 8'
        Failure = 'precondition not satisfied'
        DiagnosticFile = 'zlib-rs\src\deflate\match_prefix.rs'
    },
    @{
        Name = 'equivalent-match-word-prefix-division'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = '    zeros as usize / 8'
        New = '    (zeros / 8) as usize'
        Failure = $null
    },
    @{
        Name = 'equivalent-match-word-prefix-operand'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'word.trailing_zeros()'
        New = '(word + 0).trailing_zeros()'
        Failure = $null
    },
    @{
        Name = 'wrong-match-word-prefix-division'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = '    zeros as usize / 8'
        New = '    zeros as usize / 7'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-match-word-prefix-direction'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'word.trailing_zeros()'
        New = 'word.leading_zeros()'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-match-word-prefix-operand'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'word.trailing_zeros()'
        New = '(!word).trailing_zeros()'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-match-word-prefix-rounding'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = '    zeros as usize / 8'
        New = '    (zeros as usize + 7) / 8'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-scalar-history-source'
        File = 'specs\encoder_match_prefix.rs'
        Old = 'right == input.subrange((position - distance) as int, (position - distance + right.len()) as int)'
        New = 'right == input.subrange((position + 0 - distance) as int, (position - distance + right.len()) as int)'
        Failure = $null
    },
    @{
        Name = 'wrong-scalar-history-source'
        File = 'specs\encoder_match_prefix.rs'
        Old = 'right == input.subrange((position - distance) as int, (position - distance + right.len()) as int)'
        New = 'right == input.subrange((position - distance + 1) as int, (position - distance + right.len() + 1) as int)'
        DiagnosticFile = 'proofs\encoder_match_prefix.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-scalar-history-zero-distance'
        File = 'specs\encoder_match_prefix.rs'
        Old = '0 < distance <= position && position + left.len() <= input.len()'
        New = '0 <= distance <= position && position + left.len() <= input.len()'
        DiagnosticFile = 'proofs\encoder_match_prefix.rs'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-scalar-history-target'
        File = 'specs\encoder_match_prefix.rs'
        Old = 'left == input.subrange(position as int, (position + left.len()) as int)'
        New = 'left == input.subrange((position - distance) as int, (position - distance + left.len()) as int)'
        DiagnosticFile = 'proofs\encoder_match_prefix.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-fixed-frame-width'
        File = 'zlib-rs\src\deflate\fixed_frame.rs'
        Old = 'bit_send::send_pending(storage, out, pending, word, count, value, 3);'
        New = 'bit_send::send_pending(storage, out, pending, word, count, value, 3u8);'
        Failure = $null
    },
    @{
        Name = 'equivalent-fixed-frame-last'
        File = 'zlib-rs\src\deflate\fixed_frame.rs'
        Old = 'let value = block_header::encode(BlockType::StaticTrees, last);'
        New = 'let value = block_header::encode(BlockType::StaticTrees, !!last);'
        Failure = $null
    },
    @{
        Name = 'wrong-fixed-frame-last'
        File = 'zlib-rs\src\deflate\fixed_frame.rs'
        Old = 'let value = block_header::encode(BlockType::StaticTrees, last);'
        New = 'let value = block_header::encode(BlockType::StaticTrees, !last);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-frame-type'
        File = 'zlib-rs\src\deflate\fixed_frame.rs'
        Old = 'let value = block_header::encode(BlockType::StaticTrees, last);'
        New = 'let value = block_header::encode(BlockType::DynamicTrees, last);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-frame-width'
        File = 'zlib-rs\src\deflate\fixed_frame.rs'
        Old = 'bit_send::send_pending(storage, out, pending, word, count, value, 3);'
        New = 'bit_send::send_pending(storage, out, pending, word, count, value, 2);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-frame-offset'
        File = 'zlib-rs\src\deflate\fixed_frame.rs'
        Old = 'bit_send::send_pending(storage, out, pending, word, count, value, 3);'
        New = 'bit_send::send_pending(storage, 0, pending, word, count, value, 3);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-frame-missing-prefix'
        File = 'zlib-rs\src\deflate\fixed_frame.rs'
        Old = 'bit_send::send_pending(storage, out, pending, word, count, value, 3);'
        New = ''
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-frame-capacity'
        File = 'zlib-rs\src\deflate\fixed_frame.rs'
        Old = '<= old(storage).len(),'
        New = '<= old(storage).len() + 8,'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-frame-paired-type'
        File = 'zlib-rs\src\deflate\block_header.rs'
        Old = 'StaticTrees = 1,'
        New = 'StaticTrees = 3,'
        Additional = @(@{
            File = 'specs\block_header.rs'
            Old = 'BlockType::StaticTrees => seq![last, true, false],'
            New = 'BlockType::StaticTrees => seq![last, true, true],'
        })
        DiagnosticFile = 'proofs\block_header.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-match-prefix-comparison'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'left[count] == right[count]'
        New = 'right[count] == left[count]'
        Failure = $null
    },
    @{
        Name = 'equivalent-match-prefix-step'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'count += 1;'
        New = 'count += 1usize;'
        Failure = $null
    },
    @{
        Name = 'wrong-match-prefix-comparison'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'left[count] == right[count]'
        New = 'left[count] != right[count]'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-match-prefix-step'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'count += 1;'
        New = 'count += 2;'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-match-prefix-limit'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'while count < 256 &&'
        New = 'while count < 255 &&'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-match-prefix-result'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = "    count`n}"
        New = "    count + 1`n}"
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-match-prefix-paired-comparison'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'left[count] == right[count]'
        New = 'right[count] == left[count]'
        Additional = @(@{
            File = 'specs\encoder_match_prefix.rs'
            Old = '#[trigger] left[index] == right[index]'
            New = '#[trigger] right[index] == left[index]'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-match-prefix-paired-comparison'
        File = 'zlib-rs\src\deflate\match_prefix.rs'
        Old = 'left[count] == right[count]'
        New = 'left[count] != right[count]'
        Additional = @(
            @{
                File = 'specs\encoder_match_prefix.rs'
                Old = '#[trigger] left[index] == right[index]'
                New = '#[trigger] left[index] != right[index]'
            },
            @{
                File = 'specs\encoder_match_prefix.rs'
                Old = 'left[count as int] != right[count as int]'
                New = 'left[count as int] == right[count as int]'
            }
        )
        DiagnosticFile = 'proofs\encoder_match_prefix.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-alignment-history-padding'
        File = 'specs\bitreader.rs'
        Old = 'history + Seq::new(((8 - history.len() % 8) % 8) as nat, |_: int| false)'
        New = 'history + Seq::new(((8 - history.len() % 8) % 8) as nat, |_: int| !true)'
        Failure = $null
    },
    @{
        Name = 'wrong-alignment-history-padding-value'
        File = 'specs\bitreader.rs'
        Old = 'history + Seq::new(((8 - history.len() % 8) % 8) as nat, |_: int| false)'
        New = 'history + Seq::new(((8 - history.len() % 8) % 8) as nat, |_: int| true)'
        DiagnosticFile = 'proofs\bit_flush.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-alignment-history-extra-octet'
        File = 'specs\bitreader.rs'
        Old = 'history + Seq::new(((8 - history.len() % 8) % 8) as nat, |_: int| false)'
        New = 'history + Seq::new((8 - history.len() % 8) as nat, |_: int| false)'
        DiagnosticFile = 'proofs\bit_flush.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-alignment-history-lost-prefix'
        File = 'specs\bitreader.rs'
        Old = 'history + Seq::new(((8 - history.len() % 8) % 8) as nat, |_: int| false)'
        New = 'Seq::new(((8 - history.len() % 8) % 8) as nat, |_: int| false)'
        DiagnosticFile = 'proofs\bit_flush.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-block-cost-capacity-incoming'
        File = 'specs\encoder_block_cost.rs'
        Old = 'incoming <= 64 && body <= (if selected == fixed { fixed_bits } else { dynamic_bits })'
        New = 'incoming < 65 && body <= (if selected == fixed { fixed_bits } else { dynamic_bits })'
        Failure = $null
    },
    @{
        Name = 'wrong-block-cost-capacity-incoming'
        File = 'specs\encoder_block_cost.rs'
        Old = 'incoming <= 64 && body <= (if selected == fixed { fixed_bits } else { dynamic_bits })'
        New = 'incoming <= 128 && body <= (if selected == fixed { fixed_bits } else { dynamic_bits })'
        DiagnosticFile = 'proofs\encoder_block_cost.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-block-cost-capacity-body'
        File = 'specs\encoder_block_cost.rs'
        Old = 'incoming <= 64 && body <= (if selected == fixed { fixed_bits } else { dynamic_bits })'
        New = 'incoming <= 64 && body <= (if selected == fixed { fixed_bits } else { dynamic_bits }) + 64'
        DiagnosticFile = 'proofs\encoder_block_cost.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-block-cost-capacity-forced'
        File = 'specs\encoder_block_cost.rs'
        Old = 'incoming <= 64 && body <= (if selected == fixed { fixed_bits } else { dynamic_bits })'
        New = 'incoming <= 64 && body <= dynamic_bits'
        DiagnosticFile = 'proofs\encoder_block_cost.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-dynamic-frame-width'
        File = 'zlib-rs\src\deflate\dynamic_frame.rs'
        Old = 'bit_send::send_pending(storage, out, pending, word, count, value, 3);'
        New = 'bit_send::send_pending(storage, out, pending, word, count, value, 3u8);'
        Failure = $null
    },
    @{
        Name = 'equivalent-dynamic-frame-last'
        File = 'zlib-rs\src\deflate\dynamic_frame.rs'
        Old = 'let value = block_header::encode(BlockType::DynamicTrees, last);'
        New = 'let value = block_header::encode(BlockType::DynamicTrees, !!last);'
        Failure = $null
    },
    @{
        Name = 'wrong-dynamic-frame-last'
        File = 'zlib-rs\src\deflate\dynamic_frame.rs'
        Old = 'let value = block_header::encode(BlockType::DynamicTrees, last);'
        New = 'let value = block_header::encode(BlockType::DynamicTrees, !last);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-frame-type'
        File = 'zlib-rs\src\deflate\dynamic_frame.rs'
        Old = 'let value = block_header::encode(BlockType::DynamicTrees, last);'
        New = 'let value = block_header::encode(BlockType::StaticTrees, last);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-frame-width'
        File = 'zlib-rs\src\deflate\dynamic_frame.rs'
        Old = 'bit_send::send_pending(storage, out, pending, word, count, value, 3);'
        New = 'bit_send::send_pending(storage, out, pending, word, count, value, 2);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-frame-offset'
        File = 'zlib-rs\src\deflate\dynamic_frame.rs'
        Old = 'bit_send::send_pending(storage, out, pending, word, count, value, 3);'
        New = 'bit_send::send_pending(storage, 0, pending, word, count, value, 3);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-frame-missing-prefix'
        File = 'zlib-rs\src\deflate\dynamic_frame.rs'
        Old = 'bit_send::send_pending(storage, out, pending, word, count, value, 3);'
        New = ''
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-frame-capacity'
        File = 'zlib-rs\src\deflate\dynamic_frame.rs'
        Old = '&& out as int + *old(pending) as int + 8 * ((*old(count) as int + 3'
        New = '&& out as int + *old(pending) as int + 8 * ((*old(count) as int'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-canonical-payload-width'
        File = 'specs\encoder_payload.rs'
        Old = 'values[symbol] as u8)'
        New = '(values[symbol] as int + 0) as u8)'
        Failure = $null
    },
    @{
        Name = 'equivalent-canonical-payload-concat'
        File = 'specs\encoder_payload.rs'
        Old = 'stream == left + right'
        New = 'left + right == stream'
        Failure = $null
    },
    @{
        Name = 'wrong-canonical-payload-codeword'
        File = 'specs\encoder_payload.rs'
        Old = 'h::canonical_prefix(values, symbol) as u64'
        New = '0u64'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\encoder_payload.rs'
    },
    @{
        Name = 'wrong-canonical-payload-width'
        File = 'specs\encoder_payload.rs'
        Old = 'values[symbol] as u8)'
        New = '(values[symbol] - 1) as u8)'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\encoder_payload.rs'
    },
    @{
        Name = 'wrong-canonical-payload-length-extra'
        File = 'specs\encoder_payload.rs'
        Old = '== offset as int + 3'
        New = '== offset as int + 4'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\encoder_payload.rs'
    },
    @{
        Name = 'wrong-canonical-payload-distance-extra'
        File = 'specs\encoder_payload.rs'
        Old = '== distance'
        New = '== distance as int + 1'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\encoder_payload.rs'
    },
    @{
        Name = 'wrong-canonical-payload-order'
        File = 'specs\encoder_payload.rs'
        Old = 'stream == left + right'
        New = 'stream == right + left'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\encoder_payload.rs'
    },
    @{
        Name = 'wrong-canonical-payload-assignment'
        File = 'specs\encoder_payload.rs'
        Old = 'used <= nodes.len() && tree::assigned(nodes, nodes, used, used)'
        New = 'used <= nodes.len()'
        Failure = 'assertion failed'
        DiagnosticFile = 'proofs\encoder_payload.rs'
    },
    @{
        Name = 'equivalent-dynamic-stream-payload-offset'
        File = 'zlib-rs\src\deflate\dynamic_stream.rs'
        Old = "    dynamic_block::emit(`n        storage,`n        out,"
        New = "    dynamic_block::emit(`n        storage,`n        out + 0,"
        Failure = $null
    },
    @{
        Name = 'equivalent-dynamic-stream-cost-order'
        File = 'specs\encoder_dynamic_stream.rs'
        Old = '+ literal[256].b as nat + records::dynamic_record_sum(literal, distance, tokens)'
        New = '+ records::dynamic_record_sum(literal, distance, tokens) + literal[256].b as nat'
        Failure = $null
    },
    @{
        Name = 'wrong-dynamic-stream-header-only'
        File = 'zlib-rs\src\deflate\dynamic_stream.rs'
        Old = '    dynamic_block::emit('
        New = "    return;`n    dynamic_block::emit("
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-stream-payload-offset'
        File = 'zlib-rs\src\deflate\dynamic_stream.rs'
        Old = "    dynamic_block::emit(`n        storage,`n        out,"
        New = "    dynamic_block::emit(`n        storage,`n        0,"
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-stream-lost-cache'
        File = 'zlib-rs\src\deflate\dynamic_stream.rs'
        Old = '    dynamic_block::emit('
        New = "    *word = 0;`n    dynamic_block::emit("
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-stream-eob-cost'
        File = 'specs\encoder_dynamic_stream.rs'
        Old = '+ literal[256].b as nat + records::dynamic_record_sum(literal, distance, tokens)'
        New = '+ records::dynamic_record_sum(literal, distance, tokens)'
        Failure = 'precondition not satisfied'
        DiagnosticFile = 'zlib-rs\src\deflate\dynamic_stream.rs'
    },
    @{
        Name = 'wrong-dynamic-stream-header-cost'
        File = 'specs\encoder_dynamic_stream.rs'
        Old = 'header::cost(codes, blcodes, left, right, schedules)'
        New = '0nat'
        Failure = 'precondition not satisfied'
        DiagnosticFile = 'zlib-rs\src\deflate\dynamic_stream.rs'
    },
    @{
        Name = 'wrong-dynamic-stream-empty-payload'
        File = 'zlib-rs\src\deflate\dynamic_stream.rs'
        Old = "        bytes,`n        literal,"
        New = "        &[],`n        literal,"
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'equivalent-dynamic-stream-paired-end'
        File = 'zlib-rs\src\deflate\dynamic_block.rs'
        Old = 'let value = end.code() as u64;'
        New = 'let value = end.code() as u64 + 0;'
        Failure = $null
        Additional = @(@{
            File = 'zlib-rs\src\deflate\dynamic_block.rs'
            Old = 'bits::buffered_bits(ltree@[256].a as u64, ltree@[256].b as u8)'
            New = 'bits::buffered_bits((ltree@[256].a as int + 0) as u64, ltree@[256].b as u8)'
        })
    },
    @{
        Name = 'wrong-dynamic-stream-paired-end'
        File = 'zlib-rs\src\deflate\dynamic_block.rs'
        Old = 'let value = end.code() as u64;'
        New = "let value = 0u64;`n    #[cfg(verus_keep_ghost)] proof! { crate::bit_proofs::empty_cache(end.b as u8, Seq::empty()); }"
        Failure = 'precondition not satisfied'
        DiagnosticFile = 'zlib-rs\src\deflate\dynamic_stream.rs'
        Additional = @(@{
            File = 'zlib-rs\src\deflate\dynamic_block.rs'
            Old = 'bits::buffered_bits(ltree@[256].a as u64, ltree@[256].b as u8)'
            New = 'bits::buffered_bits(0u64, ltree@[256].b as u8)'
        })
    },
    @{
        Name = 'equivalent-header-stream-literal-count'
        File = 'zlib-rs\src\deflate\header_stream.rs'
        Old = '        lcodes - 1,'
        New = '        lcodes - 1usize,'
        Failure = $null
    },
    @{
        Name = 'equivalent-header-stream-prefix-offset'
        File = 'zlib-rs\src\deflate\header_stream.rs'
        Old = "    header_prefix::emit(`n        storage,`n        out,"
        New = "    header_prefix::emit(`n        storage,`n        out + 0,"
        Failure = $null
    },
    @{
        Name = 'wrong-header-stream-prefix-only'
        File = 'zlib-rs\src\deflate\header_stream.rs'
        Old = '    trace!("\nbl tree: sent {}", *bits_sent);'
        New = '    return;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-header-stream-prefix-offset'
        File = 'zlib-rs\src\deflate\header_stream.rs'
        Old = "    header_prefix::emit(`n        storage,`n        out,"
        New = "    header_prefix::emit(`n        storage,`n        0,"
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-header-stream-literal-source'
        File = 'zlib-rs\src\deflate\header_stream.rs'
        Old = "        literal,`n        codes,`n        lcodes - 1,"
        New = "        distance,`n        codes,`n        dcodes - 1,"
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-header-stream-distance-count'
        File = 'zlib-rs\src\deflate\header_stream.rs'
        Old = '        dcodes - 1,'
        New = '        0,'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-header-stream-capacity'
        File = 'specs\encoder_header_stream.rs'
        Old = '14 + 3 * blcodes + runs::coded_tokens_cost'
        New = '13 + 3 * blcodes + runs::coded_tokens_cost'
        Failure = 'precondition not satisfied'
        DiagnosticFile = 'zlib-rs\src\deflate\header_stream.rs'
    },
    @{
        Name = 'wrong-header-stream-lost-prefix'
        File = 'specs\encoder_header_stream.rs'
        Old = 'prefix_bits(codes, lcodes, dcodes, blcodes)'
        New = 'Seq::<bool>::empty()'
        Failure = 'assertion failed'
        DiagnosticFile = 'zlib-rs\src\deflate\header_stream.rs'
    },
    @{
        Name = 'wrong-header-canonical-stream-codeword'
        File = 'specs\encoder_tree_runs.rs'
        Old = 'crate::huffman_specs::canonical_code(values, token.0 as int) as u16,'
        New = '0u16,'
        Failure = 'assertion failed'
        DiagnosticFile = 'proofs\encoder_tree_runs.rs'
    },
    @{
        Name = 'wrong-header-canonical-stream-width'
        File = 'specs\encoder_tree_runs.rs'
        Old = 'values[token.0 as int])'
        New = '(values[token.0 as int] - 1) as u16)'
        Failure = 'assertion failed'
        DiagnosticFile = 'proofs\encoder_tree_runs.rs'
    },
    @{
        Name = 'wrong-header-canonical-stream-token-order'
        File = 'specs\encoder_tree_runs.rs'
        Old = '+ canonical_token_bits(values, tokens.last())'
        New = '+ canonical_token_bits(values, tokens[0])'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\encoder_tree_runs.rs'
    },
    @{
        Name = 'equivalent-header-codebook-count-type'
        File = 'zlib-rs\src\deflate\tree_build.rs'
        Old = 'let counts = tree_finish::generate('
        New = 'let counts: [u16; 16] = tree_finish::generate('
        Failure = $null
    },
    @{
        Name = 'equivalent-header-codebook-zero-suffix'
        File = 'zlib-rs\src\deflate\tree_build.rs'
        Old = "    counts`n}"
        New = "    #[cfg(verus_keep_ghost)] proof_decl! { let ghost unchanged = tree@; }`n    if *max_code + 1 < elements { tree[*max_code + 1].b = 0; }`n    #[cfg(verus_keep_ghost)] proof! { assert(tree@ =~= unchanged); }`n    counts`n}"
        Failure = $null
    },
    @{
        Name = 'wrong-header-codebook-length-frame'
        File = 'zlib-rs\src\deflate\length_complete.rs'
        Old = "    counts`n}"
        New = "    if max_code + 1 < first_parent { tree[max_code + 1].b = 1; }`n    counts`n}"
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-header-codebook-finish-frame'
        File = 'zlib-rs\src\deflate\tree_finish.rs'
        Old = "    counts`n}"
        New = "    if max_code + 1 < first_parent { tree[max_code + 1].b = 1; }`n    counts`n}"
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-header-codebook-zero-suffix'
        File = 'zlib-rs\src\deflate\tree_build.rs'
        Old = "    counts`n}"
        New = "    if *max_code + 1 < elements { tree[*max_code + 1].b = 1; }`n    counts`n}"
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-header-codebook-stored-word'
        File = 'zlib-rs\src\deflate\tree_build.rs'
        Old = "    counts`n}"
        New = "    tree[*max_code].a ^= 1;`n    counts`n}"
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-header-codebook-prefix-premise'
        File = 'specs\encoder_header_prefix.rs'
        Old = '&& crate::huffman_specs::valid_prefix(counts, 15)'
        New = '&& counts.len() == 16'
        Failure = 'precondition not satisfied'
        DiagnosticFile = 'proofs\encoder_header_prefix.rs'
    },
    @{
        Name = 'wrong-header-codebook-assignment-premise'
        File = 'specs\encoder_header_prefix.rs'
        Old = 'crate::encoder_tree_specs::assigned(tree, tree, 19, 19)'
        New = 'tree.len() >= 19'
        Failure = 'precondition not satisfied'
        DiagnosticFile = 'proofs\encoder_header_prefix.rs'
    },
    @{
        Name = 'equivalent-header-prefix-step'
        File = 'zlib-rs\src\deflate\header_prefix.rs'
        Old = 'position += 1;'
        New = 'position += 1usize;'
        Failure = $null
    },
    @{
        Name = 'equivalent-header-prefix-wire'
        File = 'zlib-rs\src\deflate\header_prefix.rs'
        Old = 'StaticTreeDesc::BL_ORDER[rank];'
        New = 'StaticTreeDesc::BL_ORDER[rank + 0];'
        Failure = $null
    },
    @{
        Name = 'wrong-header-prefix-wire'
        File = 'zlib-rs\src\deflate\header_prefix.rs'
        Old = 'StaticTreeDesc::BL_ORDER[rank];'
        New = 'StaticTreeDesc::BL_ORDER[18 - rank];'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-header-prefix-count-order'
        File = 'zlib-rs\src\deflate\header_prefix.rs'
        Old = '0 => (literal, 5),'
        New = '0 => (distance, 5),'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-header-prefix-literal-width'
        File = 'zlib-rs\src\deflate\header_prefix.rs'
        Old = '0 => (literal, 5),'
        New = '0 => (literal, 4),'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-header-prefix-length-width'
        File = 'zlib-rs\src\deflate\header_prefix.rs'
        Old = '2 => (code_length, 4),'
        New = '2 => (code_length, 5),'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-header-prefix-skip-last'
        File = 'zlib-rs\src\deflate\header_prefix.rs'
        Old = 'while position < blcodes + 3 {'
        New = 'while position < blcodes + 2 {'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-header-prefix-capacity'
        File = 'zlib-rs\src\deflate\header_prefix.rs'
        Old = '+ 8 * ((*old(count) as int + 14 + 3 * blcodes as int) / 64) <= old(storage).len(),'
        New = '+ 8 * ((*old(count) as int + 14 + 3 * blcodes as int) / 65) <= old(storage).len(),'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-header-prefix-drop-history'
        File = 'zlib-rs\src\deflate\header_prefix.rs'
        Old = 'emitted = emitted + added;'
        New = 'emitted = added;'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-header-prefix-output-offset'
        File = 'zlib-rs\src\deflate\header_prefix.rs'
        Old = 'bit_send::send_pending(storage, out, pending, word, count, value, width);'
        New = 'bit_send::send_pending(storage, out + 1, pending, word, count, value, width);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-header-prefix-omitted-lengths'
        File = 'zlib-rs\src\deflate\header_prefix.rs'
        Old = "#[trigger] tree@[header::wire_symbol(rank) as int].b == 0,`r`n        *old(count) <= 64,"
        New = "#[trigger] tree@[header::wire_symbol(rank) as int].b <= 7,`r`n        *old(count) <= 64,"
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-header-prefix-length-domain'
        File = 'specs\encoder_header_prefix.rs'
        Old = '#[trigger] tree[index].b <= 7'
        New = '#[trigger] tree[index].b <= 8'
        Failure = 'requires not satisfied'
        DiagnosticFile = 'proofs\encoder_header_prefix.rs'
    },
    @{
        Name = 'equivalent-header-prefix-paired-width'
        File = 'zlib-rs\src\deflate\header_prefix.rs'
        Old = '_ => (length_word(tree, position - 3), 3),'
        New = '_ => (length_word(tree, position - 3), 3u8),'
        Failure = $null
        Additional = @(@{
            File = 'specs\encoder_header_prefix.rs'
            Old = 'tree[header::wire_symbol((used - 1) as nat) as int].b as u64, 3)'
            New = 'tree[header::wire_symbol((used - 1) as nat) as int].b as u64, 3u8)'
        })
    },
    @{
        Name = 'wrong-header-prefix-paired-width'
        File = 'zlib-rs\src\deflate\header_prefix.rs'
        Old = '_ => (length_word(tree, position - 3), 3),'
        New = '_ => (length_word(tree, position - 3), 4),'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\encoder_header_prefix.rs'
        Additional = @(@{
            File = 'specs\encoder_header_prefix.rs'
            Old = 'tree[header::wire_symbol((used - 1) as nat) as int].b as u64, 3)'
            New = 'tree[header::wire_symbol((used - 1) as nat) as int].b as u64, 4)'
        })
    },
    @{
        Name = 'equivalent-header-count-fields-literal'
        File = 'zlib-rs\src\deflate\header_counts.rs'
        Old = 'lcodes as u64 - 257;'
        New = 'lcodes as u64 - 257u64;'
        Failure = $null
    },
    @{
        Name = 'equivalent-header-count-fields-distance'
        File = 'zlib-rs\src\deflate\header_counts.rs'
        Old = 'dcodes as u64 - 1;'
        New = 'dcodes as u64 - (0 + 1);'
        Failure = $null
    },
    @{
        Name = 'wrong-header-count-fields-literal-offset'
        File = 'zlib-rs\src\deflate\header_counts.rs'
        Old = 'lcodes as u64 - 257;'
        New = 'lcodes as u64 - 256;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-header-count-fields-distance-offset'
        File = 'zlib-rs\src\deflate\header_counts.rs'
        Old = 'dcodes as u64 - 1;'
        New = 'dcodes as u64 - 0;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-header-count-fields-length-offset'
        File = 'zlib-rs\src\deflate\header_counts.rs'
        Old = 'blcodes as u64 - 4;'
        New = 'blcodes as u64 - 3;'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-header-count-fields-literal-domain'
        File = 'zlib-rs\src\deflate\header_counts.rs'
        Old = '257 <= lcodes <= 286'
        New = '257 <= lcodes <= 289'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-header-count-fields-distance-domain'
        File = 'zlib-rs\src\deflate\header_counts.rs'
        Old = '1 <= dcodes <= 30'
        New = '1 <= dcodes <= 33'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-header-count-fields-length-domain'
        File = 'zlib-rs\src\deflate\header_counts.rs'
        Old = '4 <= blcodes <= 19'
        New = '4 <= blcodes <= 20'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'equivalent-header-count-fields-paired-offset'
        File = 'zlib-rs\src\deflate\header_counts.rs'
        Old = 'dcodes as u64 - 1;'
        New = 'dcodes as u64 - (0 + 1);'
        Failure = $null
        Additional = @(@{
            File = 'specs\dynamic_header.rs'
            Old = '1 + bit_specs::low_first_value(source.subrange(5, 10)),'
            New = '(0 + 1) + bit_specs::low_first_value(source.subrange(5, 10)),'
        })
    },
    @{
        Name = 'wrong-header-count-fields-paired-offset'
        File = 'zlib-rs\src\deflate\header_counts.rs'
        Old = 'dcodes as u64 - 1;'
        New = 'dcodes as u64 - 0;'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\dynamic_header.rs'
        Additional = @(@{
            File = 'specs\dynamic_header.rs'
            Old = '1 + bit_specs::low_first_value(source.subrange(5, 10)),'
            New = '0 + bit_specs::low_first_value(source.subrange(5, 10)),'
        })
    },
    @{
        Name = 'equivalent-header-tree-emission-loop'
        File = 'zlib-rs\src\deflate\header_tree.rs'
        Old = 'while cursor <= max_code {'
        New = 'while cursor < max_code + 1 {'
        Failure = $null
    },
    @{
        Name = 'equivalent-header-tree-emission-previous'
        File = 'zlib-rs\src\deflate\header_tree.rs'
        Old = 'let mut previous = -1;'
        New = 'let mut previous = -1isize;'
        Failure = $null
    },
    @{
        Name = 'wrong-header-tree-emission-skip-first'
        File = 'zlib-rs\src\deflate\header_tree.rs'
        Old = 'let mut cursor = 0;'
        New = 'let mut cursor = 1;'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-header-tree-emission-previous'
        File = 'zlib-rs\src\deflate\header_tree.rs'
        Old = 'let mut previous = -1;'
        New = 'let mut previous = 0;'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-header-tree-emission-skip-last'
        File = 'zlib-rs\src\deflate\header_tree.rs'
        Old = 'while cursor <= max_code {'
        New = 'while cursor < max_code {'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-header-tree-emission-codes'
        File = 'zlib-rs\src\deflate\header_tree.rs'
        Old = '            codes,'
        New = '            tree,'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-header-tree-emission-offset'
        File = 'zlib-rs\src\deflate\header_tree.rs'
        Old = '            out,'
        New = '            out + 1,'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-header-tree-emission-domain'
        File = 'zlib-rs\src\deflate\header_tree.rs'
        Old = "forall|node: int| 0 <= node <= max_code ==> #[trigger] tree@[node].b <= 15,`n        *old(count) <= 64,"
        New = "forall|node: int| 0 <= node <= max_code ==> #[trigger] tree@[node].b <= 16,`n        *old(count) <= 64,"
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-header-tree-emission-capacity-ledger'
        File = 'zlib-rs\src\deflate\header_tree.rs'
        Old = '+ runs::coded_tokens_cost(codes@, model::tokens(values, cursor as int, ends))) / 64)'
        New = '+ runs::coded_tokens_cost(codes@, model::tokens(values, cursor as int, ends))) / 65)'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-header-tree-emission-drop-prefix'
        File = 'zlib-rs\src\deflate\header_tree.rs'
        Old = 'emitted = emitted + added;'
        New = 'emitted = added;'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'equivalent-header-run-emission-step'
        File = 'zlib-rs\src\deflate\header_run.rs'
        Old = 'index += 1;'
        New = 'index += 1u16;'
        Failure = $null
    },
    @{
        Name = 'equivalent-header-run-emission-literal'
        File = 'zlib-rs\src\deflate\header_run.rs'
        Old = '(value as usize, 0)'
        New = '(value as usize, 0u16)'
        Failure = $null
    },
    @{
        Name = 'wrong-header-run-emission-boundary'
        File = 'zlib-rs\src\deflate\header_run.rs'
        Old = 'if index < literals {'
        New = 'if index <= literals {'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-header-run-emission-literal-extra'
        File = 'zlib-rs\src\deflate\header_run.rs'
        Old = '(value as usize, 0)'
        New = '(value as usize, 1)'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-header-run-emission-repeat-extra'
        File = 'zlib-rs\src\deflate\header_run.rs'
        Old = '(repeat, extra)'
        New = '(repeat, 0)'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-header-run-emission-skip-first'
        File = 'zlib-rs\src\deflate\header_run.rs'
        Old = 'let mut index = 0u16;'
        New = 'let mut index = 1u16;'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-header-run-emission-skip-middle'
        File = 'zlib-rs\src\deflate\header_run.rs'
        Old = 'index += 1;'
        New = 'index += 2;'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-header-run-emission-capacity'
        File = 'zlib-rs\src\deflate\header_run.rs'
        Old = '*old(count) as int + runs::coded_tokens_cost(tree@, runs::tokens(run)) >= 64 ==>'
        New = '*old(count) as int + runs::coded_tokens_cost(tree@, runs::tokens(run)) >= 65 ==>'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-header-run-emission-domain'
        File = 'zlib-rs\src\deflate\header_run.rs'
        Old = 'requires runs::valid(run), runs::coded_tokens_ready(tree@, runs::tokens(run)),'
        New = 'requires runs::valid(run), tree.len() >= 19,'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-header-run-emission-bit-order'
        File = 'specs\encoder_tree_runs.rs'
        Old = 'else { coded_tokens_bits(tree, tokens.drop_last()) + coded_token_bits(tree, tokens.last()) }'
        New = 'else { coded_token_bits(tree, tokens.last()) + coded_tokens_bits(tree, tokens.drop_last()) }'
        Failure = 'invariant not satisfied'
        DiagnosticFile = 'zlib-rs\src\deflate\header_run.rs'
    },
    @{
        Name = 'equivalent-header-run-plan-repeat'
        File = 'zlib-rs\src\deflate\header_run.rs'
        Old = '(value, first as u16, 16, extra)'
        New = '(value, first as u16, 16usize, extra)'
        Failure = $null
    },
    @{
        Name = 'equivalent-header-run-plan-first'
        File = 'zlib-rs\src\deflate\header_run.rs'
        Old = '(value, first as u16, 16, extra)'
        New = '(value, if first { 1 } else { 0 }, 16, extra)'
        Failure = $null
    },
    @{
        Name = 'wrong-header-run-plan-literal-count'
        File = 'zlib-rs\src\deflate\header_run.rs'
        Old = 'Run::Literals { value, count } => (value, count, 0, 0),'
        New = 'Run::Literals { value, count } => (value, count - 1, 0, 0),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-header-run-plan-first'
        File = 'zlib-rs\src\deflate\header_run.rs'
        Old = '(value, first as u16, 16, extra)'
        New = '(value, 1, 16, extra)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-header-run-plan-omit-repeat'
        File = 'zlib-rs\src\deflate\header_run.rs'
        Old = '(value, first as u16, 16, extra)'
        New = '(value, first as u16, 0, extra)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-header-run-plan-short'
        File = 'zlib-rs\src\deflate\header_run.rs'
        Old = 'Run::ZeroShort { extra } => (0, 0, 17, extra),'
        New = 'Run::ZeroShort { extra } => (0, 0, 18, extra),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-header-run-plan-long'
        File = 'zlib-rs\src\deflate\header_run.rs'
        Old = 'Run::ZeroLong { extra } => (0, 0, 18, extra),'
        New = 'Run::ZeroLong { extra } => (0, 0, 17, extra),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-header-run-plan-extra'
        File = 'zlib-rs\src\deflate\header_run.rs'
        Old = '(value, first as u16, 16, extra)'
        New = '(value, first as u16, 16, extra + 1)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-header-run-plan-domain'
        File = 'zlib-rs\src\deflate\header_run.rs'
        Old = "requires runs::valid(run),`n    ensures result.0"
        New = "requires true,`n    ensures result.0"
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-header-run-plan-paired-symbol'
        File = 'zlib-rs\src\deflate\header_run.rs'
        Old = 'Run::ZeroShort { extra } => (0, 0, 17, extra),'
        New = 'Run::ZeroShort { extra } => (0, 0, 16 + 1, extra),'
        Failure = $null
        Additional = @(@{
            File = 'specs\encoder_tree_runs.rs'
            Old = 'Run::ZeroShort { extra } => seq![(17nat, extra as nat)],'
            New = 'Run::ZeroShort { extra } => seq![(16nat + 1, extra as nat)],'
        })
    },
    @{
        Name = 'wrong-header-run-plan-paired-symbol'
        File = 'zlib-rs\src\deflate\header_run.rs'
        Old = 'Run::ZeroShort { extra } => (0, 0, 17, extra),'
        New = 'Run::ZeroShort { extra } => (0, 0, 18, extra),'
        Failure = 'assertion failed'
        DiagnosticFile = 'zlib-rs\src\deflate\tree_run.rs'
        Additional = @(@{
            File = 'specs\encoder_tree_runs.rs'
            Old = 'Run::ZeroShort { extra } => seq![(17nat, extra as nat)],'
            New = 'Run::ZeroShort { extra } => seq![(18nat, extra as nat)],'
        })
    },
    @{
        Name = 'equivalent-header-token-emission-code'
        File = 'zlib-rs\src\deflate\header_token.rs'
        Old = 'bit_send::send_pending(storage, out, pending, word, count, code, width);'
        New = 'bit_send::send_pending(storage, out, pending, word, count, code + 0, width);'
        Failure = $null
    },
    @{
        Name = 'equivalent-header-token-emission-capacity'
        File = 'zlib-rs\src\deflate\header_token.rs'
        Old = 'out as int + *old(pending) as int + 8 <= old(storage).len(),'
        New = 'out as int + *old(pending) as int + (4 + 4) <= old(storage).len(),'
        Failure = $null
    },
    @{
        Name = 'wrong-header-token-emission-code'
        File = 'zlib-rs\src\deflate\header_token.rs'
        Old = 'bit_send::send_pending(storage, out, pending, word, count, code, width);'
        New = 'bit_send::send_pending(storage, out, pending, word, count, code + 1, width);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-header-token-emission-code-width'
        File = 'zlib-rs\src\deflate\header_token.rs'
        Old = 'bit_send::send_pending(storage, out, pending, word, count, code, width);'
        New = 'bit_send::send_pending(storage, out, pending, word, count, code, width - 1);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-header-token-emission-extra'
        File = 'zlib-rs\src\deflate\header_token.rs'
        Old = 'bit_send::send_pending(storage, out, pending, word, count, extra, extra_width);'
        New = 'bit_send::send_pending(storage, out, pending, word, count, extra + 1, extra_width);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-header-token-emission-extra-width'
        File = 'zlib-rs\src\deflate\header_token.rs'
        Old = 'bit_send::send_pending(storage, out, pending, word, count, extra, extra_width);'
        New = 'bit_send::send_pending(storage, out, pending, word, count, extra, 0);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-header-token-emission-skip-repeat'
        File = 'zlib-rs\src\deflate\header_token.rs'
        Old = 'if extra_width != 0 {'
        New = 'if extra_width == 0 {'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-header-token-emission-offset'
        File = 'zlib-rs\src\deflate\header_token.rs'
        Old = 'bit_send::send_pending(storage, out, pending, word, count, code, width);'
        New = 'bit_send::send_pending(storage, out + 1, pending, word, count, code, width);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-header-token-emission-capacity'
        File = 'zlib-rs\src\deflate\header_token.rs'
        Old = '*old(count) as int + runs::coded_token_size(tree@, (symbol as nat, extra as nat)) >= 64 ==>'
        New = '*old(count) as int + runs::coded_token_size(tree@, (symbol as nat, extra as nat)) >= 65 ==>'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'equivalent-header-token-fields-symbol'
        File = 'zlib-rs\src\deflate\header_words.rs'
        Old = '16 => 2,'
        New = '16usize => 2,'
        Failure = $null
    },
    @{
        Name = 'equivalent-header-token-fields-extra'
        File = 'zlib-rs\src\deflate\header_words.rs'
        Old = '        extra as u64,'
        New = '        (extra + 0) as u64,'
        Failure = $null
    },
    @{
        Name = 'wrong-header-token-fields-repeat-16'
        File = 'zlib-rs\src\deflate\header_words.rs'
        Old = '16 => 2,'
        New = '16 => 3,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-header-token-fields-repeat-17'
        File = 'zlib-rs\src\deflate\header_words.rs'
        Old = '17 => 3,'
        New = '17 => 2,'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-header-token-fields-repeat-18'
        File = 'zlib-rs\src\deflate\header_words.rs'
        Old = '18 => 7,'
        New = '18 => 6,'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-header-token-fields-literal-extra'
        File = 'zlib-rs\src\deflate\header_words.rs'
        Old = '_ => 0,'
        New = '_ => 1,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-header-token-fields-code'
        File = 'zlib-rs\src\deflate\header_words.rs'
        Old = '        node.code() as u64,'
        New = '        node.code() as u64 + 1,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-header-token-fields-code-width'
        File = 'zlib-rs\src\deflate\header_words.rs'
        Old = '        node.len() as u8,'
        New = '        node.len() as u8 + 1,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-header-token-fields-extra-value'
        File = 'zlib-rs\src\deflate\header_words.rs'
        Old = '        extra as u64,'
        New = '        extra as u64 + 1,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-header-token-fields-domain'
        File = 'zlib-rs\src\deflate\header_words.rs'
        Old = 'requires runs::coded_token_ready(tree@, (symbol as nat, extra as nat)),'
        New = 'requires tree.len() >= 19, symbol < 19, extra <= 127,'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'equivalent-header-token-fields-paired-width'
        File = 'zlib-rs\src\deflate\header_words.rs'
        Old = '18 => 7,'
        New = '18 => 3 + 4,'
        Failure = $null
        Additional = @(@{
            File = 'specs\dynamic_header.rs'
            Old = 'if symbol == 16 { 2 } else if symbol == 17 { 3 } else { 7 }'
            New = 'if symbol == 16 { 2 } else if symbol == 17 { 3 } else { 3 + 4 }'
        })
    },
    @{
        Name = 'wrong-header-token-fields-paired-width'
        File = 'zlib-rs\src\deflate\header_words.rs'
        Old = '18 => 7,'
        New = '18 => 6,'
        Failure = 'precondition not satisfied'
        Additional = @(@{
            File = 'specs\dynamic_header.rs'
            Old = 'if symbol == 16 { 2 } else if symbol == 17 { 3 } else { 7 }'
            New = 'if symbol == 16 { 2 } else if symbol == 17 { 3 } else { 6 }'
        })
    },
    @{
        Name = 'equivalent-constructed-header-cost-sum-order'
        File = 'specs\encoder_tree_runs.rs'
        Old = 'else { coded_tokens_cost(tree, tokens.drop_last()) + coded_token_size(tree, tokens.last()) }'
        New = 'else { coded_token_size(tree, tokens.last()) + coded_tokens_cost(tree, tokens.drop_last()) }'
        Failure = $null
    },
    @{
        Name = 'equivalent-constructed-header-cost-prefix-order'
        File = 'zlib-rs\src\deflate\tree_sequence.rs'
        Old = "`n                    + 3 * (result + 1) + 14,"
        New = "`n                    + 14 + 3 * (result + 1),"
        Failure = $null
    },
    @{
        Name = 'wrong-constructed-header-cost-literal-extra'
        File = 'specs\encoder_tree_runs.rs'
        Old = '+ if token.0 < 16 { 0nat } else { decoder::repeat_extra_width(token.0) }'
        New = '+ if token.0 < 16 { 1nat } else { decoder::repeat_extra_width(token.0) }'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\encoder_tree_runs.rs'
    },
    @{
        Name = 'wrong-constructed-header-cost-omit-token'
        File = 'specs\encoder_tree_runs.rs'
        Old = 'else { coded_tokens_cost(tree, tokens.drop_last()) + coded_token_size(tree, tokens.last()) }'
        New = 'else { coded_tokens_cost(tree, tokens.drop_last()) + 0 * coded_token_size(tree, tokens.last()) }'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\encoder_tree_runs.rs'
    },
    @{
        Name = 'wrong-constructed-header-cost-frequency-domain'
        File = 'proofs\encoder_tree_runs.rs'
        Old = '#[trigger] frequencies[symbol].a == model::occurrences(tokens, symbol as nat),'
        New = '#[trigger] frequencies[symbol].a >= model::occurrences(tokens, symbol as nat),'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-constructed-header-cost-extra-domain'
        File = 'proofs\encoder_tree_runs.rs'
        Old = 'model::code_length_extras(extra),'
        New = 'extra.len() >= 19,'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-constructed-header-cost-double-header'
        File = 'zlib-rs\src\deflate\tree_sequence.rs'
        Old = '+ runs::coded_tokens_cost(final(bl).dyn_tree@, cursor_model::pair_tokens('
        New = '+ 2 * runs::coded_tokens_cost(final(bl).dyn_tree@, cursor_model::pair_tokens('
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-constructed-header-cost-prefix-increment'
        File = 'zlib-rs\src\deflate\tree_sequence.rs'
        Old = "`n                    + 3 * (result + 1) + 14,"
        New = "`n                    + 3 * (result + 1) + 15,"
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-constructed-header-schedule-zero'
        File = 'specs\encoder_tree_cursor.rs'
        Old = 'tokens(left, 0, schedules.0) + tokens(right, 0, schedules.1)'
        New = 'tokens(left, 0int, schedules.0) + tokens(right, 0, schedules.1)'
        Failure = $null
    },
    @{
        Name = 'equivalent-constructed-header-schedule-witness'
        File = 'zlib-rs\src\deflate\tree_scan.rs'
        Old = 'before, bl_tree@, (left_ends, right_ends)));'
        New = 'before, bl_tree@, ((left_ends), right_ends)));'
        Failure = $null
    },
    @{
        Name = 'wrong-constructed-header-schedule-order'
        File = 'specs\encoder_tree_cursor.rs'
        Old = 'tokens(left, 0, schedules.0) + tokens(right, 0, schedules.1)'
        New = 'tokens(right, 0, schedules.1) + tokens(left, 0, schedules.0)'
        Failure = 'assertion failed'
        DiagnosticFile = 'zlib-rs\src\deflate\tree_scan.rs'
    },
    @{
        Name = 'wrong-constructed-header-schedule-distance-domain'
        File = 'specs\encoder_tree_cursor.rs'
        Old = 'complete(left, 0, schedules.0) && complete(right, 0, schedules.1)'
        New = 'complete(left, 0, schedules.0) && right.len() >= 0'
        Failure = 'precondition not satisfied'
        DiagnosticFile = 'proofs\encoder_tree_cursor.rs'
    },
    @{
        Name = 'wrong-constructed-header-schedule-reference'
        File = 'proofs\encoder_tree_cursor.rs'
        Old = 'requires model::complete_pair(left, right, reference),'
        New = 'requires reference.0.len() >= 0,'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-constructed-header-schedule-input-frequencies'
        File = 'zlib-rs\src\deflate\tree_scan.rs'
        Old = 'old(bl_tree)@, final(bl_tree)@, schedules),'
        New = 'old(bl_tree)@, old(bl_tree)@, schedules),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-constructed-header-schedule-input-codebook'
        File = 'zlib-rs\src\deflate\tree_sequence.rs'
        Old = '            final(bl).dyn_tree@),'
        New = '            old(bl).dyn_tree@),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-constructed-header-readiness-positive'
        File = 'proofs\encoder_tree_runs.rs'
        Old = 'model::occurrences(tokens, tokens[index].0) > 0,'
        New = 'model::occurrences(tokens, tokens[index].0) >= 1,'
        Failure = $null
    },
    @{
        Name = 'equivalent-constructed-header-readiness-symbol-bound'
        File = 'specs\encoder_tree_runs.rs'
        Old = 'tree.len() >= 19 && token.0 < 19'
        New = 'tree.len() >= 19 && token.0 <= 18'
        Failure = $null
    },
    @{
        Name = 'wrong-constructed-header-readiness-positive'
        File = 'proofs\encoder_tree_runs.rs'
        Old = 'model::occurrences(tokens, tokens[index].0) > 0,'
        New = 'model::occurrences(tokens, tokens[index].0) > 1,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-constructed-header-readiness-symbol-bound'
        File = 'proofs\encoder_tree_runs.rs'
        Old = 'ensures tokens[index].0 < 19,'
        New = 'ensures tokens[index].0 < 18,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-constructed-header-readiness-code-width'
        File = 'specs\encoder_tree_runs.rs'
        Old = '&& tree[token.0 as int].b <= 7'
        New = '&& tree[token.0 as int].b <= 6'
        Failure = 'assertion failed'
        DiagnosticFile = 'proofs\encoder_tree_runs.rs'
    },
    @{
        Name = 'wrong-constructed-header-readiness-extra-boundary'
        File = 'specs\encoder_tree_runs.rs'
        Old = 'else { token.1 < decoder::repeat_extra_limit(token.0) }'
        New = 'else { token.1 + 1 < decoder::repeat_extra_limit(token.0) }'
        Failure = 'assertion failed'
        DiagnosticFile = 'proofs\encoder_tree_runs.rs'
    },
    @{
        Name = 'wrong-constructed-header-readiness-input-tree'
        File = 'zlib-rs\src\deflate\tree_sequence.rs'
        Old = '#[trigger] runs::coded_tokens_ready(final(bl).dyn_tree@, tokens)'
        New = '#[trigger] runs::coded_tokens_ready(old(bl).dyn_tree@, tokens)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-constructed-header-readiness-frequency-tree'
        File = 'proofs\encoder_tree_runs.rs'
        Old = 'ensures model::coded_tokens_ready(codes, tokens),'
        New = 'ensures model::coded_tokens_ready(frequencies, tokens),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-dynamic-payload-budget-archive-guard'
        File = 'proofs\encoder_length_encoded_cost.rs'
        Old = "let node = nodes[index];`n        if node <= max_code {`n            assert(generated[node as int].a == original[node as int].a);"
        New = "let node = nodes[index];`n        if node < max_code + 1 {`n            assert(generated[node as int].a == original[node as int].a);"
        Failure = $null
    },
    @{
        Name = 'equivalent-dynamic-payload-budget-dummy-count'
        File = 'proofs\encoder_length_encoded_cost.rs'
        Old = '>= padding::count(selection::selected(original, elements).len()),'
        New = '>= 0 + padding::count(selection::selected(original, elements).len()),'
        Failure = $null
    },
    @{
        Name = 'wrong-dynamic-payload-budget-archive-skip'
        File = 'proofs\encoder_length_encoded_cost.rs'
        Old = "ensures sum::sum(heap.subrange(start as int + 1, heap.len() as int),`n            encoded::weight(generated, max_code, extra, base))"
        New = "ensures sum::sum(heap.subrange(start as int + 2, heap.len() as int),`n            encoded::weight(generated, max_code, extra, base))"
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-payload-budget-dummy-count'
        File = 'proofs\encoder_length_encoded_cost.rs'
        Old = '>= padding::count(selection::selected(original, elements).len()),'
        New = '>= 1 + padding::count(selection::selected(original, elements).len()),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-payload-budget-single-frequency-frame'
        File = 'proofs\encoder_length_encoded_cost.rs'
        Old = '#[trigger] frequencies[node].a > 0 ==>'
        New = '#[trigger] frequencies[node].a > 1 ==>'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-payload-budget-finish-codebook'
        File = 'zlib-rs\src\deflate\tree_finish.rs'
        Old = '+ encoded::fixed_prefix(old(tree)@, final(tree)@, extra@, base as nat, max_code as nat + 1),'
        New = '+ encoded::fixed_prefix(old(tree)@, old(tree)@, extra@, base as nat, max_code as nat + 1),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-payload-budget-build-increment'
        File = 'zlib-rs\src\deflate\tree_build.rs'
        Old = '+ encoded::fixed_prefix(old(tree)@, final(tree)@, extra@, base as nat, elements as nat),'
        New = '+ 1 + encoded::fixed_prefix(old(tree)@, final(tree)@, extra@, base as nat, elements as nat),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-payload-budget-descriptor-increment'
        File = 'zlib-rs\src\deflate\tree_desc.rs'
        Old = '+ encoded::fixed_prefix(old(desc).dyn_tree@, final(desc).dyn_tree@,'
        New = '+ 1 + encoded::fixed_prefix(old(desc).dyn_tree@, final(desc).dyn_tree@,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-payload-budget-sequence-exact'
        File = 'zlib-rs\src\deflate\tree_sequence.rs'
        Old = '&& *final(optimal) >= final(literal).dyn_tree@[256].b'
        New = '&& *final(optimal) == final(literal).dyn_tree@[256].b'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-dynamic-payload-cost-eob-index'
        File = 'proofs\encoder_symbols.rs'
        Old = '== literal[256].b + model::dynamic_record_sum(literal, distance, tokens),'
        New = '== literal[256int + 0].b + model::dynamic_record_sum(literal, distance, tokens),'
        Failure = $null
    },
    @{
        Name = 'equivalent-dynamic-payload-cost-append'
        File = 'proofs\encoder_symbols.rs'
        Old = '+ words::record_size(literal, distance, record.1, record.0),'
        New = '+ 0 + words::record_size(literal, distance, record.1, record.0),'
        Failure = $null
    },
    @{
        Name = 'wrong-dynamic-payload-cost-eob'
        File = 'proofs\encoder_symbols.rs'
        Old = '== literal[256].b + model::dynamic_record_sum(literal, distance, tokens),'
        New = '== literal[257].b + model::dynamic_record_sum(literal, distance, tokens),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-payload-cost-append'
        File = 'proofs\encoder_symbols.rs'
        Old = '+ words::record_size(literal, distance, record.1, record.0),'
        New = '+ 0 * words::record_size(literal, distance, record.1, record.0),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-payload-cost-length-extras'
        File = 'proofs\encoder_symbols.rs'
        Old = '#[trigger] length_extra[code] == crate::huffman_specs::length_extra((code + 257) as nat),'
        New = '#[trigger] length_extra[code] <= 255,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-payload-cost-distance-extras'
        File = 'proofs\encoder_symbols.rs'
        Old = '#[trigger] distance_extra[code] == crate::huffman_specs::distance_extra(code as nat),'
        New = '#[trigger] distance_extra[code] <= 255,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-payload-cost-constructor-eob'
        File = 'zlib-rs\src\deflate\tree_sequence.rs'
        Old = '== final(literal).dyn_tree@[256].b'
        New = '== final(literal).dyn_tree@[257].b'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-payload-cost-constructor-codebook'
        File = 'zlib-rs\src\deflate\tree_sequence.rs'
        Old = '&& encoded::fixed_prefix(old(literal).dyn_tree@, final(literal).dyn_tree@,'
        New = '&& encoded::fixed_prefix(old(literal).dyn_tree@, old(literal).dyn_tree@,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-constructed-record-readiness-positive'
        File = 'proofs\encoder_symbols.rs'
        Old = 'ensures model::literal_occurrences(tokens, tokens[position].1) > 0,'
        New = 'ensures model::literal_occurrences(tokens, tokens[position].1) >= 1,'
        Failure = $null
    },
    @{
        Name = 'equivalent-constructed-record-readiness-eob-index'
        File = 'zlib-rs\src\deflate\tree_sequence.rs'
        Old = 'words::node_ready(final(literal).dyn_tree@[256]),'
        New = 'words::node_ready(final(literal).dyn_tree@[256int + 0]),'
        Failure = $null
    },
    @{
        Name = 'wrong-constructed-record-readiness-positive'
        File = 'proofs\encoder_symbols.rs'
        Old = 'ensures model::literal_occurrences(tokens, tokens[position].1) > 0,'
        New = 'ensures model::literal_occurrences(tokens, tokens[position].1) > 1,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-constructed-record-readiness-eob-index'
        File = 'proofs\encoder_symbols.rs'
        Old = 'words::node_ready(literal[256]),'
        New = 'words::node_ready(literal[257]),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-constructed-record-readiness-distance-domain'
        File = 'proofs\encoder_symbols.rs'
        Old = 'model::valid_records(tokens), model::literal_histogram(before_literal, tokens),'
        New = 'tokens.len() >= 0, model::literal_histogram(before_literal, tokens),'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-constructed-record-readiness-swapped-trees'
        File = 'proofs\encoder_symbols.rs'
        Old = "ensures model::dynamic_records_ready(literal, distance, tokens),`n        words::node_ready(literal[256]),"
        New = "ensures model::dynamic_records_ready(distance, literal, tokens),`n        words::node_ready(literal[256]),"
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-constructed-record-readiness-input-literal'
        File = 'zlib-rs\src\deflate\tree_sequence.rs'
        Old = 'symbols::dynamic_records_ready(final(literal).dyn_tree@, final(distance).dyn_tree@, tokens),'
        New = 'symbols::dynamic_records_ready(old(literal).dyn_tree@, final(distance).dyn_tree@, tokens),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-constructed-record-readiness-input-distance'
        File = 'zlib-rs\src\deflate\tree_sequence.rs'
        Old = 'symbols::dynamic_records_ready(final(literal).dyn_tree@, final(distance).dyn_tree@, tokens),'
        New = 'symbols::dynamic_records_ready(final(literal).dyn_tree@, old(distance).dyn_tree@, tokens),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-dynamic-block-loop-eob-index'
        File = 'zlib-rs\src\deflate\dynamic_block.rs'
        Old = 'let end = ltree[256];'
        New = 'let end = ltree[256 + 0];'
        Failure = $null
    },
    @{
        Name = 'equivalent-dynamic-block-loop-record-offset'
        File = 'zlib-rs\src\deflate\dynamic_block.rs'
        Old = 'match_words::dynamic_record(ltree, dtree, byte, distance)'
        New = 'match_words::dynamic_record(ltree, dtree, byte + 0, distance)'
        Failure = $null
    },
    @{
        Name = 'wrong-dynamic-block-loop-eob-value'
        File = 'zlib-rs\src\deflate\dynamic_block.rs'
        Old = 'let value = end.code() as u64;'
        New = 'let value = 0u64;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-block-loop-skip-record'
        File = 'zlib-rs\src\deflate\dynamic_block.rs'
        Old = 'let (field, width) = match_words::dynamic_record(ltree, dtree, byte, distance);'
        New = 'let _ = cursor.next(); let (field, width) = match_words::dynamic_record(ltree, dtree, byte, distance);'
        Failure = 'invariant not satisfied at end of loop body'
    },
    @{
        Name = 'wrong-dynamic-block-loop-eob-cell'
        File = 'zlib-rs\src\deflate\dynamic_block.rs'
        Old = 'let end = ltree[256];'
        New = 'let end = ltree[257];'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-block-loop-eob-width'
        File = 'zlib-rs\src\deflate\dynamic_block.rs'
        Old = 'let width = end.len() as u8;'
        New = 'let width = 7u8;'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-block-loop-capacity'
        File = 'zlib-rs\src\deflate\dynamic_block.rs'
        Old = '/ 64) <= old(storage).len(),'
        New = '/ 64) <= old(storage).len() + 1,'
        Failure = 'invariant not satisfied before loop'
    },
    @{
        Name = 'wrong-dynamic-block-loop-output-count'
        File = 'zlib-rs\src\deflate\dynamic_block.rs'
        Old = '*final(pending) as int == *old(pending) as int'
        New = '*final(pending) as int == *old(pending) as int + 8'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-block-loop-residual-count'
        File = 'zlib-rs\src\deflate\dynamic_block.rs'
        Old = '*final(count) as int == (*old(count) as int'
        New = '*final(count) as int + 1 == (*old(count) as int'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-block-loop-record-cost'
        File = 'specs\encoder_symbols.rs'
        Old = 'words::record_size(literal, distance, tokens.first().1, tokens.first().0)'
        New = 'words::record_size(literal, distance, tokens.first().1, tokens.first().0) + 1'
        DiagnosticFile = 'proofs\encoder_symbols.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-block-loop-literal-model'
        File = 'specs\encoder_symbols.rs'
        Old = 'field.0 == literal[record.1 as int].a as u64'
        New = 'field.0 == (literal[record.1 as int].a as u64 ^ 1)'
        DiagnosticFile = 'zlib-rs\src\deflate\dynamic_block.rs'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-block-loop-eob-readiness'
        File = 'zlib-rs\src\deflate\dynamic_block.rs'
        Old = 'words::node_ready(ltree@[256]),'
        New = 'ltree@[256].b <= 15,'
        Failure = 'invariant not satisfied before loop'
    },
    @{
        Name = 'equivalent-dynamic-record-word-literal-index'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'let node = ltree[lc as usize];'
        New = 'let node = ltree[lc as usize + 0];'
        Failure = $null
    },
    @{
        Name = 'equivalent-dynamic-record-word-match-offset'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'let (word, width) = matched(ltree, dtree, lc, dist);'
        New = 'let (word, width) = matched(ltree, dtree, lc + 0, dist);'
        Failure = $null
    },
    @{
        Name = 'wrong-dynamic-record-word-literal-index'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'let node = ltree[lc as usize];'
        New = 'let node = ltree[(lc ^ 1) as usize];'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-record-word-match-offset'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'let (word, width) = matched(ltree, dtree, lc, dist);'
        New = 'let (word, width) = matched(ltree, dtree, 0, dist);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-record-word-lower-bound'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'ensures 1 <= result.1 <= 48,'
        New = 'ensures 2 <= result.1 <= 48,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-record-word-upper-bound'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'ensures 1 <= result.1 <= 48,'
        New = 'ensures 1 <= result.1 <= 47,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-record-word-literal-size'
        File = 'specs\encoder_match_words.rs'
        Old = 'if value == 0 { literal[offset as int].b as nat }'
        New = 'if value == 0 { literal[offset as int].b as nat + 1 }'
        DiagnosticFile = 'zlib-rs\src\deflate\match_words.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-record-word-length-extra'
        File = 'specs\encoder_match_words.rs'
        Old = '+ h::length_extra(length_code + 257)'
        New = '+ h::length_extra(length_code + 257) + 1'
        DiagnosticFile = 'proofs\encoder_match_words.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-record-word-literal-readiness'
        File = 'specs\encoder_match_words.rs'
        Old = 'node_ready(literal[offset as int])'
        New = 'literal[offset as int].b <= 15'
        DiagnosticFile = 'zlib-rs\src\deflate\match_words.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-record-word-distance-readiness'
        File = 'specs\encoder_match_words.rs'
        Old = 'node_ready(distance[code as int])'
        New = 'distance[code as int].b <= 15'
        DiagnosticFile = 'zlib-rs\src\deflate\match_words.rs'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'equivalent-fixed-block-loop-eob-index'
        File = 'zlib-rs\src\deflate\fixed_block.rs'
        Old = 'let end = static_tables::STATIC_LTREE[256];'
        New = 'let end = static_tables::STATIC_LTREE[256 + 0];'
        Failure = $null
    },
    @{
        Name = 'equivalent-fixed-block-loop-record-tuple'
        File = 'zlib-rs\src\deflate\fixed_block.rs'
        Old = 'match_words::fixed_record(byte, distance)'
        New = 'match_words::fixed_record((byte, distance).0, (byte, distance).1)'
        Failure = $null
    },
    @{
        Name = 'wrong-fixed-block-loop-record-value'
        File = 'zlib-rs\src\deflate\fixed_block.rs'
        Old = 'match_words::fixed_record(byte, distance)'
        New = 'match_words::fixed_record(if distance == 0 && byte == 0 { 1 } else { byte }, distance)'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-block-loop-skip-record'
        File = 'zlib-rs\src\deflate\fixed_block.rs'
        Old = 'let (field, width) = match_words::fixed_record(byte, distance);'
        New = 'let _ = cursor.next(); let (field, width) = match_words::fixed_record(byte, distance);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-fixed-block-loop-eob-cell'
        File = 'zlib-rs\src\deflate\fixed_block.rs'
        Old = 'let end = static_tables::STATIC_LTREE[256];'
        New = 'let end = static_tables::STATIC_LTREE[257];'
        Additional = @(@{
            File = 'zlib-rs\src\deflate\fixed_block.rs'
            Old = 'crate::encoder_match_word_proofs::fixed_literal_ready(256);'
            New = 'crate::encoder_match_word_proofs::fixed_literal_ready(257);'
        })
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-block-loop-omit-eob'
        File = 'zlib-rs\src\deflate\fixed_block.rs'
        Old = 'bit_send::send_pending(storage, out, pending, word, count, value, width);'
        New = 'bit_send::send_pending(storage, out, pending, word, count, value, 0);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-block-loop-output-count'
        File = 'zlib-rs\src\deflate\fixed_block.rs'
        Old = '*final(pending) as int == *old(pending) as int'
        New = '*final(pending) as int == *old(pending) as int + 8'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-block-loop-capacity'
        File = 'zlib-rs\src\deflate\fixed_block.rs'
        Old = '<= old(storage).len(),'
        New = '<= old(storage).len() + 1,'
        Failure = 'invariant not satisfied before loop'
    },
    @{
        Name = 'wrong-fixed-block-loop-residual-count'
        File = 'zlib-rs\src\deflate\fixed_block.rs'
        Old = '*final(count) as int == (*old(count) as int'
        New = '*final(count) as int + 1 == (*old(count) as int'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-block-loop-field-order'
        File = 'specs\encoder_symbols.rs'
        Old = 'field_bits(fields.drop_last())'
        New = 'crate::bit_specs::buffered_bits(fields.last().0, fields.last().1)'
        Additional = @(@{
            File = 'specs\encoder_symbols.rs'
            Old = '+ crate::bit_specs::buffered_bits(fields.last().0, fields.last().1)'
            New = '+ field_bits(fields.drop_last())'
        })
        DiagnosticFile = 'proofs\encoder_symbols.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-block-loop-literal-model'
        File = 'specs\encoder_symbols.rs'
        Old = 'field.0 == crate::encoder_fixed_specs::literal(record.1 as int).a as u64'
        New = 'field.0 == (crate::encoder_fixed_specs::literal(record.1 as int).a as u64 ^ 1)'
        DiagnosticFile = 'zlib-rs\src\deflate\fixed_block.rs'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-block-loop-prefix-order'
        File = 'proofs\pending.rs'
        Old = 'initialized_append(before, after, out, prefix, bytes, start);'
        New = 'initialized_append(before, after, out, bytes, prefix, start);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-block-loop-bit-history-order'
        File = 'proofs\encoder_symbols.rs'
        Old = 'ensures (emitted + added) + after == incoming + (fields + field),'
        New = 'ensures (emitted + added) + after == incoming + (field + fields),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-physical-overflow-bytes'
        File = 'zlib-rs\src\deflate\bit_overflow.rs'
        Old = 'super::pending_storage::extend(storage, out, pending, &bytes);'
        New = 'super::pending_storage::extend(storage, out, pending, &bytes[..]);'
        Failure = $null
    },
    @{
        Name = 'wrong-physical-overflow-bytes'
        File = 'zlib-rs\src\deflate\bit_overflow.rs'
        Old = 'super::pending_storage::extend(storage, out, pending, &bytes);'
        New = 'super::pending_storage::extend(storage, out, pending, &[0; 8]);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-physical-overflow-total'
        File = 'zlib-rs\src\deflate\bit_overflow.rs'
        Old = 'finish(word, count, value, total);'
        New = 'finish(word, count, value, total + 0);'
        Failure = $null
    },
    @{
        Name = 'wrong-physical-overflow-count'
        File = 'zlib-rs\src\deflate\bit_overflow.rs'
        Old = 'finish(word, count, value, total);'
        New = 'finish(word, count, value, total); *count = 0;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-physical-overflow-write'
        File = 'zlib-rs\src\deflate\bit_overflow.rs'
        Old = 'super::pending_storage::extend(storage, out, pending, &bytes);'
        New = 'let _ = &bytes;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-physical-alignment-width'
        File = 'zlib-rs\src\deflate\bit_flush.rs'
        Old = 'let (bytes, emitted) = aligned_bytes(*word, *count);'
        New = 'let (bytes, emitted) = aligned_bytes(*word, 0 + *count);'
        Failure = $null
    },
    @{
        Name = 'wrong-physical-alignment-word'
        File = 'zlib-rs\src\deflate\bit_flush.rs'
        Old = 'let (bytes, emitted) = aligned_bytes(*word, *count);'
        New = 'let (bytes, emitted) = aligned_bytes(0, *count);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-physical-alignment-rounding'
        File = 'zlib-rs\src\deflate\bit_flush.rs'
        Old = 'let (bytes, emitted) = aligned_bytes(*word, *count);'
        New = 'let (bytes, emitted) = flush_bytes(*word, *count);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-physical-alignment-used'
        File = 'zlib-rs\src\deflate\bit_flush.rs'
        Old = 'finish_align(word, count, used);'
        New = 'finish_align(word, count, used); *used = 8;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-physical-flush-width'
        File = 'zlib-rs\src\deflate\bit_flush.rs'
        Old = 'let (src, keep_bytes) = flush_bytes(*word, *count);'
        New = 'let (src, keep_bytes) = flush_bytes(*word, 0 + *count);'
        Failure = $null
    },
    @{
        Name = 'wrong-physical-flush-word'
        File = 'zlib-rs\src\deflate\bit_flush.rs'
        Old = 'let (src, keep_bytes) = flush_bytes(*word, *count);'
        New = 'let (src, keep_bytes) = flush_bytes(0, *count);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-physical-flush-prefix'
        File = 'zlib-rs\src\deflate\bit_flush.rs'
        Old = 'super::pending_storage::extend(storage, out, pending, &src[..keep_bytes]);'
        New = 'super::pending_storage::extend(storage, out, pending, &src[..keep_bytes + 0]);'
        Failure = $null
    },
    @{
        Name = 'wrong-physical-flush-prefix'
        File = 'zlib-rs\src\deflate\bit_flush.rs'
        Old = 'super::pending_storage::extend(storage, out, pending, &src[..keep_bytes]);'
        New = 'super::pending_storage::extend(storage, out, pending, &src[..0]);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-physical-flush-suffix'
        File = 'zlib-rs\src\deflate\bit_flush.rs'
        Old = 'finish_flush(word, count);'
        New = '*word = 0; *count = 0;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-pending-view-commit'
        File = 'zlib-rs\src\deflate\pending_storage.rs'
        Old = '*pending = next_pending;'
        New = '*pending = next_pending + 0;'
        Failure = $null
    },
    @{
        Name = 'wrong-pending-view-commit'
        File = 'zlib-rs\src\deflate\pending_storage.rs'
        Old = '*pending = next_pending;'
        New = '*pending = bytes.len();'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-pending-view-start'
        File = 'zlib-rs\src\deflate\pending_storage.rs'
        Old = 'append(storage, start, bytes);'
        New = 'append(storage, start + 0, bytes);'
        Failure = $null
    },
    @{
        Name = 'wrong-pending-view-start'
        File = 'zlib-rs\src\deflate\pending_storage.rs'
        Old = 'append(storage, start, bytes);'
        New = 'append(storage, out, bytes);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-pending-view-inhabited-model'
        File = 'specs\pending.rs'
        Old = '0 <= out && out + bytes.len() <= storage.len()'
        New = '0 <= out && out + bytes.len() <= storage.len() && bytes.len() >= 0'
        Failure = $null
    },
    @{
        Name = 'wrong-pending-view-inhabited-model'
        File = 'specs\pending.rs'
        Old = '0 <= out && out + bytes.len() <= storage.len()'
        New = '0 <= out && out + bytes.len() <= storage.len() && bytes.len() == 0'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\pending.rs'
    },
    @{
        Name = 'wrong-pending-view-empty-model'
        File = 'specs\pending.rs'
        Old = '0 <= out && out + bytes.len() <= storage.len()'
        New = '0 < out && out + bytes.len() <= storage.len()'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'zlib-rs\src\deflate\pending_state.rs'
    },
    @{
        Name = 'equivalent-pending-storage-start'
        File = 'zlib-rs\src\deflate\pending_storage.rs'
        Old = 'write(&mut storage[start..][..bytes.len()], bytes);'
        New = 'write(&mut storage[(start + 0)..][..bytes.len()], bytes);'
        Failure = $null
    },
    @{
        Name = 'wrong-pending-storage-start'
        File = 'zlib-rs\src\deflate\pending_storage.rs'
        Old = 'write(&mut storage[start..][..bytes.len()], bytes);'
        New = 'write(&mut storage[..bytes.len()], bytes);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'equivalent-pending-storage-byte'
        File = 'zlib-rs\src\deflate\pending_storage.rs'
        Old = 'storage[index].write(bytes[index]);'
        New = 'storage[index].write(bytes[index].wrapping_add(0));'
        Failure = $null
    },
    @{
        Name = 'wrong-pending-storage-byte'
        File = 'zlib-rs\src\deflate\pending_storage.rs'
        Old = 'storage[index].write(bytes[index]);'
        New = 'storage[index].write(bytes[index] ^ 1);'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'equivalent-pending-storage-step'
        File = 'zlib-rs\src\deflate\pending_storage.rs'
        Old = 'index += 1;'
        New = 'index = 1 + index;'
        Failure = $null
    },
    @{
        Name = 'wrong-pending-storage-step'
        File = 'zlib-rs\src\deflate\pending_storage.rs'
        Old = 'index += 1;'
        New = 'index += 2;'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-pending-storage-tail'
        File = 'zlib-rs\src\deflate\pending_storage.rs'
        Old = 'while index < bytes.len() {'
        New = 'while index < bytes.len() && index != bytes.len() - 1 {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-pending-storage-initialized-model'
        File = 'specs\pending.rs'
        Old = '== vstd::raw_ptr::MemContents::Init(bytes[index])'
        New = '== vstd::raw_ptr::MemContents::Init(bytes[index]) && true'
        Failure = $null
    },
    @{
        Name = 'wrong-pending-storage-initialized-model'
        File = 'specs\pending.rs'
        Old = '== vstd::raw_ptr::MemContents::Init(bytes[index])'
        New = '== vstd::raw_ptr::MemContents::Init(bytes[index]) || true'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\pending.rs'
    },
    @{
        Name = 'equivalent-pending-storage-paired-contract'
        File = 'zlib-rs\src\deflate\pending_storage.rs'
        Old = 'storage[index].write(bytes[index]);'
        New = 'storage[index].write(bytes[index].wrapping_add(0));'
        Additional = @(
            @{
                File = 'zlib-rs\src\deflate\pending_storage.rs'
                Old = 'vstd::raw_ptr::MemContents::Init(bytes@[index])'
                New = 'vstd::raw_ptr::MemContents::Init((bytes@[index] as int + 0) as u8)'
            },
            @{
                File = 'zlib-rs\src\deflate\pending_storage.rs'
                Old = 'vstd::raw_ptr::MemContents::Init(bytes@[done])'
                New = 'vstd::raw_ptr::MemContents::Init((bytes@[done] as int + 0) as u8)'
            }
        )
        Failure = $null
    },
    @{
        Name = 'wrong-pending-storage-paired-contract'
        File = 'zlib-rs\src\deflate\pending_storage.rs'
        Old = 'storage[index].write(bytes[index]);'
        New = 'storage[index].write(bytes[index] ^ 1);'
        Additional = @(
            @{
                File = 'zlib-rs\src\deflate\pending_storage.rs'
                Old = 'vstd::raw_ptr::MemContents::Init(bytes@[index])'
                New = 'vstd::raw_ptr::MemContents::Init(bytes@[index] ^ 1u8)'
            },
            @{
                File = 'zlib-rs\src\deflate\pending_storage.rs'
                Old = 'vstd::raw_ptr::MemContents::Init(bytes@[done])'
                New = 'vstd::raw_ptr::MemContents::Init(bytes@[done] ^ 1u8)'
            }
        )
        Failure = 'precondition not satisfied'
        DiagnosticFile = 'zlib-rs\src\deflate\pending_storage.rs'
    },
    @{
        Name = 'equivalent-encoder-ready-entry-model'
        File = 'specs\encoder_tree.rs'
        Old = 'node.a as u64, before[index].b as u8, Seq::<bool>::empty())'
        New = 'node.a as u64, before[index].b as u8, Seq::<bool>::empty()) && true'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-ready-entry-model'
        File = 'specs\encoder_tree.rs'
        Old = 'node.a as u64, before[index].b as u8, Seq::<bool>::empty())'
        New = 'node.a as u64, before[index].b as u8, Seq::<bool>::empty()) || true'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\encoder_match_words.rs'
    },
    @{
        Name = 'equivalent-encoder-ready-word-model'
        File = 'specs\encoder_match_words.rs'
        Old = '1 <= node.b <= 15 && bits::cached_suffix(node.a as u64, node.b as u8, Seq::empty())'
        New = 'bits::cached_suffix(node.a as u64, node.b as u8, Seq::empty()) && 1 <= node.b <= 15'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-ready-word-model'
        File = 'specs\encoder_match_words.rs'
        Old = '1 <= node.b <= 15 && bits::cached_suffix(node.a as u64, node.b as u8, Seq::empty())'
        New = '1 <= node.b <= 15'
        Failure = 'precondition not satisfied'
        DiagnosticFile = 'zlib-rs\src\deflate\match_words.rs'
    },
    @{
        Name = 'equivalent-encoder-fixed-word-step'
        File = 'zlib-rs\src\deflate\static_tables.rs'
        Old = 'lc += 1;'
        New = 'lc = 1 + lc;'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-fixed-word-step'
        File = 'zlib-rs\src\deflate\static_tables.rs'
        Old = 'lc += 1;'
        New = 'lc += 2;'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'equivalent-encoder-fixed-word-store'
        File = 'zlib-rs\src\deflate\static_tables.rs'
        Old = 'table[lc] = Value::new(code as u16, len as u16);'
        New = 'table[lc] = Value { a: code as u16, b: len as u16 };'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-fixed-word-code'
        File = 'zlib-rs\src\deflate\static_tables.rs'
        Old = 'table[lc] = Value::new(code as u16, len as u16);'
        New = 'table[lc] = Value::new((code as u16) ^ 1, len as u16);'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-encoder-fixed-word-width'
        File = 'zlib-rs\src\deflate\static_tables.rs'
        Old = 'table[lc] = Value::new(code as u16, len as u16);'
        New = 'table[lc] = Value::new(code as u16, (len as u16) + 1);'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-encoder-fixed-word-constant'
        File = 'zlib-rs\src\deflate\static_tables.rs'
        Old = 'pub(crate) const STATIC_LTREE_ENCODINGS: [Value; 256] = length_encodings();'
        New = 'pub(crate) const STATIC_LTREE_ENCODINGS: [Value; 256] = { let mut result = length_encodings(); result[0] = Value::new(0, 0); result };'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-fixed-word-join'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'encoded |= distance_bits << width;'
        New = 'encoded = (distance_bits << width) | encoded;'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-fixed-word-shift'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'encoded |= distance_bits << width;'
        New = 'encoded |= distance_bits << (width + 1);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-encoder-fixed-word-total'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'width += distance_width;'
        New = 'width = distance_width + width;'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-fixed-word-omission'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'encoded |= distance_bits << width;'
        New = 'encoded |= 0u64 << width;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-encoder-fixed-word-index'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'static_tables::STATIC_LTREE_ENCODINGS[lc as usize]'
        New = 'static_tables::STATIC_LTREE_ENCODINGS[(lc as usize) ^ 1]'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-encoder-sequence-return'
        File = 'zlib-rs\src\deflate\tree_sequence.rs'
        Old = "    max_blindex`n}"
        New = "    max_blindex + 0`n}"
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-sequence-return'
        File = 'zlib-rs\src\deflate\tree_sequence.rs'
        Old = "    max_blindex`n}"
        New = "    max_blindex - 1`n}"
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-sequence-distance-first'
        File = 'zlib-rs\src\deflate\tree_sequence.rs'
        Old = 'tree_desc::build(literal, optimal, fixed);'
        New = 'tree_desc::build(distance, optimal, fixed);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-sequence-optimal-reset'
        File = 'zlib-rs\src\deflate\tree_sequence.rs'
        Old = 'tree_desc::build(bl, optimal, fixed);'
        New = '*optimal = 0; tree_desc::build(bl, optimal, fixed);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-sequence-fixed-reset'
        File = 'zlib-rs\src\deflate\tree_sequence.rs'
        Old = 'tree_desc::build(distance, optimal, fixed);'
        New = '*fixed = 0; tree_desc::build(distance, optimal, fixed);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-sequence-scan-maximum'
        File = 'zlib-rs\src\deflate\tree_sequence.rs'
        Old = '        literal.max_code,'
        New = '        literal.max_code - 1,'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-encoder-sequence-distinct'
        File = 'proofs\encoder_tree_sequence.rs'
        Old = 'first != second, tree[first].a > 0, tree[second].a > 0,'
        New = 'second != first, tree[first].a > 0, tree[second].a > 0,'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-sequence-distinct'
        File = 'proofs\encoder_tree_sequence.rs'
        Old = 'first != second, tree[first].a > 0, tree[second].a > 0,'
        New = 'first == second, tree[first].a > 0, tree[second].a > 0,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-descriptor-build-elements'
        File = 'zlib-rs\src\deflate\tree_desc.rs'
        Old = 'let elements = desc.stat_desc.elems;'
        New = 'let elements = desc.stat_desc.elems + 0;'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-descriptor-build-maximum'
        File = 'zlib-rs\src\deflate\tree_desc.rs'
        Old = '        desc.stat_desc.max_length,'
        New = '        1,'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-descriptor-build-static'
        File = 'zlib-rs\src\deflate\tree_desc.rs'
        Old = 'let stree = desc.stat_desc.static_tree;'
        New = 'let stree = &[];'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-descriptor-build-frequency'
        File = 'zlib-rs\src\deflate\tree_desc.rs'
        Old = 'dyn_tree: [Value::new(0, 0); N],'
        New = 'dyn_tree: [Value::new(1, 0); N],'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-descriptor-build-heap'
        File = 'zlib-rs\src\deflate\tree_heap.rs'
        Old = 'heap_len: 0,'
        New = 'heap_len: 1,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-descriptor-build-value'
        File = 'zlib-rs\src\deflate\value.rs'
        Old = 'Self { a, b }'
        New = 'Self { a: 0, b }'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-descriptor-build-canonical'
        File = 'proofs\encoder_tree.rs'
        Old = 'ensures model::assigned(after, after, used, used),'
        New = 'ensures model::assigned(after, after, used, used + 0),'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-descriptor-build-canonical'
        File = 'proofs\encoder_tree.rs'
        Old = 'ensures model::assigned(after, after, used, used),'
        New = 'ensures model::assigned(before, before, used, used),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-descriptor-literal-base'
        File = 'zlib-rs\src\deflate\static_tree_desc.rs'
        Old = 'extra_base: LITERALS + 1,'
        New = 'extra_base: 1 + LITERALS,'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-descriptor-literal-base'
        File = 'zlib-rs\src\deflate\static_tree_desc.rs'
        Old = 'extra_base: LITERALS + 1,'
        New = 'extra_base: LITERALS,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-descriptor-distance-extras'
        File = 'zlib-rs\src\deflate\static_tree_desc.rs'
        Old = 'extra_bits: &Self::EXTRA_DBITS,'
        New = 'extra_bits: &Self::EXTRA_LBITS,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-descriptor-distance-table'
        File = 'zlib-rs\src\deflate\static_tree_desc.rs'
        Old = 'static_tree: &static_tables::STATIC_DTREE,'
        New = 'static_tree: &static_tables::STATIC_LTREE,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-descriptor-repeat-elements'
        File = 'zlib-rs\src\deflate\static_tree_desc.rs'
        Old = 'elems: BL_CODES,'
        New = 'elems: D_CODES,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-descriptor-repeat-limit'
        File = 'zlib-rs\src\deflate\tree_parameters.rs'
        Old = 'pub(super) const MAX_BL_BITS: usize = 7;'
        New = 'pub(super) const MAX_BL_BITS: usize = 6;'
        DiagnosticFile = 'zlib-rs\src\deflate\static_tree_desc.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-descriptor-header-order'
        File = 'zlib-rs\src\deflate\static_tree_desc.rs'
        Old = 'pub(super) const BL_ORDER: [u8; BL_CODES] = tree_extra::ORDER;'
        New = 'pub(super) const BL_ORDER: [u8; BL_CODES] = tree_extra::code_length();'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-descriptor-literal-initializer'
        File = 'zlib-rs\src\deflate\static_tables.rs'
        Old = '= static_literal::build();'
        New = '= { static_literal::build() };'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-descriptor-literal-initializer'
        File = 'zlib-rs\src\deflate\static_tables.rs'
        Old = '= static_literal::build();'
        New = '= { let mut table = static_literal::build(); table[256].b = 8; table };'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-descriptor-distance-initializer'
        File = 'zlib-rs\src\deflate\static_tables.rs'
        Old = '= static_distance::build();'
        New = '= { let mut table = static_distance::build(); table[0].a = 1; table };'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-tree-domain-literal'
        File = 'specs\encoder_tree_runs.rs'
        Old = 'Some(prefix.push(symbol as u16))'
        New = 'Some(prefix.push((symbol + 0) as u16))'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-tree-domain-literal'
        File = 'specs\encoder_tree_runs.rs'
        Old = 'Some(prefix.push(symbol as u16))'
        New = 'Some(prefix.push(1))'
        DiagnosticFile = 'proofs\encoder_tree_runs.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-encoder-tree-domain-maximum'
        File = 'proofs\encoder_length_assignment_ready.rs'
        Old = 'maximum < bits < 16'
        New = 'maximum + 0 < bits < 16'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-tree-domain-maximum'
        File = 'proofs\encoder_length_assignment_ready.rs'
        Old = 'maximum < bits < 16'
        New = 'maximum < bits < 15'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-encoder-metadata-length'
        File = 'zlib-rs\src\deflate\tree_extra.rs'
        Old = '5, 5, 5, 5, 0,'
        New = '5, 5, 5, 5, 0 + 0,'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-metadata-length'
        File = 'zlib-rs\src\deflate\tree_extra.rs'
        Old = '5, 5, 5, 5, 0,'
        New = '5, 5, 5, 4, 0,'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-encoder-metadata-distance'
        File = 'zlib-rs\src\deflate\tree_extra.rs'
        Old = '13, 13,'
        New = '13, 12,'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-encoder-metadata-repeat'
        File = 'zlib-rs\src\deflate\tree_extra.rs'
        Old = '0, 0, 2, 3, 7];'
        New = '0, 0, 2, 2, 7];'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-encoder-metadata-order'
        File = 'zlib-rs\src\deflate\tree_extra.rs'
        Old = '16, 17, 18, 0, 8, 7,'
        New = '17, 16, 18, 0, 8, 7,'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-encoder-metadata-header-cost'
        File = 'zlib-rs\src\deflate\tree_header.rs'
        Old = '3 * (max_blindex + 1) + 5 + 5 + 4'
        New = '3 * (max_blindex + 1) + 14'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-metadata-header-cost'
        File = 'zlib-rs\src\deflate\tree_header.rs'
        Old = '3 * (max_blindex + 1) + 5 + 5 + 4'
        New = '3 * (max_blindex + 1) + 5 + 5 + 3'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-metadata-header-start'
        File = 'zlib-rs\src\deflate\tree_header.rs'
        Old = 'let mut max_blindex = 18;'
        New = 'let mut max_blindex = 17;'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-encoder-metadata-header-cutoff'
        File = 'zlib-rs\src\deflate\tree_header.rs'
        Old = 'while max_blindex >= 3 {'
        New = 'while max_blindex >= 4 {'
        Failure = 'loop invariant not satisfied'
    },
    @{
        Name = 'equivalent-encoder-static-literal-cursor'
        File = 'zlib-rs\src\deflate\static_literal.rs'
        Old = 'while index < 288 {'
        New = 'while index != 288 {'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-static-literal-first'
        File = 'zlib-rs\src\deflate\static_literal.rs'
        Old = 'h( 12,8),'
        New = 'h( 13,8),'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-encoder-static-literal-nine-bit'
        File = 'zlib-rs\src\deflate\static_literal.rs'
        Old = 'h( 19,9),'
        New = 'h( 18,9),'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-encoder-static-literal-eob'
        File = 'zlib-rs\src\deflate\static_literal.rs'
        Old = 'h(  0,7),'
        New = 'h(  1,7),'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-encoder-static-literal-last'
        File = 'zlib-rs\src\deflate\static_literal.rs'
        Old = 'h(227,8),'
        New = 'h(226,8),'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-encoder-static-literal-assembly'
        File = 'zlib-rs\src\deflate\static_literal.rs'
        Old = 'table[index] = blocks[index / 16][index % 16];'
        New = 'table[index] = blocks[index / 16][(index + 1) % 16];'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'equivalent-encoder-static-literal-paired-code'
        File = 'zlib-rs\src\deflate\static_literal.rs'
        Old = 'Value { a: code, b: length }'
        New = 'Value { a: code + 0, b: length }'
        Additional = @(
            @{
                File = 'zlib-rs\src\deflate\static_literal.rs'
                Old = 'result.a == code, result.b == length'
                New = 'result.a == code + 0, result.b == length'
            },
            @{
                File = 'specs\encoder_fixed.rs'
                Old = 'a: fixed::reverse_nine((fixed::literal_code(symbol) as u32) << ((9 - length) as u32)) as u16,'
                New = 'a: (fixed::reverse_nine((fixed::literal_code(symbol) as u32) << ((9 - length) as u32)) + 0) as u16,'
            }
        )
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-static-literal-paired-code'
        File = 'zlib-rs\src\deflate\static_literal.rs'
        Old = 'Value { a: code, b: length }'
        New = 'Value { a: 0, b: length }'
        Additional = @(
            @{
                File = 'zlib-rs\src\deflate\static_literal.rs'
                Old = 'result.a == code, result.b == length'
                New = 'result.a == 0, result.b == length'
            },
            @{
                File = 'specs\encoder_fixed.rs'
                Old = 'a: fixed::reverse_nine((fixed::literal_code(symbol) as u32) << ((9 - length) as u32)) as u16,'
                New = 'a: 0,'
            }
        )
        DiagnosticFile = 'proofs\encoder_fixed.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-encoder-static-distance-cell'
        File = 'zlib-rs\src\deflate\static_distance.rs'
        Old = 'entry(16),'
        New = 'entry(16 + 0),'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-static-distance-cell'
        File = 'zlib-rs\src\deflate\static_distance.rs'
        Old = 'entry(16),'
        New = 'entry(8),'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-encoder-static-distance-last'
        File = 'zlib-rs\src\deflate\static_distance.rs'
        Old = 'entry(23),'
        New = 'entry(22),'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-encoder-static-distance-length'
        File = 'zlib-rs\src\deflate\static_distance.rs'
        Old = 'Value { a: code, b: 5 }'
        New = 'Value { a: code, b: 6 }'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-fixed-budget-extra'
        File = 'specs\encoder_length_encoded_cost.rs'
        Old = 'extra[symbol - base] as nat'
        New = '(extra[symbol - base] as nat + 0nat)'
        Failure = $null
    },
    @{
        Name = 'wrong-fixed-budget-extra'
        File = 'specs\encoder_length_encoded_cost.rs'
        Old = 'extra[symbol - base] as nat'
        New = '0nat'
        DiagnosticFile = 'proofs\encoder_length_encoded_cost.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-fixed-budget-last'
        File = 'specs\encoder_length_encoded_cost.rs'
        Old = '&& forall|symbol: int| 0 <= symbol < used ==>'
        New = '&& forall|symbol: int| 0 <= symbol && symbol + 1 < used ==>'
        DiagnosticFile = 'proofs\encoder_length_encoded_cost.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-fixed-budget-empty'
        File = 'specs\encoder_length_encoded_cost.rs'
        Old = 'tree.len() == 0 || (used <= tree.len()'
        New = 'tree.len() != 0 && (used <= tree.len()'
        DiagnosticFile = 'zlib-rs\src\deflate\tree_sequence.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-fixed-budget-literal'
        File = 'zlib-rs\src\deflate\static_tree_desc.rs'
        Old = 'cost::static_maximum(Self::L.static_tree@, Self::L.extra_bits@, 257, 286, 13)'
        New = 'cost::static_maximum(Self::L.static_tree@, Self::L.extra_bits@, 257, 286, (8 + 5) as u16)'
        Failure = $null
    },
    @{
        Name = 'wrong-fixed-budget-literal'
        File = 'zlib-rs\src\deflate\static_tree_desc.rs'
        Old = 'cost::static_maximum(Self::L.static_tree@, Self::L.extra_bits@, 257, 286, 13)'
        New = 'cost::static_maximum(Self::L.static_tree@, Self::L.extra_bits@, 257, 286, 12)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-budget-distance'
        File = 'zlib-rs\src\deflate\static_tree_desc.rs'
        Old = 'cost::static_maximum(Self::D.static_tree@, Self::D.extra_bits@, 0, 30, 18)'
        New = 'cost::static_maximum(Self::D.static_tree@, Self::D.extra_bits@, 0, 30, 17)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-fixed-budget-word'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'ensures model::fixed_match_fields(lc, dist, result.0, result.1 as nat), result.1 <= 31,'
        New = 'ensures model::fixed_match_fields(lc, dist, result.0, result.1 as nat), result.1 <= 13 + 18,'
        Failure = $null
    },
    @{
        Name = 'wrong-fixed-budget-word'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'ensures model::fixed_match_fields(lc, dist, result.0, result.1 as nat), result.1 <= 31,'
        New = 'ensures model::fixed_match_fields(lc, dist, result.0, result.1 as nat), result.1 <= 30,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-fixed-budget-token'
        File = 'zlib-rs\src\deflate\tree_sequence.rs'
        Old = '31 * frequency::frequency_sum(old(literal).dyn_tree@, 286) + 8'
        New = '(13 + 18) * frequency::frequency_sum(old(literal).dyn_tree@, 286) + 8'
        Failure = $null
    },
    @{
        Name = 'wrong-fixed-budget-token'
        File = 'zlib-rs\src\deflate\tree_sequence.rs'
        Old = '31 * frequency::frequency_sum(old(literal).dyn_tree@, 286) + 8'
        New = '30 * frequency::frequency_sum(old(literal).dyn_tree@, 286) + 8'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-cost-mass-minimum'
        File = 'specs\encoder_length_encoded_cost.rs'
        Old = '#[trigger] tree[node].b >= minimum'
        New = 'minimum <= #[trigger] tree[node].b'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-cost-mass-minimum'
        File = 'specs\encoder_length_encoded_cost.rs'
        Old = 'tree[node].b >= minimum'
        New = 'tree[node].b <= minimum'
        DiagnosticFile = 'zlib-rs\src\deflate\length_complete.rs'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-cost-mass-extra'
        File = 'specs\encoder_length_encoded_cost.rs'
        Old = 'tree[node as int].b as nat + cost::extra(extra, base, node)'
        New = 'tree[node as int].b as nat + (cost::extra(extra, base, node) + 0nat)'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-cost-mass-extra'
        File = 'specs\encoder_length_encoded_cost.rs'
        Old = 'tree[node as int].b as nat + cost::extra(extra, base, node)'
        New = 'tree[node as int].b as nat'
        DiagnosticFile = 'proofs\encoder_length_encoded_cost.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-encoder-cost-mass-zero'
        File = 'specs\encoder_length_encoded_cost.rs'
        Old = 'tree[node as int].a as int'
        New = '0int'
        DiagnosticFile = 'proofs\encoder_length_encoded_cost.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-encoder-match-word-pair-join'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'match_bits |= dist_match_bits << match_bits_len;'
        New = 'match_bits = (dist_match_bits << match_bits_len) | match_bits;'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-match-word-pair-shift'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'match_bits |= dist_match_bits << match_bits_len;'
        New = 'match_bits |= dist_match_bits << (match_bits_len + 1);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-encoder-match-word-pair-width'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'match_bits_len += dist_match_bits_len;'
        New = 'match_bits_len = dist_match_bits_len + match_bits_len;'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-match-word-pair-width'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'match_bits_len += dist_match_bits_len;'
        New = 'match_bits_len += dist_match_bits_len - 1;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-encoder-match-word-pair-omission'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'match_bits |= dist_match_bits << match_bits_len;'
        New = 'match_bits |= 0u64 << match_bits_len;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-encoder-match-word-paired-order'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'match_bits |= dist_match_bits << match_bits_len;'
        New = 'match_bits = (dist_match_bits << match_bits_len) | match_bits;'
        Additional = @(
            @{
                File = 'specs\encoder_match_words.rs'
                Old = @'
            == bits::buffered_bits(left, left_width as u8)
                + bits::buffered_bits(right, right_width as u8)
'@
                New = '            == (bits::buffered_bits(left, left_width as u8) + bits::buffered_bits(right, right_width as u8))'
            }
        )
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-match-word-paired-order'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'match_bits |= dist_match_bits << match_bits_len;'
        New = 'match_bits = (match_bits << dist_match_bits_len) | dist_match_bits;'
        Additional = @(
            @{
                File = 'zlib-rs\src\deflate\match_words.rs'
                Old = 'match_bits, match_bits_len as u8, dist_match_bits, dist_match_bits_len as u8'
                New = 'dist_match_bits, dist_match_bits_len as u8, match_bits, match_bits_len as u8'
            },
            @{
                File = 'specs\encoder_match_words.rs'
                Old = @'
            == bits::buffered_bits(left, left_width as u8)
                + bits::buffered_bits(right, right_width as u8)
'@
                New = '            == bits::buffered_bits(right, right_width as u8) + bits::buffered_bits(left, left_width as u8)'
            }
        )
        Failure = 'assertion failed'
        DiagnosticFile = 'proofs\encoder_match_words.rs'
    },
    @{
        Name = 'equivalent-encoder-match-word-length-base'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'lc -= match_tables::BASE_LENGTH[code] as usize;'
        New = 'lc = lc - match_tables::BASE_LENGTH[code] as usize;'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-match-word-length-base'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'lc -= match_tables::BASE_LENGTH[code] as usize;'
        New = 'lc -= 0;'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-match-word-length-shift'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'match_bits |= (lc as u64) << match_bits_len;'
        New = 'match_bits |= (lc as u64) << (match_bits_len + 1);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-encoder-match-word-length-width'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'let mut match_bits_len = lnode.len() as usize;'
        New = 'let mut match_bits_len = lnode.len() as usize + 1;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-encoder-match-word-distance-base'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'dist -= match_tables::BASE_DIST[code];'
        New = 'dist = dist - match_tables::BASE_DIST[code];'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-match-word-distance-base'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'dist -= match_tables::BASE_DIST[code];'
        New = 'dist -= 0;'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-match-word-distance-shift'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'match_bits |= (dist as u64) << match_bits_len;'
        New = 'match_bits |= (dist as u64) << (match_bits_len + 1);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-encoder-match-word-distance-origin'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'dist -= 1;'
        New = 'dist -= 0;'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-match-word-length-model'
        File = 'specs\encoder_match_words.rs'
        Old = 'tree[(code + 257) as int].a as u64'
        New = '(tree[(code + 257) as int].a as u64 + 0) as u64'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-match-word-length-model'
        File = 'specs\encoder_match_words.rs'
        Old = 'tree[(code + 257) as int].a as u64'
        New = 'word'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\encoder_match_words.rs'
    },
    @{
        Name = 'equivalent-encoder-match-word-distance-model'
        File = 'specs\encoder_match_words.rs'
        Old = 'tree[code as int].a as u64'
        New = '(tree[code as int].a as u64 + 0) as u64'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-match-word-distance-model'
        File = 'specs\encoder_match_words.rs'
        Old = 'tree[code as int].a as u64'
        New = 'word'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\encoder_match_words.rs'
    },
    @{
        Name = 'equivalent-encoder-symbol-record-order'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = 'dist_low as u16 + 256 * dist_high as u16'
        New = '256 * dist_high as u16 + dist_low as u16'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-symbol-record-endian'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = 'dist_low as u16 + 256 * dist_high as u16'
        New = 'dist_high as u16 + 256 * dist_low as u16'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-encoder-symbol-record-byte'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = 'let record = (dist_low as u16 + 256 * dist_high as u16, lc);'
        New = 'let record = (dist_low as u16 + 256 * dist_high as u16, lc + 0);'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-symbol-record-byte'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = 'let record = (dist_low as u16 + 256 * dist_high as u16, lc);'
        New = 'let record = (dist_low as u16 + 256 * dist_high as u16, dist_low);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-encoder-match-ledger-flush'
        File = 'zlib-rs\src\deflate\symbol_tally.rs'
        Old = '    filled == capacity - 3'
        New = '    filled + 3 == capacity'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-match-ledger-flush'
        File = 'zlib-rs\src\deflate\symbol_tally.rs'
        Old = '    filled == capacity - 3'
        New = '    filled == capacity'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-match-ledger-tally'
        File = 'zlib-rs\src\deflate\symbol_tally.rs'
        Old = 'tree_tally::matched(literal, distance, len, dist);'
        New = 'tree_tally::matched(literal, distance, len + 0, dist);'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-match-ledger-no-tally'
        File = 'zlib-rs\src\deflate\symbol_tally.rs'
        Old = 'tree_tally::matched(literal, distance, len, dist);'
        New = '{}'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-match-ledger-length'
        File = 'zlib-rs\src\deflate\symbol_tally.rs'
        Old = 'tree_tally::matched(literal, distance, len, dist);'
        New = 'tree_tally::matched(literal, distance, 0, dist);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-match-ledger-distance'
        File = 'zlib-rs\src\deflate\symbol_tally.rs'
        Old = 'tree_tally::matched(literal, distance, len, dist);'
        New = 'tree_tally::matched(literal, distance, len, 0);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-match-history-length'
        File = 'specs\encoder_symbols.rs'
        Old = 'tokens.last().0 != 0 && match_model::length_cell(tokens.last().1 as int, code)'
        New = 'tokens.last().0 > 0 && match_model::length_cell(tokens.last().1 as int, code)'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-match-history-length'
        File = 'specs\encoder_symbols.rs'
        Old = 'tokens.last().0 != 0 && match_model::length_cell(tokens.last().1 as int, code)'
        New = 'tokens.last().0 == 0 && match_model::length_cell(tokens.last().1 as int, code)'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\encoder_symbols.rs'
    },
    @{
        Name = 'equivalent-encoder-match-history-distance'
        File = 'specs\encoder_symbols.rs'
        Old = 'match_model::distance_value(tokens.last().0 as int, code)'
        New = 'tokens.last().0 != 0 && match_model::distance_value(tokens.last().0 as int, code)'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-match-history-distance'
        File = 'specs\encoder_symbols.rs'
        Old = 'match_model::distance_value(tokens.last().0 as int, code)'
        New = 'match_model::distance_value(tokens.last().0 as int + 1, code)'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\encoder_symbols.rs'
    },
    @{
        Name = 'equivalent-encoder-match-tally-literal'
        File = 'zlib-rs\src\deflate\tree_tally.rs'
        Old = 'literal_or_length(literal, index);'
        New = 'literal_or_length(literal, index + 0);'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-match-tally-literal'
        File = 'zlib-rs\src\deflate\tree_tally.rs'
        Old = 'literal_or_length(literal, index);'
        New = 'literal_or_length(literal, 257);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-encoder-match-tally-distance'
        File = 'zlib-rs\src\deflate\tree_tally.rs'
        Old = 'increment(distance, 30, code);'
        New = 'increment(distance, 30, code + 0);'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-match-tally-distance'
        File = 'zlib-rs\src\deflate\tree_tally.rs'
        Old = 'increment(distance, 30, code);'
        New = 'increment(distance, 30, 0);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-encoder-match-tally-no-literal'
        File = 'zlib-rs\src\deflate\tree_tally.rs'
        Old = 'literal_or_length(literal, index);'
        New = '{}'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-encoder-match-tally-no-distance'
        File = 'zlib-rs\src\deflate\tree_tally.rs'
        Old = 'increment(distance, 30, code);'
        New = '{}'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-encoder-match-tally-length-input'
        File = 'zlib-rs\src\deflate\tree_tally.rs'
        Old = 'match_codes::length(len) as usize + LITERALS + 1'
        New = 'match_codes::length(0) as usize + LITERALS + 1'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-match-tally-distance-input'
        File = 'zlib-rs\src\deflate\tree_tally.rs'
        Old = 'match_codes::distance(dist) as usize'
        New = 'match_codes::distance(0) as usize'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-match-distance-index'
        File = 'zlib-rs\src\deflate\match_codes.rs'
        Old = 'DIST_CODE[index]'
        New = 'DIST_CODE[index + 0]'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-match-distance-index'
        File = 'zlib-rs\src\deflate\match_codes.rs'
        Old = 'DIST_CODE[index]'
        New = 'DIST_CODE[0]'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-match-distance-shift'
        File = 'zlib-rs\src\deflate\match_codes.rs'
        Old = '256 + (dist >> 7)'
        New = '256 + (dist >> 6)'
        Failure = 'precondition not met: index in bounds for this access'
    },
    @{
        Name = 'wrong-encoder-match-distance-split'
        File = 'zlib-rs\src\deflate\match_codes.rs'
        Old = 'if dist < 256 { dist }'
        New = 'if dist < 128 { dist }'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-match-length-index'
        File = 'zlib-rs\src\deflate\match_codes.rs'
        Old = 'LENGTH_CODE[offset]'
        New = 'LENGTH_CODE[0]'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-match-length-endpoint'
        File = 'zlib-rs\src\deflate\match_tables.rs'
        Old = '27, 27, 27, 27, 27, 28'
        New = '27, 27, 27, 27, 27, 28 + 0'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-match-length-endpoint'
        File = 'zlib-rs\src\deflate\match_tables.rs'
        Old = '27, 27, 27, 27, 27, 28'
        New = '27, 27, 27, 27, 27, 27'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-encoder-match-distance-base'
        File = 'zlib-rs\src\deflate\match_tables.rs'
        Old = '16384, 24576'
        New = '16384, 24575'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-encoder-match-length-base'
        File = 'zlib-rs\src\deflate\match_tables.rs'
        Old = '160, 192, 224, 0'
        New = '160, 192, 225, 0'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-encoder-match-paired-length'
        File = 'zlib-rs\src\deflate\match_tables.rs'
        Old = '27, 27, 27, 27, 27, 28'
        New = '27, 27, 27, 27, 27, 28 + 0'
        Additional = @(
            @{
                File = 'specs\encoder_match.rs'
                Old = '(code == 28 <==> offset == 255)'
                New = '(offset == 255 <==> code == 28)'
            }
        )
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-match-paired-length'
        File = 'zlib-rs\src\deflate\match_tables.rs'
        Old = '27, 27, 27, 27, 27, 28'
        New = '27, 27, 27, 27, 27, 27'
        Additional = @(
            @{
                File = 'specs\encoder_match.rs'
                Old = '(code == 28 <==> offset == 255)'
                New = 'true'
            }
        )
        DiagnosticFile = 'proofs\encoder_match.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-match-paired-distance'
        File = 'zlib-rs\src\deflate\match_codes.rs'
        Old = 'DIST_CODE[index]'
        New = 'DIST_CODE[index + 0]'
        Additional = @(
            @{
                File = 'specs\encoder_match.rs'
                Old = @'
        && h::distance_base(code) <= value
            < h::distance_base(code) + h::capacity(h::distance_extra(code))
'@
                New = '        && value >= h::distance_base(code) && value < h::distance_base(code) + h::capacity(h::distance_extra(code))'
            }
        )
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-match-paired-distance'
        File = 'zlib-rs\src\deflate\match_codes.rs'
        Old = 'DIST_CODE[index]'
        New = 'DIST_CODE[0]'
        Additional = @(
            @{
                File = 'specs\encoder_match.rs'
                Old = @'
        && h::distance_base(code) <= value
            < h::distance_base(code) + h::capacity(h::distance_extra(code))
'@
                New = ''
            }
        )
        DiagnosticFile = 'proofs\encoder_match.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-history-initialize-optimal'
        File = 'zlib-rs\src\deflate\symbol_tally.rs'
        Old = '*optimal = 0;'
        New = '*optimal = 0usize;'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-history-initialize-optimal'
        File = 'zlib-rs\src\deflate\symbol_tally.rs'
        Old = '*optimal = 0;'
        New = '*optimal = 1;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-history-initialize-fixed'
        File = 'zlib-rs\src\deflate\symbol_tally.rs'
        Old = '*fixed = 0;'
        New = '{}'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-history-initialize-storage'
        File = 'zlib-rs\src\deflate\symbol_tally.rs'
        Old = 'symbol_buffer::reset(bytes, filled);'
        New = '{}'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-history-initialize-trees'
        File = 'zlib-rs\src\deflate\symbol_tally.rs'
        Old = 'tree_tally::initialize(literal, distance, bit_lengths);'
        New = '{}'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-history-marker'
        File = 'specs\encoder_symbols.rs'
        Old = 'tokens.last().0 == 0 && tokens.last().1 == byte'
        New = '0 == tokens.last().0 && tokens.last().1 == byte'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-history-marker'
        File = 'specs\encoder_symbols.rs'
        Old = 'tokens.last().0 == 0 && tokens.last().1 == byte'
        New = 'tokens.last().0 != 0 && tokens.last().1 == byte'
        DiagnosticFile = 'proofs\encoder_symbols.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-history-byte'
        File = 'specs\encoder_symbols.rs'
        Old = 'tokens.last().0 == 0 && tokens.last().1 == byte'
        New = 'tokens.last().0 == 0'
        DiagnosticFile = 'proofs\encoder_symbols.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-symbol-tally-flush'
        File = 'zlib-rs\src\deflate\symbol_tally.rs'
        Old = '*filled == bytes.len() - 3'
        New = '*filled + 3 == bytes.len()'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-symbol-tally-flush'
        File = 'zlib-rs\src\deflate\symbol_tally.rs'
        Old = '*filled == bytes.len() - 3'
        New = '*filled == bytes.len() - 6'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-symbol-tally-byte'
        File = 'zlib-rs\src\deflate\symbol_tally.rs'
        Old = 'tree_tally::literal_or_length(tree, byte as usize);'
        New = 'tree_tally::literal_or_length(tree, 0);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-symbol-tally-storage'
        File = 'zlib-rs\src\deflate\symbol_tally.rs'
        Old = 'symbol_buffer::literal(bytes, filled, byte);'
        New = '{}'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-encoder-symbol-tally-frequency'
        File = 'zlib-rs\src\deflate\symbol_tally.rs'
        Old = 'tree_tally::literal_or_length(tree, byte as usize);'
        New = '{}'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-symbol-literal-offset'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = 'bytes[*filled + 2] = byte;'
        New = 'bytes[*filled + 1 + 1] = byte;'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-symbol-literal-offset'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = 'bytes[*filled + 2] = byte;'
        New = 'bytes[*filled + 1] = byte;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-encoder-symbol-advance'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = 'bytes[*filled + 2] = byte;'
        New = 'bytes[*filled + 2] = byte; *filled += 1;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-match-transition-counter'
        File = 'zlib-rs\src\deflate\symbol_tally.rs'
        Old = '*matches = matches.saturating_add(1);'
        New = '*matches = (*matches).saturating_add(1);'
        Failure = $null
    },
    @{
        Name = 'wrong-match-transition-counter-wrap'
        File = 'zlib-rs\src\deflate\symbol_tally.rs'
        Old = '*matches = matches.saturating_add(1);'
        New = '*matches = matches.wrapping_add(1);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-match-transition-counter-step'
        File = 'zlib-rs\src\deflate\symbol_tally.rs'
        Old = '*matches = matches.saturating_add(1);'
        New = '*matches = matches.saturating_add(2);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-match-transition-window'
        File = 'zlib-rs\src\deflate\symbol_tally.rs'
        Old = 'assert!(dist < window_size - MIN_LOOKAHEAD, "tally_dist: bad match");'
        New = 'assert!(dist + MIN_LOOKAHEAD < window_size, "tally_dist: bad match");'
        Failure = $null
    },
    @{
        Name = 'wrong-match-transition-window'
        File = 'zlib-rs\src\deflate\symbol_tally.rs'
        Old = 'assert!(dist < window_size - MIN_LOOKAHEAD, "tally_dist: bad match");'
        New = 'assert!(dist < window_size - MIN_LOOKAHEAD - 1, "tally_dist: bad match");'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-match-transition-record-distance'
        File = 'zlib-rs\src\deflate\symbol_tally.rs'
        Old = 'symbol_buffer::matched(bytes, filled, dist as u16, len as u8);'
        New = 'symbol_buffer::matched(bytes, filled, (dist - 1) as u16, len as u8);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-match-transition-record-length'
        File = 'zlib-rs\src\deflate\symbol_tally.rs'
        Old = 'symbol_buffer::matched(bytes, filled, dist as u16, len as u8);'
        New = 'symbol_buffer::matched(bytes, filled, dist as u16, (len ^ 1) as u8);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-match-transition-distance-step'
        File = 'zlib-rs\src\deflate\symbol_tally.rs'
        Old = 'dist -= 1;'
        New = 'dist -= 0;'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-match-transition-frequency-length'
        File = 'zlib-rs\src\deflate\symbol_tally.rs'
        Old = 'finish_match(literal, distance, *filled, bytes.len(), len, dist)'
        New = 'finish_match(literal, distance, *filled, bytes.len(), (len + 1) % 256, dist)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-match-transition-flush'
        File = 'zlib-rs\src\deflate\symbol_tally.rs'
        Old = 'finish_match(literal, distance, *filled, bytes.len(), len, dist)'
        New = '!finish_match(literal, distance, *filled, bytes.len(), len, dist)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-literal-distance-history-count'
        File = 'zlib-rs\src\deflate\symbol_tally.rs'
        Old = 'storage::distance_histogram(distance, storage::records(final(bytes)@, *final(filled) as nat))'
        New = 'storage::distance_histogram(distance, storage::records(final(bytes)@, (*final(filled) / 3 * 3) as nat))'
        Failure = $null
    },
    @{
        Name = 'wrong-literal-distance-history-match'
        File = 'zlib-rs\src\deflate\symbol_tally.rs'
        Old = 'storage::distance_histogram(distance, storage::records(final(bytes)@, *final(filled) as nat))'
        New = 'storage::distance_histogram(distance, storage::records(final(bytes)@, *final(filled) as nat).push((1u16, 0u8)))'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-fixed-cost-prefix-empty'
        File = 'specs\encoder_length_encoded_cost.rs'
        Old = 'if used == 0 || static_tree.len() == 0 { 0 }'
        New = 'if static_tree.len() == 0 || used == 0 { 0 }'
        Failure = $null
    },
    @{
        Name = 'equivalent-fixed-cost-prefix-index'
        File = 'specs\encoder_length_encoded_cost.rs'
        Old = 'tree[used as int - 1].a'
        New = 'tree[(used - 1) as int].a'
        Failure = $null
    },
    @{
        Name = 'wrong-fixed-cost-prefix-empty'
        File = 'specs\encoder_length_encoded_cost.rs'
        Old = 'if used == 0 || static_tree.len() == 0 { 0 }'
        New = 'if used == 0 || static_tree.len() == 0 { 1 }'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\encoder_length_encoded_cost.rs'
    },
    @{
        Name = 'wrong-fixed-cost-prefix-index'
        File = 'specs\encoder_length_encoded_cost.rs'
        Old = 'tree[used as int - 1].a'
        New = 'tree[0].a'
        Failure = 'assertion failed'
        DiagnosticFile = 'proofs\encoder_length_encoded_cost.rs'
    },
    @{
        Name = 'wrong-fixed-cost-prefix-extra'
        File = 'specs\encoder_length_encoded_cost.rs'
        Old = '+ cost::extra(extra, base, (used - 1) as u32)'
        New = '+ 0'
        Failure = 'assertion failed'
        DiagnosticFile = 'proofs\encoder_length_encoded_cost.rs'
    },
    @{
        Name = 'wrong-fixed-cost-prefix-caller'
        File = 'zlib-rs\src\deflate\tree_finish.rs'
        Old = '+ encoded::fixed_prefix(old(tree)@, static_tree@, extra@, base as nat, max_code as nat + 1),'
        New = '+ encoded::fixed_prefix(old(tree)@, static_tree@, extra@, base as nat, max_code as nat + 1) + 1,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-fixed-cost-prefix-paired-weight'
        File = 'specs\encoder_length_encoded_cost.rs'
        Old = '+ tree[used as int - 1].a'
        New = '+ 1 * tree[used as int - 1].a'
        Failure = $null
        Additional = @(@{
            File = 'specs\encoder_length_cost.rs'
            Old = 'tree[node as int].a * (static_tree[node as int].b as nat + extra(extra_bits, base, node))'
            New = '1 * tree[node as int].a * (static_tree[node as int].b as nat + extra(extra_bits, base, node))'
        })
    },
    @{
        Name = 'wrong-fixed-cost-prefix-paired-weight'
        File = 'specs\encoder_length_encoded_cost.rs'
        Old = '+ tree[used as int - 1].a'
        New = '+ 0 * tree[used as int - 1].a'
        Failure = 'assertion failed'
        DiagnosticFile = 'proofs\encoder_length_encoded_cost.rs'
        Additional = @(@{
            File = 'specs\encoder_length_cost.rs'
            Old = 'tree[node as int].a * (static_tree[node as int].b as nat + extra(extra_bits, base, node))'
            New = '0 * tree[node as int].a * (static_tree[node as int].b as nat + extra(extra_bits, base, node))'
        })
    },
    @{
        Name = 'equivalent-fixed-cost-prefix-build-offset'
        File = 'zlib-rs\src\deflate\tree_build.rs'
        Old = '== *old(fixed) as int + encoded::fixed_prefix(constructed, static_tree@,'
        New = '== *old(fixed) as int + 0 + encoded::fixed_prefix(constructed, static_tree@,'
        Failure = $null
    },
    @{
        Name = 'wrong-fixed-cost-prefix-build-offset'
        File = 'zlib-rs\src\deflate\tree_build.rs'
        Old = '== *old(fixed) as int + encoded::fixed_prefix(constructed, static_tree@,'
        New = '== *old(fixed) as int + 1 + encoded::fixed_prefix(constructed, static_tree@,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-fixed-padding-zero-extra'
        File = 'specs\encoder_length_encoded_cost.rs'
        Old = 'symbol < 3 ==> #[trigger] cost::extra(extra, base, symbol) == 0'
        New = 'symbol <= 2 ==> #[trigger] cost::extra(extra, base, symbol) == 0'
        Failure = $null
    },
    @{
        Name = 'wrong-fixed-padding-last-extra'
        File = 'specs\encoder_length_encoded_cost.rs'
        Old = 'symbol < 3 ==> #[trigger] cost::extra(extra, base, symbol) == 0'
        New = 'symbol < 2 ==> #[trigger] cost::extra(extra, base, symbol) == 0'
        Failure = 'assertion failed'
        DiagnosticFile = 'proofs\encoder_length_encoded_cost.rs'
    },
    @{
        Name = 'equivalent-record-iterator-guard'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = 'if self.remaining.len() < 3 {'
        New = 'if self.remaining.len() <= 2 {'
        Failure = $null
    },
    @{
        Name = 'equivalent-record-iterator-view'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = 'closed spec fn view(&self) -> Seq<u8> { self.remaining@ }'
        New = 'closed spec fn view(&self) -> Seq<u8> { self.remaining@.take(self.remaining.len() as int) }'
        Failure = $null
    },
    @{
        Name = 'wrong-record-iterator-last'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = 'if self.remaining.len() < 3 {'
        New = 'if self.remaining.len() <= 3 {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-record-iterator-stride'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = 'self.remaining = &self.remaining[3..];'
        New = 'self.remaining = &self.remaining[2..];'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-record-iterator-field'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = 'record(&self.remaining[..3])'
        New = 'record(&self.remaining[1..4])'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-record-iterator-count'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = @'
    fn count(self) -> usize {
        self.remaining.len() / 3
'@
        New = @'
    fn count(self) -> usize {
        self.remaining.len() / 3 + 1
'@
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-record-iterator-size-hint'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = '(count, Some(count))'
        New = '(count, Some(count + 1))'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-record-iterator-view'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = 'closed spec fn view(&self) -> Seq<u8> { self.remaining@ }'
        New = 'closed spec fn view(&self) -> Seq<u8> { self.remaining@.skip(1) }'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-record-iterator-model'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = @'
        closed spec fn remaining(&self) -> Seq<Self::Item> {
            model::records(self@, self@.len())
'@
        New = @'
        closed spec fn remaining(&self) -> Seq<Self::Item> {
            model::records(self@, self@.len()).skip(1)
'@
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-record-iterator-produces'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = @'
        open spec fn produces(&self) -> Seq<bool> {
            Seq::new(self@.len() / 3, |_: int| true)
'@
        New = @'
        open spec fn produces(&self) -> Seq<bool> {
            Seq::new(self@.len() / 3, |_: int| false)
'@
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-record-history-budget-append'
        File = 'proofs\encoder_symbols.rs'
        Old = '<==> model::valid_records(tokens) && record.0 <= 32768'
        New = '<==> record.0 <= 32768 && model::valid_records(tokens)'
        Failure = $null
    },
    @{
        Name = 'equivalent-record-history-budget-storage-guard'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = 'dist <= 32768 && model::valid_records(model::records(old(bytes)@, *old(filled) as nat))'
        New = 'model::valid_records(model::records(old(bytes)@, *old(filled) as nat)) && dist <= 32768'
        Failure = $null
    },
    @{
        Name = 'wrong-record-history-budget-append'
        File = 'proofs\encoder_symbols.rs'
        Old = '<==> model::valid_records(tokens) && record.0 <= 32768'
        New = '<==> model::valid_records(tokens)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-record-history-budget-storage-guard'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = 'dist <= 32768 && model::valid_records(model::records(old(bytes)@, *old(filled) as nat))'
        New = 'model::valid_records(model::records(old(bytes)@, *old(filled) as nat))'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-record-history-budget-record-upper'
        File = 'proofs\encoder_symbols.rs'
        Old = '8 <= model::fixed_record_size(record) <= 31'
        New = '8 <= model::fixed_record_size(record) <= 30'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-record-history-budget-record-lower'
        File = 'proofs\encoder_symbols.rs'
        Old = '8 <= model::fixed_record_size(record) <= 31'
        New = '9 <= model::fixed_record_size(record) <= 31'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-record-history-budget-match-lower'
        File = 'proofs\encoder_symbols.rs'
        Old = 'record.0 != 0 ==> 12 <= model::fixed_record_size(record)'
        New = 'record.0 != 0 ==> 13 <= model::fixed_record_size(record)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-record-history-budget-sum-upper'
        File = 'proofs\encoder_symbols.rs'
        Old = 'model::fixed_record_sum(tokens) <= 31 * tokens.len()'
        New = 'model::fixed_record_sum(tokens) <= 30 * tokens.len()'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-record-history-budget-constructor-upper'
        File = 'zlib-rs\src\deflate\tree_sequence.rs'
        Old = '8 * tokens.len() + 7 <= *final(fixed) <= 31 * tokens.len() + 7'
        New = '8 * tokens.len() + 7 <= *final(fixed) <= 30 * tokens.len() + 7'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-record-history-budget-constructor-lower'
        File = 'zlib-rs\src\deflate\tree_sequence.rs'
        Old = '8 * tokens.len() + 7 <= *final(fixed) <= 31 * tokens.len() + 7'
        New = '9 * tokens.len() + 7 <= *final(fixed) <= 31 * tokens.len() + 7'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-fixed-record-sum-order'
        File = 'specs\encoder_symbols.rs'
        Old = 'fixed_record_sum(tokens.drop_last()) + fixed_record_size(tokens.last())'
        New = 'fixed_record_size(tokens.last()) + fixed_record_sum(tokens.drop_last())'
        Failure = $null
    },
    @{
        Name = 'equivalent-fixed-record-sum-eob'
        File = 'proofs\encoder_symbols.rs'
        Old = '== 7 + model::fixed_record_sum(tokens)'
        New = '== model::fixed_record_sum(tokens) + 7'
        Failure = $null
    },
    @{
        Name = 'wrong-fixed-record-sum-literal-pop'
        File = 'proofs\encoder_symbols.rs'
        Old = 'a: (literal[symbol].a - 1) as u16'
        New = 'a: (literal[symbol].a - 2) as u16'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-fixed-record-sum-distance-pop'
        File = 'proofs\encoder_symbols.rs'
        Old = 'a: (distance[code].a - 1) as u16'
        New = 'a: (distance[code].a - 2) as u16'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-fixed-record-sum-drop-record'
        File = 'specs\encoder_symbols.rs'
        Old = 'fixed_record_sum(tokens.drop_last()) + fixed_record_size(tokens.last())'
        New = 'fixed_record_sum(tokens.drop_last())'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\encoder_symbols.rs'
    },
    @{
        Name = 'wrong-fixed-record-sum-match-distance'
        File = 'specs\encoder_symbols.rs'
        Old = 'else { words::fixed_match_size(record.1, record.0) }'
        New = 'else { words::fixed_length_size(record.1) }'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\encoder_symbols.rs'
    },
    @{
        Name = 'wrong-fixed-record-sum-eob'
        File = 'proofs\encoder_symbols.rs'
        Old = '== 7 + model::fixed_record_sum(tokens)'
        New = '== 6 + model::fixed_record_sum(tokens)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-record-sum-producer'
        File = 'zlib-rs\src\deflate\tree_sequence.rs'
        Old = '*final(fixed) == 7 + symbols::fixed_record_sum(tokens)'
        New = '*final(fixed) == 6 + symbols::fixed_record_sum(tokens)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-record-sum-distance-table'
        File = 'specs\encoder_symbols.rs'
        Old = '#[trigger] distance[code].b == 5)'
        New = '#[trigger] distance[code].b == 6)'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'zlib-rs\src\deflate\static_tree_desc.rs'
    },
    @{
        Name = 'wrong-fixed-record-sum-literal-table'
        File = 'specs\encoder_symbols.rs'
        Old = '#[trigger] literal[symbol].b == fixed::literal_length(symbol))'
        New = '#[trigger] literal[symbol].b == fixed::literal_length(symbol) + 1)'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'zlib-rs\src\deflate\static_tree_desc.rs'
    },
    @{
        Name = 'equivalent-fixed-record-size-length-cover'
        File = 'proofs\encoder_match.rs'
        Old = 'if offset + 3 < h::length_base(first + 257) + h::capacity(h::length_extra(first + 257))'
        New = 'if offset + 3 <= h::length_base(first + 257) + h::capacity(h::length_extra(first + 257)) - 1'
        Failure = $null
    },
    @{
        Name = 'equivalent-fixed-record-size-distance-cover'
        File = 'proofs\encoder_match.rs'
        Old = 'if value < h::distance_base(first) + h::capacity(h::distance_extra(first))'
        New = 'if value <= h::distance_base(first) + h::capacity(h::distance_extra(first)) - 1'
        Failure = $null
    },
    @{
        Name = 'wrong-fixed-record-size-distance-boundary'
        File = 'proofs\encoder_match.rs'
        Old = 'if value < h::distance_base(first) + h::capacity(h::distance_extra(first))'
        New = 'if value <= h::distance_base(first) + h::capacity(h::distance_extra(first))'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-record-size-length-boundary'
        File = 'proofs\encoder_match.rs'
        Old = 'if offset == 255 {'
        New = 'if offset == 254 {'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-record-size-length-choice'
        File = 'specs\encoder_match.rs'
        Old = 'choose|code: nat| length_cell(offset, code)'
        New = 'choose|code: nat| length_cell(0, code)'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\encoder_match.rs'
    },
    @{
        Name = 'wrong-fixed-record-size-distance-choice'
        File = 'specs\encoder_match.rs'
        Old = 'choose|code: nat| distance_value(value, code)'
        New = 'choose|code: nat| distance_value(1, code)'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\encoder_match.rs'
    },
    @{
        Name = 'equivalent-fixed-record-size-sum'
        File = 'specs\encoder_match_words.rs'
        Old = 'fixed_length_size(offset) + fixed_distance_size(value)'
        New = 'fixed_distance_size(value) + fixed_length_size(offset)'
        Failure = $null
    },
    @{
        Name = 'wrong-fixed-record-size-distance-width'
        File = 'specs\encoder_match_words.rs'
        Old = '5 + h::distance_extra(mapping::distance_code(value as int))'
        New = '4 + h::distance_extra(mapping::distance_code(value as int))'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\encoder_match_words.rs'
    },
    @{
        Name = 'wrong-fixed-record-size-producer'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'result.1 == model::fixed_match_size(lc, dist)'
        New = 'result.1 == model::fixed_match_size(lc, dist) + 1'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-fixed-record-size-paired-weight'
        File = 'specs\encoder_match_words.rs'
        Old = 'fixed_length_size(offset) + fixed_distance_size(value)'
        New = '1 * (fixed_length_size(offset) + fixed_distance_size(value))'
        Additional = @(
            @{
                File = 'zlib-rs\src\deflate\match_words.rs'
                Old = 'result.1 == model::fixed_match_size(lc, dist)'
                New = '1 * result.1 == model::fixed_match_size(lc, dist)'
            }
        )
        Failure = $null
    },
    @{
        Name = 'wrong-fixed-record-size-paired-weight'
        File = 'specs\encoder_match_words.rs'
        Old = 'fixed_length_size(offset) + fixed_distance_size(value)'
        New = '0 * (fixed_length_size(offset) + fixed_distance_size(value))'
        Additional = @(
            @{
                File = 'zlib-rs\src\deflate\match_words.rs'
                Old = 'result.1 == model::fixed_match_size(lc, dist)'
                New = '0 * result.1 == model::fixed_match_size(lc, dist)'
            }
        )
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\encoder_match.rs'
    },
    @{
        Name = 'equivalent-fixed-padding-delta'
        File = 'proofs\encoder_length_encoded_cost.rs'
        Old = 'delta * encoded::fixed_width(static_tree, extra, base, wanted)'
        New = 'encoded::fixed_width(static_tree, extra, base, wanted) * delta'
        Failure = $null
    },
    @{
        Name = 'wrong-fixed-padding-delta'
        File = 'proofs\encoder_length_encoded_cost.rs'
        Old = 'delta * encoded::fixed_width(static_tree, extra, base, wanted)'
        New = '(delta + 1) * encoded::fixed_width(static_tree, extra, base, wanted)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-padding-maximum'
        File = 'proofs\encoder_length_encoded_cost.rs'
        Old = '== encoded::fixed_prefix(tree, static_tree, extra, base, maximum + 1),'
        New = '== encoded::fixed_prefix(tree, static_tree, extra, base, maximum),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-fixed-padding-guard'
        File = 'zlib-rs\src\deflate\tree_build.rs'
        Old = '(static_tree.len() == 0 || encoded::zero_dummy_extra(extra@, base as nat))'
        New = '(encoded::zero_dummy_extra(extra@, base as nat) || static_tree.len() == 0)'
        Failure = $null
    },
    @{
        Name = 'wrong-fixed-padding-raw-cost'
        File = 'zlib-rs\src\deflate\tree_build.rs'
        Old = '+ encoded::fixed_prefix(old(tree)@, static_tree@, extra@, base as nat, elements as nat),'
        New = '+ encoded::fixed_prefix(old(tree)@, static_tree@, extra@, base as nat, elements as nat) + 1,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-padding-descriptor-cost'
        File = 'zlib-rs\src\deflate\tree_desc.rs'
        Old = 'old(desc).stat_desc.extra_bits@, old(desc).stat_desc.extra_base as nat, old(desc).stat_desc.elems as nat),'
        New = 'old(desc).stat_desc.extra_bits@, old(desc).stat_desc.extra_base as nat, old(desc).stat_desc.elems as nat) + 1,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-padding-sequence-cost'
        File = 'zlib-rs\src\deflate\tree_sequence.rs'
        Old = 'old(distance).stat_desc.extra_bits@, old(distance).stat_desc.extra_base as nat, 30),'
        New = 'old(distance).stat_desc.extra_bits@, old(distance).stat_desc.extra_base as nat, 30) + 1,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-match-storage-packed'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = 'let packed = [dist as u8, (dist >> 8) as u8];'
        New = 'let packed = [(dist % 256) as u8, (dist / 256) as u8];'
        Failure = $null
    },
    @{
        Name = 'wrong-match-storage-low'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = 'let packed = [dist as u8, (dist >> 8) as u8];'
        New = 'let packed = [0u8, (dist >> 8) as u8];'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-match-storage-high'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = 'let packed = [dist as u8, (dist >> 8) as u8];'
        New = 'let packed = [dist as u8, (dist >> 7) as u8];'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-match-storage-copy'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = 'buf[..2].copy_from_slice(&packed);'
        New = 'buf[0..2].copy_from_slice(&packed);'
        Failure = $null
    },
    @{
        Name = 'wrong-match-storage-copy'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = 'buf[..2].copy_from_slice(&packed);'
        New = 'buf[1..3].copy_from_slice(&packed);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-match-storage-length'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = 'buf[2] = len;'
        New = 'buf[2] = 0;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-encoder-symbol-reset-boundary'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = 'while index < bytes.len() {'
        New = 'while index != bytes.len() {'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-symbol-reset-value'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = 'bytes[index] = 0;'
        New = 'bytes[index] = 1;'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-encoder-symbol-reset-first'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = 'let mut index = 0;'
        New = 'let mut index = 1;'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'equivalent-encoder-symbol-paired-record'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = 'bytes[*filled + 2] = byte;'
        New = 'bytes[*filled + 1 + 1] = byte;'
        Additional = @(
            @{
                File = 'zlib-rs\src\deflate\symbol_buffer.rs'
                Old = 'old(bytes)@.update(*old(filled) as int + 2, byte)'
                New = 'old(bytes)@.update(*old(filled) as int + 1 + 1, byte)'
            },
            @{
                File = 'specs\encoder_symbols.rs'
                Old = '256 * bytes[3 * index + 1] as int'
                New = 'bytes[3 * index + 1] as int * 256'
            }
        )
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-symbol-paired-record'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = 'bytes[*filled + 2] = byte;'
        New = 'bytes[*filled + 1] = byte;'
        Additional = @(
            @{
                File = 'zlib-rs\src\deflate\symbol_buffer.rs'
                Old = 'old(bytes)@.update(*old(filled) as int + 2, byte)'
                New = 'old(bytes)@.update(*old(filled) as int + 1, byte)'
            },
            @{
                File = 'specs\encoder_symbols.rs'
                Old = '(bytes[3 * index] as int + 256 * bytes[3 * index + 1] as int) as u16'
                New = '0u16'
            },
            @{
                File = 'specs\encoder_symbols.rs'
                Old = 'bytes[3 * index + 2]'
                New = 'bytes[3 * index + 1]'
            }
        )
        DiagnosticFile = 'proofs\encoder_symbols.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-encoder-tally-increment'
        File = 'zlib-rs\src\deflate\tree_tally.rs'
        Old = 'tree[node].a += 1;'
        New = 'tree[node].a += 1 + 0;'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-tally-increment'
        File = 'zlib-rs\src\deflate\tree_tally.rs'
        Old = 'tree[node].a += 1;'
        New = 'tree[node].a += 0;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-tally-seed'
        File = 'zlib-rs\src\deflate\tree_tally.rs'
        Old = 'increment(literal, 286, 256);'
        New = 'increment(literal, 286, 256 + 0);'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-tally-seed'
        File = 'zlib-rs\src\deflate\tree_tally.rs'
        Old = 'increment(literal, 286, 256);'
        New = 'increment(literal, 286, 255);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-tally-distance-reset'
        File = 'zlib-rs\src\deflate\tree_tally.rs'
        Old = 'tree_frequencies::reset(distance, 30);'
        New = 'tree_frequencies::reset(distance, 29);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-tally-data-symbol'
        File = 'zlib-rs\src\deflate\tree_tally.rs'
        Old = 'increment(tree, 286, node);'
        New = 'increment(tree, 286, 256);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-cursor-boundary'
        File = 'zlib-rs\src\deflate\tree_cursor.rs'
        Old = 'while count < maximum && tree[start + count].b == value {'
        New = 'while count != maximum && tree[start + count].b == value {'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-cursor-lookahead'
        File = 'zlib-rs\src\deflate\tree_cursor.rs'
        Old = 'while count < maximum && tree[start + count].b == value {'
        New = 'while count < maximum && tree[start + count].b != value {'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-encoder-cursor-advance'
        File = 'zlib-rs\src\deflate\tree_cursor.rs'
        Old = '*cursor = start + count;'
        New = '*cursor = start + count - 1;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-encoder-cursor-previous'
        File = 'zlib-rs\src\deflate\tree_cursor.rs'
        Old = '*previous = value as isize;'
        New = '*previous = 0;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-cursor-paired-limit'
        File = 'zlib-rs\src\deflate\tree_cursor.rs'
        Old = '        6'
        New = '        6 + 0'
        Additional = @(@{
            File = 'specs\encoder_tree_cursor.rs'
            Old = 'else if start > 0 && values[start - 1] == values[start] { 6 }'
            New = 'else if start > 0 && values[start - 1] == values[start] { 6 + 0 }'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-cursor-paired-limit'
        File = 'zlib-rs\src\deflate\tree_cursor.rs'
        Old = '        6'
        New = '        7'
        Additional = @(@{
            File = 'specs\encoder_tree_cursor.rs'
            Old = 'else if start > 0 && values[start - 1] == values[start] { 6 }'
            New = 'else if start > 0 && values[start - 1] == values[start] { 7 }'
        })
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-runs-long-extra'
        File = 'zlib-rs\src\deflate\tree_run.rs'
        Old = 'Run::ZeroLong { extra: count - 11 }'
        New = 'Run::ZeroLong { extra: count - 10 - 1 }'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-runs-literal'
        File = 'zlib-rs\src\deflate\tree_run.rs'
        Old = 'Run::Literals { value, count }'
        New = 'Run::Literals { value: 0, count }'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-encoder-runs-paired-literal'
        File = 'zlib-rs\src\deflate\tree_run.rs'
        Old = 'Run::Literals { value, count }'
        New = 'Run::Literals { value: value + 0, count }'
        Additional = @(@{
            File = 'specs\encoder_tree_runs.rs'
            Old = 'Seq::new(count, |index: int| (value as nat, 0nat))'
            New = 'Seq::new(count, |index: int| ((value as nat) + 0, 0nat))'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-runs-paired-literal'
        File = 'zlib-rs\src\deflate\tree_run.rs'
        Old = 'Run::Literals { value, count }'
        New = 'Run::Literals { value: 0, count }'
        Additional = @(@{
            File = 'specs\encoder_tree_runs.rs'
            Old = 'Seq::new(count, |index: int| (value as nat, 0nat))'
            New = 'Seq::new(count, |index: int| (0nat, 0nat))'
        })
        DiagnosticFile = 'proofs\encoder_tree_runs.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-runs-record-frequency'
        File = 'zlib-rs\src\deflate\tree_scan.rs'
        Old = 'increment(tree, value as usize, count);'
        New = 'increment(tree, value as usize, 0);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-encoder-runs-discard-emissions'
        File = 'zlib-rs\src\deflate\tree_scan.rs'
        Old = 'record(bl_tree, run);'
        New = 'if false { record(bl_tree, run); }'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-encoder-scan-increment'
        File = 'zlib-rs\src\deflate\tree_scan.rs'
        Old = 'tree[node].a += amount;'
        New = 'tree[node].a += amount + 0;'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-scan-increment'
        File = 'zlib-rs\src\deflate\tree_scan.rs'
        Old = 'tree[node].a += amount;'
        New = 'tree[node].a += 0;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-scan-guard'
        File = 'zlib-rs\src\deflate\tree_scan.rs'
        Old = 'tree[max_code + 1].b = u16::MAX;'
        New = 'tree[max_code + 1].b = 0;'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-encoder-scan-distance-extent'
        File = 'zlib-rs\src\deflate\tree_scan.rs'
        Old = 'scan(bl_tree, distance, distance_max);'
        New = 'scan(bl_tree, distance, literal_max);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-scan-reset-boundary'
        File = 'zlib-rs\src\deflate\tree_frequencies.rs'
        Old = 'while node < used {'
        New = 'while node != used {'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-scan-reset-boundary'
        File = 'zlib-rs\src\deflate\tree_frequencies.rs'
        Old = 'while node < used {'
        New = 'while node + 1 < used {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-tree-build-maximum'
        File = 'zlib-rs\src\deflate\tree_build.rs'
        Old = '*max_code = heap_build::build('
        New = '*max_code = 0 + heap_build::build('
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-tree-build-maximum'
        File = 'zlib-rs\src\deflate\tree_build.rs'
        Old = '*max_code = heap_build::build('
        New = '*max_code = 1 + heap_build::build('
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-tree-build-archive-start'
        File = 'zlib-rs\src\deflate\tree_build.rs'
        Old = "        *end,`n"
        New = "        *end + 1,`n"
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-completion-canonical-bound'
        File = 'zlib-rs\src\deflate\tree_finish.rs'
        Old = 'code_assign::generate(tree, max_code, &counts);'
        New = 'code_assign::generate(tree, max_code + 0, &counts);'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-completion-canonical-bound'
        File = 'zlib-rs\src\deflate\tree_finish.rs'
        Old = 'code_assign::generate(tree, max_code, &counts);'
        New = 'code_assign::generate(tree, max_code + 1, &counts);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-completion-reassignment-choice'
        File = 'zlib-rs\src\deflate\length_complete.rs'
        Old = 'if reassign {'
        New = 'if reassign != false {'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-completion-reassignment-choice'
        File = 'zlib-rs\src\deflate\length_complete.rs'
        Old = 'if reassign {'
        New = 'if !reassign {'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-build-constructor-origin'
        File = 'zlib-rs\src\deflate\heap_build.rs'
        Old = 'heap_construct::construct(tree, heap, depths, used, end, elements);'
        New = 'heap_construct::construct(tree, heap, depths, used, end, elements + 0);'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-build-constructor-origin'
        File = 'zlib-rs\src\deflate\heap_build.rs'
        Old = 'heap_construct::construct(tree, heap, depths, used, end, elements);'
        New = 'heap_construct::construct(tree, heap, depths, used, end, elements + 1);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-build-maximum'
        File = 'zlib-rs\src\deflate\heap_build.rs'
        Old = "    maximum`n}"
        New = "    maximum ^ 1`n}"
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-products-short-prefix'
        File = 'specs\encoder_tree_weight.rs'
        Old = 'if lengths::distance(tree, node, root) < limit { clipped(tree, node, root, limit) } else { 0 }'
        New = 'if lengths::distance(tree, node, root) < limit + 0 { clipped(tree, node, root, limit) } else { 0 }'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-products-short-prefix'
        File = 'specs\encoder_tree_weight.rs'
        Old = 'if lengths::distance(tree, node, root) < limit { clipped(tree, node, root, limit) } else { 0 }'
        New = 'if lengths::distance(tree, node, root) <= limit { clipped(tree, node, root, limit) } else { 0 }'
        DiagnosticFile = 'proofs\encoder_length_strict_prefix.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-preparation-root'
        File = 'zlib-rs\src\deflate\heap_order.rs'
        Old = 'let mut root = used / 2;'
        New = 'let mut root = used / 2 + 0;'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-preparation-root'
        File = 'zlib-rs\src\deflate\heap_order.rs'
        Old = 'let mut root = used / 2;'
        New = 'let mut root = 0;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-encoder-preparation-dummy-frequency'
        File = 'zlib-rs\src\deflate\heap_dummy.rs'
        Old = 'tree[node].a = 1;'
        New = 'tree[node].a = 2;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-preparation-dummy-choice'
        File = 'zlib-rs\src\deflate\heap_dummy.rs'
        Old = 'let node = if *max_code < 2 {'
        New = 'let node = if *max_code < 1 {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-preparation-static-debit'
        File = 'zlib-rs\src\deflate\heap_padding.rs'
        Old = '*static_cost -= stree[node].b as usize;'
        New = '*static_cost -= 0;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-preparation-completion'
        File = 'zlib-rs\src\deflate\heap_prepare.rs'
        Old = 'while *used < 2 {'
        New = 'while *used < 1 {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-preparation-paired-debit'
        File = 'zlib-rs\src\deflate\heap_padding.rs'
        Old = '*optimal -= 1;'
        New = '*optimal -= 1 + 0;'
        Additional = @(@{
            File = 'specs\encoder_heap_padding.rs'
            Old = 'if used < 2 { (2 - used) as nat } else { 0 }'
            New = 'if used < 2 { (2 - used + 0) as nat } else { 0 }'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-preparation-paired-debit'
        File = 'zlib-rs\src\deflate\heap_padding.rs'
        Old = '*optimal -= 1;'
        New = '*optimal -= 2;'
        Additional = @(
            @{
                File = 'zlib-rs\src\deflate\heap_padding.rs'
                Old = '*final(optimal) == *old(optimal) - 1,'
                New = '*final(optimal) == *old(optimal) - 2,'
            },
            @{
                File = 'specs\encoder_heap_padding.rs'
                Old = 'if used < 2 { (2 - used) as nat } else { 0 }'
                New = 'if used < 2 { 2 * (2 - used) as nat } else { 0 }'
            }
        )
        DiagnosticFile = 'proofs\encoder_heap_padding.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-frequency-sibling-step'
        File = 'specs\encoder_heap_frequency_order.rs'
        Old = 'if index % 2 == 0 { index + 1 }'
        New = 'if index % 2 == 0 { index + 1 + 0 }'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-frequency-sibling-step'
        File = 'specs\encoder_heap_frequency_order.rs'
        Old = 'if index % 2 == 0 { index + 1 }'
        New = 'if index % 2 == 0 { index + 3 }'
        DiagnosticFile = 'proofs\encoder_heap_frequency_order.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-encoder-frequency-archive-order'
        File = 'specs\encoder_heap_frequency_order.rs'
        Old = 'tree[#[trigger] nodes[left] as int].a >= tree[#[trigger] nodes[right] as int].a'
        New = 'tree[#[trigger] nodes[left] as int].a <= tree[#[trigger] nodes[right] as int].a'
        DiagnosticFile = 'proofs\encoder_heap_frequency_order.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-encoder-frequency-parent-mass'
        File = 'specs\encoder_heap_frequency_order.rs'
        Old = '== tree[right as int].a as nat + tree[left as int].a as nat'
        New = '== tree[right as int].a as nat + 1nat + tree[left as int].a as nat'
        DiagnosticFile = 'proofs\encoder_heap_frequency_order.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-frequency-parent-mass'
        File = 'specs\encoder_heap_frequency_order.rs'
        Old = '== tree[right as int].a as nat + tree[left as int].a as nat'
        New = '== tree[right as int].a as nat + 0nat + tree[left as int].a as nat'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-frequency-frontier'
        File = 'specs\encoder_heap_frequency_order.rs'
        Old = 'tree[#[trigger] active[left] as int].a >= tree[#[trigger] retired[right] as int].a'
        New = 'tree[#[trigger] active[left] as int].a <= tree[#[trigger] retired[right] as int].a'
        DiagnosticFile = 'proofs\encoder_heap_frequency_order.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-encoder-reassign-cursor-step'
        File = 'zlib-rs\src\deflate\length_leaf.rs'
        Old = '*cursor -= 1;'
        New = '*cursor -= 1 + 0;'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-reassign-leaf-boundary'
        File = 'zlib-rs\src\deflate\length_leaf.rs'
        Old = 'if node <= max_code {'
        New = 'if node < max_code {'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-encoder-reassign-length-store'
        File = 'zlib-rs\src\deflate\length_reassign.rs'
        Old = 'tree[node].b = bits;'
        New = 'tree[node].b = bits - 1;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-reassign-cost-subtraction'
        File = 'zlib-rs\src\deflate\length_reassign.rs'
        Old = '*optimal -= (tree[node].b * tree[node].a) as usize;'
        New = '*optimal -= (bits * tree[node].a) as usize;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-reassign-descending-step'
        File = 'zlib-rs\src\deflate\length_reassign.rs'
        Old = 'bits -= 1;'
        New = 'bits = 0;'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-encoder-reassign-rank-boundary'
        File = 'specs\encoder_length_reassign.rs'
        Old = 'rank < counts[maximum as int]'
        New = 'rank <= counts[maximum as int]'
        DiagnosticFile = 'proofs\encoder_length_reassign.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-reassign-stored-cost'
        File = 'specs\encoder_length_reassign.rs'
        Old = 'tree[node as int].b as nat * tree[node as int].a as nat'
        New = '(tree[node as int].b as nat + 1nat) * tree[node as int].a as nat'
        DiagnosticFile = 'proofs\encoder_length_cost_ready.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-encoder-reassign-paired-terminal-level'
        File = 'zlib-rs\src\deflate\length_reassign.rs'
        Old = 'while bits > 0 {'
        New = 'while bits != 0 {'
        Additional = @(@{
            File = 'specs\encoder_length_reassign.rs'
            Old = 'if maximum == 0 { 0 }'
            New = 'if maximum < 1 { 0 }'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-reassign-paired-terminal-level'
        File = 'zlib-rs\src\deflate\length_reassign.rs'
        Old = 'while bits > 0 {'
        New = 'while bits > 1 {'
        Additional = @(@{
            File = 'specs\encoder_length_reassign.rs'
            Old = 'if maximum == 0 { 0 }'
            New = 'if maximum <= 1 { 0 }'
        })
        DiagnosticFile = 'proofs\encoder_length_reassign.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-reassign-zero-overflow'
        File = 'zlib-rs\src\deflate\length_finish.rs'
        Old = 'if *overflow == 0 {'
        New = 'if *overflow <= 0 {'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-reassign-zero-flag'
        File = 'zlib-rs\src\deflate\length_finish.rs'
        Old = 'return false;'
        New = 'return true;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-reassign-positive-flag'
        File = 'zlib-rs\src\deflate\length_finish.rs'
        Old = '    true'
        New = '    false'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-length-overflow-threshold'
        File = 'specs\encoder_tree_weight.rs'
        Old = 'distance(tree, node, root) > limit'
        New = 'distance(tree, node, root) > limit + 0'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-length-overflow-threshold'
        File = 'specs\encoder_tree_weight.rs'
        Old = 'distance(tree, node, root) > limit'
        New = 'distance(tree, node, root) >= limit'
        DiagnosticFile = 'proofs\encoder_tree_weight.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-length-histogram-increment'
        File = 'zlib-rs\src\deflate\length_histogram.rs'
        Old = 'counts[usize::from(bits)] += 1;'
        New = 'counts[usize::from(bits)] += 2;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-length-histogram-boundary'
        File = 'specs\encoder_length_histogram.rs'
        Old = 'if node <= max_code'
        New = 'if node < max_code'
        DiagnosticFile = 'proofs\encoder_length_histogram.rs'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-length-paired-count'
        File = 'zlib-rs\src\deflate\length_histogram.rs'
        Old = 'counts[usize::from(bits)] += 1;'
        New = 'counts[usize::from(bits)] += 1 + 0;'
        Additional = @(@{
            File = 'specs\encoder_length_histogram.rs'
            Old = 'if level(node) == bits { 1int } else { 0int }'
            New = 'if level(node) == bits { 1int + 0int } else { 0int }'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-length-paired-count'
        File = 'zlib-rs\src\deflate\length_histogram.rs'
        Old = 'counts[usize::from(bits)] += 1;'
        New = 'counts[usize::from(bits)] += 2;'
        Additional = @(
            @{
                File = 'zlib-rs\src\deflate\length_histogram.rs'
                Old = 'final(counts)@[bits as int] == old(counts)@[bits as int] + 1'
                New = 'final(counts)@[bits as int] == old(counts)@[bits as int] + 2'
            },
            @{
                File = 'zlib-rs\src\deflate\length_histogram.rs'
                Old = 'model::count(final(counts)@, 15) == model::count(old(counts)@, 15) + 1'
                New = 'model::count(final(counts)@, 15) == model::count(old(counts)@, 15) + 2'
            },
            @{
                File = 'specs\encoder_length_histogram.rs'
                Old = 'if level(node) == bits { 1int } else { 0int }'
                New = 'if level(node) == bits { 2int } else { 0int }'
            }
        )
        DiagnosticFile = 'proofs\encoder_length_histogram.rs'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-length-position-step'
        File = 'zlib-rs\src\deflate\length_generate.rs'
        Old = 'position += 1;'
        New = 'position += 1 + 0;'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-length-leaf-boundary'
        File = 'zlib-rs\src\deflate\length_generate.rs'
        Old = 'if node <= max_code {'
        New = 'if node < max_code {'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-length-dynamic-cost'
        File = 'zlib-rs\src\deflate\length_generate.rs'
        Old = '*optimal += frequency * (bits as usize + xbits);'
        New = '*optimal += frequency * (bits as usize);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-encoder-length-static-cost'
        File = 'zlib-rs\src\deflate\length_generate.rs'
        Old = '*fixed += frequency * (static_tree[node].b as usize + xbits);'
        New = '*fixed += frequency * (bits as usize + xbits);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-encoder-length-overflow-seed'
        File = 'zlib-rs\src\deflate\length_generate.rs'
        Old = 'let mut overflow = 0;'
        New = 'let mut overflow = 1;'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'equivalent-encoder-length-paired-extra'
        File = 'zlib-rs\src\deflate\length_generate.rs'
        Old = 'xbits = extra[node - base] as usize;'
        New = 'xbits = (extra[node - base] as usize) + 0;'
        Additional = @(@{
            File = 'specs\encoder_length_cost.rs'
            Old = 'extra[node as int - base as int] as nat'
            New = 'extra[node as int - base as int] as nat + 0nat'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-length-paired-extra'
        File = 'zlib-rs\src\deflate\length_generate.rs'
        Old = 'xbits = extra[node - base] as usize;'
        New = 'xbits = 0;'
        Additional = @(@{
            File = 'specs\encoder_length_cost.rs'
            Old = 'extra[node as int - base as int] as nat'
            New = '0nat'
        })
        DiagnosticFile = 'proofs\encoder_length_cost.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-length-parent-step'
        File = 'zlib-rs\src\deflate\tree_length.rs'
        Old = 'let mut bits = tree[tree[node].b as usize].b + 1;'
        New = 'let mut bits = tree[tree[node].b as usize].b + (1 + 0);'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-length-root-store'
        File = 'zlib-rs\src\deflate\tree_length.rs'
        Old = 'tree[heap[start] as usize].b = 0;'
        New = 'tree[heap[start] as usize].b = 1;'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-length-overflow-increment'
        File = 'zlib-rs\src\deflate\tree_length.rs'
        Old = '*overflow += 1;'
        New = '*overflow += 0;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-length-node-store'
        File = 'zlib-rs\src\deflate\tree_length.rs'
        Old = 'tree[node].b = bits;'
        New = 'tree[node].b = 0;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-encoder-length-balance-store'
        File = 'zlib-rs\src\deflate\length_balance.rs'
        Old = 'counts[maximum] -= 1;'
        New = 'counts[maximum] -= 1 + 0;'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-length-balance-split'
        File = 'zlib-rs\src\deflate\length_balance.rs'
        Old = 'counts[bits + 1] += 2;'
        New = 'counts[bits + 1] += 1;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-encoder-length-balance-overflow'
        File = 'zlib-rs\src\deflate\length_balance.rs'
        Old = '*overflow -= 2;'
        New = '*overflow -= 1;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-heap-archive-inventory'
        File = 'specs\encoder_heap_inventory.rs'
        Old = '(first + index) as u32'
        New = '(first + index + 0) as u32'
        Failure = $null
    },
    @{
        Name = 'wrong-heap-archive-inventory-parent'
        File = 'specs\encoder_heap_inventory.rs'
        Old = '(first + index) as u32'
        New = '(first + index + 1) as u32'
        DiagnosticFile = 'proofs\encoder_heap_inventory.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-heap-archive-inventory-extent'
        File = 'specs\encoder_heap_inventory.rs'
        Old = '(next - first) as nat'
        New = '(next - first + 1) as nat'
        DiagnosticFile = 'proofs\encoder_heap_inventory.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-heap-archive-count'
        File = 'specs\encoder_heap_archive.rs'
        Old = '{ 1nat } else { 0nat }'
        New = '{ 1nat + 0nat } else { 0nat }'
        Failure = $null
    },
    @{
        Name = 'wrong-heap-archive-count'
        File = 'specs\encoder_heap_archive.rs'
        Old = '{ 1nat } else { 0nat }'
        New = '{ 0nat } else { 0nat }'
        DiagnosticFile = 'proofs\encoder_heap_archive.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-heap-archive-binary'
        File = 'specs\encoder_heap_archive.rs'
        Old = '#[trigger] child_count(nodes, tree, parent) == 2)'
        New = '#[trigger] child_count(nodes, tree, parent) == 1)'
        DiagnosticFile = 'proofs\encoder_heap_archive.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-heap-archive-paired-count'
        File = 'specs\encoder_heap_archive.rs'
        Old = '{ 1nat } else { 0nat }'
        New = '{ 0nat } else { 0nat }'
        Additional = @(@{
            File = 'specs\encoder_heap_archive.rs'
            Old = '#[trigger] child_count(nodes, tree, parent) == 2)'
            New = '#[trigger] child_count(nodes, tree, parent) == 0)'
        })
        DiagnosticFile = 'proofs\encoder_heap_archive.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-heap-archive-paired-count'
        File = 'specs\encoder_heap_archive.rs'
        Old = '{ 1nat } else { 0nat }'
        New = '{ 1nat + 0nat } else { 0nat }'
        Additional = @(@{
            File = 'specs\encoder_heap_archive.rs'
            Old = '#[trigger] child_count(nodes, tree, parent) == 2)'
            New = '#[trigger] child_count(nodes, tree, parent) == 2 + 0)'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-heap-archive-edge'
        File = 'specs\encoder_heap_archive.rs'
        Old = 'nodes[index + 1] == tree[nodes[index] as int].b as u32'
        New = 'nodes[index + 1] == nodes[index]'
        DiagnosticFile = 'proofs\encoder_heap_archive.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-heap-archive-root-model'
        File = 'specs\encoder_heap_archive.rs'
        Old = 'heap[start as int] == root'
        New = 'heap[start as int] == root + 1'
        DiagnosticFile = 'proofs\encoder_heap_archive.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-heap-archive-parent-model'
        File = 'specs\encoder_heap_archive.rs'
        Old = 'child < parent <= root'
        New = 'child <= root'
        DiagnosticFile = 'proofs\encoder_heap_archive.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-heap-archive-parent-store'
        File = 'zlib-rs\src\deflate\heap_finish.rs'
        Old = 'heap[*end] = heap[1];'
        New = 'heap[*end] = heap[1]; _tree[heap[*end + 1] as usize].b = 0;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-heap-archive-depth-store'
        File = 'zlib-rs\src\deflate\heap_finish.rs'
        Old = 'heap[*end] = heap[1];'
        New = 'heap[*end] = heap[1]; _depths[heap[*end + 1] as usize] = _depths[heap[*end] as usize];'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-heap-archive-duplicate-store'
        File = 'zlib-rs\src\deflate\heap_finish.rs'
        Old = 'heap[*end] = heap[1];'
        New = 'heap[*end] = heap[1]; heap[*end + 1] = heap[*end];'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-heap-tree-root'
        File = 'zlib-rs\src\deflate\heap_finish.rs'
        Old = 'heap[*end] = heap[1];'
        New = 'heap[*end] = heap[1] + 0;'
        Failure = $null
    },
    @{
        Name = 'wrong-heap-tree-termination'
        File = 'zlib-rs\src\deflate\heap_construct.rs'
        Old = 'if *used < 2 {'
        New = 'if *used < 3 {'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-heap-tree-end'
        File = 'zlib-rs\src\deflate\heap_finish.rs'
        Old = '*end -= 1;'
        New = '*end -= 2;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-heap-tree-root'
        File = 'zlib-rs\src\deflate\heap_finish.rs'
        Old = 'heap[*end] = heap[1];'
        New = 'heap[*end] = 0;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-heap-tree-heap-frame'
        File = 'zlib-rs\src\deflate\heap_finish.rs'
        Old = 'heap[*end] = heap[1];'
        New = 'heap[*end] = heap[1]; heap[0] = 0;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-heap-tree-frequency-frame'
        File = 'zlib-rs\src\deflate\heap_finish.rs'
        Old = 'heap[*end] = heap[1];'
        New = 'heap[*end] = heap[1]; _tree[0].a = 0;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-heap-tree-depth-frame'
        File = 'zlib-rs\src\deflate\heap_finish.rs'
        Old = 'heap[*end] = heap[1];'
        New = 'heap[*end] = heap[1]; _depths[0] = 0;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-heap-tree-root-frame'
        File = 'zlib-rs\src\deflate\heap_finish.rs'
        Old = 'heap[*end] = heap[1];'
        New = 'heap[*end] = heap[1]; _tree[heap[1] as usize].b = 0;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-heap-merge-node'
        File = 'zlib-rs\src\deflate\heap_merge.rs'
        Old = '*node += 1;'
        New = '*node = *node + 1;'
        Failure = $null
    },
    @{
        Name = 'wrong-heap-merge-left-tail'
        File = 'zlib-rs\src\deflate\heap_merge.rs'
        Old = 'heap[*end] = left as u32;'
        New = 'heap[*end] = right as u32;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-heap-merge-right-tail'
        File = 'zlib-rs\src\deflate\heap_merge.rs'
        Old = 'heap[*end] = right as u32;'
        New = 'heap[*end] = left as u32;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-heap-merge-parent-alias'
        File = 'zlib-rs\src\deflate\heap_merge.rs'
        Old = 'heap_parent::create(tree, depths, parent, left, right);'
        New = 'heap_parent::create(tree, depths, parent, left, left);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-heap-merge-root'
        File = 'zlib-rs\src\deflate\heap_merge.rs'
        Old = 'heap[1] = parent as u32;'
        New = 'heap[1] = left as u32;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-heap-merge-node'
        File = 'zlib-rs\src\deflate\heap_merge.rs'
        Old = '*node += 1;'
        New = '*node += 2;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-heap-merge-sift'
        File = 'zlib-rs\src\deflate\heap_merge.rs'
        Old = 'heap_sift::sift(tree, heap, depths, *used, 1);'
        New = 'heap_sift::sift(tree, heap, depths, *used, 2);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-heap-merge-frame'
        File = 'zlib-rs\src\deflate\heap_merge.rs'
        Old = 'heap[*end] = right as u32;'
        New = 'heap[*end] = right as u32; heap[0] = 0;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-heap-merge-projection-model'
        File = 'specs\encoder_heap_projection.rs'
        Old = 'tree[nodes[index] as int].a as nat'
        New = '0nat'
        DiagnosticFile = 'proofs\encoder_heap_projection.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-heap-merge-paired-model'
        File = 'zlib-rs\src\deflate\heap_merge.rs'
        Old = 'heap[1] = parent as u32;'
        New = 'heap[1] = left as u32;'
        Additional = @(@{
            File = 'specs\encoder_heap_projection.rs'
            Old = 'tree[nodes[index] as int].a as nat'
            New = '0nat'
        })
        DiagnosticFile = 'proofs\encoder_heap_projection.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-heap-merge-paired-model'
        File = 'zlib-rs\src\deflate\heap_merge.rs'
        Old = 'heap[1] = parent as u32;'
        New = 'heap[1] = (parent + 0) as u32;'
        Additional = @(@{
            File = 'specs\encoder_heap_projection.rs'
            Old = 'tree[nodes[index] as int].a as nat'
            New = '(tree[nodes[index] as int].a as nat + 0)'
        })
        Failure = $null
    },
    @{
        Name = 'equivalent-heap-ops-remove-count'
        File = 'zlib-rs\src\deflate\heap_remove.rs'
        Old = '*used -= 1;'
        New = '*used = *used - 1;'
        Failure = $null
    },
    @{
        Name = 'wrong-heap-ops-remove-root'
        File = 'zlib-rs\src\deflate\heap_remove.rs'
        Old = 'let top = heap[1];'
        New = 'let top = heap[2];'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-heap-ops-remove-replacement'
        File = 'zlib-rs\src\deflate\heap_remove.rs'
        Old = 'heap[1] = heap[*used];'
        New = 'heap[1] = top;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-heap-ops-remove-count'
        File = 'zlib-rs\src\deflate\heap_remove.rs'
        Old = '*used -= 1;'
        New = '*used -= 2;'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-heap-ops-remove-tail'
        File = 'zlib-rs\src\deflate\heap_remove.rs'
        Old = 'heap[1] = heap[*used];'
        New = 'heap[1] = heap[*used]; heap[*used] = 0;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-heap-ops-parent-sum'
        File = 'zlib-rs\src\deflate\heap_parent.rs'
        Old = 'tree[node].a = tree[left].a + tree[right].a;'
        New = 'tree[node].a = tree[right].a + tree[left].a;'
        Failure = $null
    },
    @{
        Name = 'wrong-heap-ops-parent-sum'
        File = 'zlib-rs\src\deflate\heap_parent.rs'
        Old = 'tree[node].a = tree[left].a + tree[right].a;'
        New = 'tree[node].a = tree[left].a;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-heap-ops-parent-depth'
        File = 'zlib-rs\src\deflate\heap_parent.rs'
        Old = 'depths[node] = Ord::max(depths[left], depths[right]) + 1;'
        New = 'depths[node] = Ord::max(depths[left], depths[right]);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-heap-ops-parent-left'
        File = 'zlib-rs\src\deflate\heap_parent.rs'
        Old = 'tree[left].b = node as u16;'
        New = 'tree[left].b = left as u16;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-heap-ops-parent-right'
        File = 'zlib-rs\src\deflate\heap_parent.rs'
        Old = 'tree[right].b = node as u16;'
        New = 'tree[right].b = right as u16;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-heap-ops-parent-frequency-frame'
        File = 'zlib-rs\src\deflate\heap_parent.rs'
        Old = 'tree[right].b = node as u16;'
        New = 'tree[right].b = node as u16; tree[left].a = 0;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-heap-ops-parent-depth-frame'
        File = 'zlib-rs\src\deflate\heap_parent.rs'
        Old = 'tree[right].b = node as u16;'
        New = 'tree[right].b = node as u16; depths[left] = 0;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-heap-ops-parent-model'
        File = 'specs\encoder_heap_mass.rs'
        Old = 'if left >= right { left + 1 } else { right + 1 }'
        New = 'if left >= right { left } else { right }'
        DiagnosticFile = 'proofs\encoder_heap_mass.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-heap-ops-parent-paired-model'
        File = 'zlib-rs\src\deflate\heap_parent.rs'
        Old = 'depths[node] = Ord::max(depths[left], depths[right]) + 1;'
        New = 'depths[node] = Ord::max(depths[left], depths[right]);'
        Additional = @(@{
            File = 'specs\encoder_heap_mass.rs'
            Old = 'if left >= right { left + 1 } else { right + 1 }'
            New = 'if left >= right { left } else { right }'
        })
        DiagnosticFile = 'proofs\encoder_heap_mass.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-heap-ops-parent-paired-model'
        File = 'zlib-rs\src\deflate\heap_parent.rs'
        Old = 'depths[node] = Ord::max(depths[left], depths[right]) + 1;'
        New = 'depths[node] = Ord::max(depths[right], depths[left]) + 1;'
        Additional = @(@{
            File = 'specs\encoder_heap_mass.rs'
            Old = 'if left >= right { left + 1 } else { right + 1 }'
            New = 'if right > left { right + 1 } else { left + 1 }'
        })
        Failure = $null
    },
    @{
        Name = 'equivalent-heap-sift-key'
        File = 'zlib-rs\src\deflate\heap_sift.rs'
        Old = 'let result = (frequency as u32) << 8 | depth as u32;'
        New = 'let result = depth as u32 | (frequency as u32) << 8;'
        Failure = $null
    },
    @{
        Name = 'wrong-heap-sift-key'
        File = 'zlib-rs\src\deflate\heap_sift.rs'
        Old = 'let result = (frequency as u32) << 8 | depth as u32;'
        New = 'let result = (frequency as u32) << 7 | depth as u32;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-heap-sift-child'
        File = 'zlib-rs\src\deflate\heap_sift.rs'
        Old = 'if right_key <= child_key {'
        New = 'if right_key >= child_key {'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-heap-sift-promotion'
        File = 'zlib-rs\src\deflate\heap_sift.rs'
        Old = 'heap[k] = heap[j];'
        New = 'heap[k] = value;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-heap-sift-stride'
        File = 'zlib-rs\src\deflate\heap_sift.rs'
        Old = 'j <<= 1;'
        New = 'j <<= 2;'
        Failure = 'invariant not satisfied at end of loop'
    },
    @{
        Name = 'wrong-heap-sift-frame'
        File = 'zlib-rs\src\deflate\heap_sift.rs'
        Old = 'let mut k = root;'
        New = 'heap[0] = 0; let mut k = root;'
        Failure = 'invariant not satisfied before loop'
    },
    @{
        Name = 'wrong-heap-sift-final-value'
        File = 'zlib-rs\src\deflate\heap_sift.rs'
        Old = 'return;'
        New = 'heap[k] = 0; return;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-heap-sift-model'
        File = 'specs\encoder_heap_order.rs'
        Old = 'frequency as nat * 256 + depth as nat'
        New = '0nat'
        DiagnosticFile = 'proofs\encoder_heap_order.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-heap-sift-paired-model'
        File = 'zlib-rs\src\deflate\heap_sift.rs'
        Old = 'let result = (frequency as u32) << 8 | depth as u32;'
        New = 'let result = 0u32;'
        Additional = @(@{
            File = 'specs\encoder_heap_order.rs'
            Old = 'frequency as nat * 256 + depth as nat'
            New = '0nat'
        })
        DiagnosticFile = 'proofs\encoder_heap_order.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-heap-sift-paired-model'
        File = 'zlib-rs\src\deflate\heap_sift.rs'
        Old = 'let result = (frequency as u32) << 8 | depth as u32;'
        New = 'let result = depth as u32 | (frequency as u32) << 8;'
        Additional = @(@{
            File = 'specs\encoder_heap_order.rs'
            Old = 'frequency as nat * 256 + depth as nat'
            New = 'depth as nat + frequency as nat * 256'
        })
        Failure = $null
    },
    @{
        Name = 'equivalent-heap-init-selection'
        File = 'zlib-rs\src\deflate\heap_init.rs'
        Old = 'if tree[symbol].a > 0 {'
        New = 'if tree[symbol].a != 0 {'
        Failure = $null
    },
    @{
        Name = 'wrong-heap-init-selection'
        File = 'zlib-rs\src\deflate\heap_init.rs'
        Old = 'if tree[symbol].a > 0 {'
        New = 'if tree[symbol].a > 1 {'
        Failure = 'invariant not satisfied at end of loop'
    },
    @{
        Name = 'wrong-heap-init-index'
        File = 'zlib-rs\src\deflate\heap_init.rs'
        Old = 'heap[*heap_len] = symbol as u32;'
        New = 'heap[*heap_len] = 0;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-heap-init-maximum'
        File = 'zlib-rs\src\deflate\heap_init.rs'
        Old = 'max_code = symbol as isize;'
        New = 'max_code = 0;'
        Failure = 'invariant not satisfied at end of loop'
    },
    @{
        Name = 'wrong-heap-init-depth'
        File = 'zlib-rs\src\deflate\heap_init.rs'
        Old = 'depth[symbol] = 0;'
        New = 'depth[symbol] = 1;'
        Failure = 'invariant not satisfied at end of loop'
    },
    @{
        Name = 'wrong-heap-init-clear'
        File = 'zlib-rs\src\deflate\heap_init.rs'
        Old = 'tree[symbol].b = 0;'
        New = 'tree[symbol].b = 1;'
        Failure = 'invariant not satisfied at end of loop'
    },
    @{
        Name = 'wrong-heap-init-end'
        File = 'zlib-rs\src\deflate\heap_init.rs'
        Old = '*heap_max = heap.len();'
        New = '*heap_max = heap.len() - 1;'
        Failure = 'invariant not satisfied before loop'
    },
    @{
        Name = 'wrong-heap-init-tail'
        File = 'zlib-rs\src\deflate\heap_init.rs'
        Old = '*heap_len = 0;'
        New = '*heap_len = 0; heap[0] = 0;'
        Failure = 'invariant not satisfied before loop'
    },
    @{
        Name = 'wrong-heap-init-model'
        File = 'specs\encoder_heap.rs'
        Old = 'node.a > 0'
        New = 'node.a > 1'
        DiagnosticFile = 'proofs\encoder_heap.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-heap-init-paired-model'
        File = 'zlib-rs\src\deflate\heap_init.rs'
        Old = 'if tree[symbol].a > 0 {'
        New = 'if tree[symbol].a > 1 {'
        Additional = @(@{
            File = 'specs\encoder_heap.rs'
            Old = 'node.a > 0'
            New = 'node.a > 1'
        })
        DiagnosticFile = 'proofs\encoder_heap.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-heap-init-paired-model'
        File = 'zlib-rs\src\deflate\heap_init.rs'
        Old = 'if tree[symbol].a > 0 {'
        New = 'if 0 < tree[symbol].a {'
        Additional = @(@{
            File = 'specs\encoder_heap.rs'
            Old = 'node.a > 0'
            New = '0 < node.a'
        })
        Failure = $null
    },
    @{
        Name = 'equivalent-assignment-increment'
        File = 'zlib-rs\src\deflate\code_assign.rs'
        Old = 'next_code[length as usize] += 1;'
        New = 'next_code[length as usize] = 1 + next_code[length as usize];'
        Failure = $null
    },
    @{
        Name = 'wrong-assignment-skipped-symbol'
        File = 'zlib-rs\src\deflate\code_assign.rs'
        Old = 'while symbol <= max_code {'
        New = 'while symbol < max_code {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-assignment-codeword'
        File = 'zlib-rs\src\deflate\code_assign.rs'
        Old = 'code_bits::reverse_code(next_code[length as usize], length)'
        New = 'code_bits::reverse_code(0, length)'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-assignment-increment'
        File = 'zlib-rs\src\deflate\code_assign.rs'
        Old = 'next_code[length as usize] += 1;'
        New = 'next_code[length as usize] += 0;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-assignment-length-field'
        File = 'zlib-rs\src\deflate\code_assign.rs'
        Old = 'next_code[length as usize] += 1;'
        New = 'next_code[length as usize] += 1; tree[symbol].b = 0;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-assignment-tail'
        File = 'zlib-rs\src\deflate\code_assign.rs'
        Old = 'let mut symbol = 0;'
        New = 'if max_code + 1 < tree.len() { tree[max_code + 1].a = 0; } let mut symbol = 0;'
        Failure = 'invariant not satisfied before loop'
    },
    @{
        Name = 'wrong-assignment-model'
        File = 'specs\encoder_tree.rs'
        Old = 'huffman_specs::canonical_code(lengths(before, used), index) as u16'
        New = '0u16'
        DiagnosticFile = 'proofs\encoder_tree.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-assignment-paired-model'
        File = 'zlib-rs\src\deflate\code_assign.rs'
        Old = 'code_bits::reverse_code(next_code[length as usize], length)'
        New = 'code_bits::reverse_code(0, length)'
        Additional = @(@{
            File = 'specs\encoder_tree.rs'
            Old = 'huffman_specs::canonical_code(lengths(before, used), index) as u16'
            New = '0u16'
        })
        DiagnosticFile = 'proofs\encoder_tree.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-assignment-paired-model'
        File = 'zlib-rs\src\deflate\code_assign.rs'
        Old = 'code_bits::reverse_code(next_code[length as usize], length)'
        New = 'code_bits::reverse_code(0 + next_code[length as usize], length)'
        Additional = @(@{
            File = 'specs\encoder_tree.rs'
            Old = 'huffman_specs::canonical_code(lengths(before, used), index) as u16'
            New = '(0 + huffman_specs::canonical_code(lengths(before, used), index)) as u16'
        })
        Failure = $null
    },
    @{
        Name = 'equivalent-encoder-code-bits'
        File = 'zlib-rs\src\deflate\code_bits.rs'
        Old = 'let pairs = ((word & 0x5555) << 1) | ((word & 0xaaaa) >> 1);'
        New = 'let pairs = ((word & 0xaaaa) >> 1) | ((word & 0x5555) << 1);'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-code-reversal'
        File = 'zlib-rs\src\deflate\code_bits.rs'
        Old = 'let reversed = ((nibbles & 0x00ff) << 8) | ((nibbles & 0xff00) >> 8);'
        New = 'let reversed = word;'
        Failure = 'requires not satisfied'
    },
    @{
        Name = 'wrong-encoder-code-shift'
        File = 'zlib-rs\src\deflate\code_bits.rs'
        Old = 'let result = reversed >> (16 - length);'
        New = 'let result = reversed >> (15 - length);'
        Failure = 'requires not satisfied'
    },
    @{
        Name = 'wrong-encoder-code-wire-model'
        File = 'specs\encoder_code.rs'
        Old = 'bit_specs::word_bit(word as u64, (length as int - 1 - index) as nat)'
        New = 'bit_specs::word_bit(word as u64, index as nat)'
        DiagnosticFile = 'proofs\encoder_code.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-encoder-code-starts'
        File = 'zlib-rs\src\deflate\code_starts.rs'
        Old = 'let sum = code + counts[bits - 1];'
        New = 'let sum = counts[bits - 1] + code;'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-code-starts-count'
        File = 'zlib-rs\src\deflate\code_starts.rs'
        Old = 'let sum = code + counts[bits - 1];'
        New = 'let sum = code;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-encoder-code-starts-shift'
        File = 'zlib-rs\src\deflate\code_starts.rs'
        Old = 'code = sum << 1;'
        New = 'code = sum;'
        Failure = 'requires not satisfied'
    },
    @{
        Name = 'wrong-encoder-code-starts-store'
        File = 'zlib-rs\src\deflate\code_starts.rs'
        Old = 'next_code[bits] = code;'
        New = 'next_code[bits] = 0;'
        Failure = 'invariant not satisfied at end of loop'
    },
    @{
        Name = 'equivalent-pending-remaining'
        File = 'zlib-rs\src\deflate\pending_state.rs'
        Old = 'capacity - (out + pending)'
        New = 'capacity - out - pending'
        Failure = $null
    },
    @{
        Name = 'equivalent-pending-advance'
        File = 'zlib-rs\src\deflate\pending_state.rs'
        Old = '*out = out.wrapping_add(amount);'
        New = '*out += amount;'
        Failure = $null
    },
    @{
        Name = 'equivalent-pending-advance-paired-model'
        File = 'zlib-rs\src\deflate\pending_state.rs'
        Old = '*out = out.wrapping_add(amount);'
        New = '*out = amount.wrapping_add(*out);'
        Additional = @(@{
            File = 'specs\pending.rs'
            Old = 'if amount == pending { 0 } else { out + amount }'
            New = 'if amount == pending { 0 } else { amount + out }'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-pending-reset-cursor'
        File = 'zlib-rs\src\deflate\pending_state.rs'
        Old = '*pending = 0;'
        New = '*pending = 0; return;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-pending-remaining'
        File = 'zlib-rs\src\deflate\pending_state.rs'
        Old = 'capacity - (out + pending)'
        New = 'capacity - pending'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-pending-advance'
        File = 'zlib-rs\src\deflate\pending_state.rs'
        Old = '*out = out.wrapping_add(amount);'
        New = '*out += 0;'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-pending-rewind'
        File = 'zlib-rs\src\deflate\pending_state.rs'
        Old = 'pub(super) fn rewind(out: &mut usize, pending: &mut usize, amount: usize) {'
        New = 'pub(super) fn rewind(out: &mut usize, pending: &mut usize, amount: usize) { let amount = 0;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-pending-append-start'
        File = 'zlib-rs\src\deflate\pending_state.rs'
        Old = 'let start = out + pending;'
        New = 'let start = pending;'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-pending-append-length'
        File = 'zlib-rs\src\deflate\pending_state.rs'
        Old = 'let next_pending = pending + amount;'
        New = 'let next_pending = amount;'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-pending-advance-paired-model'
        File = 'zlib-rs\src\deflate\pending_state.rs'
        Old = '*out = out.wrapping_add(amount);'
        New = '*out += 0;'
        Additional = @(@{
            File = 'specs\pending.rs'
            Old = 'if amount == pending { 0 } else { out + amount }'
            New = 'if amount == pending { 0 } else { out }'
        })
        DiagnosticFile = 'proofs\pending.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-record-cursor-cost-valid-concat'
        File = 'proofs\encoder_symbols.rs'
        Old = '<==> model::valid_records(left) && model::valid_records(right),'
        New = '<==> model::valid_records(right) && model::valid_records(left),'
        Failure = $null
    },
    @{
        Name = 'equivalent-record-cursor-cost-consumption'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = 'old(self).fixed_cost() == Self::record_cost(record) + final(self).fixed_cost()'
        New = 'old(self).fixed_cost() == final(self).fixed_cost() + Self::record_cost(record)'
        Failure = $null
    },
    @{
        Name = 'wrong-record-cursor-cost-valid-concat'
        File = 'proofs\encoder_symbols.rs'
        Old = '<==> model::valid_records(left) && model::valid_records(right),'
        New = '<==> model::valid_records(left) || model::valid_records(right),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-record-cursor-cost-concat'
        File = 'proofs\encoder_symbols.rs'
        Old = '== model::fixed_record_sum(left) + model::fixed_record_sum(right),'
        New = '== model::fixed_record_sum(left) + model::fixed_record_sum(right) + 1,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-record-cursor-cost-head'
        File = 'proofs\encoder_symbols.rs'
        Old = '== model::fixed_record_size(tokens.first()) + model::fixed_record_sum(tokens.skip(1)),'
        New = '== model::fixed_record_sum(tokens.skip(1)),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-record-cursor-cost-valid-view'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = @'
        pub closed spec fn valid_records(&self) -> bool {
            model::valid_records(model::records(self@, self@.len()))
'@
        New = @'
        pub closed spec fn valid_records(&self) -> bool {
            true
'@
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-record-cursor-cost-view'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = @'
            model::fixed_record_sum(model::records(self@, self@.len()))
'@
        New = @'
            model::fixed_record_sum(model::records(self@, self@.len())) + 1
'@
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-record-cursor-cost-item'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = @'
            model::fixed_record_size(record)
'@
        New = @'
            model::fixed_record_size(record) + 1
'@
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-record-cursor-cost-consumption'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = 'old(self).fixed_cost() == Self::record_cost(record) + final(self).fixed_cost()'
        New = 'old(self).fixed_cost() == final(self).fixed_cost()'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-record-cursor-cost-exhausted'
        File = 'zlib-rs\src\deflate\symbol_buffer.rs'
        Old = 'None => old(self).fixed_cost() == 0 && final(self).fixed_cost() == 0,'
        New = 'None => old(self).fixed_cost() == 1 && final(self).fixed_cost() == 0,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-fixed-record-word-guard'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = "if dist == 0 {`n        let node = static_tables::STATIC_LTREE[lc as usize];"
        New = "if dist < 1 {`n        let node = static_tables::STATIC_LTREE[lc as usize];"
        Failure = $null
    },
    @{
        Name = 'equivalent-fixed-record-word-index'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'let node = static_tables::STATIC_LTREE[lc as usize];'
        New = 'let node = static_tables::STATIC_LTREE[lc as usize + 0];'
        Failure = $null
    },
    @{
        Name = 'wrong-fixed-record-word-guard'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = "if dist == 0 {`n        let node = static_tables::STATIC_LTREE[lc as usize];"
        New = "if dist == 1 {`n        let node = static_tables::STATIC_LTREE[lc as usize];"
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-record-word-index'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'let node = static_tables::STATIC_LTREE[lc as usize];'
        New = 'let node = static_tables::STATIC_LTREE[lc as usize + 1];'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-record-word-literal-code'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = "proof! { packing::fixed_literal_ready(lc as int); }`n        (node.code() as u64, node.len() as usize)"
        New = "proof! { packing::fixed_literal_ready(lc as int); }`n        ((node.code() as u64) ^ 1, node.len() as usize)"
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-record-word-literal-width'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = "proof! { packing::fixed_literal_ready(lc as int); }`n        (node.code() as u64, node.len() as usize)"
        New = "proof! { packing::fixed_literal_ready(lc as int); }`n        (node.code() as u64, node.len() as usize + 1)"
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-record-word-match-distance'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'fixed_matched(lc, dist)'
        New = 'fixed_matched(lc, 0)'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-record-word-match-length'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'fixed_matched(lc, dist)'
        New = 'fixed_matched(0, dist)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-record-word-cost'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = 'ensures result.1 == crate::encoder_symbol_specs::fixed_record_size((dist, lc)),'
        New = 'ensures result.1 == crate::encoder_symbol_specs::fixed_record_size((dist, lc)) + 1,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-record-word-lower'
        File = 'zlib-rs\src\deflate\match_words.rs'
        Old = '8 <= result.1 <= 31,'
        New = '9 <= result.1 <= 31,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-send-pending-tuple'
        File = 'zlib-rs\src\deflate\bit_send.rs'
        Old = 'bit_overflow::emit_pending(storage, out, pending, word, count, value, prepared);'
        New = 'bit_overflow::emit_pending(storage, out, pending, word, count, value, (prepared.0, prepared.1));'
        Failure = $null
    },
    @{
        Name = 'equivalent-send-pending-value'
        File = 'zlib-rs\src\deflate\bit_send.rs'
        Old = 'if let Some(prepared) = prepare(word, count, value, len) {'
        New = 'if let Some(prepared) = prepare(word, count, value + 0, len) {'
        Failure = $null
    },
    @{
        Name = 'wrong-send-pending-omitted-write'
        File = 'zlib-rs\src\deflate\bit_send.rs'
        Old = 'bit_overflow::emit_pending(storage, out, pending, word, count, value, prepared);'
        New = 'let _ = prepared;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-send-pending-value'
        File = 'zlib-rs\src\deflate\bit_send.rs'
        Old = 'bit_overflow::emit_pending(storage, out, pending, word, count, value, prepared);'
        New = 'bit_overflow::emit_pending(storage, out, pending, word, count, 0, prepared);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-send-pending-length'
        File = 'zlib-rs\src\deflate\bit_send.rs'
        Old = 'if let Some(prepared) = prepare(word, count, value, len) {'
        New = 'if let Some(prepared) = prepare(word, count, value, 0) {'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-send-pending-count'
        File = 'zlib-rs\src\deflate\bit_send.rs'
        Old = 'bit_overflow::emit_pending(storage, out, pending, word, count, value, prepared);'
        New = 'bit_overflow::emit_pending(storage, out, pending, word, count, value, prepared); *count = 0;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-send-pending-offset'
        File = 'zlib-rs\src\deflate\bit_send.rs'
        Old = 'bit_overflow::emit_pending(storage, out, pending, word, count, value, prepared);'
        New = 'bit_overflow::emit_pending(storage, out + 1, pending, word, count, value, prepared);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-send-pending-used'
        File = 'zlib-rs\src\deflate\bit_send.rs'
        Old = 'bit_overflow::emit_pending(storage, out, pending, word, count, value, prepared);'
        New = 'bit_overflow::emit_pending(storage, out, pending, word, count, value, prepared); *pending = 0;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-send-pending-bit-order'
        File = 'zlib-rs\src\deflate\bit_send.rs'
        Old = @'
                    == bit_specs::buffered_bits(*old(word), *old(count))
                        + bit_specs::buffered_bits(value, len)
            && (forall|prefix: Seq<u8>|
'@
        New = @'
                    == bit_specs::buffered_bits(value, len)
                        + bit_specs::buffered_bits(*old(word), *old(count))
            && (forall|prefix: Seq<u8>|
'@
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-send-pending-capacity'
        File = 'zlib-rs\src\deflate\bit_send.rs'
        Old = 'out as int + *old(pending) as int + 8 <= old(storage).len(),'
        New = 'out as int + *old(pending) as int + 7 <= old(storage).len(),'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'equivalent-bit-send-total'
        File = 'zlib-rs\src\deflate\bit_send.rs'
        Old = 'let total = *count + len;'
        New = 'let total = len + *count;'
        Failure = $null
    },
    @{
        Name = 'equivalent-bit-send-boundary'
        File = 'zlib-rs\src\deflate\bit_send.rs'
        Old = 'if total < 64 {'
        New = 'if total <= 63 {'
        Failure = $null
    },
    @{
        Name = 'wrong-bit-send-total'
        File = 'zlib-rs\src\deflate\bit_send.rs'
        Old = 'let total = *count + len;'
        New = 'let total = *count;'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-bit-send-boundary'
        File = 'zlib-rs\src\deflate\bit_send.rs'
        Old = 'if total < 64 {'
        New = 'if total <= 64 {'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-bit-send-merge'
        File = 'zlib-rs\src\deflate\bit_send.rs'
        Old = 'bit_overflow::merge(word, *count, value);'
        New = 'let _ = value;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-bit-send-bytes'
        File = 'zlib-rs\src\deflate\bit_send.rs'
        Old = 'let bytes = bit_flush::word_bytes(*word);'
        New = 'let bytes = bit_flush::word_bytes(value);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-bit-send-returned-total'
        File = 'zlib-rs\src\deflate\bit_send.rs'
        Old = 'Some((bytes, total))'
        New = 'Some((bytes, 64))'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-block-cost-rounding'
        File = 'zlib-rs\src\deflate\block_cost.rs'
        Old = 'let total = bits + 3 + 7;'
        New = 'let total = bits + 10;'
        Failure = $null
    },
    @{
        Name = 'wrong-block-cost-rounding'
        File = 'zlib-rs\src\deflate\block_cost.rs'
        Old = 'let total = bits + 3 + 7;'
        New = 'let total = bits + 3 + 6;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-block-cost-choice'
        File = 'zlib-rs\src\deflate\block_cost.rs'
        Old = '    let result = if fixed <= optimal || force_fixed {'
        New = '    let result = if force_fixed || fixed <= optimal {'
        Failure = $null
    },
    @{
        Name = 'wrong-block-cost-choice'
        File = 'zlib-rs\src\deflate\block_cost.rs'
        Old = '    let result = if fixed <= optimal || force_fixed {'
        New = '    let result = if fixed <= optimal && force_fixed {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-block-cost-stored-overhead'
        File = 'zlib-rs\src\deflate\block_cost.rs'
        Old = 'stored as usize + 4 <= best && has_window'
        New = 'stored as usize + 3 <= best && has_window'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-block-cost-stored-window'
        File = 'zlib-rs\src\deflate\block_cost.rs'
        Old = 'stored as usize + 4 <= best && has_window'
        New = 'stored as usize + 4 <= best || has_window'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-block-cost-paired-rounding'
        File = 'zlib-rs\src\deflate\block_cost.rs'
        Old = 'let total = bits + 3 + 7;'
        New = 'let total = bits + 10;'
        Additional = @(@{
            File = 'specs\encoder_block_cost.rs'
            Old = '(bits + 3 + 7) / 8'
            New = '(bits + 10) / 8'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-block-cost-paired-rounding'
        File = 'zlib-rs\src\deflate\block_cost.rs'
        Old = 'let total = bits + 3 + 7;'
        New = 'let total = bits + 3 + 6;'
        Additional = @(@{
            File = 'specs\encoder_block_cost.rs'
            Old = '(bits + 3 + 7) / 8'
            New = '(bits + 3 + 6) / 8'
        })
        DiagnosticFile = 'proofs\encoder_block_cost.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-block-cost-record-budget'
        File = 'specs\encoder_block_cost.rs'
        Old = 'bits <= 31 * slots + 8'
        New = 'bits <= 32 * slots + 8'
        DiagnosticFile = 'proofs\encoder_block_cost.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-block-header-cast'
        File = 'zlib-rs\src\deflate\block_header.rs'
        Old = 'let kind = block_type as u64;'
        New = 'let kind = (block_type as u8) as u64;'
        Failure = $null
    },
    @{
        Name = 'wrong-block-header-final'
        File = 'zlib-rs\src\deflate\block_header.rs'
        Old = '    result'
        New = '    result ^ 1'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-block-header-type'
        File = 'zlib-rs\src\deflate\block_header.rs'
        Old = '    result'
        New = '    result ^ 2'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-block-header-reserved'
        File = 'zlib-rs\src\deflate\block_header.rs'
        Old = '    result'
        New = '    result | 6'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-block-header-unused'
        File = 'zlib-rs\src\deflate\block_header.rs'
        Old = '    result'
        New = '    result | 8'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-block-header-model-stored'
        File = 'specs\block_header.rs'
        Old = 'BlockType::StoredBlock => seq![last, false, false],'
        New = 'BlockType::StoredBlock => seq![last, true, false],'
        DiagnosticFile = 'proofs\block_header.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-block-header-paired-tag'
        File = 'zlib-rs\src\deflate\block_header.rs'
        Old = 'StaticTrees = 1,'
        New = 'StaticTrees = 0 + 1,'
        Additional = @(@{
            File = 'specs\block_header.rs'
            Old = 'BlockType::StaticTrees => seq![last, true, false],'
            New = 'BlockType::StaticTrees => seq![last, !false, false],'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-block-header-paired-reserved'
        File = 'zlib-rs\src\deflate\block_header.rs'
        Old = 'DynamicTrees = 2,'
        New = 'DynamicTrees = 3,'
        Additional = @(@{
            File = 'specs\block_header.rs'
            Old = 'BlockType::DynamicTrees => seq![last, false, true],'
            New = 'BlockType::DynamicTrees => seq![last, true, true],'
        })
        DiagnosticFile = 'proofs\block_header.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-bit-overflow-count'
        File = 'zlib-rs\src\deflate\bit_overflow.rs'
        Old = '*count = total - 64;'
        New = '*count = total - 32 - 32;'
        Failure = $null
    },
    @{
        Name = 'equivalent-bit-overflow-boundary'
        File = 'zlib-rs\src\deflate\bit_overflow.rs'
        Old = '*word = if *count == 64 {'
        New = '*word = if *count >= 64 {'
        Failure = $null
    },
    @{
        Name = 'wrong-bit-overflow-prefix'
        File = 'zlib-rs\src\deflate\bit_overflow.rs'
        Old = '*word |= value << count;'
        New = '*word = value << count;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-bit-overflow-direction'
        File = 'zlib-rs\src\deflate\bit_overflow.rs'
        Old = '*word |= value << count;'
        New = '*word |= value >> count;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-bit-overflow-full-selection'
        File = 'zlib-rs\src\deflate\bit_overflow.rs'
        Old = '*word = if *count == 64 {'
        New = '*word = if *count <= 64 {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-bit-overflow-residual-direction'
        File = 'zlib-rs\src\deflate\bit_overflow.rs'
        Old = '        value >> (64 - *count)'
        New = '        value << (64 - *count)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-bit-overflow-count'
        File = 'zlib-rs\src\deflate\bit_overflow.rs'
        Old = '*count = total - 64;'
        New = '*count = total - 63;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-bit-overflow-zero-boundary'
        File = 'zlib-rs\src\deflate\bit_overflow.rs'
        Old = '} else if *count == 0 {'
        New = '} else if *count == 65 {'
        Failure = 'possible bit shift underflow/overflow'
    },
    @{
        Name = 'equivalent-bit-append-count'
        File = 'zlib-rs\src\deflate\bit_append.rs'
        Old = '*count = total;'
        New = '*count += total - *count;'
        Failure = $null
    },
    @{
        Name = 'wrong-bit-append-count'
        File = 'zlib-rs\src\deflate\bit_append.rs'
        Old = '*count = total;'
        New = '*count = total + 1;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-bit-append-direction'
        File = 'zlib-rs\src\deflate\bit_append.rs'
        Old = '*word |= value << *count;'
        New = '*word |= value >> *count;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-bit-append-prefix'
        File = 'zlib-rs\src\deflate\bit_append.rs'
        Old = '*word |= value << *count;'
        New = '*word = value << *count;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-bit-append-field'
        File = 'zlib-rs\src\deflate\bit_append.rs'
        Old = '*word |= value << *count;'
        New = '*word |= (value & 0xff) << *count;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-bit-flush-count'
        File = 'zlib-rs\src\deflate\bit_flush.rs'
        Old = '(bytes, (count / 8) as usize)'
        New = '(bytes, (count as usize) / 8)'
        Failure = $null
    },
    @{
        Name = 'equivalent-bit-flush-used'
        File = 'zlib-rs\src\deflate\bit_flush.rs'
        Old = '_ => ((*count - 1) & 7) + 1,'
        New = '_ => 1 + ((*count - 1) & 7),'
        Failure = $null
    },
    @{
        Name = 'wrong-bit-flush-serialization'
        File = 'zlib-rs\src\deflate\bit_flush.rs'
        Old = 'let shift = (8 * index) as u32;'
        New = 'let shift = (7 * index) as u32;'
        Failure = 'invariant not satisfied at end of loop'
    },
    @{
        Name = 'wrong-bit-flush-count'
        File = 'zlib-rs\src\deflate\bit_flush.rs'
        Old = '(bytes, (count / 8) as usize)'
        New = '(bytes, (count % 8) as usize)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-bit-flush-rounding'
        File = 'zlib-rs\src\deflate\bit_flush.rs'
        Old = '(bytes, ((count + 7) / 8) as usize)'
        New = '(bytes, (count / 8) as usize)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-bit-flush-removed'
        File = 'zlib-rs\src\deflate\bit_flush.rs'
        Old = 'let removed = (*count / 8) * 8;'
        New = 'let removed = *count % 8;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-bit-flush-direction'
        File = 'zlib-rs\src\deflate\bit_flush.rs'
        Old = '*word >>= removed;'
        New = '*word <<= removed;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-bit-flush-aligned-count'
        File = 'zlib-rs\src\deflate\bit_flush.rs'
        Old = '*count = 0;'
        New = '*count = 1;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-bit-flush-empty-used'
        File = 'zlib-rs\src\deflate\bit_flush.rs'
        Old = '0 => 8,'
        New = '0 => 1,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-bit-flush-paired-stride'
        File = 'zlib-rs\src\deflate\bit_flush.rs'
        Old = 'let shift = (8 * index) as u32;'
        New = 'let shift = (index * 8) as u32;'
        Additional = @(@{
            File = 'specs\crc_word.rs'
            Old = 'Seq::new(width, |index: int| (value >> ((8 * index) as u32)) as u8)'
            New = 'Seq::new(width, |index: int| (value >> ((index * 8) as u32)) as u8)'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-bit-flush-paired-stride'
        File = 'zlib-rs\src\deflate\bit_flush.rs'
        Old = 'let shift = (8 * index) as u32;'
        New = 'let shift = (7 * index) as u32;'
        Additional = @(@{
            File = 'specs\crc_word.rs'
            Old = 'Seq::new(width, |index: int| (value >> ((8 * index) as u32)) as u8)'
            New = 'Seq::new(width, |index: int| (value >> ((7 * index) as u32)) as u8)'
        })
        DiagnosticFile = 'proofs\bit_flush.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-encoder-prime-empty'
        File = 'zlib-rs\src\deflate\prime_bits.rs'
        Old = 'if *count == 0 {'
        New = 'if *count < 1 {'
        Failure = $null
    },
    @{
        Name = 'equivalent-encoder-prime-count'
        File = 'zlib-rs\src\deflate\prime_bits.rs'
        Old = '*count += bits;'
        New = '*count = bits + *count;'
        Failure = $null
    },
    @{
        Name = 'wrong-encoder-prime-unmasked-empty'
        File = 'zlib-rs\src\deflate\prime_bits.rs'
        Old = '*word = masked;'
        New = '*word = value;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-prime-mask'
        File = 'zlib-rs\src\deflate\prime_bits.rs'
        Old = 'let masked = value & ((1u64 << bits) - 1);'
        New = 'let masked = value;'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-prime-direction'
        File = 'zlib-rs\src\deflate\prime_bits.rs'
        Old = '*word |= masked << *count;'
        New = '*word |= masked >> *count;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-prime-count'
        File = 'zlib-rs\src\deflate\prime_bits.rs'
        Old = '*count += bits;'
        New = '*count += 1;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-encoder-prime-prefix'
        File = 'zlib-rs\src\deflate\prime_bits.rs'
        Old = '*word |= masked << *count;'
        New = '*word = masked << *count;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-crc-braid-fragments-prefix'
        File = 'zlib-rs\src\crc32\braid_fragments.rs'
        Old = 'crc32_naive_inner(prefix, crc)'
        New = 'crc32_naive_inner(&prefix[..], crc)'
        Failure = $null
    },
    @{
        Name = 'equivalent-crc-braid-fragments-default'
        File = 'zlib-rs\src\crc32\braid_fragments.rs'
        Old = 'update::<{ braid_table::N }>'
        New = 'update::<5>'
        Failure = $null
    },
    @{
        Name = 'equivalent-crc-braid-fragments-paired-initial'
        File = 'zlib-rs\src\crc32\braid_fragments.rs'
        Old = 'let crc = !start;'
        New = 'let crc = !(start);'
        Additional = @(@{
            File = 'specs\crc32.rs'
            Old = '!raw_update(!start, bytes)'
            New = '!raw_update(!(start), bytes)'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-crc-braid-fragments-initial'
        File = 'zlib-rs\src\crc32\braid_fragments.rs'
        Old = 'let crc = !start;'
        New = 'let crc = start;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-crc-braid-fragments-prefix'
        File = 'zlib-rs\src\crc32\braid_fragments.rs'
        Old = 'let crc = crc32_naive_inner(prefix, crc);'
        New = 'let crc = crc;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-crc-braid-fragments-middle'
        File = 'zlib-rs\src\crc32\braid_fragments.rs'
        Old = 'braid_stream::update::<N>(words, crc, table)'
        New = 'braid_stream::update::<N>(words, 0, table)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-crc-braid-fragments-suffix'
        File = 'zlib-rs\src\crc32\braid_fragments.rs'
        Old = 'crc32_naive_inner(suffix, crc)'
        New = 'crc32_naive_inner(prefix, crc)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-crc-braid-fragments-final'
        File = 'zlib-rs\src\crc32\braid_fragments.rs'
        Old = '    !crc'
        New = '    crc'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-crc-braid-fragments-default-seed'
        File = 'zlib-rs\src\crc32\braid_fragments.rs'
        Old = 'update::<{ braid_table::N }>(start, prefix, words, suffix, braid_table::get())'
        New = 'update::<{ braid_table::N }>(0, prefix, words, suffix, braid_table::get())'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-crc-braid-fragments-paired-nonzero'
        File = 'zlib-rs\src\crc32\braid_fragments.rs'
        DiagnosticFile = 'proofs\crc_braid_fragments.rs'
        Old = 'let crc = !start;'
        New = 'let crc = if start == 0 { !start } else { start };'
        Additional = @(
            @{ File = 'specs\crc32.rs'; Old = '!raw_update(!start, bytes)'; New = '!raw_update(if start == 0 { !start } else { start }, bytes)' },
            @{ File = 'zlib-rs\src\crc32\braid_fragments.rs'; Old = 'raw_concat(!start, prefix@, middle)'; New = 'raw_concat(if start == 0 { !start } else { start }, prefix@, middle)' },
            @{ File = 'zlib-rs\src\crc32\braid_fragments.rs'; Old = 'raw_concat(!start, prefix@ + middle, suffix@)'; New = 'raw_concat(if start == 0 { !start } else { start }, prefix@ + middle, suffix@)' }
        )
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-crc-braid-stream-bound'
        File = 'zlib-rs\src\crc32\braid_stream.rs'
        Old = 'while words.len() - offset - N >= N {'
        New = 'while N <= words.len() - offset - N {'
        Failure = $null
    },
    @{
        Name = 'equivalent-crc-braid-stream-offset'
        File = 'zlib-rs\src\crc32\braid_stream.rs'
        Old = 'offset += N;'
        New = 'offset = N + offset;'
        Failure = $null
    },
    @{
        Name = 'wrong-crc-braid-stream-short'
        File = 'zlib-rs\src\crc32\braid_stream.rs'
        Old = 'return result;'
        New = 'return start;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-crc-braid-stream-initial'
        File = 'zlib-rs\src\crc32\braid_stream.rs'
        Old = 'crcs[0] = start;'
        New = 'crcs[0] = 0;'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-crc-braid-stream-block'
        File = 'zlib-rs\src\crc32\braid_stream.rs'
        Old = 'braid_block::update(&mut crcs, words, offset, table);'
        New = 'let _ = table;'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-crc-braid-stream-offset'
        File = 'zlib-rs\src\crc32\braid_stream.rs'
        Old = 'offset += N;'
        New = 'offset += 1;'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-crc-braid-stream-clear'
        File = 'zlib-rs\src\crc32\braid_stream.rs'
        Old = 'crcs[0] = 0;'
        New = 'crcs[0] = 1;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-crc-braid-stream-tail'
        File = 'zlib-rs\src\crc32\braid_stream.rs'
        Old = 'let tail = &words[offset..];'
        New = 'let tail = &words[..];'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-crc-braid-stream-no-progress'
        File = 'zlib-rs\src\crc32\braid_stream.rs'
        Old = 'while words.len() - offset - N >= N {'
        New = "while words.len() - offset - N >= N {`n        if words.len() - offset - N >= N { continue; }"
        Failure = 'decreases not satisfied'
    },
    @{
        Name = 'equivalent-crc-braid-block-source'
        File = 'zlib-rs\src\crc32\braid_block.rs'
        Old = 'words[start + lane]'
        New = 'words[lane + start]'
        Failure = $null
    },
    @{
        Name = 'equivalent-crc-braid-block-bound'
        File = 'zlib-rs\src\crc32\braid_block.rs'
        Old = 'while row < W {'
        New = 'while row != W {'
        Failure = $null
    },
    @{
        Name = 'equivalent-crc-braid-block-paired-shift'
        File = 'zlib-rs\src\crc32\braid_step.rs'
        Old = 'buffer[lane] = word >> 8;'
        New = 'buffer[lane] = word >> (4 + 4);'
        Additional = @(@{
            File = 'specs\crc_braid.rs'
            Old = 'value >> ((8 * consumed) as u32)'
            New = 'value >> (((4 + 4) * consumed) as u32)'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-crc-braid-block-source'
        File = 'zlib-rs\src\crc32\braid_block.rs'
        Old = 'words[start + lane]'
        New = 'words[lane]'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-crc-braid-block-seed'
        File = 'zlib-rs\src\crc32\braid_block.rs'
        Old = 'mix_word(word, crcs[lane], 0)'
        New = 'mix_word(word, 0, 0)'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-crc-braid-block-reset'
        File = 'zlib-rs\src\crc32\braid_block.rs'
        Old = 'crcs[lane] = 0;'
        New = 'crcs[lane] = 1;'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-crc-braid-block-row'
        File = 'zlib-rs\src\crc32\braid_block.rs'
        Old = 'braid_step::step(crcs, buffer, row, table);'
        New = 'braid_step::step(crcs, buffer, 0, table);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-crc-braid-block-no-progress'
        File = 'zlib-rs\src\crc32\braid_block.rs'
        Old = 'while row < W {'
        New = "while row < W {`n        if row < W { continue; }"
        Failure = 'decreases not satisfied'
    },
    @{
        Name = 'wrong-crc-braid-block-omit'
        File = 'zlib-rs\src\crc32\braid_block.rs'
        Old = 'accumulate(crcs, &mut buffer, table);'
        New = 'return;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-crc-braid-block-paired-seven'
        File = 'zlib-rs\src\crc32\braid_step.rs'
        DiagnosticFile = 'proofs\crc_braid_block.rs'
        Old = 'buffer[lane] = word >> 8;'
        New = 'buffer[lane] = word >> 7;'
        Additional = @(
            @{ File = 'zlib-rs\src\crc32\braid_step.rs'; Old = 'old(buffer)@[lane] >> 8'; New = 'old(buffer)@[lane] >> 7' },
            @{ File = 'zlib-rs\src\crc32\braid_step.rs'; Old = 'before_buffer[index] >> 8'; New = 'before_buffer[index] >> 7' },
            @{ File = 'specs\crc_braid.rs'; Old = 'value >> ((8 * consumed) as u32)'; New = 'value >> ((7 * consumed) as u32)' },
            @{ File = 'specs\crc_braid.rs'; Old = 'if consumed < 8'; New = 'if consumed < 10' }
        )
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-crc-braid-cache-width'
        File = 'zlib-rs\src\crc32\braid_table.rs'
        Old = 'build_crc32_table::<256, W, N>()'
        New = 'build_crc32_table::<256, W, 5>()'
        Failure = $null
    },
    @{
        Name = 'equivalent-crc-braid-cache-borrow'
        File = 'zlib-rs\src\crc32\braid_table.rs'
        Old = '&CRC32_BRAID_TABLE'
        New = '&(CRC32_BRAID_TABLE)'
        Failure = $null
    },
    @{
        Name = 'wrong-crc-braid-cache-width'
        File = 'zlib-rs\src\crc32\braid_table.rs'
        Old = 'build_crc32_table::<256, W, N>()'
        New = 'build_crc32_table::<256, W, 1>()'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-crc-braid-cache-initializer'
        File = 'zlib-rs\src\crc32\braid_table.rs'
        Old = 'build_crc32_table::<256, W, N>()'
        New = '[[0; 256]; W]'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-crc-braid-cache-getter'
        File = 'zlib-rs\src\crc32\braid_table.rs'
        Old = '&CRC32_BRAID_TABLE'
        New = '&[[0; 256]; W]'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-crc-braid-row-bound'
        File = 'zlib-rs\src\crc32\braid_step.rs'
        Old = 'while lane < N {'
        New = 'while lane != N {'
        Failure = $null
    },
    @{
        Name = 'equivalent-crc-braid-row-byte'
        File = 'zlib-rs\src\crc32\braid_step.rs'
        Old = 'crcs[lane] ^= table[row][word & 0xff];'
        New = 'crcs[lane] ^= table[row][usize::from(word as u8)];'
        Failure = $null
    },
    @{
        Name = 'wrong-crc-braid-row-selection'
        File = 'zlib-rs\src\crc32\braid_step.rs'
        Old = 'crcs[lane] ^= table[row][word & 0xff];'
        New = 'crcs[lane] ^= table[0][word & 0xff];'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-crc-braid-row-or'
        File = 'zlib-rs\src\crc32\braid_step.rs'
        Old = 'crcs[lane] ^= table[row][word & 0xff];'
        New = 'crcs[lane] |= table[row][word & 0xff];'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-crc-braid-row-shift'
        File = 'zlib-rs\src\crc32\braid_step.rs'
        Old = 'buffer[lane] = word >> 8;'
        New = 'buffer[lane] = word >> 7;'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-crc-braid-row-lane'
        File = 'zlib-rs\src\crc32\braid_step.rs'
        Old = 'let word = buffer[lane];'
        New = 'let word = buffer[0];'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-crc-braid-row-no-progress'
        File = 'zlib-rs\src\crc32\braid_step.rs'
        Old = 'while lane < N {'
        New = "while lane < N {`n        if lane < N { continue; }"
        Failure = 'decreases not satisfied'
    },
    @{
        Name = 'wrong-crc-braid-row-seed'
        File = 'zlib-rs\src\crc32\braid_step.rs'
        Old = 'crcs[lane] ^= table[row][word & 0xff];'
        New = 'crcs[lane] = table[row][word & 0xff];'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-crc-braid-row-column'
        File = 'zlib-rs\src\crc32\braid_step.rs'
        Old = 'crcs[lane] ^= table[row][word & 0xff];'
        New = 'crcs[lane] ^= table[row][0];'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'equivalent-crc-word-stream-bound'
        File = 'zlib-rs\src\crc32\word_stream.rs'
        Old = 'while index < words.len() {'
        New = 'while index != words.len() {'
        Failure = $null
    },
    @{
        Name = 'equivalent-crc-word-stream-paired-index'
        File = 'zlib-rs\src\crc32\word_stream.rs'
        Old = 'per_word_crcs[index]'
        New = 'per_word_crcs[index + 0]'
        Additional = @(
            @{ File = 'specs\crc_word_stream.rs'; Old = 'lanes[index]'; New = 'lanes[index + 0]' },
            @{ File = 'specs\crc_word_stream.rs'; Old = 'lanes[index as int]'; New = 'lanes[(index + 0) as int]' }
        )
        Failure = $null
    },
    @{
        Name = 'wrong-crc-word-stream-initial'
        File = 'zlib-rs\src\crc32\word_stream.rs'
        Old = 'let mut crc = start;'
        New = 'let mut crc = 0;'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-crc-word-stream-missing-lane'
        File = 'zlib-rs\src\crc32\word_stream.rs'
        Old = '            0'
        New = '            1'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-crc-word-stream-word'
        File = 'zlib-rs\src\crc32\word_stream.rs'
        Old = 'native_to_little(words[index])'
        New = 'native_to_little(words[0])'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-crc-word-stream-normalize'
        File = 'zlib-rs\src\crc32\word_stream.rs'
        Old = 'pub(super) fn native_to_little(word: usize) -> usize {'
        New = "pub(super) fn native_to_little(word: usize) -> usize {`n    let word = word ^ 1;"
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-crc-word-stream-no-progress'
        File = 'zlib-rs\src\crc32\word_stream.rs'
        Old = 'while index < words.len() {'
        New = "while index < words.len() {`n        if index < words.len() { continue; }"
        Failure = 'decreases not satisfied'
    },
    @{
        Name = 'wrong-crc-word-stream-model-weight'
        File = 'specs\crc_word_stream.rs'
        DiagnosticFile = 'proofs\crc_word_stream.rs'
        Old = '8 * width * ((count - index) as nat)'
        New = '8 * width * ((count - index - 1) as nat)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-crc-word-stream-paired-first-lane'
        File = 'zlib-rs\src\crc32\word_stream.rs'
        DiagnosticFile = 'proofs\crc_word_stream.rs'
        Old = 'per_word_crcs[index]'
        New = 'per_word_crcs[0]'
        Additional = @(
            @{ File = 'specs\crc_word_stream.rs'; Old = 'lanes[index]'; New = 'lanes[0]' },
            @{ File = 'specs\crc_word_stream.rs'; Old = 'lanes[index as int]'; New = 'lanes[0]' }
        )
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-crc-word-bytes-paired-shift'
        File = 'zlib-rs\src\crc32\word_bytes.rs'
        Old = 'let shift = (8 * index) as u32;'
        New = 'let shift = (index * 8) as u32;'
        Additional = @(@{
            File = 'specs\crc_word.rs'
            Old = 'Seq::new(width, |index: int| (value >> ((8 * index) as u32)) as u8)'
            New = 'Seq::new(width, |index: int| (value >> ((index * 8) as u32)) as u8)'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-crc-word-bytes-paired-order'
        File = 'zlib-rs\src\crc32\word_bytes.rs'
        DiagnosticFile = 'proofs\crc_word_bytes.rs'
        Old = 'let shift = (8 * index) as u32;'
        New = 'let shift = (8 * (W - 1 - index)) as u32;'
        Additional = @(@{
            File = 'specs\crc_word.rs'
            Old = 'Seq::new(width, |index: int| (value >> ((8 * index) as u32)) as u8)'
            New = 'Seq::new(width, |index: int| (value >> ((8 * (width - 1 - index)) as u32)) as u8)'
        })
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-crc-word-bytes-paired-upper'
        File = 'zlib-rs\src\crc32\word_bytes.rs'
        DiagnosticFile = 'proofs\crc_word_bytes.rs'
        Old = 'let wide = value as u64;'
        New = 'let wide = value as u32 as u64;'
        Additional = @(@{
            File = 'specs\crc_word.rs'
            Old = 'Seq::new(width, |index: int| (value >> ((8 * index) as u32)) as u8)'
            New = 'Seq::new(width, |index: int| ((value as u32 as u64) >> ((8 * index) as u32)) as u8)'
        })
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-crc-word-bytes-mask'
        File = 'zlib-rs\src\crc32\word_bytes.rs'
        Old = 'bytes[index] = (wide >> shift) as u8;'
        New = 'bytes[index] = (wide >> shift) as u8 & 0x7f;'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-crc-word-bytes-no-progress'
        File = 'zlib-rs\src\crc32\word_bytes.rs'
        Old = 'while index < W {'
        New = "while index < W {`n        if index < W { continue; }"
        Failure = 'decreases not satisfied'
    },
    @{
        Name = 'wrong-crc-word-bytes-update-lane'
        File = 'zlib-rs\src\crc32\word.rs'
        Old = 'let value = mix_word(word, crc, lane);'
        New = 'let value = mix_word(word, crc, 0);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-crc-word-bytes-update-word'
        File = 'zlib-rs\src\crc32\word.rs'
        Old = 'let value = mix_word(word, crc, lane);'
        New = 'let value = mix_word(0, crc, lane);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-crc-word-seed-commute'
        File = 'zlib-rs\src\crc32\word.rs'
        Old = 'let seed = crc ^ lane;'
        New = 'let seed = lane ^ crc;'
        Failure = $null
    },
    @{
        Name = 'equivalent-crc-word-seed-paired-bound'
        File = 'zlib-rs\src\crc32\word.rs'
        Old = 'let value = word ^ seed as usize;'
        New = 'let value = word ^ (seed as usize);'
        Additional = @(@{
            File = 'specs\crc_word.rs'
            Old = 'if 0 <= index < 4'
            New = 'if 0 <= index && index <= 3'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-crc-word-seed-lane'
        File = 'zlib-rs\src\crc32\word.rs'
        Old = 'let seed = crc ^ lane;'
        New = 'let seed = crc;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-crc-word-seed-crc'
        File = 'zlib-rs\src\crc32\word.rs'
        Old = 'let seed = crc ^ lane;'
        New = 'let seed = lane;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-crc-word-seed-or'
        File = 'zlib-rs\src\crc32\word.rs'
        Old = 'let value = word ^ seed as usize;'
        New = 'let value = word | seed as usize;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-crc-word-seed-truncate'
        File = 'zlib-rs\src\crc32\word.rs'
        Old = 'let value = word ^ seed as usize;'
        New = 'let value = word ^ (seed as u16) as usize;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-crc-word-seed-byte-order'
        File = 'specs\crc_word.rs'
        DiagnosticFile = 'proofs\crc_word_seed.rs'
        Old = 'Seq::new(width, |index: int| (value >> ((8 * index) as u32)) as u8)'
        New = 'Seq::new(width, |index: int| (value >> ((8 * (width - 1 - index)) as u32)) as u8)'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-crc-word-seed-fourth-byte'
        File = 'specs\crc_word.rs'
        DiagnosticFile = 'proofs\crc_word_seed.rs'
        Old = 'if 0 <= index < 4'
        New = 'if 0 <= index < 3'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-crc-word-seed-paired-low-byte'
        File = 'zlib-rs\src\crc32\word.rs'
        DiagnosticFile = 'proofs\crc_word_seed.rs'
        Old = 'let value = word ^ seed as usize;'
        New = 'let value = word ^ (seed >> 8) as usize;'
        Additional = @(@{
            File = 'specs\crc_word.rs'
            Old = 'seed >> ((8 * index) as u32)'
            New = '(seed >> 8) >> ((8 * index) as u32)'
        })
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-crc-word-index'
        File = 'zlib-rs\src\crc32\word.rs'
        Old = 'usize::from(bytes[index])'
        New = 'bytes[index] as usize'
        Failure = $null
    },
    @{
        Name = 'equivalent-crc-word-paired-xor'
        File = 'zlib-rs\src\crc32\word.rs'
        Old = 'crc ^= table[index][usize::from(bytes[index])];'
        New = 'crc = table[index][usize::from(bytes[index])] ^ crc;'
        Additional = @(@{
            File = 'specs\crc32.rs'
            Old = 'shift_bits(crc ^ byte as u32, 8)'
            New = 'shift_bits(crc ^ byte as u32, 4 + 4)'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-crc-word-seed'
        File = 'zlib-rs\src\crc32\word.rs'
        Old = 'let mut crc = 0u32;'
        New = 'let mut crc = 1u32;'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-crc-word-row'
        File = 'zlib-rs\src\crc32\word.rs'
        Old = 'crc ^= table[index][usize::from(bytes[index])];'
        New = 'crc ^= table[W - 1 - index][usize::from(bytes[index])];'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-crc-word-byte'
        File = 'zlib-rs\src\crc32\word.rs'
        Old = 'usize::from(bytes[index])'
        New = 'usize::from(bytes[index] & 0x7f)'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-crc-word-table'
        File = 'zlib-rs\src\crc32\word.rs'
        Old = 'build_crc32_table::<256, W, 1>()'
        New = 'build_crc32_table::<256, W, 2>()'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-crc-word-stop'
        File = 'zlib-rs\src\crc32\word.rs'
        Old = 'while index < W {'
        New = 'while index < W - 1 {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-crc-word-no-progress'
        File = 'zlib-rs\src\crc32\word.rs'
        Old = 'while index < W {'
        New = "while index < W {`n        if index < W { continue; }"
        Failure = 'decreases not satisfied'
    },
    @{
        Name = 'wrong-crc-word-paired-high-byte-or'
        File = 'zlib-rs\src\crc32\word.rs'
        DiagnosticFile = 'proofs\crc_word.rs'
        Old = 'crc ^= table[index][usize::from(bytes[index])];'
        New = 'crc = if bytes[index] >= 128 { crc | table[index][usize::from(bytes[index])] } else { crc ^ table[index][usize::from(bytes[index])] };'
        Additional = @(@{
            File = 'specs\crc32.rs'
            Old = 'shift_bits(crc ^ byte as u32, 8)'
            New = 'shift_bits(if byte >= 128 { crc | byte as u32 } else { crc ^ byte as u32 }, 8)'
        })
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-crc-cache-index'
        File = 'zlib-rs\src\crc32\combine.rs'
        Old = 'X2N_TABLE[k as usize & 31]'
        New = 'X2N_TABLE[(k & 31) as usize]'
        Failure = $null
    },
    @{
        Name = 'equivalent-crc-cache-identity'
        File = 'zlib-rs\src\crc32\combine.rs'
        Old = 'let mut p: u32 = 1 << 31;'
        New = 'let mut p: u32 = 0x8000_0000;'
        Failure = $null
    },
    @{
        Name = 'wrong-crc-cache-seed'
        File = 'zlib-rs\src\crc32\combine.rs'
        DiagnosticFile = 'proofs\crc_generator.rs'
        Old = '0x40000000, 0x20000000,'
        New = '0x40000001, 0x20000000,'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-crc-cache-square'
        File = 'zlib-rs\src\crc32\combine.rs'
        DiagnosticFile = 'proofs\crc_generator.rs'
        Old = '0x83852d0f, 0x30362f1a,'
        New = '0x83852d0e, 0x30362f1a,'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-crc-cache-lookup'
        File = 'zlib-rs\src\crc32\combine.rs'
        Old = 'X2N_TABLE[k as usize & 31]'
        New = 'X2N_TABLE[k as usize & 15]'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-crc-cache-byte-index'
        File = 'zlib-rs\src\crc32\combine.rs'
        Old = 'x2nmodp(len2, 3)'
        New = 'x2nmodp(len2, 2)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-crc-cache-length-shift'
        File = 'zlib-rs\src\crc32\combine.rs'
        Old = 'n >>= 1;'
        New = 'n >>= 0;'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-crc-cache-no-progress'
        File = 'zlib-rs\src\crc32\combine.rs'
        Old = 'while n > 0 {'
        New = "while n > 0 {`n        if n > 0 { continue; }"
        Failure = 'decreases not satisfied'
    },
    @{
        Name = 'wrong-crc-cache-selected-bit'
        File = 'zlib-rs\src\crc32\combine.rs'
        Old = 'if (n & 1) != 0 {'
        New = 'if (n & 1) == 0 {'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-crc-cache-combined-second'
        File = 'zlib-rs\src\crc32\combine.rs'
        Old = 'let result = crc32_combine_op(crc1, crc2, op);'
        New = 'let result = crc32_combine_op(crc1, 0, op);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-crc-cache-concat-seed'
        File = 'proofs\crc_generator.rs'
        Old = '^ model::checksum_update(0, second),'
        New = '^ model::checksum_update(start, second),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-crc-generator-shift-bound'
        File = 'specs\crc32.rs'
        Old = 'if count == 0 { value }'
        New = 'if count <= 0 { value }'
        Failure = $null
    },
    @{
        Name = 'equivalent-crc-generator-product-bound'
        File = 'specs\crc32.rs'
        Old = 'if index >= 32 { 0 }'
        New = 'if 32 <= index { 0 }'
        Failure = $null
    },
    @{
        Name = 'wrong-crc-generator-zero-seed'
        File = 'specs\crc32.rs'
        DiagnosticFile = 'proofs\crc32.rs'
        Old = 'if count == 0 { value }'
        New = 'if count == 0 { if value == 0 { 1 } else { value } }'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-crc-generator-product-sum'
        File = 'specs\crc32.rs'
        DiagnosticFile = 'proofs\crc32.rs'
        Old = '^ product_terms(a, b, index + 1)'
        New = '| product_terms(a, b, index + 1)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-crc-generator-product-coefficient'
        File = 'specs\crc32.rs'
        DiagnosticFile = 'proofs\crc32.rs'
        Old = 'if a & coefficient_mask(index) != 0'
        New = 'if a & coefficient_mask(index) == 0'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-crc-generator-high-shift'
        File = 'specs\crc32.rs'
        DiagnosticFile = 'proofs\crc32.rs'
        Old = 'if count == 0 { value } else { times_x(shift_bits(value, (count - 1) as nat)) }'
        New = 'if count == 0 { value } else if count == 33 { value } else { times_x(shift_bits(value, (count - 1) as nat)) }'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-crc-generator-paired-product-bound'
        File = 'zlib-rs\src\crc32\combine.rs'
        Old = 'while m != 0 {'
        New = 'while m > 0 {'
        Additional = @(@{
            File = 'specs\crc32.rs'
            Old = 'if index >= 32 { 0 }'
            New = 'if 32 <= index { 0 }'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-crc-generator-paired-product-sum'
        File = 'zlib-rs\src\crc32\combine.rs'
        DiagnosticFile = 'proofs\crc32.rs'
        Old = 'p ^= b;'
        New = 'p |= b;'
        Additional = @(@{
            File = 'specs\crc32.rs'
            Old = '^ product_terms(a, b, index + 1)'
            New = '| product_terms(a, b, index + 1)'
        })
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-window-entry-initial'
        File = 'zlib-rs\src\inflate\window_metadata.rs'
        Old = '    (0, 0)'
        New = '    (0usize, 0usize)'
        Failure = $null
    },
    @{
        Name = 'equivalent-window-entry-clear'
        File = 'zlib-rs\src\inflate\window_metadata.rs'
        Old = "*have = empty_have;`n    *next = empty_next;"
        New = "*next = empty_next;`n    *have = empty_have;"
        Failure = $null
    },
    @{
        Name = 'wrong-window-entry-initial-have'
        File = 'zlib-rs\src\inflate\window_metadata.rs'
        Old = '    (0, 0)'
        New = '    (1, 0)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-window-entry-initial-next'
        File = 'zlib-rs\src\inflate\window_metadata.rs'
        Old = '    (0, 0)'
        New = '    (0, 1)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-window-entry-clear-have'
        File = 'zlib-rs\src\inflate\window_metadata.rs'
        Old = '*have = empty_have;'
        New = 'if *have == 0 { *have = empty_have; }'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-window-entry-clear-next'
        File = 'zlib-rs\src\inflate\window_metadata.rs'
        Old = '*next = empty_next;'
        New = 'if *next == 0 { *next = empty_next; }'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-window-entry-empty-history'
        File = 'specs\payload_match.rs'
        DiagnosticFile = 'proofs\window_metadata.rs'
        Old = 'Seq::new(have as nat, |i: int| bytes['
        New = 'Seq::new(have as nat + 1, |i: int| bytes['
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-match-fill-index'
        File = 'zlib-rs\src\inflate\match_fill.rs'
        Old = 'index += 1;'
        New = 'index = 1 + index;'
        Failure = $null
    },
    @{
        Name = 'equivalent-match-fill-counter'
        File = 'zlib-rs\src\inflate\match_fill.rs'
        Old = '*filled += length;'
        New = '*filled = current + length;'
        Failure = $null
    },
    @{
        Name = 'wrong-match-fill-cell'
        File = 'zlib-rs\src\inflate\match_fill.rs'
        Old = 'buffer[index] = element;'
        New = 'buffer[index] = MaybeUninit::new(0);'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-match-fill-missing-last'
        File = 'zlib-rs\src\inflate\match_fill.rs'
        Old = 'while index < buffer.len() {'
        New = 'while index < buffer.len().saturating_sub(1) {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-match-fill-no-progress'
        File = 'zlib-rs\src\inflate\match_fill.rs'
        Old = 'while index < buffer.len() {'
        New = "while index < buffer.len() {`n        if index < buffer.len() { continue; }"
        Failure = 'decreases not satisfied at continue'
    },
    @{
        Name = 'wrong-match-fill-source'
        File = 'zlib-rs\src\inflate\match_fill.rs'
        Old = 'let element = buffer[current - 1];'
        New = 'let element = buffer[0];'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-match-fill-short-count'
        File = 'zlib-rs\src\inflate\match_fill.rs'
        Old = '*filled += length;'
        New = '*filled += length.saturating_sub(1);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-match-fill-tail'
        File = 'zlib-rs\src\inflate\match_fill.rs'
        Old = 'fill_region(&mut buffer[current..][..length], element);'
        New = "fill_region(&mut buffer[current..][..length], element);`n    if *filled < buffer.len() { buffer[*filled] = element; }"
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-match-fill-missing-region'
        File = 'zlib-rs\src\inflate\match_fill.rs'
        Old = 'fill_region(&mut buffer[current..][..length], element);'
        New = 'if length == 0 { fill_region(&mut buffer[current..][..length], element); }'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-match-progress-subtract'
        File = 'zlib-rs\src\inflate\match_progress.rs'
        Old = '*length -= copied;'
        New = '*length = *length - copied;'
        Failure = $null
    },
    @{
        Name = 'equivalent-match-progress-complete'
        File = 'zlib-rs\src\inflate\match_progress.rs'
        Old = 'if *length == 0 {'
        New = 'if *length < 1 {'
        Failure = $null
    },
    @{
        Name = 'wrong-match-progress-short-count'
        File = 'zlib-rs\src\inflate\match_progress.rs'
        Old = '*length -= copied;'
        New = '*length -= copied.saturating_sub(1);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-match-progress-reset'
        File = 'zlib-rs\src\inflate\match_progress.rs'
        Old = '*length -= copied;'
        New = '*length = copied;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-match-progress-completed-mode'
        File = 'zlib-rs\src\inflate\match_progress.rs'
        Old = '        Mode::Len'
        New = '        Mode::Match'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-match-progress-pending-mode'
        File = 'zlib-rs\src\inflate\match_progress.rs'
        Old = '        Mode::Match'
        New = '        Mode::Len'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-match-append-extent'
        File = 'zlib-rs\src\inflate\match_append.rs'
        Old = 'core::cmp::min(current + length + slack, capacity)'
        New = 'core::cmp::min(capacity, slack + length + current)'
        Failure = $null
    },
    @{
        Name = 'equivalent-match-append-counter'
        File = 'zlib-rs\src\inflate\match_append.rs'
        Old = '*filled += length;'
        New = '*filled = current + length;'
        Failure = $null
    },
    @{
        Name = 'wrong-match-append-short-extent'
        File = 'zlib-rs\src\inflate\match_append.rs'
        Old = 'core::cmp::min(current + length + slack, capacity)'
        New = 'core::cmp::min(current + slack, capacity)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-match-append-unbounded-extent'
        File = 'zlib-rs\src\inflate\match_append.rs'
        Old = 'core::cmp::min(current + length + slack, capacity)'
        New = 'current + length + slack'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-match-append-short-count'
        File = 'zlib-rs\src\inflate\match_append.rs'
        Old = '*filled += length;'
        New = '*filled += length.saturating_sub(1);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-match-append-reset-count'
        File = 'zlib-rs\src\inflate\match_append.rs'
        Old = '*filled += length;'
        New = '*filled = length;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-match-append-missing-copy'
        File = 'zlib-rs\src\inflate\match_append.rs'
        Old = 'super::match_copy::copy_forward(buffer, current, distance, length);'
        New = 'if length == 0 { super::match_copy::copy_forward(buffer, current, distance, length); }'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-match-append-distance'
        File = 'zlib-rs\src\inflate\match_append.rs'
        Old = 'super::match_copy::copy_forward(buffer, current, distance, length);'
        New = 'super::match_copy::copy_forward(buffer, current, 1, length);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-window-append-tail'
        File = 'zlib-rs\src\inflate\window_append.rs'
        Old = 'let pos = input.len() - size;'
        New = 'let pos = input.len().saturating_sub(size);'
        Failure = $null
    },
    @{
        Name = 'equivalent-window-append-wrap'
        File = 'zlib-rs\src\inflate\window_append.rs'
        Old = 'if !start_part.is_empty() {'
        New = 'if start_part.len() > 0 {'
        Failure = $null
    },
    @{
        Name = 'wrong-window-append-missing-wrap'
        File = 'zlib-rs\src\inflate\window_append.rs'
        Old = 'super::window_copy::copy_bytes(buffer, 0, start_part);'
        New = 'if start_part.is_empty() { super::window_copy::copy_bytes(buffer, 0, start_part); }'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-window-append-missing-replacement'
        File = 'zlib-rs\src\inflate\window_append.rs'
        Old = 'super::window_copy::copy_bytes(buffer, 0, window_slice);'
        New = 'if window_slice.is_empty() { super::window_copy::copy_bytes(buffer, 0, window_slice); }'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-window-append-replacement-count'
        File = 'zlib-rs\src\inflate\window_append.rs'
        Old = 'super::window_metadata::replace(have, next, size);'
        New = 'super::window_metadata::replace(have, next, 0);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-window-append-cursor'
        File = 'zlib-rs\src\inflate\window_append.rs'
        Old = 'super::window_metadata::finish(have, next, size, first, start_part.len());'
        New = "super::window_metadata::finish(have, next, size, first, start_part.len());`n        *next = 0;"
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'equivalent-output-append-counter'
        File = 'zlib-rs\src\inflate\output_append.rs'
        Old = '*filled += source.len();'
        New = '*filled = current + source.len();'
        Failure = $null
    },
    @{
        Name = 'equivalent-output-append-source'
        File = 'zlib-rs\src\inflate\output_append.rs'
        Old = 'super::output_copy::copy_slice(buffer, current, source);'
        New = 'super::output_copy::copy_slice(buffer, current, &source[..]);'
        Failure = $null
    },
    @{
        Name = 'wrong-output-append-short-count'
        File = 'zlib-rs\src\inflate\output_append.rs'
        Old = '*filled += source.len();'
        New = '*filled += source.len().saturating_sub(1);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-output-append-reset-count'
        File = 'zlib-rs\src\inflate\output_append.rs'
        Old = '*filled += source.len();'
        New = '*filled = source.len();'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-output-append-missing-copy'
        File = 'zlib-rs\src\inflate\output_append.rs'
        Old = 'super::output_copy::copy_slice(buffer, current, source);'
        New = 'if source.is_empty() { super::output_copy::copy_slice(buffer, current, source); }'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-output-append-destination'
        File = 'zlib-rs\src\inflate\output_append.rs'
        Old = 'super::output_copy::copy_slice(buffer, current, source);'
        New = 'super::output_copy::copy_slice(buffer, 0, source);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-window-copy-source'
        File = 'zlib-rs\src\inflate\window_copy.rs'
        Old = 'buffer[start..][..source.len()].copy_from_slice(source);'
        New = 'buffer[start..][..source.len()].copy_from_slice(&source[..]);'
        Failure = $null
    },
    @{
        Name = 'equivalent-window-copy-model'
        File = 'specs\window_copy.rs'
        Old = 'before.take(start as int) + source + before.skip((start + source.len()) as int)'
        New = 'before.take(start as int) + (source + before.skip((start + source.len()) as int))'
        Failure = $null
    },
    @{
        Name = 'wrong-window-copy-source'
        File = 'zlib-rs\src\inflate\window_copy.rs'
        Old = 'buffer[start..][..source.len()].copy_from_slice(source);'
        New = "buffer[start..][..source.len()].copy_from_slice(source);`n    if source.len() > 1 { buffer[start] = source[1]; }"
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-window-copy-destination'
        File = 'zlib-rs\src\inflate\window_copy.rs'
        Old = 'buffer[start..][..source.len()].copy_from_slice(source);'
        New = 'buffer[start.saturating_sub(1)..][..source.len()].copy_from_slice(source);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-window-copy-count'
        File = 'zlib-rs\src\inflate\window_copy.rs'
        Old = 'buffer[start..][..source.len()].copy_from_slice(source);'
        New = "let count = source.len().saturating_sub(1);`n    buffer[start..][..count].copy_from_slice(&source[..count]);"
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-window-copy-prefix'
        File = 'zlib-rs\src\inflate\window_copy.rs'
        Old = 'buffer[start..][..source.len()].copy_from_slice(source);'
        New = "buffer[start..][..source.len()].copy_from_slice(source);`n    if start > 0 { buffer[start - 1] = 0; }"
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-window-copy-tail'
        File = 'zlib-rs\src\inflate\window_copy.rs'
        Old = 'buffer[start..][..source.len()].copy_from_slice(source);'
        New = "buffer[start..][..source.len()].copy_from_slice(source);`n    if start + source.len() < buffer.len() { buffer[start + source.len()] = 0; }"
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-window-copy-paired-source'
        File = 'zlib-rs\src\inflate\window_copy.rs'
        Old = 'buffer[start..][..source.len()].copy_from_slice(source);'
        New = 'buffer[start..][..source.len()].copy_from_slice(&source[..]);'
        Additional = @(@{
            File = 'specs\window_copy.rs'
            Old = 'before.take(start as int) + source + before.skip((start + source.len()) as int)'
            New = 'before.take(start as int) + (source + before.skip((start + source.len()) as int))'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-window-copy-paired-source'
        File = 'zlib-rs\src\inflate\window_copy.rs'
        DiagnosticFile = 'proofs\window_copy.rs'
        Old = 'buffer[start..][..source.len()].copy_from_slice(source);'
        New = "buffer[start..][..source.len()].copy_from_slice(source);`n    if source.len() > 1 { buffer[start] = source[1]; }"
        Additional = @(@{
            File = 'specs\window_copy.rs'
            Old = 'before.take(start as int) + source + before.skip((start + source.len()) as int)'
            New = 'before.take(start as int) + (if source.len() > 1 { source.update(0, source[1]) } else { source }) + before.skip((start + source.len()) as int)'
        })
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-window-copy-paired-tail'
        File = 'zlib-rs\src\inflate\window_copy.rs'
        DiagnosticFile = 'proofs\window_copy.rs'
        Old = 'buffer[start..][..source.len()].copy_from_slice(source);'
        New = "buffer[start..][..source.len()].copy_from_slice(source);`n    if start + source.len() < buffer.len() { buffer[start + source.len()] = 0; }"
        Additional = @(@{
            File = 'specs\window_copy.rs'
            Old = 'before.skip((start + source.len()) as int)'
            New = 'after.skip((start + source.len()) as int)'
        })
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-window-metadata-split'
        File = 'zlib-rs\src\inflate\window_metadata.rs'
        Old = 'core::cmp::min(size - next, length)'
        New = 'core::cmp::min(length, size - next)'
        Failure = $null
    },
    @{
        Name = 'equivalent-window-metadata-branch'
        File = 'zlib-rs\src\inflate\window_metadata.rs'
        Old = 'if second != 0 {'
        New = 'if second > 0 {'
        Failure = $null
    },
    @{
        Name = 'wrong-window-metadata-split'
        File = 'zlib-rs\src\inflate\window_metadata.rs'
        Old = 'core::cmp::min(size - next, length)'
        New = 'core::cmp::max(size - next, length)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-window-metadata-full-cursor'
        File = 'zlib-rs\src\inflate\window_metadata.rs'
        Old = "*next = 0;`n    *have = size;"
        New = "*next = size;`n    *have = size;"
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-window-metadata-full-count'
        File = 'zlib-rs\src\inflate\window_metadata.rs'
        Old = "*next = 0;`n    *have = size;"
        New = "*next = 0;`n    *have = 0;"
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-window-metadata-wrapped-cursor'
        File = 'zlib-rs\src\inflate\window_metadata.rs'
        Old = '*next = second;'
        New = '*next = 0;'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-window-metadata-end-boundary'
        File = 'zlib-rs\src\inflate\window_metadata.rs'
        Old = 'if *next == size {'
        New = 'if *next != size {'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-window-metadata-count'
        File = 'zlib-rs\src\inflate\window_metadata.rs'
        Old = '*have += first;'
        New = '*have += second;'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'equivalent-window-metadata-paired-split'
        File = 'zlib-rs\src\inflate\window_metadata.rs'
        Old = 'core::cmp::min(size - next, length)'
        New = 'core::cmp::min(length, size - next)'
        Additional = @(@{
            File = 'specs\window_metadata.rs'
            Old = 'planner::smaller((size - next) as nat, length as nat)'
            New = 'planner::smaller(length as nat, (size - next) as nat)'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-window-metadata-paired-cursor'
        File = 'zlib-rs\src\inflate\window_metadata.rs'
        DiagnosticFile = 'proofs\window_metadata.rs'
        Old = '*next = second;'
        New = '*next = 0;'
        Additional = @(@{
            File = 'specs\window_metadata.rs'
            Old = '(old_next as int + length) % (size as int)'
            New = 'if old_next as int + length > size { 0 } else { (old_next as int + length) % (size as int) }'
        })
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-window-metadata-paired-count'
        File = 'zlib-rs\src\inflate\window_metadata.rs'
        DiagnosticFile = 'proofs\window_metadata.rs'
        Old = '*have += first;'
        New = '*have = if *have + first == size { size } else { *have };'
        Additional = @(@{
            File = 'specs\window_metadata.rs'
            Old = 'planner::smaller(size as nat, old_have as nat + length)'
            New = 'if old_have as nat + length < size { old_have as nat } else { size as nat }'
        })
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-output-copy-source'
        File = 'zlib-rs\src\inflate\output_copy.rs'
        Old = 'buffer[current..][..source.len()].copy_from_slice(source);'
        New = 'buffer[current..][..source.len()].copy_from_slice(&source[..]);'
        Failure = $null
    },
    @{
        Name = 'equivalent-output-copy-model'
        File = 'specs\output_copy.rs'
        Old = 'before.take(current as int) + source + before.skip((current + source.len()) as int)'
        New = 'before.take(current as int) + (source + before.skip((current + source.len()) as int))'
        Failure = $null
    },
    @{
        Name = 'wrong-output-copy-source'
        File = 'zlib-rs\src\inflate\output_copy.rs'
        Old = 'buffer[current..][..source.len()].copy_from_slice(source);'
        New = "buffer[current..][..source.len()].copy_from_slice(source);`n    if source.len() > 1 { buffer[current + 1] = source[0]; }"
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-output-copy-destination'
        File = 'zlib-rs\src\inflate\output_copy.rs'
        Old = 'buffer[current..][..source.len()].copy_from_slice(source);'
        New = 'buffer[current.saturating_sub(1)..][..source.len()].copy_from_slice(source);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-output-copy-prefix'
        File = 'zlib-rs\src\inflate\output_copy.rs'
        Old = 'buffer[current..][..source.len()].copy_from_slice(source);'
        New = "buffer[current..][..source.len()].copy_from_slice(source);`n    if current > 0 { buffer[current - 1] = MaybeUninit::new(0); }"
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-output-copy-tail'
        File = 'zlib-rs\src\inflate\output_copy.rs'
        Old = 'buffer[current..][..source.len()].copy_from_slice(source);'
        New = "buffer[current..][..source.len()].copy_from_slice(source);`n    if current + source.len() < buffer.len() { buffer[current + source.len()] = MaybeUninit::new(0); }"
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-output-copy-paired-source'
        File = 'zlib-rs\src\inflate\output_copy.rs'
        Old = 'buffer[current..][..source.len()].copy_from_slice(source);'
        New = 'buffer[current..][..source.len()].copy_from_slice(&source[..]);'
        Additional = @(@{
            File = 'specs\output_copy.rs'
            Old = 'before.take(current as int) + source + before.skip((current + source.len()) as int)'
            New = 'before.take(current as int) + (source + before.skip((current + source.len()) as int))'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-output-copy-paired-source'
        File = 'zlib-rs\src\inflate\output_copy.rs'
        DiagnosticFile = 'proofs\output_copy.rs'
        Old = 'buffer[current..][..source.len()].copy_from_slice(source);'
        New = "buffer[current..][..source.len()].copy_from_slice(source);`n    if source.len() > 1 { buffer[current + 1] = source[0]; }"
        Additional = @(@{
            File = 'specs\output_copy.rs'
            Old = 'before.take(current as int) + source + before.skip((current + source.len()) as int)'
            New = 'before.take(current as int) + (if source.len() > 1 { source.update(1, source[0]) } else { source }) + before.skip((current + source.len()) as int)'
        })
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-output-copy-paired-tail'
        File = 'zlib-rs\src\inflate\output_copy.rs'
        DiagnosticFile = 'proofs\output_copy.rs'
        Old = 'buffer[current..][..source.len()].copy_from_slice(source);'
        New = "buffer[current..][..source.len()].copy_from_slice(source);`n    if current + source.len() < buffer.len() { buffer[current + source.len()] = MaybeUninit::new(0); }"
        Additional = @(@{
            File = 'specs\output_copy.rs'
            Old = 'before.skip((current + source.len()) as int)'
            New = 'after.skip((current + source.len()) as int)'
        })
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-match-nonoverlap-source'
        File = 'zlib-rs\src\inflate\match_nonoverlap.rs'
        Old = 'buffer.copy_within(start..start + length, current);'
        New = 'buffer.copy_within(start..length + start, current);'
        Failure = $null
    },
    @{
        Name = 'equivalent-match-nonoverlap-destination'
        File = 'zlib-rs\src\inflate\match_nonoverlap.rs'
        Old = 'buffer.copy_within(start..start + length, current);'
        New = 'buffer.copy_within(start..start + length, start + (current - start));'
        Failure = $null
    },
    @{
        Name = 'wrong-match-nonoverlap-source'
        File = 'zlib-rs\src\inflate\match_nonoverlap.rs'
        Old = 'buffer.copy_within(start..start + length, current);'
        New = 'buffer.copy_within(start + 1..start + length + 1, current);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-match-nonoverlap-destination'
        File = 'zlib-rs\src\inflate\match_nonoverlap.rs'
        Old = 'buffer.copy_within(start..start + length, current);'
        New = 'buffer.copy_within(start..start + length, current - 1);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-match-nonoverlap-count'
        File = 'zlib-rs\src\inflate\match_nonoverlap.rs'
        Old = 'buffer.copy_within(start..start + length, current);'
        New = 'buffer.copy_within(start..start + length.saturating_sub(1), current);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-match-nonoverlap-tail'
        File = 'zlib-rs\src\inflate\match_nonoverlap.rs'
        Old = 'buffer.copy_within(start..start + length, current);'
        New = "buffer.copy_within(start..start + length, current);`n    if current + length < buffer.len() { buffer[current + length] = buffer[start]; }"
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'equivalent-match-nonoverlap-paired-source'
        File = 'zlib-rs\src\inflate\match_nonoverlap.rs'
        Old = 'buffer.copy_within(start..start + length, current);'
        New = 'buffer.copy_within(start..length + start, current);'
        Additional = @(@{
            File = 'specs\match_copy.rs'
            Old = 'before[current - distance + (i - current) % (distance as int)]'
            New = 'before[(i - current) % (distance as int) + current - distance]'
        })
        Failure = $null
    },
    @{
        Name = 'equivalent-match-copy-source'
        File = 'zlib-rs\src\inflate\match_copy.rs'
        Old = 'buffer[current - distance + index]'
        New = 'buffer[current + index - distance]'
        Failure = $null
    },
    @{
        Name = 'equivalent-match-copy-model'
        File = 'specs\match_copy.rs'
        Old = 'before[current - distance + (i - current) % (distance as int)]'
        New = 'before[(i - current) % (distance as int) + current - distance]'
        Failure = $null
    },
    @{
        Name = 'wrong-match-copy-constant-source'
        File = 'zlib-rs\src\inflate\match_copy.rs'
        Old = 'buffer[current - distance + index]'
        New = 'buffer[current - distance]'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-match-copy-destination'
        File = 'zlib-rs\src\inflate\match_copy.rs'
        Old = 'buffer[current + index] = buffer[current - distance + index];'
        New = 'buffer[index] = buffer[current - distance + index];'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-match-copy-missing-last'
        File = 'zlib-rs\src\inflate\match_copy.rs'
        Old = 'while index < length {'
        New = 'while index + 1 < length {'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-match-copy-no-progress'
        File = 'zlib-rs\src\inflate\match_copy.rs'
        Old = 'while index < length {'
        New = "while index < length {`n        if index < length { continue; }"
        Failure = 'decreases not satisfied'
    },
    @{
        Name = 'wrong-match-copy-tail'
        File = 'zlib-rs\src\inflate\match_copy.rs'
        Old = 'buffer[current + index] = buffer[current - distance + index];'
        New = "buffer[current + index] = buffer[current - distance + index];`n        if current + length < buffer.len() { buffer[current + length] = buffer[current - 1]; }"
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'equivalent-match-copy-paired-source'
        File = 'zlib-rs\src\inflate\match_copy.rs'
        Old = 'buffer[current - distance + index]'
        New = 'buffer[current + index - distance]'
        Additional = @(
            @{
                File = 'specs\match_copy.rs'
                Old = 'before[current - distance + (i - current) % (distance as int)]'
                New = 'before[(i - current) % (distance as int) + current - distance]'
            },
            @{
                File = 'specs\match_copy.rs'
                Old = 'history[history.len() - distance + i % (distance as int)]'
                New = 'history[i % (distance as int) + history.len() - distance]'
            }
        )
        Failure = $null
    },
    @{
        Name = 'wrong-match-copy-paired-constant'
        File = 'zlib-rs\src\inflate\match_copy.rs'
        DiagnosticFile = 'proofs\match_copy.rs'
        Old = 'buffer[current - distance + index]'
        New = 'buffer[current - distance]'
        Additional = @(
            @{
                File = 'specs\match_copy.rs'
                Old = 'before[current - distance + (i - current) % (distance as int)]'
                New = 'before[current - distance]'
            },
            @{
                File = 'specs\match_copy.rs'
                Old = 'history[history.len() - distance + i % (distance as int)]'
                New = 'history[history.len() - distance]'
            }
        )
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-match-copy-paired-tail'
        File = 'zlib-rs\src\inflate\match_copy.rs'
        DiagnosticFile = 'proofs\match_copy.rs'
        Old = 'buffer[current + index] = buffer[current - distance + index];'
        New = "buffer[current + index] = buffer[current - distance + index];`n        if current + length < buffer.len() { buffer[current + length] = buffer[current - 1]; }"
        Additional = @(@{
            File = 'specs\match_copy.rs'
            Old = '0 <= i < after.len()'
            New = '0 <= i < current + length'
        })
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-literal-output-byte'
        File = 'zlib-rs\src\inflate\literal_output.rs'
        Old = 'buffer[*filled] = MaybeUninit::new(byte);'
        New = 'buffer[*filled] = MaybeUninit::new(byte.wrapping_add(0));'
        Failure = $null
    },
    @{
        Name = 'equivalent-literal-output-model'
        File = 'specs\literal_output.rs'
        Old = 'after[filled as int].as_option() == Some(byte)'
        New = 'after[filled as int].as_option() == Some(((byte as int + 0) % 256) as u8)'
        Failure = $null
    },
    @{
        Name = 'wrong-literal-output-byte'
        File = 'zlib-rs\src\inflate\literal_output.rs'
        Old = 'buffer[*filled] = MaybeUninit::new(byte);'
        New = 'buffer[*filled] = MaybeUninit::new(byte.wrapping_add(1));'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-literal-output-counter'
        File = 'zlib-rs\src\inflate\literal_output.rs'
        Old = '*filled += 1;'
        New = '*filled += 0;'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-literal-output-prefix'
        File = 'zlib-rs\src\inflate\literal_output.rs'
        Old = 'buffer[*filled] = MaybeUninit::new(byte);'
        New = 'buffer[if *filled == 0 { 0 } else { *filled - 1 }] = MaybeUninit::new(byte);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-literal-output-tail'
        File = 'zlib-rs\src\inflate\literal_output.rs'
        Old = '*filled += 1;'
        New = "*filled += 1;`n    if *filled < buffer.len() { buffer[*filled] = MaybeUninit::new(byte); }"
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'equivalent-literal-output-paired-byte'
        File = 'zlib-rs\src\inflate\literal_output.rs'
        Old = 'buffer[*filled] = MaybeUninit::new(byte);'
        New = 'buffer[*filled] = MaybeUninit::new(byte.wrapping_add(0));'
        Additional = @(@{
            File = 'specs\literal_output.rs'
            Old = 'after[filled as int].as_option() == Some(byte)'
            New = 'after[filled as int].as_option() == Some(((byte as int + 0) % 256) as u8)'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-literal-output-paired-byte'
        File = 'zlib-rs\src\inflate\literal_output.rs'
        DiagnosticFile = 'proofs\literal_output.rs'
        Old = 'buffer[*filled] = MaybeUninit::new(byte);'
        New = 'buffer[*filled] = MaybeUninit::new(byte.wrapping_add(1));'
        Additional = @(@{
            File = 'specs\literal_output.rs'
            Old = 'after[filled as int].as_option() == Some(byte)'
            New = 'after[filled as int].as_option() == Some(((byte as int + 1) % 256) as u8)'
        })
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-literal-output-paired-tail'
        File = 'zlib-rs\src\inflate\literal_output.rs'
        DiagnosticFile = 'proofs\literal_output.rs'
        Old = '*filled += 1;'
        New = "*filled += 1;`n    if *filled < buffer.len() { buffer[*filled] = MaybeUninit::new(byte); }"
        Additional = @(@{
            File = 'specs\literal_output.rs'
            Old = '0 <= i < before.len() && i != filled'
            New = '0 <= i < filled'
        })
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-match-window-minimum'
        File = 'zlib-rs\src\inflate\payload_match.rs'
        Old = 'core::cmp::min(copy, length)'
        New = 'core::cmp::min(length, copy)'
        Failure = $null
    },
    @{
        Name = 'equivalent-match-origin-model'
        File = 'specs\payload_match.rs'
        Old = '(next as int + size - needed) % (size as int)'
        New = '(size as int + next - needed) % (size as int)'
        Failure = $null
    },
    @{
        Name = 'wrong-match-history-equality'
        File = 'zlib-rs\src\inflate\payload_match.rs'
        Old = 'if copy > have {'
        New = 'if copy >= have {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-match-exhaustion-priority'
        File = 'zlib-rs\src\inflate\payload_match.rs'
        Old = 'if remaining == 0 {'
        New = 'if remaining == 0 && length == 0 {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-match-window-length'
        File = 'zlib-rs\src\inflate\payload_match.rs'
        Old = 'copy = core::cmp::min(copy, length);'
        New = 'copy = core::cmp::min(copy, copy);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-match-window-capacity'
        File = 'zlib-rs\src\inflate\payload_match.rs'
        Old = 'copy = core::cmp::min(copy, remaining);'
        New = 'copy = core::cmp::min(copy, length);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-match-output-length'
        File = 'zlib-rs\src\inflate\payload_match.rs'
        Old = 'count: core::cmp::min(length, remaining),'
        New = 'count: core::cmp::max(length, remaining),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-match-paired-origin'
        File = 'zlib-rs\src\inflate\payload_match.rs'
        Old = 'size - copy'
        New = 'size - (copy + 0)'
        Additional = @(
            @{
                File = 'zlib-rs\src\inflate\payload_match.rs'
                Old = 'next - copy'
                New = 'next - (copy + 0)'
            },
            @{
                File = 'specs\payload_match.rs'
                Old = '(next as int + size - needed) % (size as int)'
                New = '(size as int + next - needed) % (size as int)'
            }
        )
        Failure = $null
    },
    @{
        Name = 'wrong-match-paired-origin'
        File = 'zlib-rs\src\inflate\payload_match.rs'
        DiagnosticFile = 'proofs\payload_match.rs'
        Old = 'size - copy'
        New = 'size - copy + 1'
        Additional = @(
            @{
                File = 'zlib-rs\src\inflate\payload_match.rs'
                Old = 'next - copy'
                New = 'next - copy + 1'
            },
            @{
                File = 'specs\payload_match.rs'
                Old = '(next as int + size - needed) % (size as int)'
                New = '1 + (next as int + size - needed) % (size as int)'
            }
        )
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-distance-extra-limit'
        File = 'zlib-rs\src\inflate\payload_distance_extra.rs'
        Old = 'if strict && *offset > maximum {'
        New = 'if strict && maximum < *offset {'
        Failure = $null
    },
    @{
        Name = 'equivalent-distance-extra-limit-model'
        File = 'specs\payload_distance_extra.rs'
        Old = 'if strict && offset > maximum { Mode::Bad } else { Mode::Match }'
        New = 'if strict && maximum < offset { Mode::Bad } else { Mode::Match }'
        Failure = $null
    },
    @{
        Name = 'wrong-distance-extra-limit-equality'
        File = 'zlib-rs\src\inflate\payload_distance_extra.rs'
        Old = 'if strict && *offset > maximum {'
        New = 'if strict && *offset >= maximum {'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-distance-extra-disabled-limit'
        File = 'zlib-rs\src\inflate\payload_distance_extra.rs'
        Old = 'if strict && *offset > maximum {'
        New = 'if *offset > maximum {'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-distance-extra-missing-base'
        File = 'zlib-rs\src\inflate\payload_distance_extra.rs'
        Old = '*offset += value as usize;'
        New = '*offset = value as usize;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-distance-extra-missing-counter'
        File = 'zlib-rs\src\inflate\payload_distance_extra.rs'
        Old = '*back += width;'
        New = '*back += 0;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-distance-extra-premature-error'
        File = 'zlib-rs\src\inflate\payload_distance_extra.rs'
        Old = 'let (advanced, outcome) = payload_extra::read_extra(word, count, input, width);'
        New = "if strict && *offset > maximum { return (0, Some(Mode::Bad)); }`n    let (advanced, outcome) = payload_extra::read_extra(word, count, input, width);"
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-distance-extra-paired-limit'
        File = 'zlib-rs\src\inflate\payload_distance_extra.rs'
        Old = 'if strict && *offset > maximum {'
        New = 'if strict && maximum < *offset {'
        Additional = @(@{
            File = 'specs\payload_distance_extra.rs'
            Old = 'if strict && offset > maximum { Mode::Bad } else { Mode::Match }'
            New = 'if strict && maximum < offset { Mode::Bad } else { Mode::Match }'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-distance-extra-paired-limit'
        File = 'zlib-rs\src\inflate\payload_distance_extra.rs'
        DiagnosticFile = 'proofs\payload_distance_extra.rs'
        Old = 'if strict && *offset > maximum {'
        New = 'if strict && *offset >= maximum {'
        Additional = @(@{
            File = 'specs\payload_distance_extra.rs'
            Old = 'if strict && offset > maximum { Mode::Bad } else { Mode::Match }'
            New = 'if strict && offset >= maximum { Mode::Bad } else { Mode::Match }'
        })
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-payload-distance-bit-sum'
        File = 'zlib-rs\src\inflate\payload_distance.rs'
        Old = '*back += root as usize + code.bits as usize;'
        New = '*back += code.bits as usize + root as usize;'
        Failure = $null
    },
    @{
        Name = 'equivalent-payload-distance-counter-model'
        File = 'specs\payload_distance.rs'
        Old = 'back as int == old_back as int + root as int + code.bits as int'
        New = 'back as int == old_back as int + code.bits as int + root as int'
        Failure = $null
    },
    @{
        Name = 'wrong-payload-distance-missing-leaf'
        File = 'zlib-rs\src\inflate\payload_distance.rs'
        Old = '*back += root as usize + code.bits as usize;'
        New = '*back += root as usize;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-payload-distance-missing-root'
        File = 'zlib-rs\src\inflate\payload_distance.rs'
        Old = '*back += root as usize + code.bits as usize;'
        New = '*back += code.bits as usize;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-payload-distance-suspended-back'
        File = 'zlib-rs\src\inflate\payload_distance.rs'
        Old = 'None => None,'
        New = 'None => { *back = 0; None },'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-payload-distance-complete-as-suspension'
        File = 'zlib-rs\src\inflate\payload_distance.rs'
        Old = 'Some(payload_state::distance_step(code, offset, extra))'
        New = '{ payload_state::distance_step(code, offset, extra); None }'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-payload-distance-paired-counter'
        File = 'zlib-rs\src\inflate\payload_distance.rs'
        Old = '*back += root as usize + code.bits as usize;'
        New = '*back += code.bits as usize + root as usize;'
        Additional = @(@{
            File = 'specs\payload_distance.rs'
            Old = 'back as int == old_back as int + root as int + code.bits as int'
            New = 'back as int == old_back as int + code.bits as int + root as int'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-payload-distance-paired-missing-leaf'
        File = 'zlib-rs\src\inflate\payload_distance.rs'
        DiagnosticFile = 'proofs\payload_distance.rs'
        Old = '*back += root as usize + code.bits as usize;'
        New = '*back += root as usize;'
        Additional = @(@{
            File = 'specs\payload_distance.rs'
            Old = 'back as int == old_back as int + root as int + code.bits as int'
            New = 'back as int == old_back as int + root as int'
        })
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-payload-extra-width'
        File = 'zlib-rs\src\inflate\payload_extra.rs'
        Old = 'let used = width as u8;'
        New = 'let used = (width + 0) as u8;'
        Failure = $null
    },
    @{
        Name = 'equivalent-payload-extra-domain'
        File = 'specs\payload_extra.rs'
        Old = 'count <= 64 && width <= 15 && pending.len() % 8 == 0'
        New = 'count <= 64 && width < 16 && pending.len() % 8 == 0'
        Failure = $null
    },
    @{
        Name = 'wrong-payload-extra-value'
        File = 'zlib-rs\src\inflate\payload_extra.rs'
        Old = 'let value = buffer::peek_bits(*word, width);'
        New = 'let value = buffer::peek_bits(*word, width) >> 1;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-payload-extra-no-drop'
        File = 'zlib-rs\src\inflate\payload_extra.rs'
        Old = 'let used = width as u8;'
        New = 'let used = 0u8;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-payload-extra-length-base'
        File = 'zlib-rs\src\inflate\payload_extra.rs'
        Old = '*length += value as usize;'
        New = '*length = value as usize;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-payload-extra-was-frame'
        File = 'zlib-rs\src\inflate\payload_extra.rs'
        Old = '*was = *length;'
        New = '*was = 0;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-payload-extra-paired-width'
        File = 'zlib-rs\src\inflate\payload_extra.rs'
        Old = 'let used = width as u8;'
        New = 'let used = (width + 0) as u8;'
        Additional = @(@{
            File = 'specs\payload_extra.rs'
            Old = 'if outcome.is_some() { width as nat } else { 0 }'
            New = 'if outcome.is_some() { width as nat + 0 } else { 0 }'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-payload-extra-paired-width'
        File = 'zlib-rs\src\inflate\payload_extra.rs'
        DiagnosticFile = 'proofs\payload_extra.rs'
        Old = 'let used = width as u8;'
        New = 'let used = if width == 0 { 0 } else { (width - 1) as u8 };'
        Additional = @(@{
            File = 'specs\payload_extra.rs'
            Old = 'if outcome.is_some() { width as nat } else { 0 }'
            New = 'if outcome.is_some() && width > 0 { (width - 1) as nat } else { 0 }'
        })
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-payload-state-eob-guard'
        File = 'zlib-rs\src\inflate\payload_state.rs'
        Old = 'else if code.op & 32 != 0 {'
        New = 'else if 32 & code.op != 0 {'
        Failure = $null
    },
    @{
        Name = 'equivalent-payload-state-back-sum'
        File = 'zlib-rs\src\inflate\payload_state.rs'
        Old = '*back = root as usize + code.bits as usize;'
        New = '*back = code.bits as usize + root as usize;'
        Failure = $null
    },
    @{
        Name = 'wrong-payload-state-eob-priority'
        File = 'zlib-rs\src\inflate\payload_state.rs'
        Old = 'else if code.op & 32 != 0 {'
        New = 'else if code.op & 32 != 0 && code.op & 64 == 0 {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-payload-state-literal-value'
        File = 'zlib-rs\src\inflate\payload_state.rs'
        Old = '*length = code.val as usize;'
        New = '*length = 0;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-payload-state-distance-extra'
        File = 'zlib-rs\src\inflate\payload_state.rs'
        Old = "        *extra = (code.op & 15) as usize;`n        Mode::DistExt"
        New = "        *extra = (code.op & 7) as usize;`n        Mode::DistExt"
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-payload-state-suspended-back'
        File = 'zlib-rs\src\inflate\payload_state.rs'
        Old = '*back = 0;'
        New = '*back = 1;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-payload-state-reserved-symbol'
        File = 'specs\payload_state.rs'
        DiagnosticFile = 'proofs\payload_state.rs'
        Old = 'mode == Mode::Bad && length == 0 && back == used && extra == old_extra'
        New = 'mode == Mode::LenExt && length == 0 && back == used && extra == old_extra'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-payload-state-paired-eob'
        File = 'zlib-rs\src\inflate\payload_state.rs'
        Old = 'else if code.op & 32 != 0 {'
        New = 'else if 32 & code.op != 0 {'
        Additional = @(@{
            File = 'specs\payload_state.rs'
            Old = 'else if code.op & 32 != 0 {'
            New = 'else if 32 & code.op != 0 {'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-payload-state-paired-eob'
        File = 'zlib-rs\src\inflate\payload_state.rs'
        DiagnosticFile = 'proofs\payload_state.rs'
        Old = 'else if code.op & 32 != 0 {'
        New = 'else if code.op & 32 != 0 && code.op & 64 == 0 {'
        Additional = @(@{
            File = 'specs\payload_state.rs'
            Old = 'else if code.op & 32 != 0 {'
            New = 'else if code.op & 32 != 0 && code.op & 64 == 0 {'
        })
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-payload-decode-bit-sum'
        File = 'zlib-rs\src\inflate\payload_decode.rs'
        Old = 'let used = root + code.bits;'
        New = 'let used = code.bits + root;'
        Failure = $null
    },
    @{
        Name = 'equivalent-payload-decode-source-bound'
        File = 'specs\payload_decode.rs'
        Old = '1 <= lengths[symbol] <= 15'
        New = '1 <= lengths[symbol] < 16'
        Failure = $null
    },
    @{
        Name = 'wrong-payload-decode-leaf-only-drop'
        File = 'zlib-rs\src\inflate\payload_decode.rs'
        Old = 'let used = root + code.bits;'
        New = 'let used = code.bits;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-payload-decode-shift-direction'
        File = 'specs\payload_decode.rs'
        DiagnosticFile = 'zlib-rs\src\inflate\payload_decode.rs'
        Old = '&& word == read_word >> ((root as int + code.bits as int) as u8)'
        New = '&& word == read_word << ((root as int + code.bits as int) as u8)'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-payload-decode-source-prefix'
        File = 'specs\payload_decode.rs'
        DiagnosticFile = 'proofs\payload_decode.rs'
        Old = '== h::canonical_prefix(lengths, symbol)'
        New = '== h::canonical_prefix(lengths, symbol) as int + 1'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-payload-decode-empty-drop'
        File = 'specs\payload_decode.rs'
        DiagnosticFile = 'zlib-rs\src\inflate\payload_decode.rs'
        Old = 'Some((code, root)) => root as nat + code.bits as nat, None => 0'
        New = 'Some((code, root)) => root as nat + code.bits as nat, None => 1'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-payload-decode-paired-width'
        File = 'zlib-rs\src\inflate\payload_decode.rs'
        Old = 'let used = root + code.bits;'
        New = 'let used = code.bits + root;'
        Additional = @(@{
            File = 'specs\payload_decode.rs'
            Old = 'Some((code, root)) => root as nat + code.bits as nat, None => 0'
            New = 'Some((code, root)) => code.bits as nat + root as nat, None => 0'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-payload-decode-paired-width'
        File = 'zlib-rs\src\inflate\payload_decode.rs'
        DiagnosticFile = 'proofs\payload_decode.rs'
        Old = 'let used = root + code.bits;'
        New = 'let used = code.bits;'
        Additional = @(
            @{
                File = 'specs\payload_decode.rs'
                Old = 'Some((code, root)) => root as nat + code.bits as nat, None => 0'
                New = 'Some((code, root)) => code.bits as nat, None => 0'
            },
            @{
                File = 'specs\payload_decode.rs'
                Old = '&& count as int == read_count as int - root as int - code.bits as int'
                New = '&& count as int == read_count as int - code.bits as int'
            },
            @{
                File = 'specs\payload_decode.rs'
                Old = '&& word == read_word >> ((root as int + code.bits as int) as u8)'
                New = '&& word == read_word >> code.bits'
            }
        )
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-payload-symbol-child-guard'
        File = 'zlib-rs\src\inflate\payload_symbol.rs'
        Old = 'if link.op & 0xf0 == 0 && (!literals || link.op != 0) {'
        New = 'if link.op & 0xf0 == 0 && (link.op != 0 || !literals) {'
        Failure = $null
    },
    @{
        Name = 'equivalent-payload-symbol-accounting'
        File = 'zlib-rs\src\inflate\payload_symbol.rs'
        Old = 'let advanced = root_advanced + child_advanced;'
        New = 'let advanced = child_advanced + root_advanced;'
        Failure = $null
    },
    @{
        Name = 'wrong-payload-symbol-input-suffix'
        File = 'zlib-rs\src\inflate\payload_symbol.rs'
        Old = 'let remaining = &input[root_advanced..];'
        New = 'let remaining = &input[..];'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-payload-symbol-root-contribution'
        File = 'zlib-rs\src\inflate\payload_symbol.rs'
        Old = 'Some(code) => Some((code, link.bits)),'
        New = 'Some(code) => Some((code, 0u8)),'
        Failure = 'assertion failed'
    },
    @{
        Name = 'false-payload-symbol-accounting'
        File = 'specs\payload_symbol.rs'
        DiagnosticFile = 'zlib-rs\src\inflate\payload_symbol.rs'
        Old = '&& final_count as int == count as int + 8 * advanced && final_count <= 64'
        New = '&& final_count as int == count as int + 8 * advanced + 1 && final_count <= 64'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'weakened-payload-symbol-root-contribution'
        File = 'specs\payload_symbol.rs'
        DiagnosticFile = 'proofs\payload_symbol.rs'
        Old = 'dropped == link.bits'
        New = '(dropped == link.bits || dropped == 0u8)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-payload-symbol-paired-accounting'
        File = 'zlib-rs\src\inflate\payload_symbol.rs'
        Old = 'let advanced = root_advanced + child_advanced;'
        New = 'let advanced = child_advanced + root_advanced;'
        Additional = @(@{
            File = 'specs\payload_symbol.rs'
            Old = '&& final_count as int == count as int + 8 * advanced && final_count <= 64'
            New = '&& final_count as int == 8 * advanced + count as int && final_count <= 64'
        })
        Failure = $null
    },
    @{
        Name = 'wrong-payload-symbol-paired-accounting'
        File = 'zlib-rs\src\inflate\payload_symbol.rs'
        Old = 'let advanced = root_advanced + child_advanced;'
        New = 'let advanced = root_advanced + child_advanced + 1;'
        Additional = @(@{
            File = 'specs\payload_symbol.rs'
            Old = '&& final_count as int == count as int + 8 * advanced && final_count <= 64'
            New = '&& (final_count as int == count as int + 8 * advanced || final_count as int == count as int + 8 * (advanced as int - 1)) && final_count <= 64'
        })
        Failure = 'assertion failed'
    },
    @{
        Name = 'false-payload-symbol-fixed-distance-width'
        File = 'zlib-rs\src\inflate\inffixed_tbl.rs'
        Old = 'crate::payload_symbol_specs::ready(result@, 5, false),'
        New = 'crate::payload_symbol_specs::ready(result@, 6, false),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-payload-child-readiness'
        File = 'zlib-rs\src\inflate\payload_child.rs'
        Old = 'if link.bits + here.bits <= *count {'
        New = 'if *count >= link.bits + here.bits {'
        Failure = $null
    },
    @{
        Name = 'equivalent-payload-child-width-bound'
        File = 'specs\payload_child.rs'
        Old = '&& link.bits as int + entry(table, link, candidate).bits <= 15'
        New = '&& link.bits as int + entry(table, link, candidate).bits < 16'
        Failure = $null
    },
    @{
        Name = 'wrong-payload-child-readiness'
        File = 'zlib-rs\src\inflate\payload_child.rs'
        Old = 'if link.bits + here.bits <= *count {'
        New = 'if here.bits <= *count {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-payload-child-accounting'
        File = 'specs\payload_child.rs'
        DiagnosticFile = 'zlib-rs\src\inflate\payload_child.rs'
        Old = '&& final_count as int == count as int + 8 * advanced && final_count <= 64'
        New = '&& final_count as int == count as int + 8 * advanced + 1 && final_count <= 64'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-payload-child-index'
        File = 'zlib-rs\src\inflate\payload_child.rs'
        Old = 'let index = lookup_subtable_index(*word, link);'
        New = 'let index = lookup_subtable_index(*word ^ (1u64 << link.bits), link);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'false-payload-child-root-prefix'
        File = 'specs\payload_child.rs'
        DiagnosticFile = 'zlib-rs\src\inflate\payload_child.rs'
        Old = '&& root_key(word, link.bits as nat) == root_key(before, link.bits as nat)'
        New = '&& root_key(word, link.bits as nat) != root_key(before, link.bits as nat)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-payload-child-success-entry'
        File = 'specs\payload_child.rs'
        DiagnosticFile = 'zlib-rs\src\inflate\payload_child.rs'
        Old = 'Some(code) => code == entry(table, link, word)'
        New = 'Some(code) => code != entry(table, link, word)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'weakened-payload-child-minimality'
        File = 'specs\payload_child.rs'
        DiagnosticFile = 'proofs\payload_child.rs'
        Old = '&& skipped(table, link, before, count, pending, advanced)'
        New = '&& (skipped(table, link, before, count, pending, advanced) || advanced > 1)'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-payload-root-readiness'
        File = 'zlib-rs\src\inflate\payload_root.rs'
        Old = 'if here.bits <= *count {'
        New = 'if *count >= here.bits {'
        Failure = $null
    },
    @{
        Name = 'equivalent-payload-root-width-bound'
        File = 'specs\payload_root.rs'
        Old = '1 <= (#[trigger] table[index]).bits <= 15'
        New = '1 <= (#[trigger] table[index]).bits < 16'
        Failure = $null
    },
    @{
        Name = 'wrong-payload-root-readiness'
        File = 'zlib-rs\src\inflate\payload_root.rs'
        Old = 'if here.bits <= *count {'
        New = 'if here.bits >= *count {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-payload-root-accounting'
        File = 'specs\payload_root.rs'
        DiagnosticFile = 'zlib-rs\src\inflate\payload_root.rs'
        Old = 'final_count as int == count as int + 8 * advanced && final_count <= 64'
        New = 'final_count as int == count as int + 8 * advanced + 1 && final_count <= 64'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-payload-root-waiting-prefix'
        File = 'specs\payload_root.rs'
        DiagnosticFile = 'zlib-rs\src\inflate\payload_root.rs'
        Old = '&& count as int + 8 * advanced < entry(table, root, word).bits'
        New = '&& count as int + 8 * advanced >= entry(table, root, word).bits'
        Failure = 'assertion failed'
    },
    @{
        Name = 'false-payload-root-success-entry'
        File = 'specs\payload_root.rs'
        DiagnosticFile = 'zlib-rs\src\inflate\payload_root.rs'
        Old = 'Some(code) => code == entry(table, root, word) && code.bits <= final_count,'
        New = 'Some(code) => code != entry(table, root, word) && code.bits <= final_count,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-payload-root-link-extent'
        File = 'specs\payload_root.rs'
        DiagnosticFile = 'proofs\payload_root.rs'
        Old = 'linked_table_specs::region(root, used, code)'
        New = 'linked_table_specs::region(root, used, code) && code.val >= used'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'weakened-payload-root-minimality'
        File = 'specs\payload_root.rs'
        DiagnosticFile = 'proofs\payload_root.rs'
        Old = '&& skipped(table, root, before, count, pending, advanced)'
        New = '&& (skipped(table, root, before, count, pending, advanced) || advanced > 1)'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-wire-alphabet-total'
        File = 'specs\header_transition.rs'
        Old = 'counts.2 as nat, counts.0 as nat + counts.1 as nat,'
        New = 'counts.2 as nat, counts.1 as nat + counts.0 as nat,'
        Failure = $null
    },
    @{
        Name = 'equivalent-wire-routing-conjunction'
        File = 'specs\header_transition.rs'
        Old = '&& applied(before_meta, after_meta, step) && action == header_state::action(step)'
        New = '&& action == header_state::action(step) && applied(before_meta, after_meta, step)'
        Failure = $null
    },
    @{
        Name = 'wrong-wire-count-identity'
        File = 'specs\header_transition.rs'
        DiagnosticFile = 'zlib-rs\src\inflate\inftrees\header_phase.rs'
        Old = 'DynamicHeaderOutcome::Header { counts, outcome: alphabet_outcome(step) }'
        New = 'DynamicHeaderOutcome::Header { counts: (counts.1, counts.0, counts.2), outcome: alphabet_outcome(step) }'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-wire-alphabet-target'
        File = 'specs\header_transition.rs'
        DiagnosticFile = 'zlib-rs\src\inflate\inftrees\header_phase.rs'
        Old = 'counts.2 as nat, counts.0 as nat + counts.1 as nat,'
        New = '(counts.2 + 1) as nat, counts.0 as nat + counts.1 as nat,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-wire-resumption-availability'
        File = 'specs\header_transition.rs'
        DiagnosticFile = 'zlib-rs\src\inflate\inftrees\header_phase.rs'
        Old = '(pending.len() / 8) as nat, before, after, outcome),'
        New = '(pending.len() / 8 + 1) as nat, before, after, outcome),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-wire-native-alphabet-mode'
        File = 'specs\header_transition.rs'
        DiagnosticFile = 'zlib-rs\src\inflate\header_state.rs'
        Old = 'after.mode == Mode::LenLens && after.counts == counts'
        New = 'after.mode == Mode::CodeLens && after.counts == counts'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-wire-parser-workspace'
        File = 'specs\header_tables.rs'
        Old = 'before, after, pending, before_header, header, before_work, boundary.work,'
        New = 'before, after, pending, before_header, header, before_work, work,'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-wire-install-completion'
        File = 'specs\header_tables.rs'
        Old = 'crate::header_state::HeaderAction::Complete)'
        New = 'crate::header_state::HeaderAction::MissingEob)'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-installed-used-sum'
        File = 'zlib-rs\src\inflate\header_tables.rs'
        Old = '*next += distance_used;'
        New = '*next = distance_used + *next;'
        Failure = $null
    },
    @{
        Name = 'equivalent-installed-capacity-bounds'
        File = 'specs\header_tables.rs'
        Old = 'literal_used <= 1332 && distance_used <= 592'
        New = 'distance_used <= 592 && literal_used <= 1332'
        Failure = $null
    },
    @{
        Name = 'wrong-installed-used-total'
        File = 'zlib-rs\src\inflate\header_tables.rs'
        Old = '*next += distance_used;'
        New = '*next = distance_used;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-installed-distance-selector'
        File = 'zlib-rs\src\inflate\header_tables.rs'
        Old = 'dist_table.codes = Codes::Dist;'
        New = 'dist_table.codes = Codes::Len;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-installed-error-priority'
        File = 'zlib-rs\src\inflate\header_tables.rs'
        Old = 'return InstallOutcome::InvalidLiterals;'
        New = 'return InstallOutcome::InvalidDistances;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-install-completion-gate'
        File = 'zlib-rs\src\inflate\header_tables.rs'
        Old = 'if !matches!(action, HeaderAction::Complete) {'
        New = 'if matches!(action, HeaderAction::Complete) {'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'false-installed-workspace-chain'
        File = 'specs\header_tables.rs'
        Old = 'original_literals, literals, original_work, literal_work,'
        New = 'original_literals, literals, original_work, work,'
        Failure = 'assertion failed'
    },
    @{
        Name = 'false-read-install-literal-frame'
        File = 'zlib-rs\src\inflate\header_tables.rs'
        Old = '&& final(literals)@ == old(literals)@'
        New = '&& final(literals)@ != old(literals)@'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-header-persist-branch'
        File = 'zlib-rs\src\inflate\header_state.rs'
        Old = 'if matches!(action, HeaderAction::NeedInput) {'
        New = 'if match action { HeaderAction::NeedInput => true, _ => false } {'
        Failure = $null
    },
    @{
        Name = 'wrong-header-persist-mode'
        File = 'zlib-rs\src\inflate\header_state.rs'
        Old = '*saved_mode = *mode;'
        New = '*saved_mode = Mode::Head;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-header-nonsuspend-frame'
        File = 'zlib-rs\src\inflate\header_state.rs'
        Old = '*final(saved_mode) == *old(saved_mode)'
        New = '*final(saved_mode) != *old(saved_mode)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-header-reset-zero'
        File = 'zlib-rs\src\inflate\header_state.rs'
        Old = '*next = 0;'
        New = '*next = 0usize;'
        Failure = $null
    },
    @{
        Name = 'wrong-header-reset-mode'
        File = 'zlib-rs\src\inflate\header_state.rs'
        Old = '*mode = Mode::Head;'
        New = '*mode = Mode::Type;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-header-reset-used'
        File = 'zlib-rs\src\inflate\header_state.rs'
        Old = '*next = 0;'
        New = '*next = 1;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-header-reset-distance-selector'
        File = 'zlib-rs\src\inflate\header_state.rs'
        Old = 'final(dist_table).codes == Codes::Fixed && final(dist_table).bits == 0,'
        New = 'final(dist_table).codes == Codes::Dist && final(dist_table).bits == 0,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-state-lengths-entry'
        File = 'zlib-rs\src\inflate\header_state.rs'
        Old = 'if !matches!(*mode, Mode::CodeLens) {'
        New = 'if matches!(*mode, Mode::Table | Mode::LenLens) {'
        Failure = $null
    },
    @{
        Name = 'equivalent-state-table-metadata'
        File = 'zlib-rs\src\inflate\header_state.rs'
        Old = '&& final(table).bits == root && *final(next) == used'
        New = '&& *final(next) == used && final(table).bits == root'
        Failure = $null
    },
    @{
        Name = 'wrong-state-table-selector'
        File = 'zlib-rs\src\inflate\header_state.rs'
        Old = 'table.codes = Codes::Codes;'
        New = 'table.codes = Codes::Len;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-state-table-root'
        File = 'zlib-rs\src\inflate\header_state.rs'
        Old = 'table.bits = root;'
        New = 'table.bits = used;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-state-alphabet-suspend'
        File = 'zlib-rs\src\inflate\header_state.rs'
        Old = '*mode = Mode::LenLens;'
        New = '*mode = Mode::Table;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-state-counts-action'
        File = 'zlib-rs\src\inflate\header_state.rs'
        Old = 'HeaderStep::NeedCounts => return HeaderAction::NeedInput,'
        New = 'HeaderStep::NeedCounts => return HeaderAction::Complete,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-state-missing-eob-message'
        File = 'zlib-rs\src\inflate\header_state.rs'
        Old = 'Self::MissingEob => HeaderOutcome::MissingEob.error_message(),'
        New = 'Self::MissingEob => HeaderOutcome::InvalidRepeat.error_message(),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-state-completion-eob'
        File = 'zlib-rs\src\inflate\header_state.rs'
        Old = '&& final(lens)@[256] != 0,'
        New = '&& final(lens)@[256] == 0,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-phase-alphabet-bound'
        File = 'zlib-rs\src\inflate\inftrees\header_phase.rs'
        Old = '&& have < counts.2,'
        New = '&& have + 0 < counts.2,'
        Failure = $null
    },
    @{
        Name = 'false-phase-alphabet-bound'
        File = 'zlib-rs\src\inflate\inftrees\header_phase.rs'
        Old = '&& have < counts.2,'
        New = '&& have > counts.2,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-phase-lengths-metadata'
        File = 'zlib-rs\src\inflate\inftrees\header_phase.rs'
        Old = 'actual == counts && r == root && u == used,'
        New = 'r == root && u == used && actual == counts,'
        Failure = $null
    },
    @{
        Name = 'false-phase-lengths-metadata'
        File = 'zlib-rs\src\inflate\inftrees\header_phase.rs'
        Old = 'actual == counts && r == root && u == used,'
        New = 'actual == counts && r == root && u != used,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-phase-stable-alphabet'
        File = 'zlib-rs\src\inflate\inftrees\header_phase.rs'
        Old = 'huffman_specs::header_decoding_table(alphabet, table, root)),'
        New = 'huffman_specs::header_decoding_table(alphabet, table, (root + 1) as usize)),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-phase-alphabet-target'
        File = 'zlib-rs\src\inflate\inftrees\header_phase.rs'
        Old = '                counts.2,'
        New = '                counts.1,'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-phase-counts-error'
        File = 'zlib-rs\src\inflate\inftrees\header_phase.rs'
        Old = 'return (advanced, HeaderStep::InvalidCounts { counts });'
        New = 'return (advanced, HeaderStep::NeedAlphabet { counts });'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-phase-untouched-tail'
        File = 'zlib-rs\src\inflate\inftrees\header_phase.rs'
        Old = '19 <= index < old(lens)@.len() && *final(have) <= index'
        New = '19 <= index < old(lens)@.len()'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-resume-count-sum'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_resume.rs'
        Old = 'let total = nlen + ndist;'
        New = 'let total = ndist + nlen;'
        Failure = $null
    },
    @{
        Name = 'wrong-resume-count-sum'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_resume.rs'
        Old = 'let total = nlen + ndist;'
        New = 'let total = nlen;'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'equivalent-resume-completion-bound'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_resume.rs'
        Old = '*old(have) <= *final(have) <= nlen + ndist <= 316,'
        New = '*old(have) <= *final(have) <= ndist + nlen <= 316,'
        Failure = $null
    },
    @{
        Name = 'false-resume-completion-bound'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_resume.rs'
        Old = '*old(have) <= *final(have) <= nlen + ndist <= 316,'
        New = '*old(have) <= *final(have) <= nlen + ndist < 316,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-resume-complete-eob'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_resume.rs'
        Old = '<==> *final(have) == nlen + ndist && final(lens)@[256] != 0,'
        New = '<==> *final(have) == nlen + ndist && final(lens)@[256] == 0,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-resume-prefix-frame'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_resume.rs'
        Old = '(index < *old(have) || *final(have) <= index)'
        New = '(index <= *old(have) || *final(have) <= index)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-alphabet-stable-table-witness'
        File = 'zlib-rs\src\inflate\inftrees\header_start.rs'
        Old = 'huffman_specs::header_decoding_table(alphabet, final(table)@, root))'
        New = 'huffman_specs::header_decoding_table(alphabet, final(table)@, (root + 0) as usize))'
        Failure = $null
    },
    @{
        Name = 'false-alphabet-stable-table-witness'
        File = 'zlib-rs\src\inflate\inftrees\header_start.rs'
        Old = 'huffman_specs::header_decoding_table(alphabet, final(table)@, root))'
        New = 'huffman_specs::header_decoding_table(alphabet, final(table)@, (root + 1) as usize))'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-dynamic-stable-table-witness'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_start.rs'
        Old = 'crate::huffman_specs::header_decoding_table(alphabet, final(table)@, root))'
        New = 'crate::huffman_specs::header_decoding_table(alphabet, final(table)@, (root + 0) as usize))'
        Failure = $null
    },
    @{
        Name = 'false-dynamic-stable-table-witness'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_start.rs'
        Old = 'crate::huffman_specs::header_decoding_table(alphabet, final(table)@, root))'
        New = 'crate::huffman_specs::header_decoding_table(alphabet, final(table)@, (root + 1) as usize))'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-completed-literal-entry-result'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_tables.rs'
        Old = 'lengths@.subrange(0, nlen as int), 10,'
        New = 'lengths@.subrange(0, nlen as int), 10 + 0,'
        Failure = $null
    },
    @{
        Name = 'false-completed-literal-entry-result'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_tables.rs'
        Old = 'lengths@.subrange(0, nlen as int), 10,'
        New = 'lengths@.subrange(0, nlen as int), 9,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-completed-distance-entry-result'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_tables.rs'
        Old = 'lengths@.subrange(nlen as int, (nlen + ndist) as int), 9,'
        New = 'lengths@.subrange(nlen as int, (nlen + ndist) as int), 9 + 0,'
        Failure = $null
    },
    @{
        Name = 'false-completed-distance-entry-result'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_tables.rs'
        Old = 'lengths@.subrange(nlen as int, (nlen + ndist) as int), 9,'
        New = 'lengths@.subrange(nlen as int, (nlen + ndist) as int), 8,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-completed-literal-entry-extent'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_tables.rs'
        Old = 'let literals = &combined[..nlen];'
        New = 'let literals = &combined[..ndist];'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-completed-distance-entry-offset'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_tables.rs'
        Old = 'let distances = &combined[nlen..];'
        New = 'let distances = &combined[..ndist];'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-reset-empty-register'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = 'ensures *final(word) == 0, *final(count) == 0,'
        New = 'ensures *final(word) == 0 + 0, *final(count) == 0 + 0,'
        Failure = $null
    },
    @{
        Name = 'false-reset-empty-register'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = 'ensures *final(word) == 0, *final(count) == 0,'
        New = 'ensures *final(word) == 1, *final(count) == 0,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-reset-empty-cache'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = '*word = 0;'
        New = '*word = 1;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-reader-clean-cache-bound'
        File = 'proofs\reader_state.rs'
        Old = 'ensures word < (1u64 << width),'
        New = 'ensures word < (1u64 << (width + 0)),'
        Failure = $null
    },
    @{
        Name = 'false-reader-clean-cache-bound'
        File = 'proofs\reader_state.rs'
        Old = 'ensures word < (1u64 << width),'
        New = 'ensures word == 0,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-prime-count-append'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = 'ensures *final(count) as int == *old(count) as int + bits as int,'
        New = 'ensures *final(count) as int == *old(count) as int + bits as int + 0,'
        Failure = $null
    },
    @{
        Name = 'false-prime-count-append'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = 'ensures *final(count) as int == *old(count) as int + bits as int,'
        New = 'ensures *final(count) as int == *old(count) as int + bits as int + 1,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-prime-low-first-value'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = '+ bit_specs::buffered_bits(value, bits),'
        New = '+ bit_specs::buffered_bits(value >> 1u8, bits),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-prime-append-direction'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = '*word += value << *count;'
        New = '*word += value >> *count;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-counts-clean-cache-export'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = '#[trigger] bit_specs::cached_suffix(*final(word), *final(count), next_pending),'
        New = '#[trigger] bit_specs::cached_suffix(*final(word), (*final(count) as int + 0) as u8, next_pending),'
        Failure = $null
    },
    @{
        Name = 'false-counts-clean-cache-export'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = '#[trigger] bit_specs::cached_suffix(*final(word), *final(count), next_pending),'
        New = '#[trigger] bit_specs::cached_suffix(*final(word), 0, next_pending),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-wire-lengths-clean-cache-export'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'bit_specs::cached_suffix(*final(word), *final(count), Seq::empty()),'
        New = 'bit_specs::cached_suffix(*final(word), (*final(count) as int + 0) as u8, Seq::empty()),'
        Failure = $null
    },
    @{
        Name = 'false-wire-lengths-clean-cache-export'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'bit_specs::cached_suffix(*final(word), *final(count), Seq::empty()),'
        New = 'bit_specs::cached_suffix(*final(word), 0, Seq::empty()),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-alphabet-table-clean-cache-export'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'bit_specs::cached_suffix(*final(word), *final(count), Seq::empty()),'
        New = 'bit_specs::cached_suffix(*final(word), (*final(count) as int + 0) as u8, Seq::empty()),'
        Failure = $null
    },
    @{
        Name = 'false-alphabet-table-clean-cache-export'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'bit_specs::cached_suffix(*final(word), *final(count), Seq::empty()),'
        New = 'bit_specs::cached_suffix(*final(word), 0, Seq::empty()),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-alphabet-header-clean-cache-export'
        File = 'zlib-rs\src\inflate\inftrees\header_start.rs'
        Old = 'bit_specs::cached_suffix(*final(word), *final(count), Seq::empty()),'
        New = 'bit_specs::cached_suffix(*final(word), (*final(count) as int + 0) as u8, Seq::empty()),'
        Failure = $null
    },
    @{
        Name = 'false-alphabet-header-clean-cache-export'
        File = 'zlib-rs\src\inflate\inftrees\header_start.rs'
        Old = 'bit_specs::cached_suffix(*final(word), *final(count), Seq::empty()),'
        New = 'bit_specs::cached_suffix(*final(word), 0, Seq::empty()),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-dynamic-header-clean-cache-export'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_start.rs'
        Old = 'bit_specs::cached_suffix(*final(word), *final(count), Seq::empty()),'
        New = 'bit_specs::cached_suffix(*final(word), (*final(count) as int + 0) as u8, Seq::empty()),'
        Failure = $null
    },
    @{
        Name = 'false-dynamic-header-clean-cache-export'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_start.rs'
        Old = 'bit_specs::cached_suffix(*final(word), *final(count), Seq::empty()),'
        New = 'bit_specs::cached_suffix(*final(word), 0, Seq::empty()),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-reader-state-rewind-budget'
        File = 'proofs\reader_state.rs'
        Old = 'ensures final_count / 8 <= advanced,'
        New = 'ensures final_count / 8 <= advanced + 0,'
        Failure = $null
    },
    @{
        Name = 'missing-reader-state-rewind-entry-bound'
        File = 'proofs\reader_state.rs'
        Old = 'requires initial_count < 8,'
        New = 'requires initial_count <= 8,'
        Failure = 'assertion failed'
    },
    @{
        Name = 'false-reader-state-rewind-budget'
        File = 'proofs\reader_state.rs'
        Old = 'ensures final_count / 8 <= advanced,'
        New = 'ensures final_count / 8 < advanced,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-slice-fill-clean-cache'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = @'
            bit_specs::cached_suffix(*final(word), *final(count), Seq::empty()),
        bit_specs::filled_word(*old(word), *old(count), *final(word),
'@
        New = @'
            bit_specs::cached_suffix(*final(word), (*final(count) as int + 0) as u8, Seq::empty()),
        bit_specs::filled_word(*old(word), *old(count), *final(word),
'@
        Failure = $null
    },
    @{
        Name = 'false-slice-fill-clean-cache'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = @'
            bit_specs::cached_suffix(*final(word), *final(count), Seq::empty()),
        bit_specs::filled_word(*old(word), *old(count), *final(word),
'@
        New = @'
            bit_specs::cached_suffix(*final(word), 0, Seq::empty()),
        bit_specs::filled_word(*old(word), *old(count), *final(word),
'@
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-header-clean-cache-export'
        File = 'zlib-rs\src\inflate\inftrees\header_loop.rs'
        Old = 'bit_specs::cached_suffix(*final(word), *final(count), Seq::empty()),'
        New = 'bit_specs::cached_suffix(*final(word), (*final(count) as int + 0) as u8, Seq::empty()),'
        Failure = $null
    },
    @{
        Name = 'false-header-clean-cache-export'
        File = 'zlib-rs\src\inflate\inftrees\header_loop.rs'
        Old = 'bit_specs::cached_suffix(*final(word), *final(count), Seq::empty()),'
        New = 'bit_specs::cached_suffix(*final(word), 0, Seq::empty()),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-symbol-clean-cache-export'
        File = 'zlib-rs\src\inflate\inftrees\header_loop.rs'
        Old = '#[trigger] bit_specs::cached_suffix(*final(word), *final(count), next_pending),'
        New = '#[trigger] bit_specs::cached_suffix(*final(word), (*final(count) as int + 0) as u8, next_pending),'
        Failure = $null
    },
    @{
        Name = 'false-symbol-clean-cache-export'
        File = 'zlib-rs\src\inflate\inftrees\header_loop.rs'
        Old = '#[trigger] bit_specs::cached_suffix(*final(word), *final(count), next_pending),'
        New = '#[trigger] bit_specs::cached_suffix(*final(word), 0, next_pending),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-reader-state-register-drop'
        File = 'specs\header_loop.rs'
        Old = 'after.word == loaded >> ((after.dropped - before.dropped) as u8)'
        New = 'after.word == (loaded >> ((after.dropped - before.dropped) as u8))'
        Failure = $null
    },
    @{
        Name = 'wrong-reader-state-register-drop'
        File = 'specs\header_loop.rs'
        Old = 'after.word == loaded >> ((after.dropped - before.dropped) as u8)'
        New = 'after.word == loaded'
        Failure = 'precondition not satisfied'
        DiagnosticFile = 'proofs\reader_state.rs'
    },
    @{
        Name = 'equivalent-reader-state-fill-count'
        File = 'proofs\reader_state.rs'
        Old = 'ensures bits::cached_suffix(after, (count as int + added.len()) as u8, Seq::empty()),'
        New = 'ensures bits::cached_suffix(after, (count as int + added.len() + 0) as u8, Seq::empty()),'
        Failure = $null
    },
    @{
        Name = 'missing-reader-state-exact-fill'
        File = 'proofs\reader_state.rs'
        Old = 'bits::filled_word(before, count, after, added),'
        New = 'true,'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-alphabet-resume-wire-prefix'
        File = 'zlib-rs\src\inflate\inftrees\header_start.rs'
        Old = 'dynamic_header_specs::prefix_fits(final(lens)@, *final(have) as nat)'
        New = 'dynamic_header_specs::prefix_fits(final(lens)@, (*final(have) as nat + 0))'
        Failure = $null
    },
    @{
        Name = 'false-alphabet-resume-wire-prefix'
        File = 'zlib-rs\src\inflate\inftrees\header_start.rs'
        Old = 'dynamic_header_specs::prefix_fits(final(lens)@, *final(have) as nat)'
        New = 'dynamic_header_specs::prefix_fits(final(lens)@, (*final(have) as nat + 1))'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-dynamic-resume-wire-prefix'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_start.rs'
        Old = 'crate::dynamic_header_specs::prefix_fits(final(lens)@, *final(have) as nat)'
        New = 'crate::dynamic_header_specs::prefix_fits(final(lens)@, (*final(have) as nat + 0))'
        Failure = $null
    },
    @{
        Name = 'false-dynamic-resume-wire-prefix'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_start.rs'
        Old = 'crate::dynamic_header_specs::prefix_fits(final(lens)@, *final(have) as nat)'
        New = 'crate::dynamic_header_specs::prefix_fits(final(lens)@, (*final(have) as nat + 1))'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-alphabet-resume-root-width'
        File = 'zlib-rs\src\inflate\inftrees\header_start.rs'
        Old = '==> 1 <= (#[trigger] final(table)@[index]).bits <= root)'
        New = '==> 1 <= (#[trigger] final(table)@[index]).bits <= root + 0)'
        Failure = $null
    },
    @{
        Name = 'false-alphabet-resume-root-width'
        File = 'zlib-rs\src\inflate\inftrees\header_start.rs'
        Old = '==> 1 <= (#[trigger] final(table)@[index]).bits <= root)'
        New = '==> 1 <= (#[trigger] final(table)@[index]).bits < root)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-dynamic-resume-prefix'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_start.rs'
        Old = 'crate::dynamic_header_specs::decoded_prefix(final(lens)@, *final(have) as nat)'
        New = 'crate::dynamic_header_specs::decoded_prefix(final(lens)@, (*final(have) as nat + 0))'
        Failure = $null
    },
    @{
        Name = 'false-dynamic-resume-prefix'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_start.rs'
        Old = 'crate::dynamic_header_specs::decoded_prefix(final(lens)@, *final(have) as nat)'
        New = 'crate::dynamic_header_specs::decoded_prefix(final(lens)@, (*final(have) as nat + 1))'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-literal-caller-root'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_tables.rs'
        Old = 'CodeType::Lens, lengths, &mut table[..], 10,'
        New = 'CodeType::Lens, lengths, &mut table[..], 10 + 0,'
        Failure = $null
    },
    @{
        Name = 'wrong-literal-caller-root'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_tables.rs'
        Old = 'CodeType::Lens, lengths, &mut table[..], 10,'
        New = 'CodeType::Lens, lengths, &mut table[..], 9,'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'equivalent-distance-caller-root'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_tables.rs'
        Old = 'CodeType::Dists, lengths, &mut table[..], 9,'
        New = 'CodeType::Dists, lengths, &mut table[..], 9 + 0,'
        Failure = $null
    },
    @{
        Name = 'wrong-distance-caller-root'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_tables.rs'
        Old = 'CodeType::Dists, lengths, &mut table[..], 9,'
        New = 'CodeType::Dists, lengths, &mut table[..], 10,'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-literal-caller-alphabet'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_tables.rs'
        Old = 'CodeType::Lens, lengths,'
        New = 'CodeType::Dists, lengths,'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-distance-caller-alphabet'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_tables.rs'
        Old = 'CodeType::Dists, lengths,'
        New = 'CodeType::Lens, lengths,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'weak-literal-caller-cardinality'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_tables.rs'
        Old = 'requires lengths.len() <= 286,'
        New = 'requires lengths.len() <= 288,'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'weak-distance-caller-cardinality'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_tables.rs'
        Old = 'requires lengths.len() <= 30,'
        New = 'requires lengths.len() <= 32,'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'missing-native-dynamic-capacity-guarantee'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = '==> !matches!(result, InflateTable::EnoughIsNotEnough),'
        New = '==> true,'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'zlib-rs\src\inflate\inftrees\dynamic_tables.rs'
    },
    @{
        Name = 'equivalent-tight-literal-extent'
        File = 'specs\capacity_bound.rs'
        Old = 'extent >= 1332'
        New = 'extent >= 1332 + 0'
        Failure = $null
    },
    @{
        Name = 'wrong-tight-literal-extent'
        File = 'specs\capacity_bound.rs'
        Old = 'extent >= 1332'
        New = 'extent >= 1331'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\capacity_bound.rs'
    },
    @{
        Name = 'equivalent-tight-distance-extent'
        File = 'specs\capacity_bound.rs'
        Old = 'extent >= 592'
        New = 'extent >= 592 + 0'
        Failure = $null
    },
    @{
        Name = 'wrong-tight-distance-extent'
        File = 'specs\capacity_bound.rs'
        Old = 'extent >= 592'
        New = 'extent >= 591'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\capacity_bound.rs'
    },
    @{
        Name = 'equivalent-tight-literal-cardinality'
        File = 'specs\capacity_bound.rs'
        Old = 'lengths.len() <= 286'
        New = 'lengths.len() < 287'
        Failure = $null
    },
    @{
        Name = 'weak-tight-literal-cardinality'
        File = 'specs\capacity_bound.rs'
        Old = 'lengths.len() <= 286'
        New = 'lengths.len() <= 288'
        Failure = 'precondition not satisfied'
        DiagnosticFile = 'proofs\capacity_bound.rs'
    },
    @{
        Name = 'equivalent-tight-distance-cardinality'
        File = 'specs\capacity_bound.rs'
        Old = 'lengths.len() <= 30'
        New = 'lengths.len() < 31'
        Failure = $null
    },
    @{
        Name = 'weak-tight-distance-cardinality'
        File = 'specs\capacity_bound.rs'
        Old = 'lengths.len() <= 30'
        New = 'lengths.len() <= 32'
        Failure = 'precondition not satisfied'
        DiagnosticFile = 'proofs\capacity_bound.rs'
    },
    @{
        Name = 'wrong-tight-literal-root'
        File = 'specs\capacity_bound.rs'
        Old = 'requested == 10'
        New = 'requested == 11'
        Failure = 'precondition not satisfied'
        DiagnosticFile = 'proofs\capacity_bound.rs'
    },
    @{
        Name = 'wrong-tight-distance-root'
        File = 'specs\capacity_bound.rs'
        Old = 'requested == 9'
        New = 'requested == 10'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\capacity_bound.rs'
    },
    @{
        Name = 'false-native-literal-root-guarantee'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = '((matches!(codetype, CodeType::Lens) && bits == 10 && lens.len() <= 286)'
        New = '((matches!(codetype, CodeType::Lens) && bits == 11 && lens.len() <= 286)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-native-distance-root-guarantee'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = '|| (matches!(codetype, CodeType::Dists) && bits == 9 && lens.len() <= 30))'
        New = '|| (matches!(codetype, CodeType::Dists) && bits == 10 && lens.len() <= 30))'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-bound-rounding'
        File = 'specs\capacity_bound.rs'
        Old = '(available + size - 1) / size'
        New = '(available + size - 1 + 0) / size'
        Failure = $null
    },
    @{
        Name = 'wrong-bound-rounding-offset'
        File = 'specs\capacity_bound.rs'
        Old = '(available + size - 1) / size'
        New = '(available + size - 2) / size'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\capacity_bound.rs'
    },
    @{
        Name = 'equivalent-bound-slack'
        File = 'specs\capacity_bound.rs'
        Old = 'rounded(available, size) * size - available'
        New = 'rounded(available, size) * size - available + 0'
        Failure = $null
    },
    @{
        Name = 'wrong-bound-slack-debit'
        File = 'specs\capacity_bound.rs'
        Old = 'rounded(available, size) * size - available'
        New = 'rounded(available, size) * size - available - 1'
        Failure = 'requires not satisfied'
        DiagnosticFile = 'proofs\capacity_bound.rs'
    },
    @{
        Name = 'equivalent-bound-tail-domain'
        File = 'specs\capacity_bound.rs'
        Old = 'if 1 <= root < depth <= 15 {'
        New = 'if 1 <= root && root + 1 <= depth <= 15 {'
        Failure = $null
    },
    @{
        Name = 'missing-bound-terminal-state'
        File = 'specs\capacity_bound.rs'
        Old = 'if 1 <= root < depth <= 15 {'
        New = 'if 1 <= root < depth < 15 {'
        Failure = 'assertion failed'
        DiagnosticFile = 'proofs\capacity_bound.rs'
    },
    @{
        Name = 'equivalent-bound-terminal-gap'
        File = 'specs\capacity_bound.rs'
        Old = '- size - (15 - depth)) as nat)'
        New = '- size - (15 - depth) + 0) as nat)'
        Failure = $null
    },
    @{
        Name = 'wrong-bound-tail-ceiling'
        File = 'specs\capacity_bound.rs'
        Old = 'h::capacity((15 - root) as nat)'
        New = 'h::capacity((14 - root) as nat)'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\capacity_bound.rs'
    },
    @{
        Name = 'wrong-bound-depth-gap'
        File = 'specs\capacity_bound.rs'
        Old = '- size - (15 - depth)) as nat)'
        New = '- size - (16 - depth)) as nat)'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\capacity_bound.rs'
    },
    @{
        Name = 'weak-bound-even-frontier'
        File = 'proofs\capacity_bound.rs'
        Old = 'requires 1 <= root <= 14, available % 2 == 0,'
        New = 'requires 1 <= root <= 14,'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'weak-bound-short-leaf-budget'
        File = 'proofs\capacity_bound.rs'
        Old = 'h::before(counts, 16) <= bound, 1 <= root <= 14,'
        New = 'h::before(counts, 16) <= bound + 1, 1 <= root <= 14,'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-bound-literal-maximum'
        File = 'proofs\capacity_bound.rs'
        Old = 'ensures cost::forest(counts, root, 1, 2) <= if root == 10 { 308int } else { 80int },'
        New = 'ensures cost::forest(counts, root, 1, 2) <= if root == 10 { 307int } else { 80int },'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-bound-distance-maximum'
        File = 'proofs\capacity_bound.rs'
        Old = 'ensures cost::forest(counts, root, 1, 2) <= if root == 10 { 308int } else { 80int },'
        New = 'ensures cost::forest(counts, root, 1, 2) <= if root == 10 { 308int } else { 79int },'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'weak-bound-literal-cardinality'
        File = 'proofs\capacity_bound.rs'
        Old = "(requested == 10 && lengths.len() <= 286) || (requested == 9 && lengths.len() <= 30),`n    ensures ({"
        New = "(requested == 10 && lengths.len() <= 287) || (requested == 9 && lengths.len() <= 30),`n    ensures ({"
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'weak-bound-distance-cardinality'
        File = 'proofs\capacity_bound.rs'
        Old = "(requested == 10 && lengths.len() <= 286) || (requested == 9 && lengths.len() <= 30),`n    ensures ({"
        New = "(requested == 10 && lengths.len() <= 286) || (requested == 9 && lengths.len() <= 31),`n    ensures ({"
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'weak-bound-candidate-freshness'
        File = 'proofs\capacity_bound.rs'
        Old = "regions[key] == None, opening.position == processed,`n        crate::constructor_pages_specs::first_opening(lengths, work, root, key, opening),`n        crate::page_source_specs::valid_window(lengths, counts, root, max, key, width, opening),`n    ensures used + h::capacity(width) <= if requested == 10"
        New = "regions[key] == None, opening.position <= processed,`n        crate::constructor_pages_specs::first_opening(lengths, work, root, key, opening),`n        crate::page_source_specs::valid_window(lengths, counts, root, max, key, width, opening),`n    ensures used + h::capacity(width) <= if requested == 10"
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'paired-bound-ceiling-translation'
        File = 'specs\capacity_bound.rs'
        Old = '(available + size - 1) / size'
        New = '(available + size) / size'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\capacity_bound.rs'
        Additional = @(@{
            File = 'specs\closing_cost.rs'
            Old = '(((available + capacity - 1) / capacity'
            New = '(((available + capacity) / capacity'
        }, @{
            File = 'specs\closing_cost.rs'
            Old = '(((available - leaves) as nat + capacity - 1) / capacity)'
            New = '(((available - leaves) as nat + capacity) / capacity)'
        })
    },
    @{
        Name = 'paired-bound-short-horizon'
        File = 'specs\capacity_bound.rs'
        Old = 'h::capacity((15 - root) as nat)'
        New = 'h::capacity((14 - root) as nat)'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\capacity_bound.rs'
        Additional = @(@{
            File = 'specs\closing_cost.rs'
            Old = 'available * h::capacity((15 - depth) as nat)'
            New = 'available * h::capacity((14 - depth) as nat)'
        })
    },
    @{
        Name = 'equivalent-group-selected-depth'
        File = 'specs\group_closing.rs'
        Old = '&& depth == root + pages::opening_width('
        New = '&& depth == 0 + root + pages::opening_width('
        Failure = $null
    },
    @{
        Name = 'wrong-group-selected-depth'
        File = 'specs\group_closing.rs'
        Old = '&& depth == root + pages::opening_width('
        New = '&& depth == 1 + root + pages::opening_width('
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\group_closing.rs'
    },
    @{
        Name = 'missing-group-first-source'
        File = 'specs\group_closing.rs'
        Old = 'histogram::first_group(counts, root, max, position)'
        New = 'true'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\group_closing.rs'
    },
    @{
        Name = 'equivalent-group-count-base'
        File = 'specs\group_closing.rs'
        Old = 'if processed == 0 { 0 }'
        New = 'if processed < 1 { 0 }'
        Failure = $null
    },
    @{
        Name = 'wrong-group-count-base'
        File = 'specs\group_closing.rs'
        Old = 'if processed == 0 { 0 }'
        New = 'if processed == 0 { 1 }'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\group_closing.rs'
    },
    @{
        Name = 'equivalent-group-count-increment'
        File = 'specs\group_closing.rs'
        Old = '{ 1nat } else { 0nat }'
        New = '{ 0nat + 1nat } else { 0nat }'
        Failure = $null
    },
    @{
        Name = 'wrong-group-count-increment'
        File = 'specs\group_closing.rs'
        Old = '{ 1nat } else { 0nat }'
        New = '{ 2nat } else { 0nat }'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\group_closing.rs'
    },
    @{
        Name = 'equivalent-group-weight-threshold'
        File = 'specs\group_closing.rs'
        Old = 'if depth > root {'
        New = 'if depth >= root + 1 {'
        Failure = $null
    },
    @{
        Name = 'wrong-group-weight-threshold'
        File = 'specs\group_closing.rs'
        Old = 'if depth > root {'
        New = 'if depth > root + 1 {'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\group_closing.rs'
    },
    @{
        Name = 'wrong-group-weight-shift'
        File = 'specs\group_closing.rs'
        Old = 'h::capacity((depth - root) as nat)'
        New = 'h::capacity((depth + 1 - root) as nat)'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\group_closing.rs'
    },
    @{
        Name = 'equivalent-group-weight-suffix'
        File = 'specs\group_closing.rs'
        Old = 'depth == 0 || depth >= 16'
        New = 'depth == 0 || depth > 15'
        Failure = $null
    },
    @{
        Name = 'wrong-group-weight-terminal'
        File = 'specs\group_closing.rs'
        Old = 'depth == 0 || depth >= 16'
        New = 'depth == 0 || depth >= 15'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\group_closing.rs'
    },
    @{
        Name = 'equivalent-group-window-nonstrict'
        File = 'proofs\group_closing.rs'
        Old = '==> histogram::root_key(counts, root, first) < histogram::root_key(counts, root, second),'
        New = '==> histogram::root_key(counts, root, first) <= histogram::root_key(counts, root, second),'
        Failure = $null
    },
    @{
        Name = 'closed-group-window-upper'
        File = 'proofs\group_closing.rs'
        Old = '==> lower <= histogram::root_key(counts, root, position) < upper,'
        New = '==> lower <= histogram::root_key(counts, root, position) <= upper,'
        Failure = 'assertion failed'
    },
    @{
        Name = 'missing-group-certificate-initial-budget'
        File = 'proofs\group_closing.rs'
        Old = '&& upper(1, 2, remaining).unwrap() <= child_limit,'
        New = '&& true,'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'missing-group-root-budget'
        File = 'proofs\group_closing.rs'
        Old = 'h::capacity(root) + child_limit <= limit,'
        New = 'child_limit <= limit,'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'equivalent-paired-group-histogram-weight'
        File = 'specs\group_closing.rs'
        Old = '* h::capacity((depth - root) as nat)'
        New = '* (h::capacity((depth - root) as nat) + 0)'
        Failure = $null
        Additional = @(@{
            File = 'specs\histogram_cost.rs'
            Old = 'source_length(counts, position), root, max)) as nat'
            New = 'source_length(counts, position), root, max)) as nat + 0'
        })
    },
    @{
        Name = 'paired-wrong-group-histogram-weight'
        File = 'specs\group_closing.rs'
        Old = '* h::capacity((depth - root) as nat)'
        New = '* (h::capacity((depth - root) as nat) + 1)'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\group_closing.rs'
        Additional = @(@{
            File = 'specs\histogram_cost.rs'
            Old = 'source_length(counts, position), root, max)) as nat'
            New = 'source_length(counts, position), root, max)) as nat + 1'
        })
    },
    @{
        Name = 'equivalent-closing-state-budget'
        File = 'specs\closing_cost.rs'
        Old = 'available <= remaining <= bound'
        New = 'available <= remaining && remaining < bound + 1'
        Failure = $null
    },
    @{
        Name = 'wrong-closing-state-frontier'
        File = 'specs\closing_cost.rs'
        Old = 'available <= remaining <= bound'
        New = 'available < remaining <= bound'
        Failure = 'assertion failed'
        DiagnosticFile = 'proofs\closing_cost.rs'
    },
    @{
        Name = 'equivalent-closing-edge-consumption'
        File = 'specs\closing_cost.rs'
        Old = '&& state(bound, depth + 1, 2 * (available - leaves) as nat, (remaining - leaves) as nat)'
        New = '&& state(bound, depth + 1, 2 * (available - leaves) as nat, (remaining + 0 - leaves) as nat)'
        Failure = $null
    },
    @{
        Name = 'wrong-closing-edge-consumption'
        File = 'specs\closing_cost.rs'
        Old = '&& state(bound, depth + 1, 2 * (available - leaves) as nat, (remaining - leaves) as nat)'
        New = '&& state(bound, depth + 1, 2 * (available - leaves) as nat, remaining)'
        Failure = 'assertion failed'
        DiagnosticFile = 'proofs\closing_cost.rs'
    },
    @{
        Name = 'wrong-closing-edge-doubling'
        File = 'specs\closing_cost.rs'
        Old = '&& state(bound, depth + 1, 2 * (available - leaves) as nat, (remaining - leaves) as nat)'
        New = '&& state(bound, depth + 1, 1 * (available - leaves) as nat, (remaining - leaves) as nat)'
        Failure = 'assertion failed'
        DiagnosticFile = 'proofs\closing_cost.rs'
    },
    @{
        Name = 'equivalent-closing-rounding'
        File = 'specs\closing_cost.rs'
        Old = 'available + capacity - 1'
        New = 'available - 1 + capacity'
        Failure = $null
    },
    @{
        Name = 'wrong-closing-rounding'
        File = 'specs\closing_cost.rs'
        Old = 'available + capacity - 1'
        New = 'available + capacity'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\closing_cost.rs'
    },
    @{
        Name = 'equivalent-closing-cell-weight'
        File = 'specs\closing_cost.rs'
        Old = ')) * capacity) as nat'
        New = ')) * (capacity + 0)) as nat'
        Failure = $null
    },
    @{
        Name = 'wrong-closing-cell-weight'
        File = 'specs\closing_cost.rs'
        Old = ')) * capacity) as nat'
        New = ')) * (capacity + 1)) as nat'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\closing_cost.rs'
    },
    @{
        Name = 'equivalent-bellman-edge-budget'
        File = 'specs\closing_cost.rs'
        Old = 'closing(root, depth, available, leaves) + next <= value'
        New = 'closing(root, depth, available, leaves) + next < value + 1'
        Failure = $null
    },
    @{
        Name = 'weak-bellman-missing-child'
        File = 'specs\closing_cost.rs'
        Old = 'None => false,'
        New = 'None => true,'
        Failure = 'assertion failed'
        DiagnosticFile = 'proofs\closing_cost.rs'
    },
    @{
        Name = 'missing-bellman-edge-charge'
        File = 'specs\closing_cost.rs'
        Old = 'closing(root, depth, available, leaves) + next <= value'
        New = 'next <= value'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\closing_cost.rs'
    },
    @{
        Name = 'missing-bellman-terminal-charge'
        File = 'specs\closing_cost.rs'
        Old = 'closing(root, depth, available, available) <= value'
        New = '0 <= value'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\closing_cost.rs'
    },
    @{
        Name = 'equivalent-paired-closing-histogram-weight'
        File = 'specs\closing_cost.rs'
        Old = ')) * capacity) as nat'
        New = ')) * (capacity + 0)) as nat'
        Failure = $null
        Additional = @(@{
            File = 'specs\histogram_cost.rs'
            Old = 'source_length(counts, position), root, max)) as nat'
            New = 'source_length(counts, position), root, max)) as nat + 0'
        })
    },
    @{
        Name = 'paired-wrong-closing-histogram-weight'
        File = 'specs\closing_cost.rs'
        Old = ')) * capacity) as nat'
        New = ')) * (capacity + 1)) as nat'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\closing_cost.rs'
        Additional = @(@{
            File = 'specs\histogram_cost.rs'
            Old = 'source_length(counts, position), root, max)) as nat'
            New = 'source_length(counts, position), root, max)) as nat + 1'
        })
    },
    @{
        Name = 'equivalent-histogram-bucket-end'
        File = 'specs\histogram_cost.rs'
        Old = 'h::before(counts, level) <= position < h::before(counts, level + 1)'
        New = 'h::before(counts, level) <= position && position + 1 <= h::before(counts, level + 1)'
        Failure = $null
    },
    @{
        Name = 'shifted-histogram-bucket-start'
        File = 'specs\histogram_cost.rs'
        Old = 'h::before(counts, level) <= position < h::before(counts, level + 1)'
        New = 'h::before(counts, level) <= position + 1 <= h::before(counts, level + 1)'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\histogram_cost.rs'
    },
    @{
        Name = 'overlapping-histogram-buckets'
        File = 'specs\histogram_cost.rs'
        Old = 'position < h::before(counts, level + 1)'
        New = 'position <= h::before(counts, level + 1)'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\histogram_cost.rs'
    },
    @{
        Name = 'equivalent-histogram-root-key'
        File = 'specs\histogram_cost.rs'
        Old = 'h::capacity((32 - root) as nat)'
        New = 'h::capacity((32 + 0 - root) as nat)'
        Failure = $null
    },
    @{
        Name = 'wrong-histogram-root-key'
        File = 'specs\histogram_cost.rs'
        Old = 'h::capacity((32 - root) as nat)'
        New = 'h::capacity((33 - root) as nat)'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\histogram_cost.rs'
    },
    @{
        Name = 'equivalent-histogram-first-group'
        File = 'specs\histogram_cost.rs'
        Old = 'earlier < position && root < source_length'
        New = 'earlier + 1 <= position && root < source_length'
        Failure = $null
    },
    @{
        Name = 'wrong-histogram-first-group'
        File = 'specs\histogram_cost.rs'
        Old = 'earlier < position && root < source_length'
        New = 'earlier <= position && root < source_length'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\histogram_cost.rs'
    },
    @{
        Name = 'missing-histogram-first-group'
        File = 'specs\histogram_cost.rs'
        Old = '!= root_key(counts, root, position)'
        New = '!= root_key(counts, root, position) || true'
        Failure = 'assertion failed'
        DiagnosticFile = 'proofs\histogram_cost.rs'
    },
    @{
        Name = 'equivalent-histogram-cell-charge'
        File = 'specs\histogram_cost.rs'
        Old = 'source_length(counts, position), root, max)) as nat'
        New = 'source_length(counts, position), root, max)) as nat + 0'
        Failure = $null
    },
    @{
        Name = 'wrong-histogram-cell-charge'
        File = 'specs\histogram_cost.rs'
        Old = 'source_length(counts, position), root, max)) as nat'
        New = 'source_length(counts, position), root, max)) as nat + 1'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\histogram_cost.rs'
    },
    @{
        Name = 'equivalent-histogram-sum-base'
        File = 'specs\histogram_cost.rs'
        Old = 'if processed == 0 { 0 }'
        New = 'if processed < 1 { 0 }'
        Failure = $null
    },
    @{
        Name = 'wrong-histogram-sum-base'
        File = 'specs\histogram_cost.rs'
        Old = 'if processed == 0 { 0 }'
        New = 'if processed == 0 { 1 }'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\histogram_cost.rs'
    },
    @{
        Name = 'equivalent-histogram-enumeration-frontier'
        File = 'specs\histogram_cost.rs'
        Old = 'available <= remaining'
        New = 'available < remaining + 1'
        Failure = $null
    },
    @{
        Name = 'wrong-histogram-enumeration-frontier'
        File = 'specs\histogram_cost.rs'
        Old = 'available <= remaining'
        New = 'available < remaining'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\histogram_cost.rs'
    },
    @{
        Name = 'wrong-histogram-enumeration-consumption'
        File = 'specs\histogram_cost.rs'
        Old = '(remaining - counts[depth as int]) as nat'
        New = 'remaining'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\histogram_cost.rs'
    },
    @{
        Name = 'wrong-histogram-enumeration-doubling'
        File = 'specs\histogram_cost.rs'
        Old = '2 * (available - counts[depth as int]) as nat'
        New = '1 * (available - counts[depth as int]) as nat'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\histogram_cost.rs'
    },
    @{
        Name = 'weak-histogram-enumeration-terminal'
        File = 'specs\histogram_cost.rs'
        Old = 'remaining == counts[depth as int]'
        New = 'remaining >= counts[depth as int]'
        Failure = 'assertion failed'
        DiagnosticFile = 'proofs\histogram_cost.rs'
    },
    @{
        Name = 'equivalent-histogram-root-cardinality'
        File = 'proofs\histogram_cost.rs'
        Old = 'lengths.len() <= bound < h::capacity(requested)'
        New = 'lengths.len() <= bound && bound + 1 <= h::capacity(requested)'
        Failure = $null
    },
    @{
        Name = 'missing-histogram-root-cardinality'
        File = 'proofs\histogram_cost.rs'
        Old = 'lengths.len() <= bound < h::capacity(requested)'
        New = 'lengths.len() <= bound'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-paired-histogram-source-cost'
        File = 'specs\histogram_cost.rs'
        Old = 'source_length(counts, position), root, max)) as nat'
        New = 'source_length(counts, position), root, max)) as nat + 0'
        Failure = $null
        Additional = @(@{
            File = 'specs\constructor_cost.rs'
            Old = 'as nat, root, max)) as nat'
            New = 'as nat, root, max)) as nat + 0'
        })
    },
    @{
        Name = 'paired-wrong-histogram-source-cost'
        File = 'specs\histogram_cost.rs'
        Old = 'source_length(counts, position), root, max)) as nat'
        New = 'source_length(counts, position), root, max)) as nat + 1'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\constructor_cost.rs'
        Additional = @(@{
            File = 'specs\constructor_cost.rs'
            Old = 'as nat, root, max)) as nat'
            New = 'as nat, root, max)) as nat + 1'
        })
    },
    @{
        Name = 'equivalent-canonical-source-cell-cost'
        File = 'specs\constructor_cost.rs'
        Old = 'as nat, root, max)) as nat'
        New = 'as nat, root, max)) as nat + 0'
        Failure = $null
    },
    @{
        Name = 'wrong-canonical-source-cell-cost'
        File = 'specs\constructor_cost.rs'
        Old = 'as nat, root, max)) as nat'
        New = 'as nat, root, max)) as nat + 1'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\constructor_cost.rs'
    },
    @{
        Name = 'equivalent-canonical-prefix-base'
        File = 'specs\constructor_cost.rs'
        Old = 'if processed == 0 { 0 }'
        New = 'if processed < 1 { 0 }'
        Failure = $null
    },
    @{
        Name = 'wrong-canonical-prefix-base'
        File = 'specs\constructor_cost.rs'
        Old = 'if processed == 0 { 0 }'
        New = 'if processed == 0 { 1 }'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\constructor_cost.rs'
    },
    @{
        Name = 'equivalent-canonical-candidate-boundary'
        File = 'specs\constructor_cost.rs'
        Old = 'root, max, position + 1)'
        New = 'root, max, 1 + position)'
        Failure = $null
    },
    @{
        Name = 'missing-canonical-rejected-candidate'
        File = 'specs\constructor_cost.rs'
        Old = 'root, max, position + 1)'
        New = 'root, max, position)'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\constructor_cost.rs'
    },
    @{
        Name = 'missing-canonical-root-cost'
        File = 'specs\constructor_cost.rs'
        Old = 'h::capacity(root) as nat + prefix_cost'
        New = '0nat + prefix_cost'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\constructor_cost.rs'
    },
    @{
        Name = 'missing-canonical-cost-firstness'
        File = 'specs\constructor_cost.rs'
        Old = 'if first_source(lengths, original, work, root, max, position) {'
        New = 'if position < work.len() && work[position as int] < lengths.len() && root < lengths[work[position as int] as int] {'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\constructor_cost.rs'
    },
    @{
        Name = 'equivalent-canonical-cost-frontier'
        File = 'specs\constructor_cost.rs'
        Old = '&& opening.position < processed,'
        New = '&& opening.position + 1 <= processed,'
        Failure = $null
    },
    @{
        Name = 'weak-canonical-cost-frontier'
        File = 'specs\constructor_cost.rs'
        Old = '&& opening.position < processed,'
        New = '&& opening.position <= processed,'
        Failure = 'assertion failed'
        DiagnosticFile = 'proofs\constructor_cost.rs'
    },
    @{
        Name = 'equivalent-paired-physical-source-cost'
        File = 'specs\constructor_cost.rs'
        Old = 'as nat, root, max)) as nat'
        New = 'as nat, root, max)) as nat + 0'
        Failure = $null
        Additional = @(@{
            File = 'specs\table_pages.rs'
            Old = 'Some(page) => h::capacity(page.width)'
            New = 'Some(page) => h::capacity(page.width) + 0'
        })
    },
    @{
        Name = 'paired-wrong-physical-source-cost'
        File = 'specs\constructor_cost.rs'
        Old = 'as nat, root, max)) as nat'
        New = 'as nat, root, max)) as nat + 1'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\constructor_cost.rs'
        Additional = @(@{
            File = 'specs\table_pages.rs'
            Old = 'Some(page) => h::capacity(page.width)'
            New = 'Some(page) => h::capacity(page.width) + 1'
        })
    },
    @{
        Name = 'equivalent-canonical-opening-population'
        File = 'specs\constructor_pages.rs'
        Old = 'if level == 0 { 0u16 }'
        New = 'if level < 1 { 0u16 }'
        Failure = $null
    },
    @{
        Name = 'wrong-canonical-opening-population'
        File = 'specs\constructor_pages.rs'
        Old = 'if level == 0 { 0u16 }'
        New = 'if level == 0 { 1u16 }'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\constructor_pages.rs'
    },
    @{
        Name = 'equivalent-canonical-opening-start'
        File = 'specs\constructor_pages.rs'
        Old = '(length - root) as nat'
        New = '((length - root) as nat + 0)'
        Failure = $null
    },
    @{
        Name = 'wrong-canonical-opening-start'
        File = 'specs\constructor_pages.rs'
        Old = '(length - root) as nat'
        New = '((length - root) as nat + 1)'
        Failure = 'assertion failed'
        DiagnosticFile = 'proofs\constructor_pages.rs'
    },
    @{
        Name = 'equivalent-canonical-opening-width'
        File = 'specs\constructor_pages.rs'
        Old = 'as nat, root, max, width)'
        New = 'as nat, root, max, width + 0)'
        Failure = $null
    },
    @{
        Name = 'wrong-canonical-opening-width'
        File = 'specs\constructor_pages.rs'
        Old = 'as nat, root, max, width)'
        New = 'as nat, root, max, width + 1)'
        Failure = 'assertion failed'
        DiagnosticFile = 'proofs\constructor_pages.rs'
    },
    @{
        Name = 'equivalent-first-opening-bound'
        File = 'specs\constructor_pages.rs'
        Old = '0 <= position < opening.position'
        New = '0 <= position && position + 1 <= opening.position'
        Failure = $null
    },
    @{
        Name = 'wrong-first-opening-bound'
        File = 'specs\constructor_pages.rs'
        Old = '0 <= position < opening.position'
        New = '0 <= position <= opening.position'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\constructor_table.rs'
    },
    @{
        Name = 'missing-first-opening-predecessor'
        File = 'specs\constructor_pages.rs'
        Old = '                    % h::capacity(root) != key'
        New = '                    % h::capacity(root) != key || true'
        Failure = 'assertion failed'
        DiagnosticFile = 'proofs\constructor_pages.rs'
    },
    @{
        Name = 'equivalent-first-opening-ledger'
        File = 'specs\constructor_pages.rs'
        Old = 'Some(opening) => first_opening(lengths, work, root, key, opening),'
        New = 'Some(opening) => true && first_opening(lengths, work, root, key, opening),'
        Failure = $null
    },
    @{
        Name = 'missing-first-opening-ledger'
        File = 'specs\constructor_pages.rs'
        Old = 'Some(opening) => first_opening(lengths, work, root, key, opening),'
        New = 'Some(opening) => true,'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\constructor_pages.rs'
    },
    @{
        Name = 'wrong-first-opening-root-key'
        File = 'specs\constructor_pages.rs'
        Old = '% h::capacity(root) == key'
        New = '% h::capacity(root) == key + 1'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\constructor_table.rs'
    },
    @{
        Name = 'equivalent-general-opening-ledger-key'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'let next_openings = openings.update(key, Some(opening));'
        New = 'let next_openings = openings.update(key + 0, Some(opening));'
        Failure = $null
    },
    @{
        Name = 'wrong-general-opening-ledger-key'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'let next_openings = openings.update(key, Some(opening));'
        New = 'let next_openings = openings.update(0, Some(opening));'
        Failure = 'assertion failed'
        DiagnosticFile = 'zlib-rs\src\inflate\inftrees.rs'
    },
    @{
        Name = 'equivalent-general-constructor-return'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = '/* set return parameters */'
        New = 'let root = root + 0; /* set return parameters */'
        Failure = $null
    },
    @{
        Name = 'false-general-constructor-capacity-refusal'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = '/* set return parameters */'
        New = 'if root < max { return InflateTable::EnoughIsNotEnough; } /* set return parameters */'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-paired-general-capacity-result'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = '/* set return parameters */'
        New = 'let root = root + 0; /* set return parameters */'
        Failure = $null
        Additional = @(@{
            File = 'specs\constructor_table.rs'
            Old = '|| exists|witness: Refusal| #[trigger] refused(alphabet, lengths,'
            New = '|| false || exists|witness: Refusal| #[trigger] refused(alphabet, lengths,'
        })
    },
    @{
        Name = 'paired-false-general-capacity-result'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = '/* set return parameters */'
        New = 'if root < max { return InflateTable::EnoughIsNotEnough; } /* set return parameters */'
        Failure = 'assertion failed'
        DiagnosticFile = 'proofs\constructor_table.rs'
        Additional = @(@{
            File = 'specs\constructor_table.rs'
            Old = '|| exists|witness: Refusal| #[trigger] refused(alphabet, lengths,'
            New = '|| true || exists|witness: Refusal| #[trigger] refused(alphabet, lengths,'
        })
    },
    @{
        Name = 'missing-general-refusal-candidate-extent'
        File = 'specs\constructor_table.rs'
        Old = '&& witness.used + h::capacity(witness.width) <= original.len()'
        New = '&& true'
        Failure = 'assertion failed'
        DiagnosticFile = 'proofs\constructor_table.rs'
    },
    @{
        Name = 'equivalent-general-constructor-link-key'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = '                huff & mask,'
        New = '                (huff & mask) + 0,'
        Failure = $null
    },
    @{
        Name = 'wrong-general-constructor-link-key'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = '                huff & mask,'
        New = '                0,'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-general-constructor-drop'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'drop_ = root;'
        New = 'drop_ = root + 0;'
        Failure = $null
    },
    @{
        Name = 'wrong-general-constructor-drop'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'drop_ = root;'
        New = 'drop_ = 0;'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'omitted-general-constructor-page'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'if len > root && (huff & mask) != low {'
        New = 'if false && len > root && (huff & mask) != low {'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'equivalent-general-constructor-active-key'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'low = huff & mask;'
        New = 'low = (huff & mask) + 0;'
        Failure = $null
    },
    @{
        Name = 'wrong-general-constructor-active-key'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'low = huff & mask;'
        New = 'low = 0;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-general-constructor-root-mask'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'let mask = layout.used - 1;'
        New = 'let mask = layout.used - 2;'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'equivalent-constructor-progress-root-base'
        File = 'specs\constructor_table.rs'
        Old = 'Some(pages::Page { base: 0, width: root })'
        New = 'Some(pages::Page { base: 0int + 0, width: root })'
        Failure = $null
    },
    @{
        Name = 'wrong-constructor-progress-root-base'
        File = 'specs\constructor_table.rs'
        Old = 'Some(pages::Page { base: 0, width: root })'
        New = 'Some(pages::Page { base: 1, width: root })'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\constructor_table.rs'
    },
    @{
        Name = 'equivalent-constructor-progress-residual-bits'
        File = 'specs\constructor_table.rs'
        Old = 'else { (lengths[symbol] - root) as nat }'
        New = 'else { (lengths[symbol] - root + 0) as nat }'
        Failure = $null
    },
    @{
        Name = 'wrong-constructor-progress-residual-bits'
        File = 'specs\constructor_table.rs'
        Old = 'else { (lengths[symbol] - root) as nat }'
        New = 'else { lengths[symbol] as nat }'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\constructor_table.rs'
    },
    @{
        Name = 'equivalent-constructor-progress-child-lookup'
        File = 'specs\constructor_table.rs'
        Old = 'Some(page) => page.base + ((word as int) / h::capacity(root)) % h::capacity(page.width),'
        New = 'Some(page) => page.base + (((word as int) / h::capacity(root)) % h::capacity(page.width)) + 0,'
        Failure = $null
    },
    @{
        Name = 'wrong-constructor-progress-child-lookup'
        File = 'specs\constructor_table.rs'
        Old = 'Some(page) => page.base + ((word as int) / h::capacity(root)) % h::capacity(page.width),'
        New = 'Some(page) => page.base + (word as int) % h::capacity(page.width),'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\constructor_table.rs'
    },
    @{
        Name = 'equivalent-constructor-progress-lookup-drop'
        File = 'specs\constructor_table.rs'
        Old = 'match lookup_page(root, regions, word) { Some(_) => root, None => 0 }'
        New = 'match lookup_page(root, regions, word) { Some(_) => root + 0, None => 0 }'
        Failure = $null
    },
    @{
        Name = 'wrong-constructor-progress-lookup-drop'
        File = 'specs\constructor_table.rs'
        Old = 'match lookup_page(root, regions, word) { Some(_) => root, None => 0 }'
        New = 'match lookup_page(root, regions, word) { Some(_) => 0, None => 0 }'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\constructor_table.rs'
    },
    @{
        Name = 'equivalent-constructor-progress-frame'
        File = 'specs\constructor_table.rs'
        Old = '} else { codes[index] == original[index] }'
        New = '} else { original[index] == codes[index] }'
        Failure = $null
    },
    @{
        Name = 'missing-constructor-progress-frame'
        File = 'specs\constructor_table.rs'
        Old = '} else { codes[index] == original[index] }'
        New = '} else { true }'
        Failure = 'assertion failed'
        DiagnosticFile = 'proofs\constructor_table.rs'
    },
    @{
        Name = 'missing-constructor-progress-leaf'
        File = 'specs\constructor_table.rs'
        Old = 'written(alphabet, lengths, work, processed, root, regions, index, codes[index])'
        New = 'true'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\constructor_table.rs'
    },
    @{
        Name = 'wrong-constructor-progress-link-width'
        File = 'specs\constructor_table.rs'
        Old = 'page.base as nat, page.width,'
        New = 'page.base as nat, page.width + 1,'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\constructor_table.rs'
    },
    @{
        Name = 'equivalent-constructor-opening-epoch'
        File = 'specs\constructor_pages.rs'
        Old = 'opening.position <= epoch'
        New = 'epoch >= opening.position'
        Failure = $null
    },
    @{
        Name = 'missing-constructor-opening-epoch'
        File = 'specs\constructor_pages.rs'
        Old = '&& opening.position <= epoch'
        New = '&& true'
        Failure = 'assertion failed'
        DiagnosticFile = 'proofs\constructor_pages.rs'
    },
    @{
        Name = 'missing-constructor-opening-work-join'
        File = 'specs\constructor_pages.rs'
        Old = '&& work[opening.position as int] as int == opening.symbol'
        New = '&& true'
        Failure = 'assertion failed'
        DiagnosticFile = 'proofs\constructor_pages.rs'
    },
    @{
        Name = 'undersized-constructor-linked-backing'
        File = 'specs\constructor_pages.rs'
        Old = 'else { h::capacity(root) + h::capacity(max) }'
        New = 'else { h::capacity(max) }'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\constructor_pages.rs'
    },
    @{
        Name = 'equivalent-constructor-root-region'
        File = 'specs\constructor_pages.rs'
        Old = 'base == 0 && width == root && bits == lengths[symbol]'
        New = 'base == 0 && width == root && bits + 0 == lengths[symbol]'
        Failure = $null
    },
    @{
        Name = 'wrong-constructor-root-region'
        File = 'specs\constructor_pages.rs'
        Old = 'base == 0 && width == root && bits == lengths[symbol]'
        New = 'base == 1 && width == root && bits == lengths[symbol]'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\constructor_pages.rs'
    },
    @{
        Name = 'equivalent-constructor-child-region'
        File = 'specs\constructor_pages.rs'
        Old = 'Some(page) => base == page.base && width == page.width,'
        New = 'Some(page) => base == page.base + 0 && width == page.width,'
        Failure = $null
    },
    @{
        Name = 'wrong-constructor-child-region'
        File = 'specs\constructor_pages.rs'
        Old = 'Some(page) => base == page.base && width == page.width,'
        New = 'Some(page) => base == page.base + 1 && width == page.width,'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\constructor_pages.rs'
    },
    @{
        Name = 'equivalent-opening-wire-key'
        File = 'specs\page_source.rs'
        Old = '&& key == (h::canonical_prefix(lengths, opening.symbol) as int) % h::capacity(root)'
        New = '&& key == (h::canonical_prefix(lengths, opening.symbol) as int) % h::capacity(root) + 0'
        Failure = $null
    },
    @{
        Name = 'wrong-opening-wire-key'
        File = 'specs\page_source.rs'
        Old = '&& key == (h::canonical_prefix(lengths, opening.symbol) as int) % h::capacity(root)'
        New = '&& key == (h::canonical_prefix(lengths, opening.symbol) as int) % h::capacity(root) + 1'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\page_source.rs'
    },
    @{
        Name = 'wrong-opening-cursor-position'
        File = 'specs\page_source.rs'
        Old = '== h::normalized_cursor(original, opening.length, opening.position)'
        New = '== h::normalized_cursor(original, opening.length, opening.position + 1)'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\page_source.rs'
    },
    @{
        Name = 'wrong-opening-population'
        File = 'specs\page_source.rs'
        Old = 'coverage::source_context(lengths, original, opening.remaining,'
        New = 'coverage::source_context(lengths, original, original,'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\page_source.rs'
    },
    @{
        Name = 'false-opening-coverage-width'
        File = 'proofs\page_source.rs'
        Old = 'ensures lengths[symbol] <= root + width,'
        New = 'ensures lengths[symbol] <= width,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-opening-key'
        File = 'proofs\page_source.rs'
        Old = '            2, 3, 1, 1, model::Opening {'
        New = '            2, 3, 0, 1, model::Opening {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-opening-chosen-width'
        File = 'specs\page_source.rs'
        Old = 'root, max, width)'
        New = 'root, max, width + 0)'
        Failure = $null
    },
    @{
        Name = 'equivalent-native-opening-width'
        File = 'zlib-rs\src\inflate\inftrees\layout.rs'
        Old = 'max as nat, prefix as int, final(layout).width as nat,'
        New = 'max as nat, prefix as int, final(layout).width as nat + 0,'
        Failure = $null
    },
    @{
        Name = 'false-native-opening-width'
        File = 'zlib-rs\src\inflate\inftrees\layout.rs'
        Old = 'max as nat, prefix as int, final(layout).width as nat,'
        New = 'max as nat, prefix as int, final(layout).width as nat + 1,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-allocation-source-coverage'
        File = 'zlib-rs\src\inflate\inftrees\layout.rs'
        Old = '==> lengths[symbol] <= final(layout).width + drop),'
        New = '==> lengths[symbol] <= drop + final(layout).width),'
        Failure = $null
    },
    @{
        Name = 'false-allocation-source-coverage'
        File = 'zlib-rs\src\inflate\inftrees\layout.rs'
        Old = '==> lengths[symbol] <= final(layout).width + drop),'
        New = '==> lengths[symbol] <= final(layout).width),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-link-source-coverage'
        File = 'zlib-rs\src\inflate\inftrees\layout.rs'
        Old = '==> lengths[symbol] <= root + final(layout).width),'
        New = '==> lengths[symbol] <= root + final(layout).width + 0),'
        Failure = $null
    },
    @{
        Name = 'false-link-source-coverage'
        File = 'zlib-rs\src\inflate\inftrees\layout.rs'
        Old = '==> lengths[symbol] <= root + final(layout).width),'
        New = '==> lengths[symbol] <= final(layout).width),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-page-cell-cost'
        File = 'specs\table_pages.rs'
        Old = 'Some(page) => h::capacity(page.width)'
        New = 'Some(page) => h::capacity(page.width) + 0'
        Failure = $null
    },
    @{
        Name = 'wrong-page-cell-units'
        File = 'specs\table_pages.rs'
        Old = 'Some(page) => h::capacity(page.width)'
        New = 'Some(page) => 4 * h::capacity(page.width)'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\table_pages.rs'
    },
    @{
        Name = 'wrong-adjacent-page-disjointness'
        File = 'specs\table_pages.rs'
        Old = 'first.base + h::capacity(first.width) <= second.base'
        New = 'first.base + h::capacity(first.width) < second.base'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\table_pages.rs'
    },
    @{
        Name = 'wrong-page-root-slot-count'
        File = 'specs\table_pages.rs'
        Old = 'pages.len() == h::capacity(root)'
        New = 'pages.len() == h::capacity(root) + 1'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\table_pages.rs'
    },
    @{
        Name = 'false-page-global-budget'
        File = 'proofs\table_pages.rs'
        Old = 'h::capacity(root) <= used <= 49152,'
        New = 'h::capacity(root) <= used <= 32768,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-page-update-total'
        File = 'proofs\table_pages.rs'
        Old = '== cells(pages) - cost(pages[key]) + cost(page),'
        New = '== cells(pages) + cost(page),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-page-update-total'
        File = 'proofs\table_pages.rs'
        Old = '== cells(pages) - cost(pages[key]) + cost(page),'
        New = '== cells(pages) + cost(page) - cost(pages[key]),'
        Failure = $null
    },
    @{
        Name = 'equivalent-native-page-base'
        File = 'zlib-rs\src\inflate\inftrees\layout.rs'
        Old = 'base: final(layout).next as int, width: final(layout).width as nat,'
        New = 'base: final(layout).next as int + 0, width: final(layout).width as nat,'
        Failure = $null
    },
    @{
        Name = 'false-native-page-base'
        File = 'zlib-rs\src\inflate\inftrees\layout.rs'
        Old = 'base: final(layout).next as int, width: final(layout).width as nat,'
        New = 'base: final(layout).next as int + 1, width: final(layout).width as nat,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-page-total'
        File = 'proofs\table_pages.rs'
        Old = 'ensures valid(2, 3, 12, seq!['
        New = 'ensures valid(2, 3, 14, seq!['
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-normalized-root-prefix'
        File = 'specs\subtable_coverage.rs'
        Old = '        / h::capacity((32 - root) as nat)'
        New = '        / h::capacity((32 - root) as nat) + 0'
        Failure = $null
    },
    @{
        Name = 'wrong-normalized-root-scale'
        File = 'specs\subtable_coverage.rs'
        Old = '        / h::capacity((32 - root) as nat)'
        New = '        / h::capacity(root)'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\subtable_coverage.rs'
    },
    @{
        Name = 'wrong-source-current-population'
        File = 'specs\subtable_coverage.rs'
        Old = '&& h::remaining_histogram(original, remaining, position)'
        New = '&& h::remaining_histogram(original, remaining, position + 1)'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\subtable_coverage.rs'
    },
    @{
        Name = 'false-lookahead-boundary'
        File = 'proofs\subtable_coverage.rs'
        Old = '+ h::capacity((32 - root) as nat)'
        New = '- h::capacity((32 - root) as nat)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-root-quotient-order'
        File = 'proofs\subtable_coverage.rs'
        Old = 'ensures first / size <= second / size,'
        New = 'ensures first / size < second / size,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-canonical-root-order'
        File = 'proofs\subtable_coverage.rs'
        Old = 'ensures model::root_prefix(lengths, first, root) <= model::root_prefix(lengths, second, root),'
        New = 'ensures model::root_prefix(lengths, first, root) < model::root_prefix(lengths, second, root),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-wire-root-equivalence'
        File = 'proofs\subtable_coverage.rs'
        Old = '(model::root_prefix(lengths, first, root) == model::root_prefix(lengths, second, root)),'
        New = '(model::root_prefix(lengths, first, root) != model::root_prefix(lengths, second, root)),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-root-revisit'
        File = 'proofs\subtable_coverage.rs'
        Old = 'ensures model::root_prefix(lengths, first, root) != model::root_prefix(lengths, third, root),'
        New = 'ensures model::root_prefix(lengths, first, root) == model::root_prefix(lengths, third, root),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-wire-order'
        File = 'proofs\subtable_coverage.rs'
        Old = '(h::canonical_prefix(seq![3u16, 3, 3, 3, 3, 3, 3, 3], 4) as int) % h::capacity(2) == 1,'
        New = '(h::canonical_prefix(seq![3u16, 3, 3, 3, 3, 3, 3, 3], 4) as int) % h::capacity(2) == 2,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-native-root-coverage'
        File = 'zlib-rs\src\inflate\inftrees\lookahead.rs'
        Old = '==> lengths[symbol] <= result + drop),'
        New = '==> lengths[symbol] <= result + drop + 0),'
        Failure = $null
    },
    @{
        Name = 'false-native-root-coverage'
        File = 'zlib-rs\src\inflate\inftrees\lookahead.rs'
        Old = '==> lengths[symbol] <= result + drop),'
        New = '==> lengths[symbol] <= result),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-paired-lookahead-population'
        File = 'zlib-rs\src\inflate\inftrees\lookahead.rs'
        Old = 'left -= counts[curr + drop] as i32;'
        New = 'left -= counts[curr + drop + 0] as i32;'
        Additional = @(
            @{
                File = 'specs\huffman.rs'
                Old = 'counts[(depth + drop - 1) as int] as int)'
                New = 'counts[(depth + drop - 1 + 0) as int] as int)'
            }
        )
        Failure = $null
    },
    @{
        Name = 'paired-wrong-lookahead-population'
        File = 'zlib-rs\src\inflate\inftrees\lookahead.rs'
        Old = 'left -= counts[curr + drop] as i32;'
        New = 'left -= counts[curr] as i32;'
        Additional = @(
            @{
                File = 'specs\huffman.rs'
                Old = 'counts[(depth + drop - 1) as int] as int)'
                New = 'counts[(depth - 1) as int] as int)'
            },
            @{
                File = 'specs\huffman.rs'
                Old = '- counts[(depth + drop) as int] > 0)'
                New = '- counts[depth as int] > 0)'
            },
            @{
                File = 'specs\huffman.rs'
                Old = 'lookahead_space(counts, start, drop, width) - counts[(width + drop) as int] <= 0)'
                New = 'lookahead_space(counts, start, drop, width) - counts[width as int] <= 0)'
            },
            @{
                File = 'zlib-rs\src\inflate\inftrees\lookahead.rs'
                Old = 'drop as nat, depth) - counts@[(depth + drop) as int] > 0,'
                New = 'drop as nat, depth) - counts@[depth as int] > 0,'
            },
            @{
                File = 'zlib-rs\src\inflate\inftrees\lookahead.rs'
                Old = 'drop as nat, depth) - counts@[(depth + drop) as int] > 0 by {'
                New = 'drop as nat, depth) - counts@[depth as int] > 0 by {'
            },
            @{
                File = 'zlib-rs\src\inflate\inftrees\lookahead.rs'
                Old = '- counts@[(depth + drop) as int]);'
                New = '- counts@[depth as int]);'
            }
        )
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\subtable_coverage.rs'
    },
    @{
        Name = 'equivalent-child-source-prefix'
        File = 'specs\table_emission.rs'
        Old = '&& prefix == (h::canonical_prefix(lengths, symbol as int) as int) / h::capacity(root)'
        New = '&& prefix == (h::canonical_prefix(lengths, symbol as int) as int) / h::capacity(root) + 0'
        Failure = $null
    },
    @{
        Name = 'wrong-child-source-root'
        File = 'specs\table_emission.rs'
        Old = '== (h::canonical_prefix(lengths, symbol as int) as int) % h::capacity(root)'
        New = '!= (h::canonical_prefix(lengths, symbol as int) as int) % h::capacity(root)'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\child_emission.rs'
    },
    @{
        Name = 'wrong-child-source-prefix'
        File = 'specs\table_emission.rs'
        Old = '&& prefix == (h::canonical_prefix(lengths, symbol as int) as int) / h::capacity(root)'
        New = '&& prefix == (h::canonical_prefix(lengths, symbol as int) as int) % h::capacity(root)'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\child_emission.rs'
    },
    @{
        Name = 'wrong-child-prefix-split'
        File = 'proofs\child_emission.rs'
        Old = '== (prefix as int) / h::capacity(root),'
        New = '== (prefix as int) % h::capacity(root),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'narrow-child-cache-projection'
        File = 'proofs\child_emission.rs'
        Old = '== (word as u32 as int) % h::capacity(width as nat),'
        New = '== (word as u8 as int) % h::capacity(width as nat),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-child-prefix-bound'
        File = 'proofs\child_emission.rs'
        Old = 'ensures prefix < h::capacity(root + tail),'
        New = 'ensures prefix < h::capacity(root),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-native-child-emission-cell'
        File = 'zlib-rs\src\inflate\inftrees\emission.rs'
        Old = 'final(table)@[huffman_specs::subtable_index(link, word as nat)],'
        New = 'final(table)@[layout.next as int],'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-native-child-emission-cell'
        File = 'zlib-rs\src\inflate\inftrees\emission.rs'
        Old = 'final(table)@[huffman_specs::subtable_index(link, word as nat)],'
        New = 'final(table)@[huffman_specs::subtable_index(link, word as nat) + 0],'
        Failure = $null
    },
    @{
        Name = 'false-independent-child-leaf'
        File = 'proofs\child_emission.rs'
        Old = 'Code { bits: 1, op: 0, val: 1 }, 1, 1),'
        New = 'Code { bits: 1, op: 0, val: 2 }, 1, 1),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-child-untouched-frame'
        File = 'proofs\child_emission.rs'
        Old = '} else { before[h::subtable_index(link, word as nat)] },'
        New = '} else { code },'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-linked-leaf-width'
        File = 'specs\linked_table.rs'
        Old = '(lengths[symbol] as int - dropped) as nat, code)'
        New = '(lengths[symbol] as int - dropped + 0) as nat, code)'
        Failure = $null
    },
    @{
        Name = 'wrong-linked-leaf-width'
        File = 'specs\linked_table.rs'
        Old = '(lengths[symbol] as int - dropped) as nat, code)'
        New = 'lengths[symbol] as nat, code)'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\linked_table.rs'
    },
    @{
        Name = 'wrong-linked-child-drop'
        File = 'specs\linked_table.rs'
        Old = 'word as u32, root)'
        New = 'word as u32, 0)'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\linked_table.rs'
    },
    @{
        Name = 'wrong-linked-region-limit'
        File = 'specs\linked_table.rs'
        Old = 'code.val as int + h::capacity(code.op as nat) <= used'
        New = 'code.val as int + h::capacity(code.op as nat) < used'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\linked_table.rs'
    },
    @{
        Name = 'wrong-linked-region-base'
        File = 'specs\linked_table.rs'
        Old = 'h::subtable_link(code, root, code.val as nat, code.op as nat,'
        New = 'h::subtable_link(code, root, code.val as nat + 1, code.op as nat,'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\linked_table.rs'
    },
    @{
        Name = 'wrong-linked-link-classification'
        File = 'specs\linked_table.rs'
        Old = '1 <= code.op < 16'
        New = '2 <= code.op < 16'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\linked_table.rs'
    },
    @{
        Name = 'false-independent-linked-consumption'
        File = 'proofs\linked_table.rs'
        Old = 'ensures dropped + code.bits == lengths[symbol],'
        New = 'ensures code.bits == lengths[symbol],'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-linked-root-extent'
        File = 'proofs\linked_table.rs'
        Old = 'ensures model::table(alphabet, lengths, root, h::capacity(root) as nat, codes),'
        New = 'ensures model::table(alphabet, lengths, root, h::capacity(root) as nat + 1, codes),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-native-linked-selection'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'codes[result as int],'
        New = 'codes[link.val as int],'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-native-linked-selection'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'codes[result as int],'
        New = 'codes[result as int + 0],'
        Failure = $null
    },
    @{
        Name = 'equivalent-fixed-literal-flattening'
        File = 'zlib-rs\src\inflate\inffixed_tbl.rs'
        Old = 'table[index] = rows[index / 16][index % 16];'
        New = 'table[index] = rows[index / 16 + 0][index % 16];'
        Failure = $null
    },
    @{
        Name = 'wrong-fixed-literal-flattening'
        File = 'zlib-rs\src\inflate\inffixed_tbl.rs'
        Old = 'table[index] = rows[index / 16][index % 16];'
        New = 'table[index] = rows[index / 16][0];'
        Failure = 'invariant not satisfied at end of loop body'
    },
    @{
        Name = 'wrong-fixed-literal-block-order'
        File = 'zlib-rs\src\inflate\inffixed_tbl.rs'
        Old = '        fixed_literal_032(),'
        New = '        fixed_literal_016(),'
        Failure = 'invariant not satisfied before loop'
    },
    @{
        Name = 'wrong-fixed-literal-block-base'
        File = 'zlib-rs\src\inflate\inffixed_tbl.rs'
        Old = "    fixed_literal_016,`n    16,"
        New = "    fixed_literal_016,`n    17,"
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-fixed-literal-actual-eob'
        File = 'zlib-rs\src\inflate\inffixed_tbl.rs'
        Old = "    fixed_literal_000,`n    0,`n    [`n        code(96, 7, 0),"
        New = "    fixed_literal_000,`n    0,`n    [`n        code(96 + 0, 7, 0),"
        Failure = $null
    },
    @{
        Name = 'wrong-fixed-literal-actual-eob'
        File = 'zlib-rs\src\inflate\inffixed_tbl.rs'
        Old = "    fixed_literal_000,`n    0,`n    [`n        code(96, 7, 0),"
        New = "    fixed_literal_000,`n    0,`n    [`n        code(0, 7, 0),"
        Failure = 'assertion failed'
        DiagnosticFile = 'zlib-rs\src\inflate\inffixed_tbl.rs'
    },
    @{
        Name = 'wrong-fixed-literal-actual-literal'
        File = 'zlib-rs\src\inflate\inffixed_tbl.rs'
        Old = "    fixed_literal_000,`n    0,`n    [`n        code(96, 7, 0),`n        code(0, 8, 80),"
        New = "    fixed_literal_000,`n    0,`n    [`n        code(96, 7, 0),`n        code(0, 8, 81),"
        Failure = 'assertion failed'
        DiagnosticFile = 'zlib-rs\src\inflate\inffixed_tbl.rs'
    },
    @{
        Name = 'wrong-fixed-literal-seven-bit-replica'
        File = 'zlib-rs\src\inflate\inffixed_tbl.rs'
        Old = "    fixed_literal_384,`n    384,`n    [`n        code(96, 7, 0),"
        New = "    fixed_literal_384,`n    384,`n    [`n        code(96, 8, 0),"
        Failure = 'assertion failed'
        DiagnosticFile = 'zlib-rs\src\inflate\inffixed_tbl.rs'
    },
    @{
        Name = 'wrong-fixed-literal-eight-bit-replica'
        File = 'zlib-rs\src\inflate\inffixed_tbl.rs'
        Old = "        code(64, 8, 0),`n        code(19, 7, 51),`n        code(0, 8, 118),`n        code(0, 8, 54),`n        code(0, 9, 205),"
        New = "        code(0, 8, 0),`n        code(19, 7, 51),`n        code(0, 8, 118),`n        code(0, 8, 54),`n        code(0, 9, 205),"
        Failure = 'assertion failed'
        DiagnosticFile = 'zlib-rs\src\inflate\inffixed_tbl.rs'
    },
    @{
        Name = 'wrong-fixed-literal-getter-source'
        File = 'zlib-rs\src\inflate\inffixed_tbl.rs'
        Old = '    let table = &LENFIX;'
        New = '    let table = &[Code { op: 0, bits: 9, val: 0 }; 512];'
        Failure = 'precondition not satisfied'
        DiagnosticFile = 'zlib-rs\src\inflate\inffixed_tbl.rs'
    },
    @{
        Name = 'wrong-fixed-literal-reversal'
        File = 'specs\fixed_trees.rs'
        Old = '((word & 1) << 8)'
        New = '((word & 1) << 7)'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-fixed-literal-reversal'
        File = 'specs\fixed_trees.rs'
        Old = '((word & 1) << 8)'
        New = '((word & 1) << (8 + 0))'
        Failure = $null
    },
    @{
        Name = 'wrong-fixed-literal-middle-range'
        File = 'specs\fixed_trees.rs'
        Old = 'else if reversed < 384 { reversed / 2 - 48 }'
        New = 'else if reversed < 382 { reversed / 2 - 48 }'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-fixed-literal-model-eob'
        File = 'specs\fixed_trees.rs'
        Old = 'Code { op: if symbol < 256 { 0 } else if symbol == 256 { 96 }'
        New = 'Code { op: if symbol < 256 { 0 } else if symbol == 256 { 32 }'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-fixed-literal-model-reserved'
        File = 'specs\fixed_trees.rs'
        Old = '            else { 64 },'
        New = '            else { 192 },'
        Failure = 'assertion failed'
    },
    @{
        Name = 'paired-wrong-fixed-literal-reserved'
        File = 'zlib-rs\src\inflate\inffixed_tbl.rs'
        Old = "        code(64, 8, 0),`n        code(19, 7, 51),`n        code(0, 8, 118),`n        code(0, 8, 54),`n        code(0, 9, 204),"
        New = "        code(192, 8, 0),`n        code(19, 7, 51),`n        code(0, 8, 118),`n        code(0, 8, 54),`n        code(0, 9, 204),"
        Failure = 'assertion failed'
        DiagnosticFile = 'proofs\fixed_trees.rs'
        Additional = @(
            @{
                File = 'zlib-rs\src\inflate\inffixed_tbl.rs'
                Old = "        code(64, 8, 0),`n        code(19, 7, 51),`n        code(0, 8, 119),`n        code(0, 8, 55),`n        code(0, 9, 206),"
                New = "        code(192, 8, 0),`n        code(19, 7, 51),`n        code(0, 8, 119),`n        code(0, 8, 55),`n        code(0, 9, 206),"
            },
            @{
                File = 'zlib-rs\src\inflate\inffixed_tbl.rs'
                Old = "        code(64, 8, 0),`n        code(19, 7, 51),`n        code(0, 8, 118),`n        code(0, 8, 54),`n        code(0, 9, 205),"
                New = "        code(192, 8, 0),`n        code(19, 7, 51),`n        code(0, 8, 118),`n        code(0, 8, 54),`n        code(0, 9, 205),"
            },
            @{
                File = 'zlib-rs\src\inflate\inffixed_tbl.rs'
                Old = "        code(64, 8, 0),`n        code(19, 7, 51),`n        code(0, 8, 119),`n        code(0, 8, 55),`n        code(0, 9, 207),"
                New = "        code(192, 8, 0),`n        code(19, 7, 51),`n        code(0, 8, 119),`n        code(0, 8, 55),`n        code(0, 9, 207),"
            },
            @{
                File = 'specs\fixed_trees.rs'
                Old = '            else { 64 },'
                New = '            else { 192 },'
            }
        )
    },
    @{
        Name = 'equivalent-paired-fixed-literal-reserved'
        File = 'zlib-rs\src\inflate\inffixed_tbl.rs'
        Old = "        code(64, 8, 0),`n        code(19, 7, 51),`n        code(0, 8, 118),`n        code(0, 8, 54),`n        code(0, 9, 204),"
        New = "        code(64 + 0, 8, 0),`n        code(19, 7, 51),`n        code(0, 8, 118),`n        code(0, 8, 54),`n        code(0, 9, 204),"
        Failure = $null
        Additional = @(
            @{
                File = 'zlib-rs\src\inflate\inffixed_tbl.rs'
                Old = "        code(64, 8, 0),`n        code(19, 7, 51),`n        code(0, 8, 119),`n        code(0, 8, 55),`n        code(0, 9, 206),"
                New = "        code(64 + 0, 8, 0),`n        code(19, 7, 51),`n        code(0, 8, 119),`n        code(0, 8, 55),`n        code(0, 9, 206),"
            },
            @{
                File = 'zlib-rs\src\inflate\inffixed_tbl.rs'
                Old = "        code(64, 8, 0),`n        code(19, 7, 51),`n        code(0, 8, 118),`n        code(0, 8, 54),`n        code(0, 9, 205),"
                New = "        code(64 + 0, 8, 0),`n        code(19, 7, 51),`n        code(0, 8, 118),`n        code(0, 8, 54),`n        code(0, 9, 205),"
            },
            @{
                File = 'zlib-rs\src\inflate\inffixed_tbl.rs'
                Old = "        code(64, 8, 0),`n        code(19, 7, 51),`n        code(0, 8, 119),`n        code(0, 8, 55),`n        code(0, 9, 207),"
                New = "        code(64 + 0, 8, 0),`n        code(19, 7, 51),`n        code(0, 8, 119),`n        code(0, 8, 55),`n        code(0, 9, 207),"
            },
            @{
                File = 'specs\fixed_trees.rs'
                Old = '            else { 64 },'
                New = '            else { (64u8 + 0u8) as u8 },'
            }
        )
    },
    @{
        Name = 'false-independent-fixed-literal-eob'
        File = 'proofs\fixed_trees.rs'
        Old = 'ensures model::literal_entry(0) == (crate::Code { op: 96, bits: 7, val: 0 }),'
        New = 'ensures model::literal_entry(0) == (crate::Code { op: 32, bits: 7, val: 0 }),'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\fixed_trees.rs'
    },
    @{
        Name = 'equivalent-fixed-cell-constructor'
        File = 'zlib-rs\src\inflate\inffixed_tbl.rs'
        Old = '    Code { op, bits, val }'
        New = '    Code { op: op + 0, bits, val }'
        Failure = $null
    },
    @{
        Name = 'wrong-fixed-cell-constructor'
        File = 'zlib-rs\src\inflate\inffixed_tbl.rs'
        Old = '    Code { op, bits, val }'
        New = '    Code { op, bits: 0, val }'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'zlib-rs\src\inflate\inffixed_tbl.rs'
    },
    @{
        Name = 'equivalent-fixed-distance-actual-base'
        File = 'zlib-rs\src\inflate\inffixed_tbl.rs'
        Old = '        code(16, 5, 1),'
        New = '        code(16, 5, 1 + 0),'
        Failure = $null
    },
    @{
        Name = 'wrong-fixed-distance-actual-base'
        File = 'zlib-rs\src\inflate\inffixed_tbl.rs'
        Old = '        code(16, 5, 1),'
        New = '        code(16, 5, 2),'
        Failure = 'assertion failed'
        DiagnosticFile = 'zlib-rs\src\inflate\inffixed_tbl.rs'
    },
    @{
        Name = 'wrong-fixed-distance-actual-order'
        File = 'zlib-rs\src\inflate\inffixed_tbl.rs'
        Old = "        code(16, 5, 1),`n        code(23, 5, 257),"
        New = "        code(23, 5, 257),`n        code(16, 5, 1),"
        Failure = 'assertion failed'
        DiagnosticFile = 'zlib-rs\src\inflate\inffixed_tbl.rs'
    },
    @{
        Name = 'wrong-fixed-distance-actual-reserved'
        File = 'zlib-rs\src\inflate\inffixed_tbl.rs'
        Old = "        code(22, 5, 129),`n        code(64, 5, 0),"
        New = "        code(22, 5, 129),`n        code(0, 5, 0),"
        Failure = 'assertion failed'
        DiagnosticFile = 'zlib-rs\src\inflate\inffixed_tbl.rs'
    },
    @{
        Name = 'wrong-fixed-distance-actual-largest-base'
        File = 'zlib-rs\src\inflate\inffixed_tbl.rs'
        Old = '        code(29, 5, 24577),'
        New = '        code(29, 5, 24578),'
        Failure = 'assertion failed'
        DiagnosticFile = 'zlib-rs\src\inflate\inffixed_tbl.rs'
    },
    @{
        Name = 'wrong-fixed-distance-getter-source'
        File = 'zlib-rs\src\inflate\inffixed_tbl.rs'
        Old = '    let table = &DISTFIX;'
        New = '    let table = &[Code { op: 16, bits: 5, val: 1 }; 32];'
        Failure = 'precondition not satisfied'
        DiagnosticFile = 'zlib-rs\src\inflate\inffixed_tbl.rs'
    },
    @{
        Name = 'wrong-fixed-distance-reversal'
        File = 'specs\fixed_trees.rs'
        Old = '((word & 1) << 4)'
        New = '((word & 1) << 3)'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-fixed-distance-reversal'
        File = 'specs\fixed_trees.rs'
        Old = '((word & 1) << 4)'
        New = '((word & 1) << (4 + 0))'
        Failure = $null
    },
    @{
        Name = 'wrong-fixed-distance-model-reserved'
        File = 'specs\fixed_trees.rs'
        Old = 'h::distance_extra(symbol)) as u8 } else { 64 },'
        New = 'h::distance_extra(symbol)) as u8 } else { 192 },'
        Failure = 'assertion failed'
    },
    @{
        Name = 'paired-wrong-fixed-distance-reserved'
        File = 'zlib-rs\src\inflate\inffixed_tbl.rs'
        Old = "        code(22, 5, 129),`n        code(64, 5, 0),"
        New = "        code(22, 5, 129),`n        code(192, 5, 0),"
        Failure = 'assertion failed'
        DiagnosticFile = 'proofs\fixed_trees.rs'
        Additional = @(
            @{
                File = 'zlib-rs\src\inflate\inffixed_tbl.rs'
                Old = "        code(22, 5, 193),`n        code(64, 5, 0),"
                New = "        code(22, 5, 193),`n        code(192, 5, 0),"
            },
            @{
                File = 'specs\fixed_trees.rs'
                Old = 'h::distance_extra(symbol)) as u8 } else { 64 },'
                New = 'h::distance_extra(symbol)) as u8 } else { 192 },'
            }
        )
    },
    @{
        Name = 'equivalent-paired-fixed-distance-reserved'
        File = 'zlib-rs\src\inflate\inffixed_tbl.rs'
        Old = "        code(22, 5, 129),`n        code(64, 5, 0),"
        New = "        code(22, 5, 129),`n        code(64 + 0, 5, 0),"
        Failure = $null
        Additional = @(
            @{
                File = 'zlib-rs\src\inflate\inffixed_tbl.rs'
                Old = "        code(22, 5, 193),`n        code(64, 5, 0),"
                New = "        code(22, 5, 193),`n        code(64 + 0, 5, 0),"
            },
            @{
                File = 'specs\fixed_trees.rs'
                Old = 'h::distance_extra(symbol)) as u8 } else { 64 },'
                New = 'h::distance_extra(symbol)) as u8 } else { (64u8 + 0u8) as u8 },'
            }
        )
    },
    @{
        Name = 'false-independent-fixed-distance-cell'
        File = 'proofs\fixed_trees.rs'
        Old = 'ensures model::distance_entry(0) == (crate::Code { op: 16, bits: 5, val: 1 }),'
        New = 'ensures model::distance_entry(0) == (crate::Code { op: 16, bits: 5, val: 2 }),'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\fixed_trees.rs'
    },
    @{
        Name = 'equivalent-fixed-literal-first-code'
        File = 'specs\fixed_trees.rs'
        Old = 'if symbol < 144 { (symbol + 48) as nat }'
        New = 'if symbol < 144 { (symbol + 48 + 0) as nat }'
        Failure = $null
    },
    @{
        Name = 'wrong-fixed-literal-first-width'
        File = 'specs\fixed_trees.rs'
        Old = 'if symbol < 144 { 8 } else if symbol < 256 { 9 }'
        New = 'if symbol < 144 { 7 } else if symbol < 256 { 9 }'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-literal-first-code'
        File = 'specs\fixed_trees.rs'
        Old = 'if symbol < 144 { (symbol + 48) as nat }'
        New = 'if symbol < 144 { (symbol + 49) as nat }'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-literal-nine-bit-start'
        File = 'specs\fixed_trees.rs'
        Old = 'else if symbol < 256 { (symbol + 256) as nat }'
        New = 'else if symbol < 256 { (symbol + 255) as nat }'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-distance-source-width'
        File = 'specs\fixed_trees.rs'
        Old = 'Seq::new(32, |symbol: int| 5u16)'
        New = 'Seq::new(32, |symbol: int| 4u16)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-literal-source-boundary'
        File = 'specs\fixed_trees.rs'
        Old = 'else if symbol < 280 { 7 } else { 8 }'
        New = 'else if symbol < 279 { 7 } else { 8 }'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-fixed-prefix-population'
        File = 'proofs\fixed_trees.rs'
        Old = 'range_population(prefix, 256, 280)'
        New = 'range_population(prefix, 256, 279)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'nondecreasing-fixed-population-induction'
        File = 'proofs\fixed_trees.rs'
        Old = 'literal_prefix_population(prefix - 1, length);'
        New = 'literal_prefix_population(prefix, length);'
        Failure = 'could not prove termination'
    },
    @{
        Name = 'false-independent-fixed-eob-code'
        File = 'proofs\fixed_trees.rs'
        Old = 'h::canonical_code(model::literal_lengths(), 256) == 0,'
        New = 'h::canonical_code(model::literal_lengths(), 256) == 1,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-fixed-distance-endpoint'
        File = 'proofs\fixed_trees.rs'
        Old = 'h::canonical_code(model::distance_lengths(), 31) == 31,'
        New = 'h::canonical_code(model::distance_lengths(), 31) == 30,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-fixed-completeness'
        File = 'proofs\fixed_trees.rs'
        Old = 'ensures h::accepted_lengths(model::literal_lengths(), true),'
        New = 'ensures !h::accepted_lengths(model::literal_lengths(), true),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-general-root-lookup-width'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'let index = buffer::peek_bits(word, root);'
        New = 'let index = buffer::peek_bits(word, root + 0);'
        Failure = $null
    },
    @{
        Name = 'narrowed-general-root-lookup-index'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'table[index as usize]'
        New = 'table[index as u8 as usize]'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'shifted-general-root-lookup-cache'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'let index = buffer::peek_bits(word, root);'
        New = 'let index = buffer::peek_bits(word >> 32, root);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'false-independent-general-root-projection'
        File = 'proofs\root_table.rs'
        Old = '        codes[(word as int) % h::capacity(root)], word),'
        New = '        codes[0], word),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-root-word-hole'
        File = 'proofs\root_table.rs'
        Old = 'model::entry(h::Alphabet::Distances, fixture_lengths(), fixture_codes()[1],'
        New = 'model::entry(h::Alphabet::Distances, fixture_lengths(), fixture_codes()[0],'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-root-invalid-hole-write'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'table[layout.next..][huff] = here;'
        New = 'table[layout.next..][huff + 0] = here;'
        Failure = $null
    },
    @{
        Name = 'equivalent-paired-root-invalid-hole'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'table[layout.next..][huff] = here;'
        New = 'table[layout.next..][huff] = Code { op: here.op + 0, ..here };'
        Failure = $null
        Additional = @(@{
            File = 'specs\root_table.rs'
            Old = '    Code { op: 64, bits: 1, val: 0 }'
            New = '    Code { op: (64u8 + 0u8) as u8, bits: 1, val: 0 }'
        })
    },
    @{
        Name = 'wrong-root-invalid-hole-opcode'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'table[layout.next..][huff] = here;'
        New = 'table[layout.next..][huff] = Code { op: 0, ..here };'
        Failure = 'precondition not satisfied'
        DiagnosticFile = 'zlib-rs\src\inflate\inftrees.rs'
    },
    @{
        Name = 'paired-wrong-root-invalid-hole'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'table[layout.next..][huff] = here;'
        New = 'table[layout.next..][huff] = Code { op: 0, ..here };'
        Failure = 'assertion failed'
        DiagnosticFile = 'proofs\root_table.rs'
        Additional = @(@{
            File = 'specs\root_table.rs'
            Old = '    Code { op: 64, bits: 1, val: 0 }'
            New = '    Code { op: 0, bits: 1, val: 0 }'
        })
    },
    @{
        Name = 'wrong-root-invalid-hole-index'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'table[layout.next..][huff] = here;'
        New = 'table[layout.next..][0] = here;'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'omitted-root-invalid-hole'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'table[layout.next..][huff] = here;'
        New = 'let _ = here;'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-root-invalid-hole-width'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'table[layout.next..][huff] = here;'
        New = 'table[layout.next..][huff] = Code { bits: 0, ..here };'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-root-invalid-hole-value'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'table[layout.next..][huff] = here;'
        New = 'table[layout.next..][huff] = Code { val: 1, ..here };'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-root-model-invalid-hole'
        File = 'specs\root_table.rs'
        Old = '    Code { op: 64, bits: 1, val: 0 }'
        New = '    Code { op: 0, bits: 1, val: 0 }'
        Failure = 'assertion failed'
        DiagnosticFile = 'proofs\root_table.rs'
    },
    @{
        Name = 'false-independent-root-distance-leaf'
        File = 'proofs\root_table.rs'
        Old = 'fixture_codes()[0].val == 1, fixture_codes()[1].op == 64,'
        New = 'fixture_codes()[0].val == 2, fixture_codes()[1].op == 64,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-root-hole-index'
        File = 'proofs\root_table.rs'
        Old = 'assert(model::entry(h::Alphabet::Distances, lengths, codes[1], 1));'
        New = 'assert(model::entry(h::Alphabet::Distances, lengths, codes[1], 0));'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-byte-addition'
        File = 'zlib-rs\src\adler32\short.rs'
        Old = 'adler += buf[0] as u32;'
        New = 'adler += (buf[0] as u32) + 0;'
        Failure = $null
    },
    @{
        Name = 'wrong-executable-byte'
        File = 'zlib-rs\src\adler32\short.rs'
        Old = 'adler += buf[0] as u32;'
        New = 'adler += 0;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'nondecreasing-production-loop'
        File = 'zlib-rs\src\adler32\short.rs'
        Old = 'decreases buf.len() - i,'
        New = 'decreases buf.len(),'
        Failure = 'decreases not satisfied'
    },
    @{
        Name = 'false-independent-rfc-property'
        File = 'proofs\adler32.rs'
        Old = 'ensures specs::checksum(Seq::empty()) == 1,'
        New = 'ensures specs::checksum(Seq::empty()) == 2,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-zero-crc-product'
        File = 'zlib-rs\src\crc32\combine.rs'
        Old = 'return 0;'
        New = 'return 1;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'nondecreasing-crc-loop'
        File = 'zlib-rs\src\crc32\combine.rs'
        Old = 'decreases m,'
        New = 'decreases a,'
        Failure = 'decreases not satisfied'
    },
    @{
        Name = 'wrong-crc-table-polynomial'
        File = 'zlib-rs\src\crc32\tables.rs'
        Old = 'c = CRC32_LSB_POLY as u32 ^ (c >> 1);'
        New = 'c = 0u32 ^ (c >> 1);'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-crc-byte-update'
        File = 'zlib-rs\src\crc32\byte.rs'
        Old = 'crc = table[usize::from(crc32_lsb ^ data[index])] ^ (crc >> 8);'
        New = 'crc = table[usize::from(crc32_lsb ^ data[index])] ^ (crc >> 7);'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'false-independent-crc-property'
        File = 'proofs\crc32.rs'
        Old = 'ensures model::checksum_update(0, Seq::empty()) == 0,'
        New = 'ensures model::checksum_update(0, Seq::empty()) == 1,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-sync-alignment-direction'
        File = 'zlib-rs\src\inflate\bitreader\sync_buffer.rs'
        Old = '*word >>= skip;'
        New = '*word <<= skip;'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'nondecreasing-sync-loop'
        File = 'zlib-rs\src\inflate\bitreader\sync_buffer.rs'
        Old = 'decreases *count,'
        New = 'decreases initial_count,'
        Failure = 'decreases not satisfied'
    },
    @{
        Name = 'wrong-huffman-success-on-oversubscription'
        File = 'zlib-rs\src\inflate\inftrees\slots.rs'
        Old = 'return None;'
        New = 'return Some(0);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-huffman-histogram'
        File = 'zlib-rs\src\inflate\inftrees\histogram.rs'
        Old = 'count[len as usize] += 1;'
        New = 'count[len as usize] += 0;'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'reject-valid-huffman-lengths'
        File = 'zlib-rs\src\inflate\inftrees\analysis.rs'
        Old = 'if left > 0 && (require_complete || max != 1) {'
        New = 'if left > 0 || require_complete {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-huffman-symbol-write'
        File = 'zlib-rs\src\inflate\inftrees\sorting.rs'
        Old = 'work[offset as usize] = symbol as u16;'
        New = 'work[offset as usize] = (symbol as u16) + 0;'
        Failure = $null
    },
    @{
        Name = 'wrong-huffman-bucket-offset'
        File = 'zlib-rs\src\inflate\inftrees\sorting.rs'
        Old = 'offsets[level + 1] = offsets[level] + counts[level];'
        New = 'offsets[level + 1] = offsets[level] + 0;'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-huffman-symbol'
        File = 'zlib-rs\src\inflate\inftrees\sorting.rs'
        Old = 'work[offset as usize] = symbol as u16;'
        New = 'work[offset as usize] = 0;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'nondecreasing-huffman-sort-loop'
        File = 'zlib-rs\src\inflate\inftrees\sorting.rs'
        Old = 'decreases lengths.len() - symbol,'
        New = 'decreases lengths.len(),'
        Failure = 'decreases not satisfied'
    },
    @{
        Name = 'omit-huffman-sorting-caller'
        File = 'zlib-rs\src\inflate\inftrees\analysis.rs'
        Old = 'sort_symbols(lengths, &count, work);'
        New = 'let _ = &count;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-huffman-stability'
        File = 'proofs\huffman.rs'
        Old = 'ensures work[model::before(counts, level as nat) as int + first] <'
        New = 'ensures work[model::before(counts, level as nat) as int + first] >'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-huffman-code-step'
        File = 'zlib-rs\src\inflate\inftrees\codes.rs'
        Old = 'let step = 0x80000000u32 >> (length - 1);'
        New = 'let step = 0x40000000u32 >> (length - 1);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'omit-huffman-bit-reversal'
        File = 'zlib-rs\src\inflate\inftrees\codes.rs'
        Old = '(next, huff)'
        New = '(next, next)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-canonical-code-width'
        File = 'proofs\huffman.rs'
        Old = 'ensures model::canonical_code(lengths, symbol) < model::capacity(lengths[symbol] as nat),'
        New = 'ensures model::canonical_code(lengths, symbol) >= model::capacity(lengths[symbol] as nat),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-huffman-table-entry'
        File = 'zlib-rs\src\inflate\inftrees\replicate.rs'
        Old = 'table[base + prefix + fill] = entry;'
        New = 'table[base + prefix + fill] = Code { op: entry.op, bits: entry.bits, val: entry.val };'
        Failure = $null
    },
    @{
        Name = 'wrong-huffman-table-entry'
        File = 'zlib-rs\src\inflate\inftrees\replicate.rs'
        Old = 'table[base + prefix + fill] = entry;'
        New = 'table[base + prefix + fill] = Code { op: 0, bits: 0, val: 0 };'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-huffman-table-prefix'
        File = 'zlib-rs\src\inflate\inftrees\replicate.rs'
        Old = 'table[base + prefix + fill] = entry;'
        New = 'table[base + fill] = entry;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'nondecreasing-huffman-table-fill'
        File = 'zlib-rs\src\inflate\inftrees\replicate.rs'
        Old = 'decreases fill,'
        New = 'decreases size,'
        Failure = 'decreases not satisfied'
    },
    @{
        Name = 'clobber-unrelated-huffman-table-cell'
        File = 'zlib-rs\src\inflate\inftrees\replicate.rs'
        Old = 'if fill == 0 {'
        New = 'if fill == 0 { table[base] = entry;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-huffman-symbol-increment'
        File = 'zlib-rs\src\inflate\inftrees\progress.rs'
        Old = '*symbol += 1;'
        New = '*symbol = *symbol + 1;'
        Failure = $null
    },
    @{
        Name = 'skipped-huffman-symbol'
        File = 'zlib-rs\src\inflate\inftrees\progress.rs'
        Old = '*symbol += 1;'
        New = '*symbol += 2;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'discarded-huffman-bucket-count'
        File = 'zlib-rs\src\inflate\inftrees\progress.rs'
        Old = 'counts[current] -= 1;'
        New = 'counts[current] = 0;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'premature-huffman-symbol-termination'
        File = 'zlib-rs\src\inflate\inftrees\progress.rs'
        Old = 'if current == max {'
        New = 'if current <= max {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-huffman-cursor-caller-length'
        File = 'zlib-rs\src\inflate\inftrees\progress.rs'
        Old = 'super::codes::next_code(cursor, current)'
        New = 'super::codes::next_code(cursor, max)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-huffman-end-marker'
        File = 'zlib-rs\src\inflate\inftrees\entries.rs'
        Old = 'op: 0b01100000,'
        New = 'op: 96,'
        Failure = $null
    },
    @{
        Name = 'wrong-rfc-length-base'
        File = 'zlib-rs\src\inflate\inftrees\entries.rs'
        Old = '163, 195, 227, 258,'
        New = '163, 195, 228, 258,'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-rfc-distance-base'
        File = 'zlib-rs\src\inflate\inftrees\entries.rs'
        Old = '24577, 0, 0,'
        New = '24576, 0, 0,'
        Failure = 'assertion failed'
    },
    @{
        Name = 'reserved-length-marked-valid'
        File = 'zlib-rs\src\inflate\inftrees\entries.rs'
        Old = '16, 77, 202,'
        New = '16, 16, 202,'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-huffman-literal-entry'
        File = 'zlib-rs\src\inflate\inftrees\entries.rs'
        Old = 'val: symbol,'
        New = 'val: 0,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-huffman-end-marker'
        File = 'zlib-rs\src\inflate\inftrees\entries.rs'
        Old = 'op: 0b01100000,'
        New = 'op: 0b01000000,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-huffman-entry-bit-consumption'
        File = 'zlib-rs\src\inflate\inftrees\entries.rs'
        Old = 'if symbol >= threshold {'
        New = 'if symbol >= threshold { let drop = 0usize;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-huffman-lookahead-increment'
        File = 'zlib-rs\src\inflate\inftrees\lookahead.rs'
        Old = 'curr += 1;'
        New = 'curr = curr + 1;'
        Failure = $null
    },
    @{
        Name = 'omitted-huffman-lookahead-population'
        File = 'zlib-rs\src\inflate\inftrees\lookahead.rs'
        Old = 'left -= counts[curr + drop] as i32;'
        New = 'left -= 0;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'missed-exact-huffman-lookahead-fill'
        File = 'zlib-rs\src\inflate\inftrees\lookahead.rs'
        Old = 'if left <= 0 {'
        New = 'if left < 0 {'
        Failure = 'assertion failed'
    },
    @{
        Name = 'nondecreasing-huffman-lookahead'
        File = 'zlib-rs\src\inflate\inftrees\lookahead.rs'
        Old = 'decreases max - curr - drop,'
        New = 'decreases max - drop,'
        Failure = 'decreases not satisfied'
    },
    @{
        Name = 'equivalent-huffman-region-increment'
        File = 'zlib-rs\src\inflate\inftrees\layout.rs'
        Old = 'layout.next += previous_size;'
        New = 'layout.next = layout.next + previous_size;'
        Failure = $null
    },
    @{
        Name = 'overlapping-huffman-region'
        File = 'zlib-rs\src\inflate\inftrees\layout.rs'
        Old = 'layout.next += previous_size;'
        New = 'layout.next += 1;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'omitted-huffman-lookahead-caller'
        File = 'zlib-rs\src\inflate\inftrees\layout.rs'
        Old = 'layout.width = subtable_width(counts, length, drop, max);'
        New = 'layout.width = length - drop;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'reject-fitting-huffman-region'
        File = 'zlib-rs\src\inflate\inftrees\layout.rs'
        Old = 'matches!(kind, CodeType::Lens) && layout.used > ENOUGH_LENS'
        New = 'matches!(kind, CodeType::Lens) && layout.used >= ENOUGH_LENS'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'accept-oversized-huffman-distance-region'
        File = 'zlib-rs\src\inflate\inftrees\layout.rs'
        Old = 'if matches!(kind, CodeType::Dists) && layout.used > ENOUGH_DISTS {'
        New = 'if false {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'underreported-huffman-region-space'
        File = 'zlib-rs\src\inflate\inftrees\layout.rs'
        Old = 'layout.used += 1usize << layout.width;'
        New = 'layout.used += 1usize << (layout.width - 1);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-root-constructor-clamp'
        File = 'zlib-rs\src\inflate\inftrees\preparation.rs'
        Old = 'Ord::min(Ord::max(requested, min), max)'
        New = 'Ord::min(Ord::max(requested + 0, min), max)'
        Failure = $null
    },
    @{
        Name = 'wrong-root-constructor-replication-prefix'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'huff >> drop_,'
        New = '0,'
        Failure = 'assertion failed'
    },
    @{
        Name = 'lost-root-constructor-successor'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'huff = advanced.code as usize;'
        New = 'huff = if advanced.code == 1 { 0 } else { advanced.code as usize };'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'wrong-root-constructor-invalid-outcome'
        File = 'zlib-rs\src\inflate\inftrees\preparation.rs'
        Old = 'return TablePreparation::Finished(InflateTable::InvalidCode)'
        New = 'return TablePreparation::Finished(InflateTable::EnoughIsNotEnough)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'clobbered-root-constructor-result'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = '/* set return parameters */'
        New = 'table[0] = Code { op: 64, bits: 1, val: 0 }; /* set return parameters */'
        Failure = 'assertion failed'
    },
    @{
        Name = 'false-independent-rfc-bit-order'
        File = 'proofs\huffman.rs'
        Old = 'model::canonical_prefix(lengths, 0) == 2'
        New = 'model::canonical_prefix(lengths, 0) == 1'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'nondecreasing-root-constructor-loop'
        File = 'proofs\huffman.rs'
        Old = '(total - processed) as nat'
        New = 'total'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-root-constructor-remaining-symbols'
        File = 'proofs\huffman.rs'
        Old = '(total - processed) as nat'
        New = '(total - processed + 0) as nat'
        Failure = $null
    },
    @{
        Name = 'equivalent-canonical-partition-word'
        File = 'proofs\canonical_intervals.rs'
        Old = 'complete_canonical_intervals_cover(lengths, counts, work, index);'
        New = 'complete_canonical_intervals_cover(lengths, counts, work, index + 0);'
        Failure = $null
    },
    @{
        Name = 'false-canonical-bucket-gap'
        File = 'proofs\canonical_intervals.rs'
        Old = 'ensures (model::first_code(counts, low) + counts[low as int] as nat)'
        New = 'ensures (model::first_code(counts, low) + counts[low as int] as nat + 1)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'omitted-first-canonical-symbol-coverage'
        File = 'proofs\canonical_intervals.rs'
        Old = 'ensures exists|symbol: int| 0 <= symbol < lengths.len() && 1 <= lengths[symbol] <= 15'
        New = 'ensures exists|symbol: int| 0 < symbol < lengths.len() && 1 <= lengths[symbol] <= 15'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-relational-reversal-witness'
        File = 'proofs\huffman_decode.rs'
        Old = 'let result = previous | (bit << position);'
        New = 'let result = previous | (bit << ((position + 0) as u32));'
        Failure = $null
    },
    @{
        Name = 'lost-relational-reversal-bit'
        File = 'proofs\huffman_decode.rs'
        Old = 'let bit = (word >> ((31 - position) as u32)) & 1;'
        New = 'let bit = (word >> ((31 - position) as u32)) & 0;'
        Failure = 'requires not satisfied'
    },
    @{
        Name = 'nondecreasing-relational-reversal-witness'
        File = 'proofs\huffman_decode.rs'
        Old = 'decreases width,'
        New = 'decreases 32u32,'
        Failure = 'could not prove termination'
    },
    @{
        Name = 'shifted-canonical-word-meaning'
        File = 'proofs\huffman_decode.rs'
        Old = 'model::reversed_word(word) as int),'
        New = '(model::reversed_word(word) as int) + 1),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'lost-matching-root-last-writer'
        File = 'proofs\huffman_decode.rs'
        Old = 'if model::code_prefix_matches(lengths, last, index as u32) {'
        New = 'if false {'
        Failure = 'assertion failed'
    },
    @{
        Name = 'divided-root-word-projection'
        File = 'proofs\huffman_decode.rs'
        Old = '((word as int) % model::capacity(root)) as u32),'
        New = '((word as int) / model::capacity(root)) as u32),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-header-length-write'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'lengths[usize::from(ORDER[position])] = value;'
        New = 'lengths[usize::from(ORDER[position])] = value + 0;'
        Failure = $null
    },
    @{
        Name = 'wrong-header-wire-permutation'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = '16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,'
        New = '17, 16, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,'
        Failure = 'assertion failed'
    },
    @{
        Name = 'lost-header-length-value'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'lengths[usize::from(ORDER[position])] = value;'
        New = 'lengths[usize::from(ORDER[position])] = 0;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'nonzero-header-padding'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'write_length(lengths, position, 0);'
        New = 'write_length(lengths, position, 1);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'nondecreasing-header-padding'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'decreases 19 - *have,'
        New = 'decreases 19 - initial_have,'
        Failure = 'decreases not satisfied'
    },
    @{
        Name = 'omitted-header-padding-caller'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'super::header_lengths::finish_length_header(lens, have);'
        New = 'let _ = ();'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'truncated-header-table-alphabet'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'let lengths = &lens[..19];'
        New = 'let lengths = &lens[..18];'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-header-wire-inverse'
        File = 'proofs\dynamic_header.rs'
        Old = 'model::wire_position(model::wire_symbol(position)) == position,'
        New = 'model::wire_position(model::wire_symbol(position)) == position + 1,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-decoded-repeat-count'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'let count = usize::from(extra) + if symbol == 18 { 11 } else { 3 };'
        New = 'let count = usize::from(extra) + 0 + if symbol == 18 { 11 } else { 3 };'
        Failure = $null
    },
    @{
        Name = 'wrong-short-decoded-repeat-count'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'let count = usize::from(extra) + if symbol == 18 { 11 } else { 3 };'
        New = 'let count = usize::from(extra) + if symbol == 18 { 11 } else { 2 };'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-long-decoded-repeat-count'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'let count = usize::from(extra) + if symbol == 18 { 11 } else { 3 };'
        New = 'let count = usize::from(extra) + if symbol == 18 { 10 } else { 3 };'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'lost-previous-decoded-repeat-value'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'let value = if symbol == 16 { lengths[*have - 1] } else { 0 };'
        New = 'let value = 0u16;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'accepted-decoded-repeat-overrun'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'if *have + count > total {'
        New = 'if false {'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'rejected-exact-decoded-repeat-fit'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'if *have + count > total {'
        New = 'if *have + count >= total {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'nondecreasing-decoded-repeat-fill'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'decreases remaining,'
        New = 'decreases count,'
        Failure = 'decreases not satisfied'
    },
    @{
        Name = 'omitted-decoded-repeat-write-caller'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'push_decoded_length(lengths, have, value);'
        New = 'let _ = value;'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'lost-direct-decoded-length'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'lengths[*have] = value;'
        New = 'lengths[*have] = 0;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-decoded-repeat-range'
        File = 'proofs\dynamic_header.rs'
        Old = 'symbol == 18 ==> 11 <= model::repeat_count(symbol, extra) <= 138,'
        New = 'symbol == 18 ==> 11 <= model::repeat_count(symbol, extra) <= 137,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'premature-root-lookahead'
        File = 'proofs\huffman_lookahead.rs'
        Old = '            <= available,'
        New = '            >= available,'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'false-independent-root-lookahead-equality'
        File = 'proofs\huffman_lookahead.rs'
        Old = '== table[(second as int) % model::capacity(model::maximum_length(lengths) as nat)],'
        New = '!= table[(second as int) % model::capacity(model::maximum_length(lengths) as nat)],'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-bit-buffer-mask'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = 'let mask = (1u64 << n) - 1;'
        New = 'let mask = (1u64 << n) - 1 + 0;'
        Failure = $null
    },
    @{
        Name = 'wrong-bit-buffer-peek-width'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = 'let mask = (1u64 << n) - 1;'
        New = 'let mask = 1u64 << n;'
        Failure = 'requires not satisfied'
    },
    @{
        Name = 'wrong-bit-buffer-consume-direction'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = '*word >>= n;'
        New = '*word <<= n;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-bit-buffer-count'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = '*count -= n;'
        New = '*count -= 0;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-bit-buffer-alignment'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = 'let skip = *count & 7;'
        New = 'let skip = 0u8;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'omitted-bit-buffer-consume-caller'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = 'consume_bits(word, count, skip);'
        New = 'let _ = skip;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-buffer-prefix'
        File = 'proofs\bitreader.rs'
        Old = 'ensures model::buffered_bits(word >> take, (count - take) as u8)'
        New = 'ensures model::buffered_bits(word >> take, count)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-root-lookup-peek-width'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'let index = buffer::peek_bits(word, root);'
        New = 'let index = buffer::peek_bits(word, root - 1);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-root-lookup-table-index'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'table[index as usize]'
        New = 'table[0]'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-root-peek-index'
        File = 'proofs\huffman_lookahead.rs'
        Old = 'ensures value as int == (word as u32 as int) % model::capacity(root as nat),'
        New = 'ensures value as int == 1 + (word as u32 as int) % model::capacity(root as nat),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-byte-append-count'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = '*count += 8;'
        New = '*count += 8 + 0;'
        Failure = $null
    },
    @{
        Name = 'wrong-byte-append-offset'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = '*word |= (byte as u64) << *count;'
        New = '*word |= byte as u64;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-byte-append-count'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = '*count += 8;'
        New = '*count += 7;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-bulk-refill-offset'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = '*word |= read << *count;'
        New = '*word |= read;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-bulk-refill-byte-increment'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = 'let increment = (63 ^ *count) >> 3;'
        New = 'let increment = (55 ^ *count) >> 3;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-bulk-refill-final-count'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = '*count |= 56;'
        New = '*count |= 48;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'false-independent-refill-accounting'
        File = 'proofs\bitreader.rs'
        Old = 'ensures ((63u8 ^ count) >> 3) as int == (63 - count as int) / 8,'
        New = 'ensures ((63u8 ^ count) >> 3) as int == (63 - count as int) / 7,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-cache-compatibility'
        File = 'proofs\bitreader.rs'
        Old = 'ensures model::append_compatible(0, count, read, added),'
        New = 'ensures model::append_compatible(u64::MAX, count, read, added),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-cache-consumption'
        File = 'proofs\bitreader.rs'
        Old = 'ensures model::cached_suffix(word >> take, (count - take) as u8, pending),'
        New = 'ensures model::cached_suffix(word >> take, (count - take) as u8, pending.skip(1)),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-cache-initialization'
        File = 'proofs\bitreader.rs'
        Old = 'ensures model::cached_suffix(0, count, pending),'
        New = 'ensures model::cached_suffix(u64::MAX, count, pending),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-cache-append'
        File = 'proofs\bitreader.rs'
        Old = 'pending.skip(added as int)),'
        New = 'pending.skip(added as int + 1)),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-unused-byte-count'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = 'let bytes = *count >> 3;'
        New = 'let bytes = *count / 8;'
        Failure = $null
    },
    @{
        Name = 'wrong-unused-byte-count'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = '    bytes'
        New = '    bytes + 1'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-unused-buffer-prefix'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = '*word = peek_bits(*word, *count as usize);'
        New = '*word = peek_bits(0, *count as usize);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-slice-fill-progress'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = 'consumed += 1;'
        New = 'consumed += 1 + 0;'
        Failure = $null
    },
    @{
        Name = 'wrong-slice-fill-input-byte'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = 'append_byte(word, count, input[consumed]);'
        New = 'append_byte(word, count, input[0]);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'omitted-slice-fill-append'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = 'append_byte(word, count, input[consumed]);'
        New = 'let _ = input[consumed];'
        Failure = 'assertion failed'
    },
    @{
        Name = 'accepted-slice-fill-exhaustion'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = 'return (consumed, false);'
        New = 'return (consumed, true);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'rejected-slice-fill-success'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = '    (consumed, true)'
        New = '    (consumed, false)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'nondecreasing-slice-fill'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = 'decreases wanted - consumed,'
        New = 'decreases wanted,'
        Failure = 'decreases not satisfied'
    },
    @{
        Name = 'false-independent-input-octet-order'
        File = 'specs\bitreader.rs'
        Old = '(index % 8) as nat'
        New = '(7 - index % 8) as nat'
        Failure = 'assertion failed'
    },
    @{
        Name = 'false-independent-slice-byte-limit'
        File = 'proofs\bitreader.rs'
        Old = 'ensures model::needed_bytes(count, target) <= 8,'
        New = 'ensures model::needed_bytes(count, target) <= 7,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-header-field-value'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'let value = buffer::peek_bits(*word, 3) as u16;'
        New = 'let value = (buffer::peek_bits(*word, 3) as u16) + 0;'
        Failure = $null
    },
    @{
        Name = 'wrong-header-field-width'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'let value = buffer::peek_bits(*word, 3) as u16;'
        New = 'let value = buffer::peek_bits(*word, 2) as u16;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'omitted-header-field-write'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'write_length(lengths, *have, value);'
        New = 'let _ = value;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-header-field-consumption'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'buffer::consume_bits(word, count, 3);'
        New = 'buffer::consume_bits(word, count, 2);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'accepted-header-field-exhaustion'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'return (consumed, false);'
        New = 'return (consumed, true);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-three-bit-value'
        File = 'proofs\bitreader.rs'
        Old = 'ensures (word & 7) as u16 == model::three_bit_value(model::buffered_bits(word, count)),'
        New = 'ensures (word & 7) as u16 == 1 + model::three_bit_value(model::buffered_bits(word, count)),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-bulk-input-low-octet'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = 'let result = u64::from(input[0])'
        New = 'let result = (u64::from(input[0]) + 0)'
        Failure = $null
    },
    @{
        Name = 'wrong-bulk-input-low-octet'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = 'let result = u64::from(input[0])'
        New = 'let result = u64::from(input[7])'
        Failure = 'requires not satisfied'
    },
    @{
        Name = 'wrong-bulk-input-high-octet'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = '| (u64::from(input[7]) << 56);'
        New = '| (u64::from(input[6]) << 56);'
        Failure = 'requires not satisfied'
    },
    @{
        Name = 'omitted-bulk-input-read'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = 'let read = read_word(input);'
        New = 'let read = 0u64;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-bulk-input-advance'
        File = 'zlib-rs\src\inflate\bitreader\buffer.rs'
        Old = '    refill_bits(word, count, read)'
        New = '    refill_bits(word, count, read) + 1'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-header-loop-width'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'let needed = 3 * (target - start);'
        New = 'let needed = (target - start) * 3;'
        Failure = $null
    },
    @{
        Name = 'wrong-header-loop-width'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'let needed = 3 * (target - start);'
        New = 'let needed = 2 * (target - start);'
        Failure = 'invariant not satisfied'
    },
    @{
        Name = 'premature-header-loop-termination'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'while *have < target {'
        New = 'while *have + 1 < target {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'nondecreasing-header-read-loop'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'decreases target - *have,'
        New = 'decreases target - start,'
        Failure = 'decreases not satisfied'
    },
    @{
        Name = 'accepted-header-loop-exhaustion'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'return (consumed, complete);'
        New = 'return (consumed, true);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-header-loop-input-suffix'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'let pending = &input[consumed..];'
        New = 'let pending = input;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'false-independent-header-fill-capacity'
        File = 'proofs\bitreader.rs'
        Old = 'ensures count as int + 8 * model::needed_bytes(count, target) <= 64,'
        New = 'ensures count as int + 8 * model::needed_bytes(count, target) <= 63,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-header-constructor-readiness'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'if !complete {'
        New = 'if complete == false {'
        Failure = $null
    },
    @{
        Name = 'premature-header-table-construction'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'if !complete {'
        New = 'if false {'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'omitted-header-table-construction'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'let outcome = finish_code_length_table(lens, have, table, work);'
        New = 'let outcome = InflateTable::InvalidCode;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'rejected-valid-header-table-outcome'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = '(consumed, Some(outcome))'
        New = '(consumed, Some(InflateTable::InvalidCode))'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-header-table-byte-accounting'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = '(consumed, Some(outcome))'
        New = '(consumed + 1, Some(outcome))'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-header-padding-policy'
        File = 'specs\dynamic_header.rs'
        Old = 'padded && index < 19 && end <= wire_position(index as nat)'
        New = '!padded && index < 19 && end <= wire_position(index as nat)'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-paired-header-wire-order'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = '16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,'
        New = '(16 + 0), 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,'
        Additional = @(
            @{
                File = 'specs\dynamic_header.rs'
                Old = 'if position < 3 { 16 + position }'
                New = 'if position < 3 { 16 + position + 0 }'
            },
            @{
                File = 'specs\dynamic_header.rs'
                Old = 'if symbol >= 16 { (symbol - 16) as nat }'
                New = 'if symbol >= 16 { ((symbol - 16) as nat) + 0 }'
            }
        )
        Failure = $null
    },
    @{
        Name = 'paired-wrong-header-wire-order'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = '16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,'
        New = '17, 16, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,'
        Additional = @(
            @{
                File = 'specs\dynamic_header.rs'
                Old = 'if position < 3 { 16 + position }'
                New = 'if position < 3 { if position < 2 { (17 - position) as nat } else { 18 } }'
            },
            @{
                File = 'specs\dynamic_header.rs'
                Old = 'if symbol >= 16 { (symbol - 16) as nat }'
                New = 'if symbol >= 16 { if symbol == 16 { 1 } else if symbol == 17 { 0 } else { (symbol - 16) as nat } }'
            }
        )
        DiagnosticFile = 'proofs\dynamic_header.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-header-count-offset'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'let nlen = buffer::peek_bits(*word, 5) as usize + 257;'
        New = 'let nlen = buffer::peek_bits(*word, 5) as usize + 257 + 0;'
        Failure = $null
    },
    @{
        Name = 'wrong-header-nlen-width'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'let nlen = buffer::peek_bits(*word, 5) as usize + 257;'
        New = 'let nlen = buffer::peek_bits(*word, 4) as usize + 257;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-header-ndist-offset'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'let ndist = buffer::peek_bits(*word, 5) as usize + 1;'
        New = 'let ndist = buffer::peek_bits(*word, 5) as usize + 0;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-header-ncode-width'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'let ncode = buffer::peek_bits(*word, 4) as usize + 4;'
        New = 'let ncode = buffer::peek_bits(*word, 3) as usize + 4;'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-header-count-consumption'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'buffer::consume_bits(word, count, 4);'
        New = 'buffer::consume_bits(word, count, 3);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'accepted-header-count-exhaustion'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'return (consumed, None);'
        New = 'return (consumed, Some((257, 1, 4)));'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-header-count-bound'
        File = 'proofs\dynamic_header.rs'
        Old = '4 <= model::header_counts(source).2 <= 19,'
        New = '4 <= model::header_counts(source).2 <= 18,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-header-count-fixture'
        File = 'proofs\dynamic_header.rs'
        Old = '== (279nat, 14nat, 11nat),'
        New = '== (278nat, 14nat, 11nat),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'paired-wrong-header-count-offset'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'let ncode = buffer::peek_bits(*word, 4) as usize + 4;'
        New = 'let ncode = buffer::peek_bits(*word, 4) as usize + 5;'
        Additional = @(
            @{
                File = 'specs\dynamic_header.rs'
                Old = '4 + bit_specs::low_first_value(source.subrange(10, 14))'
                New = '5 + bit_specs::low_first_value(source.subrange(10, 14))'
            }
        )
        DiagnosticFile = 'proofs\dynamic_header.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-ready-code-length-entry'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = '(consumed, Some(entry))'
        New = '(consumed + 0, Some(entry))'
        Failure = $null
    },
    @{
        Name = 'missed-exact-code-length-readiness'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'if here.bits <= *count {'
        New = 'if here.bits < *count {'
        Failure = 'assertion failed'
    },
    @{
        Name = 'accepted-code-length-input-exhaustion'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'return (0, None);'
        New = 'return (0, Some(here));'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'unreported-code-length-input-advance'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = '(consumed, Some(entry))'
        New = '(0, Some(entry))'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'stale-code-length-entry-after-input'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'let entry = lookup_code_length(table, root, *word);'
        New = 'let entry = here;'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'overread-code-length-input'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'buffer::fill_from_slice(word, count, input, root);'
        New = 'buffer::fill_from_slice(word, count, input, root + 8);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-root-entry-minimum'
        File = 'proofs\huffman_lookahead.rs'
        Old = '==> 1 <= (#[trigger] table[index]).bits <= model::maximum_length(lengths),'
        New = '==> 2 <= (#[trigger] table[index]).bits <= model::maximum_length(lengths),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-constructed-root-bound'
        File = 'proofs\huffman_lookahead.rs'
        Old = '==> 1 <= (#[trigger] table[index]).bits <= root,'
        New = '==> 1 <= (#[trigger] table[index]).bits < root,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-repeat-extra-value'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'let extra = buffer::peek_bits(*word, extra_bits) as u16;'
        New = 'let extra = buffer::peek_bits(*word, extra_bits) as u16 + 0;'
        Failure = $null
    },
    @{
        Name = 'wrong-repeat-extra-width'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = '2usize'
        New = '3usize'
        Failure = 'assertion failed'
    },
    @{
        Name = 'omitted-repeat-code-consumption'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'buffer::consume_bits(word, count, code_bits);'
        New = 'buffer::consume_bits(word, count, 0);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'omitted-repeat-extra-consumption'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'buffer::consume_bits(word, count, extra_bits as u8);'
        New = 'buffer::consume_bits(word, count, 0);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'accepted-repeat-extra-exhaustion'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'return (consumed, RepeatExtra::NeedInput);'
        New = 'return (consumed, RepeatExtra::Value(0));'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'premature-repeat-missing-previous'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'return (consumed, RepeatExtra::NeedInput);'
        New = 'return (consumed, RepeatExtra::MissingPrevious);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'lost-repeat-missing-previous'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'return (consumed, RepeatExtra::MissingPrevious);'
        New = 'return (consumed, RepeatExtra::Value(0));'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-repeat-extra-value'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'let extra = buffer::peek_bits(*word, extra_bits) as u16;'
        New = 'let extra = buffer::peek_bits(*word, extra_bits) as u16 + 1;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'unreported-repeat-extra-input-advance'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = '(consumed, RepeatExtra::Value(extra))'
        New = '(0, RepeatExtra::Value(extra))'
        Failure = 'assertion failed'
    },
    @{
        Name = 'false-independent-repeat-extra-bound'
        File = 'proofs\dynamic_header.rs'
        Old = 'ensures model::repeat_extra_value(source, code_bits, symbol) < model::repeat_extra_limit(symbol),'
        New = 'ensures model::repeat_extra_value(source, code_bits, symbol) + 1 < model::repeat_extra_limit(symbol),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-repeat-extra-fixture'
        File = 'proofs\dynamic_header.rs'
        Old = 'seq![true, false, true, true, false, true, false, false, true, true], 3, 18) == 101,'
        New = 'seq![true, false, true, true, false, true, false, false, true, true], 3, 18) == 100,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-paired-repeat-extra-width'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = '2usize'
        New = '(2usize + 0)'
        Additional = @(
            @{
                File = 'specs\dynamic_header.rs'
                Old = 'if symbol == 16 { 2 } else if symbol == 17 { 3 } else { 7 }'
                New = 'if symbol == 16 { 2 + 0 } else if symbol == 17 { 3 } else { 7 }'
            }
        )
        Failure = $null
    },
    @{
        Name = 'paired-wrong-repeat-extra-width'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = '2usize'
        New = '3usize'
        Additional = @(
            @{
                File = 'specs\dynamic_header.rs'
                Old = 'if symbol == 16 { 2 } else if symbol == 17 { 3 } else { 7 }'
                New = 'if symbol == 16 { 3 } else if symbol == 17 { 3 } else { 7 }'
            }
        )
        DiagnosticFile = 'proofs\dynamic_header.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-repeat-input-expansion'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'Some(repeat_decoded_length(lengths, have, total, symbol, extra))'
        New = 'Some(repeat_decoded_length(lengths, have, total, symbol, extra) && true)'
        Failure = $null
    },
    @{
        Name = 'skipped-repeat-input-expansion'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'Some(repeat_decoded_length(lengths, have, total, symbol, extra))'
        New = 'Some(true)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'masked-repeat-input-overrun'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'Some(repeat_decoded_length(lengths, have, total, symbol, extra))'
        New = 'Some({ let _result = repeat_decoded_length(lengths, have, total, symbol, extra); true })'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'inverted-repeat-input-result'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'Some(repeat_decoded_length(lengths, have, total, symbol, extra))'
        New = 'Some(!repeat_decoded_length(lengths, have, total, symbol, extra))'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'premature-repeat-input-error'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'RepeatExtra::NeedInput => (consumed, None),'
        New = 'RepeatExtra::NeedInput => (consumed, Some(false)),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'lost-repeat-input-missing-previous'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'RepeatExtra::MissingPrevious => (consumed, Some(false)),'
        New = 'RepeatExtra::MissingPrevious => (consumed, None),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'unreported-repeat-input-advance'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'let (consumed, outcome) = read_repeat_extra(word, count, input, code_bits, symbol, *have);'
        New = 'let (_consumed, outcome) = read_repeat_extra(word, count, input, code_bits, symbol, *have); let consumed = 0usize;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-repeat-input-progress'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'Some(repeat_decoded_length(lengths, have, total, symbol, extra))'
        New = 'Some({ let result = repeat_decoded_length(lengths, have, total, symbol, extra); *have += 1; result })'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'lost-repeat-input-truncation-frame'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'RepeatExtra::NeedInput => (consumed, None),'
        New = 'RepeatExtra::NeedInput => { if !lengths.is_empty() { lengths[0] = 0; } (consumed, None) },'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-repeat-input-fixture'
        File = 'proofs\dynamic_header.rs'
        Old = 'seq![7u16, 4, 4, 4, 4, 4]'
        New = 'seq![7u16, 4, 4, 4, 4, 5]'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-paired-repeat-input-error'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'RepeatExtra::MissingPrevious => (consumed, Some(false)),'
        New = 'RepeatExtra::MissingPrevious => (consumed, Some(false && true)),'
        Additional = @(
            @{
                File = 'specs\dynamic_header.rs'
                Old = 'None => false,'
                New = 'None => false || false,'
            }
        )
        Failure = $null
    },
    @{
        Name = 'paired-lost-repeat-input-error'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'RepeatExtra::MissingPrevious => (consumed, Some(false)),'
        New = 'RepeatExtra::MissingPrevious => (consumed, None),'
        Additional = @(
            @{
                File = 'specs\dynamic_header.rs'
                Old = 'None => false,'
                New = 'None => symbol == 16 && processed == 0 && after == before && final_processed == processed,'
            }
        )
        DiagnosticFile = 'proofs\dynamic_header.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-source-prefix-number'
        File = 'specs\huffman.rs'
        Old = 'crate::bit_specs::low_first_value(source.take(lengths[symbol] as int))'
        New = '(crate::bit_specs::low_first_value(source.take(lengths[symbol] as int)) + 0)'
        Failure = $null
    },
    @{
        Name = 'wrong-source-prefix-offset'
        File = 'specs\huffman.rs'
        Old = 'crate::bit_specs::low_first_value(source.take(lengths[symbol] as int))'
        New = 'crate::bit_specs::low_first_value(source.skip(1).take(lengths[symbol] as int))'
        DiagnosticFile = 'proofs\huffman_lookahead.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'rejected-exact-source-prefix'
        File = 'specs\huffman.rs'
        Old = 'lengths[symbol] <= source.len()'
        New = 'lengths[symbol] < source.len()'
        DiagnosticFile = 'proofs\huffman_lookahead.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-rfc-canonical-assignment'
        File = 'proofs\huffman_lookahead.rs'
        Old = 'model::canonical_code(seq![3u16, 3, 3, 3, 3, 2, 4, 4], 7) == 15,'
        New = 'model::canonical_code(seq![3u16, 3, 3, 3, 3, 2, 4, 4], 7) == 14,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-rfc-canonical-wire'
        File = 'proofs\huffman_lookahead.rs'
        Old = 'seq![false, true, true]),'
        New = 'seq![true, true, false]),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-source-prefix-readiness'
        File = 'proofs\huffman_lookahead.rs'
        Old = 'crate::bit_specs::buffered_bits(word, count))) == (entry.bits <= count),'
        New = 'crate::bit_specs::buffered_bits(word, count))) == (entry.bits < count),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-huffman-reversal-prefix-width'
        File = 'zlib-rs\src\inflate\inftrees\codes.rs'
        Old = 'result < huffman_specs::capacity(length as nat),'
        New = 'result < huffman_specs::capacity((length - 1) as nat),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-prefix-byte-accounting'
        File = 'proofs\bitreader.rs'
        Old = 'ensures first + model::needed_bytes((count as nat + 8 * first) as u8, target)'
        New = 'ensures (first + 0) + model::needed_bytes((count as nat + 8 * first) as u8, target)'
        Failure = $null
    },
    @{
        Name = 'reversed-raw-fill-composition'
        File = 'proofs\bitreader.rs'
        Old = 'ensures model::filled_word(before, count, after, first + second),'
        New = 'ensures model::filled_word(before, count, after, second + first),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'unreported-prefix-fill-bytes'
        File = 'proofs\bitreader.rs'
        Old = 'ensures first + model::needed_bytes((count as nat + 8 * first) as u8, target)'
        New = 'ensures model::needed_bytes((count as nat + 8 * first) as u8, target)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'overreported-capped-fill-bytes'
        File = 'proofs\bitreader.rs'
        Old = '} else { (available - first) as nat })'
        New = '} else { (available - first + 1) as nat })'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-selected-code-minimal-input'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = '&& result.0 == bit_specs::needed_bytes(*old(count), entry.bits as usize),'
        New = '&& result.0 == bit_specs::needed_bytes(*old(count), entry.bits as usize) + 0,'
        Failure = $null
    },
    @{
        Name = 'false-one-bit-code-minimal-input'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = '(root == 1 ==> result.0 == bit_specs::needed_bytes(*old(count), entry.bits as usize))'
        New = '(root == 1 ==> result.0 == bit_specs::needed_bytes(*old(count), entry.bits as usize) + 1)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-filled-low-prefix-projection'
        File = 'proofs\huffman_lookahead.rs'
        Old = '== (after as u32 as int) % model::capacity(available as nat),'
        New = '== ((after as u32 as int) + 1) % model::capacity(available as nat),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-symbol-step-byte-sum'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'let result = (first + second, outcome);'
        New = 'let result = (second + first, outcome);'
        Failure = $null
    },
    @{
        Name = 'unreported-symbol-step-input'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'let result = (first + second, outcome);'
        New = 'let result = (second, outcome);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-direct-symbol-consumption'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'buffer::consume_bits(word, count, bits);'
        New = 'buffer::consume_bits(word, count, bits - 1);'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-direct-symbol-value'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'push_decoded_length(lengths, have, symbol);'
        New = 'push_decoded_length(lengths, have, if symbol == 0 { 1 } else { symbol });'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'paired-wrong-direct-symbol-value'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        DiagnosticFile = 'proofs\dynamic_header.rs'
        Old = 'push_decoded_length(lengths, have, symbol);'
        New = 'push_decoded_length(lengths, have, if symbol == 0 { 1 } else { symbol });'
        Additional = @(@{
            File = 'specs\dynamic_header.rs'
            Old = 'if index == processed { value } else { before[index] }'
            New = 'if index == processed { if value == 0 { 1 } else { value } } else { before[index] }'
        })
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-paired-direct-symbol-value'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'push_decoded_length(lengths, have, symbol);'
        New = 'push_decoded_length(lengths, have, symbol + 0);'
        Additional = @(@{
            File = 'specs\dynamic_header.rs'
            Old = 'if index == processed { value } else { before[index] }'
            New = 'if index == processed { (value + 0) as u16 } else { before[index] }'
        })
        Failure = $null
    },
    @{
        Name = 'false-independent-symbol-step-fixture'
        File = 'proofs\dynamic_header.rs'
        Old = 'seq![7u16,0,9,9,9], 1, 2, 5,'
        New = 'seq![7u16,1,9,9,9], 1, 2, 5,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-empty-symbol-fixture'
        File = 'proofs\dynamic_header.rs'
        Old = 'seq![0u16,9], 0, 1, 2,'
        New = 'seq![1u16,9], 0, 1, 2,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-symbol-step-input-suffix'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'let remaining = &input[first..];'
        New = 'let remaining = &input[..input.len() - first];'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-selected-repeat-symbol'
        File = 'zlib-rs\src\inflate\header_lengths.rs'
        Old = 'let result = read_repeat_lengths(word, count, input, bits, symbol, lengths, have, total);'
        New = 'let result = read_repeat_lengths(word, count, input, bits, 18, lengths, have, total);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'equivalent-header-loop-advance'
        File = 'zlib-rs\src\inflate\inftrees\header_loop.rs'
        Old = 'advanced += consumed;'
        New = 'advanced = advanced + consumed;'
        Failure = $null
    },
    @{
        Name = 'equivalent-paired-header-loop-advance'
        File = 'zlib-rs\src\inflate\inftrees\header_loop.rs'
        Old = 'advanced += consumed;'
        New = 'advanced += consumed + 0;'
        Additional = @(
            @{
                File = 'specs\header_loop.rs'
                Old = 'before.advanced <= after.advanced <= pending.len() / 8'
                New = 'before.advanced + 0 <= after.advanced <= pending.len() / 8'
            }
        )
        Failure = $null
    },
    @{
        Name = 'unreported-header-loop-input'
        File = 'zlib-rs\src\inflate\inftrees\header_loop.rs'
        Old = '(advanced, Some(true))'
        New = '(0, Some(true))'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-symbol-length-loop-input-suffix'
        File = 'zlib-rs\src\inflate\inftrees\header_loop.rs'
        Old = 'let remaining = &input[advanced..];'
        New = 'let remaining = &input[..input.len() - advanced];'
        Failure = 'assertion failed'
    },
    @{
        Name = 'premature-header-loop-completion'
        File = 'zlib-rs\src\inflate\inftrees\header_loop.rs'
        Old = 'if outcome != Some(true) {'
        New = 'if outcome != Some(true) || *have < total {'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'ignored-header-loop-data-error'
        File = 'zlib-rs\src\inflate\inftrees\header_loop.rs'
        Old = 'if outcome != Some(true) {'
        New = 'if outcome.is_none() {'
        Failure = 'decreases not satisfied'
    },
    @{
        Name = 'nondecreasing-header-loop'
        File = 'zlib-rs\src\inflate\inftrees\header_loop.rs'
        Old = 'decreases total - *have,'
        New = 'decreases total,'
        Failure = 'decreases not satisfied'
    },
    @{
        Name = 'wrong-header-loop-stop-policy'
        File = 'specs\header_loop.rs'
        Old = 'if outcome == Some(true) {'
        New = 'if outcome.is_some() {'
        DiagnosticFile = 'proofs\header_loop.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-header-loop-completion'
        File = 'proofs\header_loop.rs'
        Old = 'model::state(seq![7u16,0,0,0,0], 5, 0, 4, 1, 4), Some(true)),'
        New = 'model::state(seq![7u16,1,0,0,0], 5, 0, 4, 1, 4), Some(true)),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-header-loop-suspension'
        File = 'proofs\header_loop.rs'
        Old = 'model::state(seq![7u16,0,9,9,9], 2, 1, 1, 0, 1), None),'
        New = 'model::state(seq![7u16,0,9,9,9], 2, 1, 1, 0, 1), Some(false)),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-empty-header-eob'
        File = 'proofs\header_loop.rs'
        Old = 'ensures after.lengths[256] == 0,'
        New = 'ensures after.lengths[256] == 1,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-header-eob-check'
        File = 'zlib-rs\src\inflate\inftrees\header_loop.rs'
        Old = 'if lengths[256] == 0 {'
        New = 'if 0 == lengths[256] {'
        Failure = $null
    },
    @{
        Name = 'equivalent-paired-header-eob-check'
        File = 'zlib-rs\src\inflate\inftrees\header_loop.rs'
        Old = 'if lengths[256] == 0 {'
        New = 'if lengths[256] < 1 {'
        Additional = @(
            @{
                File = 'specs\header_loop.rs'
                Old = '&& after.lengths[256] == 0,'
                New = '&& after.lengths[256] < 1,'
            }
        )
        Failure = $null
    },
    @{
        Name = 'wrong-header-eob-index'
        File = 'zlib-rs\src\inflate\inftrees\header_loop.rs'
        Old = 'if lengths[256] == 0 {'
        New = 'if lengths[255] == 0 {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'skipped-header-eob-check'
        File = 'zlib-rs\src\inflate\inftrees\header_loop.rs'
        Old = 'if lengths[256] == 0 {'
        New = 'if false {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'premature-header-eob-error'
        File = 'zlib-rs\src\inflate\inftrees\header_loop.rs'
        Old = 'None => HeaderOutcome::NeedInput,'
        New = 'None => HeaderOutcome::MissingEob,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'lost-header-repeat-error'
        File = 'zlib-rs\src\inflate\inftrees\header_loop.rs'
        Old = 'Some(false) => HeaderOutcome::InvalidRepeat,'
        New = 'Some(false) => HeaderOutcome::NeedInput,'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-header-eob-message'
        File = 'zlib-rs\src\inflate\inftrees\header_loop.rs'
        Old = 'Self::MissingEob => Some("invalid code -- missing end-of-block\0"),'
        New = 'Self::MissingEob => Some("invalid bit length repeat\0"),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-header-repeat-message'
        File = 'zlib-rs\src\inflate\inftrees\header_loop.rs'
        Old = 'Self::InvalidRepeat => Some("invalid bit length repeat\0"),'
        New = 'Self::InvalidRepeat => Some("invalid code -- missing end-of-block\0"),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-header-completion'
        File = 'proofs\header_loop.rs'
        Old = 'crate::huffman::HeaderOutcome::Complete),'
        New = 'crate::huffman::HeaderOutcome::MissingEob),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-header-suspension'
        File = 'proofs\header_loop.rs'
        Old = 'crate::huffman::HeaderOutcome::NeedInput),'
        New = 'crate::huffman::HeaderOutcome::MissingEob),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-header-repeat'
        File = 'proofs\header_loop.rs'
        Old = 'crate::huffman::HeaderOutcome::InvalidRepeat),'
        New = 'crate::huffman::HeaderOutcome::MissingEob),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'paired-wrong-header-eob-value'
        File = 'zlib-rs\src\inflate\inftrees\header_loop.rs'
        Old = 'if lengths[256] == 0 {'
        New = 'if lengths[256] == 1 {'
        Additional = @(
            @{
                File = 'zlib-rs\src\inflate\inftrees\header_loop.rs'
                Old = '<==> *final(have) == total && final(lengths)@[256] == 0,'
                New = '<==> *final(have) == total && final(lengths)@[256] == 1,'
            },
            @{
                File = 'zlib-rs\src\inflate\inftrees\header_loop.rs'
                Old = '<==> *final(have) == total && final(lengths)@[256] != 0,'
                New = '<==> *final(have) == total && final(lengths)@[256] != 1,'
            },
            @{
                File = 'specs\header_loop.rs'
                Old = '&& after.lengths[256] == 0,'
                New = '&& after.lengths[256] == 1,'
            },
            @{
                File = 'specs\header_loop.rs'
                Old = '&& after.lengths[256] != 0,'
                New = '&& after.lengths[256] != 1,'
            }
        )
        DiagnosticFile = 'proofs\header_loop.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-header-constructor-advance'
        File = 'zlib-rs\src\inflate\inftrees\header_start.rs'
        Old = 'let advanced = first + second;'
        New = 'let advanced = second + first;'
        Failure = $null
    },
    @{
        Name = 'equivalent-paired-header-constructor-reset'
        File = 'zlib-rs\src\inflate\inftrees\header_start.rs'
        Old = '*have = 0;'
        New = '*have = 0 + 0;'
        Additional = @(
            @{
                File = 'specs\header_producer.rs'
                Old = 'lengths::state(middle.lengths, 0, middle.word, middle.count, 0, 0)'
                New = 'lengths::state(middle.lengths, 0 + 0, middle.word, middle.count, 0, 0)'
            }
        )
        Failure = $null
    },
    @{
        Name = 'missing-header-constructor-reset'
        File = 'zlib-rs\src\inflate\inftrees\header_start.rs'
        Old = '*have = 0;'
        New = '*have = 19;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'unreported-header-constructor-input'
        File = 'zlib-rs\src\inflate\inftrees\header_start.rs'
        Old = 'let advanced = first + second;'
        New = 'let advanced = second;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-header-constructor-input-suffix'
        File = 'zlib-rs\src\inflate\inftrees\header_start.rs'
        Old = 'let remaining = &input[first..];'
        New = 'let remaining = &input[..input.len() - first];'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-header-constructor-root'
        File = 'zlib-rs\src\inflate\inftrees\header_start.rs'
        Old = 'super::read_length_header(word, count, remaining, table, root, lens, have, total);'
        New = 'super::read_length_header(word, count, remaining, table, 7, lens, have, total);'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-header-constructor-error-stage'
        File = 'zlib-rs\src\inflate\inftrees\header_start.rs'
        Old = 'return (first, HeaderReadOutcome::NeedAlphabet);'
        New = 'return (first, HeaderReadOutcome::InvalidAlphabet);'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-header-constructor-used-count'
        File = 'zlib-rs\src\inflate\inftrees\header_start.rs'
        Old = 'Some(InflateTable::Success { root, used }) => (root, used),'
        New = 'Some(InflateTable::Success { root, used: _ }) => (root, 0),'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'false-independent-header-producer-progress'
        File = 'proofs\header_producer.rs'
        Old = '0, 0, 0, 0, 12), Seq::empty(), 4, 257,'
        New = '1, 0, 0, 0, 12), Seq::empty(), 4, 257,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-header-producer-metadata'
        File = 'proofs\header_producer.rs'
        Old = 'root: 1, used: 2, outcome: crate::huffman::HeaderOutcome::NeedInput }),'
        New = 'root: 1, used: 3, outcome: crate::huffman::HeaderOutcome::NeedInput }),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-header-producer-drop-coordinate'
        File = 'specs\header_producer.rs'
        Old = '(after.dropped - middle.dropped) as nat), decoded)'
        New = 'after.dropped as nat), decoded)'
        DiagnosticFile = 'zlib-rs\src\inflate\inftrees\header_start.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'paired-wrong-header-constructor-reset'
        File = 'zlib-rs\src\inflate\inftrees\header_start.rs'
        Old = '*have = 0;'
        New = '*have = 19;'
        Additional = @(
            @{
                File = 'zlib-rs\src\inflate\inftrees\header_start.rs'
                Old = 'lengths::state(middle.lengths, 0, middle.word, middle.count, 0, 0),'
                New = 'lengths::state(middle.lengths, 19, middle.word, middle.count, 0, 0),'
            },
            @{
                File = 'specs\header_producer.rs'
                Old = 'lengths::state(middle.lengths, 0, middle.word, middle.count, 0, 0)'
                New = 'lengths::state(middle.lengths, 19, middle.word, middle.count, 0, 0)'
            }
        )
        DiagnosticFile = 'proofs\header_producer.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'equivalent-dynamic-count-advance'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_start.rs'
        Old = 'let advanced = first + second;'
        New = 'let advanced = second + first;'
        Failure = $null
    },
    @{
        Name = 'equivalent-paired-dynamic-count-profile'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_start.rs'
        Old = 'if nlen > 286 || ndist > 30 {'
        New = 'if 286 < nlen || 30 < ndist {'
        Additional = @(
            @{
                File = 'specs\dynamic_start.rs'
                Old = 'nlen <= 286 && ndist <= 30'
                New = '286 >= nlen && 30 >= ndist'
            }
        )
        Failure = $null
    },
    @{
        Name = 'wrong-dynamic-count-profile'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_start.rs'
        Old = 'if nlen > 286 || ndist > 30 {'
        New = 'if nlen > 285 || ndist > 30 {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'paired-wrong-dynamic-count-profile'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_start.rs'
        Old = 'if nlen > 286 || ndist > 30 {'
        New = 'if nlen > 285 || ndist > 30 {'
        Additional = @(
            @{
                File = 'zlib-rs\src\inflate\inftrees\dynamic_start.rs'
                Old = '(counts.0 > 286 || counts.1 > 30),'
                New = '(counts.0 > 285 || counts.1 > 30),'
            },
            @{
                File = 'specs\dynamic_start.rs'
                Old = 'nlen <= 286 && ndist <= 30'
                New = 'nlen <= 285 && ndist <= 30'
            }
        )
        DiagnosticFile = 'proofs\dynamic_start.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-dynamic-count-progress-reset'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_start.rs'
        Old = '*have = 0;'
        New = '*have = 1;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-dynamic-count-alphabet-target'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_start.rs'
        Old = '        ncode,'
        New = '        4,'
        Failure = 'assertion failed'
    },
    @{
        Name = 'unreported-dynamic-count-input'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_start.rs'
        Old = 'let advanced = first + second;'
        New = 'let advanced = second;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-dynamic-count-input-suffix'
        File = 'zlib-rs\src\inflate\inftrees\dynamic_start.rs'
        Old = 'let remaining = &input[first..];'
        New = 'let remaining = &input[..];'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-dynamic-count-bit-width'
        File = 'specs\dynamic_start.rs'
        Old = '&& after.dropped == if counts.is_some() { 14nat } else { 0nat }'
        New = '&& after.dropped == if counts.is_some() { 13nat } else { 0nat }'
        DiagnosticFile = 'zlib-rs\src\inflate\inftrees\dynamic_start.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-dynamic-count-drop-coordinate'
        File = 'specs\dynamic_start.rs'
        Old = '(after.dropped - middle.dropped) as nat),'
        New = 'after.dropped as nat),'
        DiagnosticFile = 'zlib-rs\src\inflate\inftrees\dynamic_start.rs'
        Failure = 'assertion failed'
    },
    @{
        Name = 'false-independent-dynamic-count-progress'
        File = 'proofs\dynamic_start.rs'
        Old = '0, 0, 0, 0, 14),'
        New = '1, 0, 0, 0, 14),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-dynamic-count-metadata'
        File = 'proofs\dynamic_start.rs'
        Old = 'counts: (257, 1, 4), outcome: crate::huffman::HeaderReadOutcome::NeedAlphabet }),'
        New = 'counts: (257, 1, 5), outcome: crate::huffman::HeaderReadOutcome::NeedAlphabet }),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-subtable-link-cell'
        File = 'zlib-rs\src\inflate\inftrees\layout.rs'
        Old = 'table[prefix] = Code {'
        New = 'table[prefix + 0] = Code {'
        Failure = $null
    },
    @{
        Name = 'equivalent-paired-subtable-link-offset'
        File = 'zlib-rs\src\inflate\inftrees\layout.rs'
        Old = 'val: layout.next as u16,'
        New = 'val: (layout.next + 0) as u16,'
        Failure = $null
        Additional = @(@{
            File = 'specs\huffman.rs'
            Old = '&& entry.bits == root && entry.op == width && entry.val == next'
            New = '&& entry.bits == root && entry.op == width && entry.val == next + 0'
        })
    },
    @{
        Name = 'wrong-subtable-link-offset'
        File = 'zlib-rs\src\inflate\inftrees\layout.rs'
        Old = 'val: layout.next as u16,'
        New = 'val: (layout.next - 1) as u16,'
        Failure = 'assertion failed'
    },
    @{
        Name = 'paired-wrong-subtable-link-offset'
        File = 'zlib-rs\src\inflate\inftrees\layout.rs'
        Old = 'val: layout.next as u16,'
        New = 'val: (layout.next - 1) as u16,'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\huffman.rs'
        Additional = @(@{
            File = 'specs\huffman.rs'
            Old = '&& entry.bits == root && entry.op == width && entry.val == next'
            New = '&& entry.bits == root && entry.op == width && entry.val as int == next - 1'
        })
    },
    @{
        Name = 'wrong-subtable-link-width'
        File = 'zlib-rs\src\inflate\inftrees\layout.rs'
        Old = 'op: layout.width as u8,'
        New = 'op: root as u8,'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-subtable-link-root-bits'
        File = 'zlib-rs\src\inflate\inftrees\layout.rs'
        Old = 'bits: root as u8,'
        New = 'bits: (root + 1) as u8,'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-subtable-link-prefix'
        File = 'zlib-rs\src\inflate\inftrees\layout.rs'
        Old = 'table[prefix] = Code {'
        New = 'table[0] = Code {'
        Failure = 'assertion failed'
    },
    @{
        Name = 'subtable-link-write-after-rejection'
        File = 'zlib-rs\src\inflate\inftrees\layout.rs'
        Old = 'if !advance_layout(layout, counts, length, drop, max, kind, previous_size) {'
        New = 'if !advance_layout(layout, counts, length, drop, max, kind, previous_size) { table[prefix] = Code { op: 0, bits: 0, val: 0 };'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'reversed-subtable-link-rejection'
        File = 'zlib-rs\src\inflate\inftrees\layout.rs'
        Old = 'if !advance_layout(layout, counts, length, drop, max, kind, previous_size) {'
        New = 'if advance_layout(layout, counts, length, drop, max, kind, previous_size) {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-subtable-index-coordinate'
        File = 'specs\huffman.rs'
        Old = '((word as int) / capacity(entry.bits as nat))'
        New = '((word as int) / capacity(entry.bits as nat + 1))'
        DiagnosticFile = 'proofs\huffman.rs'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-subtable-link-fixture'
        File = 'proofs\huffman.rs'
        Old = 'model::subtable_index(Code { bits: 2, op: 2, val: 6 }, 15) == 9,'
        New = 'model::subtable_index(Code { bits: 2, op: 2, val: 6 }, 15) == 8,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-distance-subtable-width-sum'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'buffer::peek_bits(word, (root + width) as usize)'
        New = 'buffer::peek_bits(word, (width + root) as usize)'
        Failure = $null
    },
    @{
        Name = 'equivalent-paired-distance-subtable-base'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'link.val as usize + selected'
        New = 'selected + link.val as usize'
        Failure = $null
        Additional = @(@{
            File = 'specs\huffman.rs'
            Old = 'entry.val as int + ((word as int) / capacity(entry.bits as nat)) % capacity(entry.op as nat)'
            New = '((word as int) / capacity(entry.bits as nat)) % capacity(entry.op as nat) + entry.val as int'
        })
    },
    @{
        Name = 'wrong-distance-subtable-base'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'link.val as usize + selected'
        New = 'selected'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'paired-wrong-distance-subtable-base'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'link.val as usize + selected'
        New = 'selected'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\huffman.rs'
        Additional = @(
            @{
                File = 'specs\huffman.rs'
                Old = 'entry.val as int + ((word as int) / capacity(entry.bits as nat)) % capacity(entry.op as nat)'
                New = '((word as int) / capacity(entry.bits as nat)) % capacity(entry.op as nat)'
            },
            @{
                File = 'zlib-rs\src\inflate\inftrees.rs'
                Old = 'link.val <= result < link.val as int + huffman_specs::capacity(link.op as nat),'
                New = '0 <= result < huffman_specs::capacity(link.op as nat),'
            },
            @{
                File = 'zlib-rs\src\inflate\inftrees.rs'
                Old = 'next <= (link.val as int + selected as int) < used by {'
                New = 'next <= selected < used by {'
            }
        )
    },
    @{
        Name = 'wrong-distance-subtable-shift'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'let shifted = masked >> root;'
        New = 'let shifted = masked >> width;'
        Failure = 'assertion failed'
    },
    @{
        Name = 'wrong-distance-subtable-peek-width'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'buffer::peek_bits(word, (root + width) as usize)'
        New = 'buffer::peek_bits(word, width as usize)'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'truncated-distance-subtable-result'
        File = 'zlib-rs\src\inflate\inftrees.rs'
        Old = 'link.val as usize + selected'
        New = '((link.val as usize + selected) as u16) as usize'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-distance-subtable-model-quotient'
        File = 'specs\huffman.rs'
        Old = '((word as int) / capacity(entry.bits as nat))'
        New = '((word as int) / capacity(entry.op as nat))'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'zlib-rs\src\inflate\inftrees.rs'
    },
    @{
        Name = 'false-independent-distance-subtable-boundary'
        File = 'proofs\huffman.rs'
        Old = 'model::subtable_index(Code { bits: 1, op: 14, val: 65535 }, u64::MAX as nat) == 81918,'
        New = 'model::subtable_index(Code { bits: 1, op: 14, val: 65535 }, u64::MAX as nat) == 81917,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-distance-subtable-bitorder'
        File = 'proofs\huffman.rs'
        Old = 'model::subtable_index(Code { bits: 2, op: 1, val: 4 }, 13) == 5,'
        New = 'model::subtable_index(Code { bits: 2, op: 1, val: 4 }, 13) == 4,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-preparation-root-clamp'
        File = 'zlib-rs\src\inflate\inftrees\preparation.rs'
        Old = 'Ord::min(Ord::max(requested, min), max)'
        New = 'Ord::max(Ord::min(requested, max), min)'
        Failure = $null
    },
    @{
        Name = 'equivalent-paired-preparation-literal-capacity'
        File = 'zlib-rs\src\inflate\inftrees\preparation.rs'
        Old = 'used > ENOUGH_LENS'
        New = 'used > ENOUGH_LENS + 0'
        Failure = $null
        Additional = @(@{
            File = 'specs\table_preparation.rs'
            Old = 'h::Alphabet::LiteralLengths => used <= 1332,'
            New = 'h::Alphabet::LiteralLengths => used <= 1332 + 0,'
        })
    },
    @{
        Name = 'wrong-preparation-root-clamp'
        File = 'zlib-rs\src\inflate\inftrees\preparation.rs'
        Old = 'Ord::min(Ord::max(requested, min), max)'
        New = 'max'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'paired-wrong-preparation-root-clamp'
        File = 'zlib-rs\src\inflate\inftrees\preparation.rs'
        Old = 'Ord::min(Ord::max(requested, min), max)'
        New = 'if requested < min { min } else { max }'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\table_preparation.rs'
        Additional = @(@{
            File = 'specs\table_preparation.rs'
            Old = 'else { requested }'
            New = 'else { maximum }'
        })
    },
    @{
        Name = 'wrong-preparation-completeness-policy'
        File = 'zlib-rs\src\inflate\inftrees\preparation.rs'
        Old = 'analysis::analyze_and_sort_lengths(lens, matches!(kind, CodeType::Codes), work)'
        New = 'analysis::analyze_and_sort_lengths(lens, false, work)'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-preparation-invalid-result'
        File = 'zlib-rs\src\inflate\inftrees\preparation.rs'
        Old = 'return TablePreparation::Finished(InflateTable::InvalidCode)'
        New = 'return TablePreparation::Finished(InflateTable::Success { root: 1, used: 2 })'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-preparation-empty-code'
        File = 'zlib-rs\src\inflate\inftrees\preparation.rs'
        Old = 'table[1] = code;'
        New = 'table[1] = Code { op: 0, bits: 0, val: 0 };'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'modified-preparation-empty-workspace'
        File = 'zlib-rs\src\inflate\inftrees\preparation.rs'
        Old = 'table[0] = code;'
        New = 'table[0] = code; if !work.is_empty() { work[0] = 0; }'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-preparation-literal-capacity'
        File = 'zlib-rs\src\inflate\inftrees\preparation.rs'
        Old = 'used > ENOUGH_LENS'
        New = 'used > 1023'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'paired-wrong-preparation-literal-capacity'
        File = 'zlib-rs\src\inflate\inftrees\preparation.rs'
        Old = 'used > ENOUGH_LENS'
        New = 'used > 1023'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\table_preparation.rs'
        Additional = @(@{
            File = 'specs\table_preparation.rs'
            Old = 'h::Alphabet::LiteralLengths => used <= 1332,'
            New = 'h::Alphabet::LiteralLengths => used <= 1023,'
        })
    },
    @{
        Name = 'omitted-preparation-distance-capacity'
        File = 'zlib-rs\src\inflate\inftrees\preparation.rs'
        Old = 'if matches!(kind, CodeType::Dists) && used > ENOUGH_DISTS {'
        New = 'if false {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-preparation-root-used'
        File = 'zlib-rs\src\inflate\inftrees\preparation.rs'
        Old = 'used: layout.used,'
        New = 'used: layout.used - 1,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-preparation-entry-threshold'
        File = 'zlib-rs\src\inflate\inftrees\preparation.rs'
        Old = '        threshold,'
        New = '        threshold: 0,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'corrupted-preparation-histogram'
        File = 'zlib-rs\src\inflate\inftrees\preparation.rs'
        Old = '        count,'
        New = '        count: [0; 16],'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-preparation-profile-boundary'
        File = 'proofs\table_preparation.rs'
        Old = 'ensures model::root_capacity_allowed(Alphabet::LiteralLengths, 1024),'
        New = 'ensures model::root_capacity_allowed(Alphabet::LiteralLengths, 1333),'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-preparation-root-boundary'
        File = 'proofs\table_preparation.rs'
        Old = 'model::clamped_root(10, 1, 11) == 10,'
        New = 'model::clamped_root(10, 1, 11) == 11,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'equivalent-emission-consumed-width'
        File = 'zlib-rs\src\inflate\inftrees\emission.rs'
        Old = '        position.length - position.drop,'
        New = '        (position.length - position.drop) + 0,'
        Failure = $null
    },
    @{
        Name = 'equivalent-paired-emission-absolute-base'
        File = 'zlib-rs\src\inflate\inftrees\emission.rs'
        Old = '        layout,'
        New = '        &TableLayout { next: layout.next + 0, width: layout.width, used: layout.used },'
        Failure = $null
        Additional = @(@{
            File = 'specs\table_emission.rs'
            Old = 'h::table_replica(base, prefix, bits, width, index)'
            New = 'h::table_replica(base + 0, prefix, bits, width, index)'
        })
    },
    @{
        Name = 'wrong-emission-absolute-base'
        File = 'zlib-rs\src\inflate\inftrees\emission.rs'
        Old = '        layout,'
        New = '        &TableLayout { next: 0, width: layout.width, used: layout.used - layout.next },'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'paired-wrong-emission-absolute-base'
        File = 'zlib-rs\src\inflate\inftrees\emission.rs'
        Old = '        layout,'
        New = '        &TableLayout { next: 0, width: layout.width, used: layout.used - layout.next },'
        Failure = 'postcondition not satisfied'
        DiagnosticFile = 'proofs\table_emission.rs'
        Additional = @(@{
            File = 'specs\table_emission.rs'
            Old = 'h::table_replica(base, prefix, bits, width, index)'
            New = 'h::table_replica(0, prefix, bits, width, index)'
        })
    },
    @{
        Name = 'wrong-emission-prefix'
        File = 'zlib-rs\src\inflate\inftrees\emission.rs'
        Old = '        position.prefix,'
        New = '        0,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-emission-consumed-width'
        File = 'zlib-rs\src\inflate\inftrees\emission.rs'
        Old = '        position.length - position.drop,'
        New = '        position.length,'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-emission-drop'
        File = 'zlib-rs\src\inflate\inftrees\emission.rs'
        Old = '        position.drop,'
        New = '        0,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-emission-symbol'
        File = 'zlib-rs\src\inflate\inftrees\emission.rs'
        Old = 'let entry = entries::make_entry('
        New = 'let symbol = 0; let entry = entries::make_entry('
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'wrong-emission-threshold'
        File = 'zlib-rs\src\inflate\inftrees\emission.rs'
        Old = '        parameters.2,'
        New = '        0,'
        Failure = 'precondition not satisfied'
    },
    @{
        Name = 'wrong-emission-returned-size'
        File = 'zlib-rs\src\inflate\inftrees\emission.rs'
        Old = '    (entry, previous_size)'
        New = '    (entry, previous_size - 1)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'clobbered-emission-outside-cell'
        File = 'zlib-rs\src\inflate\inftrees\emission.rs'
        Old = '    (entry, previous_size)'
        New = '    { table[0] = Code { bits: 0, op: 0, val: 0 }; (entry, previous_size) }'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'omitted-emission-replication'
        File = 'zlib-rs\src\inflate\inftrees\emission.rs'
        Old = 'let previous_size = replicate::replicate_entry('
        New = 'let previous_size = layout.used - layout.next; /* replicate::replicate_entry('
        Failure = 'postcondition not satisfied'
        Additional = @(@{
            File = 'zlib-rs\src\inflate\inftrees\emission.rs'
            Old = '    (entry, previous_size)'
            New = '    */ (entry, previous_size)'
        })
    },
    @{
        Name = 'wrong-emission-returned-entry'
        File = 'zlib-rs\src\inflate\inftrees\emission.rs'
        Old = '    (entry, previous_size)'
        New = '    (Code { bits: 0, op: 0, val: 0 }, previous_size)'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-emission-cell'
        File = 'proofs\table_emission.rs'
        Old = 'Seq::new(24, |index: int| if index == 9 || index == 17 {'
        New = 'Seq::new(24, |index: int| if index == 9 || index == 18 {'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-emission-link-offset'
        File = 'proofs\table_emission.rs'
        Old = 'h::subtable_index(Code { bits: 2, op: 4, val: 4 }, 53) == 17,'
        New = 'h::subtable_index(Code { bits: 2, op: 4, val: 4 }, 53) == 16,'
        Failure = 'postcondition not satisfied'
    },
    @{
        Name = 'false-independent-emission-eob-role'
        File = 'proofs\table_emission.rs'
        Old = 'entry.op & 32 != 0 ==> matches!(alphabet, Alphabet::LiteralLengths) && symbol == 256,'
        New = 'entry.op & 32 != 0 ==> matches!(alphabet, Alphabet::LiteralLengths) && symbol == 255,'
        Failure = 'postcondition not satisfied'
    }
)

$duplicateCases = @($cases | Group-Object -Property Name | Where-Object Count -gt 1)
if ($duplicateCases.Count -gt 0) {
    throw "Control names must be unique: $($duplicateCases.Name -join ', ')"
}

if ($Controls.Count -gt 0) {
    $unknown = @($Controls | Where-Object { $_ -notin $cases.Name })
    if ($unknown.Count -gt 0) { throw "Unknown controls: $($unknown -join ', ')" }
    $cases = @($cases | Where-Object { $_.Name -in $Controls })
}

$baseline = Join-Path $EvidenceDirectory 'baseline'
$hashes = [ordered]@{}
foreach ($file in $files) {
    $destination = Join-Path $baseline $file
    New-Item -ItemType Directory -Force -Path (Split-Path $destination) | Out-Null
    Copy-Item -LiteralPath (Join-Path $root $file) -Destination $destination
    $hashes[$file] = (Get-FileHash -LiteralPath $destination -Algorithm SHA256).Hash
}
$hashes | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $EvidenceDirectory 'baseline-source-sha256.json')

$results = foreach ($case in $cases) {
    $copy = Join-Path $EvidenceDirectory $case.Name
    foreach ($file in $files) {
        $destination = Join-Path $copy $file
        New-Item -ItemType Directory -Force -Path (Split-Path $destination) | Out-Null
        Copy-Item -LiteralPath (Join-Path $baseline $file) -Destination $destination
    }
    $mutations = @($case)
    if ($case.Additional) { $mutations += @($case.Additional) }
    $mutatedHashes = [ordered]@{}
    foreach ($mutation in $mutations) {
        $changed = Join-Path $copy $mutation.File
        $source = [IO.File]::ReadAllText($changed)
        if ([regex]::Matches($source, [regex]::Escape($mutation.Old)).Count -ne 1) {
            throw "Mutation must bind exactly once: $($case.Name) $($mutation.File)"
        }
        [IO.File]::WriteAllText($changed, $source.Replace($mutation.Old, $mutation.New))
        $mutatedHashes[$mutation.File] = $null
    }
    foreach ($file in @($mutatedHashes.Keys)) {
        $mutatedHashes[$file] = (Get-FileHash -LiteralPath (Join-Path $copy $file) -Algorithm SHA256).Hash
    }
    $stdout = Join-Path $copy 'stdout.log'
    $stderr = Join-Path $copy 'stderr.log'
    # Reuse only pinned dependencies; always discard the application proof cache.
    & cargo +1.99.1 clean --manifest-path (Join-Path $copy 'verus\Cargo.toml') `
        --target-dir $build --package zlib-rs-verification `
        1> (Join-Path $copy 'application-clean.stdout.log') `
        2> (Join-Path $copy 'application-clean.stderr.log')
    if ($LASTEXITCODE -ne 0) { throw "Application cache cleanup failed: $copy" }
    & cargo +1.99.1 verus verify --manifest-path (Join-Path $copy 'verus\Cargo.toml') `
        --locked --offline --target-dir $build `
        --fwd-verus-args-to roots -- --no-cheating 1> $stdout 2> $stderr
    $code = $LASTEXITCODE
    $output = [IO.File]::ReadAllText($stdout) + [IO.File]::ReadAllText($stderr)
    $summaries = [regex]::Matches($output, 'verification results:: (\d+) verified, (\d+) errors')
    if ($summaries.Count -eq 0) {
        throw "No actual proof summary for $($case.Name); see $copy"
    }
    $summary = $summaries[$summaries.Count - 1]
    $diagnosticFile = if ($case.DiagnosticFile) { $case.DiagnosticFile } else { $case.File }
    if ($case.Failure) {
        if ($code -eq 0 -or [int]$summary.Groups[2].Value -eq 0 `
            -or -not $output.Contains($case.Failure) `
            -or -not $output.Contains((Split-Path $diagnosticFile -Leaf)) `
            -or (Test-NonsemanticFailure $output)) {
            throw "Not the intended semantic rejection for $($case.Name); see $copy"
        }
    } elseif ($code -ne 0 -or [int]$summary.Groups[1].Value -eq 0 `
        -or [int]$summary.Groups[2].Value -ne 0) {
        throw "Equivalent control did not verify; see $copy"
    }
    [pscustomobject]@{
        control = $case.Name
        cargo_build_target = $Target
        exit = $code
        verified = [int]$summary.Groups[1].Value
        errors = [int]$summary.Groups[2].Value
        expected_diagnostic = $case.Failure
        mutated_file_sha256 = $mutatedHashes[$case.File]
        mutated_files_sha256 = $mutatedHashes
    }
}
$results | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $EvidenceDirectory 'results.json')
$results | Format-Table -AutoSize
Write-Output "Retained control transcripts: $EvidenceDirectory"
exit 0
