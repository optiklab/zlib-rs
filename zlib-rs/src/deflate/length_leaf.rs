#[cfg(verus_keep_ghost)]
use crate::encoder_length_entry_specs as model;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verifier::loop_isolation(false))]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires _start <= *old(cursor) <= heap.len(),
        model::count(heap@.subrange(_start as int, *old(cursor) as int), max_code as nat) > 0,
    ensures _start <= *final(cursor) < *old(cursor),
        result == heap@[*final(cursor) as int], result <= max_code,
        model::count(heap@.subrange(_start as int, *final(cursor) as int), max_code as nat)
            == model::count(heap@.subrange(_start as int, *old(cursor) as int), max_code as nat) - 1,
        forall|index: int| *final(cursor) < index < *old(cursor) ==> #[trigger] heap@[index] > max_code,
))]
pub(super) fn take(heap: &[u32], _start: usize, cursor: &mut usize, max_code: usize) -> usize {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before = *cursor;
        let ghost remaining = model::count(heap@.subrange(_start as int, before as int), max_code as nat);
    }
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant _start <= *cursor <= before <= heap.len(), remaining > 0,
            model::count(heap@.subrange(_start as int, *cursor as int), max_code as nat) == remaining,
            forall|index: int| *cursor <= index < before ==> #[trigger] heap@[index] > max_code,
        decreases *cursor,
    ))]
    loop {
        #[cfg(verus_keep_ghost)]
        proof! {
            if *cursor == _start {
                assert(heap@.subrange(_start as int, *cursor as int) =~= Seq::<u32>::empty());
            }
        }
        *cursor -= 1;
        let node = heap[*cursor] as usize;
        #[cfg(verus_keep_ghost)]
        proof! {
            let previous = heap@.subrange(_start as int, *cursor as int + 1);
            assert(previous.drop_last() =~= heap@.subrange(_start as int, *cursor as int));
            assert(previous.last() == node);
        }
        if node <= max_code {
            return node;
        }
    }
}
