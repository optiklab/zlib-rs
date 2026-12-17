use crate::{bit_proofs, bit_specs, encoder_code_specs};
use vstd::prelude::*;

verus! {

pub proof fn numeric_code(word: u16, length: u16)
    requires 1 <= length <= 15, (word as u32) < (1u32 << length),
    ensures bit_specs::low_first_value(encoder_code_specs::bits(word, length).reverse())
        == word as nat,
{
    let bits = encoder_code_specs::bits(word, length);
    assert(bits.reverse() =~= bit_specs::buffered_bits(word as u64, length as u8));
    bit_proofs::buffered_value(word as u64, length as u8);
    assert((word as u64) & (((1u64 << (length as u8)) - 1) as u64) == word as u64)
        by (bit_vector) requires 1 <= length <= 15, (word as u32) < (1u32 << length);
}

}
