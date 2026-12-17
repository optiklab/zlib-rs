use crate::{
    encoder_heap_archive_specs as archive, encoder_heap_lengths_proofs as length_lemmas,
    encoder_heap_lengths_specs as lengths, encoder_length_cost_specs as cost,
    encoder_length_reassign_specs as reassign, encoder_tree_weight_specs as weights, Value,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn sum_bound(nodes: Seq<u32>, weight: spec_fn(u32) -> int, bound: nat)
    requires forall|index: int| 0 <= index < nodes.len() ==> weight(#[trigger] nodes[index]) <= bound,
    ensures weights::sum(nodes, weight) <= nodes.len() * bound,
    decreases nodes.len(),
{
    if nodes.len() > 0 {
        sum_bound(nodes.drop_last(), weight, bound);
        assert(weight(nodes.last()) <= bound);
        assert((nodes.len() - 1) * bound + bound == nodes.len() * bound) by(nonlinear_arith);
    }
}

pub(crate) proof fn dynamic_bound(
    tree: Seq<Value>, nodes: Seq<u32>, root: u32, maximum: nat,
    max_code: nat, extra: Seq<u8>, base: nat,
)
    requires maximum <= 15,
        forall|index: int| 0 <= index < nodes.len() ==> #[trigger] nodes[index] < tree.len(),
        max_code < base || max_code - base < extra.len(),
        forall|index: int| 0 <= index && index + base <= max_code ==> #[trigger] extra[index] <= 13,
    ensures weights::sum(nodes, cost::dynamic(tree, root, maximum, max_code, extra, base))
        <= nodes.len() * 1834980,
{
    let weight = cost::dynamic(tree, root, maximum, max_code, extra, base);
    assert forall|index: int| 0 <= index < nodes.len() implies weight(#[trigger] nodes[index]) <= 1834980 by {
        let node = nodes[index];
        if node <= max_code {
            let frequency = tree[node as int].a as nat;
            let bits = lengths::clamp(lengths::distance(tree, node, root), maximum);
            let extra_bits = cost::extra(extra, base, node);
            assert(extra_bits <= 13);
            assert(frequency * (bits + extra_bits) <= 1834980) by(nonlinear_arith)
                requires frequency <= 65535, bits <= 15, extra_bits <= 13;
        }
    }
    sum_bound(nodes, weight, 1834980);
}

pub(crate) proof fn generated_lengths(
    original: Seq<Value>, current: Seq<Value>, heap: Seq<u32>, depths: Seq<u8>,
    start: nat, root: u32, maximum: nat,
)
    requires archive::finished(heap, original, depths, start, root), 1 <= maximum <= 15,
        lengths::prefix(original, current, heap, start, heap.len(), root, maximum),
    ensures heap.subrange(start as int + 1, heap.len() as int).no_duplicates(),
        forall|position: int| start < position < heap.len() ==> #[trigger] heap[position] < current.len()
            && 1 <= current[heap[position] as int].b <= maximum,
{
    let archived = heap.subrange(start as int, heap.len() as int);
    let nodes = heap.subrange(start as int + 1, heap.len() as int);
    assert forall|left: int, right: int| 0 <= left < right < nodes.len() implies
        #[trigger] nodes[left] != #[trigger] nodes[right] by {
        assert(nodes[left] == archived[left + 1]);
        assert(nodes[right] == archived[right + 1]);
    }
    assert forall|position: int| start < position < heap.len() implies #[trigger] heap[position] < current.len()
        && 1 <= current[heap[position] as int].b <= maximum by {
        length_lemmas::archived_distance(heap, original, depths, start, root, position);
    }
}

pub(crate) proof fn assigned_upper(counts: Seq<u16>, maximum: nat, rank: nat)
    requires maximum < counts.len(),
    ensures reassign::assigned(counts, maximum, rank) <= maximum,
    decreases maximum,
{
    if maximum > 0 && rank >= counts[maximum as int] {
        assigned_upper(counts, (maximum - 1) as nat, (rank - counts[maximum as int]) as nat);
    }
}

}
