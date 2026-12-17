#[cfg(verus_keep_ghost)]
use crate::encoder_match_prefix_specs as model;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == (if *old(available) as usize <= size { *old(available) as usize } else { size }),
        result <= size, result <= *old(available),
        *final(available) + result == *old(available),
        (result == 0) == (*old(available) == 0 || size == 0),
        *old(available) > 0 && size > 0 ==> *final(available) < *old(available),
))]
pub(super) fn take(available: &mut u32, size: usize) -> usize {
    let len = Ord::min(*available as usize, size);
    if len == 0 {
        return 0;
    }
    *available -= len as u32;
    len
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires count <= core::ffi::c_ulong::MAX,
    ensures
        (*final(next))@.provenance == (*old(next))@.provenance,
        (*final(next)).addr() == ((*old(next)).addr() as int + count) % (usize::MAX as int + 1),
        *final(total) == (*old(total) as int + count) % (core::ffi::c_ulong::MAX as int + 1),
))]
pub(super) fn advance(next: &mut *mut u8, total: &mut core::ffi::c_ulong, count: usize) {
    *next = next.wrapping_add(count);
    *total = total.wrapping_add(count as core::ffi::c_ulong);
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires *old(lookahead) + count <= usize::MAX,
    ensures *final(lookahead) == *old(lookahead) + count,
        count > 0 ==> *final(lookahead) > *old(lookahead),
        forall|size: nat, start: nat, free: nat|
            count <= free && #[trigger] model::window_capacity(size, start, *old(lookahead) as nat, free) ==>
                model::window_capacity(size, start, *final(lookahead) as nat, (free - count) as nat),
))]
pub(super) fn extend(lookahead: &mut usize, count: usize) {
    *lookahead += count;
}

#[cfg(test)]
mod tests {
    #[test]
    fn input_settlement_preserves_zero_and_wraps_totals() {
        let mut storage = [17u8; 16];
        for original_next in [core::ptr::null_mut(), storage.as_mut_ptr()] {
            for original_available in [0, 1, 7, u32::MAX] {
                for requested in [0, 1, 7, usize::MAX] {
                    for original_total in
                        [0, 1, core::ffi::c_ulong::MAX - 1, core::ffi::c_ulong::MAX]
                    {
                        let mut next = original_next;
                        let mut available = original_available;
                        let mut total = original_total;
                        let consumed = super::take(&mut available, requested);
                        super::advance(&mut next, &mut total, consumed);
                        let expected = requested.min(original_available as usize);
                        assert_eq!(consumed, expected);
                        assert_eq!(available as usize, original_available as usize - expected);
                        assert_eq!(
                            next.addr() as u128,
                            (original_next.addr() as u128 + expected as u128)
                                % (usize::MAX as u128 + 1)
                        );
                        assert_eq!(
                            total as u128,
                            (original_total as u128 + expected as u128)
                                % (core::ffi::c_ulong::MAX as u128 + 1)
                        );
                    }
                }
            }
        }
    }
}
