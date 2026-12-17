#[cfg(verus_keep_ghost)]
use crate::{
    encoder_heap_initial_proofs as lemmas, encoder_heap_initial_specs as model,
    encoder_heap_mass_specs as mass, encoder_heap_order_specs as order,
    encoder_heap_projection_proofs as projection_lemmas,
    encoder_heap_projection_specs as projection, encoder_heap_specs as selection,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::Value;

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires *old(used) < 2, 3 <= old(tree).len() <= 288,
        old(tree).len() <= old(depths).len(), 3 <= old(heap).len(),
        *old(used) == 0 ==> *old(max_code) == -1,
        *old(used) == 1 ==> *old(max_code) == old(heap)@[1] as int
            && old(heap)@[1] < old(tree).len()
            && old(tree)@[old(heap)@[1] as int].a > 0
            && old(depths)@[old(heap)@[1] as int] == 0,
        forall|index: int| 0 <= index < old(tree).len()
            && (*old(used) == 0 || index != old(heap)@[1]) ==>
            #[trigger] old(tree)@[index].a == 0,
    ensures *final(used) == *old(used) + 1,
        final(tree).len() == old(tree).len(), final(heap).len() == old(heap).len(),
        final(depths).len() == old(depths).len(),
        result <= 2, result < old(tree).len(), old(tree)@[result as int].a == 0,
        result as int == if *old(max_code) < 2 { *old(max_code) + 1 } else { 0 },
        *final(max_code) == if *old(max_code) < 2 { *old(max_code) + 1 } else { *old(max_code) as int },
        0 <= *final(max_code) < final(tree).len(),
        final(tree)@[*final(max_code) as int].a > 0,
        final(heap)@[*final(used) as int] == result,
        final(heap)@.subrange(1, *final(used) as int + 1).no_duplicates(),
        order::valid(final(heap)@, final(tree)@, final(depths)@, *final(used) as nat),
        mass::valid_forest(projection::records(
            final(heap)@.subrange(1, *final(used) as int + 1), final(tree)@, final(depths)@)),
        mass::mass(projection::records(
            final(heap)@.subrange(1, *final(used) as int + 1), final(tree)@, final(depths)@))
            == model::frequency_sum(old(tree)@, old(tree).len() as nat) + 1,
        forall|index: int| 1 <= index <= *final(used) ==>
            #[trigger] final(heap)@[index] < final(tree).len()
                && final(tree)@[final(heap)@[index] as int].a > 0
                && final(depths)@[final(heap)@[index] as int] == 0,
        forall|index: int| 0 <= index < final(tree).len() ==>
            (#[trigger] final(tree)@[index].a > 0
                <==> (index == result || (*old(used) == 1 && index == old(heap)@[1]))),
        model::frequency_sum(final(tree)@, final(tree).len() as nat)
            == model::frequency_sum(old(tree)@, old(tree).len() as nat) + 1,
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
) -> usize {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before = tree@;
        let ghost before_heap = heap@;
        let ghost before_used = *used;
    }
    *used += 1;
    let node = if *max_code < 2 {
        *max_code += 1;
        *max_code
    } else {
        0
    };
    debug_assert!(node >= 0);
    let node = node as usize;
    heap[*used] = node as u32;
    tree[node].a = 1;
    depths[node] = 0;
    #[cfg(verus_keep_ghost)]
    proof! {
        lemmas::frequency_update(before, tree@, tree.len() as nat, node as int);
        let nodes = heap@.subrange(1, *used as int + 1);
        assert forall|symbol: int| 0 <= symbol < tree.len() implies
            (#[trigger] tree@[symbol].a > 0 <==> nodes.contains(symbol as u32)) by {
            if symbol == node {
                assert(nodes[*used as int - 1] == symbol);
            } else if before_used == 1 && symbol == before_heap[1] {
                assert(nodes[0] == symbol);
            } else {
                assert forall|index: int| 0 <= index < nodes.len() implies
                    #[trigger] nodes[index] != symbol by {
                    if index == *used - 1 {
                        assert(nodes[index] == node);
                    } else {
                        assert(index == 0 && before_used == 1);
                        assert(nodes[index] == before_heap[1]);
                    }
                }
            }
        }
        lemmas::initialize(tree@, depths@, tree.len() as nat);
        lemmas::selection_permutation(nodes, tree@, tree.len() as nat);
        projection_lemmas::forest_permutation(
            selection::selected(tree@, tree.len() as nat), nodes, tree@, depths@);
    }
    node
}
