use crate::{
    encoder_heap_archive_specs as archive, encoder_heap_lengths_proofs as length_lemmas,
    encoder_length_balance_specs as balance, encoder_length_entry_specs as model,
    encoder_length_histogram_proofs as histogram_lemmas,
    encoder_length_histogram_specs as histogram, encoder_tree_weight_proofs as weights, Value,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn remove_unique(nodes: Seq<u32>, index: int)
    requires nodes.no_duplicates(), 0 <= index < nodes.len(),
    ensures nodes.remove(index).no_duplicates(), !nodes.remove(index).contains(nodes[index]),
{
    let remaining = nodes.remove(index);
    assert forall|left: int, right: int| 0 <= left < right < remaining.len() implies
        #[trigger] remaining[left] != #[trigger] remaining[right] by {
        let old_left = if left < index { left } else { left + 1 };
        let old_right = if right < index { right } else { right + 1 };
        assert(nodes[old_left] != nodes[old_right]);
    }
    assert forall|other: int| 0 <= other < remaining.len() implies
        #[trigger] remaining[other] != nodes[index] by {
        let original = if other < index { other } else { other + 1 };
        assert(nodes[original] != nodes[index]);
    }
}

pub(crate) proof fn bounded_count(nodes: Seq<u32>, max_code: nat)
    requires nodes.no_duplicates(), max_code <= u32::MAX,
    ensures model::count(nodes, max_code) <= max_code + 1,
    decreases max_code,
{
    let wanted = max_code as u32;
    let remaining = if nodes.contains(wanted) {
        let index = choose|index: int| 0 <= index < nodes.len() && #[trigger] nodes[index] == wanted;
        remove_unique(nodes, index);
        weights::remove(nodes, index, model::selected(max_code));
        nodes.remove(index)
    } else {
        nodes
    };
    assert(!remaining.contains(wanted));
    if max_code == 0 {
        weights::extensional(remaining, model::selected(max_code), |node: u32| 0int);
        weights::zero(remaining);
    } else {
        bounded_count(remaining, (max_code - 1) as nat);
        weights::extensional(remaining, model::selected(max_code), model::selected((max_code - 1) as nat));
    }
}

pub(crate) proof fn room_for_leaf(nodes: Seq<u32>, node: u32, max_code: nat)
    requires nodes.no_duplicates(), !nodes.contains(node), node <= max_code < 288,
    ensures model::count(nodes, max_code) < 288,
{
    assert(nodes.push(node).no_duplicates());
    bounded_count(nodes.push(node), max_code);
    assert(nodes.push(node).drop_last() =~= nodes);
}

pub(crate) proof fn observed_count(
    heap: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, start: nat, root: u32,
    position: nat, maximum: nat, max_code: nat, counts: Seq<u16>,
)
    requires archive::finished(heap, tree, depths, start, root),
        start < position <= heap.len(), 1 <= maximum <= 15,
        histogram::histogram(heap.subrange(start as int + 1, position as int),
            histogram::observed(tree, root, maximum, max_code), counts),
    ensures balance::count(counts, 15)
        == model::count(heap.subrange(start as int + 1, position as int), max_code),
{
    let nodes = heap.subrange(start as int + 1, position as int);
    let level = histogram::observed(tree, root, maximum, max_code);
    histogram_lemmas::prefix(nodes, level, counts, 15, 15);
    assert forall|index: int| 0 <= index < nodes.len() implies
        (if 1 <= level(#[trigger] nodes[index]) <= 15 { 1int } else { 0int })
            == model::selected(max_code)(nodes[index]) by {
        assert(nodes[index] == heap[start + 1 + index]);
        length_lemmas::archived_distance(heap, tree, depths, start, root, start + 1 + index);
    }
    weights::extensional(nodes,
        |node: u32| if 1 <= level(node) <= 15 { 1int } else { 0int },
        model::selected(max_code));
}

pub(crate) proof fn increment_ready(
    heap: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, start: nat, root: u32,
    position: nat, maximum: nat, max_code: nat, counts: Seq<u16>,
)
    requires archive::finished(heap, tree, depths, start, root),
        start < position < heap.len(), 1 <= maximum <= 15, max_code < 288,
        histogram::histogram(heap.subrange(start as int + 1, position as int),
            histogram::observed(tree, root, maximum, max_code), counts),
        heap[position as int] <= max_code,
    ensures balance::count(counts, 15) < 288,
{
    let nodes = heap.subrange(start as int + 1, position as int);
    let archive = heap.subrange(start as int, heap.len() as int);
    assert forall|left: int, right: int| 0 <= left < right < nodes.len() implies
        #[trigger] nodes[left] != #[trigger] nodes[right] by {
        assert(archive[left + 1] == nodes[left]);
        assert(archive[right + 1] == nodes[right]);
        assert(archive[left + 1] != archive[right + 1]);
    }
    assert forall|index: int| 0 <= index < nodes.len() implies
        #[trigger] nodes[index] != heap[position as int] by {
        assert(archive[index + 1] == nodes[index]);
        assert(archive[position - start] == heap[position as int]);
        assert(archive[index + 1] != archive[position - start]);
    }
    observed_count(heap, tree, depths, start, root, position, maximum, max_code, counts);
    room_for_leaf(nodes, heap[position as int], max_code);
}

}
