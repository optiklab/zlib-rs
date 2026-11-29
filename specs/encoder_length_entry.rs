use crate::encoder_tree_weight_specs as weights;
use vstd::prelude::*;

verus! {

pub(crate) open spec fn selected(max_code: nat) -> spec_fn(u32) -> int {
    |node: u32| if node <= max_code { 1int } else { 0int }
}

pub(crate) open spec fn count(nodes: Seq<u32>, max_code: nat) -> int {
    weights::sum(nodes, selected(max_code))
}

}
