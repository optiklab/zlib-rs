#![forbid(unsafe_code)]

use core::ffi::c_ulong;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result as nat
        == (current as nat + consumed as nat) % (c_ulong::MAX as nat + 1),
))]
pub(super) fn add(current: c_ulong, consumed: usize) -> c_ulong {
    let result = current.wrapping_add(consumed as c_ulong);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert((consumed as c_ulong) as u128
            == consumed as u128 % ((c_ulong::MAX as u128 + 1) as u128)) by (bit_vector);
        let modulus = c_ulong::MAX as int + 1;
        assert(result as int == (current as int + (consumed as c_ulong) as int) % modulus);
        vstd::arithmetic::div_mod::lemma_mod_adds(current as int, consumed as int, modulus);
        vstd::arithmetic::div_mod::lemma_mod_adds(
            current as int, (consumed as c_ulong) as int, modulus);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_count_addition_matches_wide_modular_arithmetic() {
        let modulus = c_ulong::MAX as u128 + 1;
        for current in [0, 1, c_ulong::MAX / 2, c_ulong::MAX - 1, c_ulong::MAX] {
            for consumed in [0, 1, 2, 255, u32::MAX as usize, usize::MAX] {
                assert_eq!(
                    add(current, consumed) as u128,
                    (current as u128 + consumed as u128) % modulus
                );
            }
        }
    }
}
