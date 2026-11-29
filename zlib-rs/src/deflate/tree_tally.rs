#[cfg(verus_keep_ghost)]
use crate::{
    encoder_heap_initial_proofs as lemmas, encoder_heap_initial_specs as frequency,
    encoder_heap_padding_specs as padding, encoder_heap_specs as selection,
    encoder_match_proofs as match_facts, encoder_match_specs as match_model,
    encoder_scan_frequency_proofs as bounds, encoder_symbol_proofs as history,
    encoder_symbol_specs as storage, encoder_tally_proofs as tally_lemmas,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::{match_codes, tree_frequencies, tree_parameters::LITERALS, Value};

#[cfg_attr(verus_keep_ghost, verus_spec(
    requires node < _used <= old(tree).len(), _used <= 288,
        frequency::frequency_sum(old(tree)@, _used as nat) < u16::MAX,
    ensures final(tree).len() == old(tree).len(),
        final(tree)@[node as int].a == old(tree)@[node as int].a + 1,
        frequency::frequency_sum(final(tree)@, _used as nat)
            == frequency::frequency_sum(old(tree)@, _used as nat) + 1,
        forall|index: int| 0 <= index < old(tree).len() ==>
            #[trigger] final(tree)@[index].b == old(tree)@[index].b,
        forall|index: int| 0 <= index < old(tree).len() && index != node ==>
            #[trigger] final(tree)@[index].a == old(tree)@[index].a,
))]
pub(super) fn increment(tree: &mut [Value], _used: usize, node: usize) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before = tree@;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        bounds::entry_bound(tree@, _used as nat, node as int);
    }
    tree[node].a += 1;
    #[cfg(verus_keep_ghost)]
    proof! {
        lemmas::frequency_update(before, tree@, _used as nat, node as int);
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(
    requires 286 <= old(tree).len(), node < 286, node != 256,
        old(tree)@[256].a > 0, frequency::frequency_sum(old(tree)@, 286) < u16::MAX,
    ensures final(tree).len() == old(tree).len(),
        final(tree)@[node as int].a == old(tree)@[node as int].a + 1,
        frequency::frequency_sum(final(tree)@, 286) == frequency::frequency_sum(old(tree)@, 286) + 1,
        final(tree)@[256].a == old(tree)@[256].a,
        selection::selected(final(tree)@, 286).len() >= 2,
        padding::count(selection::selected(final(tree)@, 286).len()) == 0,
        forall|index: int| 0 <= index < old(tree).len() ==>
            #[trigger] final(tree)@[index].b == old(tree)@[index].b,
        forall|index: int| 0 <= index < old(tree).len() && index != node ==>
            #[trigger] final(tree)@[index].a == old(tree)@[index].a,
))]
pub(super) fn literal_or_length(tree: &mut [Value], node: usize) {
    increment(tree, 286, node);
    #[cfg(verus_keep_ghost)]
    proof! {
        tally_lemmas::two_symbols(tree@, 286, 256, node as int);
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(
    requires 286 <= old(literal).len(), 30 <= old(distance).len(),
        len < 256, dist < 32768, old(literal)@[256].a > 0,
        frequency::frequency_sum(old(literal)@, 286) < u16::MAX,
        frequency::frequency_sum(old(distance)@, 30) < u16::MAX,
    ensures final(literal).len() == old(literal).len(),
        final(distance).len() == old(distance).len(),
        frequency::frequency_sum(final(literal)@, 286)
            == frequency::frequency_sum(old(literal)@, 286) + 1,
        frequency::frequency_sum(final(distance)@, 30)
            == frequency::frequency_sum(old(distance)@, 30) + 1,
        final(literal)@[256].a == old(literal)@[256].a,
        selection::selected(final(literal)@, 286).len() >= 2,
        selection::selected(final(distance)@, 30).len() >= 1,
        padding::count(selection::selected(final(literal)@, 286).len()) == 0,
        forall|tokens: Seq<(u16, u8)>| #[trigger] storage::literal_histogram(old(literal)@, tokens)
            ==> storage::literal_histogram(final(literal)@, tokens.push(((dist + 1) as u16, len as u8))),
        forall|tokens: Seq<(u16, u8)>| #[trigger] storage::length_histogram(old(literal)@, tokens)
            ==> storage::length_histogram(final(literal)@, tokens.push(((dist + 1) as u16, len as u8))),
        forall|tokens: Seq<(u16, u8)>| #[trigger] storage::distance_histogram(old(distance)@, tokens)
            ==> storage::distance_histogram(final(distance)@, tokens.push(((dist + 1) as u16, len as u8))),
        forall|node: int| 0 <= node < old(literal).len() ==>
            #[trigger] final(literal)@[node].a as int == old(literal)@[node].a as int
                + if 257 <= node < 286 && match_model::length_cell(len as int, (node - 257) as nat) {
                    1int
                } else { 0int },
        forall|node: int| 0 <= node < old(distance).len() ==>
            #[trigger] final(distance)@[node].a as int == old(distance)@[node].a as int
                + if node < 30 && match_model::distance_value(dist as int + 1, node as nat) {
                    1int
                } else { 0int },
        forall|node: int| 0 <= node < old(literal).len() ==>
            #[trigger] final(literal)@[node].b == old(literal)@[node].b,
        forall|node: int| 0 <= node < old(distance).len() ==>
            #[trigger] final(distance)@[node].b == old(distance)@[node].b,
))]
pub(super) fn matched(literal: &mut [Value], distance: &mut [Value], len: usize, dist: usize) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before_literal = literal@;
        let ghost before_distance = distance@;
    }
    let index = match_codes::length(len) as usize + LITERALS + 1;
    literal_or_length(literal, index);
    let code = match_codes::distance(dist) as usize;
    increment(distance, 30, code);
    #[cfg(verus_keep_ghost)]
    proof! {
        crate::encoder_heap_proofs::selected_membership(distance@, 30, code as int);
        assert forall|node: int| 0 <= node < literal.len() implies
            #[trigger] literal@[node].a as int == before_literal[node].a as int
                + if 257 <= node < 286 && match_model::length_cell(len as int, (node - 257) as nat) {
                    1int
                } else { 0int } by {
            if 257 <= node < 286 && match_model::length_cell(len as int, (node - 257) as nat) {
                match_facts::length_unique(len as int, (index - 257) as nat, (node - 257) as nat);
            }
        }
        assert forall|node: int| 0 <= node < distance.len() implies
            #[trigger] distance@[node].a as int == before_distance[node].a as int
                + if node < 30 && match_model::distance_value(dist as int + 1, node as nat) {
                    1int
                } else { 0int } by {
            if node < 30 && match_model::distance_value(dist as int + 1, node as nat) {
                match_facts::distance_unique(dist as int + 1, code as nat, node as nat);
            }
        }
        let record = ((dist + 1) as u16, len as u8);
        assert forall|tokens: Seq<(u16, u8)>| #[trigger] storage::literal_histogram(before_literal, tokens)
            implies storage::literal_histogram(literal@, tokens.push(record)) by {
            assert forall|node: int| 0 <= node < 256 implies
                #[trigger] literal@[node].a == storage::literal_occurrences(tokens.push(record), node as u8) by {
                history::occurrences_append(tokens, record, node as u8);
            }
        }
        assert forall|tokens: Seq<(u16, u8)>| #[trigger] storage::length_histogram(before_literal, tokens)
            implies storage::length_histogram(literal@, tokens.push(record)) by {
            assert forall|node: int| 257 <= node < 286 implies
                #[trigger] literal@[node].a == storage::length_occurrences(tokens.push(record), (node - 257) as nat) by {
                history::match_occurrences_append(tokens, record, (node - 257) as nat);
            }
        }
        assert forall|tokens: Seq<(u16, u8)>| #[trigger] storage::distance_histogram(before_distance, tokens)
            implies storage::distance_histogram(distance@, tokens.push(record)) by {
            assert forall|node: int| 0 <= node < 30 implies
                #[trigger] distance@[node].a == storage::distance_occurrences(tokens.push(record), node as nat) by {
                history::match_occurrences_append(tokens, record, node as nat);
            }
        }
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(
    requires 286 <= old(literal).len(), 30 <= old(distance).len(), 19 <= old(bit_lengths).len(),
    ensures final(literal).len() == old(literal).len(),
        final(distance).len() == old(distance).len(), final(bit_lengths).len() == old(bit_lengths).len(),
        frequency::frequency_sum(final(literal)@, 286) == 1,
        frequency::frequency_sum(final(distance)@, 30) == 0,
        frequency::frequency_sum(final(bit_lengths)@, 19) == 0,
        forall|node: int| 0 <= node < 286 ==>
            #[trigger] final(literal)@[node].a == if node == 256 { 1int } else { 0int },
        forall|node: int| 0 <= node < 30 ==> #[trigger] final(distance)@[node].a == 0,
        forall|node: int| 0 <= node < 19 ==> #[trigger] final(bit_lengths)@[node].a == 0,
        forall|node: int| 0 <= node < old(literal).len() ==> #[trigger] final(literal)@[node].b == old(literal)@[node].b,
        forall|node: int| 0 <= node < old(distance).len() ==> #[trigger] final(distance)@[node].b == old(distance)@[node].b,
        forall|node: int| 0 <= node < old(bit_lengths).len() ==> #[trigger] final(bit_lengths)@[node].b == old(bit_lengths)@[node].b,
        forall|node: int| 286 <= node < old(literal).len() ==> #[trigger] final(literal)@[node].a == old(literal)@[node].a,
        forall|node: int| 30 <= node < old(distance).len() ==> #[trigger] final(distance)@[node].a == old(distance)@[node].a,
        forall|node: int| 19 <= node < old(bit_lengths).len() ==> #[trigger] final(bit_lengths)@[node].a == old(bit_lengths)@[node].a,
))]
pub(super) fn initialize(literal: &mut [Value], distance: &mut [Value], bit_lengths: &mut [Value]) {
    tree_frequencies::reset(literal, 286);
    tree_frequencies::reset(distance, 30);
    tree_frequencies::reset(bit_lengths, 19);
    increment(literal, 286, 256);
}
