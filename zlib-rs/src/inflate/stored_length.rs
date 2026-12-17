#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == crate::stored_length_specs::decode(word),
        result == Some((word as usize) & 0xFFFF)
            <==> (word as u16 == !((word >> 16) as u16)),
        result.is_some() ==> result.unwrap() <= 65535,
))]
pub(super) fn decode(word: u32) -> Option<usize> {
    #[cfg(verus_keep_ghost)]
    proof! {
        assert((word as u16) as int == word as int % 65536
            && ((word >> 16) as u16) as int == word as int / 65536
            && (word as usize & 0xFFFF) as int == word as int % 65536
            && (word as u16 == !((word >> 16) as u16)
                <==> (word as u16) as int + ((word >> 16) as u16) as int == 65535))
            by (bit_vector);
    }

    if word as u16 != !((word >> 16) as u16) {
        None
    } else {
        Some(word as usize & 0xFFFF)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn stored_length_accepts_every_length_and_rejects_each_single_bit_error() {
        for length in 0..=u16::MAX {
            let word = length as u32 | ((!length) as u32) << 16;
            assert_eq!(super::decode(word), Some(length as usize));
            for bit in 0..32 {
                assert_eq!(super::decode(word ^ (1 << bit)), None);
            }
        }
    }
}
