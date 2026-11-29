use crate::{encoder_heap_archive_specs as archive, encoder_heap_lengths_specs as model, Value};
use vstd::prelude::*;

verus! {

pub(crate) proof fn archived_distance(
    heap: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, start: nat, root: u32, position: int,
)
    requires archive::finished(heap, tree, depths, start, root), start <= position < heap.len(),
    ensures model::distance(tree, heap[position], root)
            <= depths[root as int] - depths[heap[position] as int],
        position > start ==> model::distance(tree, heap[position], root) > 0
            && model::distance(tree, heap[position], root)
                == model::distance(tree, tree[heap[position] as int].b as u32, root) + 1,
    decreases position - start,
{
    if position > start {
        let parent = tree[heap[position] as int].b as u32;
        let earlier = heap.subrange(start as int, position);
        let index = choose|index: int| 0 <= index < earlier.len() && #[trigger] earlier[index] == parent;
        assert(heap[start as int + index] == parent);
        archived_distance(heap, tree, depths, start, root, start as int + index);
    }
}

pub(crate) proof fn clamped_step(parent: nat, limit: nat)
    ensures model::clamp(parent + 1, limit) == model::clamp(model::clamp(parent, limit) + 1, limit),
        (model::clamp(parent, limit) + 1 > limit <==> parent + 1 > limit),
{
}

pub(crate) proof fn initialize(
    original: Seq<Value>, current: Seq<Value>, heap: Seq<u32>, depths: Seq<u8>,
    start: nat, root: u32, limit: nat,
)
    requires archive::finished(heap, original, depths, start, root),
        current.len() == original.len(), current[root as int].b == 0,
        forall|index: int| 0 <= index < original.len() ==>
            #[trigger] current[index].a == original[index].a,
        forall|index: int| 0 <= index < original.len() && index != root ==>
            #[trigger] current[index].b == original[index].b,
    ensures model::prefix(original, current, heap, start, start + 1, root, limit),
{
    let nodes = heap.subrange(start as int, heap.len() as int);
    assert(nodes[0] == root);
    assert(nodes.contains(root));
    assert forall|index: int| start <= index < heap.len() implies
        #[trigger] current[heap[index] as int].b == if index < start + 1 {
            model::clamp(model::distance(original, heap[index], root), limit)
        } else { original[heap[index] as int].b as nat } by {
        if index > start {
            assert(nodes[index - start] == heap[index]);
            assert(nodes[index - start] != nodes[0]);
        }
    }
}

pub(crate) proof fn parent_ready(
    original: Seq<Value>, current: Seq<Value>, heap: Seq<u32>, depths: Seq<u8>,
    start: nat, position: nat, root: u32, limit: nat,
)
    requires archive::finished(heap, original, depths, start, root),
        model::prefix(original, current, heap, start, position, root, limit), position < heap.len(),
        1 <= limit <= 15,
    ensures heap[position as int] < current.len(),
        current[heap[position as int] as int].b == original[heap[position as int] as int].b,
        current[heap[position as int] as int].b < current.len(),
        current[heap[position as int] as int].b != heap[position as int],
        current[current[heap[position as int] as int].b as int].b <= limit,
        model::clamp(current[current[heap[position as int] as int].b as int].b as nat + 1, limit)
            == model::clamp(model::distance(original, heap[position as int], root), limit),
        (current[current[heap[position as int] as int].b as int].b == limit
            <==> model::distance(original, heap[position as int], root) > limit),
{
    let child = heap[position as int];
    let parent = original[child as int].b as u32;
    let earlier = heap.subrange(start as int, position as int);
    let index = choose|index: int| 0 <= index < earlier.len() && #[trigger] earlier[index] == parent;
    assert(heap[start as int + index] == parent);
    assert(current[parent as int].b == model::clamp(model::distance(original, parent, root), limit));
    archived_distance(heap, original, depths, start, root, position as int);
    clamped_step(model::distance(original, parent, root), limit);
}

pub(crate) proof fn advance(
    original: Seq<Value>, before: Seq<Value>, after: Seq<Value>, heap: Seq<u32>, depths: Seq<u8>,
    start: nat, position: nat, root: u32, limit: nat,
)
    requires archive::finished(heap, original, depths, start, root),
        model::prefix(original, before, heap, start, position, root, limit), position < heap.len(),
        1 <= limit <= 15, after.len() == before.len(),
        after[heap[position as int] as int].b as nat
            == model::clamp(before[before[heap[position as int] as int].b as int].b as nat + 1, limit),
        forall|index: int| 0 <= index < before.len() ==> #[trigger] after[index].a == before[index].a,
        forall|index: int| 0 <= index < before.len() && index != heap[position as int] ==>
            #[trigger] after[index].b == before[index].b,
    ensures model::prefix(original, after, heap, start, position + 1, root, limit),
{
    parent_ready(original, before, heap, depths, start, position, root, limit);
    let nodes = heap.subrange(start as int, heap.len() as int);
    assert(nodes[position - start] == heap[position as int]);
    assert(nodes.contains(heap[position as int]));
    assert forall|index: int| start <= index < heap.len() implies
        #[trigger] after[heap[index] as int].b == if index < position + 1 {
            model::clamp(model::distance(original, heap[index], root), limit)
        } else { original[heap[index] as int].b as nat } by {
        if index != position {
            assert(nodes[index - start] == heap[index]);
            assert(nodes[index - start] != nodes[position - start]);
        }
    }
}

pub(crate) proof fn overflow_bound(
    tree: Seq<Value>, heap: Seq<u32>, start: nat, end: nat, root: u32, limit: nat,
)
    requires start <= end <= heap.len(),
    ensures model::overflows(tree, heap, start, end, root, limit) <= end - start,
    decreases end,
{
    if end > start {
        overflow_bound(tree, heap, start, (end - 1) as nat, root, limit);
    }
}

pub(crate) proof fn overflow_step(
    original: Seq<Value>, current: Seq<Value>, heap: Seq<u32>, depths: Seq<u8>,
    start: nat, position: nat, root: u32, limit: nat, overflow: i32,
)
    requires archive::finished(heap, original, depths, start, root),
        model::prefix(original, current, heap, start, position, root, limit), position < heap.len(),
        1 <= limit <= 15, heap.len() <= i32::MAX,
        overflow == model::overflows(original, heap, start + 1, position, root, limit),
    ensures 0 <= overflow < i32::MAX,
        model::overflows(original, heap, start + 1, position + 1, root, limit)
            == overflow + if current[current[heap[position as int] as int].b as int].b == limit {
                1int
            } else { 0int },
{
    overflow_bound(original, heap, start + 1, position, root, limit);
    parent_ready(original, current, heap, depths, start, position, root, limit);
}

}
