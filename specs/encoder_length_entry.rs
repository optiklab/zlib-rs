use crate::encoder_tree_weight_specs as weights;
use vstd::prelude::*;

verus! {

// DEFLATE, RFC 1951 section 3.2.1: internal indicator selects symbol nodes and excludes higher parent indices.
pub(crate) open spec fn selected(max_code: nat) -> spec_fn(u32) -> int {
    |node: u32| if node <= max_code { 1int } else { 0int }
}

// DEFLATE, RFC 1951 section 3.2.1: internal leaf count totals selected symbol nodes in the archive.
pub(crate) open spec fn count(nodes: Seq<u32>, max_code: nat) -> int {
    weights::sum(nodes, selected(max_code))
}

}
