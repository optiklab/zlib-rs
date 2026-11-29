use crate::{encoder_heap_proofs as selection_lemmas, encoder_heap_specs as selection, Value};
use vstd::prelude::*;

verus! {

pub(crate) proof fn two_symbols(tree: Seq<Value>, used: nat, first: int, second: int)
    requires used <= tree.len(), used <= 288, 0 <= first < used, 0 <= second < used,
        first != second, tree[first].a > 0, tree[second].a > 0,
    ensures selection::selected(tree, used).len() >= 2,
{
    selection_lemmas::selected_membership(tree, used, first);
    selection_lemmas::selected_membership(tree, used, second);
    let active = selection::selected(tree, used);
    let left = choose|index: int| 0 <= index < active.len() && #[trigger] active[index] == first as u32;
    let right = choose|index: int| 0 <= index < active.len() && #[trigger] active[index] == second as u32;
    assert(left != right);
}

}
