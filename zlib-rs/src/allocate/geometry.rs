#![forbid(unsafe_code)]

// These arithmetic contracts do not establish callback allocation, provenance,
// header initialization, or the right to free the recovered base pointer.
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(super) const HEADER_SIZE: usize = usize::BITS as usize / 8;

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires size <= isize::MAX, 1 <= alignment <= 64,
    ensures result == size + HEADER_SIZE + alignment,
        size < result <= usize::MAX,
))]
pub(super) fn request_extent(size: usize, alignment: usize) -> usize {
    size + HEADER_SIZE + alignment
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires alignment == 1 || alignment == 2 || alignment == 4 ||
        alignment == 8 || alignment == 16 || alignment == 32 || alignment == 64,
    ensures HEADER_SIZE <= result < HEADER_SIZE + alignment,
        (address as int + result) % (alignment as int) == 0,
        0 <= result - HEADER_SIZE,
        result - HEADER_SIZE + HEADER_SIZE == result,
))]
pub(super) fn return_offset(address: usize, alignment: usize) -> usize {
    let remainder = address % alignment;
    let align_diff = if remainder == 0 {
        0
    } else {
        alignment - remainder
    };
    if align_diff < HEADER_SIZE {
        align_diff + core::cmp::max(HEADER_SIZE, alignment)
    } else {
        align_diff
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adapter_geometry_matches_original_at_boundaries() {
        for alignment in [1, 2, 4, 8, 16, 32, 64] {
            for size in [0, 1, 127, isize::MAX as usize - 64, isize::MAX as usize] {
                let extent = request_extent(size, alignment);
                assert_eq!(
                    extent as u128,
                    size as u128 + HEADER_SIZE as u128 + alignment as u128
                );
                for address in (0..128).chain(usize::MAX - 127..=usize::MAX) {
                    let offset = return_offset(address, alignment);
                    assert!(offset >= HEADER_SIZE);
                    assert!(offset + size < extent);
                    assert_eq!((address as u128 + offset as u128) % alignment as u128, 0);
                    if address <= usize::MAX - 64 {
                        let diff = address.next_multiple_of(alignment) - address;
                        let original = if diff < HEADER_SIZE {
                            diff + HEADER_SIZE.max(alignment)
                        } else {
                            diff
                        };
                        assert_eq!(offset, original);
                    }
                }
            }
        }
    }
}
