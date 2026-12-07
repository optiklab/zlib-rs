//! Same-source proof root. Only the modules explicitly imported here are covered.
#![cfg_attr(rustfmt, rustfmt::skip)]
#![cfg(verus_keep_ghost)]
#![cfg_attr(verus_keep_ghost, feature(proc_macro_hygiene, cfg_eval))]

#[path = "../zlib-rs/src/return_code.rs"]
mod return_code;
pub use return_code::ReturnCode;

#[path = "../zlib-rs/src/inflate_flush.rs"]
mod inflate_flush;
pub use inflate_flush::InflateFlush;

#[path = "../zlib-rs/src/allocate/geometry.rs"]
mod allocation_geometry;

#[path = "../zlib-rs/src/inflate/allocation_layout.rs"]
mod allocation_layout;
#[path = "../zlib-rs/src/inflate/allocation_partition.rs"]
mod allocation_partition;

#[path = "../zlib-rs/src/inflate/reset_config.rs"]
mod reset_config;
#[path = "../zlib-rs/src/inflate/reset_state.rs"]
mod reset_state;
#[path = "../zlib-rs/src/inflate/dictionary.rs"]
mod dictionary;
#[cfg(not(feature = "scoped"))]
#[path = "../zlib-rs/src/deflate/window/owned.rs"]
mod encoder_window_owned;
#[cfg(feature = "scoped")]
mod encoder_window_owned {
    include!("../zlib-rs/src/deflate/window/owned.rs");
    mod raw_input {
        include!("../zlib-rs/src/deflate/window/raw_input.rs");
    }
    mod input_tail {
        include!("../zlib-rs/src/deflate/window/input_tail.rs");
    }
    mod raw_output {
        include!("../zlib-rs/src/deflate/window/raw_output.rs");
    }
}
#[cfg(target_arch = "x86")]
#[path = "../zlib-rs/src/deflate/compare256.rs"]
mod encoder_compare256;
#[path = "../zlib-rs/src/deflate/sym_buf/owned.rs"]
mod symbol_buffer_owned;
#[path = "../zlib-rs/src/deflate/pending/owned.rs"]
mod pending_owned;
#[path = "../zlib-rs/src/deflate/bit_writer.rs"]
mod bit_writer_owned;

#[path = "../zlib-rs/src/inflate/output_count.rs"]
mod output_count;
#[path = "../proofs/output_count.rs"]
mod output_count_proofs;

#[path = "../zlib-rs/src/inflate/input_count.rs"]
mod input_count;
#[path = "../proofs/input_count.rs"]
mod input_count_proofs;

#[path = "../zlib-rs/src/inflate/wrapper_word.rs"]
mod wrapper_word;
#[path = "../proofs/wrapper_word.rs"]
mod wrapper_word_proofs;
#[path = "../specs/wrapper_word.rs"]
mod wrapper_word_specs;

#[path = "../zlib-rs/src/inflate/gzip_header.rs"]
mod gzip_header;
#[path = "../proofs/gzip_header.rs"]
mod gzip_header_proofs;
#[path = "../specs/gzip_header.rs"]
mod gzip_header_specs;
#[path = "../zlib-rs/src/inflate/header_storage.rs"]
mod header_storage;

#[path = "../zlib-rs/src/inflate/zlib_header.rs"]
mod zlib_header;
#[path = "../proofs/zlib_header.rs"]
mod zlib_header_proofs;
#[path = "../specs/zlib_header.rs"]
mod zlib_header_specs;

#[path = "../zlib-rs/src/inflate/block_start.rs"]
mod block_start;
#[path = "../proofs/block_start.rs"]
mod block_start_proofs;
#[path = "../specs/block_start.rs"]
mod block_start_specs;

#[path = "../zlib-rs/src/inflate/stored_copy.rs"]
mod stored_copy;

#[path = "../zlib-rs/src/inflate/stored_start.rs"]
mod stored_start;
#[path = "../proofs/stored_start.rs"]
mod stored_start_proofs;
#[path = "../specs/stored_start.rs"]
mod stored_start_specs;

#[path = "../zlib-rs/src/deflate/stored_frame.rs"]
mod stored_frame;

#[path = "../zlib-rs/src/deflate/stored_block.rs"]
mod stored_block;
#[path = "../proofs/stored_block.rs"]
mod stored_block_proofs;
#[path = "../specs/stored_block.rs"]
mod stored_block_specs;
#[path = "../zlib-rs/src/inflate/stored_length.rs"]
mod stored_length;
#[path = "../specs/stored_length.rs"]
mod stored_length_specs;

#[path = "../zlib-rs/src/deflate/fixed_frame.rs"]
mod fixed_frame;

#[path = "../proofs/encoder_fixed_history.rs"]
mod encoder_fixed_history_proofs;
#[path = "../proofs/encoder_history.rs"]
mod encoder_history_proofs;
#[path = "../specs/encoder_history.rs"]
mod encoder_history_specs;
#[path = "../proofs/encoder_match_prefix.rs"]
mod encoder_match_prefix_proofs;
#[path = "../specs/encoder_match_prefix.rs"]
mod encoder_match_prefix_specs;
#[path = "../proofs/encoder_payload_history.rs"]
mod encoder_payload_history_proofs;
#[path = "../zlib-rs/src/deflate/huff_token.rs"]
mod huff_token;
#[path = "../zlib-rs/src/deflate/match_prefix.rs"]
mod match_prefix;
#[path = "../specs/payload_history.rs"]
mod payload_history_specs;
#[path = "../zlib-rs/src/deflate/rle_token.rs"]
mod rle_token;
#[path = "../zlib-rs/src/deflate/window_cursor.rs"]
mod window_cursor;
#[path = "../zlib-rs/src/deflate/window_read.rs"]
mod window_read;
#[path = "../zlib-rs/src/deflate/window_slide.rs"]
mod window_slide;
#[path = "../zlib-rs/src/deflate/hash_slide.rs"]
mod hash_slide;
#[path = "../zlib-rs/src/deflate/hash_chain.rs"]
mod hash_chain;
#[path = "../zlib-rs/src/deflate/allocation_copy.rs"]
mod allocation_copy;
#[path = "../zlib-rs/src/deflate/hash_head.rs"]
mod hash_head;
#[path = "../zlib-rs/src/deflate/hash_insert.rs"]
mod hash_insert;
#[path = "../zlib-rs/src/deflate/hash_batch.rs"]
mod hash_batch;
#[path = "../zlib-rs/src/deflate/hash_roll_batch.rs"]
mod hash_roll_batch;
#[path = "../zlib-rs/src/deflate/hash_input.rs"]
mod hash_input;
#[path = "../zlib-rs/src/deflate/hash_value.rs"]
mod hash_value;

#[path = "../zlib-rs/src/deflate/dynamic_frame.rs"]
mod dynamic_frame;
#[path = "../zlib-rs/src/deflate/dynamic_stream.rs"]
mod dynamic_stream;
#[path = "../specs/encoder_dynamic_stream.rs"]
mod encoder_dynamic_stream_specs;
#[path = "../proofs/encoder_header_prefix.rs"]
mod encoder_header_prefix_proofs;
#[path = "../specs/encoder_header_prefix.rs"]
mod encoder_header_prefix_specs;
#[path = "../specs/encoder_header_stream.rs"]
mod encoder_header_stream_specs;
#[path = "../proofs/encoder_match.rs"]
mod encoder_match_proofs;
#[path = "../specs/encoder_match.rs"]
mod encoder_match_specs;
#[path = "../proofs/encoder_match_words.rs"]
mod encoder_match_word_proofs;
#[path = "../specs/encoder_match_words.rs"]
mod encoder_match_word_specs;
#[path = "../proofs/encoder_payload.rs"]
mod encoder_payload_proofs;
#[path = "../specs/encoder_payload.rs"]
mod encoder_payload_specs;
#[path = "../zlib-rs/src/deflate/header_counts.rs"]
mod header_counts;
#[path = "../zlib-rs/src/deflate/header_prefix.rs"]
mod header_prefix;
#[path = "../zlib-rs/src/deflate/header_run.rs"]
mod header_run;
#[path = "../zlib-rs/src/deflate/header_stream.rs"]
mod header_stream;
#[path = "../zlib-rs/src/deflate/header_token.rs"]
mod header_token;
#[path = "../zlib-rs/src/deflate/header_tree.rs"]
mod header_tree;
#[path = "../zlib-rs/src/deflate/header_words.rs"]
mod header_words;
#[path = "../zlib-rs/src/deflate/match_codes.rs"]
mod match_codes;
#[path = "../zlib-rs/src/deflate/match_tables.rs"]
mod match_tables;
#[path = "../zlib-rs/src/deflate/match_words.rs"]
mod match_words;

#[path = "../zlib-rs/src/trace.rs"]
mod trace;
pub(crate) use trace::trace;
#[path = "../proofs/encoder_tree_sequence.rs"]
mod encoder_tree_sequence_proofs;
#[path = "../zlib-rs/src/deflate/tree_sequence.rs"]
mod tree_sequence;

#[path = "../zlib-rs/src/code.rs"]
mod code;
pub(crate) use code::Code;
#[path = "../zlib-rs/src/table_constants.rs"]
mod table_constants;
pub(crate) use table_constants::{ENOUGH_DISTS, ENOUGH_LENS};

#[path = "../zlib-rs/src/adler32/constants.rs"]
mod constants;
#[path = "../proofs/adler32.rs"]
mod proofs;
#[path = "../specs/adler32.rs"]
mod specs;
use constants::NMAX;
#[path = "../zlib-rs/src/adler32/combine.rs"]
mod combine;
#[path = "../zlib-rs/src/adler32/generic.rs"]
mod generic;
#[cfg(target_arch = "x86")]
#[path = "../zlib-rs/src/adler32/dispatch.rs"]
mod adler_dispatch;
#[path = "../zlib-rs/src/adler32/short.rs"]
mod short;

#[path = "../zlib-rs/src/deflate/bit_append.rs"]
mod bit_append;
#[path = "../proofs/bit_append.rs"]
mod bit_append_proofs;
#[path = "../zlib-rs/src/deflate/bit_flush.rs"]
mod bit_flush;
#[path = "../proofs/bit_flush.rs"]
mod bit_flush_proofs;
#[path = "../zlib-rs/src/deflate/bit_overflow.rs"]
mod bit_overflow;
#[path = "../proofs/bit_overflow.rs"]
mod bit_overflow_proofs;
#[path = "../zlib-rs/src/deflate/bit_send.rs"]
mod bit_send;
#[path = "../zlib-rs/src/deflate/block_cost.rs"]
mod block_cost;
#[path = "../zlib-rs/src/deflate/block_header.rs"]
mod block_header;
#[path = "../proofs/block_header.rs"]
mod block_header_proofs;
#[path = "../specs/block_header.rs"]
mod block_header_specs;
#[path = "../zlib-rs/src/deflate/code_assign.rs"]
mod code_assign;
#[path = "../zlib-rs/src/deflate/code_bits.rs"]
mod code_bits;
#[path = "../zlib-rs/src/deflate/code_starts.rs"]
mod code_starts;
#[path = "../zlib-rs/src/deflate/dynamic_block.rs"]
mod dynamic_block;
#[path = "../proofs/encoder_block_cost.rs"]
mod encoder_block_cost_proofs;
#[path = "../specs/encoder_block_cost.rs"]
mod encoder_block_cost_specs;
#[path = "../zlib-rs/src/deflate/value.rs"]
mod encoder_value;
#[path = "../zlib-rs/src/deflate/fixed_block.rs"]
mod fixed_block;
pub(crate) use encoder_value::Value;
mod crc32;
#[path = "../zlib-rs/src/checksum_initial.rs"]
mod checksum_initial;
pub(crate) use checksum_initial::{ADLER32_INITIAL_VALUE, CRC32_INITIAL_VALUE};
#[path = "../proofs/crc_braid_block.rs"]
mod crc_braid_block_proofs;
#[path = "../proofs/crc_braid_fragments.rs"]
mod crc_braid_fragments_proofs;
#[path = "../proofs/crc_braid.rs"]
mod crc_braid_proofs;
#[path = "../specs/crc_braid.rs"]
mod crc_braid_specs;
#[path = "../proofs/crc_braid_stream.rs"]
mod crc_braid_stream_proofs;
#[path = "../proofs/crc_generator.rs"]
mod crc_generator_proofs;
#[path = "../proofs/crc32.rs"]
mod crc_proofs;
#[path = "../specs/crc32.rs"]
mod crc_specs;
#[path = "../proofs/crc_word_bytes.rs"]
mod crc_word_bytes_proofs;
#[path = "../proofs/crc_word.rs"]
mod crc_word_proofs;
#[path = "../proofs/crc_word_seed.rs"]
mod crc_word_seed_proofs;
#[path = "../specs/crc_word.rs"]
mod crc_word_specs;
#[path = "../proofs/crc_word_stream.rs"]
mod crc_word_stream_proofs;
#[path = "../specs/crc_word_stream.rs"]
mod crc_word_stream_specs;
#[path = "../proofs/encoder_code.rs"]
mod encoder_code_proofs;
#[path = "../specs/encoder_code.rs"]
mod encoder_code_specs;
#[path = "../proofs/encoder_fixed.rs"]
mod encoder_fixed_proofs;
#[path = "../specs/encoder_fixed.rs"]
mod encoder_fixed_specs;
#[path = "../proofs/encoder_heap_archive.rs"]
mod encoder_heap_archive_proofs;
#[path = "../specs/encoder_heap_archive.rs"]
mod encoder_heap_archive_specs;
#[path = "../proofs/encoder_heap_build_ready.rs"]
mod encoder_heap_build_ready_proofs;
#[path = "../proofs/encoder_heap_construct.rs"]
mod encoder_heap_construct_proofs;
#[path = "../proofs/encoder_heap_frequency_order.rs"]
mod encoder_heap_frequency_order_proofs;
#[path = "../specs/encoder_heap_frequency_order.rs"]
mod encoder_heap_frequency_order_specs;
#[path = "../proofs/encoder_heap_initial.rs"]
mod encoder_heap_initial_proofs;
#[path = "../specs/encoder_heap_initial.rs"]
mod encoder_heap_initial_specs;
#[path = "../proofs/encoder_heap_inventory.rs"]
mod encoder_heap_inventory_proofs;
#[path = "../specs/encoder_heap_inventory.rs"]
mod encoder_heap_inventory_specs;
#[path = "../proofs/encoder_heap_lengths.rs"]
mod encoder_heap_lengths_proofs;
#[path = "../specs/encoder_heap_lengths.rs"]
mod encoder_heap_lengths_specs;
#[path = "../proofs/encoder_heap_mass.rs"]
mod encoder_heap_mass_proofs;
#[path = "../specs/encoder_heap_mass.rs"]
mod encoder_heap_mass_specs;
#[path = "../proofs/encoder_heap_order.rs"]
mod encoder_heap_order_proofs;
#[path = "../specs/encoder_heap_order.rs"]
mod encoder_heap_order_specs;
#[path = "../proofs/encoder_heap_padding.rs"]
mod encoder_heap_padding_proofs;
#[path = "../specs/encoder_heap_padding.rs"]
mod encoder_heap_padding_specs;
#[path = "../specs/encoder_heap_preparation.rs"]
mod encoder_heap_preparation_specs;
#[path = "../proofs/encoder_heap_projection.rs"]
mod encoder_heap_projection_proofs;
#[path = "../specs/encoder_heap_projection.rs"]
mod encoder_heap_projection_specs;
#[path = "../proofs/encoder_heap.rs"]
mod encoder_heap_proofs;
#[path = "../proofs/encoder_heap_remove.rs"]
mod encoder_heap_remove_proofs;
#[path = "../specs/encoder_heap.rs"]
mod encoder_heap_specs;
#[path = "../proofs/encoder_length_assignment_ready.rs"]
mod encoder_length_assignment_ready_proofs;
#[path = "../proofs/encoder_length_balance_floor.rs"]
mod encoder_length_balance_floor_proofs;
#[path = "../proofs/encoder_length_balance.rs"]
mod encoder_length_balance_proofs;
#[path = "../specs/encoder_length_balance.rs"]
mod encoder_length_balance_specs;
#[path = "../proofs/encoder_length_completion_ready.rs"]
mod encoder_length_completion_ready_proofs;
#[path = "../proofs/encoder_length_cost.rs"]
mod encoder_length_cost_proofs;
#[path = "../proofs/encoder_length_cost_ready.rs"]
mod encoder_length_cost_ready_proofs;
#[path = "../specs/encoder_length_cost.rs"]
mod encoder_length_cost_specs;
#[path = "../proofs/encoder_length_encoded_cost.rs"]
mod encoder_length_encoded_cost_proofs;
#[path = "../specs/encoder_length_encoded_cost.rs"]
mod encoder_length_encoded_cost_specs;
#[path = "../proofs/encoder_length_entry.rs"]
mod encoder_length_entry_proofs;
#[path = "../specs/encoder_length_entry.rs"]
mod encoder_length_entry_specs;
#[path = "../proofs/encoder_length_histogram.rs"]
mod encoder_length_histogram_proofs;
#[path = "../specs/encoder_length_histogram.rs"]
mod encoder_length_histogram_specs;
#[path = "../specs/encoder_length_pipeline.rs"]
mod encoder_length_pipeline_specs;
#[path = "../proofs/encoder_length_product_bounds.rs"]
mod encoder_length_product_bounds_proofs;
#[path = "../proofs/encoder_length_rank_product.rs"]
mod encoder_length_rank_product_proofs;
#[path = "../proofs/encoder_length_ready.rs"]
mod encoder_length_ready_proofs;
#[path = "../proofs/encoder_length_reassign.rs"]
mod encoder_length_reassign_proofs;
#[path = "../specs/encoder_length_reassign.rs"]
mod encoder_length_reassign_specs;
#[path = "../proofs/encoder_length_strict_prefix.rs"]
mod encoder_length_strict_prefix_proofs;
#[path = "../zlib-rs/src/deflate/prime_bits.rs"]
mod encoder_prime;
#[path = "../proofs/encoder_prime.rs"]
mod encoder_prime_proofs;
#[path = "../proofs/encoder_scan_frequency.rs"]
mod encoder_scan_frequency_proofs;
#[path = "../proofs/encoder_symbols.rs"]
mod encoder_symbol_proofs;
#[path = "../specs/encoder_symbols.rs"]
mod encoder_symbol_specs;
#[path = "../proofs/encoder_tally.rs"]
mod encoder_tally_proofs;
#[path = "../proofs/encoder_tree_cursor.rs"]
mod encoder_tree_cursor_proofs;
#[path = "../specs/encoder_tree_cursor.rs"]
mod encoder_tree_cursor_specs;
#[path = "../proofs/encoder_tree_entry_ready.rs"]
mod encoder_tree_entry_ready_proofs;
#[path = "../proofs/encoder_tree.rs"]
mod encoder_tree_proofs;
#[path = "../proofs/encoder_tree_runs.rs"]
mod encoder_tree_run_proofs;
#[path = "../specs/encoder_tree_runs.rs"]
mod encoder_tree_run_specs;
#[path = "../specs/encoder_tree.rs"]
mod encoder_tree_specs;
#[path = "../proofs/encoder_tree_weight.rs"]
mod encoder_tree_weight_proofs;
#[path = "../specs/encoder_tree_weight.rs"]
mod encoder_tree_weight_specs;
#[path = "../zlib-rs/src/deflate/heap_build.rs"]
mod heap_build;
#[path = "../zlib-rs/src/deflate/heap_construct.rs"]
mod heap_construct;
#[path = "../zlib-rs/src/deflate/heap_dummy.rs"]
mod heap_dummy;
#[path = "../zlib-rs/src/deflate/heap_finish.rs"]
mod heap_finish;
#[path = "../zlib-rs/src/deflate/heap_init.rs"]
mod heap_init;
#[path = "../zlib-rs/src/deflate/heap_merge.rs"]
mod heap_merge;
#[path = "../zlib-rs/src/deflate/heap_order.rs"]
mod heap_order;
#[path = "../zlib-rs/src/deflate/heap_padding.rs"]
mod heap_padding;
#[path = "../zlib-rs/src/deflate/heap_parent.rs"]
mod heap_parent;
#[path = "../zlib-rs/src/deflate/heap_prepare.rs"]
mod heap_prepare;
#[path = "../zlib-rs/src/deflate/heap_remove.rs"]
mod heap_remove;
#[path = "../zlib-rs/src/deflate/heap_seed.rs"]
mod heap_seed;
#[path = "../zlib-rs/src/deflate/heap_sift.rs"]
mod heap_sift;
#[path = "../zlib-rs/src/deflate/length_balance.rs"]
mod length_balance;
#[path = "../zlib-rs/src/deflate/length_complete.rs"]
mod length_complete;
#[path = "../zlib-rs/src/deflate/length_finish.rs"]
mod length_finish;
#[path = "../zlib-rs/src/deflate/length_generate.rs"]
mod length_generate;
#[path = "../zlib-rs/src/deflate/length_histogram.rs"]
mod length_histogram;
#[path = "../zlib-rs/src/deflate/length_leaf.rs"]
mod length_leaf;
#[path = "../zlib-rs/src/deflate/length_pipeline.rs"]
mod length_pipeline;
#[path = "../zlib-rs/src/deflate/length_reassign.rs"]
mod length_reassign;
#[path = "../zlib-rs/src/deflate/static_distance.rs"]
mod static_distance;
#[path = "../zlib-rs/src/deflate/static_literal.rs"]
mod static_literal;
#[path = "../zlib-rs/src/deflate/static_tables.rs"]
mod static_tables;
#[path = "../zlib-rs/src/deflate/static_tree_desc.rs"]
mod static_tree_desc;
#[path = "../zlib-rs/src/deflate/symbol_buffer.rs"]
mod symbol_buffer;
#[path = "../zlib-rs/src/deflate/symbol_tally.rs"]
mod symbol_tally;
#[path = "../zlib-rs/src/deflate/tree_build.rs"]
mod tree_build;
#[path = "../zlib-rs/src/deflate/tree_cursor.rs"]
mod tree_cursor;
#[path = "../zlib-rs/src/deflate/tree_desc.rs"]
mod tree_desc;
#[path = "../zlib-rs/src/deflate/tree_extra.rs"]
mod tree_extra;
#[path = "../zlib-rs/src/deflate/tree_finish.rs"]
mod tree_finish;
#[path = "../zlib-rs/src/deflate/tree_frequencies.rs"]
mod tree_frequencies;
#[path = "../zlib-rs/src/deflate/tree_header.rs"]
mod tree_header;
#[path = "../zlib-rs/src/deflate/tree_heap.rs"]
mod tree_heap;
#[path = "../zlib-rs/src/deflate/tree_length.rs"]
mod tree_length;
#[path = "../zlib-rs/src/deflate/tree_parameters.rs"]
mod tree_parameters;
#[path = "../zlib-rs/src/deflate/tree_run.rs"]
mod tree_run;
#[path = "../zlib-rs/src/deflate/tree_scan.rs"]
mod tree_scan;
#[path = "../zlib-rs/src/deflate/tree_tally.rs"]
mod tree_tally;

#[path = "../proofs/pending.rs"]
mod pending_proofs;
#[path = "../specs/pending.rs"]
mod pending_specs;
#[path = "../zlib-rs/src/deflate/pending_state.rs"]
mod pending_state;
#[path = "../zlib-rs/src/deflate/pending_storage.rs"]
mod pending_storage;

#[path = "../proofs/bitreader.rs"]
mod bit_proofs;
#[path = "../specs/bitreader.rs"]
mod bit_specs;
#[path = "../zlib-rs/src/inflate/bitreader/sync_buffer.rs"]
mod bitreader;
#[path = "../zlib-rs/src/inflate/bitreader/buffer.rs"]
mod buffer;
#[path = "../zlib-rs/src/inflate/bitreader/input.rs"]
mod reader_input;
#[path = "../zlib-rs/src/inflate/bitreader/owned.rs"]
mod bitreader_owned;
#[path = "../proofs/canonical_intervals.rs"]
mod canonical_intervals;
#[path = "../proofs/capacity_bound.rs"]
mod capacity_bound_proofs;
#[path = "../specs/capacity_bound.rs"]
mod capacity_bound_specs;
#[path = "../proofs/child_emission.rs"]
mod child_emission_proofs;
#[path = "../proofs/closing_cost.rs"]
mod closing_cost_proofs;
#[path = "../specs/closing_cost.rs"]
mod closing_cost_specs;
#[path = "../proofs/constructor_cost.rs"]
mod constructor_cost_proofs;
#[path = "../specs/constructor_cost.rs"]
mod constructor_cost_specs;
#[path = "../proofs/constructor_pages.rs"]
mod constructor_pages_proofs;
#[path = "../specs/constructor_pages.rs"]
mod constructor_pages_specs;
#[path = "../proofs/constructor_table.rs"]
mod constructor_table_proofs;
#[path = "../specs/constructor_table.rs"]
mod constructor_table_specs;
#[path = "../proofs/dynamic_header.rs"]
mod dynamic_header_proofs;
#[path = "../specs/dynamic_header.rs"]
mod dynamic_header_specs;
#[path = "../proofs/dynamic_start.rs"]
mod dynamic_start_proofs;
#[path = "../specs/dynamic_start.rs"]
mod dynamic_start_specs;
#[path = "../zlib-rs/src/inflate/inffixed_tbl.rs"]
mod fixed_tables;
#[path = "../proofs/fixed_trees.rs"]
mod fixed_tree_proofs;
#[path = "../specs/fixed_trees.rs"]
mod fixed_tree_specs;
#[path = "../proofs/group_closing.rs"]
mod group_closing_proofs;
#[path = "../specs/group_closing.rs"]
mod group_closing_specs;
#[path = "../zlib-rs/src/inflate/header_lengths.rs"]
mod header_lengths;
#[path = "../proofs/header_loop.rs"]
mod header_loop_proofs;
#[path = "../specs/header_loop.rs"]
mod header_loop_specs;
#[path = "../proofs/header_producer.rs"]
mod header_producer_proofs;
#[path = "../specs/header_producer.rs"]
mod header_producer_specs;
#[path = "../zlib-rs/src/inflate/header_state.rs"]
mod header_state;
#[path = "../zlib-rs/src/inflate/header_tables.rs"]
mod header_tables;
#[path = "../specs/header_tables.rs"]
mod header_tables_specs;
#[path = "../specs/header_transition.rs"]
mod header_transition_specs;
#[path = "../proofs/histogram_cost.rs"]
mod histogram_cost_proofs;
#[path = "../specs/histogram_cost.rs"]
mod histogram_cost_specs;
#[path = "../zlib-rs/src/inflate/inftrees.rs"]
mod huffman;
#[path = "../proofs/huffman_decode.rs"]
mod huffman_decode;
#[path = "../proofs/huffman_lookahead.rs"]
mod huffman_lookahead;
#[path = "../proofs/huffman.rs"]
mod huffman_proofs;
#[path = "../specs/huffman.rs"]
mod huffman_specs;
#[path = "../proofs/linked_table.rs"]
mod linked_table_proofs;
#[path = "../specs/linked_table.rs"]
mod linked_table_specs;
#[path = "../zlib-rs/src/inflate/literal_output.rs"]
mod literal_output;
#[path = "../proofs/literal_output.rs"]
mod literal_output_proofs;
#[path = "../specs/literal_output.rs"]
mod literal_output_specs;
#[path = "../zlib-rs/src/inflate/match_append.rs"]
mod match_append;
#[path = "../proofs/match_append.rs"]
mod match_append_proofs;
#[path = "../zlib-rs/src/inflate/match_copy.rs"]
mod match_copy;
#[path = "../proofs/match_copy.rs"]
mod match_copy_proofs;
#[path = "../specs/match_copy.rs"]
mod match_copy_specs;
#[path = "../zlib-rs/src/inflate/match_fill.rs"]
mod match_fill;
#[path = "../zlib-rs/src/inflate/match_nonoverlap.rs"]
mod match_nonoverlap;
#[path = "../proofs/match_nonoverlap.rs"]
mod match_nonoverlap_proofs;
#[path = "../zlib-rs/src/inflate/match_progress.rs"]
mod match_progress;
#[path = "../proofs/match_progress.rs"]
mod match_progress_proofs;
#[path = "../zlib-rs/src/inflate/output_append.rs"]
mod output_append;
#[path = "../zlib-rs/src/inflate/output_copy.rs"]
mod output_copy;
#[path = "../proofs/output_copy.rs"]
mod output_copy_proofs;
#[path = "../specs/output_copy.rs"]
mod output_copy_specs;
#[path = "../proofs/page_source.rs"]
mod page_source_proofs;
#[path = "../specs/page_source.rs"]
mod page_source_specs;
#[path = "../zlib-rs/src/inflate/payload_child.rs"]
mod payload_child;
#[path = "../proofs/payload_child.rs"]
mod payload_child_proofs;
#[path = "../specs/payload_child.rs"]
mod payload_child_specs;
#[path = "../zlib-rs/src/inflate/payload_decode.rs"]
mod payload_decode;
#[path = "../proofs/payload_decode.rs"]
mod payload_decode_proofs;
#[path = "../specs/payload_decode.rs"]
mod payload_decode_specs;
#[path = "../zlib-rs/src/inflate/payload_distance.rs"]
mod payload_distance;
#[path = "../zlib-rs/src/inflate/payload_distance_extra.rs"]
mod payload_distance_extra;
#[path = "../proofs/payload_distance_extra.rs"]
mod payload_distance_extra_proofs;
#[path = "../specs/payload_distance_extra.rs"]
mod payload_distance_extra_specs;
#[path = "../proofs/payload_distance.rs"]
mod payload_distance_proofs;
#[path = "../specs/payload_distance.rs"]
mod payload_distance_specs;
#[path = "../zlib-rs/src/inflate/payload_extra.rs"]
mod payload_extra;
#[path = "../proofs/payload_extra.rs"]
mod payload_extra_proofs;
#[path = "../specs/payload_extra.rs"]
mod payload_extra_specs;
#[path = "../zlib-rs/src/inflate/payload_match.rs"]
mod payload_match;
#[path = "../proofs/payload_match.rs"]
mod payload_match_proofs;
#[path = "../specs/payload_match.rs"]
mod payload_match_specs;
#[path = "../zlib-rs/src/inflate/payload_root.rs"]
mod payload_root;
#[path = "../proofs/payload_root.rs"]
mod payload_root_proofs;
#[path = "../specs/payload_root.rs"]
mod payload_root_specs;
#[path = "../zlib-rs/src/inflate/payload_state.rs"]
mod payload_state;
#[path = "../proofs/payload_state.rs"]
mod payload_state_proofs;
#[path = "../specs/payload_state.rs"]
mod payload_state_specs;
#[path = "../zlib-rs/src/inflate/payload_symbol.rs"]
mod payload_symbol;
#[path = "../proofs/payload_symbol.rs"]
mod payload_symbol_proofs;
#[path = "../specs/payload_symbol.rs"]
mod payload_symbol_specs;
#[path = "../proofs/reader_state.rs"]
mod reader_state_proofs;
#[path = "../proofs/root_table.rs"]
mod root_table_proofs;
#[path = "../specs/root_table.rs"]
mod root_table_specs;
#[path = "../proofs/subtable_coverage.rs"]
mod subtable_coverage_proofs;
#[path = "../specs/subtable_coverage.rs"]
mod subtable_coverage_specs;
#[path = "../proofs/table_emission.rs"]
mod table_emission_proofs;
#[path = "../specs/table_emission.rs"]
mod table_emission_specs;
#[path = "../proofs/table_pages.rs"]
mod table_pages_proofs;
#[path = "../specs/table_pages.rs"]
mod table_pages_specs;
#[path = "../proofs/table_preparation.rs"]
mod table_preparation_proofs;
#[path = "../specs/table_preparation.rs"]
mod table_preparation_specs;
#[path = "../zlib-rs/src/inflate/window_append.rs"]
mod window_append;
#[path = "../zlib-rs/src/inflate/window_copy.rs"]
mod window_copy;
#[path = "../proofs/window_copy.rs"]
mod window_copy_proofs;
#[path = "../specs/window_copy.rs"]
mod window_copy_specs;
#[path = "../zlib-rs/src/inflate/window_metadata.rs"]
mod window_metadata;
#[path = "../proofs/window_metadata.rs"]
mod window_metadata_proofs;
#[path = "../specs/window_metadata.rs"]
mod window_metadata_specs;

#[cfg(feature = "scoped")]
#[path = "experiments/slice_writer.rs"]
#[rustfmt::skip]
mod slice_writer_experiment;
#[cfg(feature = "scoped")]
#[path = "../zlib-rs/src/weak_slice/parts.rs"]
mod weak_slice;
#[cfg(feature = "scoped")]
#[path = "../zlib-rs/src/cpu_features.rs"]
mod cpu_features;
#[cfg(feature = "scoped")]
#[path = "../zlib-rs/src/inflate/writer/owned.rs"]
mod writer_owned;
#[cfg(feature = "scoped")]
#[path = "../zlib-rs/src/inflate/window/owned.rs"]
mod window_owned;
#[cfg(feature = "scoped")]
#[path = "experiments/writer_owner_cases.rs"]
#[rustfmt::skip]
mod writer_owner_cases;
#[cfg(feature = "scoped")]
#[path = "experiments/window_owner_cases.rs"]
#[rustfmt::skip]
mod window_owner_cases;
#[cfg(feature = "scoped")]
#[path = "experiments/gzip_string_cases.rs"]
#[rustfmt::skip]
mod gzip_string_cases;
#[cfg(feature = "scoped")]
#[path = "experiments/header_storage_cases.rs"]
#[rustfmt::skip]
mod header_storage_cases;
#[cfg(feature = "scoped")]
#[path = "experiments/stored_direct_header_cases.rs"]
#[rustfmt::skip]
mod stored_direct_header_cases;
#[cfg(feature = "scoped")]
#[path = "c_api.rs"]
#[rustfmt::skip]
mod c_api;
#[cfg(feature = "scoped")]
#[path = "../zlib-rs/src/allocate/callbacks.rs"]
mod allocate;
#[cfg(feature = "scoped")]
#[path = "../zlib-rs/src/deflate/output_cursor.rs"]
mod output_cursor;
#[cfg(feature = "scoped")]
#[path = "../zlib-rs/src/deflate/raw_input.rs"]
mod raw_input;
#[cfg(feature = "scoped")]
#[path = "../zlib-rs/src/deflate/input_tail.rs"]
mod input_tail;
#[cfg(feature = "scoped")]
#[path = "experiments/stored_stream_cases.rs"]
#[rustfmt::skip]
mod stored_stream_cases;
#[cfg(feature = "scoped")]
use encoder_window_owned as encoder_window;
#[cfg(feature = "scoped")]
#[path = "experiments/raw_input_copy_cases.rs"]
#[rustfmt::skip]
mod raw_input_copy_cases;
#[cfg(feature = "scoped")]
#[path = "experiments/raw_window_input_cases.rs"]
#[rustfmt::skip]
mod raw_window_input_cases;
