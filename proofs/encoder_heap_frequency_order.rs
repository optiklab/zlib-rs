use crate::{
    encoder_heap_archive_proofs as archive_lemmas, encoder_heap_archive_specs as archive,
    encoder_heap_frequency_order_specs as model, encoder_heap_lengths_specs as lengths,
    encoder_heap_order_proofs as order_lemmas, encoder_heap_order_specs as order, Value,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn after_removal(
    before: Seq<u32>, after: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, used: nat,
)
    requires used >= 2, order::valid(before, tree, depths, used),
        order::valid(after, tree, depths, (used - 1) as nat),
        order::ordered_from(before, tree, depths, used, 1),
        order::ordered_from(after, tree, depths, (used - 1) as nat, 1),
        after.subrange(1, used as int).to_multiset()
            == before.subrange(1, used as int + 1).to_multiset().remove(before[1]),
    ensures tree[before[1] as int].a <= tree[after[1] as int].a,
        forall|index: int| 1 <= index < used ==> tree[after[1] as int].a <= #[trigger] tree[after[index] as int].a,
{
    broadcast use vstd::multiset::group_multiset_axioms;
    let original = before.subrange(1, used as int + 1);
    let remaining = after.subrange(1, used as int);
    assert(remaining[0] == after[1]);
    vstd::seq_lib::to_multiset_contains(remaining, after[1]);
    vstd::seq_lib::to_multiset_contains(original, after[1]);
    let index = choose|index: int| 0 <= index < original.len() && #[trigger] original[index] == after[1];
    assert(before[index + 1] == after[1]);
    order_lemmas::root_minimum(before, tree, depths, used, index + 1);
    assert forall|index: int| 1 <= index < used implies
        tree[after[1] as int].a <= #[trigger] tree[after[index] as int].a by {
        order_lemmas::root_minimum(after, tree, depths, (used - 1) as nat, index);
    }
}

pub(crate) proof fn after_parent(
    before: Seq<Value>, after: Seq<Value>, remaining: Seq<u32>, next: Seq<u32>, left: u32, parent: u32,
)
    requires before.len() == after.len(), left < before.len(), parent < before.len(),
        remaining.len() > 0,
        forall|index: int| 0 <= index < remaining.len() ==> #[trigger] remaining[index] < before.len(),
        forall|index: int| 0 <= index < remaining.len() ==>
            before[remaining[0] as int].a <= #[trigger] before[remaining[index] as int].a,
        next.to_multiset() == remaining.update(0, parent).to_multiset(),
        after[parent as int].a as nat == before[left as int].a as nat + before[remaining[0] as int].a as nat,
        forall|node: int| 0 <= node < before.len() && node != parent ==> #[trigger] after[node].a == before[node].a,
    ensures forall|index: int| 0 <= index < next.len() ==> #[trigger] next[index] < after.len()
        && after[next[index] as int].a >= before[remaining[0] as int].a,
{
    broadcast use vstd::multiset::group_multiset_axioms;
    let replaced = remaining.update(0, parent);
    assert forall|index: int| 0 <= index < next.len() implies #[trigger] next[index] < after.len()
        && after[next[index] as int].a >= before[remaining[0] as int].a by {
        vstd::seq_lib::to_multiset_contains(next, next[index]);
        vstd::seq_lib::to_multiset_contains(replaced, next[index]);
        let source = choose|source: int| 0 <= source < replaced.len() && #[trigger] replaced[source] == next[index];
        if source != 0 {
            assert(replaced[source] == remaining[source]);
        }
    }
}

pub(crate) proof fn retire(
    before: Seq<Value>, after: Seq<Value>, active: Seq<u32>, next: Seq<u32>, retired: Seq<u32>,
    left: u32, right: u32,
)
    requires before.len() == after.len(), model::ordered(before, retired), model::frontier(before, active, retired),
        active.contains(left), active.contains(right), left < before.len(), right < before.len(),
        before[left as int].a <= before[right as int].a,
        after[left as int].a == before[left as int].a, after[right as int].a == before[right as int].a,
        forall|index: int| 0 <= index < retired.len() ==>
            #[trigger] after[retired[index] as int].a == before[retired[index] as int].a,
        forall|index: int| 0 <= index < next.len() ==> #[trigger] next[index] < after.len()
            && after[next[index] as int].a >= before[right as int].a,
    ensures model::ordered(after, seq![right, left] + retired),
        model::frontier(after, next, seq![right, left] + retired),
{
    let left_index = choose|index: int| 0 <= index < active.len() && #[trigger] active[index] == left;
    let appended = seq![right, left] + retired;
    assert forall|index: int| 0 <= index < retired.len() implies
        before[left as int].a >= #[trigger] before[retired[index] as int].a by {
        assert(active[left_index] == left);
    }
    assert forall|i: int, j: int| 0 <= i < j < appended.len() implies
        after[#[trigger] appended[i] as int].a >= after[#[trigger] appended[j] as int].a by {
        if i >= 2 {
            assert(appended[i] == retired[i - 2]);
        }
        if j >= 2 {
            assert(appended[j] == retired[j - 2]);
        }
    }
    assert forall|i: int, j: int| 0 <= i < next.len() && 0 <= j < appended.len() implies
        after[#[trigger] next[i] as int].a >= after[#[trigger] appended[j] as int].a by {
        if j >= 2 {
            assert(appended[j] == retired[j - 2]);
        }
    }
}

pub(crate) proof fn finish(tree: Seq<Value>, retired: Seq<u32>, root: u32)
    requires model::ordered(tree, retired), model::frontier(tree, seq![root], retired),
    ensures model::ordered(tree, seq![root] + retired),
{
    let archived = seq![root] + retired;
    assert forall|i: int, j: int| 0 <= i < j < archived.len() implies
        tree[#[trigger] archived[i] as int].a >= tree[#[trigger] archived[j] as int].a by {
        assert(archived[j] == retired[j - 1]);
        if i > 0 {
            assert(archived[i] == retired[i - 1]);
        }
    }
}

pub(crate) proof fn retire_pairs(
    before: Seq<Value>, after: Seq<Value>, retired: Seq<u32>, left: u32, right: u32, parent: u32,
)
    requires before.len() == after.len(), model::paired(before, retired),
        left < parent < before.len(), right < parent,
        forall|index: int| 0 <= index < retired.len() ==> #[trigger] retired[index] < parent
            && before[retired[index] as int].b < parent,
        forall|index: int| 0 <= index < retired.len() ==>
            #[trigger] after[retired[index] as int].b == before[retired[index] as int].b,
        forall|node: int| 0 <= node < before.len() && node != parent ==> #[trigger] after[node].a == before[node].a,
        after[left as int].b == parent, after[right as int].b == parent,
        after[parent as int].a as nat == before[left as int].a as nat + before[right as int].a as nat,
    ensures model::paired(after, seq![right, left] + retired),
{
    let nodes = seq![right, left] + retired;
    assert(nodes.len() % 2 == 0);
    assert forall|index: int| 0 <= index < nodes.len() implies #[trigger] nodes[index] < after.len()
        && after[nodes[index] as int].b < after.len() by {
        if index >= 2 {
            assert(nodes[index] == retired[index - 2]);
        }
    }
    assert forall|pair: int| 0 <= pair && 2 * pair + 1 < nodes.len() implies {
        let second = #[trigger] nodes[2 * pair];
        let first = #[trigger] nodes[2 * pair + 1];
        after[second as int].b == after[first as int].b
            && after[after[second as int].b as int].a as nat
                == after[second as int].a as nat + after[first as int].a as nat
    } by {
        if pair > 0 {
            assert(nodes[2 * pair] == retired[2 * (pair - 1)]);
            assert(nodes[2 * pair + 1] == retired[2 * (pair - 1) + 1]);
        }
    }
}

pub(crate) proof fn paired_node(tree: Seq<Value>, nodes: Seq<u32>, index: nat)
    requires model::paired(tree, nodes), index < nodes.len(),
    ensures model::sibling(index) < nodes.len(), model::sibling(index) <= index + 1,
        tree[nodes[index as int] as int].b == tree[nodes[model::sibling(index) as int] as int].b,
        tree[tree[nodes[index as int] as int].b as int].a as nat
            == tree[nodes[index as int] as int].a as nat + tree[nodes[model::sibling(index) as int] as int].a as nat,
{
    let pair = index / 2;
    assert(2 * pair + 1 < nodes.len());
    if index % 2 == 0 {
        assert(index == 2 * pair);
        assert(model::sibling(index) == 2 * pair + 1);
    } else {
        assert(index == 2 * pair + 1);
        assert(model::sibling(index) == 2 * pair);
    }
}

pub(crate) proof fn ancestor_gain(
    heap: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, start: nat, root: u32,
    leaf_position: nat, position: nat,
)
    requires archive::finished(heap, tree, depths, start, root),
        model::ordered(tree, heap.subrange(start as int, heap.len() as int)),
        model::paired(tree, heap.subrange(start as int + 1, heap.len() as int)),
        start <= position < leaf_position < heap.len(),
        tree[heap[leaf_position as int] as int].b <= heap[position as int],
    ensures tree[root as int].a as int >= tree[heap[position as int] as int].a as int
        + lengths::distance(tree, heap[position as int], root) * tree[heap[leaf_position as int] as int].a,
    decreases position - start,
{
    let node = heap[position as int];
    let leaf = heap[leaf_position as int];
    if position > start {
        let parent = tree[node as int].b as u32;
        let nonroot = heap.subrange(start as int + 1, heap.len() as int);
        let archived = heap.subrange(start as int, heap.len() as int);
        let index = (position - start - 1) as nat;
        assert(nonroot[index as int] == node);
        paired_node(tree, nonroot, index);
        let sibling_position = start + 1 + model::sibling(index);
        assert(nonroot[model::sibling(index) as int] == heap[sibling_position as int]);
        assert(sibling_position <= leaf_position);
        assert(sibling_position != leaf_position);
        assert(archived[sibling_position - start] == heap[sibling_position as int]);
        assert(archived[leaf_position - start] == leaf);
        assert(tree[heap[sibling_position as int] as int].a >= tree[leaf as int].a);
        let earlier = heap.subrange(start as int, position as int);
        let parent_index = choose|index: int| 0 <= index < earlier.len() && #[trigger] earlier[index] == parent;
        assert(heap[start + parent_index] == parent);
        ancestor_gain(heap, tree, depths, start, root, leaf_position, (start + parent_index) as nat);
        let depth = lengths::distance(tree, parent, root);
        let frequency = tree[leaf as int].a as nat;
        assert(tree[parent as int].a as int >= tree[node as int].a as int + frequency);
        assert(lengths::distance(tree, node, root) == 1 + depth);
        assert(tree[root as int].a as int >= tree[parent as int].a as int + depth * frequency);
        assert((1 + depth) * frequency == frequency + depth * frequency) by(nonlinear_arith);
        assert(tree[root as int].a as int >= tree[node as int].a as int
            + lengths::distance(tree, node, root) * tree[leaf as int].a);
    } else {
        assert(node == root);
        assert(lengths::distance(tree, node, root) == 0);
    }
}

pub(crate) proof fn path_product(
    heap: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, start: nat, root: u32, position: nat,
)
    requires archive::finished(heap, tree, depths, start, root),
        model::ordered(tree, heap.subrange(start as int, heap.len() as int)),
        model::paired(tree, heap.subrange(start as int + 1, heap.len() as int)),
        start <= position < heap.len(),
    ensures lengths::distance(tree, heap[position as int], root) * tree[heap[position as int] as int].a
        <= tree[root as int].a <= u16::MAX,
{
    let node = heap[position as int];
    if position > start {
        let parent = tree[node as int].b as u32;
        let nonroot = heap.subrange(start as int + 1, heap.len() as int);
        assert(nonroot[position - start - 1] == node);
        paired_node(tree, nonroot, (position - start - 1) as nat);
        assert(tree[parent as int].a >= tree[node as int].a);
        let earlier = heap.subrange(start as int, position as int);
        let index = choose|index: int| 0 <= index < earlier.len() && #[trigger] earlier[index] == parent;
        assert(heap[start + index] == parent);
        ancestor_gain(heap, tree, depths, start, root, position, (start + index) as nat);
        let depth = lengths::distance(tree, parent, root);
        let frequency = tree[node as int].a as nat;
        assert(lengths::distance(tree, node, root) == 1 + depth);
        assert(tree[root as int].a as int >= tree[parent as int].a as int + depth * frequency);
        assert((1 + depth) * frequency == frequency + depth * frequency) by(nonlinear_arith);
    } else {
        assert(node == root);
        assert(lengths::distance(tree, node, root) == 0);
    }
}

pub(crate) proof fn clamped_product(
    heap: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, start: nat, root: u32,
    position: nat, maximum: nat, assigned: nat,
)
    requires archive::finished(heap, tree, depths, start, root),
        model::ordered(tree, heap.subrange(start as int, heap.len() as int)),
        model::paired(tree, heap.subrange(start as int + 1, heap.len() as int)),
        start <= position < heap.len(),
        assigned <= lengths::clamp(lengths::distance(tree, heap[position as int], root), maximum),
    ensures lengths::clamp(lengths::distance(tree, heap[position as int], root), maximum)
            * tree[heap[position as int] as int].a <= u16::MAX,
        assigned * tree[heap[position as int] as int].a <= u16::MAX,
{
    path_product(heap, tree, depths, start, root, position);
    let depth = lengths::distance(tree, heap[position as int], root);
    let clipped = lengths::clamp(depth, maximum);
    let frequency = tree[heap[position as int] as int].a as nat;
    assert(assigned <= clipped <= depth);
    assert(assigned * frequency <= clipped * frequency <= depth * frequency) by(nonlinear_arith)
        requires assigned <= clipped <= depth, frequency >= 0;
}

pub(crate) proof fn initialize(heap: Seq<u32>, tree: Seq<Value>, used: nat)
    requires used < heap.len(),
        forall|index: int| 1 <= index <= used ==> #[trigger] heap[index] < tree.len(),
    ensures model::state(heap, tree, used, heap.len()),
{
    reveal(model::state);
    assert(heap.subrange(heap.len() as int, heap.len() as int) =~= Seq::<u32>::empty());
}

pub(crate) proof fn advance(
    before_heap: Seq<u32>, after_heap: Seq<u32>, before: Seq<Value>, after: Seq<Value>,
    depths: Seq<u8>, used: nat, end: nat, parent: u32, left: u32, right: u32,
)
    requires 2 <= used, 2 * used <= end <= before_heap.len(),
        before_heap.len() == after_heap.len(), before.len() == after.len(), parent < before.len(),
        archive::ready(before_heap, before, depths, used, end, parent as nat),
        model::state(before_heap, before, used, end),
        before_heap.subrange(1, used as int + 1).contains(left),
        before_heap.subrange(1, used as int + 1).contains(right),
        before[left as int].a <= before[right as int].a,
        after_heap.subrange(end as int - 2, after_heap.len() as int)
            == seq![right, left] + before_heap.subrange(end as int, before_heap.len() as int),
        forall|index: int| 1 <= index < used ==> #[trigger] after_heap[index] < after.len()
            && after[after_heap[index] as int].a >= before[right as int].a,
        forall|node: int| 0 <= node < before.len() && node != parent ==> #[trigger] after[node].a == before[node].a,
        forall|node: int| 0 <= node < before.len() && node != left && node != right ==>
            #[trigger] after[node].b == before[node].b,
        after[left as int].b == parent, after[right as int].b == parent,
        after[parent as int].a as nat == before[left as int].a as nat + before[right as int].a as nat,
    ensures model::state(after_heap, after, (used - 1) as nat, (end - 2) as nat),
{
    reveal(model::state);
    let active = before_heap.subrange(1, used as int + 1);
    let next = after_heap.subrange(1, used as int);
    let retired = before_heap.subrange(end as int, before_heap.len() as int);
    archive_lemmas::active_disjoint(before_heap, before, depths, used, end, parent as nat, left);
    archive_lemmas::active_disjoint(before_heap, before, depths, used, end, parent as nat, right);
    let inventory = archive::inventory(before_heap, used, end);
    assert forall|index: int| 0 <= index < retired.len() implies #[trigger] retired[index] < parent
        && before[retired[index] as int].b < parent by {
        assert(retired[index] == inventory[used + index]);
        assert(retired[index] == before_heap[end + index]);
    }
    let left_index = choose|index: int| 0 <= index < active.len() && #[trigger] active[index] == left;
    let right_index = choose|index: int| 0 <= index < active.len() && #[trigger] active[index] == right;
    assert(active[left_index] == inventory[left_index]);
    assert(active[right_index] == inventory[right_index]);
    assert forall|index: int| 0 <= index < retired.len() implies
        #[trigger] after[retired[index] as int].b == before[retired[index] as int].b by {
        assert(retired[index] != left && retired[index] != right);
    }
    assert forall|index: int| 0 <= index < next.len() implies #[trigger] next[index] < after.len()
        && after[next[index] as int].a >= before[right as int].a by {
        assert(next[index] == after_heap[index + 1]);
    }
    retire(before, after, active, next, retired, left, right);
    retire_pairs(before, after, retired, left, right, parent);
}

}
