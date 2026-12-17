#![forbid(unsafe_code)]

#[cfg(verus_keep_ghost)]
use crate::gzip_header_specs as model;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == (*byte == 0),
))]
fn is_zero(byte: &u8) -> bool {
    *byte == 0
}

#[inline]
#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures model::terminated_prefix(input@, result@),
))]
pub(crate) fn string_prefix(input: &[u8]) -> &[u8] {
    let terminator = input.iter().position(is_zero);
    let result = match terminator {
        Some(index) => &input[..=index],
        None => input,
    };
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(result@ =~= input@.take(result.len() as int));
    }
    result
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == model::magic(word),
))]
pub(crate) fn is_magic(word: u64) -> bool {
    word == 0x8b1f
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result.0 == word as i32,
        result.1 == model::decode(word),
))]
pub(crate) fn parse(word: u64) -> (i32, Result<(), &'static str>) {
    let flags = word as i32;
    #[cfg(verus_keep_ghost)]
    proof! {
        assert((flags & 0xff) >= 0
            && (flags & 0xff) as u64 == word % 256
            && (flags & 0xe000 != 0) == ((word / 8192) % 8 != 0))
            by (bit_vector) requires flags == word as i32;
    }
    if flags & 0xff != 8 {
        return (flags, Err("unknown compression method\0"));
    }
    if flags & 0xe000 != 0 {
        return (flags, Err("unknown header flags set\0"));
    }
    (flags, Ok(()))
}

#[cfg(test)]
mod tests {
    use super::{is_magic, parse};

    #[test]
    fn gzip_header_covers_every_octet_pair_and_preserves_full_raw_flags() {
        for raw in 0..=u16::MAX {
            let [method, flags] = raw.to_le_bytes();
            let expected = if method != crate::c_api::Z_DEFLATED as u8 {
                Err("unknown compression method\0")
            } else if flags >> 5 != 0 {
                Err("unknown header flags set\0")
            } else {
                Ok(())
            };
            for upper in [
                0,
                1u64 << 16,
                1u64 << 31,
                1u64 << 32,
                1u64 << 63,
                !u64::from(u16::MAX),
            ] {
                let word = upper | u64::from(raw);
                assert_eq!(parse(word), (word as i32, expected), "word {word:#x}");
                assert_eq!(
                    is_magic(word),
                    upper == 0 && [method, flags] == [31, 139],
                    "word {word:#x}"
                );
            }
        }
    }
}
