#[cfg(verus_keep_ghost)]
use crate::{bit_specs, block_header_specs, encoder_prime_proofs};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(crate) enum BlockType {
    StoredBlock = 0,
    StaticTrees = 1,
    DynamicTrees = 2,
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result < 8,
        bit_specs::buffered_bits(result, 3) == block_header_specs::bits(block_type, last),
        bit_specs::cached_suffix(result, 3, Seq::<bool>::empty()),
))]
pub(super) fn encode(block_type: BlockType, last: bool) -> u64 {
    #[cfg(verus_keep_ghost)]
    proof_decl! { let ghost original_type = block_type; }
    let kind = block_type as u64;
    let result = (kind << 1) | (last as u64);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(kind <= 2);
        assert(result < 8 && (result >> 0) & 1 == last as u64
            && (result >> 1) & 1 == if kind == 1 { 1u64 } else { 0u64 }
            && (result >> 2) & 1 == if kind == 2 { 1u64 } else { 0u64 })
            by (bit_vector) requires kind <= 2, result == (kind << 1) | (last as u64);
        let expected = block_header_specs::bits(original_type, last);
        match original_type {
            BlockType::StoredBlock => { assert(kind == 0); },
            BlockType::StaticTrees => { assert(kind == 1); },
            BlockType::DynamicTrees => { assert(kind == 2); },
        }
        assert(expected == seq![last, kind == 1, kind == 2]);
        let actual = bit_specs::buffered_bits(result, 3);
        assert forall|index: int| 0 <= index < 3 implies
            #[trigger] actual[index] == expected[index] by {
            if index == 0 {
            } else if index == 1 {
            } else {
                assert(index == 2);
            }
        }
        assert(actual =~= expected);
        encoder_prime_proofs::masked_read(result, 3);
        assert((1u64 << 3u8) - 1 == 7u64) by (bit_vector);
        assert(result & 7u64 == result) by (bit_vector) requires result < 8;
    }
    result
}
