#![forbid(unsafe_code)]

#[cfg(not(verus_keep_ghost))]
use super::bitreader::buffer;
#[cfg(verus_keep_ghost)]
use crate::{bit_specs, buffer, zlib_header_specs as model};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires 16 <= *old(count) <= 64,
    ensures result == model::decode(*old(word), *old(window), allowed),
        *final(window) == model::window(*old(word), *old(window), allowed),
        *final(count) == *old(count) as int - model::consumed(*old(word), allowed),
        *final(word) == *old(word) >> (model::consumed(*old(word), allowed) as u8),
        *old(count) <= 32 ==> *final(count) <= 32,
        bit_specs::buffered_bits(*final(word), *final(count))
            == bit_specs::buffered_bits(*old(word), *old(count))
                .skip(model::consumed(*old(word), allowed) as int),
        forall|pending: Seq<bool>|
            bit_specs::cached_suffix(*old(word), *old(count), pending) ==>
                #[trigger] bit_specs::cached_suffix(*final(word), *final(count), pending),
        match result {
            Ok((length, _)) => 8 <= length <= 15 && length <= *final(window),
            Err(_) => true,
        },
))]
pub(crate) fn parse(
    word: &mut u64,
    count: &mut u8,
    window: &mut u8,
    allowed: bool,
) -> Result<(u8, bool), &'static str> {
    let hold = *word;
    let first = buffer::peek_bits(hold, 8);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(first == hold % 256
            && hold >> 0u8 == hold
            && hold >> 8 == hold / 256
            && first << 8 == first * 256
            && hold >> 8 <= u64::MAX / 256)
            by (bit_vector)
            requires first == hold & (((1u64 << 8usize) - 1) as u64);
    }
    let check = (first << 8) + (hold >> 8);
    if !allowed || check % 31 != 0 {
        return Err("incorrect header check\0");
    }
    let method = buffer::peek_bits(hold, 4);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(method == hold % 16) by (bit_vector)
            requires method == hold & (((1u64 << 4usize) - 1) as u64);
    }
    if method != 8 {
        return Err("unknown compression method\0");
    }
    buffer::consume_bits(word, count, 4);
    let width = buffer::peek_bits(*word, 4);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(width == (hold / 16) % 16 && width <= 15) by (bit_vector)
            requires *word == hold >> 4,
                width == *word & (((1u64 << 4usize) - 1) as u64);
    }
    let length = width as u8 + 8;
    if *window == 0 {
        *window = length;
    }
    if length > 15 || length > *window {
        return Err("invalid window size\0");
    }
    let dictionary = *word & 0x200 != 0;
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(dictionary == ((hold / 8192) % 2 == 1)) by (bit_vector)
            requires *word == hold >> 4, dictionary == (*word & 0x200 != 0);
    }
    Ok((length, dictionary))
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires 16 <= *old(count) <= 64,
    ensures *final(window) == model::window(*old(word), *old(window), configuration.0),
        *old(count) <= 32 ==> *final(count) <= 32,
        match model::decode(*old(word), *old(window), configuration.0) {
            Ok((length, dictionary)) => result == Ok(dictionary)
                && *final(word) == 0 && *final(count) == 0
                && *final(limit) == (1usize << length)
                && *final(flags) == 0 && *final(checksum) == configuration.1
                && (*old(count) == 16 ==> forall|pending: Seq<bool>|
                    #[trigger] (bit_specs::buffered_bits(*old(word), *old(count)) + pending).skip(16)
                        == bit_specs::buffered_bits(*final(word), *final(count)) + pending),
            Err(message) => result == Err(message)
                && *final(word) == *old(word)
                    >> (model::consumed(*old(word), configuration.0) as u8)
                && *final(count) == *old(count) as int
                    - model::consumed(*old(word), configuration.0)
                && *final(limit) == *old(limit) && *final(flags) == *old(flags)
                && *final(checksum) == *old(checksum),
        },
))]
pub(crate) fn start(
    word: &mut u64,
    count: &mut u8,
    window: &mut u8,
    limit: &mut usize,
    flags: &mut i32,
    checksum: &mut u32,
    configuration: (bool, u32),
) -> Result<bool, &'static str> {
    #[cfg(verus_keep_ghost)]
    let original_word = *word;
    #[cfg(verus_keep_ghost)]
    let original_count = *count;
    let (length, dictionary) = parse(word, count, window, configuration.0)?;
    *limit = 1usize << length;
    *flags = 0;
    *checksum = configuration.1;
    buffer::reset_bits(word, count);
    #[cfg(verus_keep_ghost)]
    proof! {
        if original_count == 16 {
            assert forall|pending: Seq<bool>|
                #[trigger] (bit_specs::buffered_bits(original_word, original_count) + pending).skip(16)
                    == bit_specs::buffered_bits(*word, *count) + pending by {
                crate::zlib_header_proofs::header_payload_frame(original_word, pending);
                assert(Seq::<bool>::empty() + pending =~= pending);
            }
        }
    }
    Ok(dictionary)
}

#[cfg(test)]
mod tests {
    use super::{parse, start};

    fn expected(
        cmf: u8,
        flags: u8,
        configured: u8,
        check: bool,
    ) -> (Result<(u8, bool), &'static str>, u8, u8) {
        if !check {
            return (Err("incorrect header check\0"), configured, 0);
        }
        if cmf & 15 != crate::c_api::Z_DEFLATED as u8 {
            return (Err("unknown compression method\0"), configured, 0);
        }
        let length = (cmf >> 4) + 8;
        let window = if configured == 0 { length } else { configured };
        let outcome = if i32::from(length) > crate::MAX_WBITS || length > window {
            Err("invalid window size\0")
        } else {
            Ok((length, flags & 32 != 0))
        };
        (outcome, window, 4)
    }

    #[test]
    fn zlib_header_classifies_every_two_octet_header_and_preserves_partial_frames() {
        for header in 0..=u16::MAX {
            let [cmf, flags] = header.to_le_bytes();
            for configured in [0, 8, 9, 15, 16, u8::MAX] {
                for allowed in [false, true] {
                    let check = allowed && u16::from_be_bytes([cmf, flags]) % 31 == 0;
                    let (outcome, new_window, dropped) = expected(cmf, flags, configured, check);
                    for initial_count in [16, 31, 64] {
                        let mut word = u64::from(header);
                        let mut count = initial_count;
                        let mut window = configured;
                        assert_eq!(parse(&mut word, &mut count, &mut window, allowed), outcome);
                        assert_eq!(
                            (word, count, window),
                            (
                                u64::from(header) >> dropped,
                                initial_count - dropped,
                                new_window
                            )
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn zlib_header_state_preserves_error_metadata_and_resets_only_after_success() {
        for header in 0..=u16::MAX {
            let [cmf, flg] = header.to_le_bytes();
            for configured in [0, 8, 15, u8::MAX] {
                for allowed in [false, true] {
                    let check = allowed && u16::from_be_bytes([cmf, flg]) % 31 == 0;
                    let (outcome, new_window, dropped) = expected(cmf, flg, configured, check);
                    for initial_count in [16, 31, 64] {
                        for initial_checksum in [1, 0xdead_beef] {
                            let mut word = u64::from(header);
                            let mut count = initial_count;
                            let mut window = configured;
                            let mut limit = usize::MAX;
                            let mut flags = -19;
                            let mut checksum = 0x1234_5678;
                            let result = start(
                                &mut word,
                                &mut count,
                                &mut window,
                                &mut limit,
                                &mut flags,
                                &mut checksum,
                                (allowed, initial_checksum),
                            );
                            assert_eq!(window, new_window);
                            match outcome {
                                Ok((length, dictionary)) => {
                                    assert_eq!(result, Ok(dictionary));
                                    assert_eq!((word, count), (0, 0));
                                    assert_eq!(
                                        (limit, flags, checksum),
                                        (1usize << length, 0, initial_checksum)
                                    );
                                }
                                Err(message) => {
                                    assert_eq!(result, Err(message));
                                    assert_eq!(
                                        (word, count),
                                        (u64::from(header) >> dropped, initial_count - dropped)
                                    );
                                    assert_eq!(
                                        (limit, flags, checksum),
                                        (usize::MAX, -19, 0x1234_5678)
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn zlib_header_preserves_legacy_full_cached_word_checks() {
        for hold in [
            0,
            0x9c78,
            0x9c78 | (31u64 << 16),
            0x9c78 | (31u64 << 48),
            0x0123_4567_89ab_cdef,
            u64::MAX,
        ] {
            for configured in [0, 8, 15, u8::MAX] {
                for allowed in [false, true] {
                    let check = allowed && (((hold & 255) << 8) + (hold >> 8)) % 31 == 0;
                    let (outcome, new_window, dropped) =
                        expected(hold as u8, (hold >> 8) as u8, configured, check);
                    for initial_count in [16, 17, 31, 32, 63, 64] {
                        let mut word = hold;
                        let mut count = initial_count;
                        let mut window = configured;
                        assert_eq!(parse(&mut word, &mut count, &mut window, allowed), outcome);
                        assert_eq!(
                            (word, count, window),
                            (hold >> dropped, initial_count - dropped, new_window)
                        );
                    }
                }
            }
        }
    }
}
