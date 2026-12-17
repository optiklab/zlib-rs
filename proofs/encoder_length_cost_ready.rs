use crate::{
    encoder_heap_lengths_specs as lengths, encoder_length_cost_specs as cost,
    encoder_length_reassign_specs as reassign, encoder_tree_weight_proofs as weights,
    encoder_tree_weight_specs as weight_model, Value,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn generated_cost_covers_lengths(
    original: Seq<Value>, current: Seq<Value>, heap: Seq<u32>, start: nat,
    root: u32, maximum: nat, max_code: nat, extra: Seq<u8>, base: nat,
)
    requires lengths::prefix(original, current, heap, start, heap.len(), root, maximum),
        forall|index: int| start <= index < heap.len() ==> #[trigger] heap[index] < original.len(),
    ensures reassign::cost(current, heap.subrange(start as int + 1, heap.len() as int), max_code)
        <= weight_model::sum(heap.subrange(start as int + 1, heap.len() as int),
            cost::dynamic(original, root, maximum, max_code, extra, base)),
{
    let nodes = heap.subrange(start as int + 1, heap.len() as int);
    let stored = reassign::cost_weight(current, max_code);
    let generated = cost::dynamic(original, root, maximum, max_code, extra, base);
    assert forall|index: int| 0 <= index < nodes.len() implies
        stored(#[trigger] nodes[index]) <= generated(nodes[index]) by {
        let node = nodes[index];
        assert(node == heap[start + 1 + index]);
        if node <= max_code {
            let frequency = original[node as int].a as nat;
            let bits = lengths::clamp(lengths::distance(original, node, root), maximum);
            let extra_bits = cost::extra(extra, base, node);
            assert(bits * frequency <= frequency * (bits + extra_bits)) by(nonlinear_arith);
        }
    }
    weights::monotone(nodes, stored, generated);
}

}
