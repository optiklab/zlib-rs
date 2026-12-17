#[cfg(verus_keep_ghost)]
use crate::{
    encoder_heap_archive_specs as archive, encoder_heap_build_ready_proofs as ready,
    encoder_heap_frequency_order_specs as frequency, encoder_heap_initial_proofs as initial_lemmas,
    encoder_heap_initial_specs as initial, encoder_heap_inventory_specs as inventory,
    encoder_heap_lengths_specs as lengths, encoder_heap_padding_specs as padding,
    encoder_heap_preparation_specs as preparation, encoder_heap_proofs as selection_lemmas,
    encoder_heap_specs as selection,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::{heap_construct, heap_prepare, Value};

#[allow(clippy::too_many_arguments)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires 3 <= elements <= 288, 2 * elements - 1 <= old(tree).len(),
        2 * elements - 1 <= old(depths).len(), 2 * elements <= old(heap).len(),
        initial::frequency_sum(old(tree)@, elements as nat)
            + padding::count(selection::selected(old(tree)@, elements as nat).len()) <= 65535,
        stree.len() == 0 || stree.len() >= 3,
        *old(optimal) >= padding::count(selection::selected(old(tree)@, elements as nat).len()),
        *old(fixed) >= padding::cost(stree@, selection::selected(old(tree)@, elements as nat).len(),
            selection::maximum(old(tree)@, elements as nat)),
    ensures *final(used) == 1, result < elements,
        initial::frequency_sum(final(tree)@, elements as nat)
            == initial::frequency_sum(old(tree)@, elements as nat)
                + padding::count(selection::selected(old(tree)@, elements as nat).len()),
        final(tree).len() == old(tree).len(), final(heap).len() == old(heap).len(),
        final(depths).len() == old(depths).len(),
        *final(end) < final(heap).len(),
        final(heap)@[*final(end) as int] == final(heap)@[1],
        final(heap)@[1] == elements + selection::selected(old(tree)@, elements as nat).len()
            + padding::count(selection::selected(old(tree)@, elements as nat).len()) - 2,
        *final(end) as int == old(heap).len()
            - 2 * (selection::selected(old(tree)@, elements as nat).len()
                + padding::count(selection::selected(old(tree)@, elements as nat).len())) + 1,
        final(heap)@[1] < final(tree).len(), final(heap)@[1] < final(depths).len(),
        final(tree)@[final(heap)@[1] as int].a as nat == initial::frequency_sum(old(tree)@, elements as nat)
            + padding::count(selection::selected(old(tree)@, elements as nat).len()),
        final(depths)@[final(heap)@[1] as int] <= 22,
        forall|index: int| *final(end) <= index < final(heap).len() ==>
            #[trigger] final(heap)@[index] < final(tree).len(),
        archive::finished(final(heap)@, final(tree)@, final(depths)@, *final(end) as nat, final(heap)@[1]),
        archive::binary(final(heap)@.subrange(*final(end) as int + 1, final(heap).len() as int),
            final(tree)@, elements as nat, final(heap)@[1] as nat + 1),
        frequency::ordered(final(tree)@, final(heap)@.subrange(*final(end) as int, final(heap).len() as int)),
        frequency::paired(final(tree)@, final(heap)@.subrange(*final(end) as int + 1, final(heap).len() as int)),
        forall|index: int| *final(end) <= index < final(heap).len() ==>
            lengths::distance(final(tree)@, #[trigger] final(heap)@[index], final(heap)@[1])
                * final(tree)@[final(heap)@[index] as int].a <= final(tree)@[final(heap)@[1] as int].a,
        final(heap)@.subrange(*final(end) as int, final(heap).len() as int).to_multiset()
            == inventory::nodes(selection::selected(final(tree)@, elements as nat),
                elements as nat, final(heap)@[1] as nat + 1).to_multiset(),
        selection::maximum(final(tree)@, elements as nat) == result,
        *final(optimal) as nat + padding::count(selection::selected(old(tree)@, elements as nat).len())
            == *old(optimal),
        *final(fixed) as nat + padding::cost(stree@, selection::selected(old(tree)@, elements as nat).len(),
            selection::maximum(old(tree)@, elements as nat)) == *old(fixed),
        forall|index: int| 0 <= index < elements ==>
            #[trigger] final(tree)@[index].a == preparation::frequency(old(tree)@,
                selection::maximum(old(tree)@, elements as nat),
                padding::count(selection::selected(old(tree)@, elements as nat).len()), index),
        forall|index: int| 0 <= index < elements && #[trigger] final(tree)@[index].a == 0 ==>
            final(tree)@[index].b == 0,
        forall|index: int| final(heap)@[1] < index < old(tree).len() ==>
            #[trigger] final(tree)@[index].a == old(tree)@[index].a && final(tree)@[index].b == old(tree)@[index].b,
        forall|index: int| final(heap)@[1] < index < old(depths).len() ==>
            #[trigger] final(depths)@[index] == old(depths)@[index],
        final(tree)@[final(heap)@[1] as int].b == old(tree)@[final(heap)@[1] as int].b,
        final(heap)@[0] == old(heap)@[0],
))]
pub(super) fn build(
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
        hide(archive::finished);
        hide(archive::binary);
        hide(Seq::<_>::no_duplicates);
    });
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost original = tree@;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        initial_lemmas::frequency_frame(tree@, tree@.take(elements as int), elements as nat);
    }
    let maximum = heap_prepare::prepare(
        &mut tree[..elements],
        elements,
        heap,
        depths,
        used,
        end,
        optimal,
        fixed,
        stree,
    );
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost prepared = tree@;
        let ghost active = heap@.subrange(1, *used as int + 1);
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        ready::widen(heap@, tree@.take(elements as int), tree@, depths@, *used as nat);
        initial_lemmas::frequency_frame(tree@.take(elements as int), tree@, elements as nat);
    }
    heap_construct::construct(tree, heap, depths, used, end, elements);
    #[cfg(verus_keep_ghost)]
    proof! {
        broadcast use vstd::multiset::group_multiset_axioms;
        assert forall|index: int| *end <= index < heap.len() implies #[trigger] heap@[index] < tree.len() by {
            reveal(archive::finished);
        }
        initial_lemmas::frequency_frame(prepared, tree@, elements as nat);
        ready::inventory_permutation(active, selection::selected(tree@, elements as nat),
            elements as nat, heap@[1] as nat + 1);
        let steps = padding::count(selection::selected(original, elements as nat).len());
        let initial_max = selection::maximum(original, elements as nat);
        assert forall|index: int| 0 <= index < elements implies
            #[trigger] tree@[index].a == preparation::frequency(original, initial_max, steps, index) by {
            ready::frequency_frame(original.take(elements as int), original, initial_max, steps, index);
        }
        assert forall|index: int| 0 <= index < elements && #[trigger] tree@[index].a == 0 implies
            tree@[index].b == 0 by {
            ready::zero_origin(original, initial_max, steps, index);
            assert(prepared[index].b == 0);
            selection_lemmas::selected_membership(prepared, elements as nat, index);
            vstd::seq_lib::to_multiset_contains(active, index as u32);
            vstd::seq_lib::to_multiset_contains(selection::selected(prepared, elements as nat), index as u32);
        }
    }
    maximum
}
