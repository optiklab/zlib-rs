use crate::{
    encoder_length_balance_specs as balance, encoder_length_entry_specs as selection,
    encoder_length_histogram_specs as histogram, encoder_tree_weight_specs as weights, Value,
};
use vstd::prelude::*;

verus! {

// DEFLATE, RFC 1951 section 3.2.2: internal length projection assigns sentinel 16 to nodes outside the symbol range.
pub(crate) open spec fn levels(tree: Seq<Value>, max_code: nat) -> spec_fn(u32) -> nat {
    |node: u32| if node <= max_code { tree[node as int].b as nat } else { 16nat }
}

// DEFLATE, RFC 1951 section 3.2.2: internal reassignment bucket counts listed symbols with a given assigned length.
pub(crate) open spec fn bucket(
    tree: Seq<Value>, nodes: Seq<u32>, max_code: nat, bits: nat,
) -> int {
    histogram::bucket(nodes, levels(tree, max_code), bits)
}

// DEFLATE, RFC 1951 section 3.2.2: internal reassignment selects a length by rank from longest histogram bucket to shortest.
pub(crate) open spec fn assigned(counts: Seq<u16>, maximum: nat, rank: nat) -> nat
    recommends maximum < counts.len(),
    decreases maximum,
{
    if maximum == 0 { 0 }
    else if rank < counts[maximum as int] { maximum }
    else { assigned(counts, (maximum - 1) as nat, (rank - counts[maximum as int]) as nat) }
}

// DEFLATE, RFC 1951 section 3.2.2: internal reassignment count totals positive lengths shorter than the current length.
pub(crate) open spec fn lower(counts: Seq<u16>, bits: nat) -> nat {
    balance::count(counts, if bits == 0 { 0 } else { (bits - 1) as nat })
}

// DEFLATE, RFC 1951 section 3.2.2: internal reassignment invariant relates the cursor, remaining count, and completed length buckets.
pub(crate) open spec fn progress(
    tree: Seq<Value>, heap: Seq<u32>, start: nat, cursor: nat, max_code: nat,
    counts: Seq<u16>, bits: nat, remaining: nat,
) -> bool {
    counts.len() == 16 && bits < 16 && remaining <= counts[bits as int]
        && (bits == 0 ==> remaining == 0)
        && start <= cursor <= heap.len()
        && selection::count(heap.subrange(start as int, cursor as int), max_code)
            == lower(counts, bits) + remaining
        && forall|wanted: nat| wanted < 16 ==>
            #[trigger] bucket(tree, heap.subrange(cursor as int, heap.len() as int), max_code, wanted)
                == if wanted > bits { counts[wanted as int] as int }
                    else if wanted == bits { counts[wanted as int] - remaining }
                    else { 0int }
}

// DEFLATE, RFC 1951 section 3.2.1: internal symbol cost multiplies frequency by assigned code length, without extra bits.
pub(crate) open spec fn cost_weight(tree: Seq<Value>, max_code: nat) -> spec_fn(u32) -> int {
    |node: u32| if node <= max_code { (tree[node as int].b as nat * tree[node as int].a as nat) as int }
        else { 0int }
}

// DEFLATE, RFC 1951 section 3.2.1: internal reassignment cost sums frequency-weighted code lengths over listed symbol nodes.
pub(crate) open spec fn cost(tree: Seq<Value>, nodes: Seq<u32>, max_code: nat) -> int {
    weights::sum(nodes, cost_weight(tree, max_code))
}

// DEFLATE, RFC 1951 section 3.2.2: internal reassignment preserves frequencies and lengths outside the selected archive suffix.
pub(crate) open spec fn untouched(
    before: Seq<Value>, after: Seq<Value>, heap: Seq<u32>, cursor: nat, max_code: nat,
) -> bool {
    before.len() == after.len()
        && (forall|node: int| 0 <= node < before.len() ==> #[trigger] after[node].a == before[node].a)
        && (forall|node: int| 0 <= node < before.len()
            && (node > max_code || !heap.subrange(cursor as int, heap.len() as int).contains(node as u32)) ==>
            #[trigger] after[node].b == before[node].b)
}

}
