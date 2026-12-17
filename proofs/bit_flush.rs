use crate::{bit_specs, crc_word_specs};
use vstd::prelude::*;

verus! {

pub proof fn zero_clean()
    ensures bit_specs::cached_suffix(0, 0, Seq::<bool>::empty()),
        bit_specs::buffered_bits(0, 0) == Seq::<bool>::empty(),
{
    reveal(bit_specs::cached_suffix);
    assert forall|index: nat| index < 64 implies
        !(#[trigger] bit_specs::word_bit(0, index)) by {
        let position = index as u64;
        assert((0u64 >> position) & 1 == 0) by (bit_vector);
    }
    assert(bit_specs::buffered_bits(0, 0) =~= Seq::<bool>::empty());
}

pub proof fn octet_bit(word: u64, index: u64)
    requires index < 64,
    ensures ((((word >> (((index / 8) * 8) as u32)) as u8 as u64) >> (index % 8)) & 1)
        == (word >> index) & 1,
{
    assert(((((word >> (((index / 8) * 8) as u32)) as u8 as u64) >> (index % 8)) & 1)
        == (word >> index) & 1) by (bit_vector) requires index < 64;
}

pub proof fn word_bits(word: u64)
    ensures bit_specs::input_bits(crc_word_specs::little_endian(word, 8))
        == bit_specs::buffered_bits(word, 64),
{
    let actual = bit_specs::input_bits(crc_word_specs::little_endian(word, 8));
    let expected = bit_specs::buffered_bits(word, 64);
    assert forall|index: int| 0 <= index < 64 implies
        #[trigger] actual[index] == expected[index] by {
        octet_bit(word, index as u64);
    }
    assert(actual =~= expected);
}

pub proof fn flush_prefix(word: u64, count: u8)
    requires count <= 64,
    ensures bit_specs::input_bits(
            crc_word_specs::little_endian(word, 8).take(count as int / 8))
        == bit_specs::buffered_bits(word, count).take(8 * (count as int / 8)),
{
    word_bits(word);
    let bytes = crc_word_specs::little_endian(word, 8);
    let keep = count as int / 8;
    let actual = bit_specs::input_bits(bytes.take(keep));
    let expected = bit_specs::buffered_bits(word, count).take(8 * keep);
    assert(0 <= keep <= 8 && 8 * keep <= count);
    assert(actual.len() == 8 * keep && expected.len() == 8 * keep);
    assert forall|index: int| 0 <= index < 8 * keep implies
        #[trigger] actual[index] == expected[index] by {
        assert(0 <= index / 8 < keep);
        assert(actual[index] == bit_specs::input_bits(bytes)[index]);
    }
    assert(actual =~= expected);
}

pub proof fn aligned_history(prefix: Seq<u8>, word: u64, count: u8)
    requires count <= 64,
        bit_specs::cached_suffix(word, count, Seq::<bool>::empty()),
    ensures bit_specs::input_bits(prefix
            + crc_word_specs::little_endian(word, 8).take((count as int + 7) / 8))
        == bit_specs::octet_padded(bit_specs::input_bits(prefix) + bit_specs::buffered_bits(word, count)),
{
    alignment_padding(word, count);
    let tail = crc_word_specs::little_endian(word, 8).take((count as int + 7) / 8);
    crate::encoder_symbol_proofs::input_bits_concat(prefix, tail);
    let history = bit_specs::input_bits(prefix) + bit_specs::buffered_bits(word, count);
    assert(history.len() == 8 * prefix.len() + count as int);
    assert((8 - history.len() % 8) % 8 == 8 * ((count as int + 7) / 8) - count as int);
    assert(bit_specs::input_bits(prefix) + bit_specs::input_bits(tail)
        =~= bit_specs::octet_padded(history));
}

pub proof fn alignment_padding(word: u64, count: u8)
    requires count <= 64,
        bit_specs::cached_suffix(word, count, Seq::<bool>::empty()),
    ensures bit_specs::input_bits(
            crc_word_specs::little_endian(word, 8).take((count as int + 7) / 8))
        == bit_specs::buffered_bits(word, count)
            + Seq::<bool>::new((8 * ((count as int + 7) / 8) - count as int) as nat, |_: int| false),
{
    word_bits(word);
    reveal(bit_specs::cached_suffix);
    let keep = (count as int + 7) / 8;
    let bytes = crc_word_specs::little_endian(word, 8);
    let actual = bit_specs::input_bits(bytes.take(keep));
    let expected = bit_specs::buffered_bits(word, count)
        + Seq::<bool>::new((8 * keep - count as int) as nat, |_: int| false);
    assert(0 <= keep <= 8 && count <= 8 * keep <= 64);
    assert(actual.len() == 8 * keep && expected.len() == 8 * keep);
    assert forall|index: int| 0 <= index < 8 * keep implies
        #[trigger] actual[index] == expected[index] by {
        assert(0 <= index / 8 < keep);
        assert(actual[index] == bit_specs::input_bits(bytes)[index]);
        if index >= count {
            assert(!bit_specs::word_bit(word, index as nat));
        }
    }
    assert(actual =~= expected);
}

}
