use crate::{
    encoder_heap_mass_proofs as mass_lemmas, encoder_heap_mass_specs as mass,
    encoder_heap_order_proofs as order_lemmas, encoder_heap_order_specs as order,
    encoder_heap_projection_specs as model, Value,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn project_values(nodes: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, index: int)
    requires model::valid(nodes, tree, depths), 0 <= index < nodes.len(),
    ensures model::records(nodes, tree, depths).len() == nodes.len(),
        model::records(nodes, tree, depths)[index]
            == (tree[nodes[index] as int].a as nat, depths[nodes[index] as int] as nat),
{
}

pub(crate) proof fn project_remove(
    nodes: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, index: int,
)
    requires model::valid(nodes, tree, depths), 0 <= index < nodes.len(),
    ensures model::valid(nodes.remove(index), tree, depths),
        model::records(nodes.remove(index), tree, depths)
            == model::records(nodes, tree, depths).remove(index),
{
    assert forall|position: int| 0 <= position < nodes.remove(index).len() implies
        #[trigger] nodes.remove(index)[position] < tree.len()
            && nodes.remove(index)[position] < depths.len() by {
        if position < index {
            assert(nodes.remove(index)[position] == nodes[position]);
        } else {
            assert(nodes.remove(index)[position] == nodes[position + 1]);
        }
    }
    assert(model::records(nodes.remove(index), tree, depths)
        =~= model::records(nodes, tree, depths).remove(index));
}

pub(crate) proof fn project_permutation(
    left: Seq<u32>, right: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>,
)
    requires model::valid(left, tree, depths), left.to_multiset() == right.to_multiset(),
    ensures model::valid(right, tree, depths),
        model::records(left, tree, depths).to_multiset()
            == model::records(right, tree, depths).to_multiset(),
    decreases right.len(),
{
    broadcast use vstd::multiset::group_multiset_axioms;
    assert forall|index: int| 0 <= index < right.len() implies
        #[trigger] right[index] < tree.len() && right[index] < depths.len() by {
        assert(right.contains(right[index]));
        vstd::seq_lib::to_multiset_contains(right, right[index]);
        vstd::seq_lib::to_multiset_contains(left, right[index]);
        let source = choose|source: int| 0 <= source < left.len()
            && #[trigger] left[source] == right[index];
        assert(left[source] < tree.len() && left[source] < depths.len());
    }
    if right.len() == 0 {
        vstd::seq_lib::to_multiset_len(left);
        vstd::seq_lib::to_multiset_len(right);
        assert(model::records(left, tree, depths) =~= model::records(right, tree, depths));
    } else {
        assert(right.contains(right.last()));
        vstd::seq_lib::to_multiset_contains(right, right.last());
        vstd::seq_lib::to_multiset_contains(left, right.last());
        let source = choose|source: int| 0 <= source < left.len()
            && #[trigger] left[source] == right.last();
        vstd::seq_lib::to_multiset_remove(left, source);
        vstd::seq_lib::to_multiset_remove(right, right.len() as int - 1);
        project_remove(left, tree, depths, source);
        project_remove(right, tree, depths, right.len() as int - 1);
        project_permutation(left.remove(source), right.remove(right.len() as int - 1), tree, depths);
        vstd::seq_lib::to_multiset_remove(model::records(left, tree, depths), source);
        vstd::seq_lib::to_multiset_remove(model::records(right, tree, depths), right.len() as int - 1);
        assert(model::records(left, tree, depths)[source]
            == model::records(right, tree, depths).last());
        let left_records = model::records(left, tree, depths);
        let right_records = model::records(right, tree, depths);
        assert(0 <= source < left_records.len());
        let value = left_records[source];
        assert(left_records.contains(value) && right_records.contains(value));
        vstd::seq_lib::to_multiset_contains(left_records, value);
        vstd::seq_lib::to_multiset_contains(right_records, value);
        assert(left_records.to_multiset().remove(value)
            == right_records.to_multiset().remove(value));
        vstd::assert_multisets_equal!(left_records.to_multiset(), right_records.to_multiset(),
            element => {
                assert(left_records.to_multiset().remove(value).count(element)
                    == right_records.to_multiset().remove(value).count(element));
            });
    }
}

pub(crate) proof fn forest_permutation(
    left: Seq<u32>, right: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>,
)
    requires model::valid(left, tree, depths), left.to_multiset() == right.to_multiset(),
        mass::valid_forest(model::records(left, tree, depths)),
    ensures model::valid(right, tree, depths),
        mass::valid_forest(model::records(right, tree, depths)),
        mass::mass(model::records(right, tree, depths)) == mass::mass(model::records(left, tree, depths)),
{
    project_permutation(left, right, tree, depths);
    mass_lemmas::permute_forest(model::records(left, tree, depths), model::records(right, tree, depths));
}

pub(crate) proof fn initialize_forest(nodes: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>)
    requires model::valid(nodes, tree, depths),
        forall|index: int| 0 <= index < nodes.len() ==>
            #[trigger] tree[nodes[index] as int].a > 0 && depths[nodes[index] as int] == 0,
    ensures mass::valid_forest(model::records(nodes, tree, depths)),
{
    let records = model::records(nodes, tree, depths);
    assert forall|index: int| 0 <= index < records.len() implies
        #[trigger] records[index].0 > 0 && records[index].1 == 0 by {
        project_values(nodes, tree, depths, index);
        assert(tree[nodes[index] as int].a > 0 && depths[nodes[index] as int] == 0);
    }
    mass_lemmas::initialize_forest(records);
}

pub(crate) proof fn parent_bounds(nodes: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>)
    requires nodes.len() >= 2, model::valid(nodes, tree, depths),
        mass::valid_forest(model::records(nodes, tree, depths)),
        mass::mass(model::records(nodes, tree, depths)) <= 65535,
    ensures tree[nodes[0] as int].a as nat + tree[nodes[1] as int].a as nat <= 65535,
        mass::fibonacci(depths[nodes[0] as int] as nat + 2) <= tree[nodes[0] as int].a,
        mass::fibonacci(depths[nodes[1] as int] as nat + 2) <= tree[nodes[1] as int].a,
        mass::fibonacci(depths[nodes[0] as int] as nat + 1) <= tree[nodes[1] as int].a,
        mass::fibonacci(depths[nodes[1] as int] as nat + 1) <= tree[nodes[0] as int].a,
        mass::merged_depth(depths[nodes[0] as int] as nat, depths[nodes[1] as int] as nat) <= 22,
{
    let records = model::records(nodes, tree, depths);
    project_values(nodes, tree, depths, 0);
    project_values(nodes, tree, depths, 1);
    mass_lemmas::mass_remove(records, 0);
    mass_lemmas::mass_remove(records.remove(0), 0);
    assert(records.remove(0)[0] == records[1]);
    mass_lemmas::merge_depth(records[0].0, records[0].1, records[1].0, records[1].1);
}

pub(crate) proof fn merge_after_removal(
    before: Seq<u32>, after: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, used: nat,
)
    requires used >= 2,
        order::valid(before, tree, depths, used),
        order::valid(after, tree, depths, (used - 1) as nat),
        order::ordered_from(before, tree, depths, used, 1),
        order::ordered_from(after, tree, depths, (used - 1) as nat, 1),
        after.subrange(1, used as int).to_multiset()
            == before.subrange(1, used as int + 1).to_multiset().remove(before[1]),
        mass::valid_forest(model::records(before.subrange(1, used as int + 1), tree, depths)),
        mass::mass(model::records(before.subrange(1, used as int + 1), tree, depths)) <= 65535,
    ensures
        (seq![before[1]] + after.subrange(1, used as int)).to_multiset()
            == before.subrange(1, used as int + 1).to_multiset(),
        model::valid(seq![before[1]] + after.subrange(1, used as int), tree, depths),
        mass::valid_forest(model::records(seq![before[1]] + after.subrange(1, used as int), tree, depths)),
        mass::mass(model::records(seq![before[1]] + after.subrange(1, used as int), tree, depths))
            == mass::mass(model::records(before.subrange(1, used as int + 1), tree, depths)),
        mass::valid_forest(mass::merge_first(model::records(
            seq![before[1]] + after.subrange(1, used as int), tree, depths))),
        mass::mass(mass::merge_first(model::records(
            seq![before[1]] + after.subrange(1, used as int), tree, depths)))
            == mass::mass(model::records(before.subrange(1, used as int + 1), tree, depths)),
        tree[before[1] as int].a as nat + tree[after[1] as int].a as nat <= 65535,
        mass::merged_depth(depths[before[1] as int] as nat, depths[after[1] as int] as nat) <= 22,
{
    broadcast use vstd::multiset::group_multiset_axioms;
    let original = before.subrange(1, used as int + 1);
    let remaining = after.subrange(1, used as int);
    let selected = seq![before[1]] + remaining;
    assert(model::valid(original, tree, depths));
    assert(original[0] == before[1]);
    assert(original.contains(before[1]));
    vstd::seq_lib::to_multiset_contains(original, before[1]);
    vstd::seq_lib::to_multiset_insert(remaining, 0, before[1]);
    assert(remaining.insert(0, before[1]) =~= selected);
    vstd::assert_multisets_equal!(original.to_multiset(), selected.to_multiset());
    forest_permutation(original, selected, tree, depths);
    let records = model::records(selected, tree, depths);
    assert(records.len() == used && selected.len() == used);
    parent_bounds(selected, tree, depths);
    assert forall|index: int| 2 <= index < records.len() implies
        #[trigger] records[index].0 >= records[0].0
            && records[index].0 >= records[1].0 by {
        assert(selected[index] == after[index]);
        assert(remaining.contains(after[index]));
        vstd::seq_lib::to_multiset_contains(remaining, after[index]);
        vstd::seq_lib::to_multiset_contains(original, after[index]);
        let source = choose|source: int| 0 <= source < original.len()
            && #[trigger] original[source] == after[index];
        order_lemmas::root_minimum(before, tree, depths, used, source + 1);
        order_lemmas::root_minimum(after, tree, depths, (used - 1) as nat, index);
    }
    mass_lemmas::merge_forest(records);
}

pub(crate) proof fn project_parent(
    nodes: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>,
    new_tree: Seq<Value>, new_depths: Seq<u8>, parent: u32,
)
    requires nodes.len() >= 2, model::valid(nodes, tree, depths),
        parent < tree.len(), parent < depths.len(),
        new_tree.len() == tree.len(), new_depths.len() == depths.len(),
        forall|index: int| 0 <= index < nodes.len() ==> #[trigger] nodes[index] != parent,
        new_tree[parent as int].a as nat
            == tree[nodes[0] as int].a as nat + tree[nodes[1] as int].a as nat,
        new_depths[parent as int] as nat
            == mass::merged_depth(depths[nodes[0] as int] as nat, depths[nodes[1] as int] as nat),
        forall|index: int| 0 <= index < tree.len() && index != parent ==>
            #[trigger] new_tree[index].a == tree[index].a,
        forall|index: int| 0 <= index < depths.len() && index != parent ==>
            #[trigger] new_depths[index] == depths[index],
    ensures model::valid(nodes.skip(2).push(parent), new_tree, new_depths),
        model::records(nodes.skip(2).push(parent), new_tree, new_depths)
            == mass::merge_first(model::records(nodes, tree, depths)),
{
    let remaining = nodes.skip(2).push(parent);
    assert forall|index: int| 0 <= index < remaining.len() implies
        #[trigger] remaining[index] < new_tree.len() && remaining[index] < new_depths.len() by {
        if index < nodes.len() - 2 {
            assert(remaining[index] == nodes[index + 2]);
        } else {
            assert(remaining[index] == parent);
        }
    }
    let actual = model::records(remaining, new_tree, new_depths);
    let expected = mass::merge_first(model::records(nodes, tree, depths));
    assert forall|index: int| 0 <= index < actual.len() implies
        #[trigger] actual[index] == expected[index] by {
        if index < nodes.len() - 2 {
            let node = nodes[index + 2];
            assert(node != parent);
            assert(new_tree[node as int].a == tree[node as int].a);
            assert(new_depths[node as int] == depths[node as int]);
        }
    }
    assert(actual =~= expected);
}

pub(crate) proof fn removal_freshness(before: Seq<u32>, after: Seq<u32>, limit: nat)
    requires before.len() > 0, before.no_duplicates(),
        forall|index: int| 0 <= index < before.len() ==> #[trigger] before[index] < limit,
        after.to_multiset() == before.to_multiset().remove(before[0]),
    ensures after.no_duplicates(), !after.contains(before[0]),
        forall|index: int| 0 <= index < after.len() ==> #[trigger] after[index] < limit,
{
    broadcast use vstd::multiset::group_multiset_axioms;
    before.lemma_multiset_has_no_duplicates();
    assert(before.contains(before[0]));
    vstd::seq_lib::to_multiset_contains(before, before[0]);
    vstd::seq_lib::to_multiset_contains(after, before[0]);
    assert forall|value: u32| #[trigger] after.to_multiset().contains(value) implies
        after.to_multiset().count(value) == 1 by {
        assert(before.to_multiset().contains(value));
    }
    after.lemma_multiset_has_no_duplicates_conv();
    assert forall|index: int| 0 <= index < after.len() implies #[trigger] after[index] < limit by {
        assert(after.contains(after[index]));
        vstd::seq_lib::to_multiset_contains(after, after[index]);
        vstd::seq_lib::to_multiset_contains(before, after[index]);
        let source = choose|source: int| 0 <= source < before.len()
            && #[trigger] before[source] == after[index];
        assert(before[source] < limit);
    }
}

pub(crate) proof fn fresh_root(nodes: Seq<u32>, parent: u32)
    requires nodes.len() > 0, nodes.no_duplicates(),
        forall|index: int| 0 <= index < nodes.len() ==> #[trigger] nodes[index] < parent,
    ensures nodes.update(0, parent).no_duplicates(),
        nodes.update(0, parent).to_multiset() == nodes.to_multiset().remove(nodes[0]).insert(parent),
        forall|index: int| 0 <= index < nodes.len() ==> #[trigger] nodes.update(0, parent)[index] <= parent,
{
    vstd::seq_lib::to_multiset_update(nodes, 0, parent);
    let updated = nodes.update(0, parent);
    assert forall|left: int, right: int| 0 <= left < updated.len() && 0 <= right < updated.len()
        && left != right implies #[trigger] updated[left] != #[trigger] updated[right] by {
        if left == 0 {
            assert(nodes[right] < parent);
        } else if right == 0 {
            assert(nodes[left] < parent);
        } else {
            assert(nodes[left] != nodes[right]);
        }
    }
}

pub(crate) proof fn permutation_freshness(before: Seq<u32>, after: Seq<u32>, limit: nat)
    requires before.no_duplicates(), before.to_multiset() == after.to_multiset(),
        forall|index: int| 0 <= index < before.len() ==> #[trigger] before[index] < limit,
    ensures after.no_duplicates(),
        forall|index: int| 0 <= index < after.len() ==> #[trigger] after[index] < limit,
{
    before.lemma_multiset_has_no_duplicates();
    after.lemma_multiset_has_no_duplicates_conv();
    assert forall|index: int| 0 <= index < after.len() implies #[trigger] after[index] < limit by {
        assert(after.contains(after[index]));
        vstd::seq_lib::to_multiset_contains(after, after[index]);
        vstd::seq_lib::to_multiset_contains(before, after[index]);
        let source = choose|source: int| 0 <= source < before.len()
            && #[trigger] before[source] == after[index];
        assert(before[source] < limit);
    }
}

pub(crate) proof fn sift_ready(
    before: Seq<u32>, after: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>,
    new_tree: Seq<Value>, new_depths: Seq<u8>, used: nat, parent: u32,
)
    requires used >= 1, order::valid(before, tree, depths, used),
        order::ordered_from(before, tree, depths, used, 1),
        parent < tree.len(), parent < depths.len(),
        after.len() == before.len(), new_tree.len() == tree.len(), new_depths.len() == depths.len(),
        after[1] == parent,
        forall|index: int| 1 <= index <= used ==> #[trigger] before[index] != parent,
        forall|index: int| 2 <= index <= used ==> #[trigger] after[index] == before[index],
        forall|index: int| 0 <= index < tree.len() && index != parent ==>
            #[trigger] new_tree[index].a == tree[index].a,
        forall|index: int| 0 <= index < depths.len() && index != parent ==>
            #[trigger] new_depths[index] == depths[index],
    ensures order::valid(after, new_tree, new_depths, used),
        order::ordered_from(after, new_tree, new_depths, used, 2),
{
    reveal(order::ordered_from);
    assert forall|root: int, child: int| 2 <= root <= used
        && (child == 2 * root || child == 2 * root + 1) && child <= used implies
        #[trigger] order::slot(after, new_tree, new_depths, root)
            <= #[trigger] order::slot(after, new_tree, new_depths, child) by {
        assert(order::slot(before, tree, depths, root) <= order::slot(before, tree, depths, child));
        assert(before[root] != parent && before[child] != parent);
    }
}

}
