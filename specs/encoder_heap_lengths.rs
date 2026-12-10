use crate::Value;
use vstd::prelude::*;

verus! {

// DEFLATE, RFC 1951 section 3.2.1: internal depth follows increasing parent indices toward the root.
pub(crate) open spec fn distance(tree: Seq<Value>, node: u32, root: u32) -> nat
    decreases root - node,
{
    if node < root && node < tree.len() && node < tree[node as int].b <= root {
        1 + distance(tree, tree[node as int].b as u32, root)
    } else {
        0
    }
}

// DEFLATE, RFC 1951 section 3.2.1: internal length helper caps a tree depth at the chosen code-length limit.
pub(crate) open spec fn clamp(length: nat, limit: nat) -> nat {
    if length <= limit { length } else { limit }
}

// DEFLATE, RFC 1951 section 3.2.1: internal progress replaces processed parent fields with capped depths and preserves other fields.
pub(crate) open spec fn prefix(
    original: Seq<Value>, current: Seq<Value>, heap: Seq<u32>,
    start: nat, position: nat, root: u32, limit: nat,
) -> bool {
    original.len() == current.len() && start < position <= heap.len()
        && (forall|index: int| 0 <= index < original.len() ==>
            #[trigger] current[index].a == original[index].a)
        && (forall|index: int| start <= index < heap.len() ==>
            #[trigger] current[heap[index] as int].b == if index < position {
                clamp(distance(original, heap[index], root), limit)
            } else { original[heap[index] as int].b as nat })
        && (forall|node: int| 0 <= node < original.len()
            && !heap.subrange(start as int, heap.len() as int).contains(node as u32) ==>
            #[trigger] current[node].b == original[node].b)
}

// DEFLATE, RFC 1951 section 3.2.1: internal overflow count totals archived nodes whose depth exceeds the chosen limit.
pub(crate) open spec fn overflows(
    tree: Seq<Value>, heap: Seq<u32>, start: nat, end: nat, root: u32, limit: nat,
) -> nat
    recommends start <= end <= heap.len(),
    decreases end,
{
    if end <= start { 0 }
    else {
        overflows(tree, heap, start, (end - 1) as nat, root, limit)
            + if distance(tree, heap[end as int - 1], root) > limit { 1nat } else { 0nat }
    }
}

}
