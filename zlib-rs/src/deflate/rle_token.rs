#[cfg(verus_keep_ghost)]
use crate::{
    encoder_heap_initial_specs as frequency, encoder_history_specs as tokens,
    encoder_match_prefix_specs as window_model, encoder_symbol_specs as storage,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[allow(clippy::too_many_arguments)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires *old(prior) < 3, 0 < *old(lookahead),
        *old(start) + 258 <= window_size <= window.len(),
        *old(start) + *old(lookahead) <= window_size,
        262 < history_size <= 32768,
        old(bytes).len() <= 32768 * 3, old(bytes).len() % 3 == 0,
        *old(filled) + 6 <= old(bytes).len(), *old(filled) % 3 == 0,
        storage::zero_tail(old(bytes)@, *old(filled) as nat),
        286 <= old(literal_tree).len(), 30 <= old(distance_tree).len(),
        old(literal_tree)@[256].a == 1,
        frequency::frequency_sum(old(literal_tree)@, 286) == *old(filled) / 3 + 1,
        frequency::frequency_sum(old(distance_tree)@, 30) <= *old(filled) / 3,
    ensures *final(prior) < 3,
        frequency::frequency_sum(old(distance_tree)@, 30)
            <= frequency::frequency_sum(final(distance_tree)@, 30),
        *final(matches) as int == if *old(matches) as int
            + frequency::frequency_sum(final(distance_tree)@, 30)
            - frequency::frequency_sum(old(distance_tree)@, 30) < 255 {
            *old(matches) as int + frequency::frequency_sum(final(distance_tree)@, 30)
                - frequency::frequency_sum(old(distance_tree)@, 30)
        } else { 255 },
        1 <= *final(start) - *old(start) <= *old(lookahead),
        *final(lookahead) < *old(lookahead),
        *final(start) + *final(lookahead) == *old(start) + *old(lookahead),
        *final(filled) > *old(filled), *final(filled) % 3 == 0,
        *final(filled) + 3 <= final(bytes).len(),
        final(bytes).len() == old(bytes).len(),
        storage::zero_tail(final(bytes)@, *final(filled) as nat),
        final(literal_tree).len() == old(literal_tree).len(),
        final(distance_tree).len() == old(distance_tree).len(),
        final(literal_tree)@[256].a == 1,
        frequency::frequency_sum(final(literal_tree)@, 286) == *final(filled) / 3 + 1,
        frequency::frequency_sum(final(distance_tree)@, 30) <= *final(filled) / 3,
        result == (*final(filled) == final(bytes).len() - 3),
        !result ==> *final(filled) + 6 <= final(bytes).len() && *final(lookahead) < 262,
        forall|input: Seq<u8>, origin: nat, position: nat|
            #[trigger] tokens::prefix(input, origin, storage::records(old(bytes)@, *old(filled) as nat), position)
                && window_model::window_input(input, window@, *old(start) as nat, position, *old(lookahead) as nat)
                && (*old(start) == 0 || position > 0) ==>
                tokens::prefix(input, origin, storage::records(final(bytes)@, *final(filled) as nat),
                    (position + *final(start) - *old(start)) as nat)
                && window_model::window_input(input, window@, *final(start) as nat,
                    (position + *final(start) - *old(start)) as nat, *final(lookahead) as nat),
        storage::valid_records(storage::records(old(bytes)@, *old(filled) as nat)) ==>
            storage::valid_records(storage::records(final(bytes)@, *final(filled) as nat)),
        storage::literal_histogram(old(literal_tree)@, storage::records(old(bytes)@, *old(filled) as nat)) ==>
            storage::literal_histogram(final(literal_tree)@, storage::records(final(bytes)@, *final(filled) as nat)),
        storage::length_histogram(old(literal_tree)@, storage::records(old(bytes)@, *old(filled) as nat)) ==>
            storage::length_histogram(final(literal_tree)@, storage::records(final(bytes)@, *final(filled) as nat)),
        storage::distance_histogram(old(distance_tree)@, storage::records(old(bytes)@, *old(filled) as nat)) ==>
            storage::distance_histogram(final(distance_tree)@, storage::records(final(bytes)@, *final(filled) as nat)),
))]
pub(super) fn batch(
    window: &[u8],
    window_size: usize,
    history_size: usize,
    bytes: &mut [u8],
    filled: &mut usize,
    literal_tree: &mut [super::Value],
    distance_tree: &mut [super::Value],
    matches: &mut u8,
    lookahead: &mut usize,
    start: &mut usize,
    prior: &mut usize,
) -> bool {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost initial_start = *start;
        let ghost initial_lookahead = *lookahead;
        let ghost initial_filled = *filled;
        let ghost initial_bytes = bytes@;
        let ghost initial_literal = literal_tree@;
        let ghost initial_distance = distance_tree@;
        let ghost initial_matches = *matches;
        let ghost initial_records = storage::records(bytes@, *filled as nat);
    }
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant *prior < 3, 0 < *lookahead <= initial_lookahead,
            initial_start == *old(start), initial_lookahead == *old(lookahead),
            initial_filled == *old(filled), initial_bytes == old(bytes)@,
            initial_literal == old(literal_tree)@, initial_distance == old(distance_tree)@,
            initial_matches == *old(matches),
            frequency::frequency_sum(initial_distance, 30)
                <= frequency::frequency_sum(distance_tree@, 30),
            *matches as int == if initial_matches as int
                + frequency::frequency_sum(distance_tree@, 30)
                - frequency::frequency_sum(initial_distance, 30) < 255 {
                initial_matches as int + frequency::frequency_sum(distance_tree@, 30)
                    - frequency::frequency_sum(initial_distance, 30)
            } else { 255 },
            initial_records == storage::records(initial_bytes, initial_filled as nat),
            initial_start <= *start,
            *start + *lookahead == initial_start + initial_lookahead,
            *start + *lookahead <= window_size,
            *start + 258 <= window_size <= window.len(),
            262 < history_size <= 32768,
            bytes.len() == initial_bytes.len(), bytes.len() <= 32768 * 3, bytes.len() % 3 == 0,
            initial_filled <= *filled, *filled + 6 <= bytes.len(), *filled % 3 == 0,
            storage::zero_tail(bytes@, *filled as nat),
            literal_tree.len() == initial_literal.len(), 286 <= literal_tree.len(),
            distance_tree.len() == initial_distance.len(), 30 <= distance_tree.len(),
            literal_tree@[256].a == 1,
            frequency::frequency_sum(literal_tree@, 286) == *filled / 3 + 1,
            frequency::frequency_sum(distance_tree@, 30) <= *filled / 3,
            forall|input: Seq<u8>, origin: nat, position: nat|
                #[trigger] tokens::prefix(input, origin, initial_records, position)
                    && window_model::window_input(input, window@, initial_start as nat, position, initial_lookahead as nat)
                    && (initial_start == 0 || position > 0) ==>
                    tokens::prefix(input, origin, storage::records(bytes@, *filled as nat),
                        (position + *start - initial_start) as nat)
                    && window_model::window_input(input, window@, *start as nat,
                        (position + *start - initial_start) as nat, *lookahead as nat),
            storage::valid_records(initial_records) ==> storage::valid_records(storage::records(bytes@, *filled as nat)),
            storage::literal_histogram(initial_literal, initial_records) ==>
                storage::literal_histogram(literal_tree@, storage::records(bytes@, *filled as nat)),
            storage::length_histogram(initial_literal, initial_records) ==>
                storage::length_histogram(literal_tree@, storage::records(bytes@, *filled as nat)),
            storage::distance_histogram(initial_distance, initial_records) ==>
                storage::distance_histogram(distance_tree@, storage::records(bytes@, *filled as nat)),
        decreases *lookahead,
    ))]
    loop {
        let flush = step(
            window,
            window_size,
            history_size,
            bytes,
            filled,
            literal_tree,
            distance_tree,
            matches,
            lookahead,
            start,
            prior,
        );
        if flush || *lookahead < super::tree_parameters::MIN_LOOKAHEAD {
            return flush;
        }
    }
}

#[inline]
#[allow(clippy::too_many_arguments)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires *old(prior) < 3, 0 < *old(lookahead),
        *old(start) + 258 <= window_size <= window.len(),
        *old(start) + *old(lookahead) <= window.len(),
        262 < history_size <= 32768,
        old(bytes).len() <= 32768 * 3, old(bytes).len() % 3 == 0,
        *old(filled) + 6 <= old(bytes).len(), *old(filled) % 3 == 0,
        crate::encoder_symbol_specs::zero_tail(old(bytes)@, *old(filled) as nat),
        286 <= old(literal_tree).len(), 30 <= old(distance_tree).len(),
        old(literal_tree)@[256].a == 1,
        crate::encoder_heap_initial_specs::frequency_sum(old(literal_tree)@, 286) == *old(filled) / 3 + 1,
        crate::encoder_heap_initial_specs::frequency_sum(old(distance_tree)@, 30) <= *old(filled) / 3,
    ensures *final(prior) < 3,
        frequency::frequency_sum(final(distance_tree)@, 30)
            == frequency::frequency_sum(old(distance_tree)@, 30)
                + if *final(start) - *old(start) >= 3 { 1int } else { 0int },
        *final(matches) as int == if *final(start) - *old(start) >= 3 && *old(matches) < 255 {
            *old(matches) as int + 1
        } else { *old(matches) as int },
        1 <= *final(start) - *old(start) <= 258,
        *final(lookahead) < *old(lookahead),
        *final(start) + *final(lookahead) == *old(start) + *old(lookahead),
        *final(filled) == *old(filled) + 3,
        *final(filled) % 3 == 0, *final(filled) + 3 <= final(bytes).len(),
        final(bytes).len() == old(bytes).len(),
        crate::encoder_symbol_specs::zero_tail(final(bytes)@, *final(filled) as nat),
        storage::valid_records(storage::records(old(bytes)@, *old(filled) as nat)) ==>
            storage::valid_records(storage::records(final(bytes)@, *final(filled) as nat)),
        final(literal_tree).len() == old(literal_tree).len(),
        final(distance_tree).len() == old(distance_tree).len(),
        final(literal_tree)@[256].a == 1,
        crate::encoder_heap_initial_specs::frequency_sum(final(literal_tree)@, 286) == *final(filled) / 3 + 1,
        crate::encoder_heap_initial_specs::frequency_sum(final(distance_tree)@, 30) <= *final(filled) / 3,
        result == (*final(filled) == final(bytes).len() - 3),
        !result ==> *final(filled) + 6 <= final(bytes).len(),
        forall|input: Seq<u8>, origin: nat, position: nat|
            #[trigger] tokens::prefix(input, origin,
                crate::encoder_symbol_specs::records(old(bytes)@, *old(filled) as nat), position)
                && window_model::window_input(input, window@, *old(start) as nat, position, *old(lookahead) as nat)
                && (*old(start) == 0 || position > 0) ==>
                tokens::prefix(input, origin,
                    crate::encoder_symbol_specs::records(final(bytes)@, *final(filled) as nat),
                    (position + *final(start) - *old(start)) as nat)
                && window_model::window_input(input, window@, *final(start) as nat,
                    (position + *final(start) - *old(start)) as nat, *final(lookahead) as nat),
        crate::encoder_symbol_specs::literal_histogram(old(literal_tree)@,
            crate::encoder_symbol_specs::records(old(bytes)@, *old(filled) as nat)) ==>
            crate::encoder_symbol_specs::literal_histogram(final(literal_tree)@,
                crate::encoder_symbol_specs::records(final(bytes)@, *final(filled) as nat)),
        crate::encoder_symbol_specs::length_histogram(old(literal_tree)@,
            crate::encoder_symbol_specs::records(old(bytes)@, *old(filled) as nat)) ==>
            crate::encoder_symbol_specs::length_histogram(final(literal_tree)@,
                crate::encoder_symbol_specs::records(final(bytes)@, *final(filled) as nat)),
        crate::encoder_symbol_specs::distance_histogram(old(distance_tree)@,
            crate::encoder_symbol_specs::records(old(bytes)@, *old(filled) as nat)) ==>
            crate::encoder_symbol_specs::distance_histogram(final(distance_tree)@,
                crate::encoder_symbol_specs::records(final(bytes)@, *final(filled) as nat)),
))]
pub(super) fn step(
    window: &[u8],
    window_size: usize,
    history_size: usize,
    bytes: &mut [u8],
    filled: &mut usize,
    literal_tree: &mut [super::Value],
    distance_tree: &mut [super::Value],
    matches: &mut u8,
    lookahead: &mut usize,
    start: &mut usize,
    prior: &mut usize,
) -> bool {
    *prior = discover(window, window_size, *start, *lookahead, *prior);
    let bflush;
    if *prior >= super::tree_parameters::STD_MIN_MATCH {
        let record = matched(*prior);
        bflush = super::symbol_tally::matched(
            bytes,
            filled,
            literal_tree,
            distance_tree,
            matches,
            history_size,
            record,
        );
        super::window_cursor::consume(lookahead, start, *prior);
        *prior = 0;
    } else {
        let byte = literal(window, *start);
        bflush = super::symbol_tally::literal(bytes, filled, literal_tree, byte);
        super::window_cursor::consume(lookahead, start, 1);
    }
    bflush
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires prior < 3, start + 258 <= window_size <= window.len(),
    ensures result <= 258,
        (lookahead < 3 || start == 0) ==> result == prior,
        result >= 3 ==> result <= lookahead,
        (result >= 3) == (lookahead >= 3 && start > 0
            && window@[start as int - 1] == window@[start as int]
            && window@[start as int] == window@[start as int + 1]
            && window@[start as int + 1] == window@[start as int + 2]),
        forall|input: Seq<u8>, position: nat|
            #[trigger] window_model::window_input(input, window@, start as nat, position, lookahead as nat)
                && position > 0 && result >= 3 ==>
                input.take(position as int)
                    + crate::match_copy_specs::repeated(input.take(position as int), 1, result as nat)
                    == input.take((position + result) as int),
))]
pub(super) fn discover(
    window: &[u8],
    window_size: usize,
    start: usize,
    lookahead: usize,
    prior: usize,
) -> usize {
    if lookahead >= super::tree_parameters::STD_MIN_MATCH && start > 0 {
        let length = super::match_prefix::rle_window_probe(window, start, lookahead, prior);
        assert!(start - 1 + length < window_size, "wild scan");
        #[cfg(verus_keep_ghost)]
        proof! {
            if window@[start as int - 1] == window@[start as int]
                && window@[start as int] == window@[start as int + 1] {
                let target = Seq::new(256, |_: int| window@[start as int - 1]);
                let tail = window@.subrange(start as int + 2, start as int + 258);
                let matched = choose|matched: nat| matched <= 256
                    && #[trigger] window_model::longest(target, tail, matched)
                    && length as int == (if matched + 2 <= lookahead { matched as int + 2 } else { lookahead as int });
                assert(target[0] == window@[start as int - 1]);
                assert(tail[0] == window@[start as int + 2]);
                if matched == 0 {
                    assert(target[0] != tail[0]);
                } else {
                    assert(target[0] == tail[0]);
                }
            }
        }
        length
    } else {
        prior
    }
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires start < window.len(),
    ensures result == window@[start as int],
        forall|input: Seq<u8>, position: nat, lookahead: nat|
            lookahead > 0
                && #[trigger] window_model::window_input(input, window@, start as nat, position, lookahead) ==>
                result == input[position as int],
))]
pub(super) fn literal(window: &[u8], start: usize) -> u8 {
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|input: Seq<u8>, position: nat, lookahead: nat|
            lookahead > 0
                && #[trigger] window_model::window_input(input, window@, start as nat, position, lookahead) implies
                window@[start as int] == input[position as int] by {
            let index: int = 0;
            assert(input[position + index] == window@[start + index]);
        }
    }
    window[start]
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires 3 <= length <= 258,
    ensures result.0 == 1, result.1 + 3 == length, result.1 <= 255,
        forall|input: Seq<u8>, origin: nat, records: Seq<(u16, u8)>, position: nat|
            #[trigger] tokens::prefix(input, origin, records, position)
                && position > 0 && position + length <= input.len()
                && input.take(position as int)
                    + crate::match_copy_specs::repeated(input.take(position as int), 1, length as nat)
                    == input.take((position + length) as int) ==>
                tokens::prefix(input, origin, records.push((result.0 as u16, result.1 as u8)), (position + length) as nat),
))]
pub(super) fn matched(length: usize) -> (usize, usize) {
    let record = (1, length - super::tree_parameters::STD_MIN_MATCH);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|input: Seq<u8>, origin: nat, records: Seq<(u16, u8)>, position: nat|
            #[trigger] tokens::prefix(input, origin, records, position)
                && position > 0 && position + length <= input.len()
                && input.take(position as int)
                    + crate::match_copy_specs::repeated(input.take(position as int), 1, length as nat)
                    == input.take((position + length) as int) implies
                tokens::prefix(input, origin, records.push((record.0 as u16, record.1 as u8)), (position + length) as nat) by {
            crate::encoder_history_proofs::matched(
                input, origin, records, position, record.0 as u16, record.1 as u8);
        }
    }
    record
}
