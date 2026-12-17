use crate::{encoder_heap_lengths_specs as lengths, encoder_length_cost_specs as model, Value};
use vstd::prelude::*;

verus! {

pub(crate) proof fn extra_interpretation(
    tree: Seq<Value>, static_tree: Seq<Value>, root: u32, limit: nat, max_code: nat,
    extra: Seq<u8>, base: nat, node: u32,
)
    requires node <= max_code, node < tree.len(), base <= node, node - base < extra.len(),
        static_tree.len() == 0 || node < static_tree.len(),
    ensures model::dynamic(tree, root, limit, max_code, extra, base)(node)
            == tree[node as int].a * (lengths::clamp(lengths::distance(tree, node, root), limit)
                + extra[node as int - base as int] as nat),
        model::fixed(tree, static_tree, max_code, extra, base)(node)
            == if static_tree.len() == 0 { 0int } else {
                tree[node as int].a * (static_tree[node as int].b as nat
                    + extra[node as int - base as int] as nat)
            },
{
}

}
