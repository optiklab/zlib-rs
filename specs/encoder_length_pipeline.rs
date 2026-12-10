use crate::encoder_heap_inventory_specs as inventory;
use vstd::prelude::*;

verus! {

// DEFLATE, RFC 1951 section 3.2.1: internal archive inventory preserves original leaves and created parents, with bounded leaf indices.
pub(crate) open spec fn leaves(
    heap: Seq<u32>, start: nat, root: u32, nodes: Seq<u32>, first: nat, max_code: nat,
) -> bool {
    heap.subrange(start as int, heap.len() as int).to_multiset()
        == inventory::nodes(nodes, first, root as nat + 1).to_multiset()
        && forall|index: int| 0 <= index < nodes.len() ==> #[trigger] nodes[index] <= max_code
}

}
