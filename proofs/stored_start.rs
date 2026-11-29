use crate::{bit_specs as bits, stored_start::StoredOutcome};
use vstd::prelude::*;

verus! {

pub(crate) proof fn emitted_body(wire: Seq<u8>, bytes: Seq<u8>)
    requires crate::stored_block_specs::body(wire, bytes),
    ensures crate::stored_start_specs::outcome(bits::input_bits(wire), 0)
        == StoredOutcome::Length(bytes.len() as usize),
{
    crate::stored_block_proofs::body_decode(wire, bytes);
    let a = wire[0];
    let b = wire[1];
    let c = wire[2];
    let d = wire[3];
    let word = (a as u32) | (b as u32) << 8 | (c as u32) << 16 | (d as u32) << 24;
    let wide = word as u64;
    let encoded = crate::crc_word_specs::little_endian(wide, 8);
    assert(encoded.len() == 8);
    assert forall|index: int| 0 <= index < 4 implies
        #[trigger] encoded[index] == wire[index] by {
        let i = index as u64;
        assert(((wide >> (8 * i)) as u8)
            == if i == 0 { a } else if i == 1 { b } else if i == 2 { c } else { d })
            by (bit_vector)
            requires i < 4,
                wide == ((a as u32) | (b as u32) << 8 | (c as u32) << 16 | (d as u32) << 24) as u64;
    }
    crate::bit_flush_proofs::word_bits(wide);
    assert forall|index: int| 0 <= index < 32 implies
        #[trigger] bits::input_bits(wire)[index] == bits::buffered_bits(wide, 32)[index] by {
        assert(encoded[index / 8] == wire[index / 8]);
        assert(bits::input_bits(encoded)[index] == bits::buffered_bits(wide, 64)[index]);
    }
    assert(bits::input_bits(wire).take(32) =~= bits::buffered_bits(wide, 32));
    crate::bit_proofs::buffered_value(wide, 32);
    assert(wide & (((1u64 << 32u8) - 1) as u64) == wide) by (bit_vector)
        requires wide <= u32::MAX as u64;
    assert(bits::input_bits(wire).skip(0) =~= bits::input_bits(wire));
}

}
