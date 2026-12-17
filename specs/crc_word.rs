use vstd::prelude::*;

verus! {

// Little-endian integer representation for the scalar CRC word adapter.
// CRC meaning remains the RFC 1952 byte recurrence in crc32.rs.
// gzip RFC 1952 section 8 (non-normative): CRC word-adapter helper extracting low-order bytes, not a trailer encoding rule.
pub open spec fn little_endian(value: u64, width: nat) -> Seq<u8>
    recommends width <= 8,
{
    Seq::new(width, |index: int| (value >> ((8 * index) as u32)) as u8)
}

// gzip RFC 1952 section 8 (non-normative): CRC optimization helper shifting the seed to a byte position.
pub open spec fn residual_seed(seed: u32, index: int) -> u32 {
    if 0 <= index < 4 { seed >> ((8 * index) as u32) } else { 0 }
}

// gzip RFC 1952 section 8 (non-normative): CRC optimization helper XORing seed bytes into the input prefix.
pub open spec fn inject_seed(bytes: Seq<u8>, seed: u32) -> Seq<u8> {
    Seq::new(bytes.len(), |index: int| bytes[index] ^ residual_seed(seed, index) as u8)
}

}
