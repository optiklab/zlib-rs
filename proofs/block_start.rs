use crate::{block_header::BlockType, block_header_specs, block_start_specs};
use vstd::prelude::*;

verus! {

pub(crate) proof fn emitted(kind: BlockType, last: bool, suffix: Seq<bool>)
    ensures block_start_specs::outcome(block_header_specs::bits(kind, last) + suffix)
        == Some((last, match kind {
            BlockType::StoredBlock => 0u8,
            BlockType::StaticTrees => 1u8,
            BlockType::DynamicTrees => 2u8,
        })),
{
    match kind {
        BlockType::StoredBlock => {},
        BlockType::StaticTrees => {},
        BlockType::DynamicTrees => {},
    }
}

}
