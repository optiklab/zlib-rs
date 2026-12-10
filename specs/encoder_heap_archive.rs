use crate::Value;
use vstd::prelude::*;

verus! {

// DEFLATE, RFC 1951 section 3.2.1: internal Huffman inventory joins active heap nodes and archived nodes.
pub(crate) open spec fn inventory(heap: Seq<u32>, used: nat, end: nat) -> Seq<u32> {
    heap.subrange(1, used as int + 1) + heap.subrange(end as int, heap.len() as int)
}

// DEFLATE, RFC 1951 section 3.2.1: internal heap invariant bounds unique nodes and orders archived parent links and depths.
pub(crate) open spec fn ready(
    heap: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, used: nat, end: nat, next: nat,
) -> bool {
    1 <= used < end <= heap.len() && next <= tree.len() && next <= depths.len()
        && inventory(heap, used, end).no_duplicates()
        && (forall|index: int| 0 <= index < inventory(heap, used, end).len() ==>
            #[trigger] inventory(heap, used, end)[index] < next)
        && (forall|index: int| #![trigger tree[heap[index] as int].b] end <= index < heap.len() ==> {
            let child = heap[index];
            let parent = tree[child as int].b as u32;
            child < parent < next
                && depths[child as int] < depths[parent as int]
                && (heap.subrange(1, used as int + 1).contains(parent)
                    || heap.subrange(end as int, index).contains(parent))
        })
}

// DEFLATE, RFC 1951 section 3.2.1: internal completed archive places each parent before its child, with the root first.
pub(crate) open spec fn finished(
    heap: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, start: nat, root: u32,
) -> bool {
    1 <= start < heap.len() && root < tree.len() && root < depths.len()
        && heap[start as int] == root
        && heap.subrange(start as int, heap.len() as int).no_duplicates()
        && (forall|index: int| start <= index < heap.len() ==> #[trigger] heap[index] <= root)
        && (forall|index: int| #![trigger tree[heap[index] as int].b] start < index < heap.len() ==> {
            let child = heap[index];
            let parent = tree[child as int].b as u32;
            child < parent <= root
                && depths[child as int] < depths[parent as int]
                && heap.subrange(start as int, index).contains(parent)
        })
}

// DEFLATE, RFC 1951 section 3.2.1: internal path edge follows a parent pointer to a higher node index.
pub(crate) open spec fn edge(tree: Seq<Value>, nodes: Seq<u32>, index: int) -> bool {
    nodes[index + 1] == tree[nodes[index] as int].b as u32 && nodes[index] < nodes[index + 1]
}

// DEFLATE, RFC 1951 section 3.2.1: internal bounded parent path connects a child to the Huffman root.
pub(crate) open spec fn path(tree: Seq<Value>, nodes: Seq<u32>, child: u32, root: u32) -> bool {
    nodes.len() > 0 && nodes[0] == child && nodes.last() == root
        && (forall|index: int| 0 <= index < nodes.len() ==> #[trigger] nodes[index] < tree.len())
        && (forall|index: int| 0 <= index && index + 1 < nodes.len() ==>
            #[trigger] edge(tree, nodes, index))
}

// DEFLATE, RFC 1951 section 3.2.1: internal count records how many listed nodes point to a given parent.
pub(crate) open spec fn child_count(nodes: Seq<u32>, tree: Seq<Value>, parent: u32) -> nat
    decreases nodes.len(),
{
    if nodes.len() == 0 { 0 }
    else {
        child_count(nodes.drop_last(), tree, parent)
            + if nodes.last() < tree.len() && tree[nodes.last() as int].b as u32 == parent { 1nat } else { 0nat }
    }
}

// DEFLATE, RFC 1951 section 3.2.1: internal tree invariant gives each parent in the specified range exactly two children.
pub(crate) open spec fn binary(nodes: Seq<u32>, tree: Seq<Value>, first: nat, next: nat) -> bool {
    first <= next <= 65536
        && (forall|index: int| 0 <= index < nodes.len() ==> #[trigger] nodes[index] < tree.len()
            && first <= tree[nodes[index] as int].b < next)
        && (forall|parent: u32| first <= parent < next ==>
            #[trigger] child_count(nodes, tree, parent) == 2)
}

}
