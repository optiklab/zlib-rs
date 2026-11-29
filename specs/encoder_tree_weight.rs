use crate::{encoder_heap_lengths_specs as lengths, huffman_specs as huffman, Value};
use vstd::prelude::*;

verus! {

pub(crate) open spec fn sum(nodes: Seq<u32>, weight: spec_fn(u32) -> int) -> int
    decreases nodes.len(),
{
    if nodes.len() == 0 { 0 }
    else { sum(nodes.drop_last(), weight) + weight(nodes.last()) }
}

pub(crate) open spec fn children(
    nodes: Seq<u32>, parent_of: spec_fn(u32) -> u32, weight: spec_fn(u32) -> int, parent: u32,
) -> int {
    sum(nodes, |node: u32| if parent_of(node) == parent { weight(node) } else { 0 })
}

pub(crate) open spec fn clipped(tree: Seq<Value>, node: u32, root: u32, limit: nat) -> int {
    huffman::capacity((limit - lengths::clamp(lengths::distance(tree, node, root), limit)) as nat)
}

pub(crate) open spec fn short(tree: Seq<Value>, node: u32, root: u32, limit: nat) -> int {
    if lengths::distance(tree, node, root) < limit { clipped(tree, node, root, limit) } else { 0 }
}

pub(crate) open spec fn excess(tree: Seq<Value>, node: u32, root: u32, limit: nat) -> int {
    if lengths::distance(tree, node, root) >= limit { 1 } else { 0 }
}

pub(crate) open spec fn overflowed(tree: Seq<Value>, node: u32, root: u32, limit: nat) -> int {
    if lengths::distance(tree, node, root) > limit { 1 } else { 0 }
}

}
