use crate::{crc_braid_proofs, crc_braid_specs as braid, crc_specs as crc, crc_word_specs as word};
use vstd::prelude::*;

verus! {

pub proof fn word_step(value: usize)
    ensures (value & 0xff) as u32 == (value as u64 as u8) as u32,
        (value >> 8) as u64 == (value as u64) >> 8,
{
    assert((value & 0xff) as u32 == (value as u64 as u8) as u32
        && (value >> 8) as u64 == (value as u64) >> 8) by (bit_vector);
}

pub proof fn residual_initial(value: u64)
    ensures braid::residual(value, 0) == value,
{
    assert(value >> 0 == value) by (bit_vector);
}

pub proof fn residual_step(value: u64, index: nat)
    requires index < 8,
    ensures braid::residual(value, index) >> 8 == braid::residual(value, index + 1),
{
    if index == 7 {
        assert((value >> 56) >> 8 == 0) by (bit_vector);
    } else {
        let shift = (8 * index) as u32;
        assert(shift < 56);
        assert((8 * (index + 1)) as u32 == (shift + 8) as u32);
        assert((value >> shift) >> 8 == value >> ((shift + 8) as u32))
            by (bit_vector) requires shift < 56;
    }
}

pub proof fn residual_byte(value: u64, width: nat, index: nat)
    requires index < width <= 8,
    ensures braid::residual(value, index) as u8 == word::little_endian(value, width)[index as int],
{}

pub proof fn lane_step(
    original: usize, before_crc: u32, before_word: usize,
    after_crc: u32, after_word: usize, width: nat, stride: nat, row: nat,
)
    requires row < width <= 8, width <= stride,
        before_word as u64 == braid::residual(original as u64, row),
        before_crc == crc::shift_bits(
            crc::raw_update(0, word::little_endian(original as u64, width).take(row as int)),
            (8 * (stride - row)) as nat),
        after_crc == before_crc ^ crc::shift_bits((before_word & 0xff) as u32,
            (8 * (stride - row)) as nat),
        after_word == before_word >> 8,
    ensures after_word as u64 == braid::residual(original as u64, row + 1),
        after_crc == crc::shift_bits(
            crc::raw_update(0, word::little_endian(original as u64, width).take(row as int + 1)),
            (8 * (stride - row - 1)) as nat),
{
    word_step(before_word);
    residual_byte(original as u64, width, row);
    residual_step(original as u64, row);
    crc_braid_proofs::weighted_prefix_step(
        word::little_endian(original as u64, width), row as int, stride);
}

}
