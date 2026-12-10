use crate::block_header::BlockType;
use vstd::prelude::*;

verus! {

// RFC 1951 sections 3.1.1 and 3.2.3: BFINAL, then the low-first two-bit BTYPE.
// DEFLATE RFC 1951 sections 3.1.1 and 3.2.3: Encode BFINAL and the selected two-bit BTYPE.
pub(crate) open spec fn bits(kind: BlockType, last: bool) -> Seq<bool> {
    match kind {
        BlockType::StoredBlock => seq![last, false, false],
        BlockType::StaticTrees => seq![last, true, false],
        BlockType::DynamicTrees => seq![last, false, true],
    }
}

}
