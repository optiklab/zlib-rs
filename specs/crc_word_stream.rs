use crate::{crc_specs as crc, crc_word_specs as word};
use vstd::prelude::*;

verus! {

// gzip RFC 1952 section 8 (non-normative): CRC adapter helper expanding a native word in the chosen host byte order.
pub open spec fn native_bytes(value: usize, width: nat, little: bool) -> Seq<u8>
    recommends width <= 8,
{
    let bytes = word::little_endian(value as u64, width);
    if little { bytes } else { bytes.reverse() }
}

// gzip RFC 1952 section 8 (non-normative): CRC adapter helper concatenating bytes from native words.
pub open spec fn words_bytes(words: Seq<usize>, width: nat, little: bool) -> Seq<u8>
    recommends width <= 8,
    decreases words.len(),
{
    if words.len() == 0 { Seq::empty() }
    else {
        words_bytes(words.drop_last(), width, little)
            + native_bytes(words.last(), width, little)
    }
}

// gzip RFC 1952 section 8 (non-normative): CRC optimization helper reading a lane seed, with zero outside the sequence.
pub open spec fn lane_at(lanes: Seq<u32>, index: int) -> u32 {
    if 0 <= index < lanes.len() { lanes[index] } else { 0 }
}

// Each lane seed is shifted through its own word and all following words.
// gzip RFC 1952 section 8 (non-normative): CRC optimization helper combining shifted lane seeds by XOR.
pub open spec fn lane_terms(lanes: Seq<u32>, count: nat, width: nat, index: nat) -> u32
    decreases count - index,
{
    if index >= count || index >= lanes.len() { 0 }
    else {
        crc::shift_bits(lanes[index as int], 8 * width * ((count - index) as nat))
            ^ lane_terms(lanes, count, width, index + 1)
    }
}

}
