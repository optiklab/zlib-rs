use crate::Value;
use vstd::prelude::*;

verus! {

// DEFLATE, RFC 1951 section 3.2.1: internal node order requires nonincreasing Huffman frequencies.
pub(crate) open spec fn ordered(tree: Seq<Value>, nodes: Seq<u32>) -> bool {
    (forall|index: int| 0 <= index < nodes.len() ==> #[trigger] nodes[index] < tree.len())
        && (forall|left: int, right: int| 0 <= left < right < nodes.len() ==>
            tree[#[trigger] nodes[left] as int].a >= tree[#[trigger] nodes[right] as int].a)
}

// DEFLATE, RFC 1951 section 3.2.1: internal frontier requires every active frequency to be at least every retired frequency.
pub(crate) open spec fn frontier(tree: Seq<Value>, active: Seq<u32>, retired: Seq<u32>) -> bool {
    (forall|index: int| 0 <= index < active.len() ==> #[trigger] active[index] < tree.len())
        && (forall|index: int| 0 <= index < retired.len() ==> #[trigger] retired[index] < tree.len())
        && (forall|left: int, right: int| 0 <= left < active.len() && 0 <= right < retired.len() ==>
            tree[#[trigger] active[left] as int].a >= tree[#[trigger] retired[right] as int].a)
}

// DEFLATE, RFC 1951 section 3.2.1: internal adjacent siblings share a parent whose frequency equals their sum.
pub(crate) open spec fn paired(tree: Seq<Value>, nodes: Seq<u32>) -> bool {
    nodes.len() % 2 == 0
        && (forall|index: int| 0 <= index < nodes.len() ==> #[trigger] nodes[index] < tree.len()
            && tree[nodes[index] as int].b < tree.len())
        && (forall|pair: int| 0 <= pair && 2 * pair + 1 < nodes.len() ==> {
            let right = #[trigger] nodes[2 * pair];
            let left = #[trigger] nodes[2 * pair + 1];
            tree[right as int].b == tree[left as int].b
                && tree[tree[right as int].b as int].a as nat
                    == tree[right as int].a as nat + tree[left as int].a as nat
        })
}

// DEFLATE, RFC 1951 section 3.2.1: internal archive indexing selects the other node in an adjacent sibling pair.
pub(crate) open spec fn sibling(index: nat) -> nat {
    if index % 2 == 0 { index + 1 } else { (index - 1) as nat }
}

// DEFLATE, RFC 1951 section 3.2.1: internal heap state combines archive frequency order, frontier bounds, and sibling pairs.
#[verifier::opaque]
pub(crate) open spec fn state(heap: Seq<u32>, tree: Seq<Value>, used: nat, end: nat) -> bool {
    used < end <= heap.len()
        && ordered(tree, heap.subrange(end as int, heap.len() as int))
        && frontier(tree, heap.subrange(1, used as int + 1), heap.subrange(end as int, heap.len() as int))
        && paired(tree, heap.subrange(end as int, heap.len() as int))
}

}
