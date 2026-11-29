use crate::encoder_heap_mass_specs as model;
use vstd::prelude::*;

verus! {

pub(crate) proof fn parent_depth_strict(left: nat, right: nat)
    ensures left < model::merged_depth(left, right),
        right < model::merged_depth(left, right),
{
}

pub(crate) proof fn fibonacci_step(index: nat)
    ensures model::fibonacci(index + 2) == model::fibonacci(index + 1) + model::fibonacci(index),
        model::fibonacci(index) <= model::fibonacci(index + 1),
{
    reveal_with_fuel(model::fibonacci_pair, 3);
}

pub(crate) proof fn fibonacci_monotonic(lower: nat, upper: nat)
    requires lower <= upper,
    ensures model::fibonacci(lower) <= model::fibonacci(upper),
    decreases upper - lower,
{
    if lower < upper {
        fibonacci_monotonic(lower, (upper - 1) as nat);
        fibonacci_step((upper - 1) as nat);
    }
}

pub(crate) proof fn depth_bound(frequency: nat, depth: nat)
    requires frequency <= 65535, model::fibonacci(depth + 2) <= frequency,
    ensures depth <= 22,
{
    if depth > 22 {
        fibonacci_monotonic(25, depth + 2);
        assert(model::fibonacci(25) == 75025) by (compute);
    }
}

pub(crate) proof fn merge_depth(left_frequency: nat, left_depth: nat,
    right_frequency: nat, right_depth: nat)
    requires left_frequency + right_frequency <= 65535,
        model::fibonacci(left_depth + 2) <= left_frequency,
        model::fibonacci(right_depth + 2) <= right_frequency,
        model::fibonacci(left_depth + 1) <= right_frequency,
        model::fibonacci(right_depth + 1) <= left_frequency,
    ensures model::fibonacci(model::merged_depth(left_depth, right_depth) + 2)
            <= left_frequency + right_frequency,
        model::merged_depth(left_depth, right_depth) <= 22,
        model::fibonacci(model::merged_depth(left_depth, right_depth) + 1)
            <= if left_frequency >= right_frequency { left_frequency } else { right_frequency },
{
    if left_depth >= right_depth {
        fibonacci_step(left_depth + 1);
    } else {
        fibonacci_step(right_depth + 1);
    }
    depth_bound(left_frequency + right_frequency, model::merged_depth(left_depth, right_depth));
}

pub(crate) proof fn mass_concat(left: Seq<(nat, nat)>, right: Seq<(nat, nat)>)
    ensures model::mass(left + right) == model::mass(left) + model::mass(right),
    decreases right.len(),
{
    if right.len() == 0 {
        assert(left + right =~= left);
    } else {
        assert((left + right).drop_last() =~= left + right.drop_last());
        mass_concat(left, right.drop_last());
    }
}

pub(crate) proof fn mass_remove(nodes: Seq<(nat, nat)>, index: int)
    requires 0 <= index < nodes.len(),
    ensures model::mass(nodes.remove(index)) + nodes[index].0 == model::mass(nodes),
    decreases nodes.len(),
{
    if index == nodes.len() - 1 {
        assert(nodes.remove(index) =~= nodes.drop_last());
    } else {
        assert(nodes.remove(index).drop_last() =~= nodes.drop_last().remove(index));
        assert(nodes.remove(index).last() == nodes.last());
        mass_remove(nodes.drop_last(), index);
    }
}

proof fn transfer_member(left: Seq<(nat, nat)>, right: Seq<(nat, nat)>, value: (nat, nat))
    requires left.to_multiset() == right.to_multiset(), left.contains(value),
    ensures right.contains(value),
{
    vstd::seq_lib::to_multiset_contains(left, value);
    vstd::seq_lib::to_multiset_contains(right, value);
}

pub(crate) proof fn mass_permutation(left: Seq<(nat, nat)>, right: Seq<(nat, nat)>)
    requires left.to_multiset() == right.to_multiset(),
    ensures model::mass(left) == model::mass(right),
    decreases right.len(),
{
    if right.len() == 0 {
        vstd::seq_lib::to_multiset_len(left);
        vstd::seq_lib::to_multiset_len(right);
    } else {
        assert(right.contains(right.last()));
        transfer_member(right, left, right.last());
        let index = choose|index: int|
            0 <= index < left.len() && #[trigger] left[index] == right.last();
        vstd::seq_lib::to_multiset_remove(left, index);
        vstd::seq_lib::to_multiset_remove(right, right.len() as int - 1);
        assert(right.remove(right.len() as int - 1) =~= right.drop_last());
        mass_permutation(left.remove(index), right.drop_last());
        mass_remove(left, index);
    }
}

pub(crate) proof fn permute_forest(left: Seq<(nat, nat)>, right: Seq<(nat, nat)>)
    requires model::valid_forest(left), left.to_multiset() == right.to_multiset(),
    ensures model::valid_forest(right), model::mass(left) == model::mass(right),
{
    mass_permutation(left, right);
    assert forall|index: int| 0 <= index < right.len() implies
        model::fibonacci(#[trigger] right[index].1 + 2) <= right[index].0 by {
        assert(right.contains(right[index]));
        transfer_member(right, left, right[index]);
        let source = choose|source: int|
            0 <= source < left.len() && #[trigger] left[source] == right[index];
        assert(model::fibonacci(left[source].1 + 2) <= left[source].0);
    }
    assert forall|first: int, second: int| 0 <= first < right.len() && 0 <= second < right.len() implies
        model::fibonacci(#[trigger] right[first].1 + 1) <= #[trigger] right[second].0 by {
        assert(right.contains(right[first]) && right.contains(right[second]));
        transfer_member(right, left, right[first]);
        transfer_member(right, left, right[second]);
        let source_first = choose|index: int|
            0 <= index < left.len() && #[trigger] left[index] == right[first];
        let source_second = choose|index: int|
            0 <= index < left.len() && #[trigger] left[index] == right[second];
        assert(model::fibonacci(left[source_first].1 + 1) <= left[source_second].0);
    }
}

pub(crate) proof fn initialize_forest(nodes: Seq<(nat, nat)>)
    requires forall|index: int| 0 <= index < nodes.len() ==>
        #[trigger] nodes[index].0 > 0 && nodes[index].1 == 0,
    ensures model::valid_forest(nodes),
{
    assert(model::fibonacci(1) == 1 && model::fibonacci(2) == 1) by (compute);
    assert forall|index: int| 0 <= index < nodes.len() implies
        model::fibonacci(#[trigger] nodes[index].1 + 2) <= nodes[index].0 by {
        assert(nodes[index].0 > 0 && nodes[index].1 == 0);
    }
    assert forall|left: int, right: int| 0 <= left < nodes.len() && 0 <= right < nodes.len() implies
        model::fibonacci(#[trigger] nodes[left].1 + 1) <= #[trigger] nodes[right].0 by {
        assert(nodes[left].0 > 0 && nodes[left].1 == 0);
        assert(nodes[right].0 > 0);
    }
}

pub(crate) proof fn merge_forest(nodes: Seq<(nat, nat)>)
    requires nodes.len() >= 2, model::valid_forest(nodes), model::mass(nodes) <= 65535,
        forall|index: int| 2 <= index < nodes.len() ==>
            #[trigger] nodes[index].0 >= nodes[0].0 && nodes[index].0 >= nodes[1].0,
    ensures model::valid_forest(model::merge_first(nodes)),
        model::mass(model::merge_first(nodes)) == model::mass(nodes),
        model::merged_depth(nodes[0].1, nodes[1].1) <= 22,
        model::merge_first(nodes).len() == nodes.len() - 1,
{
    let remaining = nodes.skip(2);
    let merged = model::merge_first(nodes);
    assert(nodes =~= nodes.take(2) + remaining);
    mass_concat(nodes.take(2), remaining);
    assert(nodes.take(2).drop_last() =~= seq![nodes[0]]);
    reveal_with_fuel(model::mass, 3);
    assert(model::mass(nodes.take(2)) == nodes[0].0 + nodes[1].0);
    merge_depth(nodes[0].0, nodes[0].1, nodes[1].0, nodes[1].1);
    assert(merged.len() == nodes.len() - 1);
    assert(merged.drop_last() =~= remaining);
    assert forall|index: int| 0 <= index < merged.len() implies
        model::fibonacci(#[trigger] merged[index].1 + 2) <= merged[index].0 by {
        if index < remaining.len() {
            assert(merged[index] == nodes[index + 2]);
            assert(model::fibonacci(nodes[index + 2].1 + 2) <= nodes[index + 2].0);
        }
    }
    assert forall|left: int, right: int| 0 <= left < merged.len() && 0 <= right < merged.len() implies
        model::fibonacci(#[trigger] merged[left].1 + 1) <= #[trigger] merged[right].0 by {
        if left < remaining.len() {
            assert(merged[left] == nodes[left + 2]);
            if right < remaining.len() {
                assert(merged[right] == nodes[right + 2]);
                assert(model::fibonacci(nodes[left + 2].1 + 1) <= nodes[right + 2].0);
            } else {
                assert(model::fibonacci(nodes[left + 2].1 + 1) <= nodes[0].0);
            }
        } else if right < remaining.len() {
            assert(merged[right] == nodes[right + 2]);
            assert(nodes[right + 2].0 >= nodes[0].0 && nodes[right + 2].0 >= nodes[1].0);
        }
    }
}

}
