use vstd::prelude::*;

verus! {

pub(crate) open spec fn length_outcome(
    source: Seq<bool>, total: usize, validate: bool,
) -> crate::wrapper_word::LengthOutcome {
    if source.len() < 32 { crate::wrapper_word::LengthOutcome::NeedInput }
    else if validate && !length_matches(
        crate::bit_specs::low_first_value(source.take(32)) as u32 as u64, total) {
        crate::wrapper_word::LengthOutcome::InvalidLength
    } else { crate::wrapper_word::LengthOutcome::Complete }
}

pub open spec fn identifier(source: Seq<bool>) -> Option<u32> {
    if source.len() < 32 { None }
    else { Some(decode(crate::bit_specs::low_first_value(source.take(32)) as u32)) }
}

pub open spec fn length_matches(word: u64, total: usize) -> bool {
    word as nat % 4294967296 == total as nat % 4294967296
}

pub open spec fn checksum_word(word: u64, flags: i32) -> u32 {
    if flags == 0 { decode(word as u32) } else { word as u32 }
}

#[verifier::opaque]
pub open spec fn decode(value: u32) -> u32 {
    let first = value as nat % 256;
    let second = (value as nat / 256) % 256;
    let third = (value as nat / 65536) % 256;
    let fourth = value as nat / 16777216;
    (first * 16777216 + second * 65536 + third * 256 + fourth) as u32
}

}
