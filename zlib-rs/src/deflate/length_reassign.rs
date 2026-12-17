#[cfg(verus_keep_ghost)]
use crate::{
    encoder_length_balance_specs as balance, encoder_length_entry_specs as selection,
    encoder_length_reassign_proofs as lemmas, encoder_length_reassign_specs as model,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::{length_leaf, Value};

#[cfg_attr(verus_keep_ghost, verus_spec(
    requires node < old(tree).len(), 1 <= bits <= 15,
        1 <= old(tree)@[node as int].b <= 15,
        old(tree)@[node as int].b != bits ==> {
            let frequency = old(tree)@[node as int].a as nat;
            bits * frequency <= u16::MAX
                && old(tree)@[node as int].b * frequency <= u16::MAX
                && *old(optimal) as int + bits * frequency <= usize::MAX
                && *old(optimal) as int + bits * frequency >= old(tree)@[node as int].b * frequency
        },
    ensures final(tree).len() == old(tree).len(), final(tree)@[node as int].b == bits,
        *final(optimal) as int + old(tree)@[node as int].b * old(tree)@[node as int].a
            == *old(optimal) as int + bits * old(tree)@[node as int].a,
        forall|index: int| 0 <= index < old(tree).len() ==>
            #[trigger] final(tree)@[index].a == old(tree)@[index].a,
        forall|index: int| 0 <= index < old(tree).len() && index != node ==>
            #[trigger] final(tree)@[index].b == old(tree)@[index].b,
))]
pub(super) fn write(tree: &mut [Value], node: usize, bits: u16, optimal: &mut usize) {
    if tree[node].b != bits {
        *optimal += (bits * tree[node].a) as usize;
        *optimal -= (tree[node].b * tree[node].a) as usize;
        tree[node].b = bits;
    }
}

#[allow(clippy::too_many_arguments)]
#[cfg_attr(verus_keep_ghost, verifier::loop_isolation(false))]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires start <= heap.len(), heap.len() <= 575, max_code < 288, 1 <= maximum <= 15,
        counts@[0] == 0,
        forall|bits: int| maximum < bits < 16 ==> #[trigger] counts@[bits] == 0,
        heap@.subrange(start as int, heap.len() as int).no_duplicates(),
        forall|position: int| start <= position < heap.len() ==> #[trigger] heap@[position] < old(tree).len(),
        forall|position: int| start <= position < heap.len() && #[trigger] heap@[position] <= max_code ==>
            1 <= old(tree)@[heap@[position] as int].b <= 15,
        selection::count(heap@.subrange(start as int, heap.len() as int), max_code as nat)
            == balance::count(counts@, maximum as nat),
        forall|position: int| start <= position < heap.len() && #[trigger] heap@[position] <= max_code ==> {
            let node = heap@[position] as int;
            let assigned = model::assigned(counts@, maximum as nat,
                selection::count(heap@.subrange(position + 1, heap.len() as int), max_code as nat) as nat);
            old(tree)@[node].b != assigned ==>
                assigned * old(tree)@[node].a <= u16::MAX
                    && old(tree)@[node].b * old(tree)@[node].a <= u16::MAX
        },
        *old(optimal) as int >= model::cost(old(tree)@, heap@.subrange(start as int, heap.len() as int), max_code as nat),
        *old(optimal) as int + (heap.len() - start) * 65535 <= usize::MAX,
    ensures model::untouched(old(tree)@, final(tree)@, heap@, start as nat, max_code as nat),
        *final(optimal) as int + model::cost(old(tree)@, heap@.subrange(start as int, heap.len() as int), max_code as nat)
            == *old(optimal) as int + model::cost(final(tree)@, heap@.subrange(start as int, heap.len() as int), max_code as nat),
        forall|bits: nat| bits < 16 ==>
            #[trigger] model::bucket(final(tree)@, heap@.subrange(start as int, heap.len() as int), max_code as nat, bits)
                == counts@[bits as int],
))]
pub(super) fn run(
    tree: &mut [Value],
    heap: &[u32],
    start: usize,
    max_code: usize,
    maximum: usize,
    counts: &[u16; 16],
    optimal: &mut usize,
) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost original = tree@;
        let ghost initial = *optimal;
        let ghost archived = heap@.subrange(start as int, heap.len() as int);
    }
    let mut cursor = heap.len();
    let mut bits = maximum;
    #[cfg(verus_keep_ghost)]
    proof! {
        lemmas::begin(tree@, heap@, start as nat, max_code as nat, counts@, maximum as nat);
    }
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant start <= cursor <= heap.len(), bits <= maximum,
            model::progress(tree@, heap@, start as nat, cursor as nat, max_code as nat, counts@,
                bits as nat, counts@[bits as int] as nat),
            model::untouched(original, tree@, heap@, cursor as nat, max_code as nat),
            *optimal as int + model::cost(original, archived, max_code as nat)
                == initial as int + model::cost(tree@, archived, max_code as nat),
            *optimal as int <= initial as int + (heap.len() - cursor) * 65535,
        decreases bits,
    ))]
    while bits > 0 {
        let mut remaining = counts[bits];
        #[cfg_attr(verus_keep_ghost, verus_spec(
            invariant start <= cursor <= heap.len(), 1 <= bits <= maximum,
                model::progress(tree@, heap@, start as nat, cursor as nat, max_code as nat, counts@,
                    bits as nat, remaining as nat),
                model::untouched(original, tree@, heap@, cursor as nat, max_code as nat),
                *optimal as int + model::cost(original, archived, max_code as nat)
                    == initial as int + model::cost(tree@, archived, max_code as nat),
                *optimal as int <= initial as int + (heap.len() - cursor) * 65535,
            decreases remaining,
        ))]
        while remaining > 0 {
            #[cfg(verus_keep_ghost)]
            proof_decl! {
                let ghost before = tree@;
                let ghost old_cursor = cursor;
                let ghost old_optimal = *optimal;
            }
            let node = length_leaf::take(heap, start, &mut cursor, max_code);
            #[cfg(verus_keep_ghost)]
            proof! {
                lemmas::fresh(original, tree@, heap@, start as nat, old_cursor as nat, cursor as nat, max_code as nat);
                lemmas::selected_rank(heap@, start as nat, old_cursor as nat, cursor as nat, max_code as nat,
                    counts@, maximum as nat, bits as nat, remaining as nat);
                assert(archived[cursor - start] == node);
                lemmas::cost_contains(tree@, archived, (cursor - start) as int, max_code as nat);
                assert(tree@[node as int].a == original[node as int].a);
                assert(tree@[node as int].b == original[node as int].b);
                if tree@[node as int].b != bits {
                    assert(bits * tree@[node as int].a <= u16::MAX);
                    assert(tree@[node as int].b * tree@[node as int].a <= u16::MAX);
                    assert(*optimal as int >= tree@[node as int].b * tree@[node as int].a);
                    assert(*optimal as int + bits * tree@[node as int].a <= usize::MAX);
                }
            }
            write(tree, node, bits as u16, optimal);
            #[cfg(verus_keep_ghost)]
            proof! {
                lemmas::cost_write(before, tree@, archived, (cursor - start) as int, max_code as nat);
                assert(*optimal as int + model::cost(original, archived, max_code as nat)
                    == initial as int + model::cost(tree@, archived, max_code as nat));
                lemmas::frame_step(original, before, tree@, heap@, old_cursor as nat, cursor as nat, max_code as nat);
                lemmas::step(before, tree@, heap@, start as nat, old_cursor as nat, cursor as nat,
                    max_code as nat, counts@, bits as u16, remaining as nat);
                if before[node as int].b != bits {
                    assert(bits * before[node as int].a <= u16::MAX);
                } else {
                    assert(*optimal == old_optimal);
                }
                assert(*optimal as int <= old_optimal as int + 65535);
            }
            remaining -= 1;
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            lemmas::advance(tree@, heap@, start as nat, cursor as nat, max_code as nat, counts@, bits as nat);
        }
        bits -= 1;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        lemmas::finish(tree@, heap@, start as nat, cursor as nat, max_code as nat, counts@);
        lemmas::frame_widen(original, tree@, heap@, start as nat, cursor as nat, max_code as nat);
    }
}
