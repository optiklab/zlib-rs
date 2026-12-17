#[cfg(verus_keep_ghost)]
use crate::{
    encoder_heap_initial_proofs as lemmas, encoder_heap_initial_specs as initial,
    encoder_heap_mass_specs as mass, encoder_heap_order_specs as order,
    encoder_heap_projection_specs as projection, encoder_heap_proofs as selection_lemmas,
    encoder_heap_specs as model,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::{heap_init, Value};

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires elements <= 288, elements <= old(tree).len(),
        elements < old(heap).len(), elements <= old(depths).len(),
    ensures final(tree).len() == old(tree).len(), final(heap).len() == old(heap).len(),
        final(depths).len() == old(depths).len(),
        *final(end) == final(heap).len(),
        *final(used) == model::selected(old(tree)@, elements as nat).len(),
        result == model::maximum(old(tree)@, elements as nat),
        final(heap)@.subrange(1, *final(used) as int + 1)
            == model::selected(old(tree)@, elements as nat),
        -1 <= result < elements,
        order::valid(final(heap)@, final(tree)@, final(depths)@, *final(used) as nat),
        final(heap)@.subrange(1, *final(used) as int + 1).no_duplicates(),
        mass::valid_forest(projection::records(
            final(heap)@.subrange(1, *final(used) as int + 1), final(tree)@, final(depths)@)),
        mass::mass(projection::records(
            final(heap)@.subrange(1, *final(used) as int + 1), final(tree)@, final(depths)@))
            == initial::frequency_sum(old(tree)@, elements as nat),
        forall|index: int| 1 <= index <= *final(used) ==>
            #[trigger] final(heap)@[index] < elements
                && final(tree)@[final(heap)@[index] as int].a > 0
                && final(depths)@[final(heap)@[index] as int] == 0,
        forall|index: int| 0 <= index < old(tree).len() ==>
            #[trigger] final(tree)@[index].a == old(tree)@[index].a,
        forall|index: int| 0 <= index < old(tree).len() ==>
            #[trigger] final(tree)@[index].b == if index < elements && old(tree)@[index].a == 0 {
                0u16
            } else { old(tree)@[index].b },
        forall|index: int| 0 <= index < old(depths).len() ==>
            #[trigger] final(depths)@[index] == if index < elements && old(tree)@[index].a > 0 {
                0u8
            } else { old(depths)@[index] },
        forall|index: int| 0 <= index < old(heap).len() && (index == 0 || index > *final(used)) ==>
            #[trigger] final(heap)@[index] == old(heap)@[index],
))]
pub(super) fn initialize(
    tree: &mut [Value],
    elements: usize,
    heap: &mut [u32],
    depths: &mut [u8],
    used: &mut usize,
    end: &mut usize,
) -> isize {
    #[cfg(verus_keep_ghost)]
    proof_decl! { let ghost before = tree@; }
    let maximum = heap_init::initialize(&mut tree[..elements], heap, depths, used, end);
    #[cfg(verus_keep_ghost)]
    proof! {
        lemmas::frequency_frame(before, before.take(elements as int), elements as nat);
        lemmas::frequency_frame(before, tree@, elements as nat);
        lemmas::initialize(tree@, depths@, elements as nat);
        selection_lemmas::selected_bounds(before, elements as nat);
        selection_lemmas::selected_maximum(before, elements as nat);
        assert forall|index: int| 1 <= index <= *used implies
            #[trigger] heap@[index] < elements
                && tree@[heap@[index] as int].a > 0
                && depths@[heap@[index] as int] == 0 by {
            assert(model::selected(before, elements as nat)[index - 1] == heap@[index]);
            assert(model::selected(tree@, elements as nat).contains(heap@[index]));
            selection_lemmas::selected_membership(tree@, elements as nat, heap@[index] as int);
        }
    }
    maximum
}
