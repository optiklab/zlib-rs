use crate::{bit_specs, block_header::BlockType, block_header_specs};
use vstd::prelude::*;

verus! {

pub(crate) proof fn rfc_type_tag(kind: BlockType, last: bool)
    ensures bit_specs::three_bit_value(block_header_specs::bits(kind, last)) / 2
        == match kind {
            BlockType::StoredBlock => 0u16,
            BlockType::StaticTrees => 1u16,
            BlockType::DynamicTrees => 2u16,
        },
        (bit_specs::three_bit_value(block_header_specs::bits(kind, last)) % 2 == 1) == last,
{
    match kind {
        BlockType::StoredBlock => {},
        BlockType::StaticTrees => {},
        BlockType::DynamicTrees => {},
    }
}

}
