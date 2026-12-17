use crate::{encoder_heap_order_specs as model, Value};
use vstd::prelude::*;

verus! {

pub(crate) proof fn move_hole(values: Seq<u32>, hole: int, child: int, value: u32)
    requires 0 <= hole < values.len(), 0 <= child < values.len(), hole != child,
    ensures values.update(hole, values[child]).update(child, value).to_multiset()
        == values.update(hole, value).to_multiset(),
{
    broadcast use vstd::multiset::group_multiset_axioms;
    vstd::seq_lib::to_multiset_update(values, hole, values[child]);
    vstd::seq_lib::to_multiset_update(values.update(hole, values[child]), child, value);
    vstd::seq_lib::to_multiset_update(values, hole, value);
    assert(values.contains(values[hole]));
    vstd::seq_lib::to_multiset_contains(values, values[hole]);
    vstd::assert_multisets_equal!(
        values.update(hole, values[child]).update(child, value).to_multiset(),
        values.update(hole, value).to_multiset()
    );
}

pub(crate) proof fn priority_order(left_frequency: u16, left_depth: u8,
    right_frequency: u16, right_depth: u8)
    ensures (model::priority(left_frequency, left_depth)
        <= model::priority(right_frequency, right_depth))
        == (left_frequency < right_frequency
            || (left_frequency == right_frequency && left_depth <= right_depth)),
{
}

pub(crate) proof fn root_key_minimum(
    heap: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, used: nat, index: int,
)
    requires model::valid(heap, tree, depths, used), 1 <= index <= used,
        model::ordered_from(heap, tree, depths, used, 1),
    ensures model::slot(heap, tree, depths, 1) <= model::slot(heap, tree, depths, index),
    decreases index,
{
    reveal(model::ordered_from);
    if index > 1 {
        let parent = index / 2;
        assert(1 <= parent < index);
        assert(index == 2 * parent || index == 2 * parent + 1);
        root_key_minimum(heap, tree, depths, used, parent);
        assert(model::slot(heap, tree, depths, parent) <= model::slot(heap, tree, depths, index));
    }
}

pub(crate) proof fn weaken_order(
    heap: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, used: nat, root: nat, next_root: nat,
)
    requires root <= next_root, model::ordered_from(heap, tree, depths, used, root),
    ensures model::ordered_from(heap, tree, depths, used, next_root),
{
    reveal(model::ordered_from);
}

pub(crate) proof fn root_minimum(
    heap: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, used: nat, index: int,
)
    requires model::valid(heap, tree, depths, used), 1 <= index <= used,
        model::ordered_from(heap, tree, depths, used, 1),
    ensures tree[heap[1] as int].a < tree[heap[index] as int].a
        || (tree[heap[1] as int].a == tree[heap[index] as int].a
            && depths[heap[1] as int] <= depths[heap[index] as int]),
{
    root_key_minimum(heap, tree, depths, used, index);
    priority_order(tree[heap[1] as int].a, depths[heap[1] as int],
        tree[heap[index] as int].a, depths[heap[index] as int]);
}

pub(crate) proof fn promote_child(
    before: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>,
    used: nat, root: nat, hole: int, child: int,
)
    requires model::valid(before, tree, depths, used),
        1 <= root <= hole <= used,
        child <= used, child == 2 * hole || child == 2 * hole + 1,
        model::ordered_from(before, tree, depths, used, root + 1),
        hole > root ==> model::ordered_from(before, tree, depths, used, root),
        forall|other: int| 2 * hole <= other <= 2 * hole + 1 && other <= used ==>
            model::slot(before, tree, depths, child) <= #[trigger] model::slot(before, tree, depths, other),
    ensures model::valid(before.update(hole, before[child]), tree, depths, used),
        model::ordered_from(before.update(hole, before[child]), tree, depths, used, root),
{
    reveal(model::ordered_from);
    let after = before.update(hole, before[child]);
    assert forall|parent: int, next: int| root <= parent <= used
        && (next == 2 * parent || next == 2 * parent + 1) && next <= used implies
        #[trigger] model::slot(after, tree, depths, parent)
            <= #[trigger] model::slot(after, tree, depths, next) by {
        if parent == hole {
            assert(next != hole);
            assert(model::slot(before, tree, depths, child) <= model::slot(before, tree, depths, next));
        } else if next == hole {
            assert(hole > root);
            assert(model::slot(before, tree, depths, parent) <= model::slot(before, tree, depths, hole));
            assert(model::slot(before, tree, depths, hole) <= model::slot(before, tree, depths, child));
        } else {
            assert(parent > root || hole > root);
            assert(model::slot(before, tree, depths, parent) <= model::slot(before, tree, depths, next));
        }
    }
}

pub(crate) proof fn restore_value(
    before: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>,
    used: nat, root: nat, hole: int, value: u32,
)
    requires model::valid(before, tree, depths, used),
        value < tree.len(), value < depths.len(), 1 <= root <= hole <= used,
        model::ordered_from(before, tree, depths, used, root + 1),
        hole > root ==> model::ordered_from(before, tree, depths, used, root),
        model::slot(before, tree, depths, hole) <= model::priority(tree[value as int].a, depths[value as int]),
        forall|child: int| 2 * hole <= child <= 2 * hole + 1 && child <= used ==>
            model::priority(tree[value as int].a, depths[value as int])
                <= #[trigger] model::slot(before, tree, depths, child),
    ensures model::valid(before.update(hole, value), tree, depths, used),
        model::ordered_from(before.update(hole, value), tree, depths, used, root),
{
    reveal(model::ordered_from);
    let after = before.update(hole, value);
    assert forall|parent: int, child: int| root <= parent <= used
        && (child == 2 * parent || child == 2 * parent + 1) && child <= used implies
        #[trigger] model::slot(after, tree, depths, parent)
            <= #[trigger] model::slot(after, tree, depths, child) by {
        if parent == hole {
            assert(child != hole);
            assert(model::priority(tree[value as int].a, depths[value as int])
                <= model::slot(before, tree, depths, child));
        } else if child == hole {
            assert(hole > root);
            assert(model::slot(before, tree, depths, parent) <= model::slot(before, tree, depths, hole));
        } else {
            assert(parent > root || hole > root);
            assert(model::slot(before, tree, depths, parent) <= model::slot(before, tree, depths, child));
        }
    }
}

}
