#[cfg(verus_keep_ghost)]
use crate::{
    encoder_heap_archive_proofs as archive_lemmas, encoder_heap_archive_specs as archive,
    encoder_heap_construct_proofs as lemmas,
    encoder_heap_frequency_order_proofs as frequency_lemmas,
    encoder_heap_frequency_order_specs as frequency,
    encoder_heap_inventory_proofs as inventory_lemmas, encoder_heap_inventory_specs as inventory,
    encoder_heap_lengths_specs as lengths, encoder_heap_mass_proofs as mass_lemmas,
    encoder_heap_mass_specs as mass, encoder_heap_order_specs as order,
    encoder_heap_projection_proofs as projection_lemmas, encoder_heap_projection_specs as model,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::{heap_finish, heap_merge, Value};

#[cfg_attr(verus_keep_ghost, verifier::loop_isolation(false))]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires 2 <= *old(used) <= 288, node <= 288,
        *old(end) == old(heap).len(), 2 * *old(used) <= old(heap).len(),
        node + *old(used) - 1 <= old(tree).len(),
        node + *old(used) - 1 <= old(depths).len(),
        order::valid(old(heap)@, old(tree)@, old(depths)@, *old(used) as nat),
        order::ordered_from(old(heap)@, old(tree)@, old(depths)@, *old(used) as nat, 1),
        old(heap)@.subrange(1, *old(used) as int + 1).no_duplicates(),
        forall|index: int| 1 <= index <= *old(used) ==> #[trigger] old(heap)@[index] < node,
        mass::valid_forest(model::records(
            old(heap)@.subrange(1, *old(used) as int + 1), old(tree)@, old(depths)@)),
        mass::mass(model::records(
            old(heap)@.subrange(1, *old(used) as int + 1), old(tree)@, old(depths)@)) <= 65535,
    ensures *final(used) == 1, *final(end) == old(heap).len() - 2 * *old(used) + 1,
        final(heap).len() == old(heap).len(), final(tree).len() == old(tree).len(),
        final(depths).len() == old(depths).len(),
        final(heap)@[1] == node + *old(used) - 2,
        final(heap)@[*final(end) as int] == final(heap)@[1],
        final(heap)@[1] < final(tree).len(), final(heap)@[1] < final(depths).len(),
        final(tree)@[final(heap)@[1] as int].a as nat == mass::mass(model::records(
            old(heap)@.subrange(1, *old(used) as int + 1), old(tree)@, old(depths)@)),
        final(depths)@[final(heap)@[1] as int] <= 22,
        archive::finished(final(heap)@, final(tree)@, final(depths)@,
            *final(end) as nat, final(heap)@[1]),
        archive::binary(final(heap)@.subrange(*final(end) as int + 1, final(heap).len() as int),
            final(tree)@, node as nat, (node + *old(used) - 1) as nat),
        frequency::ordered(final(tree)@, final(heap)@.subrange(*final(end) as int, final(heap).len() as int)),
        frequency::paired(final(tree)@, final(heap)@.subrange(*final(end) as int + 1, final(heap).len() as int)),
        forall|index: int| *final(end) <= index < final(heap).len() ==>
            lengths::distance(final(tree)@, #[trigger] final(heap)@[index], final(heap)@[1])
                * final(tree)@[final(heap)@[index] as int].a <= final(tree)@[final(heap)@[1] as int].a,
        final(heap)@.subrange(*final(end) as int, final(heap).len() as int).to_multiset()
            == inventory::nodes(old(heap)@.subrange(1, *old(used) as int + 1),
                node as nat, (node + *old(used) - 1) as nat).to_multiset(),
        final(tree)@[final(heap)@[1] as int].b == old(tree)@[final(heap)@[1] as int].b,
        forall|index: int| 0 <= index < old(tree).len()
            && (index < node || index >= node + *old(used) - 1) ==>
            #[trigger] final(tree)@[index].a == old(tree)@[index].a,
        forall|index: int| 0 <= index < old(depths).len()
            && (index < node || index >= node + *old(used) - 1) ==>
            #[trigger] final(depths)@[index] == old(depths)@[index],
        forall|index: int| 0 <= index < old(tree).len()
            && (index >= node + *old(used) - 1
                || (index < node && !old(heap)@.subrange(1, *old(used) as int + 1).contains(index as u32))) ==>
            #[trigger] final(tree)@[index].b == old(tree)@[index].b,
        forall|index: int| 0 <= index < old(heap).len()
            && (index == 0 || (*old(used) < index < *final(end))) ==>
            #[trigger] final(heap)@[index] == old(heap)@[index],
))]
pub(super) fn construct(
    tree: &mut [Value],
    heap: &mut [u32],
    depths: &mut [u8],
    used: &mut usize,
    end: &mut usize,
    mut node: usize,
) {
    #[cfg(verus_keep_ghost)]
    verus_exec_expr!({
        hide(archive::binary);
        hide(archive::ready);
        hide(archive::finished);
        hide(Seq::<_>::no_duplicates);
    });
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost first_parent = node;
        let ghost count = *used;
        let ghost before_heap = heap@;
        let ghost before_tree = tree@;
        let ghost before_depths = depths@;
        let ghost original = heap@.subrange(1, *used as int + 1);
        let ghost total = mass::mass(model::records(original, tree@, depths@));
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        archive_lemmas::initialize(heap@, tree@, depths@, *used as nat, node as nat);
        frequency_lemmas::initialize(heap@, tree@, *used as nat);
        inventory_lemmas::initialize(original, node as nat);
        assert(archive::inventory(heap@, *used as nat, *end as nat) =~= original);
        assert(archive::binary(heap@.subrange(*end as int, heap.len() as int),
            tree@, node as nat, node as nat)) by {
            reveal(archive::binary);
        }
    }
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant 2 <= *used <= count <= 288, first_parent <= 288,
            node == first_parent + count - *used,
            *end == heap.len() - 2 * (count - *used),
            2 * *used <= *end <= heap.len(),
            first_parent + count - 1 <= tree.len(),
            first_parent + count - 1 <= depths.len(),
            heap.len() == before_heap.len(), tree.len() == before_tree.len(),
            depths.len() == before_depths.len(),
            order::valid(heap@, tree@, depths@, *used as nat),
            order::ordered_from(heap@, tree@, depths@, *used as nat, 1),
            heap@.subrange(1, *used as int + 1).no_duplicates(),
            forall|index: int| 1 <= index <= *used ==> #[trigger] heap@[index] < node,
            lemmas::origin(heap@.subrange(1, *used as int + 1), original, first_parent as nat),
            mass::valid_forest(model::records(heap@.subrange(1, *used as int + 1), tree@, depths@)),
            mass::mass(model::records(heap@.subrange(1, *used as int + 1), tree@, depths@)) == total,
            total <= 65535,
            archive::ready(heap@, tree@, depths@, *used as nat, *end as nat, node as nat),
            frequency::state(heap@, tree@, *used as nat, *end as nat),
            archive::binary(heap@.subrange(*end as int, heap.len() as int),
                tree@, first_parent as nat, node as nat),
            archive::inventory(heap@, *used as nat, *end as nat).to_multiset()
                == inventory::nodes(original, first_parent as nat, node as nat).to_multiset(),
            forall|index: int| 0 <= index < tree.len() && (index < first_parent || index >= node) ==>
                #[trigger] tree@[index].a == before_tree[index].a,
            forall|index: int| 0 <= index < depths.len() && (index < first_parent || index >= node) ==>
                #[trigger] depths@[index] == before_depths[index],
            forall|index: int| 0 <= index < tree.len()
                && (index >= node || (index < first_parent && !original.contains(index as u32))) ==>
                #[trigger] tree@[index].b == before_tree[index].b,
            forall|index: int| 0 <= index < heap.len() && (index == 0 || count < index < *end) ==>
                #[trigger] heap@[index] == before_heap[index],
        decreases *used,
    ))]
    loop {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost active = heap@.subrange(1, *used as int + 1);
            let ghost parent = node;
            let ghost previous_end = *end;
            let ghost previous_used = *used;
            let ghost previous_heap = heap@;
            let ghost previous_tree = tree@;
            let ghost previous_depths = depths@;
        }
        heap_merge::merge(tree, heap, depths, used, end, &mut node);
        #[cfg(verus_keep_ghost)]
        proof! {
            let next = heap@.subrange(1, *used as int + 1);
            let left = heap@[previous_end as int - 1];
            let right = heap@[previous_end as int - 2];
            assert(active[0] == left);
            assert(active.contains(left));
            lemmas::child_origin(active, original, first_parent as nat, left);
            lemmas::child_origin(active, original, first_parent as nat, right);
            lemmas::retain_origin(active, next, original, first_parent as nat, left, right, parent as u32);
            mass_lemmas::parent_depth_strict(
                previous_depths[left as int] as nat, previous_depths[right as int] as nat);
            archive_lemmas::merge(previous_heap, heap@, previous_tree, tree@,
                previous_depths, depths@, previous_used as nat, previous_end as nat, parent as u32);
            inventory_lemmas::step(original, first_parent as nat, parent as nat);
            let retired = previous_heap.subrange(previous_end as int, previous_heap.len() as int);
            archive_lemmas::active_disjoint(previous_heap, previous_tree, previous_depths,
                previous_used as nat, previous_end as nat, parent as nat, left);
            archive_lemmas::active_disjoint(previous_heap, previous_tree, previous_depths,
                previous_used as nat, previous_end as nat, parent as nat, right);
            archive_lemmas::binary_merge(retired, previous_tree, tree@,
                first_parent as nat, parent as u32, left, right);
            assert(heap@.subrange(*end as int, heap.len() as int) =~= seq![right, left] + retired);
        }
        if *used < 2 {
            #[cfg(verus_keep_ghost)]
            proof! {
                assert(*used == 1);
                assert(heap@.subrange(1, 2) =~= seq![heap@[1]]);
                assert(heap@[1] == node - 1);
                assert(tree@[heap@[1] as int].b == before_tree[heap@[1] as int].b);
                let records = model::records(heap@.subrange(1, 2), tree@, depths@);
                projection_lemmas::project_values(heap@.subrange(1, 2), tree@, depths@, 0);
                assert(records =~= seq![(tree@[heap@[1] as int].a as nat, depths@[heap@[1] as int] as nat)]);
                reveal_with_fuel(mass::mass, 2);
                mass_lemmas::depth_bound(records[0].0, records[0].1);
            }
            break;
        }
    }
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost collapsed = heap@;
        let ghost previous_end = *end;
    }
    heap_finish::store(tree, heap, depths, end);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(heap@.subrange(*end as int, heap.len() as int)
            =~= archive::inventory(collapsed, 1, previous_end as nat));
        assert(heap@.subrange(*end as int + 1, heap.len() as int)
            =~= collapsed.subrange(previous_end as int, collapsed.len() as int));
        reveal(frequency::state);
        assert(collapsed.subrange(1, 2) =~= seq![heap@[1]]);
        frequency_lemmas::finish(tree@, collapsed.subrange(previous_end as int, collapsed.len() as int), heap@[1]);
        assert forall|index: int| *end <= index < heap.len() implies
            lengths::distance(tree@, #[trigger] heap@[index], heap@[1]) * tree@[heap@[index] as int].a
                <= tree@[heap@[1] as int].a by {
            frequency_lemmas::path_product(heap@, tree@, depths@, *end as nat, heap@[1], index as nat);
        }
    }
}
