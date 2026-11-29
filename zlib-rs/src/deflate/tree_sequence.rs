#[cfg(verus_keep_ghost)]
use crate::{
    dynamic_header_specs as header, encoder_block_cost_specs as block_cost,
    encoder_heap_initial_specs as frequency, encoder_heap_padding_specs as padding,
    encoder_heap_specs as selection, encoder_length_encoded_cost_proofs as encoded_lemmas,
    encoder_length_encoded_cost_specs as encoded, encoder_match_word_specs as words,
    encoder_symbol_proofs as history, encoder_symbol_specs as symbols,
    encoder_tree_cursor_proofs as cursor_lemmas, encoder_tree_cursor_specs as cursor_model,
    encoder_tree_run_proofs as run_lemmas, encoder_tree_run_specs as runs,
    encoder_tree_sequence_proofs as bounds, encoder_tree_specs as tree_model,
    huffman_specs as huffman,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg(verus_keep_ghost)]
use super::static_tree_desc as metadata;
use super::{
    tree_desc::{self, TreeDesc},
    tree_header,
    tree_parameters::{BL_CODES, D_CODES, HEAP_SIZE},
    tree_scan,
};

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires metadata::literal_ready(old(literal).stat_desc),
        metadata::distance_ready(old(distance).stat_desc),
        metadata::code_lengths_ready(old(bl).stat_desc),
        old(literal).dyn_tree@[256].a > 0,
        exists|node: int| 0 <= node < 286 && node != 256 && #[trigger] old(literal).dyn_tree@[node].a > 0,
        frequency::frequency_sum(old(literal).dyn_tree@, 286) <= 65535,
        frequency::frequency_sum(old(distance).dyn_tree@, 30)
            + padding::count(selection::selected(old(distance).dyn_tree@, 30).len()) <= 65535,
        frequency::frequency_sum(old(bl).dyn_tree@, 19) == 0,
        *old(optimal) == 0, *old(fixed) == 0,
    ensures final(literal).stat_desc == old(literal).stat_desc,
        final(distance).stat_desc == old(distance).stat_desc, final(bl).stat_desc == old(bl).stat_desc,
        256 <= final(literal).max_code < 286, final(distance).max_code < 30, final(bl).max_code < 19,
        4 <= result < 19, *final(optimal) <= 3678935, *final(fixed) <= 3678864,
        words::node_ready(final(literal).dyn_tree@[256]),
        crate::encoder_header_prefix_specs::short_lengths(final(bl).dyn_tree@),
        crate::encoder_header_prefix_specs::canonical_codes(final(bl).dyn_tree@),
        crate::encoder_header_stream_specs::ready(
            final(literal).dyn_tree@, final(distance).dyn_tree@, final(bl).dyn_tree@,
            final(literal).max_code as nat + 1, final(distance).max_code as nat + 1, result as nat + 1),
        crate::encoder_payload_specs::table_ready(final(literal).dyn_tree@, final(literal).max_code as nat + 1),
        crate::encoder_payload_specs::table_ready(final(distance).dyn_tree@, final(distance).max_code as nat + 1),
        cursor_model::ready_schedules(
            runs::lengths(final(literal).dyn_tree@, final(literal).max_code as nat + 1),
            runs::lengths(final(distance).dyn_tree@, final(distance).max_code as nat + 1),
            final(bl).dyn_tree@),
        encoded::zero_dummy_extra(old(literal).stat_desc.extra_bits@, old(literal).stat_desc.extra_base as nat)
            && encoded::zero_dummy_extra(old(distance).stat_desc.extra_bits@, old(distance).stat_desc.extra_base as nat)
            && old(bl).stat_desc.extra_base == 0 && runs::code_length_extras(old(bl).stat_desc.extra_bits@) ==>
            forall|schedules: (Seq<int>, Seq<int>)| #[trigger] cursor_model::complete_pair(
                runs::lengths(final(literal).dyn_tree@, final(literal).max_code as nat + 1),
                runs::lengths(final(distance).dyn_tree@, final(distance).max_code as nat + 1), schedules) ==>
                *final(optimal) as int >= encoded::fixed_prefix(old(literal).dyn_tree@, final(literal).dyn_tree@,
                    old(literal).stat_desc.extra_bits@, old(literal).stat_desc.extra_base as nat, 286)
                    + encoded::fixed_prefix(old(distance).dyn_tree@, final(distance).dyn_tree@,
                        old(distance).stat_desc.extra_bits@, old(distance).stat_desc.extra_base as nat, 30)
                    + runs::coded_tokens_cost(final(bl).dyn_tree@, cursor_model::pair_tokens(
                        runs::lengths(final(literal).dyn_tree@, final(literal).max_code as nat + 1),
                        runs::lengths(final(distance).dyn_tree@, final(distance).max_code as nat + 1), schedules))
                    + 3 * (result + 1) + 14,
        exists|tokens: Seq<(nat, nat)>| #[trigger] runs::coded_tokens_ready(final(bl).dyn_tree@, tokens)
            && runs::expand(Seq::empty(), tokens)
                == Some(runs::lengths(final(literal).dyn_tree@, final(literal).max_code as nat + 1)
                    + runs::lengths(final(distance).dyn_tree@, final(distance).max_code as nat + 1)),
        forall|tokens: Seq<(u16, u8)>| #[trigger] symbols::literal_histogram(old(literal).dyn_tree@, tokens)
            && symbols::length_histogram(old(literal).dyn_tree@, tokens)
            && symbols::distance_histogram(old(distance).dyn_tree@, tokens)
            && symbols::valid_records(tokens) ==>
                symbols::dynamic_records_ready(final(literal).dyn_tree@, final(distance).dyn_tree@, tokens),
        forall|tokens: Seq<(u16, u8)>| #[trigger] symbols::literal_histogram(old(literal).dyn_tree@, tokens)
            && symbols::length_histogram(old(literal).dyn_tree@, tokens)
            && symbols::distance_histogram(old(distance).dyn_tree@, tokens)
            && symbols::valid_records(tokens) ==>
                crate::encoder_payload_specs::records_domain(
                    final(literal).max_code as nat + 1, final(distance).max_code as nat + 1, tokens),
        *final(optimal) >= frequency::frequency_sum(old(literal).dyn_tree@, 286)
            + frequency::frequency_sum(old(distance).dyn_tree@, 30) + 3 * (result + 1) + 14,
        *final(fixed) >= 7 * frequency::frequency_sum(old(literal).dyn_tree@, 286)
            + 5 * frequency::frequency_sum(old(distance).dyn_tree@, 30),
        old(literal).stat_desc.extra_base == 257 && old(distance).stat_desc.extra_base == 0
            && symbols::fixed_tables(old(literal).stat_desc.static_tree@,
                old(distance).stat_desc.static_tree@, old(literal).stat_desc.extra_bits@,
                old(distance).stat_desc.extra_bits@) ==>
            forall|tokens: Seq<(u16, u8)>| #[trigger] symbols::literal_histogram(old(literal).dyn_tree@, tokens)
                && symbols::length_histogram(old(literal).dyn_tree@, tokens)
                && symbols::distance_histogram(old(distance).dyn_tree@, tokens)
                && symbols::valid_records(tokens) ==>
                    *final(fixed) == 7 + symbols::fixed_record_sum(tokens)
                        && 8 * tokens.len() + 7 <= *final(fixed) <= 31 * tokens.len() + 7
                        && encoded::fixed_prefix(old(literal).dyn_tree@, final(literal).dyn_tree@,
                            old(literal).stat_desc.extra_bits@, 257, 286)
                            + encoded::fixed_prefix(old(distance).dyn_tree@, final(distance).dyn_tree@,
                                old(distance).stat_desc.extra_bits@, 0, 30)
                            == final(literal).dyn_tree@[256].b
                                + symbols::dynamic_record_sum(
                                    final(literal).dyn_tree@, final(distance).dyn_tree@, tokens)
                        && *final(optimal) >= final(literal).dyn_tree@[256].b
                            + symbols::dynamic_record_sum(
                                final(literal).dyn_tree@, final(distance).dyn_tree@, tokens)
                            + 3 * (result + 1) + 14
                        && (old(bl).stat_desc.extra_base == 0
                            && runs::code_length_extras(old(bl).stat_desc.extra_bits@) ==>
                            forall|schedules: (Seq<int>, Seq<int>)| #[trigger] cursor_model::complete_pair(
                                runs::lengths(final(literal).dyn_tree@, final(literal).max_code as nat + 1),
                                runs::lengths(final(distance).dyn_tree@, final(distance).max_code as nat + 1), schedules) ==>
                                crate::encoder_dynamic_stream_specs::cost(
                                    final(literal).dyn_tree@, final(distance).dyn_tree@, final(bl).dyn_tree@,
                                    result as nat + 1,
                                    runs::lengths(final(literal).dyn_tree@, final(literal).max_code as nat + 1),
                                    runs::lengths(final(distance).dyn_tree@, final(distance).max_code as nat + 1),
                                    schedules, tokens) <= *final(optimal)),
        encoded::zero_dummy_extra(old(literal).stat_desc.extra_bits@, old(literal).stat_desc.extra_base as nat)
            && encoded::zero_dummy_extra(old(distance).stat_desc.extra_bits@, old(distance).stat_desc.extra_base as nat) ==>
            *final(fixed) as int
                == encoded::fixed_prefix(old(literal).dyn_tree@, old(literal).stat_desc.static_tree@,
                    old(literal).stat_desc.extra_bits@, old(literal).stat_desc.extra_base as nat, 286)
                    + encoded::fixed_prefix(old(distance).dyn_tree@, old(distance).stat_desc.static_tree@,
                        old(distance).stat_desc.extra_bits@, old(distance).stat_desc.extra_base as nat, 30),
        encoded::static_maximum(old(literal).stat_desc.static_tree@,
            old(literal).stat_desc.extra_bits@, old(literal).stat_desc.extra_base as nat, 286, 13)
            && encoded::static_maximum(old(distance).stat_desc.static_tree@,
                old(distance).stat_desc.extra_bits@, old(distance).stat_desc.extra_base as nat, 30, 18) ==>
            *final(fixed) <= 13 * frequency::frequency_sum(old(literal).dyn_tree@, 286)
                + 18 * frequency::frequency_sum(old(distance).dyn_tree@, 30)
                + 13 * padding::count(selection::selected(old(distance).dyn_tree@, 30).len()),
        encoded::static_maximum(old(literal).stat_desc.static_tree@,
            old(literal).stat_desc.extra_bits@, old(literal).stat_desc.extra_base as nat, 286, 13)
            && encoded::static_maximum(old(distance).stat_desc.static_tree@,
                old(distance).stat_desc.extra_bits@, old(distance).stat_desc.extra_base as nat, 30, 18)
            && frequency::frequency_sum(old(distance).dyn_tree@, 30)
                < frequency::frequency_sum(old(literal).dyn_tree@, 286) ==>
            *final(fixed) <= 31 * frequency::frequency_sum(old(literal).dyn_tree@, 286) + 8,
        encoded::static_maximum(old(literal).stat_desc.static_tree@,
            old(literal).stat_desc.extra_bits@, old(literal).stat_desc.extra_base as nat, 286, 13)
            && encoded::static_maximum(old(distance).stat_desc.static_tree@,
                old(distance).stat_desc.extra_bits@, old(distance).stat_desc.extra_base as nat, 30, 18)
            && frequency::frequency_sum(old(distance).dyn_tree@, 30)
                < frequency::frequency_sum(old(literal).dyn_tree@, 286) ==>
            forall|slots: nat| 128 <= slots <= 32768
                && frequency::frequency_sum(old(literal).dyn_tree@, 286) <= slots ==>
                #[trigger] block_cost::record_budget(*final(fixed) as nat, slots),
        final(bl).dyn_tree@[header::wire_symbol(result as nat) as int].b > 0,
        forall|position: int| result < position < 19 ==>
            #[trigger] final(bl).dyn_tree@[header::wire_symbol(position as nat) as int].b == 0,
        forall|node: int| 0 <= node < 286 && #[trigger] old(literal).dyn_tree@[node].a > 0 ==>
            node <= final(literal).max_code && 1 <= final(literal).dyn_tree@[node].b <= 15
                && words::node_ready(final(literal).dyn_tree@[node]),
        forall|node: int| 0 <= node < 30 && #[trigger] old(distance).dyn_tree@[node].a > 0 ==>
            node <= final(distance).max_code && 1 <= final(distance).dyn_tree@[node].b <= 15
                && words::node_ready(final(distance).dyn_tree@[node]),
        forall|node: int| 0 <= node <= final(bl).max_code ==> #[trigger] final(bl).dyn_tree@[node].b <= 7,
        tree_model::assigned(final(literal).dyn_tree@, final(literal).dyn_tree@,
            final(literal).max_code as nat + 1, final(literal).max_code as nat + 1),
        tree_model::assigned(final(distance).dyn_tree@, final(distance).dyn_tree@,
            final(distance).max_code as nat + 1, final(distance).max_code as nat + 1),
        tree_model::assigned(final(bl).dyn_tree@, final(bl).dyn_tree@,
            final(bl).max_code as nat + 1, final(bl).max_code as nat + 1),
        exists|counts: Seq<u16>| #[trigger] huffman::valid_histogram(
                tree_model::lengths(final(literal).dyn_tree@, final(literal).max_code as nat + 1), counts)
            && huffman::valid_prefix(counts, 15) && huffman::slots(counts, 15) == 0 && counts[0] == 0,
        exists|counts: Seq<u16>| #[trigger] huffman::valid_histogram(
                tree_model::lengths(final(distance).dyn_tree@, final(distance).max_code as nat + 1), counts)
            && huffman::valid_prefix(counts, 15) && huffman::slots(counts, 15) == 0 && counts[0] == 0,
        exists|counts: Seq<u16>| #[trigger] huffman::valid_histogram(
                tree_model::lengths(final(bl).dyn_tree@, final(bl).max_code as nat + 1), counts)
            && huffman::valid_prefix(counts, 15) && huffman::slots(counts, 15) == 0 && counts[0] == 0,
))]
pub(super) fn build(
    literal: &mut TreeDesc<HEAP_SIZE>,
    distance: &mut TreeDesc<{ 2 * D_CODES + 1 }>,
    bl: &mut TreeDesc<{ 2 * BL_CODES + 1 }>,
    optimal: &mut usize,
    fixed: &mut usize,
) -> usize {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost input_literal = literal.dyn_tree@;
        let ghost input_distance = distance.dyn_tree@;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        if literal.stat_desc.extra_base == 257 && distance.stat_desc.extra_base == 0
            && symbols::fixed_tables(literal.stat_desc.static_tree@, distance.stat_desc.static_tree@,
                literal.stat_desc.extra_bits@, distance.stat_desc.extra_bits@) {
            assert(encoded::zero_dummy_extra(literal.stat_desc.extra_bits@, 257));
            assert forall|symbol: u32| symbol < 3 implies
                #[trigger] crate::encoder_length_cost_specs::extra(distance.stat_desc.extra_bits@, 0, symbol) == 0 by {
                assert(distance.stat_desc.extra_bits@[symbol as int] == huffman::distance_extra(symbol as nat));
            }
            assert(encoded::zero_dummy_extra(distance.stat_desc.extra_bits@, 0));
        }
        let other = choose|node: int| 0 <= node < 286 && node != 256 && #[trigger] literal.dyn_tree@[node].a > 0;
        bounds::two_symbols(literal.dyn_tree@, 286, 256, other);
        assert(huffman::capacity(15) == 32768) by(compute);
        assert(huffman::capacity(7) == 128) by(compute);
    }
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost literal_mass = frequency::frequency_sum(literal.dyn_tree@, 286);
    }
    tree_desc::build(literal, optimal, fixed);
    crate::trace!("\nlit data: dyn {}, stat {}", *optimal, *fixed);

    tree_desc::build(distance, optimal, fixed);
    crate::trace!("\ndist data: dyn {}, stat {}", *optimal, *fixed);

    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost literal_codes = literal.dyn_tree@;
        let ghost distance_codes = distance.dyn_tree@;
        let ghost bl_before = bl.dyn_tree@;
    }
    tree_scan::both(
        &mut bl.dyn_tree,
        &mut literal.dyn_tree,
        &mut distance.dyn_tree,
        literal.max_code,
        distance.max_code,
    );
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|node: int| 0 <= node <= literal.max_code implies
            #[trigger] literal.dyn_tree@[node] == literal_codes[node] by {
            assert(literal.dyn_tree@[node].a == literal_codes[node].a);
            assert(literal.dyn_tree@[node].b == literal_codes[node].b);
        }
        assert forall|node: int| 0 <= node <= distance.max_code implies
            #[trigger] distance.dyn_tree@[node] == distance_codes[node] by {
            assert(distance.dyn_tree@[node].a == distance_codes[node].a);
            assert(distance.dyn_tree@[node].b == distance_codes[node].b);
        }
        bounds::canonical_prefix_frame(literal_codes, literal.dyn_tree@, literal.max_code as nat + 1);
        bounds::canonical_prefix_frame(distance_codes, distance.dyn_tree@, distance.max_code as nat + 1);
        encoded_lemmas::weighted_code_frame(input_literal, literal_codes, literal.dyn_tree@,
            literal.stat_desc.extra_bits@, literal.stat_desc.extra_base as nat, 286);
        encoded_lemmas::weighted_code_frame(input_distance, distance_codes, distance.dyn_tree@,
            distance.stat_desc.extra_bits@, distance.stat_desc.extra_base as nat, 30);
        assert(runs::lengths(literal_codes, literal.max_code as nat + 1)
            =~= runs::lengths(literal.dyn_tree@, literal.max_code as nat + 1));
        assert(runs::lengths(distance_codes, distance.max_code as nat + 1)
            =~= runs::lengths(distance.dyn_tree@, distance.max_code as nat + 1));
    }
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost left_values = runs::lengths(literal_codes, literal.max_code as nat + 1);
        let ghost right_values = runs::lengths(distance_codes, distance.max_code as nat + 1);
        let ghost header_values = left_values + right_values;
        let ghost bl_frequencies = bl.dyn_tree@;
        let ghost header_schedules = choose|schedules: (Seq<int>, Seq<int>)|
            cursor_model::scanned_pair(left_values, right_values, bl_before, bl_frequencies, schedules);
        let ghost header_tokens = cursor_model::pair_tokens(left_values, right_values, header_schedules);
        let ghost positive = choose|symbol: int| 1 <= symbol <= 15 && #[trigger] bl.dyn_tree@[symbol].a > 0;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(encoded::static_minimum(bl.stat_desc.static_tree@, 19, 0));
        assert(encoded::static_maximum(bl.stat_desc.static_tree@,
            bl.stat_desc.extra_bits@, bl.stat_desc.extra_base as nat, 19, 0));
        if bl.stat_desc.extra_base == 0 && runs::code_length_extras(bl.stat_desc.extra_bits@) {
            assert forall|symbol: u32| symbol < 3 implies
                #[trigger] crate::encoder_length_cost_specs::extra(bl.stat_desc.extra_bits@, 0, symbol) == 0 by {
                assert(bl.stat_desc.extra_bits@[symbol as int] == 0);
            }
            assert(encoded::zero_dummy_extra(bl.stat_desc.extra_bits@, 0));
        }
    }
    tree_desc::build(bl, optimal, fixed);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(bl.dyn_tree@[positive].b > 0);
        run_lemmas::constructed_codes_ready(
            header_values, bl_before, bl_frequencies, bl.dyn_tree@, header_tokens);
        cursor_lemmas::constructed_schedules_ready(
            left_values, right_values, bl.dyn_tree@, header_schedules);
        assert(13 * literal_mass + 18 * literal_mass
            == (13 + 18) * literal_mass == 31 * literal_mass) by(nonlinear_arith);
    }
    let max_blindex = tree_header::finish(&bl.dyn_tree, optimal);
    #[cfg(verus_keep_ghost)]
    proof! {
        if encoded::zero_dummy_extra(literal.stat_desc.extra_bits@, literal.stat_desc.extra_base as nat)
            && encoded::zero_dummy_extra(distance.stat_desc.extra_bits@, distance.stat_desc.extra_base as nat)
            && bl.stat_desc.extra_base == 0 && runs::code_length_extras(bl.stat_desc.extra_bits@) {
            assert forall|node: int| 0 <= node < 19 implies
                #[trigger] bl_frequencies[node].a == runs::occurrences(header_tokens, node as nat) by {
                crate::encoder_scan_frequency_proofs::entry_bound(bl_before, 19, node);
                assert(bl_before[node].a == 0);
            }
            run_lemmas::coded_tokens_cost(
                bl_frequencies, bl.dyn_tree@, bl.stat_desc.extra_bits@, header_tokens);
            assert forall|schedules: (Seq<int>, Seq<int>)|
                #[trigger] cursor_model::complete_pair(left_values, right_values, schedules) implies
                *optimal as int >= encoded::fixed_prefix(input_literal, literal.dyn_tree@,
                    literal.stat_desc.extra_bits@, literal.stat_desc.extra_base as nat, 286)
                    + encoded::fixed_prefix(input_distance, distance.dyn_tree@,
                        distance.stat_desc.extra_bits@, distance.stat_desc.extra_base as nat, 30)
                    + runs::coded_tokens_cost(bl.dyn_tree@, cursor_model::pair_tokens(left_values, right_values, schedules))
                    + 3 * (max_blindex + 1) + 14 by {
                cursor_lemmas::unique_schedule(left_values, 0, header_schedules.0, schedules.0);
                cursor_lemmas::unique_schedule(right_values, 0, header_schedules.1, schedules.1);
            }
        }
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        if literal.stat_desc.extra_base == 257 && distance.stat_desc.extra_base == 0
            && symbols::fixed_tables(literal.stat_desc.static_tree@, distance.stat_desc.static_tree@,
                literal.stat_desc.extra_bits@, distance.stat_desc.extra_bits@) {
            assert forall|tokens: Seq<(u16, u8)>| #[trigger] symbols::literal_histogram(input_literal, tokens)
                && symbols::length_histogram(input_literal, tokens)
                && symbols::distance_histogram(input_distance, tokens)
                && symbols::valid_records(tokens) implies
                    *fixed == 7 + symbols::fixed_record_sum(tokens)
                        && 8 * tokens.len() + 7 <= *fixed <= 31 * tokens.len() + 7
                        && encoded::fixed_prefix(input_literal, literal.dyn_tree@,
                            literal.stat_desc.extra_bits@, 257, 286)
                            + encoded::fixed_prefix(input_distance, distance.dyn_tree@,
                                distance.stat_desc.extra_bits@, 0, 30)
                            == literal.dyn_tree@[256].b
                                + symbols::dynamic_record_sum(
                                    literal.dyn_tree@, distance.dyn_tree@, tokens)
                        && *optimal >= literal.dyn_tree@[256].b
                            + symbols::dynamic_record_sum(literal.dyn_tree@, distance.dyn_tree@, tokens)
                            + 3 * (max_blindex + 1) + 14
                        && (bl.stat_desc.extra_base == 0 && runs::code_length_extras(bl.stat_desc.extra_bits@) ==>
                            forall|schedules: (Seq<int>, Seq<int>)|
                                #[trigger] cursor_model::complete_pair(left_values, right_values, schedules) ==>
                                crate::encoder_dynamic_stream_specs::cost(
                                    literal.dyn_tree@, distance.dyn_tree@, bl.dyn_tree@,
                                    max_blindex as nat + 1, left_values, right_values, schedules, tokens) <= *optimal) by {
                history::fixed_record_sum_bounds(tokens);
                history::fixed_record_cost(input_literal, input_distance, tokens,
                    literal.stat_desc.static_tree@, distance.stat_desc.static_tree@,
                    literal.stat_desc.extra_bits@, distance.stat_desc.extra_bits@);
                history::constructed_records_ready(
                    input_literal, input_distance, literal.dyn_tree@, distance.dyn_tree@, tokens);
                history::dynamic_record_cost(input_literal, input_distance,
                    literal.dyn_tree@, distance.dyn_tree@, tokens,
                    literal.stat_desc.extra_bits@, distance.stat_desc.extra_bits@);
            }
        }
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|tokens: Seq<(u16, u8)>| #[trigger] symbols::literal_histogram(input_literal, tokens)
            && symbols::length_histogram(input_literal, tokens)
            && symbols::distance_histogram(input_distance, tokens)
            && symbols::valid_records(tokens) implies
                symbols::dynamic_records_ready(literal.dyn_tree@, distance.dyn_tree@, tokens)
                    && crate::encoder_payload_specs::records_domain(
                        literal.max_code as nat + 1, distance.max_code as nat + 1, tokens) by {
            history::constructed_records_ready(
                input_literal, input_distance, literal.dyn_tree@, distance.dyn_tree@, tokens);
            crate::encoder_payload_proofs::histogram_domain(
                input_literal, input_distance, tokens, literal.max_code as nat + 1, distance.max_code as nat + 1);
        }
    }
    crate::trace!("\ndyn trees: dyn {}, stat {}", *optimal, *fixed);
    max_blindex
}
