use crate::{
    bit_specs as bits, encoder_code_specs as code, encoder_fixed_specs as model,
    fixed_tree_specs as fixed,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn literal_wire(symbol: int)
    requires 0 <= symbol < 288,
    ensures model::literal(symbol).b == fixed::literal_length(symbol),
        (model::literal(symbol).a as u32) < (1u32 << fixed::literal_length(symbol)),
        bits::buffered_bits(model::literal(symbol).a as u64, model::literal(symbol).b as u8)
            == code::bits(fixed::literal_code(symbol) as u16, fixed::literal_length(symbol)),
{
    let node = model::literal(symbol);
    let word = fixed::literal_code(symbol) as u32;
    let width = fixed::literal_length(symbol);
    let shifted = word << ((9 - width) as u32);
    let reversed = fixed::reverse_nine(shifted);
    assert(7 <= width <= 9 && word < 512);
    assert(reversed < (1u32 << width)) by(bit_vector)
        requires 7 <= width <= 9, shifted == word << ((9 - width) as u32),
            reversed == ((shifted & 1) << 8) | ((shifted & 2) << 6) | ((shifted & 4) << 4)
                | ((shifted & 8) << 2) | (shifted & 16) | ((shifted & 32) >> 2)
                | ((shifted & 64) >> 4) | ((shifted & 128) >> 6) | ((shifted & 256) >> 8);
    assert((1u32 << width) <= 512) by(bit_vector) requires 7 <= width <= 9;
    assert(node.a as u32 == reversed);
    assert forall|index: int| 0 <= index < width implies
        #[trigger] bits::word_bit(node.a as u64, index as nat)
            == bits::word_bit(word as u64, (width as int - 1 - index) as nat) by {
        let position = index as u64;
        assert(((reversed as u64 >> position) & 1)
            == ((word as u64 >> (((width as u64 - 1) - position) as u64)) & 1)) by(bit_vector)
            requires 7 <= width <= 9, position < width as u64,
                shifted == word << ((9 - width) as u32),
                reversed == ((shifted & 1) << 8) | ((shifted & 2) << 6) | ((shifted & 4) << 4)
                    | ((shifted & 8) << 2) | (shifted & 16) | ((shifted & 32) >> 2)
                    | ((shifted & 64) >> 4) | ((shifted & 128) >> 6) | ((shifted & 256) >> 8);
    }
    assert(bits::buffered_bits(node.a as u64, node.b as u8)
        =~= code::bits(fixed::literal_code(symbol) as u16, width));
}

}
