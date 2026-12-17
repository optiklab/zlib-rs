use crate::{crc_proofs, crc_specs as model, crc_word_specs as word};
use vstd::prelude::*;

verus! {

pub proof fn byte_seed_transport(crc: u32, seed: u32, byte: u8)
    ensures model::byte_step(crc ^ seed, byte)
        == model::byte_step(crc, byte ^ seed as u8) ^ (seed >> 8),
{
    let high = seed & 0xffff_ff00u32;
    let mixed = byte ^ seed as u8;
    assert((crc ^ seed) ^ byte as u32 == (crc ^ mixed as u32) ^ high)
        by (bit_vector)
        requires high == seed & 0xffff_ff00u32, mixed == byte ^ seed as u8;
    assert(high & (((1u32 << 8) - 1) as u32) == 0 && high >> 8 == seed >> 8)
        by (bit_vector)
        requires high == seed & 0xffff_ff00u32;
    crc_proofs::shift_linear(crc ^ mixed as u32, high, 8);
    crc_proofs::shift_without_reduction(high, 8);
}

pub proof fn residual_step(seed: u32, index: int)
    requires index >= 0,
    ensures word::residual_seed(seed, index) >> 8
        == word::residual_seed(seed, index + 1),
{
    if index < 3 {
        let i = index as u32;
        assert((seed >> ((8 * i) as u32)) >> 8
            == seed >> ((8 * (i + 1)) as u32)) by (bit_vector)
            requires i < 3;
    } else if index == 3 {
        assert((seed >> 24) >> 8 == 0) by (bit_vector);
    } else {
        assert(0u32 >> 8 == 0) by (bit_vector);
    }
}

pub proof fn seed_prefix(bytes: Seq<u8>, seed: u32, index: int)
    requires 0 <= index <= bytes.len(),
    ensures model::raw_update(seed, bytes.take(index))
        == model::raw_update(0, word::inject_seed(bytes, seed).take(index))
            ^ word::residual_seed(seed, index),
    decreases index,
{
    if index == 0 {
        assert(bytes.take(0) == Seq::<u8>::empty());
        assert(word::inject_seed(bytes, seed).take(0) == Seq::<u8>::empty());
        assert(seed >> 0 == seed) by (bit_vector);
        crc_proofs::bit_identities(seed);
    } else {
        seed_prefix(bytes, seed, index - 1);
        residual_step(seed, index - 1);
        crc_proofs::raw_prefix_step(seed, bytes, index - 1);
        crc_proofs::raw_prefix_step(0, word::inject_seed(bytes, seed), index - 1);
        byte_seed_transport(
            model::raw_update(0, word::inject_seed(bytes, seed).take(index - 1)),
            word::residual_seed(seed, index - 1), bytes[index - 1]);
    }
}

pub proof fn seed_injection(bytes: Seq<u8>, seed: u32)
    requires bytes.len() >= 4,
    ensures model::raw_update(0, word::inject_seed(bytes, seed))
        == model::raw_update(seed, bytes),
{
    seed_prefix(bytes, seed, bytes.len() as int);
    assert(bytes.take(bytes.len() as int) == bytes);
    assert(word::inject_seed(bytes, seed).take(bytes.len() as int)
        == word::inject_seed(bytes, seed));
    crc_proofs::bit_identities(model::raw_update(0, word::inject_seed(bytes, seed)));
}

pub proof fn word_xor_bytes(value: u64, seed: u32, width: nat)
    requires 4 <= width <= 8,
    ensures word::little_endian(value ^ seed as u64, width)
        == word::inject_seed(word::little_endian(value, width), seed),
{
    assert forall|index: int| 0 <= index < width implies
        #[trigger] word::little_endian(value ^ seed as u64, width)[index]
            == word::inject_seed(word::little_endian(value, width), seed)[index] by {
        let i = index as u32;
        if i < 4 {
            assert(((value ^ seed as u64) >> ((8 * i) as u32)) as u8
                == ((value >> ((8 * i) as u32)) as u8)
                    ^ ((seed >> ((8 * i) as u32)) as u8))
                by (bit_vector) requires i < 4;
        } else {
            assert(((value ^ seed as u64) >> ((8 * i) as u32)) as u8
                == (value >> ((8 * i) as u32)) as u8)
                by (bit_vector) requires 4 <= i < 8;
            assert((value >> ((8 * i) as u32)) as u8 ^ 0u8
                == (value >> ((8 * i) as u32)) as u8) by (bit_vector);
        }
    }
    assert(word::little_endian(value ^ seed as u64, width)
        =~= word::inject_seed(word::little_endian(value, width), seed));
}

pub proof fn word_seed_injection(value: u64, seed: u32, width: nat)
    requires 4 <= width <= 8,
    ensures model::raw_update(0, word::little_endian(value ^ seed as u64, width))
        == model::raw_update(seed, word::little_endian(value, width)),
{
    word_xor_bytes(value, seed, width);
    seed_injection(word::little_endian(value, width), seed);
}

}
