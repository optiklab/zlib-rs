#![forbid(unsafe_code)]

#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg(verus_keep_ghost)]
verus! {
// RFC mapping: gzip (RFC 1952), section 2.3.1 (ISIZE modulo 2^32).
// Internal native-width output accounting. A separate projection proof connects this wrapping
// counter to the 32-bit trailer field.
pub open spec fn accounts(total: nat, current: usize, counted: nat) -> bool {
    current as nat == (total + counted) % (usize::MAX as nat + 1)
}
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result as nat == (current as nat + written as nat) % (usize::MAX as nat + 1),
))]
pub(super) fn add(current: usize, written: usize) -> usize {
    let result = current.wrapping_add(written);
    #[cfg(verus_keep_ghost)]
    proof! {
        let sum = current as int + written as int;
        let modulus = usize::MAX as int + 1;
        if sum >= modulus {
            assert(result as int == sum - modulus);
            vstd::arithmetic::div_mod::lemma_mod_add_multiples_vanish(sum - modulus, modulus);
        } else {
            assert(result as int == sum);
        }
        vstd::arithmetic::div_mod::lemma_small_mod(result as nat, modulus as nat);
    }
    result
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires filled <= capacity,
        capacity - filled <= available <= capacity,
    ensures result.1 == filled - (capacity - available),
        result.1 <= filled,
        result.0 as nat == (current as nat + result.1 as nat) % (usize::MAX as nat + 1),
        available == capacity - filled ==> result.0 == current && result.1 == 0,
        forall|total: nat|
            #[trigger] accounts(total, current, (capacity - available) as nat) ==>
                accounts(total, result.0, filled as nat),
))]
pub(super) fn finish(
    current: usize,
    available: usize,
    capacity: usize,
    filled: usize,
) -> (usize, usize) {
    let remaining = capacity - filled;
    let written = available - remaining;
    let next = add(current, written);
    #[cfg(verus_keep_ghost)]
    proof! {
        vstd::arithmetic::div_mod::lemma_small_mod(current as nat, usize::MAX as nat + 1);
        assert forall|total: nat|
            #[trigger] accounts(total, current, (capacity - available) as nat) implies
                accounts(total, next, filled as nat) by {
            crate::output_count_proofs::append(
                (total + (capacity - available) as nat) as nat, current, written, next);
        }
    }
    (next, written)
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires filled <= capacity,
    ensures result.0 as nat == (current as nat + filled as nat) % (usize::MAX as nat + 1),
        result.1 == capacity - filled,
        forall|total: nat|
            #[trigger] accounts(total, current, 0) ==>
                accounts(total, result.0, filled as nat),
))]
pub(super) fn checkpoint(current: usize, capacity: usize, filled: usize) -> (usize, usize) {
    let (next, _) = finish(current, capacity, capacity, filled);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|total: nat|
            #[trigger] accounts(total, current, 0) implies
                accounts(total, next, filled as nat) by {
            crate::output_count_proofs::append(total, current, filled, next);
        }
    }
    (next, capacity - filled)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_settlement_counts_only_the_unaccounted_prefix() {
        for capacity in 0..=8 {
            for filled in 0..=capacity {
                for current in [0, usize::MAX - 1, usize::MAX] {
                    let (at_trailer, available) = checkpoint(current, capacity, filled);
                    assert_eq!(available, capacity - filled);
                    assert_eq!(
                        finish(at_trailer, available, capacity, filled),
                        (at_trailer, 0)
                    );
                    for counted in 0..=filled {
                        let (next, written) = finish(
                            current.wrapping_add(counted),
                            capacity - counted,
                            capacity,
                            filled,
                        );
                        assert_eq!(written, filled - counted);
                        assert_eq!(next, current.wrapping_add(filled));
                        assert_eq!(next, at_trailer);
                    }
                }
            }
        }
    }

    #[test]
    fn output_count_wraps_at_native_width_without_losing_low_length_bits() {
        for current in [0, 1, u32::MAX as usize, usize::MAX - 1, usize::MAX] {
            for written in [0, 1, 2, 65535, u32::MAX as usize, usize::MAX] {
                let expected = current as u128 + written as u128;
                let result = add(current, written);
                assert_eq!(result as u128, expected % (usize::MAX as u128 + 1));
                assert_eq!(result as u32 as u128, expected % (1u128 << 32));
            }
        }
    }
}
