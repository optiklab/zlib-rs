//! Same-source proof root. Only the modules explicitly imported here are covered.
#![feature(proc_macro_hygiene)]
#![feature(cfg_eval)]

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
#[path = "../zlib-rs/src/deflate/block_header.rs"]
mod block_header;
#[path = "../proofs/block_header.rs"]
mod block_header_proofs;
#[path = "../specs/block_header.rs"]
mod block_header_specs;
mod crc32;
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
#[path = "../zlib-rs/src/deflate/prime_bits.rs"]
mod encoder_prime;
#[path = "../proofs/encoder_prime.rs"]
mod encoder_prime_proofs;

#[path = "../proofs/pending.rs"]
mod pending_proofs;
#[path = "../specs/pending.rs"]
mod pending_specs;
#[path = "../zlib-rs/src/deflate/pending_state.rs"]
mod pending_state;

#[path = "../proofs/bitreader.rs"]
mod bit_proofs;
#[path = "../specs/bitreader.rs"]
mod bit_specs;
#[path = "../zlib-rs/src/inflate/bitreader/sync_buffer.rs"]
mod bitreader;
#[path = "../zlib-rs/src/inflate/bitreader/buffer.rs"]
mod buffer;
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
