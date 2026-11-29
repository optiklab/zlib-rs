#[cfg(verus_keep_ghost)]
use crate::{
    encoder_heap_order_proofs, encoder_heap_order_specs as model, encoder_heap_remove_proofs,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::{heap_sift, Value};

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires 2 <= *old(used) <= 288,
        model::valid(old(heap)@, tree@, depths@, *old(used) as nat),
        model::ordered_from(old(heap)@, tree@, depths@, *old(used) as nat, 1),
    ensures *final(used) == *old(used) - 1,
        final(heap).len() == old(heap).len(),
        result == old(heap)@[1],
        model::valid(final(heap)@, tree@, depths@, *final(used) as nat),
        model::ordered_from(final(heap)@, tree@, depths@, *final(used) as nat, 1),
        final(heap)@.subrange(1, *final(used) as int + 1).to_multiset()
            == old(heap)@.subrange(1, *old(used) as int + 1).to_multiset().remove(result),
        forall|index: int| 1 <= index <= *old(used) ==>
            tree@[result as int].a < #[trigger] tree@[old(heap)@[index] as int].a
            || (tree@[result as int].a == tree@[old(heap)@[index] as int].a
                && depths@[result as int] <= depths@[old(heap)@[index] as int]),
        forall|index: int| 0 <= index < old(heap).len() && (index == 0 || index >= *old(used)) ==>
            #[trigger] final(heap)@[index] == old(heap)@[index],
))]
pub(super) fn remove(tree: &[Value], heap: &mut [u32], depths: &[u8], used: &mut usize) -> u32 {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before = heap@;
        let ghost count = *used;
    }
    let top = heap[1];
    heap[1] = heap[*used];
    *used -= 1;
    #[cfg(verus_keep_ghost)]
    proof! {
        encoder_heap_remove_proofs::prepare_remove(before, tree@, depths@, count as nat);
        assert forall|index: int| 1 <= index <= count implies
            tree@[top as int].a < #[trigger] tree@[before[index] as int].a
            || (tree@[top as int].a == tree@[before[index] as int].a
                && depths@[top as int] <= depths@[before[index] as int]) by {
            encoder_heap_order_proofs::root_minimum(before, tree@, depths@, count as nat, index);
        }
    }
    heap_sift::sift(tree, heap, depths, *used, 1);
    top
}
