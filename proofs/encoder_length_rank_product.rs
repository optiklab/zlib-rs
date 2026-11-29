use crate::{
    encoder_heap_archive_specs as archive, encoder_heap_frequency_order_proofs as frequency_lemmas,
    encoder_heap_frequency_order_specs as frequency, encoder_heap_lengths_proofs as length_lemmas,
    encoder_heap_lengths_specs as lengths, encoder_length_balance_specs as balance,
    encoder_length_entry_specs as selection, encoder_length_histogram_specs as histogram,
    encoder_length_product_bounds_proofs as products,
    encoder_length_reassign_proofs as reassign_lemmas, encoder_length_reassign_specs as reassign,
    encoder_tree_weight_proofs as weights, encoder_tree_weight_specs as weight_model, Value,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn assigned_prefix(counts: Seq<u16>, maximum: nat, rank: nat)
    requires maximum < counts.len(), rank < balance::count(counts, maximum),
    ensures 1 <= reassign::assigned(counts, maximum, rank) <= maximum,
        balance::count(counts, (reassign::assigned(counts, maximum, rank) - 1) as nat)
            < balance::count(counts, maximum) - rank,
    decreases maximum,
{
    reassign_lemmas::assigned_bounds(counts, maximum, rank);
    if rank >= counts[maximum as int] {
        assigned_prefix(counts, (maximum - 1) as nat, (rank - counts[maximum as int]) as nat);
    }
}

pub(crate) proof fn low_prefix(nodes: Seq<u32>, level: spec_fn(u32) -> nat, counts: Seq<u16>, end: nat)
    requires end < counts.len(),
        forall|bits: nat| 1 <= bits <= end ==> #[trigger] histogram::bucket(nodes, level, bits) == counts[bits as int],
    ensures weight_model::sum(nodes, |node: u32| if 1 <= level(node) <= end { 1int } else { 0int })
        == balance::count(counts, end),
    decreases end,
{
    if end == 0 {
        weights::extensional(nodes, |node: u32| if 1 <= level(node) <= end { 1int } else { 0int },
            |node: u32| 0int);
        weights::zero(nodes);
    } else {
        low_prefix(nodes, level, counts, (end - 1) as nat);
        let earlier = |node: u32| if 1 <= level(node) < end { 1int } else { 0int };
        let current = histogram::selected(level, end);
        weights::extensional(nodes, earlier,
            |node: u32| if 1 <= level(node) <= (end - 1) as nat { 1int } else { 0int });
        assert(weight_model::sum(nodes, earlier) == balance::count(counts, (end - 1) as nat));
        assert(histogram::bucket(nodes, level, end) == counts[end as int]);
        assert(weight_model::sum(nodes, current) == counts[end as int]);
        weights::linear(nodes, earlier, current);
        weights::extensional(nodes, |node: u32| if 1 <= level(node) <= end { 1int } else { 0int },
            |node: u32| earlier(node) + current(node));
    }
}

pub(crate) proof fn deep_witness(
    heap: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, start: nat, root: u32,
    position: nat, max_code: nat, counts: Seq<u16>, cutoff: nat,
) -> (witness: nat)
    requires archive::finished(heap, tree, depths, start, root),
        start < position < heap.len(), heap[position as int] <= max_code,
        cutoff <= 6, counts.len() == 16,
        forall|bits: nat| 1 <= bits <= cutoff ==>
            #[trigger] histogram::bucket(heap.subrange(start as int + 1, heap.len() as int),
                histogram::observed(tree, root, 15, max_code), bits) == counts[bits as int],
        selection::count(heap.subrange(start as int + 1, position as int + 1), max_code)
            > balance::count(counts, cutoff),
    ensures start < witness <= position, heap[witness as int] <= max_code,
        lengths::distance(tree, heap[witness as int], root) > cutoff,
{
    let prefix = heap.subrange(start as int + 1, position as int + 1);
    let suffix = heap.subrange(position as int + 1, heap.len() as int);
    let nodes = heap.subrange(start as int + 1, heap.len() as int);
    let level = histogram::observed(tree, root, 15, max_code);
    let short = |node: u32| if 1 <= level(node) <= cutoff { 1int } else { 0int };
    low_prefix(nodes, level, counts, cutoff);
    assert(nodes =~= prefix + suffix);
    weights::concat(prefix, suffix, short);
    weights::monotone(suffix, |node: u32| 0int, short);
    weights::zero(suffix);
    assert(exists|index: int| 0 <= index < prefix.len() && #[trigger] prefix[index] <= max_code
        && lengths::distance(tree, prefix[index], root) > cutoff) by {
        if !(exists|index: int| 0 <= index < prefix.len() && #[trigger] prefix[index] <= max_code
            && lengths::distance(tree, prefix[index], root) > cutoff) {
            assert forall|index: int| 0 <= index < prefix.len() implies
                short(#[trigger] prefix[index]) == selection::selected(max_code)(prefix[index]) by {
                assert(prefix[index] == heap[start + 1 + index]);
                length_lemmas::archived_distance(heap, tree, depths, start, root, start + 1 + index);
            }
            weights::extensional(prefix, short, selection::selected(max_code));
        }
    }
    let index = choose|index: int| 0 <= index < prefix.len() && #[trigger] prefix[index] <= max_code
        && lengths::distance(tree, prefix[index], root) > cutoff;
    assert(prefix[index] == heap[start + 1 + index]);
    (start + 1 + index) as nat
}

pub(crate) proof fn assigned_product(
    heap: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, start: nat, root: u32,
    position: nat, max_code: nat, counts: Seq<u16>,
)
    requires archive::finished(heap, tree, depths, start, root),
        frequency::ordered(tree, heap.subrange(start as int, heap.len() as int)),
        frequency::paired(tree, heap.subrange(start as int + 1, heap.len() as int)),
        start < position < heap.len(), heap[position as int] <= max_code, counts.len() == 16,
        selection::count(heap.subrange(start as int + 1, heap.len() as int), max_code) == balance::count(counts, 15),
        forall|bits: nat| 1 <= bits <= 6 ==>
            #[trigger] histogram::bucket(heap.subrange(start as int + 1, heap.len() as int),
                histogram::observed(tree, root, 15, max_code), bits) == counts[bits as int],
    ensures reassign::assigned(counts, 15,
            selection::count(heap.subrange(position as int + 1, heap.len() as int), max_code) as nat)
        * tree[heap[position as int] as int].a <= tree[root as int].a <= u16::MAX,
{
    let prefix = heap.subrange(start as int + 1, position as int + 1);
    let suffix = heap.subrange(position as int + 1, heap.len() as int);
    let nodes = heap.subrange(start as int + 1, heap.len() as int);
    assert(nodes =~= prefix + suffix);
    weights::concat(prefix, suffix, selection::selected(max_code));
    assert(prefix.last() == heap[position as int]);
    reassign_lemmas::count_nonnegative(prefix.drop_last(), max_code);
    reassign_lemmas::count_nonnegative(suffix, max_code);
    let rank = selection::count(suffix, max_code) as nat;
    assigned_prefix(counts, 15, rank);
    let assigned = reassign::assigned(counts, 15, rank);
    let cutoff = if assigned <= 7 { (assigned - 1) as nat } else { 6nat };
    reassign_lemmas::count_monotone(counts, cutoff, (assigned - 1) as nat);
    let witness = deep_witness(heap, tree, depths, start, root, position, max_code, counts, cutoff);
    let archived = heap.subrange(start as int, heap.len() as int);
    assert(archived[witness - start] == heap[witness as int]);
    assert(archived[position - start] == heap[position as int]);
    assert(tree[heap[witness as int] as int].a >= tree[heap[position as int] as int].a);
    let selected_frequency = tree[heap[position as int] as int].a as nat;
    let witness_frequency = tree[heap[witness as int] as int].a as nat;
    if assigned <= 7 {
        frequency_lemmas::path_product(heap, tree, depths, start, root, witness);
        let distance = lengths::distance(tree, heap[witness as int], root);
        assert(assigned * selected_frequency <= distance * witness_frequency) by(nonlinear_arith)
            requires 1 <= assigned <= distance, 0 <= selected_frequency <= witness_frequency;
    } else {
        products::deep_product(heap, tree, depths, start, root, witness, assigned);
        assert(assigned * selected_frequency <= assigned * witness_frequency) by(nonlinear_arith)
            requires assigned >= 0, 0 <= selected_frequency <= witness_frequency;
    }
}

}
