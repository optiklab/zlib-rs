#[cfg(verus_keep_ghost)]
use crate::{
    encoder_heap_mass_proofs as mass_lemmas, encoder_heap_mass_specs as mass,
    encoder_heap_order_specs as model, encoder_heap_projection_proofs as projection_lemmas,
    encoder_heap_projection_specs as projection,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::{heap_sift, Value};

#[cfg_attr(verus_keep_ghost, verifier::loop_isolation(false))]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires used <= 288, model::valid(old(heap)@, tree@, depths@, used as nat),
    ensures final(heap).len() == old(heap).len(),
        model::valid(final(heap)@, tree@, depths@, used as nat),
        model::ordered_from(final(heap)@, tree@, depths@, used as nat, 1),
        final(heap)@.subrange(1, used as int + 1).to_multiset()
            == old(heap)@.subrange(1, used as int + 1).to_multiset(),
        old(heap)@.subrange(1, used as int + 1).no_duplicates() ==>
            final(heap)@.subrange(1, used as int + 1).no_duplicates(),
        mass::mass(projection::records(final(heap)@.subrange(1, used as int + 1), tree@, depths@))
            == mass::mass(projection::records(old(heap)@.subrange(1, used as int + 1), tree@, depths@)),
        mass::valid_forest(projection::records(old(heap)@.subrange(1, used as int + 1), tree@, depths@)) ==>
            mass::valid_forest(projection::records(final(heap)@.subrange(1, used as int + 1), tree@, depths@)),
        forall|index: int| 0 <= index < old(heap).len() && (index == 0 || index > used) ==>
            #[trigger] final(heap)@[index] == old(heap)@[index],
))]
pub(super) fn build(tree: &[Value], heap: &mut [u32], depths: &[u8], used: usize) {
    #[cfg(verus_keep_ghost)]
    proof_decl! { let ghost before = heap@; }
    let mut root = used / 2;
    #[cfg(verus_keep_ghost)]
    proof! {
        reveal(model::ordered_from);
        assert forall|parent: int, child: int| root + 1 <= parent <= used
            && (child == 2 * parent || child == 2 * parent + 1) && child <= used implies
            #[trigger] model::slot(heap@, tree@, depths@, parent)
                <= #[trigger] model::slot(heap@, tree@, depths@, child) by {
            assert(2 * parent > used);
        }
    }
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant root <= used / 2, used <= 288,
            heap.len() == before.len(),
            model::valid(heap@, tree@, depths@, used as nat),
            model::ordered_from(heap@, tree@, depths@, used as nat, root as nat + 1),
            heap@.subrange(1, used as int + 1).to_multiset()
                == before.subrange(1, used as int + 1).to_multiset(),
            forall|index: int| 0 <= index < before.len() && (index == 0 || index > used) ==>
                #[trigger] heap@[index] == before[index],
        decreases root,
    ))]
    while root >= 1 {
        heap_sift::sift(tree, heap, depths, used, root);
        root -= 1;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        let original = before.subrange(1, used as int + 1);
        let result = heap@.subrange(1, used as int + 1);
        projection_lemmas::project_permutation(original, result, tree@, depths@);
        mass_lemmas::mass_permutation(
            projection::records(original, tree@, depths@), projection::records(result, tree@, depths@));
        if mass::valid_forest(projection::records(original, tree@, depths@)) {
            projection_lemmas::forest_permutation(original, result, tree@, depths@);
        }
        if original.no_duplicates() {
            original.lemma_multiset_has_no_duplicates();
            result.lemma_multiset_has_no_duplicates_conv();
        }
    }
}
