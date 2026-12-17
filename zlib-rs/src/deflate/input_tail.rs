#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result@.provenance == next@.provenance,
        result.addr() == (next.addr() as int - count) % (usize::MAX as int + 1),
))]
pub(super) fn start(next: *mut u8, count: usize) -> *mut u8 {
    let backwards = 0usize.wrapping_sub(count);
    #[cfg(verus_keep_ghost)]
    proof! {
        if count > 0 {
            vstd::arithmetic::div_mod::lemma_mod_add_multiples_vanish(
                next.addr() as int - count, usize::MAX as int + 1);
        }
    }
    next.wrapping_add(backwards)
}

#[cfg(test)]
mod tests {
    #[test]
    fn tail_start_preserves_wrapping_subtraction_without_access() {
        let mut storage = [0u8; 16];
        let base = storage.as_mut_ptr();
        for pointer in [core::ptr::null_mut(), base, base.with_addr(3)] {
            for count in [0, 1, 7, usize::MAX] {
                let result = super::start(pointer, count);
                let modulus = usize::MAX as u128 + 1;
                assert_eq!(
                    result.addr() as u128,
                    (pointer.addr() as u128 + modulus - count as u128) % modulus
                );
                assert_eq!(result, pointer.wrapping_sub(count));
            }
        }
        assert_eq!(storage, [0; 16]);
    }
}
