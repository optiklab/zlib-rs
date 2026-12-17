use crate::bit_specs;
use vstd::prelude::*;

verus! {

pub proof fn masked_read(value: u64, bits: u8)
    requires bits < 64,
    ensures bit_specs::buffered_bits(value & (((1u64 << bits) - 1) as u64), bits)
            == bit_specs::buffered_bits(value, bits),
        bit_specs::read_agrees(value & (((1u64 << bits) - 1) as u64),
            bit_specs::buffered_bits(value, bits)),
        bit_specs::cached_suffix(value & (((1u64 << bits) - 1) as u64), bits, Seq::<bool>::empty()),
{
    let masked = value & (((1u64 << bits) - 1) as u64);
    assert forall|index: nat| index < 64 implies
        #[trigger] bit_specs::word_bit(masked, index)
            == (index < bits && bit_specs::word_bit(value, index)) by {
        let position = index as u64;
        let width = bits as u64;
        assert(((masked >> position) & 1)
            == if position < width { (value >> position) & 1 } else { 0 })
            by (bit_vector) requires position < 64, width < 64,
                masked == value & (((1u64 << width) - 1) as u64);
    }
    assert(bit_specs::buffered_bits(masked, bits) =~= bit_specs::buffered_bits(value, bits));
    reveal(bit_specs::cached_suffix);
}

}
