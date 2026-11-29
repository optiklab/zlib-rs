use crate::{
    encoder_heap_archive_specs as archive, encoder_heap_inventory_proofs as inventory_lemmas,
    encoder_heap_inventory_specs as inventory, encoder_heap_lengths_proofs as length_lemmas,
    encoder_heap_lengths_specs as lengths, encoder_tree_weight_specs as model, huffman_proofs,
    huffman_specs as huffman, Value,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn zero(nodes: Seq<u32>)
    ensures model::sum(nodes, |node: u32| 0int) == 0,
    decreases nodes.len(),
{
    if nodes.len() > 0 {
        zero(nodes.drop_last());
    }
}

pub(crate) proof fn extensional(
    nodes: Seq<u32>, left: spec_fn(u32) -> int, right: spec_fn(u32) -> int,
)
    requires forall|index: int| 0 <= index < nodes.len() ==>
        left(#[trigger] nodes[index]) == right(nodes[index]),
    ensures model::sum(nodes, left) == model::sum(nodes, right),
    decreases nodes.len(),
{
    if nodes.len() > 0 {
        extensional(nodes.drop_last(), left, right);
    }
}

pub(crate) proof fn concat(left: Seq<u32>, right: Seq<u32>, weight: spec_fn(u32) -> int)
    ensures model::sum(left + right, weight) == model::sum(left, weight) + model::sum(right, weight),
    decreases right.len(),
{
    if right.len() == 0 {
        assert(left + right =~= left);
    } else {
        assert((left + right).drop_last() =~= left + right.drop_last());
        concat(left, right.drop_last(), weight);
    }
}

pub(crate) proof fn remove(nodes: Seq<u32>, index: int, weight: spec_fn(u32) -> int)
    requires 0 <= index < nodes.len(),
    ensures model::sum(nodes, weight) == model::sum(nodes.remove(index), weight) + weight(nodes[index]),
    decreases nodes.len(),
{
    if index == nodes.len() - 1 {
        assert(nodes.remove(index) =~= nodes.drop_last());
    } else {
        assert(nodes.remove(index).drop_last() =~= nodes.drop_last().remove(index));
        assert(nodes.remove(index).last() == nodes.last());
        remove(nodes.drop_last(), index, weight);
    }
}

pub(crate) proof fn permutation(left: Seq<u32>, right: Seq<u32>, weight: spec_fn(u32) -> int)
    requires left.to_multiset() == right.to_multiset(),
    ensures model::sum(left, weight) == model::sum(right, weight),
    decreases right.len(),
{
    broadcast use vstd::multiset::group_multiset_axioms;
    if right.len() == 0 {
        vstd::seq_lib::to_multiset_len(left);
        vstd::seq_lib::to_multiset_len(right);
    } else {
        assert(right.contains(right.last()));
        vstd::seq_lib::to_multiset_contains(right, right.last());
        vstd::seq_lib::to_multiset_contains(left, right.last());
        let index = choose|index: int| 0 <= index < left.len() && #[trigger] left[index] == right.last();
        vstd::seq_lib::to_multiset_remove(left, index);
        vstd::seq_lib::to_multiset_remove(right, right.len() as int - 1);
        assert(right.remove(right.len() as int - 1) =~= right.drop_last());
        permutation(left.remove(index), right.drop_last(), weight);
        remove(left, index, weight);
    }
}

pub(crate) proof fn linear(
    nodes: Seq<u32>, left: spec_fn(u32) -> int, right: spec_fn(u32) -> int,
)
    ensures model::sum(nodes, |node: u32| left(node) + right(node))
        == model::sum(nodes, left) + model::sum(nodes, right),
    decreases nodes.len(),
{
    if nodes.len() > 0 {
        linear(nodes.drop_last(), left, right);
    }
}

pub(crate) proof fn monotone(
    nodes: Seq<u32>, left: spec_fn(u32) -> int, right: spec_fn(u32) -> int,
)
    requires forall|index: int| 0 <= index < nodes.len() ==>
        left(#[trigger] nodes[index]) <= right(nodes[index]),
    ensures model::sum(nodes, left) <= model::sum(nodes, right),
    decreases nodes.len(),
{
    if nodes.len() > 0 {
        monotone(nodes.drop_last(), left, right);
    }
}

pub(crate) proof fn single_parent(
    parents: Seq<u32>, wanted: u32, weight: int, selected: spec_fn(u32) -> int,
)
    requires parents.no_duplicates(), parents.contains(wanted),
        forall|parent: u32| #[trigger] selected(parent) == if parent == wanted { weight } else { 0int },
    ensures model::sum(parents, selected) == weight,
    decreases parents.len(),
{
    let prefix = parents.drop_last();
    if parents.last() == wanted {
        assert forall|index: int| 0 <= index < prefix.len() implies #[trigger] prefix[index] != wanted by {
            assert(prefix[index] == parents[index]);
            assert(parents[index] != parents[parents.len() as int - 1]);
        }
        extensional(prefix, selected, |parent: u32| 0int);
        zero(prefix);
    } else {
        let index = choose|index: int| 0 <= index < parents.len() && #[trigger] parents[index] == wanted;
        assert(index < parents.len() - 1);
        assert(prefix[index] == wanted);
        single_parent(prefix, wanted, weight, selected);
    }
}

pub(crate) proof fn partition(
    nodes: Seq<u32>, parents: Seq<u32>, parent_of: spec_fn(u32) -> u32, weight: spec_fn(u32) -> int,
)
    requires parents.no_duplicates(),
        forall|index: int| 0 <= index < nodes.len() ==> parents.contains(parent_of(#[trigger] nodes[index])),
    ensures model::sum(parents, |parent: u32| model::children(nodes, parent_of, weight, parent))
        == model::sum(nodes, weight),
    decreases nodes.len(),
{
    if nodes.len() == 0 {
        extensional(parents, |parent: u32| model::children(nodes, parent_of, weight, parent),
            |parent: u32| 0int);
        zero(parents);
    } else {
        let prefix = nodes.drop_last();
        let left = |parent: u32| model::children(prefix, parent_of, weight, parent);
        let right = |parent: u32| if parent_of(nodes.last()) == parent { weight(nodes.last()) } else { 0int };
        partition(prefix, parents, parent_of, weight);
        assert(model::sum(parents, left) == model::sum(prefix, weight));
        extensional(parents, |parent: u32| model::children(nodes, parent_of, weight, parent),
            |parent: u32| left(parent) + right(parent));
        linear(parents, left, right);
        single_parent(parents, parent_of(nodes.last()), weight(nodes.last()), right);
        assert(model::sum(parents, right) == weight(nodes.last()));
        assert(model::sum(parents, |parent: u32| model::children(nodes, parent_of, weight, parent))
            == model::sum(parents, left) + model::sum(parents, right));
    }
}

pub(crate) proof fn conservation(
    root: u32, nodes: Seq<u32>, leaves: Seq<u32>, parents: Seq<u32>,
    parent_of: spec_fn(u32) -> u32, weight: spec_fn(u32) -> int, extra: spec_fn(u32) -> int,
)
    requires parents.no_duplicates(),
        (seq![root] + nodes).to_multiset() == (leaves + parents).to_multiset(),
        forall|index: int| 0 <= index < nodes.len() ==> parents.contains(parent_of(#[trigger] nodes[index])),
        forall|index: int| 0 <= index < parents.len() ==>
            model::children(nodes, parent_of, weight, #[trigger] parents[index])
                == weight(parents[index]) + extra(parents[index]),
    ensures model::sum(leaves, weight) == weight(root) + model::sum(parents, extra),
{
    permutation(seq![root] + nodes, leaves + parents, weight);
    concat(seq![root], nodes, weight);
    concat(leaves, parents, weight);
    partition(nodes, parents, parent_of, weight);
    extensional(parents, |parent: u32| model::children(nodes, parent_of, weight, parent),
        |parent: u32| weight(parent) + extra(parent));
    linear(parents, weight, extra);
    reveal_with_fuel(model::sum, 2);
}

pub(crate) proof fn subconservation(
    root: u32, nodes: Seq<u32>, leaves: Seq<u32>, parents: Seq<u32>,
    parent_of: spec_fn(u32) -> u32, weight: spec_fn(u32) -> int,
)
    requires parents.no_duplicates(),
        (seq![root] + nodes).to_multiset() == (leaves + parents).to_multiset(),
        forall|index: int| 0 <= index < nodes.len() ==> parents.contains(parent_of(#[trigger] nodes[index])),
        forall|index: int| 0 <= index < parents.len() ==>
            model::children(nodes, parent_of, weight, #[trigger] parents[index]) <= weight(parents[index]),
    ensures model::sum(leaves, weight) <= weight(root),
{
    permutation(seq![root] + nodes, leaves + parents, weight);
    concat(seq![root], nodes, weight);
    concat(leaves, parents, weight);
    partition(nodes, parents, parent_of, weight);
    monotone(parents, |parent: u32| model::children(nodes, parent_of, weight, parent), weight);
    reveal_with_fuel(model::sum, 2);
}

pub(crate) proof fn uniform_children(
    nodes: Seq<u32>, tree: Seq<Value>, parent: u32, weight: spec_fn(u32) -> int, value: int,
)
    requires forall|index: int| 0 <= index < nodes.len() ==> #[trigger] nodes[index] < tree.len(),
        forall|index: int| 0 <= index < nodes.len() && tree[#[trigger] nodes[index] as int].b as u32 == parent
            ==> weight(nodes[index]) == value,
    ensures model::children(nodes, |node: u32| tree[node as int].b as u32, weight, parent)
        == archive::child_count(nodes, tree, parent) * value,
    decreases nodes.len(),
{
    if nodes.len() == 0 {
        assert(0int * value == 0) by (nonlinear_arith);
    } else {
        let prefix = nodes.drop_last();
        uniform_children(prefix, tree, parent, weight, value);
        if tree[nodes.last() as int].b as u32 == parent {
            let count = archive::child_count(prefix, tree, parent) as int;
            assert((count + 1) * value == count * value + value) by (nonlinear_arith);
        }
    }
}

pub(crate) proof fn clipped_split(distance: nat, limit: nat)
    ensures 2 * huffman::capacity((limit - lengths::clamp(distance + 1, limit)) as nat)
        == huffman::capacity((limit - lengths::clamp(distance, limit)) as nat)
            + if distance >= limit { 1int } else { 0int },
{
    if distance < limit {
        assert(huffman::capacity((limit - distance) as nat)
            == 2 * huffman::capacity((limit - distance - 1) as nat));
    }
}

pub(crate) proof fn short_split(distance: nat, limit: nat)
    ensures 2 * (if distance + 1 < limit {
            huffman::capacity((limit - distance - 1) as nat)
        } else { 0int }) <= (if distance < limit {
            huffman::capacity((limit - distance) as nat)
        } else { 0int }),
{
    if distance + 1 < limit {
        assert(huffman::capacity((limit - distance) as nat)
            == 2 * huffman::capacity((limit - distance - 1) as nat));
    } else if distance < limit {
        huffman_proofs::capacity_positive((limit - distance) as nat);
    }
}

pub(crate) proof fn parent_flow(
    heap: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, start: nat, root: u32,
    first: nat, parent: u32, limit: nat,
)
    requires archive::finished(heap, tree, depths, start, root),
        archive::binary(heap.subrange(start as int + 1, heap.len() as int), tree, first, root as nat + 1),
        first <= parent <= root,
    ensures model::children(heap.subrange(start as int + 1, heap.len() as int),
            |node: u32| tree[node as int].b as u32, |node: u32| model::clipped(tree, node, root, limit), parent)
                == model::clipped(tree, parent, root, limit) + model::excess(tree, parent, root, limit),
        model::children(heap.subrange(start as int + 1, heap.len() as int),
            |node: u32| tree[node as int].b as u32, |node: u32| model::short(tree, node, root, limit), parent)
                <= model::short(tree, parent, root, limit),
        model::children(heap.subrange(start as int + 1, heap.len() as int),
            |node: u32| tree[node as int].b as u32, |node: u32| model::overflowed(tree, node, root, limit), parent)
                == 2 * model::excess(tree, parent, root, limit),
{
    let nodes = heap.subrange(start as int + 1, heap.len() as int);
    let distance = lengths::distance(tree, parent, root);
    assert forall|index: int| 0 <= index < nodes.len() implies #[trigger] nodes[index] < tree.len() by {
        assert(nodes[index] == heap[start + 1 + index]);
    }
    assert forall|index: int| 0 <= index < nodes.len() && tree[#[trigger] nodes[index] as int].b as u32 == parent
        implies lengths::distance(tree, nodes[index], root) == distance + 1 by {
        assert(nodes[index] == heap[start + 1 + index]);
        length_lemmas::archived_distance(heap, tree, depths, start, root, start + 1 + index);
    }
    uniform_children(nodes, tree, parent, |node: u32| model::clipped(tree, node, root, limit),
        huffman::capacity((limit - lengths::clamp(distance + 1, limit)) as nat));
    uniform_children(nodes, tree, parent, |node: u32| model::short(tree, node, root, limit),
        if distance + 1 < limit { huffman::capacity((limit - distance - 1) as nat) } else { 0int });
    uniform_children(nodes, tree, parent, |node: u32| model::overflowed(tree, node, root, limit),
        if distance >= limit { 1int } else { 0int });
    clipped_split(distance, limit);
    short_split(distance, limit);
}

pub(crate) proof fn parent_range(first: nat, next: nat)
    requires first <= next <= 65536,
    ensures inventory::nodes(Seq::empty(), first, next).no_duplicates(),
        forall|index: int| 0 <= index < inventory::nodes(Seq::empty(), first, next).len() ==>
            first <= #[trigger] inventory::nodes(Seq::empty(), first, next)[index] < next,
        forall|value: u32| #[trigger] inventory::nodes(Seq::empty(), first, next).contains(value)
            <==> first <= value < next,
{
    let parents = inventory::nodes(Seq::empty(), first, next);
    assert forall|value: u32| #[trigger] parents.contains(value) <==> first <= value < next by {
        inventory_lemmas::membership(Seq::empty(), first, next, value);
    }
}

pub(crate) proof fn double(nodes: Seq<u32>, weight: spec_fn(u32) -> int)
    ensures model::sum(nodes, |node: u32| 2 * weight(node)) == 2 * model::sum(nodes, weight),
    decreases nodes.len(),
{
    if nodes.len() > 0 {
        double(nodes.drop_last(), weight);
    }
}

pub(crate) proof fn scale(nodes: Seq<u32>, weight: spec_fn(u32) -> int, factor: int)
    ensures model::sum(nodes, |node: u32| weight(node) * factor) == model::sum(nodes, weight) * factor,
    decreases nodes.len(),
{
    if nodes.len() > 0 {
        scale(nodes.drop_last(), weight, factor);
        let prefix = model::sum(nodes.drop_last(), weight);
        let last = weight(nodes.last());
        assert((prefix + last) * factor == prefix * factor + last * factor) by (nonlinear_arith);
    }
}

pub(crate) proof fn overflow_sum(
    tree: Seq<Value>, heap: Seq<u32>, start: nat, end: nat, root: u32, limit: nat,
)
    requires start <= end <= heap.len(),
    ensures model::sum(heap.subrange(start as int, end as int), |node: u32| model::overflowed(tree, node, root, limit))
        == lengths::overflows(tree, heap, start, end, root, limit),
    decreases end - start,
{
    if end > start {
        let nodes = heap.subrange(start as int, end as int);
        assert(nodes.drop_last() =~= heap.subrange(start as int, end as int - 1));
        overflow_sum(tree, heap, start, (end - 1) as nat, root, limit);
    }
}

pub(crate) proof fn tree_flow(
    heap: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, start: nat, root: u32,
    leaves: Seq<u32>, first: nat, limit: nat,
)
    requires archive::finished(heap, tree, depths, start, root), first <= root,
        archive::binary(heap.subrange(start as int + 1, heap.len() as int), tree, first, root as nat + 1),
        heap.subrange(start as int, heap.len() as int).to_multiset()
            == inventory::nodes(leaves, first, root as nat + 1).to_multiset(),
    ensures lengths::overflows(tree, heap, start + 1, heap.len(), root, limit)
            == 2 * (model::sum(leaves, |node: u32| model::clipped(tree, node, root, limit))
                - huffman::capacity(limit)),
        model::sum(leaves, |node: u32| model::short(tree, node, root, limit)) <= huffman::capacity(limit),
{
    let nodes = heap.subrange(start as int + 1, heap.len() as int);
    let parents = inventory::nodes(Seq::empty(), first, root as nat + 1);
    let parent_of = |node: u32| tree[node as int].b as u32;
    let clipped = |node: u32| model::clipped(tree, node, root, limit);
    let short = |node: u32| model::short(tree, node, root, limit);
    let excess = |node: u32| model::excess(tree, node, root, limit);
    let overflowed = |node: u32| model::overflowed(tree, node, root, limit);
    parent_range(first, root as nat + 1);
    assert(heap.subrange(start as int, heap.len() as int) =~= seq![root] + nodes);
    assert(inventory::nodes(leaves, first, root as nat + 1) =~= leaves + parents);
    assert forall|index: int| 0 <= index < nodes.len() implies parents.contains(parent_of(#[trigger] nodes[index])) by {
        assert(first <= tree[nodes[index] as int].b <= root);
    }
    assert forall|index: int| 0 <= index < parents.len() implies
        model::children(nodes, parent_of, clipped, #[trigger] parents[index]) == clipped(parents[index]) + excess(parents[index])
        && model::children(nodes, parent_of, short, parents[index]) <= short(parents[index])
        && model::children(nodes, parent_of, overflowed, parents[index]) == 2 * excess(parents[index]) by {
        parent_flow(heap, tree, depths, start, root, first, parents[index], limit);
    }
    conservation(root, nodes, leaves, parents, parent_of, clipped, excess);
    subconservation(root, nodes, leaves, parents, parent_of, short);
    partition(nodes, parents, parent_of, overflowed);
    extensional(parents, |parent: u32| model::children(nodes, parent_of, overflowed, parent),
        |parent: u32| 2 * excess(parent));
    double(parents, excess);
    overflow_sum(tree, heap, start + 1, heap.len(), root, limit);
}

pub(crate) proof fn leaf_levels(
    heap: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, start: nat, root: u32,
    leaves: Seq<u32>, first: nat, limit: nat,
)
    requires archive::finished(heap, tree, depths, start, root), first <= root, limit > 0,
        heap.subrange(start as int, heap.len() as int).to_multiset()
            == inventory::nodes(leaves, first, root as nat + 1).to_multiset(),
        forall|index: int| 0 <= index < leaves.len() ==> #[trigger] leaves[index] < first,
    ensures forall|index: int| 0 <= index < leaves.len() ==>
        1 <= lengths::clamp(lengths::distance(tree, #[trigger] leaves[index], root), limit) <= limit,
{
    broadcast use vstd::multiset::group_multiset_axioms;
    let nodes = heap.subrange(start as int, heap.len() as int);
    let inventory = inventory::nodes(leaves, first, root as nat + 1);
    assert forall|index: int| 0 <= index < leaves.len() implies
        1 <= lengths::clamp(lengths::distance(tree, #[trigger] leaves[index], root), limit) <= limit by {
        let leaf = leaves[index];
        assert(inventory[index] == leaf);
        assert(inventory.contains(leaf));
        vstd::seq_lib::to_multiset_contains(inventory, leaf);
        vstd::seq_lib::to_multiset_contains(nodes, leaf);
        let position = choose|position: int| 0 <= position < nodes.len() && #[trigger] nodes[position] == leaf;
        assert(heap[start + position] == leaf);
        length_lemmas::archived_distance(heap, tree, depths, start, root, start + position);
    }
}

}
