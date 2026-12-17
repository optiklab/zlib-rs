use crate::{
    encoder_heap_archive_specs as archive, encoder_heap_frequency_order_proofs as frequency_lemmas,
    encoder_heap_frequency_order_specs as frequency, encoder_heap_lengths_specs as lengths,
    encoder_heap_mass_proofs as mass_lemmas, encoder_heap_mass_specs as mass, Value,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn parent_gain(
    heap: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, start: nat, root: u32,
    selected_position: nat, position: nat,
)
    requires archive::finished(heap, tree, depths, start, root),
        frequency::ordered(tree, heap.subrange(start as int, heap.len() as int)),
        frequency::paired(tree, heap.subrange(start as int + 1, heap.len() as int)),
        start < position < selected_position < heap.len(),
        tree[heap[selected_position as int] as int].b <= heap[position as int],
    ensures tree[tree[heap[position as int] as int].b as int].a as nat
        >= tree[heap[position as int] as int].a as nat + tree[heap[selected_position as int] as int].a as nat,
{
    let node = heap[position as int];
    let selected = heap[selected_position as int];
    let nonroot = heap.subrange(start as int + 1, heap.len() as int);
    let archived = heap.subrange(start as int, heap.len() as int);
    let index = (position - start - 1) as nat;
    assert(nonroot[index as int] == node);
    frequency_lemmas::paired_node(tree, nonroot, index);
    let sibling_position = start + 1 + frequency::sibling(index);
    assert(nonroot[frequency::sibling(index) as int] == heap[sibling_position as int]);
    assert(sibling_position <= selected_position);
    assert(sibling_position != selected_position);
    assert(archived[sibling_position - start] == heap[sibling_position as int]);
    assert(archived[selected_position - start] == selected);
}

pub(crate) proof fn ancestor_fibonacci(
    heap: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, start: nat, root: u32,
    previous_position: nat, position: nat, steps: nat, selected_frequency: nat,
)
    requires archive::finished(heap, tree, depths, start, root),
        frequency::ordered(tree, heap.subrange(start as int, heap.len() as int)),
        frequency::paired(tree, heap.subrange(start as int + 1, heap.len() as int)),
        start <= position < previous_position < heap.len(), steps >= 1,
        tree[heap[previous_position as int] as int].b == heap[position as int],
        tree[heap[position as int] as int].a >= mass::fibonacci(steps + 1) * selected_frequency,
        tree[heap[previous_position as int] as int].a >= mass::fibonacci(steps) * selected_frequency,
    ensures tree[root as int].a >=
        mass::fibonacci(steps + lengths::distance(tree, heap[position as int], root) + 1) * selected_frequency,
    decreases position - start,
{
    let node = heap[position as int];
    if position > start {
        parent_gain(heap, tree, depths, start, root, previous_position, position);
        let parent = tree[node as int].b as u32;
        let earlier = heap.subrange(start as int, position as int);
        let index = choose|index: int| 0 <= index < earlier.len() && #[trigger] earlier[index] == parent;
        assert(heap[start + index] == parent);
        mass_lemmas::fibonacci_step(steps);
        let current = mass::fibonacci(steps + 1);
        let previous = mass::fibonacci(steps);
        assert((current + previous) * selected_frequency
            == current * selected_frequency + previous * selected_frequency) by(nonlinear_arith);
        ancestor_fibonacci(heap, tree, depths, start, root, position, (start + index) as nat,
            steps + 1, selected_frequency);
        assert(lengths::distance(tree, node, root) == lengths::distance(tree, parent, root) + 1);
    } else {
        assert(node == root);
        assert(lengths::distance(tree, node, root) == 0);
    }
}

pub(crate) proof fn path_fibonacci(
    heap: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, start: nat, root: u32, position: nat,
)
    requires archive::finished(heap, tree, depths, start, root),
        frequency::ordered(tree, heap.subrange(start as int, heap.len() as int)),
        frequency::paired(tree, heap.subrange(start as int + 1, heap.len() as int)),
        start <= position < heap.len(),
    ensures mass::fibonacci(lengths::distance(tree, heap[position as int], root) + 1)
        * tree[heap[position as int] as int].a <= tree[root as int].a,
{
    let node = heap[position as int];
    assert(mass::fibonacci(1) == 1 && mass::fibonacci(2) == 1) by(compute);
    if position > start {
        let parent = tree[node as int].b as u32;
        let nonroot = heap.subrange(start as int + 1, heap.len() as int);
        assert(nonroot[position - start - 1] == node);
        frequency_lemmas::paired_node(tree, nonroot, (position - start - 1) as nat);
        assert(tree[parent as int].a >= tree[node as int].a);
        let earlier = heap.subrange(start as int, position as int);
        let index = choose|index: int| 0 <= index < earlier.len() && #[trigger] earlier[index] == parent;
        assert(heap[start + index] == parent);
        ancestor_fibonacci(heap, tree, depths, start, root, position, (start + index) as nat,
            1, tree[node as int].a as nat);
        assert(lengths::distance(tree, node, root) == lengths::distance(tree, parent, root) + 1);
        assert(tree[root as int].a >= mass::fibonacci(1 + lengths::distance(tree, parent, root) + 1)
            * (tree[node as int].a as nat));
        assert(mass::fibonacci(lengths::distance(tree, node, root) + 1)
            * (tree[node as int].a as nat) <= tree[root as int].a);
    } else {
        assert(node == root);
        assert(lengths::distance(tree, node, root) == 0);
        assert(mass::fibonacci(1) * (tree[node as int].a as nat) == tree[root as int].a);
    }
}

pub(crate) proof fn deep_product(
    heap: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, start: nat, root: u32,
    position: nat, assigned: nat,
)
    requires archive::finished(heap, tree, depths, start, root),
        frequency::ordered(tree, heap.subrange(start as int, heap.len() as int)),
        frequency::paired(tree, heap.subrange(start as int + 1, heap.len() as int)),
        start <= position < heap.len(), assigned <= 15,
        lengths::distance(tree, heap[position as int], root) >= 7,
    ensures assigned * tree[heap[position as int] as int].a <= tree[root as int].a <= u16::MAX,
{
    path_fibonacci(heap, tree, depths, start, root, position);
    let distance = lengths::distance(tree, heap[position as int], root);
    let frequency = tree[heap[position as int] as int].a as nat;
    mass_lemmas::fibonacci_monotonic(8, distance + 1);
    assert(mass::fibonacci(8) == 21) by(compute);
    assert(assigned * frequency <= mass::fibonacci(distance + 1) * frequency) by(nonlinear_arith)
        requires assigned <= 15, mass::fibonacci(distance + 1) >= 21, frequency >= 0;
}

}
