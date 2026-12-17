use crate::{
    encoder_heap_archive_specs as archive, encoder_heap_inventory_specs as inventory,
    encoder_heap_lengths_proofs as length_lemmas, encoder_heap_lengths_specs as lengths,
    encoder_length_balance_specs as balance, encoder_length_histogram_proofs as histogram_lemmas,
    encoder_length_histogram_specs as histogram, encoder_tree_weight_proofs as weights,
    encoder_tree_weight_specs as model, huffman_specs as huffman, Value,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn overflow_witness(
    tree: Seq<Value>, heap: Seq<u32>, start: nat, end: nat, root: u32, limit: nat,
) -> (position: nat)
    requires start <= end <= heap.len(), lengths::overflows(tree, heap, start, end, root, limit) > 0,
    ensures start <= position < end, lengths::distance(tree, heap[position as int], root) > limit,
    decreases end - start,
{
    if lengths::distance(tree, heap[end as int - 1], root) > limit {
        (end - 1) as nat
    } else {
        overflow_witness(tree, heap, start, (end - 1) as nat, root, limit)
    }
}

pub(crate) proof fn cut_parent(
    heap: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, start: nat, root: u32,
    first: nat, limit: nat, position: nat,
) -> (parent: u32)
    requires archive::finished(heap, tree, depths, start, root),
        archive::binary(heap.subrange(start as int + 1, heap.len() as int), tree, first, root as nat + 1),
        start <= position < heap.len(), limit > 0,
        lengths::distance(tree, heap[position as int], root) >= limit,
    ensures first <= parent <= root, lengths::distance(tree, parent, root) + 1 == limit,
    decreases position - start,
{
    let node = heap[position as int];
    assert(position > start);
    let nodes = heap.subrange(start as int + 1, heap.len() as int);
    assert(nodes[position - start - 1] == node);
    let parent = tree[node as int].b as u32;
    assert(lengths::distance(tree, node, root) == lengths::distance(tree, parent, root) + 1);
    if lengths::distance(tree, parent, root) + 1 == limit {
        parent
    } else {
        let earlier = heap.subrange(start as int, position as int);
        let index = choose|index: int| 0 <= index < earlier.len() && #[trigger] earlier[index] == parent;
        assert(heap[start + index] == parent);
        cut_parent(heap, tree, depths, start, root, first, limit, (start + index) as nat)
    }
}

pub(crate) proof fn parent_deficit(
    heap: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, start: nat, root: u32,
    first: nat, parent: u32, limit: nat,
)
    requires archive::finished(heap, tree, depths, start, root),
        archive::binary(heap.subrange(start as int + 1, heap.len() as int), tree, first, root as nat + 1),
        first <= parent <= root,
    ensures model::children(heap.subrange(start as int + 1, heap.len() as int),
        |node: u32| tree[node as int].b as u32, |node: u32| model::short(tree, node, root, limit), parent)
        == model::short(tree, parent, root, limit)
            + if lengths::distance(tree, parent, root) + 1 == limit { -2int } else { 0int },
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
    weights::uniform_children(nodes, tree, parent, |node: u32| model::short(tree, node, root, limit),
        if distance + 1 < limit { huffman::capacity((limit - distance - 1) as nat) } else { 0int });
    if distance + 1 < limit {
        assert(huffman::capacity((limit - distance) as nat) == 2 * huffman::capacity((limit - distance - 1) as nat));
    } else if distance + 1 == limit {
        assert(huffman::capacity(1) == 2) by(compute);
    }
}

pub(crate) proof fn strict_short(
    heap: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, start: nat, root: u32,
    leaves: Seq<u32>, first: nat, limit: nat, position: nat,
)
    requires archive::finished(heap, tree, depths, start, root), first <= root, limit > 0,
        archive::binary(heap.subrange(start as int + 1, heap.len() as int), tree, first, root as nat + 1),
        heap.subrange(start as int, heap.len() as int).to_multiset()
            == inventory::nodes(leaves, first, root as nat + 1).to_multiset(),
        start <= position < heap.len(), lengths::distance(tree, heap[position as int], root) >= limit,
    ensures model::sum(leaves, |node: u32| model::short(tree, node, root, limit)) < huffman::capacity(limit),
{
    let nodes = heap.subrange(start as int + 1, heap.len() as int);
    let parents = inventory::nodes(Seq::empty(), first, root as nat + 1);
    let parent_of = |node: u32| tree[node as int].b as u32;
    let short = |node: u32| model::short(tree, node, root, limit);
    let deficit = |node: u32| if lengths::distance(tree, node, root) + 1 == limit { -2int } else { 0int };
    weights::parent_range(first, root as nat + 1);
    assert(heap.subrange(start as int, heap.len() as int) =~= seq![root] + nodes);
    assert(inventory::nodes(leaves, first, root as nat + 1) =~= leaves + parents);
    assert forall|index: int| 0 <= index < nodes.len() implies parents.contains(parent_of(#[trigger] nodes[index])) by {
        assert(first <= tree[nodes[index] as int].b <= root);
    }
    assert forall|index: int| 0 <= index < parents.len() implies
        model::children(nodes, parent_of, short, #[trigger] parents[index])
            == short(parents[index]) + deficit(parents[index]) by {
        parent_deficit(heap, tree, depths, start, root, first, parents[index], limit);
    }
    weights::conservation(root, nodes, leaves, parents, parent_of, short, deficit);
    let cut = cut_parent(heap, tree, depths, start, root, first, limit, position);
    assert(parents.contains(cut));
    let index = choose|index: int| 0 <= index < parents.len() && #[trigger] parents[index] == cut;
    weights::remove(parents, index, deficit);
    weights::monotone(parents.remove(index), deficit, |node: u32| 0int);
    weights::zero(parents.remove(index));
    assert(deficit(cut) == -2);
    assert(lengths::distance(tree, root, root) == 0);
}

pub(crate) proof fn prepare(
    heap: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, start: nat, root: u32,
    leaves: Seq<u32>, first: nat, maximum: nat, max_code: nat, counts: Seq<u16>,
)
    requires archive::finished(heap, tree, depths, start, root),
        archive::binary(heap.subrange(start as int + 1, heap.len() as int), tree, first, root as nat + 1),
        heap.subrange(start as int, heap.len() as int).to_multiset()
            == inventory::nodes(leaves, first, root as nat + 1).to_multiset(),
        forall|index: int| 0 <= index < leaves.len() ==> #[trigger] leaves[index] <= max_code,
        max_code < first <= root, max_code < 288, 1 <= maximum <= 15,
        histogram::histogram(heap.subrange(start as int + 1, heap.len() as int),
            histogram::observed(tree, root, maximum, max_code), counts),
        lengths::overflows(tree, heap, start + 1, heap.len(), root, maximum) > 0,
    ensures balance::weight(counts, (maximum - 1) as nat, maximum) < huffman::capacity(maximum),
{
    histogram_lemmas::leaf_histogram(heap, tree, start, root, leaves, first, maximum, max_code, counts);
    weights::leaf_levels(heap, tree, depths, start, root, leaves, first, maximum);
    let level = histogram::levels(tree, root, maximum);
    histogram_lemmas::totals(leaves, level, counts, maximum);
    weights::extensional(leaves,
        |node: u32| if level(node) < maximum {
            huffman::capacity((maximum - level(node)) as nat)
        } else { 0int },
        |node: u32| model::short(tree, node, root, maximum));
    let position = overflow_witness(tree, heap, start + 1, heap.len(), root, maximum);
    strict_short(heap, tree, depths, start, root, leaves, first, maximum, position);
}

}
