use crate::{
    encoder_heap_initial_proofs as initial, encoder_heap_inventory_specs as inventory,
    encoder_heap_lengths_specs as lengths, encoder_heap_proofs as heap_lemmas,
    encoder_heap_specs as heap_model, encoder_length_balance_specs as balance,
    encoder_length_entry_specs as selection, encoder_length_histogram_proofs as histogram_lemmas,
    encoder_length_histogram_specs as histogram, encoder_length_reassign_proofs as reassign_lemmas,
    encoder_length_reassign_specs as reassign, encoder_tree_specs as tree_model,
    encoder_tree_weight_proofs as weights, encoder_tree_weight_specs as weight_model,
    huffman_proofs as huffman_lemmas, huffman_specs as huffman, Value,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn unused_leaf_frame(
    original: Seq<Value>, generated: Seq<Value>, after: Seq<Value>, heap: Seq<u32>,
    start: nat, first: nat, root: u32, max_code: nat, maximum: nat,
)
    requires start < heap.len(), max_code < first <= root < 65536,
        max_code < original.len(), max_code < 288,
        heap.subrange(start as int, heap.len() as int).to_multiset()
            == inventory::nodes(heap_model::selected(original, max_code + 1),
                first, root as nat + 1).to_multiset(),
        lengths::prefix(original, generated, heap, start, heap.len(), root, maximum),
        reassign::untouched(generated, after, heap, start + 1, max_code),
    ensures forall|node: int| max_code < node < first && node < original.len() ==>
        #[trigger] after[node].b == original[node].b,
{
    broadcast use vstd::multiset::group_multiset_axioms;
    let selected = heap_model::selected(original, max_code + 1);
    let archived = heap.subrange(start as int, heap.len() as int);
    let nodes = inventory::nodes(selected, first, root as nat + 1);
    heap_lemmas::selected_bounds(original, max_code + 1);
    assert forall|node: int| max_code < node < first && node < original.len() implies
        #[trigger] after[node].b == original[node].b by {
        assert(!selected.contains(node as u32));
        crate::encoder_heap_inventory_proofs::membership(selected, first, root as nat + 1, node as u32);
        vstd::seq_lib::to_multiset_contains(nodes, node as u32);
        vstd::seq_lib::to_multiset_contains(archived, node as u32);
        assert(!archived.contains(node as u32));
    }
}

pub(crate) proof fn selected_histogram(tree: Seq<Value>, used: nat, max_code: nat, bits: u16)
    requires used <= tree.len(), used <= max_code + 1 <= 288, 1 <= bits <= 15,
        forall|node: int| 0 <= node < used && !heap_model::active(#[trigger] tree[node]) ==> tree[node].b == 0,
    ensures reassign::bucket(tree, heap_model::selected(tree, used), max_code, bits as nat)
        == huffman::occurrences(tree_model::lengths(tree, used), bits),
    decreases used,
{
    if used > 0 {
        selected_histogram(tree, (used - 1) as nat, max_code, bits);
        assert(tree_model::lengths(tree, used).drop_last() =~= tree_model::lengths(tree, (used - 1) as nat));
        assert(tree_model::lengths(tree, used).last() == tree[used as int - 1].b);
        if heap_model::active(tree[used as int - 1]) {
            assert(heap_model::selected(tree, used).drop_last() =~= heap_model::selected(tree, (used - 1) as nat));
            assert(heap_model::selected(tree, used).last() == (used - 1) as u32);
        }
    } else {
        assert(tree_model::lengths(tree, used) =~= Seq::<u16>::empty());
    }
}

pub(crate) proof fn from_archive(
    tree: Seq<Value>, archived: Seq<u32>, internal: Seq<u32>, max_code: nat, counts: Seq<u16>,
)
    requires max_code < tree.len(), max_code < 288, counts.len() == 16, counts[0] == 0,
        archived.to_multiset() == (heap_model::selected(tree, max_code + 1) + internal).to_multiset(),
        forall|index: int| 0 <= index < internal.len() ==> #[trigger] internal[index] > max_code,
        forall|node: int| 0 <= node <= max_code && !heap_model::active(#[trigger] tree[node]) ==> tree[node].b == 0,
        forall|bits: nat| 1 <= bits <= 15 ==> #[trigger] reassign::bucket(tree, archived, max_code, bits) == counts[bits as int],
    ensures huffman::valid_histogram(tree_model::lengths(tree, max_code + 1), counts),
{
    let selected = heap_model::selected(tree, max_code + 1);
    assert forall|bits: int| 1 <= bits <= 15 implies
        counts[bits] == huffman::occurrences(tree_model::lengths(tree, max_code + 1), bits as u16) by {
        let weight = histogram::selected(reassign::levels(tree, max_code), bits as nat);
        weights::permutation(archived, selected + internal, weight);
        weights::concat(selected, internal, weight);
        reassign_lemmas::skipped(tree, internal, max_code, bits as nat);
        selected_histogram(tree, max_code + 1, max_code, bits as u16);
        assert(reassign::bucket(tree, archived, max_code, bits as nat) == counts[bits]);
        assert(weight_model::sum(archived, weight) == counts[bits]);
    }
}

pub(crate) proof fn from_constructor(
    tree: Seq<Value>, heap: Seq<u32>, start: nat, first: nat, root: u32,
    max_code: nat, counts: Seq<u16>,
)
    requires start < heap.len(), heap[start as int] == root, max_code < first <= root < 65536,
        max_code < tree.len(), max_code < 288, counts.len() == 16, counts[0] == 0,
        heap.subrange(start as int, heap.len() as int).to_multiset()
            == inventory::nodes(heap_model::selected(tree, max_code + 1), first, root as nat + 1).to_multiset(),
        forall|node: int| 0 <= node <= max_code && !heap_model::active(#[trigger] tree[node]) ==> tree[node].b == 0,
        forall|bits: nat| 1 <= bits <= 15 ==>
            #[trigger] reassign::bucket(tree, heap.subrange(start as int + 1, heap.len() as int), max_code, bits)
                == counts[bits as int],
    ensures huffman::valid_histogram(tree_model::lengths(tree, max_code + 1), counts),
{
    let archived = heap.subrange(start as int, heap.len() as int);
    let nonroot = heap.subrange(start as int + 1, heap.len() as int);
    let selected = heap_model::selected(tree, max_code + 1);
    let internal = inventory::nodes(Seq::empty(), first, root as nat + 1);
    weights::parent_range(first, root as nat + 1);
    assert(archived =~= seq![root] + nonroot);
    assert(inventory::nodes(selected, first, root as nat + 1) =~= selected + internal);
    assert forall|bits: nat| 1 <= bits <= 15 implies
        #[trigger] reassign::bucket(tree, archived, max_code, bits) == counts[bits as int] by {
        let weight = histogram::selected(reassign::levels(tree, max_code), bits);
        reassign_lemmas::skipped(tree, seq![root], max_code, bits);
        weights::concat(seq![root], nonroot, weight);
        assert(reassign::bucket(tree, nonroot, max_code, bits) == counts[bits as int]);
    }
    from_archive(tree, archived, internal, max_code, counts);
}

pub(crate) proof fn preserve_unused(
    before: Seq<Value>, after: Seq<Value>, archived: Seq<u32>, first: nat, end: nat, max_code: nat,
)
    requires before.len() == after.len(), max_code < before.len(), max_code < 288,
        max_code < first <= end <= 65536,
        archived.to_multiset() == inventory::nodes(heap_model::selected(before, max_code + 1), first, end).to_multiset(),
        forall|node: int| 0 <= node <= max_code ==> #[trigger] after[node].a == before[node].a,
        forall|node: int| 0 <= node <= max_code && !heap_model::active(#[trigger] before[node]) ==> before[node].b == 0,
        forall|node: int| 0 <= node <= max_code && !archived.contains(node as u32) ==>
            #[trigger] after[node].b == before[node].b,
    ensures heap_model::selected(before, max_code + 1) == heap_model::selected(after, max_code + 1),
        forall|node: int| 0 <= node <= max_code && !heap_model::active(#[trigger] after[node]) ==> after[node].b == 0,
{
    broadcast use vstd::multiset::group_multiset_axioms;
    let selected = heap_model::selected(before, max_code + 1);
    let internal = inventory::nodes(Seq::empty(), first, end);
    let all = inventory::nodes(selected, first, end);
    initial::frequency_frame(before, after, max_code + 1);
    weights::parent_range(first, end);
    assert(all =~= selected + internal);
    assert forall|node: int| 0 <= node <= max_code && !heap_model::active(#[trigger] after[node]) implies
        after[node].b == 0 by {
        heap_lemmas::selected_membership(before, max_code + 1, node);
        assert forall|index: int| 0 <= index < internal.len() implies #[trigger] internal[index] != node as u32 by {
        }
        assert(!all.contains(node as u32));
        vstd::seq_lib::to_multiset_contains(all, node as u32);
        vstd::seq_lib::to_multiset_contains(archived, node as u32);
        assert(!archived.contains(node as u32));
    }
}

pub(crate) proof fn bounded_levels(tree: Seq<Value>, nodes: Seq<u32>, max_code: nat, counts: Seq<u16>)
    requires histogram::histogram(nodes, reassign::levels(tree, max_code), counts),
        balance::count(counts, 15) == selection::count(nodes, max_code),
        forall|index: int| 0 <= index < nodes.len() ==> #[trigger] nodes[index] < tree.len(),
    ensures forall|index: int| 0 <= index < nodes.len() && #[trigger] nodes[index] <= max_code ==>
        1 <= tree[nodes[index] as int].b <= 15,
{
    let level = reassign::levels(tree, max_code);
    let valid = |node: u32| if 1 <= level(node) <= 15 { 1int } else { 0int };
    let eligible = selection::selected(max_code);
    histogram_lemmas::prefix(nodes, level, counts, 15, 15);
    assert(weight_model::sum(nodes, valid) == weight_model::sum(nodes, eligible));
    assert forall|index: int| 0 <= index < nodes.len() && #[trigger] nodes[index] <= max_code implies
        1 <= tree[nodes[index] as int].b <= 15 by {
        let remaining = nodes.remove(index);
        weights::remove(nodes, index, valid);
        weights::remove(nodes, index, eligible);
        weights::monotone(remaining, valid, eligible);
    }
}

pub(crate) proof fn symbol_bounds(
    tree: Seq<Value>, archived: Seq<u32>, internal: Seq<u32>, max_code: nat,
)
    requires max_code < tree.len(), max_code < 288,
        archived.to_multiset() == (heap_model::selected(tree, max_code + 1) + internal).to_multiset(),
        forall|node: int| 0 <= node <= max_code && !heap_model::active(#[trigger] tree[node]) ==> tree[node].b == 0,
        forall|index: int| 0 <= index < archived.len() && #[trigger] archived[index] <= max_code ==>
            1 <= tree[archived[index] as int].b <= 15,
    ensures forall|node: int| 0 <= node <= max_code ==> #[trigger] tree[node].b <= 15
        && (tree[node].b > 0) == (tree[node].a > 0),
{
    broadcast use vstd::multiset::group_multiset_axioms;
    let all = heap_model::selected(tree, max_code + 1) + internal;
    assert forall|node: int| 0 <= node <= max_code implies #[trigger] tree[node].b <= 15
        && (tree[node].b > 0) == (tree[node].a > 0) by {
        if heap_model::active(tree[node]) {
            heap_lemmas::selected_membership(tree, max_code + 1, node);
            let selected = heap_model::selected(tree, max_code + 1);
            let position = choose|position: int| 0 <= position < selected.len() && #[trigger] selected[position] == node as u32;
            assert(all[position] == node as u32);
            assert(all.contains(node as u32));
            vstd::seq_lib::to_multiset_contains(all, node as u32);
            vstd::seq_lib::to_multiset_contains(archived, node as u32);
            let index = choose|index: int| 0 <= index < archived.len() && #[trigger] archived[index] == node as u32;
        }
    }
}

pub(crate) proof fn ready(
    tree: Seq<Value>, heap: Seq<u32>, start: nat, first: nat, root: u32,
    max_code: nat, counts: Seq<u16>,
)
    requires start < heap.len(), heap[start as int] == root, max_code < first <= root < 65536,
        max_code < tree.len(), max_code < 288, counts[0] == 0,
        heap.subrange(start as int, heap.len() as int).to_multiset()
            == inventory::nodes(heap_model::selected(tree, max_code + 1), first, root as nat + 1).to_multiset(),
        forall|index: int| start <= index < heap.len() ==> #[trigger] heap[index] < tree.len(),
        forall|node: int| 0 <= node <= max_code && !heap_model::active(#[trigger] tree[node]) ==> tree[node].b == 0,
        histogram::histogram(heap.subrange(start as int + 1, heap.len() as int), reassign::levels(tree, max_code), counts),
        balance::count(counts, 15) == selection::count(heap.subrange(start as int + 1, heap.len() as int), max_code),
    ensures huffman::valid_histogram(tree_model::lengths(tree, max_code + 1), counts),
        forall|node: int| 0 <= node <= max_code ==> #[trigger] tree[node].b <= 15
            && (tree[node].b > 0) == (tree[node].a > 0),
{
    let archived = heap.subrange(start as int, heap.len() as int);
    let nonroot = heap.subrange(start as int + 1, heap.len() as int);
    let selected = heap_model::selected(tree, max_code + 1);
    let internal = inventory::nodes(Seq::empty(), first, root as nat + 1);
    assert forall|index: int| 0 <= index < nonroot.len() implies #[trigger] nonroot[index] < tree.len() by {
        assert(nonroot[index] == heap[start + 1 + index]);
    }
    bounded_levels(tree, nonroot, max_code, counts);
    assert forall|index: int| 0 <= index < archived.len() && #[trigger] archived[index] <= max_code implies
        1 <= tree[archived[index] as int].b <= 15 by {
        assert(archived[index] == heap[start + index]);
        assert(index > 0);
        assert(nonroot[index - 1] == archived[index]);
    }
    assert(inventory::nodes(selected, first, root as nat + 1) =~= selected + internal);
    symbol_bounds(tree, archived, internal, max_code);
    assert forall|bits: nat| 1 <= bits <= 15 implies
        #[trigger] reassign::bucket(tree, nonroot, max_code, bits) == counts[bits as int] by {
        assert(counts[bits as int] == histogram::bucket(nonroot, reassign::levels(tree, max_code), bits));
    }
    from_constructor(tree, heap, start, first, root, max_code, counts);
}

pub(crate) proof fn no_reassignment(
    original: Seq<Value>, current: Seq<Value>, heap: Seq<u32>, start: nat, root: u32,
    maximum: nat, max_code: nat, counts: Seq<u16>,
)
    requires lengths::prefix(original, current, heap, start, heap.len(), root, maximum),
        forall|index: int| start <= index < heap.len() ==> #[trigger] heap[index] < original.len(),
        histogram::histogram(heap.subrange(start as int + 1, heap.len() as int),
            histogram::observed(original, root, maximum, max_code), counts),
    ensures histogram::histogram(heap.subrange(start as int + 1, heap.len() as int),
        reassign::levels(current, max_code), counts),
{
    let nodes = heap.subrange(start as int + 1, heap.len() as int);
    let observed = histogram::observed(original, root, maximum, max_code);
    let stored = reassign::levels(current, max_code);
    assert forall|bits: int| 0 <= bits < 16 implies
        #[trigger] counts[bits] == histogram::bucket(nodes, stored, bits as nat) by {
        assert forall|index: int| 0 <= index < nodes.len() implies
            observed(#[trigger] nodes[index]) == stored(nodes[index]) by {
            assert(nodes[index] == heap[start + 1 + index]);
        }
        weights::extensional(nodes, histogram::selected(observed, bits as nat),
            histogram::selected(stored, bits as nat));
        assert(counts[bits] == histogram::bucket(nodes, observed, bits as nat));
    }
}

pub(crate) proof fn prepare_assignment(
    original: Seq<Value>, generated: Seq<Value>, current: Seq<Value>, heap: Seq<u32>,
    start: nat, first: nat, root: u32, maximum: nat, max_code: nat, counts: Seq<u16>,
)
    requires start < heap.len(), heap[start as int] == root, max_code < first <= root < 65536,
        max_code < original.len(), max_code < 288, counts[0] == 0,
        heap.subrange(start as int, heap.len() as int).to_multiset()
            == inventory::nodes(heap_model::selected(original, max_code + 1), first, root as nat + 1).to_multiset(),
        forall|index: int| start <= index < heap.len() ==> #[trigger] heap[index] < original.len(),
        forall|node: int| 0 <= node <= max_code && !heap_model::active(#[trigger] original[node]) ==> original[node].b == 0,
        lengths::prefix(original, generated, heap, start, heap.len(), root, maximum),
        reassign::untouched(generated, current, heap, start + 1, max_code),
        histogram::histogram(heap.subrange(start as int + 1, heap.len() as int), reassign::levels(current, max_code), counts),
        balance::count(counts, 15) == selection::count(heap.subrange(start as int + 1, heap.len() as int), max_code),
    ensures huffman::valid_histogram(tree_model::lengths(current, max_code + 1), counts),
        forall|node: int| 0 <= node <= max_code ==> #[trigger] current[node].b <= 15
            && (current[node].b > 0) == (current[node].a > 0),
{
    let archived = heap.subrange(start as int, heap.len() as int);
    let nonroot = heap.subrange(start as int + 1, heap.len() as int);
    assert forall|node: int| 0 <= node <= max_code && !archived.contains(node as u32) implies
        #[trigger] current[node].b == original[node].b by {
        assert forall|index: int| 0 <= index < nonroot.len() implies #[trigger] nonroot[index] != node as u32 by {
            assert(nonroot[index] == archived[index + 1]);
        }
    }
    preserve_unused(original, current, archived, first, root as nat + 1, max_code);
    ready(current, heap, start, first, root, max_code, counts);
}

pub(crate) proof fn maximum_bound(tree: Seq<Value>, used: nat, counts: Seq<u16>, maximum: nat)
    requires used <= tree.len(), maximum <= 15,
        huffman::valid_histogram(tree_model::lengths(tree, used), counts),
        forall|node: int| 0 <= node < used ==> #[trigger] tree[node].b <= 15,
        forall|bits: int| maximum < bits < 16 ==> #[trigger] counts[bits] == 0,
    ensures forall|node: int| 0 <= node < used ==> #[trigger] tree[node].b <= maximum,
{
    let levels = tree_model::lengths(tree, used);
    assert forall|node: int| 0 <= node < used implies #[trigger] tree[node].b <= maximum by {
        if tree[node].b > maximum {
            let bits = tree[node].b;
            huffman_lemmas::strict_occurrence_ranks(levels, node, used as int, bits);
            assert(levels.take(used as int) == levels);
            assert(counts[bits as int] == huffman::occurrences(levels, bits));
        }
    }
}

}
