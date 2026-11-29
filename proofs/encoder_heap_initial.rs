use crate::{
    encoder_heap_initial_specs as model, encoder_heap_mass_specs as mass,
    encoder_heap_projection_proofs as projection_lemmas,
    encoder_heap_projection_specs as projection, encoder_heap_proofs as selection_lemmas,
    encoder_heap_specs as selection, Value,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn frequency_frame(before: Seq<Value>, after: Seq<Value>, used: nat)
    requires used <= before.len(), used <= after.len(),
        forall|index: int| 0 <= index < used ==> #[trigger] after[index].a == before[index].a,
    ensures selection::selected(before, used) == selection::selected(after, used),
        model::frequency_sum(before, used) == model::frequency_sum(after, used),
    decreases used,
{
    if used > 0 {
        frequency_frame(before, after, (used - 1) as nat);
    }
}

pub(crate) proof fn selected_mass(tree: Seq<Value>, depths: Seq<u8>, used: nat)
    requires used <= tree.len(), used <= depths.len(), used <= 288,
    ensures mass::mass(projection::records(selection::selected(tree, used), tree, depths))
        == model::frequency_sum(tree, used),
    decreases used,
{
    selection_lemmas::selected_bounds(tree, used);
    let nodes = selection::selected(tree, used);
    let records = projection::records(nodes, tree, depths);
    if used == 0 {
        assert(records =~= Seq::<(nat, nat)>::empty());
    } else {
        selected_mass(tree, depths, (used - 1) as nat);
        if tree[used as int - 1].a > 0 {
            let prefix = selection::selected(tree, (used - 1) as nat);
            assert(records.drop_last() =~= projection::records(prefix, tree, depths));
            assert(records.last().0 == tree[used as int - 1].a);
        }
    }
}

pub(crate) proof fn frequency_update(before: Seq<Value>, after: Seq<Value>, used: nat, index: int)
    requires used <= before.len(), used <= after.len(), 0 <= index < used,
        forall|other: int| 0 <= other < used && other != index ==>
            #[trigger] after[other].a == before[other].a,
    ensures model::frequency_sum(after, used) + before[index].a
        == model::frequency_sum(before, used) + after[index].a,
    decreases used,
{
    if index == used - 1 {
        frequency_frame(before, after, (used - 1) as nat);
    } else {
        frequency_update(before, after, (used - 1) as nat, index);
    }
}

pub(crate) proof fn initialize(tree: Seq<Value>, depths: Seq<u8>, used: nat)
    requires used <= tree.len(), used <= depths.len(), used <= 288,
        forall|index: int| 0 <= index < used && #[trigger] tree[index].a > 0 ==> depths[index] == 0,
    ensures projection::valid(selection::selected(tree, used), tree, depths),
        selection::selected(tree, used).no_duplicates(),
        mass::valid_forest(projection::records(selection::selected(tree, used), tree, depths)),
        mass::mass(projection::records(selection::selected(tree, used), tree, depths))
            == model::frequency_sum(tree, used),
{
    selection_lemmas::selected_bounds(tree, used);
    let nodes = selection::selected(tree, used);
    assert forall|left: int, right: int| 0 <= left < nodes.len() && 0 <= right < nodes.len()
        && left != right implies #[trigger] nodes[left] != #[trigger] nodes[right] by {
        if left < right {
            assert(nodes[left] < nodes[right]);
        } else {
            assert(nodes[right] < nodes[left]);
        }
    }
    assert forall|index: int| 0 <= index < nodes.len() implies
        #[trigger] tree[nodes[index] as int].a > 0 && depths[nodes[index] as int] == 0 by {
        assert(nodes.contains(nodes[index]));
        selection_lemmas::selected_membership(tree, used, nodes[index] as int);
    }
    projection_lemmas::initialize_forest(nodes, tree, depths);
    selected_mass(tree, depths, used);
}

pub(crate) proof fn selection_permutation(nodes: Seq<u32>, tree: Seq<Value>, used: nat)
    requires used <= tree.len(), used <= 288, nodes.no_duplicates(),
        forall|index: int| 0 <= index < nodes.len() ==> #[trigger] nodes[index] < used,
        forall|symbol: int| 0 <= symbol < used ==>
            (#[trigger] tree[symbol].a > 0 <==> nodes.contains(symbol as u32)),
    ensures nodes.to_multiset() == selection::selected(tree, used).to_multiset(),
{
    broadcast use vstd::multiset::group_multiset_axioms;
    selection_lemmas::selected_bounds(tree, used);
    let selected = selection::selected(tree, used);
    assert forall|left: int, right: int| 0 <= left < selected.len() && 0 <= right < selected.len()
        && left != right implies #[trigger] selected[left] != #[trigger] selected[right] by {
        if left < right {
            assert(selected[left] < selected[right]);
        } else {
            assert(selected[right] < selected[left]);
        }
    }
    nodes.lemma_multiset_has_no_duplicates();
    selected.lemma_multiset_has_no_duplicates();
    vstd::assert_multisets_equal!(nodes.to_multiset(), selected.to_multiset(), symbol => {
        vstd::seq_lib::to_multiset_contains(nodes, symbol);
        vstd::seq_lib::to_multiset_contains(selected, symbol);
        if symbol < used {
            selection_lemmas::selected_membership(tree, used, symbol as int);
        } else {
            assert(!nodes.contains(symbol));
            assert(!selected.contains(symbol));
        }
    });
}

}
