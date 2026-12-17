use crate::{
    encoder_length_balance_specs as balance, encoder_length_entry_proofs as selection_lemmas,
    encoder_length_entry_specs as selection, encoder_length_histogram_specs as histogram,
    encoder_length_reassign_specs as model, encoder_tree_weight_proofs as weights,
    encoder_tree_weight_specs as weight_model, Value,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn bucket_frame(
    before: Seq<Value>, after: Seq<Value>, nodes: Seq<u32>, max_code: nat, bits: nat,
)
    requires forall|index: int| 0 <= index < nodes.len() && #[trigger] nodes[index] <= max_code ==>
        after[nodes[index] as int].b == before[nodes[index] as int].b,
    ensures model::bucket(before, nodes, max_code, bits) == model::bucket(after, nodes, max_code, bits),
{
    weights::extensional(nodes, histogram::selected(model::levels(before, max_code), bits),
        histogram::selected(model::levels(after, max_code), bits));
}

pub(crate) proof fn skipped(tree: Seq<Value>, nodes: Seq<u32>, max_code: nat, bits: nat)
    requires bits < 16,
        forall|index: int| 0 <= index < nodes.len() ==> #[trigger] nodes[index] > max_code,
    ensures model::bucket(tree, nodes, max_code, bits) == 0,
{
    weights::extensional(nodes, histogram::selected(model::levels(tree, max_code), bits), |node: u32| 0int);
    weights::zero(nodes);
}

pub(crate) proof fn write_bucket(
    before: Seq<Value>, after: Seq<Value>, heap: Seq<u32>, start: nat,
    old_cursor: nat, cursor: nat, max_code: nat, assigned: u16, wanted: nat,
)
    requires start <= cursor < old_cursor <= heap.len(), wanted < 16, assigned < 16,
        heap.subrange(start as int, heap.len() as int).no_duplicates(),
        forall|index: int| start <= index < heap.len() ==> #[trigger] heap[index] < before.len(),
        heap[cursor as int] <= max_code, after.len() == before.len(),
        after[heap[cursor as int] as int].b == assigned,
        forall|index: int| 0 <= index < before.len() && index != heap[cursor as int] ==>
            #[trigger] after[index].b == before[index].b,
        forall|index: int| cursor < index < old_cursor ==> #[trigger] heap[index] > max_code,
    ensures model::bucket(after, heap.subrange(cursor as int, heap.len() as int), max_code, wanted)
        == model::bucket(before, heap.subrange(old_cursor as int, heap.len() as int), max_code, wanted)
            + if wanted == assigned { 1int } else { 0int },
{
    let node = heap[cursor as int];
    let previous = heap.subrange(old_cursor as int, heap.len() as int);
    let middle = heap.subrange(cursor as int + 1, old_cursor as int);
    let archived = heap.subrange(start as int, heap.len() as int);
    assert forall|index: int| 0 <= index < previous.len() && #[trigger] previous[index] <= max_code implies
        after[previous[index] as int].b == before[previous[index] as int].b by {
        assert(previous[index] == heap[old_cursor + index]);
        assert(archived[old_cursor + index - start] == previous[index]);
        assert(archived[cursor - start] == node);
        assert(archived[old_cursor + index - start] != archived[cursor - start]);
    }
    bucket_frame(before, after, previous, max_code, wanted);
    assert forall|index: int| 0 <= index < middle.len() implies #[trigger] middle[index] > max_code by {
        assert(middle[index] == heap[cursor + 1 + index]);
    }
    skipped(after, middle, max_code, wanted);
    let selected = histogram::selected(model::levels(after, max_code), wanted);
    weights::concat(middle, previous, selected);
    weights::concat(seq![node], middle + previous, selected);
    assert(heap.subrange(cursor as int, heap.len() as int) =~= seq![node] + (middle + previous));
    reveal_with_fuel(weight_model::sum, 2);
}

pub(crate) proof fn count_monotone(counts: Seq<u16>, low: nat, high: nat)
    requires low <= high < counts.len(),
    ensures balance::count(counts, low) <= balance::count(counts, high),
    decreases high - low,
{
    if low < high {
        count_monotone(counts, low, (high - 1) as nat);
    }
}

pub(crate) proof fn assigned_bounds(counts: Seq<u16>, maximum: nat, rank: nat)
    requires maximum < counts.len(), rank < balance::count(counts, maximum),
    ensures 1 <= model::assigned(counts, maximum, rank) <= maximum,
    decreases maximum,
{
    if rank >= counts[maximum as int] {
        assigned_bounds(counts, (maximum - 1) as nat, (rank - counts[maximum as int]) as nat);
    }
}

pub(crate) proof fn assigned_stage(
    counts: Seq<u16>, maximum: nat, bits: nat, remaining: nat,
)
    requires 1 <= bits <= maximum < counts.len(), 0 < remaining <= counts[bits as int],
    ensures balance::count(counts, (bits - 1) as nat) + remaining <= balance::count(counts, maximum),
        model::assigned(counts, maximum,
            (balance::count(counts, maximum) - balance::count(counts, (bits - 1) as nat) - remaining) as nat) == bits,
    decreases maximum - bits,
{
    count_monotone(counts, bits, maximum);
    if maximum > bits {
        assigned_stage(counts, (maximum - 1) as nat, bits, remaining);
    }
}

pub(crate) proof fn count_nonnegative(nodes: Seq<u32>, max_code: nat)
    ensures selection::count(nodes, max_code) >= 0,
{
    weights::monotone(nodes, |node: u32| 0int, selection::selected(max_code));
    weights::zero(nodes);
}

pub(crate) proof fn count_empty(nodes: Seq<u32>, max_code: nat)
    requires selection::count(nodes, max_code) == 0,
    ensures forall|index: int| 0 <= index < nodes.len() ==> #[trigger] nodes[index] > max_code,
{
    assert forall|index: int| 0 <= index < nodes.len() implies #[trigger] nodes[index] > max_code by {
        weights::remove(nodes, index, selection::selected(max_code));
        count_nonnegative(nodes.remove(index), max_code);
    }
}

pub(crate) proof fn begin(
    tree: Seq<Value>, heap: Seq<u32>, start: nat, max_code: nat, counts: Seq<u16>, maximum: nat,
)
    requires start <= heap.len(), counts.len() == 16, 1 <= maximum < 16,
        selection::count(heap.subrange(start as int, heap.len() as int), max_code)
            == balance::count(counts, maximum),
        forall|bits: int| maximum < bits < 16 ==> #[trigger] counts[bits] == 0,
    ensures model::progress(tree, heap, start, heap.len(), max_code, counts, maximum, counts[maximum as int] as nat),
{
    assert(heap.subrange(heap.len() as int, heap.len() as int) =~= Seq::<u32>::empty());
}

pub(crate) proof fn advance(
    tree: Seq<Value>, heap: Seq<u32>, start: nat, cursor: nat, max_code: nat,
    counts: Seq<u16>, bits: nat,
)
    requires model::progress(tree, heap, start, cursor, max_code, counts, bits, 0),
        bits > 0, counts[0] == 0,
    ensures model::progress(tree, heap, start, cursor, max_code, counts,
        (bits - 1) as nat, counts[bits as int - 1] as nat),
{
}

pub(crate) proof fn step(
    before: Seq<Value>, after: Seq<Value>, heap: Seq<u32>, start: nat,
    old_cursor: nat, cursor: nat, max_code: nat, counts: Seq<u16>, bits: u16, remaining: nat,
)
    requires model::progress(before, heap, start, old_cursor, max_code, counts, bits as nat, remaining),
        bits > 0, remaining > 0, start <= cursor < old_cursor,
        heap.subrange(start as int, heap.len() as int).no_duplicates(),
        forall|index: int| start <= index < heap.len() ==> #[trigger] heap[index] < before.len(),
        heap[cursor as int] <= max_code, after.len() == before.len(),
        after[heap[cursor as int] as int].b == bits,
        forall|index: int| 0 <= index < before.len() && index != heap[cursor as int] ==>
            #[trigger] after[index].b == before[index].b,
        forall|index: int| cursor < index < old_cursor ==> #[trigger] heap[index] > max_code,
        selection::count(heap.subrange(start as int, cursor as int), max_code)
            == selection::count(heap.subrange(start as int, old_cursor as int), max_code) - 1,
    ensures model::progress(after, heap, start, cursor, max_code, counts, bits as nat, (remaining - 1) as nat),
{
    assert forall|wanted: nat| wanted < 16 implies
        #[trigger] model::bucket(after, heap.subrange(cursor as int, heap.len() as int), max_code, wanted)
            == if wanted > bits { counts[wanted as int] as int }
                else if wanted == bits { counts[wanted as int] - (remaining - 1) }
                else { 0int } by {
        write_bucket(before, after, heap, start, old_cursor, cursor, max_code, bits, wanted);
    }
}

pub(crate) proof fn finish(
    tree: Seq<Value>, heap: Seq<u32>, start: nat, cursor: nat, max_code: nat, counts: Seq<u16>,
)
    requires model::progress(tree, heap, start, cursor, max_code, counts, 0, 0),
    ensures forall|bits: nat| bits < 16 ==>
        #[trigger] model::bucket(tree, heap.subrange(start as int, heap.len() as int), max_code, bits)
            == counts[bits as int],
{
    let prefix = heap.subrange(start as int, cursor as int);
    let suffix = heap.subrange(cursor as int, heap.len() as int);
    count_empty(prefix, max_code);
    assert(heap.subrange(start as int, heap.len() as int) =~= prefix + suffix);
    assert forall|bits: nat| bits < 16 implies
        #[trigger] model::bucket(tree, heap.subrange(start as int, heap.len() as int), max_code, bits)
            == counts[bits as int] by {
        assert(model::bucket(tree, suffix, max_code, bits) == counts[bits as int]);
        skipped(tree, prefix, max_code, bits);
        weights::concat(prefix, suffix, histogram::selected(model::levels(tree, max_code), bits));
    }
}

pub(crate) proof fn selected_rank(
    heap: Seq<u32>, start: nat, old_cursor: nat, cursor: nat, max_code: nat,
    counts: Seq<u16>, maximum: nat, bits: nat, remaining: nat,
)
    requires start <= cursor < old_cursor <= heap.len(),
        1 <= bits <= maximum < counts.len(), 0 < remaining <= counts[bits as int],
        heap[cursor as int] <= max_code,
        selection::count(heap.subrange(start as int, heap.len() as int), max_code)
            == balance::count(counts, maximum),
        selection::count(heap.subrange(start as int, old_cursor as int), max_code)
            == model::lower(counts, bits) + remaining,
        selection::count(heap.subrange(start as int, cursor as int), max_code)
            == selection::count(heap.subrange(start as int, old_cursor as int), max_code) - 1,
    ensures model::assigned(counts, maximum,
        selection::count(heap.subrange(cursor as int + 1, heap.len() as int), max_code) as nat) == bits,
{
    let through = heap.subrange(start as int, cursor as int + 1);
    let suffix = heap.subrange(cursor as int + 1, heap.len() as int);
    assert(through.drop_last() =~= heap.subrange(start as int, cursor as int));
    assert(through.last() == heap[cursor as int]);
    assert(heap.subrange(start as int, heap.len() as int) =~= through + suffix);
    weights::concat(through, suffix, selection::selected(max_code));
    count_nonnegative(suffix, max_code);
    assigned_stage(counts, maximum, bits, remaining);
}

pub(crate) proof fn cost_nonnegative(tree: Seq<Value>, nodes: Seq<u32>, max_code: nat)
    requires forall|index: int| 0 <= index < nodes.len() ==> #[trigger] nodes[index] < tree.len(),
    ensures model::cost(tree, nodes, max_code) >= 0,
{
    weights::monotone(nodes, |node: u32| 0int, model::cost_weight(tree, max_code));
    weights::zero(nodes);
}

pub(crate) proof fn cost_contains(tree: Seq<Value>, nodes: Seq<u32>, index: int, max_code: nat)
    requires 0 <= index < nodes.len(), nodes[index] <= max_code,
        forall|position: int| 0 <= position < nodes.len() ==> #[trigger] nodes[position] < tree.len(),
    ensures model::cost(tree, nodes, max_code) >= tree[nodes[index] as int].b * tree[nodes[index] as int].a,
{
    weights::remove(nodes, index, model::cost_weight(tree, max_code));
    assert forall|position: int| 0 <= position < nodes.remove(index).len() implies
        #[trigger] nodes.remove(index)[position] < tree.len() by {
        let original = if position < index { position } else { position + 1 };
        assert(nodes.remove(index)[position] == nodes[original]);
    }
    cost_nonnegative(tree, nodes.remove(index), max_code);
}

pub(crate) proof fn cost_write(
    before: Seq<Value>, after: Seq<Value>, nodes: Seq<u32>, index: int, max_code: nat,
)
    requires 0 <= index < nodes.len(), nodes.no_duplicates(), nodes[index] <= max_code,
        before.len() == after.len(),
        forall|position: int| 0 <= position < nodes.len() ==> #[trigger] nodes[position] < before.len(),
        forall|node: int| 0 <= node < before.len() ==> #[trigger] after[node].a == before[node].a,
        forall|node: int| 0 <= node < before.len() && node != nodes[index] ==>
            #[trigger] after[node].b == before[node].b,
    ensures model::cost(after, nodes, max_code) + before[nodes[index] as int].b * before[nodes[index] as int].a
        == model::cost(before, nodes, max_code) + after[nodes[index] as int].b * after[nodes[index] as int].a,
{
    selection_lemmas::remove_unique(nodes, index);
    let remaining = nodes.remove(index);
    assert forall|position: int| 0 <= position < remaining.len() implies
        model::cost_weight(before, max_code)(#[trigger] remaining[position])
            == model::cost_weight(after, max_code)(remaining[position]) by {
        let original = if position < index { position } else { position + 1 };
        assert(remaining[position] == nodes[original]);
    }
    weights::extensional(remaining, model::cost_weight(before, max_code), model::cost_weight(after, max_code));
    weights::remove(nodes, index, model::cost_weight(before, max_code));
    weights::remove(nodes, index, model::cost_weight(after, max_code));
}

pub(crate) proof fn fresh(
    before: Seq<Value>, current: Seq<Value>, heap: Seq<u32>, start: nat,
    old_cursor: nat, cursor: nat, max_code: nat,
)
    requires model::untouched(before, current, heap, old_cursor, max_code),
        start <= cursor < old_cursor <= heap.len(), heap[cursor as int] < before.len(),
        heap.subrange(start as int, heap.len() as int).no_duplicates(),
    ensures current[heap[cursor as int] as int].b == before[heap[cursor as int] as int].b,
{
    let archived = heap.subrange(start as int, heap.len() as int);
    let previous = heap.subrange(old_cursor as int, heap.len() as int);
    let node = heap[cursor as int];
    assert forall|index: int| 0 <= index < previous.len() implies #[trigger] previous[index] != node by {
        assert(previous[index] == archived[old_cursor + index - start]);
        assert(node == archived[cursor - start]);
        assert(archived[old_cursor + index - start] != archived[cursor - start]);
    }
}

pub(crate) proof fn frame_step(
    original: Seq<Value>, before: Seq<Value>, after: Seq<Value>, heap: Seq<u32>,
    old_cursor: nat, cursor: nat, max_code: nat,
)
    requires model::untouched(original, before, heap, old_cursor, max_code),
        cursor < old_cursor <= heap.len(), max_code < 288,
        heap[cursor as int] <= max_code, heap[cursor as int] < before.len(),
        after.len() == before.len(),
        forall|node: int| 0 <= node < before.len() ==> #[trigger] after[node].a == before[node].a,
        forall|node: int| 0 <= node < before.len() && node != heap[cursor as int] ==>
            #[trigger] after[node].b == before[node].b,
    ensures model::untouched(original, after, heap, cursor, max_code),
{
    let previous = heap.subrange(old_cursor as int, heap.len() as int);
    let processed = heap.subrange(cursor as int, heap.len() as int);
    assert(processed[0] == heap[cursor as int]);
    assert forall|node: int| 0 <= node < before.len()
        && (node > max_code || !processed.contains(node as u32)) implies
        #[trigger] after[node].b == original[node].b by {
        if node <= max_code {
            assert forall|index: int| 0 <= index < previous.len() implies #[trigger] previous[index] != node as u32 by {
                assert(previous[index] == processed[old_cursor + index - cursor]);
            }
        }
    }
}

pub(crate) proof fn frame_widen(
    original: Seq<Value>, current: Seq<Value>, heap: Seq<u32>, start: nat, cursor: nat, max_code: nat,
)
    requires model::untouched(original, current, heap, cursor, max_code), start <= cursor <= heap.len(),
    ensures model::untouched(original, current, heap, start, max_code),
{
    let previous = heap.subrange(cursor as int, heap.len() as int);
    let archived = heap.subrange(start as int, heap.len() as int);
    assert forall|node: int| 0 <= node < original.len()
        && (node > max_code || !archived.contains(node as u32)) implies
        #[trigger] current[node].b == original[node].b by {
        assert forall|index: int| 0 <= index < previous.len() implies
            archived.contains(#[trigger] previous[index]) by {
            assert(previous[index] == archived[cursor + index - start]);
        }
    }
}

}
