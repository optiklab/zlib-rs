use vstd::prelude::*;

verus! {

// RFC mapping: DEFLATE (RFC 1951), section 3.2.1 (Huffman coding).
// Internal tree-construction invariant: leaf nodes originate in the input node sequence.
pub(crate) open spec fn origin(nodes: Seq<u32>, original: Seq<u32>, first_parent: nat) -> bool {
    forall|index: int| 0 <= index < nodes.len() && #[trigger] nodes[index] < first_parent
        ==> original.contains(nodes[index])
}

pub(crate) proof fn child_origin(
    nodes: Seq<u32>, original: Seq<u32>, first_parent: nat, child: u32,
)
    requires origin(nodes, original, first_parent), nodes.contains(child),
    ensures child < first_parent ==> original.contains(child),
{
    let source = choose|index: int| 0 <= index < nodes.len() && #[trigger] nodes[index] == child;
    assert(child < first_parent ==> original.contains(nodes[source]));
}

pub(crate) proof fn retain_origin(
    before: Seq<u32>, after: Seq<u32>, original: Seq<u32>, first_parent: nat,
    left: u32, right: u32, parent: u32,
)
    requires origin(before, original, first_parent), first_parent <= parent,
        after.to_multiset() == before.to_multiset().remove(left).remove(right).insert(parent),
    ensures origin(after, original, first_parent),
{
    broadcast use vstd::multiset::group_multiset_axioms;
    assert forall|index: int| 0 <= index < after.len() && #[trigger] after[index] < first_parent implies
        original.contains(after[index]) by {
        assert(after.contains(after[index]));
        vstd::seq_lib::to_multiset_contains(after, after[index]);
        vstd::seq_lib::to_multiset_contains(before, after[index]);
        assert(before.contains(after[index]));
        child_origin(before, original, first_parent, after[index]);
    }
}

}
