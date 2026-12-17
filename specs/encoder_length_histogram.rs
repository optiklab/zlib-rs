use crate::{encoder_heap_lengths_specs as lengths, encoder_tree_weight_specs as weights, Value};
use vstd::prelude::*;

verus! {

// DEFLATE, RFC 1951 section 3.2.1: internal level projection caps each node's depth at the code-length limit.
pub(crate) open spec fn levels(tree: Seq<Value>, root: u32, limit: nat) -> spec_fn(u32) -> nat {
    |node: u32| lengths::clamp(lengths::distance(tree, node, root), limit)
}

// DEFLATE, RFC 1951 sections 3.2.1 and 3.2.2: internal histogram projection uses capped leaf depths and sentinel 16 for parents.
pub(crate) open spec fn observed(
    tree: Seq<Value>, root: u32, limit: nat, max_code: nat,
) -> spec_fn(u32) -> nat {
    |node: u32| if node <= max_code { levels(tree, root, limit)(node) } else { 16nat }
}

// DEFLATE, RFC 1951 section 3.2.2: internal histogram indicator selects nodes at one code length.
pub(crate) open spec fn selected(level: spec_fn(u32) -> nat, bits: nat) -> spec_fn(u32) -> int {
    |node: u32| if level(node) == bits { 1int } else { 0int }
}

// DEFLATE, RFC 1951 section 3.2.2: internal histogram bucket counts listed nodes at one code length.
pub(crate) open spec fn bucket(nodes: Seq<u32>, level: spec_fn(u32) -> nat, bits: nat) -> int {
    weights::sum(nodes, selected(level, bits))
}

// DEFLATE, RFC 1951 section 3.2.2: internal 16-entry histogram matches node counts for lengths zero through fifteen.
pub(crate) open spec fn histogram(nodes: Seq<u32>, level: spec_fn(u32) -> nat, counts: Seq<u16>) -> bool {
    counts.len() == 16 && forall|bits: int| 0 <= bits < 16 ==>
        #[trigger] counts[bits] == bucket(nodes, level, bits as nat)
}

}
