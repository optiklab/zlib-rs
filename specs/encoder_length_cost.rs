use crate::{encoder_heap_lengths_specs as lengths, Value};
use vstd::prelude::*;

verus! {

// DEFLATE, RFC 1951 sections 3.2.5 and 3.2.7: internal lookup returns a symbol's extra-bit width or zero below the base.
pub(crate) open spec fn extra(extra: Seq<u8>, base: nat, node: u32) -> nat {
    if node >= base { extra[node as int - base as int] as nat } else { 0 }
}

// DEFLATE, RFC 1951 sections 3.2.1, 3.2.5, and 3.2.7: internal node cost weights capped depth and extra bits by frequency.
pub(crate) open spec fn dynamic(
    tree: Seq<Value>, root: u32, limit: nat, max_code: nat, extra_bits: Seq<u8>, base: nat,
) -> spec_fn(u32) -> int {
    |node: u32| if node <= max_code {
        tree[node as int].a * (lengths::clamp(lengths::distance(tree, node, root), limit)
            + extra(extra_bits, base, node))
    } else { 0 }
}

// DEFLATE, RFC 1951 sections 3.2.5 and 3.2.6: internal node cost weights fixed code length and extra bits by frequency.
pub(crate) open spec fn fixed(
    tree: Seq<Value>, static_tree: Seq<Value>, max_code: nat, extra_bits: Seq<u8>, base: nat,
) -> spec_fn(u32) -> int {
    |node: u32| if node <= max_code && static_tree.len() > 0 {
        tree[node as int].a * (static_tree[node as int].b as nat + extra(extra_bits, base, node))
    } else { 0 }
}

}
