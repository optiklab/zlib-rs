use crate::Value;
use vstd::prelude::*;

verus! {

pub(crate) open spec fn priority(frequency: u16, depth: u8) -> nat {
    frequency as nat * 256 + depth as nat
}

pub(crate) open spec fn valid(heap: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, used: nat) -> bool {
    used < heap.len()
        && forall|index: int| 1 <= index <= used ==>
            #[trigger] heap[index] < tree.len() && heap[index] < depths.len()
}

pub(crate) open spec fn slot(
    heap: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, index: int,
) -> nat {
    priority(tree[heap[index] as int].a, depths[heap[index] as int])
}

#[verifier::opaque]
pub(crate) open spec fn ordered_from(
    heap: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, used: nat, root: nat,
) -> bool {
    forall|parent: int, child: int| root <= parent <= used
        && (child == 2 * parent || child == 2 * parent + 1) && child <= used ==>
        #[trigger] slot(heap, tree, depths, parent) <= #[trigger] slot(heap, tree, depths, child)
}

}
