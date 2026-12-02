#![forbid(unsafe_code)]

use super::hash_value::HASH_SIZE;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(super) const ALIGN_SIZE: usize = 64;
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(super) const POS_SIZE: usize = 2;
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(super) const MAX_STATE_SIZE: usize =
    isize::MAX as usize - (4 * 32768 + HASH_SIZE * POS_SIZE + 7 * 32768 + 7 * ALIGN_SIZE);

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(super) struct DeflateAllocOffsets {
    pub(super) total_size: usize,
    pub(super) state_pos: usize,
    pub(super) window_pos: usize,
    pub(super) pending_pos: usize,
    pub(super) sym_buf_pos: usize,
    pub(super) prev_pos: usize,
    pub(super) head_pos: usize,
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires size <= usize::MAX - 63,
    ensures size <= result < size as int + 64, result % 64 == 0,
))]
pub(super) fn align_size(size: usize) -> usize {
    let remainder = size % ALIGN_SIZE;
    if remainder == 0 {
        size
    } else {
        size + (ALIGN_SIZE - remainder)
    }
}

#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires state_size <= MAX_STATE_SIZE, 8 <= window_bits <= 15,
        128 <= lit_bufsize <= 32768,
    ensures result.state_pos == 0,
        state_size <= result.window_pos < state_size as int + 64,
        result.window_pos as int + 2 * (1usize << window_bits) <= result.prev_pos
            < result.window_pos as int + 2 * (1usize << window_bits) + 64,
        result.prev_pos as int + POS_SIZE * (1usize << window_bits) <= result.head_pos
            < result.prev_pos as int + POS_SIZE * (1usize << window_bits) + 64,
        result.head_pos as int + HASH_SIZE * POS_SIZE <= result.pending_pos
            < result.head_pos as int + HASH_SIZE * POS_SIZE + 64,
        result.pending_pos as int + 4 * lit_bufsize <= result.sym_buf_pos
            < result.pending_pos as int + 4 * lit_bufsize + 64,
        result.sym_buf_pos as int + 3 * lit_bufsize + 63 <= result.total_size
            < result.sym_buf_pos as int + 3 * lit_bufsize + 127,
        result.window_pos % 64 == 0, result.prev_pos % 64 == 0,
        result.head_pos % 64 == 0, result.pending_pos % 64 == 0,
        result.sym_buf_pos % 64 == 0, result.total_size % 64 == 0,
        0 < result.total_size <= isize::MAX,
))]
pub(super) fn for_state_size(
    state_size: usize,
    window_bits: usize,
    lit_bufsize: usize,
) -> DeflateAllocOffsets {
    let window_count = 1usize << window_bits;
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(256usize <= (1usize << window_bits) <= 32768usize) by (bit_vector)
            requires 8usize <= window_bits <= 15usize;
    }
    let window_size = window_count * 2;
    let prev_size = window_count * POS_SIZE;
    let head_size = HASH_SIZE * POS_SIZE;
    let pending_size = lit_bufsize * 4;
    let sym_buf_size = lit_bufsize * 3;

    let state_pos = 0;
    let window_pos = align_size(state_size);
    let prev_pos = align_size(window_pos + window_size);
    let head_pos = align_size(prev_pos + prev_size);
    let pending_pos = align_size(head_pos + head_size);
    let sym_buf_pos = align_size(pending_pos + pending_size);
    // Include every possible leading alignment gap before rounding the allocation.
    let total_size = align_size(sym_buf_pos + sym_buf_size + ALIGN_SIZE - 1);

    DeflateAllocOffsets {
        total_size,
        state_pos,
        window_pos,
        pending_pos,
        sym_buf_pos,
        prev_pos,
        head_pos,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_matches_original_and_preserves_leading_alignment_space() {
        for state_size in (0..128).chain([
            core::mem::size_of::<super::super::State>(),
            MAX_STATE_SIZE - 1,
            MAX_STATE_SIZE,
        ]) {
            for window_bits in 8..=15 {
                for mem_level in 1..=9 {
                    let lit_bufsize = 1 << (mem_level + 6);
                    let layout = for_state_size(state_size, window_bits, lit_bufsize);
                    let window = state_size.next_multiple_of(64);
                    let prev = (window + (1 << window_bits) * 2).next_multiple_of(64);
                    let head = (prev + (1 << window_bits) * 2).next_multiple_of(64);
                    let pending = (head + HASH_SIZE * 2).next_multiple_of(64);
                    let symbols = (pending + lit_bufsize * 4).next_multiple_of(64);
                    let total = (symbols + lit_bufsize * 3 + 63).next_multiple_of(64);
                    assert_eq!(
                        (
                            layout.state_pos,
                            layout.window_pos,
                            layout.prev_pos,
                            layout.head_pos,
                            layout.pending_pos,
                            layout.sym_buf_pos,
                            layout.total_size,
                        ),
                        (0, window, prev, head, pending, symbols, total)
                    );
                    assert!(layout.total_size <= isize::MAX as usize);
                    for shift in 0..64 {
                        assert!(shift + state_size <= shift + layout.window_pos);
                        assert!(shift + layout.sym_buf_pos + lit_bufsize * 3 <= layout.total_size);
                    }
                }
            }
        }
    }
}
