#[cfg(verus_keep_ghost)]
use crate::{
    encoder_heap_archive_specs as archive, encoder_heap_frequency_order_proofs as frequency_lemmas,
    encoder_heap_frequency_order_specs as frequency, encoder_heap_mass_specs as mass,
    encoder_heap_order_specs as order, encoder_heap_projection_proofs as lemmas,
    encoder_heap_projection_specs as model,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::{heap_parent, heap_remove, heap_sift, Value};

#[cfg_attr(verus_keep_ghost, verus_spec(
    requires 2 <= *old(used) <= 288,
        2 * *old(used) <= *old(end) <= old(heap).len(),
        *old(node) < old(tree).len(), *old(node) < old(depths).len(), *old(node) <= 65535,
        order::valid(old(heap)@, old(tree)@, old(depths)@, *old(used) as nat),
        order::ordered_from(old(heap)@, old(tree)@, old(depths)@, *old(used) as nat, 1),
        old(heap)@.subrange(1, *old(used) as int + 1).no_duplicates(),
        forall|index: int| 1 <= index <= *old(used) ==> #[trigger] old(heap)@[index] < *old(node),
        mass::valid_forest(model::records(
            old(heap)@.subrange(1, *old(used) as int + 1), old(tree)@, old(depths)@)),
        mass::mass(model::records(
            old(heap)@.subrange(1, *old(used) as int + 1), old(tree)@, old(depths)@)) <= 65535,
    ensures *final(used) == *old(used) - 1, *final(end) == *old(end) - 2,
        *final(node) == *old(node) + 1,
        final(heap).len() == old(heap).len(), final(tree).len() == old(tree).len(),
        final(depths).len() == old(depths).len(),
        order::valid(final(heap)@, final(tree)@, final(depths)@, *final(used) as nat),
        order::ordered_from(final(heap)@, final(tree)@, final(depths)@, *final(used) as nat, 1),
        final(heap)@.subrange(1, *final(used) as int + 1).no_duplicates(),
        forall|index: int| 1 <= index <= *final(used) ==> #[trigger] final(heap)@[index] < *final(node),
        mass::valid_forest(model::records(
            final(heap)@.subrange(1, *final(used) as int + 1), final(tree)@, final(depths)@)),
        mass::mass(model::records(
            final(heap)@.subrange(1, *final(used) as int + 1), final(tree)@, final(depths)@))
            == mass::mass(model::records(
                old(heap)@.subrange(1, *old(used) as int + 1), old(tree)@, old(depths)@)),
        final(heap)@[*old(end) as int - 1] == old(heap)@[1],
        final(heap)@[*old(end) as int - 2] != old(heap)@[1],
        final(heap)@[*old(end) as int - 2] < *old(node),
        old(heap)@.subrange(1, *old(used) as int + 1).contains(final(heap)@[*old(end) as int - 2]),
        final(heap)@.subrange(1, *final(used) as int + 1).contains(*old(node) as u32),
        final(heap)@.subrange(1, *final(used) as int + 1).to_multiset()
            == old(heap)@.subrange(1, *old(used) as int + 1).to_multiset()
                .remove(old(heap)@[1]).remove(final(heap)@[*old(end) as int - 2]).insert(*old(node) as u32),
        final(tree)@[old(heap)@[1] as int].b == *old(node),
        final(tree)@[final(heap)@[*old(end) as int - 2] as int].b == *old(node),
        final(tree)@[*old(node) as int].a as nat == old(tree)@[old(heap)@[1] as int].a as nat
            + old(tree)@[final(heap)@[*old(end) as int - 2] as int].a as nat,
        final(depths)@[*old(node) as int] as nat == mass::merged_depth(
            old(depths)@[old(heap)@[1] as int] as nat,
            old(depths)@[final(heap)@[*old(end) as int - 2] as int] as nat),
        forall|index: int| 0 <= index < old(tree).len() && index != *old(node) ==>
            #[trigger] final(tree)@[index].a == old(tree)@[index].a,
        forall|index: int| 0 <= index < old(tree).len() && index != old(heap)@[1]
            && index != final(heap)@[*old(end) as int - 2] ==>
            #[trigger] final(tree)@[index].b == old(tree)@[index].b,
        forall|index: int| 0 <= index < old(depths).len() && index != *old(node) ==>
            #[trigger] final(depths)@[index] == old(depths)@[index],
        forall|index: int| 0 <= index < old(heap).len() && (index == 0 || index > *final(used))
            && index != *old(end) - 1 && index != *old(end) - 2 ==>
            #[trigger] final(heap)@[index] == old(heap)@[index],
        archive::ready(old(heap)@, old(tree)@, old(depths)@, *old(used) as nat, *old(end) as nat, *old(node) as nat)
            && frequency::state(old(heap)@, old(tree)@, *old(used) as nat, *old(end) as nat) ==>
            frequency::state(final(heap)@, final(tree)@, *final(used) as nat, *final(end) as nat),
))]
pub(super) fn merge(
    tree: &mut [Value],
    heap: &mut [u32],
    depths: &mut [u8],
    used: &mut usize,
    end: &mut usize,
    node: &mut usize,
) {
    #[cfg(verus_keep_ghost)]
    verus_exec_expr!({
        hide(archive::ready);
    });
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before_heap = heap@;
        let ghost before_tree = tree@;
        let ghost before_depths = depths@;
        let ghost count = *used;
        let ghost previous_end = *end;
        let ghost original = heap@.subrange(1, *used as int + 1);
    }
    let parent = *node;
    let left = heap_remove::remove(tree, heap, depths, used) as usize;
    let right = heap[1] as usize;
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost removed_heap = heap@;
        let ghost remaining = heap@.subrange(1, *used as int + 1);
        let ghost selected = seq![left as u32] + remaining;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        broadcast use vstd::multiset::group_multiset_axioms;
        lemmas::removal_freshness(original, remaining, parent as nat);
        assert(remaining[0] == right);
        assert(remaining.contains(right as u32));
        vstd::seq_lib::to_multiset_contains(remaining, right as u32);
        vstd::seq_lib::to_multiset_contains(original, right as u32);
        lemmas::merge_after_removal(before_heap, removed_heap, tree@, depths@, count as nat);
        lemmas::parent_bounds(selected, tree@, depths@);
        frequency_lemmas::after_removal(before_heap, removed_heap, tree@, depths@, count as nat);
    }
    *end -= 1;
    heap[*end] = left as u32;
    *end -= 1;
    heap[*end] = right as u32;
    heap_parent::create(tree, depths, parent, left, right);
    heap[1] = parent as u32;
    *node += 1;
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost inserted = heap@.subrange(1, *used as int + 1);
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|index: int| 0 <= index < selected.len() implies
            #[trigger] selected[index] != parent by {
            if index == 0 {
                assert(selected[index] == before_heap[1]);
            } else {
                assert(selected[index] == remaining[index - 1]);
            }
        }
        lemmas::project_parent(selected, before_tree, before_depths, tree@, depths@, parent as u32);
        lemmas::fresh_root(remaining, parent as u32);
        assert(inserted =~= remaining.update(0, parent as u32));
        let tail = selected.skip(2);
        assert(inserted =~= tail.insert(0, parent as u32));
        vstd::seq_lib::to_multiset_insert(tail, 0, parent as u32);
        vstd::seq_lib::to_multiset_build(tail, parent as u32);
        lemmas::forest_permutation(tail.push(parent as u32), inserted, tree@, depths@);
        assert forall|index: int| 1 <= index <= *used implies
            #[trigger] removed_heap[index] != parent by {
            assert(remaining[index - 1] == removed_heap[index]);
        }
        lemmas::sift_ready(removed_heap, heap@, before_tree, before_depths,
            tree@, depths@, *used as nat, parent as u32);
    }
    heap_sift::sift(tree, heap, depths, *used, 1);
    #[cfg(verus_keep_ghost)]
    proof! {
        broadcast use vstd::multiset::group_multiset_axioms;
        let final_nodes = heap@.subrange(1, *used as int + 1);
        lemmas::forest_permutation(inserted, final_nodes, tree@, depths@);
        lemmas::permutation_freshness(inserted, final_nodes, *node as nat);
        vstd::seq_lib::to_multiset_contains(final_nodes, parent as u32);
        assert forall|index: int| 1 <= index <= *used implies
            #[trigger] heap@[index] < *node by {
            assert(final_nodes[index - 1] == heap@[index]);
        }
        frequency_lemmas::after_parent(before_tree, tree@, remaining, final_nodes, left as u32, parent as u32);
        if archive::ready(before_heap, before_tree, before_depths, count as nat, previous_end as nat, parent as nat)
            && frequency::state(before_heap, before_tree, count as nat, previous_end as nat) {
            let retired = before_heap.subrange(previous_end as int, before_heap.len() as int);
            assert(heap@.subrange(*end as int, heap.len() as int) =~= seq![right as u32, left as u32] + retired);
            assert forall|index: int| 1 <= index < count implies #[trigger] heap@[index] < tree.len()
                && tree@[heap@[index] as int].a >= before_tree[right as int].a by {
                assert(final_nodes[index - 1] == heap@[index]);
            }
            frequency_lemmas::advance(before_heap, heap@, before_tree, tree@, before_depths,
                count as nat, previous_end as nat, parent as u32, left as u32, right as u32);
        }
    }
}
