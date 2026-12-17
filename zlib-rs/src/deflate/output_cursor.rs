#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires count <= *old(available), count <= core::ffi::c_ulong::MAX,
    ensures
        *final(available) + count == *old(available),
        (*final(next))@.provenance == (*old(next))@.provenance,
        (*final(next)).addr() == ((*old(next)).addr() as int + count) % (usize::MAX as int + 1),
        *final(total) == (*old(total) as int + count) % (core::ffi::c_ulong::MAX as int + 1),
        count > 0 ==> *final(available) < *old(available),
))]
pub(super) fn advance(
    next: &mut *mut u8,
    total: &mut core::ffi::c_ulong,
    available: &mut core::ffi::c_uint,
    count: usize,
) {
    *next = next.wrapping_add(count);
    *available = available.wrapping_sub(count as core::ffi::c_uint);
    *total = total.wrapping_add(count as core::ffi::c_ulong);
}

#[cfg(test)]
mod tests {
    #[test]
    fn output_settlement_wraps_addresses_and_totals_without_access() {
        let mut storage = [0u8; 16];
        let base = storage.as_mut_ptr();
        for pointer in [core::ptr::null_mut(), base, base.with_addr(usize::MAX - 3)] {
            for available in [0, 1, 7, core::ffi::c_uint::MAX] {
                for count in [0, available as usize / 2, available as usize] {
                    for total in [0, core::ffi::c_ulong::MAX - 3, core::ffi::c_ulong::MAX] {
                        let mut next = pointer;
                        let mut remaining = available;
                        let mut written = total;
                        super::advance(&mut next, &mut written, &mut remaining, count);
                        assert_eq!(remaining as u128 + count as u128, available as u128);
                        assert_eq!(
                            next.addr() as u128,
                            (pointer.addr() as u128 + count as u128) % (usize::MAX as u128 + 1)
                        );
                        assert_eq!(
                            written as u128,
                            (total as u128 + count as u128) % (core::ffi::c_ulong::MAX as u128 + 1)
                        );
                    }
                }
            }
        }
        assert_eq!(storage, [0; 16]);
    }
}
