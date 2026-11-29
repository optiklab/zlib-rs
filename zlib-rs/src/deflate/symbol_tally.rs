#[cfg(verus_keep_ghost)]
use crate::{
    encoder_heap_initial_specs as frequency, encoder_heap_padding_specs as padding,
    encoder_heap_specs as selection, encoder_history_proofs as token_history,
    encoder_history_specs as tokens, encoder_symbol_proofs as history,
    encoder_symbol_specs as storage,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::tree_parameters::MIN_LOOKAHEAD;
use super::{symbol_buffer, tree_tally, Value};

#[cfg(any(test, verus_keep_ghost))]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires 286 <= old(literal).len(), 30 <= old(distance).len(), 19 <= old(bit_lengths).len(),
    ensures *final(filled) == 0, *final(optimal) == 0, *final(fixed) == 0,
        final(bytes).len() == old(bytes).len(), storage::zero_tail(final(bytes)@, 0),
        storage::records(final(bytes)@, 0) == Seq::<(u16, u8)>::empty(),
        storage::valid_records(storage::records(final(bytes)@, 0)),
        forall|input: Seq<u8>, origin: nat| origin <= input.len() ==>
            #[trigger] tokens::prefix(input, origin, storage::records(final(bytes)@, 0), origin),
        storage::literal_histogram(final(literal)@, storage::records(final(bytes)@, 0)),
        storage::length_histogram(final(literal)@, storage::records(final(bytes)@, 0)),
        storage::distance_histogram(final(distance)@, storage::records(final(bytes)@, 0)),
        final(literal).len() == old(literal).len(),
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
pub(super) fn initialize(
    bytes: &mut [u8],
    filled: &mut usize,
    literal: &mut [Value],
    distance: &mut [Value],
    bit_lengths: &mut [Value],
    optimal: &mut usize,
    fixed: &mut usize,
) {
    tree_tally::initialize(literal, distance, bit_lengths);
    *optimal = 0;
    *fixed = 0;
    symbol_buffer::reset(bytes, filled);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|input: Seq<u8>, origin: nat| origin <= input.len() implies
            #[trigger] tokens::prefix(input, origin, storage::records(bytes@, 0), origin) by {
            token_history::empty(input, origin);
        }
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires old(bytes).len() <= 32768 * 3, old(bytes).len() % 3 == 0,
        *old(filled) + 6 <= old(bytes).len(), *old(filled) % 3 == 0,
        storage::zero_tail(old(bytes)@, *old(filled) as nat),
        286 <= old(tree).len(), old(tree)@[256].a == 1,
        frequency::frequency_sum(old(tree)@, 286) == *old(filled) / 3 + 1,
    ensures *final(filled) == *old(filled) + 3,
        *final(filled) % 3 == 0, *final(filled) + 3 <= final(bytes).len(),
        final(bytes)@ == old(bytes)@.update(*old(filled) as int + 2, byte),
        storage::records(final(bytes)@, *final(filled) as nat)
            == storage::records(old(bytes)@, *old(filled) as nat).push((0u16, byte)),
        forall|input: Seq<u8>, origin: nat, position: nat|
            #[trigger] tokens::prefix(input, origin, storage::records(old(bytes)@, *old(filled) as nat), position)
                && position < input.len() && input[position as int] == byte ==>
                tokens::prefix(input, origin, storage::records(final(bytes)@, *final(filled) as nat), position + 1),
        storage::valid_records(storage::records(old(bytes)@, *old(filled) as nat))
            ==> storage::valid_records(storage::records(final(bytes)@, *final(filled) as nat)),
        storage::zero_tail(final(bytes)@, *final(filled) as nat),
        final(tree).len() == old(tree).len(),
        final(tree)@[byte as int].a == old(tree)@[byte as int].a + 1,
        final(tree)@[256].a == 1,
        frequency::frequency_sum(final(tree)@, 286) == *final(filled) / 3 + 1,
        frequency::frequency_sum(final(tree)@, 286) <= 32768,
        forall|symbol: u8|
            #[trigger] final(tree)@[symbol as int].a as int
                - storage::literal_occurrences(storage::records(final(bytes)@, *final(filled) as nat), symbol)
            == old(tree)@[symbol as int].a as int
                - storage::literal_occurrences(storage::records(old(bytes)@, *old(filled) as nat), symbol),
        storage::literal_histogram(old(tree)@, storage::records(old(bytes)@, *old(filled) as nat))
            ==> storage::literal_histogram(final(tree)@, storage::records(final(bytes)@, *final(filled) as nat)),
        forall|node: int| 257 <= node < 286 ==>
            #[trigger] final(tree)@[node].a as int
                - storage::length_occurrences(storage::records(final(bytes)@, *final(filled) as nat), (node - 257) as nat)
            == old(tree)@[node].a as int
                - storage::length_occurrences(storage::records(old(bytes)@, *old(filled) as nat), (node - 257) as nat),
        storage::length_histogram(old(tree)@, storage::records(old(bytes)@, *old(filled) as nat))
            ==> storage::length_histogram(final(tree)@, storage::records(final(bytes)@, *final(filled) as nat)),
        forall|distance: Seq<Value>|
            #[trigger] storage::distance_histogram(distance, storage::records(old(bytes)@, *old(filled) as nat))
                ==> storage::distance_histogram(distance, storage::records(final(bytes)@, *final(filled) as nat)),
        selection::selected(final(tree)@, 286).len() >= 2,
        padding::count(selection::selected(final(tree)@, 286).len()) == 0,
        forall|index: int| 0 <= index < old(tree).len() ==>
            #[trigger] final(tree)@[index].b == old(tree)@[index].b,
        forall|index: int| 0 <= index < old(tree).len() && index != byte ==>
            #[trigger] final(tree)@[index].a == old(tree)@[index].a,
        result == (*final(filled) == final(bytes).len() - 3),
        !result ==> *final(filled) + 6 <= final(bytes).len(),
))]
pub(super) fn literal(bytes: &mut [u8], filled: &mut usize, tree: &mut [Value], byte: u8) -> bool {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before_tree = tree@;
        let ghost before_records = storage::records(bytes@, *filled as nat);
    }
    symbol_buffer::literal(bytes, filled, byte);
    tree_tally::literal_or_length(tree, byte as usize);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(byte ^ 0u8 == byte) by (bit_vector);
        assert forall|input: Seq<u8>, origin: nat, position: nat|
            #[trigger] tokens::prefix(input, origin, before_records, position)
                && position < input.len() && input[position as int] == byte implies
                tokens::prefix(input, origin, storage::records(bytes@, *filled as nat), position + 1) by {
            token_history::literal(input, origin, before_records, position, byte);
        }
        assert forall|symbol: u8|
            #[trigger] tree@[symbol as int].a as int
                - storage::literal_occurrences(storage::records(bytes@, *filled as nat), symbol)
            == before_tree[symbol as int].a as int
                - storage::literal_occurrences(before_records, symbol) by {
            history::occurrences_append(before_records, (0u16, byte), symbol);
        }
        assert forall|node: int| 257 <= node < 286 implies
            #[trigger] tree@[node].a as int
                - storage::length_occurrences(storage::records(bytes@, *filled as nat), (node - 257) as nat)
            == before_tree[node].a as int
                - storage::length_occurrences(before_records, (node - 257) as nat) by {
            history::match_occurrences_append(before_records, (0u16, byte), (node - 257) as nat);
        }
        assert forall|code: nat| code < 30 implies
            #[trigger] storage::distance_occurrences(storage::records(bytes@, *filled as nat), code)
                == storage::distance_occurrences(before_records, code) by {
            history::match_occurrences_append(before_records, (0u16, byte), code);
        }
    }
    *filled == bytes.len() - 3
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires capacity <= 32768 * 3, capacity % 3 == 0,
        3 <= filled, filled % 3 == 0, filled + 3 <= capacity,
        286 <= old(literal).len(), 30 <= old(distance).len(),
        old(literal)@[256].a == 1, len < 256, dist < 32768,
        frequency::frequency_sum(old(literal)@, 286) == filled / 3,
        frequency::frequency_sum(old(distance)@, 30) < filled / 3,
    ensures final(literal).len() == old(literal).len(),
        final(distance).len() == old(distance).len(),
        final(literal)@[256].a == 1,
        frequency::frequency_sum(final(literal)@, 286) == filled / 3 + 1,
        frequency::frequency_sum(final(literal)@, 286) <= 32768,
        frequency::frequency_sum(final(distance)@, 30)
            == frequency::frequency_sum(old(distance)@, 30) + 1,
        frequency::frequency_sum(final(distance)@, 30) <= filled / 3,
        frequency::frequency_sum(final(distance)@, 30)
            + padding::count(selection::selected(final(distance)@, 30).len()) <= 32768,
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
            #[trigger] final(literal)@[node].b == old(literal)@[node].b,
        forall|node: int| 0 <= node < old(distance).len() ==>
            #[trigger] final(distance)@[node].b == old(distance)@[node].b,
        forall|node: int| 0 <= node < old(literal).len() && (node < 257 || node >= 286) ==>
            #[trigger] final(literal)@[node].a == old(literal)@[node].a,
        forall|node: int| 30 <= node < old(distance).len() ==>
            #[trigger] final(distance)@[node].a == old(distance)@[node].a,
        result == (filled == capacity - 3),
        !result ==> filled + 6 <= capacity,
))]
pub(super) fn finish_match(
    literal: &mut [Value],
    distance: &mut [Value],
    filled: usize,
    capacity: usize,
    len: usize,
    dist: usize,
) -> bool {
    tree_tally::matched(literal, distance, len, dist);
    filled == capacity - 3
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires old(bytes).len() <= 32768 * 3, old(bytes).len() % 3 == 0,
        *old(filled) + 6 <= old(bytes).len(), *old(filled) % 3 == 0,
        storage::zero_tail(old(bytes)@, *old(filled) as nat),
        286 <= old(literal).len(), 30 <= old(distance).len(),
        old(literal)@[256].a == 1,
        frequency::frequency_sum(old(literal)@, 286) == *old(filled) / 3 + 1,
        frequency::frequency_sum(old(distance)@, 30) <= *old(filled) / 3,
        MIN_LOOKAHEAD <= window_size <= 32768,
        1 <= record.0, record.0 - 1 < window_size - MIN_LOOKAHEAD, record.1 < 256,
    ensures *final(filled) == *old(filled) + 3,
        *final(filled) % 3 == 0, *final(filled) + 3 <= final(bytes).len(),
        final(bytes)@ == old(bytes)@.update(*old(filled) as int, (record.0 % 256) as u8)
            .update(*old(filled) as int + 1, (record.0 / 256) as u8)
            .update(*old(filled) as int + 2, record.1 as u8),
        storage::records(final(bytes)@, *final(filled) as nat)
            == storage::records(old(bytes)@, *old(filled) as nat).push((record.0 as u16, record.1 as u8)),
        forall|input: Seq<u8>, origin: nat, position: nat|
            #[trigger] tokens::prefix(input, origin, storage::records(old(bytes)@, *old(filled) as nat), position)
                && record.0 <= position && position + record.1 + 3 <= input.len()
                && input.take(position as int)
                    + crate::match_copy_specs::repeated(input.take(position as int), record.0 as nat, record.1 as nat + 3)
                    == input.take((position + record.1 + 3) as int) ==>
                tokens::prefix(input, origin, storage::records(final(bytes)@, *final(filled) as nat), (position + record.1 + 3) as nat),
        storage::valid_records(storage::records(old(bytes)@, *old(filled) as nat))
            ==> storage::valid_records(storage::records(final(bytes)@, *final(filled) as nat)),
        storage::zero_tail(final(bytes)@, *final(filled) as nat),
        *final(matches) as int == if *old(matches) < 255 { *old(matches) as int + 1 } else { 255 },
        final(literal).len() == old(literal).len(), final(distance).len() == old(distance).len(),
        final(literal)@[256].a == 1,
        frequency::frequency_sum(final(literal)@, 286) == *final(filled) / 3 + 1,
        frequency::frequency_sum(final(literal)@, 286) <= 32768,
        frequency::frequency_sum(final(distance)@, 30)
            == frequency::frequency_sum(old(distance)@, 30) + 1,
        frequency::frequency_sum(final(distance)@, 30) <= *final(filled) / 3,
        frequency::frequency_sum(final(distance)@, 30)
            + padding::count(selection::selected(final(distance)@, 30).len()) <= 32768,
        selection::selected(final(literal)@, 286).len() >= 2,
        selection::selected(final(distance)@, 30).len() >= 1,
        padding::count(selection::selected(final(literal)@, 286).len()) == 0,
        storage::literal_histogram(old(literal)@, storage::records(old(bytes)@, *old(filled) as nat))
            ==> storage::literal_histogram(final(literal)@, storage::records(final(bytes)@, *final(filled) as nat)),
        storage::length_histogram(old(literal)@, storage::records(old(bytes)@, *old(filled) as nat))
            ==> storage::length_histogram(final(literal)@, storage::records(final(bytes)@, *final(filled) as nat)),
        storage::distance_histogram(old(distance)@, storage::records(old(bytes)@, *old(filled) as nat))
            ==> storage::distance_histogram(final(distance)@, storage::records(final(bytes)@, *final(filled) as nat)),
        forall|node: int| 0 <= node < old(literal).len() ==>
            #[trigger] final(literal)@[node].b == old(literal)@[node].b,
        forall|node: int| 0 <= node < old(distance).len() ==>
            #[trigger] final(distance)@[node].b == old(distance)@[node].b,
        forall|node: int| 0 <= node < old(literal).len() && (node < 257 || node >= 286) ==>
            #[trigger] final(literal)@[node].a == old(literal)@[node].a,
        forall|node: int| 30 <= node < old(distance).len() ==>
            #[trigger] final(distance)@[node].a == old(distance)@[node].a,
        result == (*final(filled) == final(bytes).len() - 3),
        !result ==> *final(filled) + 6 <= final(bytes).len(),
))]
pub(super) fn matched(
    bytes: &mut [u8],
    filled: &mut usize,
    literal: &mut [Value],
    distance: &mut [Value],
    matches: &mut u8,
    window_size: usize,
    record: (usize, usize),
) -> bool {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before_records = storage::records(bytes@, *filled as nat);
    }
    let (mut dist, len) = record;
    symbol_buffer::matched(bytes, filled, dist as u16, len as u8);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|input: Seq<u8>, origin: nat, position: nat|
            #[trigger] tokens::prefix(input, origin, before_records, position)
                && record.0 <= position && position + record.1 + 3 <= input.len()
                && input.take(position as int)
                    + crate::match_copy_specs::repeated(input.take(position as int), record.0 as nat, record.1 as nat + 3)
                    == input.take((position + record.1 + 3) as int) implies
                tokens::prefix(input, origin, storage::records(bytes@, *filled as nat), (position + record.1 + 3) as nat) by {
            token_history::matched(input, origin, before_records, position, dist as u16, len as u8);
        }
    }
    *matches = matches.saturating_add(1);
    dist -= 1;
    assert!(dist < window_size - MIN_LOOKAHEAD, "tally_dist: bad match");
    finish_match(literal, distance, *filled, bytes.len(), len, dist)
}
