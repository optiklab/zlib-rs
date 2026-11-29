#[cfg(verus_keep_ghost)]
use crate::{encoder_heap_archive_proofs as lemmas, encoder_heap_archive_specs as model};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::Value;

#[cfg_attr(verus_keep_ghost, verus_spec(
    requires 1 < *old(end) < old(heap).len(),
        model::ready(old(heap)@, old(_tree)@, old(_depths)@, 1, *old(end) as nat,
        old(heap)@[1] as nat + 1),
    ensures *final(end) == *old(end) - 1,
        final(heap)@ == old(heap)@.update(*old(end) as int - 1, old(heap)@[1]),
        final(_tree)@ == old(_tree)@, final(_depths)@ == old(_depths)@,
        model::finished(final(heap)@, final(_tree)@, final(_depths)@,
            *final(end) as nat, old(heap)@[1]),
))]
pub(super) fn store(_tree: &mut [Value], heap: &mut [u32], _depths: &mut [u8], end: &mut usize) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before = heap@;
        let ghost before_tree = _tree@;
        let ghost before_depths = _depths@;
        let ghost previous_end = *end;
    }
    *end -= 1;
    heap[*end] = heap[1];
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(_tree@ == before_tree);
        assert(_depths@ == before_depths);
        assert(heap@ == before.update(*end as int, before[1]));
        assert(*end + 1 == previous_end);
        lemmas::finish(before, heap@, _tree@, _depths@, previous_end as nat, before[1] as nat + 1);
    }
}
