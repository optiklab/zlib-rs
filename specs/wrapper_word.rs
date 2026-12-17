use vstd::prelude::*;

verus! {

// gzip RFC 1952 sections 2.1 and 2.3.1: Model ISIZE reading with implementation suspension and an optional validation policy.
pub(crate) open spec fn length_outcome(
    source: Seq<bool>, total: usize, validate: bool,
) -> crate::wrapper_word::LengthOutcome {
    if source.len() < 32 { crate::wrapper_word::LengthOutcome::NeedInput }
    else if validate && !length_matches(
        crate::bit_specs::low_first_value(source.take(32)) as u32 as u64, total) {
        crate::wrapper_word::LengthOutcome::InvalidLength
    } else { crate::wrapper_word::LengthOutcome::Complete }
}

// zlib RFC 1950 sections 2.1 and 2.2: Decode a big-endian DICTID when all 32 input bits are available.
pub open spec fn identifier(source: Seq<bool>) -> Option<u32> {
    if source.len() < 32 { None }
    else { Some(decode(crate::bit_specs::low_first_value(source.take(32)) as u32)) }
}

// gzip RFC 1952 section 2.3.1: Compare ISIZE with the uncompressed byte count modulo two to the power 32.
pub open spec fn length_matches(word: u64, total: usize) -> bool {
    word as nat % 4294967296 == total as nat % 4294967296
}

// zlib RFC 1950 sections 2.1 and 2.2, gzip RFC 1952 sections 2.1 and 2.3.1: Select checksum byte order using implementation flags.
pub open spec fn checksum_word(word: u64, flags: i32) -> u32 {
    if flags == 0 { decode(word as u32) } else { word as u32 }
}

// zlib RFC 1950 sections 2.1 and 2.2: Reverse a low-first buffered word's bytes to decode big-endian DICTID or ADLER32.
#[verifier::opaque]
pub open spec fn decode(value: u32) -> u32 {
    let first = value as nat % 256;
    let second = (value as nat / 256) % 256;
    let third = (value as nat / 65536) % 256;
    let fourth = value as nat / 16777216;
    (first * 16777216 + second * 65536 + third * 256 + fourth) as u32
}

}
