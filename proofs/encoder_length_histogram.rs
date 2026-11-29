use crate::{
    encoder_heap_archive_specs as archive, encoder_heap_inventory_specs as inventory,
    encoder_heap_lengths_specs as lengths, encoder_length_balance_specs as balance,
    encoder_length_histogram_specs as model, encoder_tree_weight_proofs as weights,
    encoder_tree_weight_specs as weight_model, huffman_specs as huffman, Value,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn prefix(
    nodes: Seq<u32>, level: spec_fn(u32) -> nat, counts: Seq<u16>, end: nat, maximum: nat,
)
    requires model::histogram(nodes, level, counts), end <= maximum <= 15,
    ensures balance::count(counts, end) == weight_model::sum(nodes,
            |node: u32| if 1 <= level(node) <= end { 1int } else { 0int }),
        balance::weight(counts, end, maximum) == weight_model::sum(nodes,
            |node: u32| if 1 <= level(node) <= end {
                huffman::capacity((maximum - level(node)) as nat)
            } else { 0int }),
    decreases end,
{
    if end == 0 {
        weights::zero(nodes);
        weights::extensional(nodes,
            |node: u32| if 1 <= level(node) <= end { 1int } else { 0int },
            |node: u32| 0int);
        weights::extensional(nodes,
            |node: u32| if 1 <= level(node) <= end {
                huffman::capacity((maximum - level(node)) as nat)
            } else { 0int }, |node: u32| 0int);
    } else {
        prefix(nodes, level, counts, (end - 1) as nat, maximum);
        let selected = model::selected(level, end);
        let counted = |node: u32| if 1 <= level(node) <= (end - 1) as nat { 1int } else { 0int };
        let weighted = |node: u32| if 1 <= level(node) <= (end - 1) as nat {
            huffman::capacity((maximum - level(node)) as nat)
        } else { 0int };
        let capacity = huffman::capacity((maximum - end) as nat);
        assert(counts[end as int] == model::bucket(nodes, level, end));
        assert(counts[end as int] == weight_model::sum(nodes, selected));
        assert(balance::count(counts, (end - 1) as nat) == weight_model::sum(nodes, counted));
        assert(balance::weight(counts, (end - 1) as nat, maximum) == weight_model::sum(nodes, weighted));
        weights::linear(nodes, counted, selected);
        weights::extensional(nodes,
            |node: u32| if 1 <= level(node) <= end { 1int } else { 0int },
            |node: u32| counted(node) + selected(node));
        weights::scale(nodes, selected, capacity);
        let scaled = |node: u32| selected(node) * capacity;
        assert(weight_model::sum(nodes, scaled) == counts[end as int] * capacity);
        weights::linear(nodes, weighted, scaled);
        weights::extensional(nodes,
            |node: u32| if 1 <= level(node) <= end {
                huffman::capacity((maximum - level(node)) as nat)
            } else { 0int },
            |node: u32| weighted(node) + scaled(node));
    }
}

pub(crate) proof fn unit(nodes: Seq<u32>)
    ensures weight_model::sum(nodes, |node: u32| 1int) == nodes.len(),
    decreases nodes.len(),
{
    if nodes.len() > 0 {
        unit(nodes.drop_last());
    }
}

pub(crate) proof fn totals(
    nodes: Seq<u32>, level: spec_fn(u32) -> nat, counts: Seq<u16>, maximum: nat,
)
    requires model::histogram(nodes, level, counts), 1 <= maximum <= 15,
        forall|index: int| 0 <= index < nodes.len() ==> 1 <= level(#[trigger] nodes[index]) <= maximum,
    ensures balance::count(counts, maximum) == nodes.len(),
        balance::weight(counts, maximum, maximum) == weight_model::sum(nodes,
            |node: u32| huffman::capacity((maximum - level(node)) as nat)),
        balance::weight(counts, (maximum - 1) as nat, maximum) == weight_model::sum(nodes,
            |node: u32| if level(node) < maximum {
                huffman::capacity((maximum - level(node)) as nat)
            } else { 0int }),
        counts[0] == 0,
        forall|bits: int| maximum < bits < 16 ==> #[trigger] counts[bits] == 0,
{
    prefix(nodes, level, counts, maximum, maximum);
    prefix(nodes, level, counts, (maximum - 1) as nat, maximum);
    weights::extensional(nodes,
        |node: u32| if 1 <= level(node) <= maximum { 1int } else { 0int }, |node: u32| 1int);
    unit(nodes);
    weights::extensional(nodes,
        |node: u32| if 1 <= level(node) <= maximum {
            huffman::capacity((maximum - level(node)) as nat)
        } else { 0int },
        |node: u32| huffman::capacity((maximum - level(node)) as nat));
    weights::extensional(nodes,
        |node: u32| if 1 <= level(node) <= (maximum - 1) as nat {
            huffman::capacity((maximum - level(node)) as nat)
        } else { 0int },
        |node: u32| if level(node) < maximum {
            huffman::capacity((maximum - level(node)) as nat)
        } else { 0int });
    weights::zero(nodes);
    assert(counts[0] == model::bucket(nodes, level, 0));
    weights::extensional(nodes, model::selected(level, 0),
        |node: u32| 0int);
    assert(model::bucket(nodes, level, 0) == 0);
    assert forall|bits: int| maximum < bits < 16 implies #[trigger] counts[bits] == 0 by {
        weights::extensional(nodes, model::selected(level, bits as nat),
            |node: u32| 0int);
    }
}

pub(crate) proof fn tree_totals(
    heap: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, start: nat, root: u32,
    leaves: Seq<u32>, first: nat, maximum: nat, counts: Seq<u16>,
)
    requires archive::finished(heap, tree, depths, start, root), first <= root, 1 <= maximum <= 15,
        archive::binary(heap.subrange(start as int + 1, heap.len() as int), tree, first, root as nat + 1),
        heap.subrange(start as int, heap.len() as int).to_multiset()
            == inventory::nodes(leaves, first, root as nat + 1).to_multiset(),
        forall|index: int| 0 <= index < leaves.len() ==> #[trigger] leaves[index] < first,
        model::histogram(leaves, model::levels(tree, root, maximum), counts),
    ensures balance::count(counts, maximum) == leaves.len(),
        lengths::overflows(tree, heap, start + 1, heap.len(), root, maximum)
            == 2 * (balance::weight(counts, maximum, maximum) - huffman::capacity(maximum)),
        balance::weight(counts, (maximum - 1) as nat, maximum) <= huffman::capacity(maximum),
        counts[0] == 0,
        forall|bits: int| maximum < bits < 16 ==> #[trigger] counts[bits] == 0,
{
    let level = model::levels(tree, root, maximum);
    weights::leaf_levels(heap, tree, depths, start, root, leaves, first, maximum);
    weights::tree_flow(heap, tree, depths, start, root, leaves, first, maximum);
    totals(leaves, level, counts, maximum);
    weights::extensional(leaves,
        |node: u32| huffman::capacity((maximum - level(node)) as nat),
        |node: u32| weight_model::clipped(tree, node, root, maximum));
    weights::extensional(leaves,
        |node: u32| if level(node) < maximum {
            huffman::capacity((maximum - level(node)) as nat)
        } else { 0int },
        |node: u32| weight_model::short(tree, node, root, maximum));
}

pub(crate) proof fn empty(counts: Seq<u16>, level: spec_fn(u32) -> nat)
    requires counts.len() == 16,
        forall|bits: int| 0 <= bits < 16 ==> #[trigger] counts[bits] == 0,
    ensures model::histogram(Seq::empty(), level, counts),
{
}

pub(crate) proof fn append_bucket(nodes: Seq<u32>, level: spec_fn(u32) -> nat, node: u32, bits: nat)
    ensures model::bucket(nodes.push(node), level, bits) == model::bucket(nodes, level, bits)
        + if level(node) == bits { 1int } else { 0int },
{
    assert(nodes.push(node).drop_last() =~= nodes);
}

pub(crate) proof fn advance(
    nodes: Seq<u32>, level: spec_fn(u32) -> nat, node: u32, before: Seq<u16>, after: Seq<u16>,
)
    requires model::histogram(nodes, level, before), level(node) < 16, after.len() == 16,
        after[level(node) as int] == before[level(node) as int] + 1,
        forall|bits: int| 0 <= bits < 16 && bits != level(node) ==>
            #[trigger] after[bits] == before[bits],
    ensures model::histogram(nodes.push(node), level, after),
{
    assert forall|bits: int| 0 <= bits < 16 implies
        #[trigger] after[bits] == model::bucket(nodes.push(node), level, bits as nat) by {
        append_bucket(nodes, level, node, bits as nat);
    }
}

pub(crate) proof fn skip(
    nodes: Seq<u32>, level: spec_fn(u32) -> nat, node: u32, counts: Seq<u16>,
)
    requires model::histogram(nodes, level, counts), level(node) >= 16,
    ensures model::histogram(nodes.push(node), level, counts),
{
    assert forall|bits: int| 0 <= bits < 16 implies
        #[trigger] counts[bits] == model::bucket(nodes.push(node), level, bits as nat) by {
        append_bucket(nodes, level, node, bits as nat);
    }
}

pub(crate) proof fn leaf_histogram(
    heap: Seq<u32>, tree: Seq<Value>, start: nat, root: u32,
    leaves: Seq<u32>, first: nat, maximum: nat, max_code: nat, counts: Seq<u16>,
)
    requires start < heap.len(), heap[start as int] == root, max_code < first <= root,
        root < 65536,
        heap.subrange(start as int, heap.len() as int).to_multiset()
            == inventory::nodes(leaves, first, root as nat + 1).to_multiset(),
        forall|index: int| 0 <= index < leaves.len() ==> #[trigger] leaves[index] <= max_code,
        model::histogram(heap.subrange(start as int + 1, heap.len() as int),
            model::observed(tree, root, maximum, max_code), counts),
    ensures model::histogram(leaves, model::levels(tree, root, maximum), counts),
{
    let nodes = heap.subrange(start as int + 1, heap.len() as int);
    let parents = inventory::nodes(Seq::empty(), first, root as nat + 1);
    let observed = model::observed(tree, root, maximum, max_code);
    let level = model::levels(tree, root, maximum);
    weights::parent_range(first, root as nat + 1);
    assert(heap.subrange(start as int, heap.len() as int) =~= seq![root] + nodes);
    assert(inventory::nodes(leaves, first, root as nat + 1) =~= leaves + parents);
    assert forall|bits: int| 0 <= bits < 16 implies
        #[trigger] counts[bits] == model::bucket(leaves, level, bits as nat) by {
        let selected = model::selected(observed, bits as nat);
        weights::permutation(seq![root] + nodes, leaves + parents, selected);
        weights::concat(seq![root], nodes, selected);
        weights::concat(leaves, parents, selected);
        weights::extensional(parents, selected, |node: u32| 0int);
        weights::zero(parents);
        weights::extensional(leaves, selected, model::selected(level, bits as nat));
        reveal_with_fuel(weight_model::sum, 2);
    }
}

}
