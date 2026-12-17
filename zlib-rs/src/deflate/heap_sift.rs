#[cfg(verus_keep_ghost)]
use crate::{encoder_heap_order_proofs as lemmas, encoder_heap_order_specs as model};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::Value;

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires node < tree.len(), node < depths.len(),
    ensures result as nat == model::priority(tree@[node as int].a, depths@[node as int]),
))]
fn packed(tree: &[Value], depths: &[u8], node: u32) -> u32 {
    let frequency = tree[node as usize].a;
    let depth = depths[node as usize];
    let result = (frequency as u32) << 8 | depth as u32;
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(((frequency as u32) << 8 | depth as u32)
            == (depth as u32 | (frequency as u32) << 8)) by (bit_vector);
        assert((((frequency as u32) << 8) | depth as u32) as u64
            == frequency as u64 * 256 + depth as u64) by (bit_vector);
    }
    result
}

#[cfg_attr(verus_keep_ghost, verifier::loop_isolation(false))]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires 1 <= root <= used <= 288,
        model::valid(old(heap)@, tree@, depths@, used as nat),
        model::ordered_from(old(heap)@, tree@, depths@, used as nat, root as nat + 1),
    ensures final(heap).len() == old(heap).len(),
        model::valid(final(heap)@, tree@, depths@, used as nat),
        model::ordered_from(final(heap)@, tree@, depths@, used as nat, root as nat),
        final(heap)@.subrange(1, used as int + 1).to_multiset()
            == old(heap)@.subrange(1, used as int + 1).to_multiset(),
        forall|index: int| 0 <= index < old(heap).len() && (index < root || index > used) ==>
            #[trigger] final(heap)@[index] == old(heap)@[index],
))]
pub(super) fn sift(tree: &[Value], heap: &mut [u32], depths: &[u8], used: usize, root: usize) {
    #[cfg(verus_keep_ghost)]
    proof_decl! { let ghost original = heap@; }
    let mut k = root;
    let value = heap[k];
    let value_key = packed(tree, depths, value);
    let mut j = k << 1;
    #[cfg(verus_keep_ghost)]
    proof! {
        assert((k << 1) as nat == 2 * k) by (bit_vector) requires k <= 288;
        assert(heap@.subrange(1, used as int + 1).update(k as int - 1, value)
            =~= heap@.subrange(1, used as int + 1));
    }
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant heap.len() == original.len(),
            root <= k <= used, j == 2 * k,
            model::valid(heap@, tree@, depths@, used as nat),
            model::ordered_from(heap@, tree@, depths@, used as nat, root as nat + 1),
            k > root ==> model::ordered_from(heap@, tree@, depths@, used as nat, root as nat),
            value < tree.len(), value < depths.len(),
            value_key as nat == model::priority(tree@[value as int].a, depths@[value as int]),
            model::slot(heap@, tree@, depths@, k as int) <= value_key,
            heap@.subrange(1, used as int + 1).update(k as int - 1, value).to_multiset()
                == original.subrange(1, used as int + 1).to_multiset(),
            forall|index: int| 0 <= index < heap.len() && (index < root || index > used) ==>
                #[trigger] heap@[index] == original[index],
        decreases used - k,
    ))]
    while j <= used {
        let mut child_key = packed(tree, depths, heap[j]);
        if j < used {
            let right_key = packed(tree, depths, heap[j + 1]);
            if right_key <= child_key {
                j += 1;
                child_key = right_key;
            }
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(j == 2 * k || j == 2 * k + 1);
            assert(child_key as nat == model::slot(heap@, tree@, depths@, j as int));
            assert forall|child: int| 2 * k <= child <= 2 * k + 1 && child <= used implies
                child_key <= #[trigger] model::slot(heap@, tree@, depths@, child) by {
                assert(child == 2 * k || child == 2 * k + 1);
            }
        }
        if value_key <= child_key {
            #[cfg(verus_keep_ghost)]
            proof_decl! { let ghost previous = heap@; }
            #[cfg(verus_keep_ghost)]
            proof! {
                lemmas::restore_value(heap@, tree@, depths@, used as nat,
                    root as nat, k as int, value);
            }
            heap[k] = value;
            #[cfg(verus_keep_ghost)]
            proof! {
                assert(heap@.subrange(1, used as int + 1)
                    =~= previous.subrange(1, used as int + 1).update(k as int - 1, value));
            }
            return;
        }
        #[cfg(verus_keep_ghost)]
        proof_decl! { let ghost previous = heap@; }
        #[cfg(verus_keep_ghost)]
        proof! {
            lemmas::promote_child(heap@, tree@, depths@, used as nat,
                root as nat, k as int, j as int);
            lemmas::move_hole(heap@.subrange(1, used as int + 1),
                k as int - 1, j as int - 1, value);
        }
        heap[k] = heap[j];
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(heap@[k as int] == previous[j as int]);
            lemmas::weaken_order(heap@, tree@, depths@, used as nat,
                root as nat, root as nat + 1);
            assert(heap@.subrange(1, used as int + 1).update(j as int - 1, value)
                =~= previous.subrange(1, used as int + 1)
                    .update(k as int - 1, previous[j as int]).update(j as int - 1, value));
        }
        k = j;
        #[cfg(verus_keep_ghost)]
        proof! {
            assert((j << 1) as nat == 2 * j) by (bit_vector) requires j <= 288;
        }
        j <<= 1;
    }
    #[cfg(verus_keep_ghost)]
    proof_decl! { let ghost previous = heap@; }
    #[cfg(verus_keep_ghost)]
    proof! {
        lemmas::restore_value(heap@, tree@, depths@, used as nat,
            root as nat, k as int, value);
    }
    heap[k] = value;
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(heap@.subrange(1, used as int + 1)
            =~= previous.subrange(1, used as int + 1).update(k as int - 1, value));
    }
}
