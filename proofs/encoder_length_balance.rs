use crate::{encoder_length_balance_specs as model, huffman_proofs, huffman_specs as huffman};
use vstd::prelude::*;

verus! {

pub(crate) proof fn frame(before: Seq<u16>, after: Seq<u16>, end: nat, maximum: nat)
    requires end <= maximum, end < before.len(), end < after.len(),
        forall|index: int| 1 <= index <= end ==> #[trigger] after[index] == before[index],
    ensures model::count(before, end) == model::count(after, end),
        model::weight(before, end, maximum) == model::weight(after, end, maximum),
    decreases end,
{
    if end > 0 {
        frame(before, after, (end - 1) as nat, maximum);
    }
}

pub(crate) proof fn update(
    before: Seq<u16>, after: Seq<u16>, end: nat, maximum: nat, index: nat,
)
    requires 1 <= index <= end <= maximum, end < before.len(), end < after.len(),
        forall|other: int| 1 <= other <= end && other != index ==>
            #[trigger] after[other] == before[other],
    ensures model::count(after, end) + before[index as int]
            == model::count(before, end) + after[index as int],
        model::weight(after, end, maximum) + before[index as int] * huffman::capacity((maximum - index) as nat)
            == model::weight(before, end, maximum) + after[index as int] * huffman::capacity((maximum - index) as nat),
    decreases end,
{
    if index == end {
        frame(before, after, (end - 1) as nat, maximum);
    } else {
        update(before, after, (end - 1) as nat, maximum, index);
    }
}

pub(crate) proof fn delta(before: Seq<u16>, after: Seq<u16>, end: nat, maximum: nat, index: nat)
    requires 1 <= index <= end <= maximum, end < before.len(), end < after.len(),
        forall|other: int| 1 <= other <= end && other != index ==>
            #[trigger] after[other] == before[other],
    ensures model::count(after, end) as int - model::count(before, end)
            == after[index as int] as int - before[index as int],
        model::weight(after, end, maximum) - model::weight(before, end, maximum)
            == (after[index as int] as int - before[index as int]) * huffman::capacity((maximum - index) as nat),
{
    update(before, after, end, maximum, index);
    let old_weight = model::weight(before, end, maximum);
    let new_weight = model::weight(after, end, maximum);
    let old_count = before[index as int] as int;
    let new_count = after[index as int] as int;
    let capacity = huffman::capacity((maximum - index) as nat);
    assert(new_weight - old_weight == (new_count - old_count) * capacity) by (nonlinear_arith)
        requires new_weight + old_count * capacity == old_weight + new_count * capacity;
}

pub(crate) proof fn slots_weight(counts: Seq<u16>, end: nat, maximum: nat)
    requires end <= maximum, end < counts.len(),
    ensures huffman::slots(counts, end) * huffman::capacity((maximum - end) as nat)
        + model::weight(counts, end, maximum) == huffman::capacity(maximum),
    decreases end,
{
    if end > 0 {
        slots_weight(counts, (end - 1) as nat, maximum);
        let slots = huffman::slots(counts, (end - 1) as nat);
        let weight = model::weight(counts, (end - 1) as nat, maximum);
        let capacity = huffman::capacity((maximum - end) as nat);
        let count = counts[end as int] as int;
        assert(huffman::capacity((maximum - end + 1) as nat) == 2 * capacity);
        assert((2 * slots - count) * capacity + weight + count * capacity
            == slots * (2 * capacity) + weight) by (nonlinear_arith);
    }
}

pub(crate) proof fn entry_bound(counts: Seq<u16>, end: nat, index: nat)
    requires 1 <= index <= end < counts.len(),
    ensures counts[index as int] <= model::count(counts, end),
    decreases end,
{
    if index < end {
        entry_bound(counts, (end - 1) as nat, index);
    }
}

pub(crate) proof fn nonnegative(counts: Seq<u16>, end: nat, maximum: nat)
    requires end <= maximum, end < counts.len(),
    ensures model::weight(counts, end, maximum) >= 0,
    decreases end,
{
    if end > 0 {
        nonnegative(counts, (end - 1) as nat, maximum);
        huffman_proofs::capacity_positive((maximum - end) as nat);
        assert(counts[end as int] * huffman::capacity((maximum - end) as nat) >= 0)
            by (nonlinear_arith)
            requires counts[end as int] >= 0, huffman::capacity((maximum - end) as nat) > 0;
    }
}

pub(crate) proof fn zero_prefix(counts: Seq<u16>, end: nat, maximum: nat)
    requires end <= maximum, end < counts.len(),
        forall|index: int| 1 <= index <= end ==> #[trigger] counts[index] == 0,
    ensures model::count(counts, end) == 0, model::weight(counts, end, maximum) == 0,
    decreases end,
{
    if end > 0 {
        zero_prefix(counts, (end - 1) as nat, maximum);
        assert(counts[end as int] == 0);
        assert(counts[end as int] * huffman::capacity((maximum - end) as nat) == 0)
            by (nonlinear_arith) requires counts[end as int] == 0;
    }
}

pub(crate) proof fn shorter_leaf(counts: Seq<u16>, maximum: nat)
    requires 1 <= maximum < counts.len(),
        model::count(counts, maximum) <= huffman::capacity(maximum),
        model::weight(counts, maximum, maximum) > huffman::capacity(maximum),
    ensures exists|level: nat| 1 <= level < maximum && #[trigger] counts[level as int] > 0,
{
    if !(exists|level: nat| 1 <= level < maximum && #[trigger] counts[level as int] > 0) {
        assert forall|index: int| 1 <= index < maximum implies #[trigger] counts[index] == 0 by {
            assert(!(counts[index] > 0));
        }
        zero_prefix(counts, (maximum - 1) as nat, maximum);
    }
}

pub(crate) proof fn maximum_leaf(counts: Seq<u16>, maximum: nat)
    requires 1 <= maximum < counts.len(),
        model::weight(counts, (maximum - 1) as nat, maximum) <= huffman::capacity(maximum),
        model::weight(counts, maximum, maximum) > huffman::capacity(maximum),
    ensures counts[maximum as int] > 0,
{
}

pub(crate) proof fn prefix_from_slots(counts: Seq<u16>, end: nat)
    requires end < counts.len(), huffman::slots(counts, end) >= 0,
    ensures huffman::valid_prefix(counts, end),
    decreases end,
{
    if end > 0 {
        prefix_from_slots(counts, (end - 1) as nat);
        huffman_proofs::extend_valid_prefix(counts, end);
    }
}

pub(crate) proof fn complete(counts: Seq<u16>, maximum: nat, end: nat)
    requires 1 <= maximum <= end < counts.len(),
        model::weight(counts, maximum, maximum) == huffman::capacity(maximum),
        forall|index: int| maximum < index <= end ==> #[trigger] counts[index] == 0,
    ensures huffman::valid_prefix(counts, end), huffman::slots(counts, end) == 0,
    decreases end - maximum,
{
    if end == maximum {
        slots_weight(counts, maximum, maximum);
        prefix_from_slots(counts, maximum);
    } else {
        complete(counts, maximum, (end - 1) as nat);
        huffman_proofs::extend_valid_prefix(counts, end);
    }
}

}
