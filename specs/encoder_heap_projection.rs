use crate::Value;
use vstd::prelude::*;

verus! {

// Node-index interpretation for Heap::construct_huffman_tree at baseline 5dbef50.
// DEFLATE, RFC 1951 section 3.2.1: internal node projection requires valid frequency and depth indices.
pub(crate) open spec fn valid(nodes: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>) -> bool {
    forall|index: int| 0 <= index < nodes.len() ==>
        #[trigger] nodes[index] < tree.len() && nodes[index] < depths.len()
}

// DEFLATE, RFC 1951 section 3.2.1: internal projection maps node indices to frequency-and-depth pairs.
pub(crate) open spec fn records(
    nodes: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>,
) -> Seq<(nat, nat)>
    recommends valid(nodes, tree, depths),
{
    Seq::new(nodes.len(), |index: int|
        (tree[nodes[index] as int].a as nat, depths[nodes[index] as int] as nat))
}

}
