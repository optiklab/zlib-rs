#![forbid(unsafe_code)]

#[cfg(not(verus_keep_ghost))]
use super::bitreader::buffer;
#[cfg(verus_keep_ghost)]
use crate::{bit_specs, buffer, wrapper_word_specs as model};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_verify)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LengthOutcome {
    NeedInput,
    InvalidLength,
    Complete,
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires *old(count) <= 64,
        bit_specs::cached_suffix(*old(word), *old(count), bit_specs::input_bits(input@)),
    ensures result.0 <= input.len(), result.0 <= 4,
        result.0 as int == if input.len() < bit_specs::needed_bytes(*old(count), 32) {
            input.len() as int
        } else { bit_specs::needed_bytes(*old(count), 32) as int },
        result.1 == (*old(count) as int + 8 * input.len() as int >= 32),
        result.1 == (*final(count) >= 32),
        *final(count) == *old(count) as int + 8 * result.0 as int,
        *final(count) <= 64,
        !result.1 ==> result.0 == input.len(),
        *old(count) <= 32 && *old(count) % 8 == 0 && result.1 ==> *final(count) == 32,
        bit_specs::filled_word(*old(word), *old(count), *final(word),
            bit_specs::input_bits(input@).take(8 * result.0 as int)),
        bit_specs::buffered_bits(*final(word), *final(count))
            == bit_specs::buffered_bits(*old(word), *old(count))
                + bit_specs::input_bits(input@).take(8 * result.0 as int),
        bit_specs::buffered_bits(*final(word), *final(count))
            + bit_specs::input_bits(input@).skip(8 * result.0 as int)
                == bit_specs::buffered_bits(*old(word), *old(count)) + bit_specs::input_bits(input@),
        bit_specs::cached_suffix(*final(word), *final(count),
            bit_specs::input_bits(input@).skip(8 * result.0 as int)),
        bit_specs::cached_suffix(*old(word), *old(count), Seq::empty()) ==>
            bit_specs::cached_suffix(*final(word), *final(count), Seq::empty()),
        result.1 ==> *final(word) as u32 == bit_specs::low_first_value(
            (bit_specs::buffered_bits(*old(word), *old(count)) + bit_specs::input_bits(input@))
                .take(32)) as u32,
))]
pub(crate) fn refill_word(word: &mut u64, count: &mut u8, input: &[u8]) -> (usize, bool) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost source = bit_specs::buffered_bits(*word, *count) + bit_specs::input_bits(input@);
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        crate::bit_proofs::needed_bytes_bounds(*count, 32);
        assert(*count as int + 8 * bit_specs::needed_bytes(*count, 32) <= 64);
    }
    let (advanced, complete) = buffer::fill_from_slice(word, count, input, 32);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(bit_specs::buffered_bits(*word, *count)
            + bit_specs::input_bits(input@).skip(8 * advanced as int) =~= source);
        if complete {
            crate::bit_proofs::numeric_field(*word, *count, 32, source,
                bit_specs::input_bits(input@).skip(8 * advanced as int));
            assert((*word & (((1u64 << 32u8) - 1) as u64)) == *word as u32 as u64)
                by (bit_vector);
        }
    }
    (advanced, complete)
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == model::decode(q),
))]
pub(super) const fn zswap32(q: u32) -> u32 {
    #[cfg(verus_keep_ghost)]
    proof! {
        reveal(model::decode);
    }
    let first = q as u8 as u32;
    let second = (q >> 8) as u8 as u32;
    let third = (q >> 16) as u8 as u32;
    let fourth = q >> 24;
    let result = (first << 24) | (second << 16) | (third << 8) | fourth;
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(first == q % 256
            && second == (q / 256) % 256
            && third == (q / 65536) % 256
            && fourth == q / 16777216
            && result as u64 == first as u64 * 16777216
                + second as u64 * 65536 + third as u64 * 256 + fourth as u64)
            by (bit_vector)
            requires first == q as u8 as u32,
                second == (q >> 8) as u8 as u32,
                third == (q >> 16) as u8 as u32,
                fourth == q >> 24,
                result == (first << 24) | (second << 16) | (third << 8) | fourth;
    }
    result
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == model::checksum_word(word, flags),
))]
pub(super) const fn checksum_word(word: u64, flags: i32) -> u32 {
    if flags != 0 {
        word as u32
    } else {
        zswap32(word as u32)
    }
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == model::length_matches(word, total),
))]
pub(super) const fn length_matches(word: u64, total: usize) -> bool {
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(word as u32 as u64 == word % 4294967296u64
            && total as u32 as u64 == (total as u64) % 4294967296u64)
            by (bit_vector);
    }
    word as u32 == total as u32
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires 32 <= *old(count) <= 64,
    ensures *final(identifier) == model::decode(*old(word) as u32),
        *final(word) == 0 && *final(count) == 0,
        forall|pending: Seq<bool>|
            #[trigger] bit_specs::cached_suffix(*final(word), *final(count), pending),
        *old(count) == 32 ==> forall|pending: Seq<bool>|
            #[trigger] (bit_specs::buffered_bits(*old(word), *old(count)) + pending).skip(32)
                == bit_specs::buffered_bits(*final(word), *final(count)) + pending,
))]
pub(crate) fn read_identifier(word: &mut u64, count: &mut u8, identifier: &mut u32) {
    #[cfg(verus_keep_ghost)]
    let original_word = *word;
    #[cfg(verus_keep_ghost)]
    let original_count = *count;
    *identifier = zswap32(*word as u32);
    buffer::reset_bits(word, count);
    #[cfg(verus_keep_ghost)]
    proof! {
        reveal(model::decode);
        if original_count == 32 {
            assert forall|pending: Seq<bool>|
                #[trigger] (bit_specs::buffered_bits(original_word, original_count) + pending).skip(32)
                    == bit_specs::buffered_bits(*word, *count) + pending by {
                crate::bit_proofs::cache_payload_frame(original_word, 32, pending);
                assert(Seq::<bool>::empty() + pending =~= pending);
            }
        }
    }
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires *old(count) <= 64,
        bit_specs::cached_suffix(*old(word), *old(count), bit_specs::input_bits(input@)),
    ensures result.0 <= input.len(), result.0 <= 4,
        result.0 as int == if input.len() < bit_specs::needed_bytes(*old(count), 32) {
            input.len() as int
        } else { bit_specs::needed_bytes(*old(count), 32) as int },
        result.1 == (*old(count) as int + 8 * input.len() as int >= 32),
        *final(count) < 32,
        bit_specs::cached_suffix(*final(word), *final(count),
            bit_specs::input_bits(input@).skip(8 * result.0 as int)),
        bit_specs::cached_suffix(*old(word), *old(count), Seq::empty()) ==>
            bit_specs::cached_suffix(*final(word), *final(count), Seq::empty()),
        if result.1 {
            *final(word) == 0 && *final(count) == 0
                && Some(*final(identifier)) == model::identifier(
                    bit_specs::buffered_bits(*old(word), *old(count)) + bit_specs::input_bits(input@))
                && (bit_specs::buffered_bits(*old(word), *old(count)) + bit_specs::input_bits(input@))
                    .skip(*old(count) as int + 8 * result.0 as int)
                        == bit_specs::input_bits(input@).skip(8 * result.0 as int)
                && (*old(count) <= 32 && *old(count) % 8 == 0 ==>
                    *old(count) as int + 8 * result.0 as int == 32)
        } else {
            result.0 == input.len() && *final(identifier) == *old(identifier)
                && *final(count) == *old(count) as int + 8 * result.0 as int
                && bit_specs::filled_word(*old(word), *old(count), *final(word),
                    bit_specs::input_bits(input@).take(8 * result.0 as int))
                && bit_specs::buffered_bits(*final(word), *final(count))
                    == bit_specs::buffered_bits(*old(word), *old(count))
                        + bit_specs::input_bits(input@)
        },
))]
pub(crate) fn read_identifier_from_slice(
    word: &mut u64,
    count: &mut u8,
    input: &[u8],
    identifier: &mut u32,
) -> (usize, bool) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost initial_count = *count;
        let ghost source = bit_specs::buffered_bits(*word, *count) + bit_specs::input_bits(input@);
    }
    let (advanced, complete) = refill_word(word, count, input);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(bit_specs::buffered_bits(*word, *count)
            + bit_specs::input_bits(input@).skip(8 * advanced as int) =~= source);
        assert(source.skip(initial_count as int + 8 * advanced as int)
            =~= bit_specs::input_bits(input@).skip(8 * advanced as int));
    }
    if !complete {
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(bit_specs::input_bits(input@).take(8 * advanced as int)
                =~= bit_specs::input_bits(input@));
        }
        return (advanced, false);
    }
    read_identifier(word, count, identifier);
    (advanced, true)
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires *old(count) <= 64,
        bit_specs::cached_suffix(*old(word), *old(count), bit_specs::input_bits(input@)),
    ensures result.0 <= input.len(), result.0 <= 4,
        result.0 as int == if input.len() < bit_specs::needed_bytes(*old(count), 32) {
            input.len() as int
        } else { bit_specs::needed_bytes(*old(count), 32) as int },
        result.1 == model::length_outcome(
            bit_specs::buffered_bits(*old(word), *old(count)) + bit_specs::input_bits(input@),
            total, validate),
        *final(count) <= 64,
        bit_specs::cached_suffix(*final(word), *final(count),
            bit_specs::input_bits(input@).skip(8 * result.0 as int)),
        bit_specs::cached_suffix(*old(word), *old(count), Seq::empty()) ==>
            bit_specs::cached_suffix(*final(word), *final(count), Seq::empty()),
        match result.1 {
            LengthOutcome::Complete => *final(word) == 0 && *final(count) == 0
                && (bit_specs::buffered_bits(*old(word), *old(count)) + bit_specs::input_bits(input@))
                    .skip(*old(count) as int + 8 * result.0 as int)
                        == bit_specs::input_bits(input@).skip(8 * result.0 as int)
                && (*old(count) <= 32 && *old(count) % 8 == 0 ==>
                    *old(count) as int + 8 * result.0 as int == 32),
            _ => *final(count) == *old(count) as int + 8 * result.0 as int
                && bit_specs::filled_word(*old(word), *old(count), *final(word),
                    bit_specs::input_bits(input@).take(8 * result.0 as int))
                && bit_specs::buffered_bits(*final(word), *final(count))
                    + bit_specs::input_bits(input@).skip(8 * result.0 as int)
                        == bit_specs::buffered_bits(*old(word), *old(count))
                            + bit_specs::input_bits(input@),
        },
        match result.1 {
            LengthOutcome::NeedInput => *final(count) < 32 && result.0 == input.len(),
            LengthOutcome::InvalidLength => *final(count) >= 32 && validate,
            LengthOutcome::Complete => true,
        },
))]
pub(crate) fn read_length(
    word: &mut u64,
    count: &mut u8,
    input: &[u8],
    total: usize,
    validate: bool,
) -> (usize, LengthOutcome) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost initial_count = *count;
        let ghost source = bit_specs::buffered_bits(*word, *count) + bit_specs::input_bits(input@);
    }
    let (advanced, complete) = refill_word(word, count, input);
    if !complete {
        return (advanced, LengthOutcome::NeedInput);
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(*word % 4294967296u64 == *word as u32 as u64) by (bit_vector);
        assert((*word as u32 as u64) % 4294967296u64 == *word as u32 as u64) by (bit_vector);
        assert(source.skip(initial_count as int + 8 * advanced as int)
            =~= bit_specs::input_bits(input@).skip(8 * advanced as int));
    }
    if validate && !length_matches(*word, total) {
        return (advanced, LengthOutcome::InvalidLength);
    }
    buffer::reset_bits(word, count);
    (advanced, LengthOutcome::Complete)
}

#[cfg(test)]
mod tests {
    use super::{checksum_word, length_matches, read_identifier, zswap32};

    #[test]
    fn zlib_word_fields_length_matches_modulo_32_bits_without_upper_cache_interference() {
        for total in [0, 1, 255, 256, 65535, u32::MAX as usize, usize::MAX] {
            let low = (total as u64) % (1u64 << 32);
            for upper in [0, 0x89ab_cdef_0000_0000] {
                assert!(length_matches(low | upper, total));
                assert!(!length_matches((low ^ 1) | upper, total));
                assert!(!length_matches((low ^ 0x0100_0000) | upper, total));
            }
        }
        #[cfg(target_pointer_width = "64")]
        for total in [
            1usize << 32,
            (1usize << 32) + 32,
            (7usize << 32) + 0x1234_5678,
        ] {
            assert!(length_matches(total as u32 as u64, total));
            assert!(!length_matches((total as u32 as u64) ^ 1, total));
        }
    }

    #[test]
    fn zlib_word_fields_preserve_original_conversion_for_each_octet_pair() {
        for pair in 0..=u16::MAX {
            for word in [
                u32::from(pair),
                u32::from(pair) << 16,
                u32::from(pair) | 0xa5a5_0000,
                (u32::from(pair) << 16) | 0x5a5a,
            ] {
                assert_eq!(zswap32(word), u32::from_be(word.to_le()), "word {word:#x}");
            }
        }
    }

    #[test]
    fn zlib_word_fields_select_checksum_order_for_signed_family_flags() {
        for pair in 0..=u16::MAX {
            for value in [
                u32::from(pair),
                u32::from(pair) << 16,
                u32::from(pair) | 0xa5a5_0000,
                (u32::from(pair) << 16) | 0x5a5a,
            ] {
                for upper in [0, 0x89ab_cdef_0000_0000] {
                    for flags in [0, 8, 0x1f08, i32::MIN + 8, -1, i32::MIN] {
                        let expected = if flags != 0 {
                            value
                        } else {
                            u32::from_be(value.to_le())
                        };
                        assert_eq!(checksum_word(u64::from(value) | upper, flags), expected);
                    }
                }
            }
        }
    }

    #[test]
    fn zlib_word_fields_read_identifier_then_reset_for_each_octet_pair() {
        for pair in 0..=u16::MAX {
            for value in [
                u32::from(pair),
                u32::from(pair) << 16,
                u32::from(pair) | 0xa5a5_0000,
                (u32::from(pair) << 16) | 0x5a5a,
            ] {
                for upper in [0, 0x89ab_cdef_0000_0000] {
                    for initial_count in [32, 33, 64] {
                        let mut word = u64::from(value) | upper;
                        let mut count = initial_count;
                        let mut identifier = 0xfefe_fefe;
                        read_identifier(&mut word, &mut count, &mut identifier);
                        assert_eq!(identifier, u32::from_be(value.to_le()));
                        assert_eq!((word, count), (0, 0));
                    }
                }
            }
        }
    }
}
