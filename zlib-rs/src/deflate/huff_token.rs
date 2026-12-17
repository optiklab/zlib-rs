#[cfg(verus_keep_ghost)]
use crate::{
    encoder_heap_initial_specs as frequency, encoder_history_specs as tokens,
    encoder_match_prefix_specs as window_model, encoder_symbol_specs as storage,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires *old(lookahead) > 0, *old(start) + *old(lookahead) <= window.len(),
        old(bytes).len() <= 32768 * 3, old(bytes).len() % 3 == 0,
        *old(filled) + 6 <= old(bytes).len(), *old(filled) % 3 == 0,
        storage::zero_tail(old(bytes)@, *old(filled) as nat),
        286 <= old(tree).len(), old(tree)@[256].a == 1,
        frequency::frequency_sum(old(tree)@, 286) == *old(filled) / 3 + 1,
    ensures 1 <= *final(start) - *old(start) <= *old(lookahead),
        *final(lookahead) < *old(lookahead),
        *final(start) + *final(lookahead) == *old(start) + *old(lookahead),
        *final(filled) == *old(filled) + 3 * (*final(start) - *old(start)),
        *final(filled) % 3 == 0, *final(filled) + 3 <= final(bytes).len(),
        final(bytes).len() == old(bytes).len(),
        storage::zero_tail(final(bytes)@, *final(filled) as nat),
        storage::valid_records(storage::records(old(bytes)@, *old(filled) as nat)) ==>
            storage::valid_records(storage::records(final(bytes)@, *final(filled) as nat)),
        final(tree).len() == old(tree).len(), final(tree)@[256].a == 1,
        frequency::frequency_sum(final(tree)@, 286) == *final(filled) / 3 + 1,
        result == (*final(filled) == final(bytes).len() - 3),
        !result ==> *final(filled) + 6 <= final(bytes).len() && *final(lookahead) == 0,
        forall|input: Seq<u8>, origin: nat, position: nat|
            #[trigger] tokens::prefix(input, origin, storage::records(old(bytes)@, *old(filled) as nat), position)
                && window_model::window_input(input, window@, *old(start) as nat, position, *old(lookahead) as nat) ==>
                tokens::prefix(input, origin, storage::records(final(bytes)@, *final(filled) as nat),
                    (position + *final(start) - *old(start)) as nat)
                && window_model::window_input(input, window@, *final(start) as nat,
                    (position + *final(start) - *old(start)) as nat, *final(lookahead) as nat),
        storage::literal_histogram(old(tree)@, storage::records(old(bytes)@, *old(filled) as nat)) ==>
            storage::literal_histogram(final(tree)@, storage::records(final(bytes)@, *final(filled) as nat)),
        storage::length_histogram(old(tree)@, storage::records(old(bytes)@, *old(filled) as nat)) ==>
            storage::length_histogram(final(tree)@, storage::records(final(bytes)@, *final(filled) as nat)),
        forall|distance: Seq<super::Value>|
            #[trigger] storage::distance_histogram(distance, storage::records(old(bytes)@, *old(filled) as nat)) ==>
                storage::distance_histogram(distance, storage::records(final(bytes)@, *final(filled) as nat)),
        forall|index: int| 0 <= index < old(tree).len() ==> #[trigger] final(tree)@[index].b == old(tree)@[index].b,
))]
pub(super) fn batch(
    window: &[u8],
    bytes: &mut [u8],
    filled: &mut usize,
    tree: &mut [super::Value],
    lookahead: &mut usize,
    start: &mut usize,
) -> bool {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost initial_start = *start;
        let ghost initial_lookahead = *lookahead;
        let ghost initial_filled = *filled;
        let ghost initial_bytes = bytes@;
        let ghost initial_tree = tree@;
        let ghost initial_records = storage::records(bytes@, *filled as nat);
    }
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant 0 < *lookahead <= initial_lookahead,
            initial_start == *old(start), initial_lookahead == *old(lookahead),
            initial_filled == *old(filled), initial_bytes == old(bytes)@, initial_tree == old(tree)@,
            initial_records == storage::records(initial_bytes, initial_filled as nat),
            initial_start <= *start,
            *start + *lookahead == initial_start + initial_lookahead,
            *start + *lookahead <= window.len(),
            bytes.len() == initial_bytes.len(), bytes.len() <= 32768 * 3, bytes.len() % 3 == 0,
            *filled == initial_filled + 3 * (*start - initial_start),
            *filled + 6 <= bytes.len(), *filled % 3 == 0,
            storage::zero_tail(bytes@, *filled as nat),
            tree.len() == initial_tree.len(), 286 <= tree.len(), tree@[256].a == 1,
            frequency::frequency_sum(tree@, 286) == *filled / 3 + 1,
            forall|input: Seq<u8>, origin: nat, position: nat|
                #[trigger] tokens::prefix(input, origin, initial_records, position)
                    && window_model::window_input(input, window@, initial_start as nat, position, initial_lookahead as nat) ==>
                    tokens::prefix(input, origin, storage::records(bytes@, *filled as nat),
                        (position + *start - initial_start) as nat)
                    && window_model::window_input(input, window@, *start as nat,
                        (position + *start - initial_start) as nat, *lookahead as nat),
            storage::valid_records(initial_records) ==> storage::valid_records(storage::records(bytes@, *filled as nat)),
            storage::literal_histogram(initial_tree, initial_records) ==>
                storage::literal_histogram(tree@, storage::records(bytes@, *filled as nat)),
            storage::length_histogram(initial_tree, initial_records) ==>
                storage::length_histogram(tree@, storage::records(bytes@, *filled as nat)),
            forall|distance: Seq<super::Value>|
                #[trigger] storage::distance_histogram(distance, initial_records) ==>
                    storage::distance_histogram(distance, storage::records(bytes@, *filled as nat)),
            forall|index: int| 0 <= index < initial_tree.len() ==> #[trigger] tree@[index].b == initial_tree[index].b,
        decreases *lookahead,
    ))]
    loop {
        let flush = step(window, bytes, filled, tree, lookahead, start);
        if flush || *lookahead == 0 {
            return flush;
        }
    }
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires *old(lookahead) > 0, *old(start) + *old(lookahead) <= window.len(),
        old(bytes).len() <= 32768 * 3, old(bytes).len() % 3 == 0,
        *old(filled) + 6 <= old(bytes).len(), *old(filled) % 3 == 0,
        storage::zero_tail(old(bytes)@, *old(filled) as nat),
        286 <= old(tree).len(), old(tree)@[256].a == 1,
        frequency::frequency_sum(old(tree)@, 286) == *old(filled) / 3 + 1,
    ensures *final(start) == *old(start) + 1,
        *final(lookahead) == *old(lookahead) - 1,
        *final(start) + *final(lookahead) == *old(start) + *old(lookahead),
        *final(filled) == *old(filled) + 3,
        *final(filled) % 3 == 0, *final(filled) + 3 <= final(bytes).len(),
        final(bytes).len() == old(bytes).len(),
        storage::records(final(bytes)@, *final(filled) as nat)
            == storage::records(old(bytes)@, *old(filled) as nat).push((0u16, window@[*old(start) as int])),
        storage::zero_tail(final(bytes)@, *final(filled) as nat),
        storage::valid_records(storage::records(old(bytes)@, *old(filled) as nat)) ==>
            storage::valid_records(storage::records(final(bytes)@, *final(filled) as nat)),
        final(tree).len() == old(tree).len(), final(tree)@[256].a == 1,
        frequency::frequency_sum(final(tree)@, 286) == *final(filled) / 3 + 1,
        result == (*final(filled) == final(bytes).len() - 3),
        !result ==> *final(filled) + 6 <= final(bytes).len(),
        forall|input: Seq<u8>, origin: nat, position: nat|
            #[trigger] tokens::prefix(input, origin, storage::records(old(bytes)@, *old(filled) as nat), position)
                && window_model::window_input(input, window@, *old(start) as nat, position, *old(lookahead) as nat) ==>
                tokens::prefix(input, origin, storage::records(final(bytes)@, *final(filled) as nat), position + 1)
                && window_model::window_input(input, window@, *final(start) as nat, position + 1, *final(lookahead) as nat),
        storage::literal_histogram(old(tree)@, storage::records(old(bytes)@, *old(filled) as nat)) ==>
            storage::literal_histogram(final(tree)@, storage::records(final(bytes)@, *final(filled) as nat)),
        storage::length_histogram(old(tree)@, storage::records(old(bytes)@, *old(filled) as nat)) ==>
            storage::length_histogram(final(tree)@, storage::records(final(bytes)@, *final(filled) as nat)),
        forall|distance: Seq<super::Value>|
            #[trigger] storage::distance_histogram(distance, storage::records(old(bytes)@, *old(filled) as nat)) ==>
                storage::distance_histogram(distance, storage::records(final(bytes)@, *final(filled) as nat)),
        forall|index: int| 0 <= index < old(tree).len() ==> #[trigger] final(tree)@[index].b == old(tree)@[index].b,
        forall|index: int| 0 <= index < old(tree).len() && index != window@[*old(start) as int] ==>
            #[trigger] final(tree)@[index].a == old(tree)@[index].a,
))]
pub(super) fn step(
    window: &[u8],
    bytes: &mut [u8],
    filled: &mut usize,
    tree: &mut [super::Value],
    lookahead: &mut usize,
    start: &mut usize,
) -> bool {
    let byte = super::rle_token::literal(window, *start);
    let flush = super::symbol_tally::literal(bytes, filled, tree, byte);
    super::window_cursor::consume(lookahead, start, 1);
    flush
}
