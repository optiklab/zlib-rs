#[cfg(verus_keep_ghost)]
use crate::{bit_specs, encoder_code_specs};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline(always)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires 1 <= length <= 15,
    ensures (result as u32) < (1u32 << length),
        bit_specs::buffered_bits(result as u64, length as u8)
            == encoder_code_specs::bits(word, length),
        bit_specs::cached_suffix(result as u64, length as u8, Seq::<bool>::empty()),
))]
pub(super) fn reverse_code(word: u16, length: u16) -> u16 {
    // Explicit swaps let Verus check the reversal without an assumed intrinsic contract.
    let pairs = ((word & 0x5555) << 1) | ((word & 0xaaaa) >> 1);
    let quads = ((pairs & 0x3333) << 2) | ((pairs & 0xcccc) >> 2);
    let nibbles = ((quads & 0x0f0f) << 4) | ((quads & 0xf0f0) >> 4);
    let reversed = ((nibbles & 0x00ff) << 8) | ((nibbles & 0xff00) >> 8);
    let result = reversed >> (16 - length);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert((((word & 0x5555) << 1) | ((word & 0xaaaa) >> 1))
            == (((word & 0xaaaa) >> 1) | ((word & 0x5555) << 1))) by (bit_vector);
        assert((result as u32) < (1u32 << length)) by (bit_vector)
            requires 1 <= length <= 15, result == reversed >> ((16 - length) as u16);
        assert forall|index: nat| index < 64 implies
            #[trigger] bit_specs::word_bit(result as u64, index)
                == (index < length && bit_specs::word_bit(
                    word as u64, (length as int - 1 - index) as nat)) by {
            let position = index as u64;
            if index < length {
                assert(((result as u64 >> position) & 1)
                    == ((word as u64 >> ((length as u64 - 1 - position) as u64)) & 1))
                    by (bit_vector) requires position < length, 1 <= length <= 15,
                        pairs == ((word & 0x5555) << 1) | ((word & 0xaaaa) >> 1),
                        quads == ((pairs & 0x3333) << 2) | ((pairs & 0xcccc) >> 2),
                        nibbles == ((quads & 0x0f0f) << 4) | ((quads & 0xf0f0) >> 4),
                        reversed == ((nibbles & 0x00ff) << 8) | ((nibbles & 0xff00) >> 8),
                        result == reversed >> ((16 - length) as u16);
            } else {
                assert((result as u64 >> position) & 1 == 0) by (bit_vector)
                    requires length <= position < 64, 1 <= length <= 15,
                        (result as u32) < (1u32 << length);
            }
        }
        assert(bit_specs::buffered_bits(result as u64, length as u8)
            =~= encoder_code_specs::bits(word, length));
        reveal(bit_specs::cached_suffix);
    }
    result
}
