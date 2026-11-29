use crate::{encoder_heap_initial_specs as model, Value};
use vstd::prelude::*;

verus! {

pub(crate) proof fn entry_bound(tree: Seq<Value>, used: nat, node: int)
    requires used <= tree.len(), 0 <= node < used,
    ensures tree[node].a <= model::frequency_sum(tree, used),
    decreases used,
{
    if node < used - 1 {
        entry_bound(tree, (used - 1) as nat, node);
    }
}

}
