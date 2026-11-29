use crate::{
    encoder_heap_initial_specs as frequency, encoder_heap_proofs as selection_lemmas,
    encoder_heap_specs as selection, encoder_tree_specs as tree_model, Value,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn selected_mass_bound(tree: Seq<Value>, used: nat)
    requires used <= tree.len(), used <= 288,
    ensures selection::selected(tree, used).len() <= frequency::frequency_sum(tree, used),
    decreases used,
{
    if used > 0 {
        selected_mass_bound(tree, (used - 1) as nat);
    }
}

pub(crate) proof fn two_symbols(tree: Seq<Value>, used: nat, first: int, second: int)
    requires used <= tree.len(), used <= 288, 0 <= first < used, 0 <= second < used,
        first != second, tree[first].a > 0, tree[second].a > 0,
    ensures selection::selected(tree, used).len() >= 2,
        frequency::frequency_sum(tree, used) >= 2,
{
    selection_lemmas::selected_membership(tree, used, first);
    selection_lemmas::selected_membership(tree, used, second);
    let active = selection::selected(tree, used);
    let left = choose|index: int| 0 <= index < active.len() && #[trigger] active[index] == first as u32;
    let right = choose|index: int| 0 <= index < active.len() && #[trigger] active[index] == second as u32;
    if active.len() < 2 {
        assert(left == 0 && right == 0);
    }
    selected_mass_bound(tree, used);
}

pub(crate) proof fn canonical_prefix_frame(before: Seq<Value>, after: Seq<Value>, used: nat)
    requires used <= before.len(), used <= after.len(),
        tree_model::assigned(before, before, used, used),
        forall|node: int| 0 <= node < used ==> #[trigger] after[node] == before[node],
    ensures tree_model::assigned(after, after, used, used),
        tree_model::lengths(after, used) == tree_model::lengths(before, used),
{
    assert(tree_model::lengths(before, used) =~= tree_model::lengths(after, used));
    assert forall|node: int| 0 <= node < used implies
        #[trigger] tree_model::entry(after, used, node, after[node]) by {
        assert(tree_model::entry(before, used, node, before[node]));
        reveal(tree_model::entry);
    }
}

}
