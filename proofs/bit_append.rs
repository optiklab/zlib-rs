use crate::bit_specs;
use vstd::prelude::*;

verus! {

pub proof fn clean_read(word: u64, count: u8)
    requires count <= 64,
        bit_specs::cached_suffix(word, count, Seq::<bool>::empty()),
    ensures bit_specs::read_agrees(word, bit_specs::buffered_bits(word, count)),
{
    reveal(bit_specs::cached_suffix);
    assert forall|index: nat| index < 64 && #[trigger] bit_specs::word_bit(word, index)
        implies index < bit_specs::buffered_bits(word, count).len()
            && bit_specs::buffered_bits(word, count)[index as int] by {
        assert(index < count);
    }
}

}
