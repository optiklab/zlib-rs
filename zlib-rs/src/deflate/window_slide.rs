#[cfg(verus_keep_ghost)]
use crate::encoder_match_prefix_specs as model;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires start + lookahead <= window_size,
    ensures result + start + lookahead == window_size,
        result <= window_size,
        model::window_capacity(window_size as nat, start as nat, lookahead as nat, result as nat),
        start + 263 <= window_size && lookahead < 262 ==> result >= 2,
))]
pub(super) fn space(window_size: usize, lookahead: usize, start: usize) -> usize {
    window_size - lookahead - start
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires 512 <= wsize <= 32768, *old(more) <= wsize,
    ensures *final(more) == *old(more) + wsize,
        wsize <= *final(more) <= 2 * wsize,
        forall|start: nat, lookahead: nat|
            #[trigger] model::window_capacity((2 * wsize) as nat, (start + wsize) as nat, lookahead, *old(more) as nat) ==>
                model::window_capacity((2 * wsize) as nat, start, lookahead, *final(more) as nat),
))]
pub(super) fn reclaim(more: &mut usize, wsize: usize) {
    *more += wsize;
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires 512 <= wsize <= 32768,
    ensures result == (start >= 2 * wsize - 262),
        result ==> wsize < start,
        !result ==> start + 263 <= 2 * wsize,
))]
pub(super) fn needed(start: usize, wsize: usize) -> bool {
    start >= wsize + (wsize - super::tree_parameters::MIN_LOOKAHEAD)
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires 512 <= wsize <= 32768, 2 * wsize <= old(window).len(),
        wsize < *old(start) <= 2 * wsize,
    ensures final(window).len() == old(window).len(),
        final(window)@.take(wsize as int) == old(window)@.subrange(wsize as int, 2 * wsize as int),
        final(window)@.skip(wsize as int) == old(window)@.skip(wsize as int),
        *final(start) == *old(start) - wsize, 0 < *final(start) <= wsize,
        *final(match_start) as int == (if *old(match_start) >= wsize { *old(match_start) as int - wsize } else { 0 }),
        *final(prev_length) == (if *old(match_start) >= wsize { *old(prev_length) } else { 0 }),
        *final(insert) == (if *old(insert) <= *final(start) { *old(insert) } else { *final(start) }),
        *final(block_start) as int == (if *old(block_start) as int - wsize >= isize::MIN as int {
            *old(block_start) as int - wsize
        } else {
            *old(block_start) as int - wsize + usize::MAX as int + 1
        }),
        forall|input: Seq<u8>, position: nat, lookahead: nat|
            *old(start) + lookahead <= 2 * wsize
                && #[trigger] model::rle_pending_window(input, old(window)@, *old(start) as nat, position, lookahead) ==>
                model::rle_source_window(input, final(window)@, *final(start) as nat, position, lookahead),
        forall|input: Seq<u8>, position: nat, lookahead: nat|
            *old(start) + lookahead <= 2 * wsize
                && #[trigger] model::window_input(input, old(window)@, *old(start) as nat, position, lookahead) ==>
                model::window_input(input, final(window)@, *final(start) as nat, position, lookahead),
))]
pub(super) fn shift(
    window: &mut [u8],
    wsize: usize,
    match_start: &mut u16,
    prev_length: &mut u16,
    start: &mut usize,
    block_start: &mut isize,
    insert: &mut usize,
) {
    slide(window, wsize);
    if *match_start >= wsize as u16 {
        *match_start -= wsize as u16;
    } else {
        *match_start = 0;
        *prev_length = 0;
    }
    *start -= wsize;
    *block_start = (*block_start).wrapping_sub(wsize as isize);
    *insert = Ord::min(*insert, *start);
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires 512 <= wsize <= 32768, 2 * wsize <= old(window).len(),
    ensures final(window).len() == old(window).len(),
        final(window)@.take(wsize as int) == old(window)@.subrange(wsize as int, 2 * wsize as int),
        final(window)@.skip(wsize as int) == old(window)@.skip(wsize as int),
        forall|input: Seq<u8>, start: nat, position: nat, lookahead: nat|
            wsize < start && start + lookahead <= 2 * wsize
                && #[trigger] model::rle_pending_window(input, old(window)@, start, position, lookahead) ==>
                model::rle_source_window(input, final(window)@, (start - wsize) as nat, position, lookahead),
        forall|input: Seq<u8>, start: nat, position: nat, lookahead: nat|
            wsize < start && start + lookahead <= 2 * wsize
                && #[trigger] model::window_input(input, old(window)@, start, position, lookahead) ==>
                model::window_input(input, final(window)@, (start - wsize) as nat, position, lookahead),
))]
pub(super) fn slide(window: &mut [u8], wsize: usize) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before = window@;
    }
    {
        let (old, new) = window[..2 * wsize].split_at_mut(wsize);
        old.copy_from_slice(new);
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(window@.take(wsize as int) =~= before.subrange(wsize as int, 2 * wsize as int));
        assert(window@.skip(wsize as int) =~= before.skip(wsize as int));
        assert forall|input: Seq<u8>, start: nat, position: nat, lookahead: nat|
            wsize < start && start + lookahead <= 2 * wsize
                && #[trigger] model::rle_pending_window(input, before, start, position, lookahead) implies
                model::rle_source_window(input, window@, (start - wsize) as nat, position, lookahead) by {
            crate::encoder_match_prefix_proofs::rle_slid_window(
                input, before, window@, wsize as nat, start, position, lookahead);
        }
        assert forall|input: Seq<u8>, start: nat, position: nat, lookahead: nat|
            wsize < start && start + lookahead <= 2 * wsize
                && #[trigger] model::window_input(input, before, start, position, lookahead) implies
                model::window_input(input, window@, (start - wsize) as nat, position, lookahead) by {
            crate::encoder_match_prefix_proofs::window_input_slid(
                input, before, window@, wsize as nat, start, position, lookahead);
        }
    }
}
