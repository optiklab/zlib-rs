#[cfg(verus_keep_ghost)]
use crate::encoder_heap_specs as model;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::Value;

#[cfg_attr(verus_keep_ghost, verifier::loop_isolation(false))]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires old(tree).len() <= 288, old(tree).len() < old(heap).len(),
        old(tree).len() <= old(depth).len(),
    ensures final(tree).len() == old(tree).len(),
        final(heap).len() == old(heap).len(), final(depth).len() == old(depth).len(),
        *final(heap_max) == final(heap).len(),
        *final(heap_len) == model::selected(old(tree)@, old(tree).len() as nat).len(),
        result == model::maximum(old(tree)@, old(tree).len() as nat),
        final(heap)@.subrange(1, *final(heap_len) as int + 1)
            == model::selected(old(tree)@, old(tree).len() as nat),
        forall|index: int| 0 <= index < old(tree).len() ==>
            #[trigger] final(tree)@[index].a == old(tree)@[index].a,
        forall|index: int| 0 <= index < old(tree).len() ==>
            #[trigger] final(tree)@[index].b == if !model::active(old(tree)@[index]) {
                0u16
            } else { old(tree)@[index].b },
        forall|index: int| 0 <= index < old(depth).len() ==>
            #[trigger] final(depth)@[index] == if index < old(tree).len()
                && model::active(old(tree)@[index]) { 0u8 } else { old(depth)@[index] },
        forall|index: int| 0 <= index < old(heap).len()
            && (index == 0 || index > *final(heap_len)) ==>
            #[trigger] final(heap)@[index] == old(heap)@[index],
))]
pub(super) fn initialize(
    tree: &mut [Value],
    heap: &mut [u32],
    depth: &mut [u8],
    heap_len: &mut usize,
    heap_max: &mut usize,
) -> isize {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before_tree = tree@;
        let ghost before_heap = heap@;
        let ghost before_depth = depth@;
    }
    let mut max_code = -1;
    *heap_len = 0;
    *heap_max = heap.len();
    let mut symbol = 0;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant tree.len() == before_tree.len(), heap.len() == before_heap.len(),
            depth.len() == before_depth.len(),
            tree.len() <= 288, tree.len() < heap.len(), tree.len() <= depth.len(),
            symbol <= tree.len(), *heap_len <= symbol,
            *heap_max == heap.len(),
            *heap_len == model::selected(before_tree, symbol as nat).len(),
            max_code == model::maximum(before_tree, symbol as nat),
            heap@.subrange(1, *heap_len as int + 1)
                == model::selected(before_tree, symbol as nat),
            forall|index: int| 0 <= index < tree.len() ==>
                #[trigger] tree@[index].a == before_tree[index].a,
            forall|index: int| 0 <= index < tree.len() ==>
                #[trigger] tree@[index].b == if index < symbol && !model::active(before_tree[index]) {
                    0u16
                } else { before_tree[index].b },
            forall|index: int| 0 <= index < depth.len() ==>
                #[trigger] depth@[index] == if index < symbol
                    && model::active(before_tree[index]) { 0u8 } else { before_depth[index] },
            forall|index: int| 0 <= index < heap.len()
                && (index == 0 || index > *heap_len) ==>
                #[trigger] heap@[index] == before_heap[index],
        decreases tree.len() - symbol,
    ))]
    while symbol < tree.len() {
        #[cfg(verus_keep_ghost)]
        proof_decl! { let ghost previous_heap = heap@; }
        if tree[symbol].a > 0 {
            *heap_len += 1;
            heap[*heap_len] = symbol as u32;
            max_code = symbol as isize;
            depth[symbol] = 0;
            #[cfg(verus_keep_ghost)]
            proof! {
                assert(heap@.subrange(1, *heap_len as int + 1)
                    =~= previous_heap.subrange(1, *heap_len as int).push(symbol as u32));
            }
        } else {
            tree[symbol].b = 0;
        }
        symbol += 1;
    }
    max_code
}
