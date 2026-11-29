use crate::{
    encoder_heap_archive_specs as archive, encoder_heap_inventory_specs as inventory,
    encoder_heap_lengths_specs as lengths, encoder_length_balance_proofs as balance_lemmas,
    encoder_length_balance_specs as balance, encoder_length_entry_proofs as entry,
    encoder_length_entry_specs as selection, encoder_length_histogram_proofs as histogram_lemmas,
    encoder_length_histogram_specs as histogram, huffman_specs as huffman, Value,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn count_zero_suffix(counts: Seq<u16>, start: nat, end: nat)
    requires start <= end < counts.len(),
        forall|index: int| start < index <= end ==> #[trigger] counts[index] == 0,
    ensures balance::count(counts, end) == balance::count(counts, start),
    decreases end - start,
{
    if start < end {
        count_zero_suffix(counts, start, (end - 1) as nat);
    }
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
        max_code + 1 <= huffman::capacity(maximum),
        histogram::histogram(heap.subrange(start as int + 1, heap.len() as int),
            histogram::observed(tree, root, maximum, max_code), counts),
    ensures counts.len() == 16, counts[0] == 0,
        forall|index: int| maximum < index < 16 ==> #[trigger] counts[index] == 0,
        balance::count(counts, maximum) == leaves.len(),
        balance::count(counts, maximum)
            == selection::count(heap.subrange(start as int + 1, heap.len() as int), max_code),
        balance::count(counts, maximum) <= 288,
        balance::count(counts, maximum) <= huffman::capacity(maximum),
        balance::weight(counts, (maximum - 1) as nat, maximum) <= huffman::capacity(maximum),
        lengths::overflows(tree, heap, start + 1, heap.len(), root, maximum)
            == 2 * (balance::weight(counts, maximum, maximum) - huffman::capacity(maximum)),
{
    histogram_lemmas::leaf_histogram(heap, tree, start, root, leaves, first, maximum, max_code, counts);
    histogram_lemmas::tree_totals(heap, tree, depths, start, root, leaves, first, maximum, counts);
    count_zero_suffix(counts, maximum, 15);
    entry::observed_count(heap, tree, depths, start, root, heap.len(), maximum, max_code, counts);
    let nodes = heap.subrange(start as int + 1, heap.len() as int);
    let archived = heap.subrange(start as int, heap.len() as int);
    assert forall|left: int, right: int| 0 <= left < right < nodes.len() implies
        #[trigger] nodes[left] != #[trigger] nodes[right] by {
        assert(archived[left + 1] == nodes[left]);
        assert(archived[right + 1] == nodes[right]);
        assert(archived[left + 1] != archived[right + 1]);
    }
    entry::bounded_count(nodes, max_code);
}

pub(crate) proof fn no_overflow(
    heap: Seq<u32>, tree: Seq<Value>, root: u32, start: nat, maximum: nat, counts: Seq<u16>,
)
    requires counts.len() == 16, 1 <= maximum <= 15,
        forall|index: int| maximum < index < 16 ==> #[trigger] counts[index] == 0,
        lengths::overflows(tree, heap, start + 1, heap.len(), root, maximum) == 0,
        lengths::overflows(tree, heap, start + 1, heap.len(), root, maximum)
            == 2 * (balance::weight(counts, maximum, maximum) - huffman::capacity(maximum)),
    ensures huffman::valid_prefix(counts, 15), huffman::slots(counts, 15) == 0,
{
    balance_lemmas::complete(counts, maximum, 15);
}

}
