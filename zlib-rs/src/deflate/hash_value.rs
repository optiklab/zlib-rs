#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(crate) const HASH_SIZE: usize = 65536;

#[inline]
#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result < 65536,
        result as nat == ((value as nat * 2654435761) % 4294967296) / 65536,
))]
pub(super) fn standard_mix(value: u32) -> u32 {
    let mixed = value.wrapping_mul(2654435761);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(mixed >> 16u32 == mixed / 65536u32) by (bit_vector);
        assert(mixed >> 16u32 < 65536u32) by (bit_vector);
    }
    mixed >> 16
}

#[inline]
#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result < HASH_SIZE,
        result as nat == ((value as nat * 2654435761) % 4294967296) / 65536,
))]
pub(super) fn standard_index(value: u32) -> u32 {
    let mixed = standard_mix(value);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(mixed & 65535u32 == mixed) by (bit_vector) requires mixed < 65536u32;
    }
    mixed & (HASH_SIZE - 1) as u32
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == (history << 5u32) ^ value,
))]
pub(super) fn rolling_mix(history: u32, value: u32) -> u32 {
    (history << 5) ^ value
}

#[inline]
#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result < 32768,
        result == ((history << 5u32) ^ value) & 32767u32,
))]
pub(super) fn rolling_index(history: u32, value: u32) -> u32 {
    let mixed = rolling_mix(history, value);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(1u32 << 15u32 == 32768u32) by (bit_vector);
        assert(mixed & 32767u32 < 32768u32) by (bit_vector);
    }
    mixed & ((1 << 15) - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_indexes_match_wide_arithmetic_at_boundaries() {
        for value in [0u32, 1, 255, 256, 32767, 65535, 65536, u32::MAX] {
            let expected = ((u64::from(value) * 2654435761) % (1u64 << 32)) / 65536;
            assert_eq!(u64::from(standard_index(value)), expected);
            for history in [0u32, 1, 32767, 65535, 1 << 27, u32::MAX] {
                let expected = ((u64::from(history) * 32) ^ u64::from(value)) % 32768;
                assert_eq!(u64::from(rolling_index(history, value)), expected);
            }
        }
    }
}
