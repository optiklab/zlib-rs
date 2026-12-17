use crate::{
    encoder_heap_inventory_specs as inventory, encoder_heap_mass_specs as mass,
    encoder_heap_order_specs as order, encoder_heap_preparation_specs as preparation,
    encoder_heap_projection_specs as projection, Value,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn frequency_frame(before: Seq<Value>, after: Seq<Value>, maximum: int, steps: nat, node: int)
    requires 0 <= node < before.len(), node < after.len(), before[node].a == after[node].a,
    ensures preparation::frequency(before, maximum, steps, node) == preparation::frequency(after, maximum, steps, node),
    decreases steps,
{
    if steps > 0 {
        frequency_frame(before, after, maximum, (steps - 1) as nat, node);
    }
}

pub(crate) proof fn zero_origin(tree: Seq<Value>, maximum: int, steps: nat, node: int)
    requires 0 <= node < tree.len(), preparation::frequency(tree, maximum, steps, node) == 0,
    ensures tree[node].a == 0,
    decreases steps,
{
    if steps > 0 {
        zero_origin(tree, maximum, (steps - 1) as nat, node);
    }
}

pub(crate) proof fn inventory_permutation(left: Seq<u32>, right: Seq<u32>, first: nat, end: nat)
    requires first <= end <= 65536, left.to_multiset() == right.to_multiset(),
    ensures inventory::nodes(left, first, end).to_multiset() == inventory::nodes(right, first, end).to_multiset(),
{
    let parents = inventory::nodes(Seq::empty(), first, end);
    assert(inventory::nodes(left, first, end) =~= left + parents);
    assert(inventory::nodes(right, first, end) =~= right + parents);
    vstd::seq_lib::lemma_multiset_commutative(left, parents);
    vstd::seq_lib::lemma_multiset_commutative(right, parents);
}

pub(crate) proof fn widen(
    heap: Seq<u32>, prefix: Seq<Value>, tree: Seq<Value>, depths: Seq<u8>, used: nat,
)
    requires prefix.len() <= tree.len(), order::valid(heap, prefix, depths, used),
        order::ordered_from(heap, prefix, depths, used, 1),
        forall|index: int| 0 <= index < prefix.len() ==> #[trigger] prefix[index].a == tree[index].a,
        mass::valid_forest(projection::records(heap.subrange(1, used as int + 1), prefix, depths)),
    ensures order::valid(heap, tree, depths, used), order::ordered_from(heap, tree, depths, used, 1),
        mass::valid_forest(projection::records(heap.subrange(1, used as int + 1), tree, depths)),
        projection::records(heap.subrange(1, used as int + 1), tree, depths)
            == projection::records(heap.subrange(1, used as int + 1), prefix, depths),
{
    let nodes = heap.subrange(1, used as int + 1);
    assert(projection::records(nodes, tree, depths) =~= projection::records(nodes, prefix, depths)) by {
        assert forall|index: int| 0 <= index < nodes.len() implies #[trigger] nodes[index] < prefix.len() by {
            assert(nodes[index] == heap[index + 1]);
        }
    }
    reveal(order::ordered_from);
    assert forall|parent: int, child: int| 1 <= parent <= used
        && (child == 2 * parent || child == 2 * parent + 1) && child <= used implies
        #[trigger] order::slot(heap, tree, depths, parent) <= #[trigger] order::slot(heap, tree, depths, child) by {
        assert(order::slot(heap, tree, depths, parent) == order::slot(heap, prefix, depths, parent));
        assert(order::slot(heap, tree, depths, child) == order::slot(heap, prefix, depths, child));
    }
}

}
