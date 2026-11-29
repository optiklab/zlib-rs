#![forbid(unsafe_code)]

#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(super) const ALIGN_SIZE: usize = 64;
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(super) const WINDOW_SIZE: usize = 32768 + 64;
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(super) const MAX_STATE_SIZE: usize = isize::MAX as usize - WINDOW_SIZE - 127;

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(super) struct InflateAllocOffsets {
    pub(super) total_size: usize,
    pub(super) state_pos: usize,
    pub(super) window_pos: usize,
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result < 64, (address as int + result) % 64 == 0,
        address % 64 == 0 ==> result == 0,
))]
pub(super) fn alignment_offset(address: usize) -> usize {
    let remainder = address % ALIGN_SIZE;
    if remainder == 0 {
        0
    } else {
        ALIGN_SIZE - remainder
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires state_size <= MAX_STATE_SIZE,
    ensures result.state_pos == 0,
        state_size <= result.window_pos < state_size as int + 64,
        result.window_pos % 64 == 0,
        result.total_size == result.window_pos + 32896,
        0 < result.total_size <= isize::MAX,
        result.total_size % 64 == 0,
        result.state_pos + state_size <= result.window_pos,
        63 + result.window_pos + 32832 <= result.total_size,
))]
pub(super) fn for_state_size(state_size: usize) -> InflateAllocOffsets {
    let window_pos = state_size + alignment_offset(state_size);
    // The extra alignment unit includes every possible leading alignment gap.
    let total_size = window_pos + WINDOW_SIZE + ALIGN_SIZE;
    InflateAllocOffsets {
        total_size,
        state_pos: 0,
        window_pos,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_matches_original_and_contains_both_ranges() {
        for state_size in (0..4096).chain([
            core::mem::size_of::<super::super::State>(),
            MAX_STATE_SIZE - 1,
            MAX_STATE_SIZE,
        ]) {
            let layout = for_state_size(state_size);
            let original_window = state_size.next_multiple_of(64);
            let original_total = (original_window + WINDOW_SIZE + 63).next_multiple_of(64);
            assert_eq!(layout.state_pos, 0);
            assert_eq!(layout.window_pos, original_window);
            assert_eq!(layout.total_size, original_total);
            assert!(layout.total_size <= isize::MAX as usize);
            for shift in 0..64 {
                assert!(shift + state_size <= shift + layout.window_pos);
                assert!(shift + layout.window_pos + WINDOW_SIZE <= layout.total_size);
            }
        }
    }

    #[test]
    fn alignment_offset_covers_every_residue_without_address_overflow() {
        for address in (0..128).chain(usize::MAX - 127..=usize::MAX) {
            let offset = alignment_offset(address);
            assert!(offset < 64);
            assert_eq!((address as u128 + offset as u128) % 64, 0);
            if address <= usize::MAX - 63 {
                assert_eq!(offset, address.next_multiple_of(64) - address);
            }
        }
    }
}
