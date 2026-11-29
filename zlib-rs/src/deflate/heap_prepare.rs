#[cfg(verus_keep_ghost)]
use crate::{
    encoder_heap_initial_proofs as initial_lemmas, encoder_heap_initial_specs as initial,
    encoder_heap_mass_specs as mass, encoder_heap_order_specs as order,
    encoder_heap_padding_specs as padding, encoder_heap_preparation_specs as model,
    encoder_heap_projection_proofs as projection_lemmas,
    encoder_heap_projection_specs as projection, encoder_heap_proofs as selection_lemmas,
    encoder_heap_specs as selection,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::{heap_order, heap_padding, heap_seed, Value};

#[allow(clippy::too_many_arguments)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires 3 <= elements <= 288, elements == old(tree).len(),
        elements < old(heap).len(), elements <= old(depths).len(),
        stree.len() == 0 || stree.len() >= 3,
        *old(optimal) >= padding::count(selection::selected(old(tree)@, elements as nat).len()),
        *old(fixed) >= padding::cost(stree@, selection::selected(old(tree)@, elements as nat).len(),
            selection::maximum(old(tree)@, elements as nat)),
    ensures 2 <= *final(used) <= elements, result < elements,
        initial::frequency_sum(final(tree)@, elements as nat)
            == initial::frequency_sum(old(tree)@, elements as nat)
                + padding::count(selection::selected(old(tree)@, elements as nat).len()),
        *final(end) == final(heap).len(),
        *final(used) == selection::selected(old(tree)@, elements as nat).len()
            + padding::count(selection::selected(old(tree)@, elements as nat).len()),
        result == model::maximum(selection::maximum(old(tree)@, elements as nat),
            padding::count(selection::selected(old(tree)@, elements as nat).len())),
        *final(optimal) as nat + padding::count(selection::selected(old(tree)@, elements as nat).len())
            == *old(optimal),
        *final(fixed) as nat + padding::cost(stree@, selection::selected(old(tree)@, elements as nat).len(),
            selection::maximum(old(tree)@, elements as nat)) == *old(fixed),
        final(tree).len() == old(tree).len(), final(heap).len() == old(heap).len(),
        final(depths).len() == old(depths).len(),
        order::valid(final(heap)@, final(tree)@, final(depths)@, *final(used) as nat),
        order::ordered_from(final(heap)@, final(tree)@, final(depths)@, *final(used) as nat, 1),
        final(heap)@.subrange(1, *final(used) as int + 1).no_duplicates(),
        final(heap)@.subrange(1, *final(used) as int + 1).to_multiset()
            == selection::selected(final(tree)@, elements as nat).to_multiset(),
        mass::valid_forest(projection::records(
            final(heap)@.subrange(1, *final(used) as int + 1), final(tree)@, final(depths)@)),
        mass::mass(projection::records(
            final(heap)@.subrange(1, *final(used) as int + 1), final(tree)@, final(depths)@))
            == initial::frequency_sum(old(tree)@, elements as nat)
                + padding::count(selection::selected(old(tree)@, elements as nat).len()),
        selection::maximum(final(tree)@, elements as nat) == result,
        forall|index: int| 1 <= index <= *final(used) ==> #[trigger] final(heap)@[index] <= result
            && final(depths)@[final(heap)@[index] as int] == 0,
        forall|index: int| 0 <= index < old(tree).len() ==>
            #[trigger] final(tree)@[index].a == model::frequency(old(tree)@,
                selection::maximum(old(tree)@, elements as nat),
                padding::count(selection::selected(old(tree)@, elements as nat).len()), index),
        forall|index: int| 0 <= index < old(tree).len() ==>
            #[trigger] final(tree)@[index].b == if index < elements && old(tree)@[index].a == 0 {
                0u16
            } else { old(tree)@[index].b },
        forall|index: int| 0 <= index < old(depths).len() ==>
            #[trigger] final(depths)@[index] == if index < elements && final(tree)@[index].a > 0 {
                0u8
            } else { old(depths)@[index] },
        forall|index: int| 0 <= index < old(heap).len() && (index == 0 || index > *final(used)) ==>
            #[trigger] final(heap)@[index] == old(heap)@[index],
))]
pub(super) fn prepare(
    tree: &mut [Value],
    elements: usize,
    heap: &mut [u32],
    depths: &mut [u8],
    used: &mut usize,
    end: &mut usize,
    optimal: &mut usize,
    fixed: &mut usize,
    stree: &[Value],
) -> usize {
    #[cfg(verus_keep_ghost)]
    verus_exec_expr!({
        hide(mass::valid_forest);
        hide(mass::mass);
        hide(projection::records);
        hide(Seq::<_>::no_duplicates);
    });
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost original = tree@;
        let ghost original_heap = heap@;
        let ghost original_depths = depths@;
        let ghost initial_used = selection::selected(tree@, elements as nat).len();
        let ghost initial_max = selection::maximum(tree@, elements as nat);
        let ghost initial_optimal = *optimal;
        let ghost initial_fixed = *fixed;
        let ghost additions = padding::count(initial_used);
    }
    let mut max_code = heap_seed::initialize(tree, elements, heap, depths, used, end);
    #[cfg(verus_keep_ghost)]
    proof! {
        initial_lemmas::frequency_frame(original, tree@, elements as nat);
        selection_lemmas::selected_bounds(original, elements as nat);
        selection_lemmas::selected_maximum(tree@, elements as nat);
        assert forall|symbol: int| 0 <= symbol < elements implies
            (#[trigger] tree@[symbol].a > 0 <==> heap@.subrange(1, *used as int + 1).contains(symbol as u32)) by {
            selection_lemmas::selected_membership(tree@, elements as nat, symbol);
        }
    }
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant 3 <= elements <= 288, elements == tree.len(),
            elements < heap.len(), elements <= depths.len(),
            stree.len() == 0 || stree.len() >= 3,
            additions == padding::count(initial_used), initial_used <= elements,
            initial_used <= *used <= initial_used + additions,
            *used <= elements, -1 <= max_code < elements,
            *used == 0 ==> max_code == -1,
            *used > 0 ==> 0 <= max_code && tree@[max_code as int].a > 0,
            *end == heap.len(), heap.len() == original_heap.len(),
            tree.len() == original.len(), depths.len() == original_depths.len(),
            max_code == model::maximum(initial_max, (*used - initial_used) as nat),
            *optimal as nat + (*used - initial_used) == initial_optimal,
            *fixed as nat + padding::cost(stree@, initial_used, initial_max)
                == initial_fixed + padding::cost(stree@, *used as nat, max_code as int),
            *optimal >= padding::count(*used as nat),
            *fixed >= padding::cost(stree@, *used as nat, max_code as int),
            heap@.subrange(1, *used as int + 1).no_duplicates(),
            initial::frequency_sum(tree@, elements as nat)
                == initial::frequency_sum(original, elements as nat) + (*used - initial_used),
            forall|index: int| 1 <= index <= *used ==> #[trigger] heap@[index] <= max_code
                && heap@[index] < elements && tree@[heap@[index] as int].a > 0
                && depths@[heap@[index] as int] == 0,
            forall|symbol: int| 0 <= symbol < elements ==>
                (#[trigger] tree@[symbol].a > 0 <==> heap@.subrange(1, *used as int + 1).contains(symbol as u32)),
            forall|index: int| 0 <= index < tree.len() ==>
                #[trigger] tree@[index].a == model::frequency(original, initial_max, (*used - initial_used) as nat, index),
            forall|index: int| 0 <= index < tree.len() ==>
                #[trigger] tree@[index].b == if index < elements && original[index].a == 0 { 0u16 } else { original[index].b },
            forall|index: int| 0 <= index < depths.len() ==> #[trigger] depths@[index]
                == if index < elements && tree@[index].a > 0 { 0u8 } else { original_depths[index] },
            forall|index: int| 0 <= index < heap.len() && (index == 0 || index > *used) ==>
                #[trigger] heap@[index] == original_heap[index],
        decreases padding::count(*used as nat),
    ))]
    while *used < 2 {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost before_heap = heap@;
            let ghost before_used = *used;
        }
        let _node = heap_padding::insert(
            tree,
            heap,
            depths,
            used,
            &mut max_code,
            optimal,
            fixed,
            stree,
        );
        #[cfg(verus_keep_ghost)]
        proof! {
            assert forall|symbol: int| 0 <= symbol < elements implies
                (#[trigger] tree@[symbol].a > 0 <==> heap@.subrange(1, *used as int + 1).contains(symbol as u32)) by {
                let nodes = heap@.subrange(1, *used as int + 1);
                if symbol == _node {
                    assert(nodes[*used as int - 1] == symbol);
                } else if before_used == 1 && symbol == before_heap[1] {
                    assert(nodes[0] == symbol);
                } else {
                    assert forall|index: int| 0 <= index < nodes.len() implies #[trigger] nodes[index] != symbol by {
                    }
                }
            }
        }
    }
    debug_assert!(max_code >= 0);
    let max_code = max_code as usize;
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|symbol: int| 0 <= symbol < elements && #[trigger] tree@[symbol].a > 0 implies
            depths@[symbol] == 0 by {
            let nodes = heap@.subrange(1, *used as int + 1);
            let index = choose|index: int| 0 <= index < nodes.len() && #[trigger] nodes[index] == symbol;
            assert(heap@[index + 1] == symbol);
        }
        initial_lemmas::initialize(tree@, depths@, elements as nat);
        initial_lemmas::selection_permutation(heap@.subrange(1, *used as int + 1), tree@, elements as nat);
        projection_lemmas::forest_permutation(selection::selected(tree@, elements as nat),
            heap@.subrange(1, *used as int + 1), tree@, depths@);
        selection_lemmas::selected_maximum(tree@, elements as nat);
    }
    #[cfg(verus_keep_ghost)]
    proof_decl! { let ghost unordered = heap@.subrange(1, *used as int + 1); }
    heap_order::build(tree, heap, depths, *used);
    #[cfg(verus_keep_ghost)]
    proof! {
        broadcast use vstd::multiset::group_multiset_axioms;
        let ordered = heap@.subrange(1, *used as int + 1);
        assert forall|index: int| 1 <= index <= *used implies #[trigger] heap@[index] <= max_code
            && depths@[heap@[index] as int] == 0 by {
            assert(ordered[index - 1] == heap@[index]);
            vstd::seq_lib::to_multiset_contains(ordered, heap@[index]);
            vstd::seq_lib::to_multiset_contains(unordered, heap@[index]);
            let source = choose|source: int| 0 <= source < unordered.len()
                && #[trigger] unordered[source] == heap@[index];
        }
    }
    max_code
}
