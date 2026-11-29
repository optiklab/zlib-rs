#[cfg(verus_keep_ghost)]
use crate::{
    encoder_heap_initial_specs as initial, encoder_heap_mass_specs as mass,
    encoder_heap_padding_proofs as lemmas, encoder_heap_padding_specs as model,
    encoder_heap_projection_specs as projection,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::{heap_dummy, Value};

#[allow(clippy::too_many_arguments)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires *old(used) < 2, 3 <= old(tree).len() <= 288,
        old(tree).len() <= old(depths).len(), 3 <= old(heap).len(),
        stree.len() == 0 || stree.len() >= 3,
        *old(used) == 0 ==> *old(max_code) == -1,
        *old(used) == 1 ==> *old(max_code) == old(heap)@[1] as int
            && old(heap)@[1] < old(tree).len()
            && old(tree)@[old(heap)@[1] as int].a > 0
            && old(depths)@[old(heap)@[1] as int] == 0,
        forall|index: int| 0 <= index < old(tree).len()
            && (*old(used) == 0 || index != old(heap)@[1]) ==>
            #[trigger] old(tree)@[index].a == 0,
        *old(optimal) >= model::count(*old(used) as nat),
        *old(static_cost) >= model::cost(stree@, *old(used) as nat, *old(max_code) as int),
    ensures *final(used) == *old(used) + 1,
        *final(optimal) == *old(optimal) - 1,
        *final(static_cost) as nat + if stree.len() == 0 { 0nat } else { stree@[result as int].b as nat }
            == *old(static_cost),
        *final(optimal) >= model::count(*final(used) as nat),
        *final(static_cost) >= model::cost(stree@, *final(used) as nat, *final(max_code) as int),
        result <= 2, result < old(tree).len(),
        result as int == if *old(max_code) < 2 { *old(max_code) + 1 } else { 0 },
        *final(max_code) == if *old(max_code) < 2 { *old(max_code) + 1 } else { *old(max_code) as int },
        final(tree).len() == old(tree).len(), final(heap).len() == old(heap).len(),
        final(depths).len() == old(depths).len(),
        final(heap)@[*final(used) as int] == result,
        final(heap)@.subrange(1, *final(used) as int + 1).no_duplicates(),
        initial::frequency_sum(final(tree)@, final(tree).len() as nat)
            == initial::frequency_sum(old(tree)@, old(tree).len() as nat) + 1,
        0 <= *final(max_code) < final(tree).len(),
        final(tree)@[*final(max_code) as int].a > 0,
        forall|index: int| 1 <= index <= *final(used) ==>
            #[trigger] final(heap)@[index] < final(tree).len()
                && final(tree)@[final(heap)@[index] as int].a > 0
                && final(depths)@[final(heap)@[index] as int] == 0,
        forall|index: int| 0 <= index < final(tree).len() ==>
            (#[trigger] final(tree)@[index].a > 0
                <==> (index == result || (*old(used) == 1 && index == old(heap)@[1]))),
        mass::valid_forest(projection::records(
            final(heap)@.subrange(1, *final(used) as int + 1), final(tree)@, final(depths)@)),
        mass::mass(projection::records(
            final(heap)@.subrange(1, *final(used) as int + 1), final(tree)@, final(depths)@))
            == initial::frequency_sum(old(tree)@, old(tree).len() as nat) + 1,
        forall|index: int| 0 <= index < old(tree).len() ==>
            #[trigger] final(tree)@[index].a == if index == result { 1u16 } else { old(tree)@[index].a },
        forall|index: int| 0 <= index < old(tree).len() ==>
            #[trigger] final(tree)@[index].b == old(tree)@[index].b,
        forall|index: int| 0 <= index < old(depths).len() ==>
            #[trigger] final(depths)@[index] == if index == result { 0u8 } else { old(depths)@[index] },
        forall|index: int| 0 <= index < old(heap).len() && index != *final(used) ==>
            #[trigger] final(heap)@[index] == old(heap)@[index],
))]
pub(super) fn insert(
    tree: &mut [Value],
    heap: &mut [u32],
    depths: &mut [u8],
    used: &mut usize,
    max_code: &mut isize,
    optimal: &mut usize,
    static_cost: &mut usize,
    stree: &[Value],
) -> usize {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost previous_used = *used;
        let ghost previous_max = *max_code;
    }
    let node = heap_dummy::insert(tree, heap, depths, used, max_code);
    #[cfg(verus_keep_ghost)]
    proof! {
        lemmas::step(stree@, previous_used as nat, previous_max as int, node as nat, *max_code as int);
    }
    *optimal -= 1;
    if !stree.is_empty() {
        *static_cost -= stree[node].b as usize;
    }
    node
}
