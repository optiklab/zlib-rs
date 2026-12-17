#[cfg(verus_keep_ghost)]
use crate::{
    encoder_heap_archive_specs as archive, encoder_heap_frequency_order_specs as frequency,
    encoder_heap_initial_proofs as initial_lemmas, encoder_heap_initial_specs as initial,
    encoder_heap_inventory_specs as inventory, encoder_heap_lengths_specs as lengths,
    encoder_heap_specs as heap_model, encoder_length_assignment_ready_proofs as assignment,
    encoder_length_completion_ready_proofs as ready, encoder_length_cost_specs as cost,
    encoder_length_encoded_cost_proofs as encoded_lemmas,
    encoder_length_encoded_cost_specs as encoded, encoder_length_entry_specs as selection,
    encoder_length_histogram_specs as histogram, encoder_length_pipeline_specs as pipeline,
    encoder_length_reassign_specs as reassign, encoder_tree_specs as tree_model,
    encoder_tree_weight_specs as weights, huffman_specs as huffman,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::{length_pipeline, length_reassign, Value};

#[allow(clippy::too_many_arguments)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires start < heap.len(), heap.len() <= 575,
        max_code < old(tree).len(), max_code < 288,
        archive::finished(heap@, old(tree)@, depths@, start as nat, heap@[start as int]),
        archive::binary(heap@.subrange(start as int + 1, heap.len() as int), old(tree)@,
            first_parent as nat, heap@[start as int] as nat + 1),
        heap@.subrange(start as int, heap.len() as int).to_multiset()
            == inventory::nodes(heap_model::selected(old(tree)@, max_code as nat + 1),
                first_parent as nat, heap@[start as int] as nat + 1).to_multiset(),
        forall|node: int| 0 <= node <= max_code && !heap_model::active(#[trigger] old(tree)@[node]) ==>
            old(tree)@[node].b == 0,
        max_code < first_parent <= heap@[start as int], max_code < 288, 1 <= maximum <= 15,
        max_code + 1 <= huffman::capacity(maximum as nat),
        frequency::ordered(old(tree)@, heap@.subrange(start as int, heap.len() as int)),
        frequency::paired(old(tree)@, heap@.subrange(start as int + 1, heap.len() as int)),
        maximum != 15 ==> forall|node: int| 0 <= node <= max_code ==>
            maximum * #[trigger] old(tree)@[node].a <= u16::MAX,
        max_code < base || max_code - base < extra.len(),
        forall|index: int| 0 <= index && index + base <= max_code ==> #[trigger] extra@[index] <= 13,
        static_tree.len() == 0 || (max_code < static_tree.len()
            && forall|node: int| 0 <= node <= max_code ==> #[trigger] static_tree@[node].b <= 15),
        *old(optimal) as int + (heap.len() - start - 1) * 1900515 <= usize::MAX,
        *old(fixed) as int + (heap.len() - start - 1) * 1834980 <= usize::MAX,
    ensures huffman::valid_histogram(tree_model::lengths(final(tree)@, max_code as nat + 1), result@),
        huffman::valid_prefix(result@, 15), huffman::slots(result@, 15) == 0,
        result@[0] == 0,
        forall|bits: int| maximum < bits < 16 ==> #[trigger] result@[bits] == 0,
        forall|node: int| 0 <= node <= max_code ==> #[trigger] final(tree)@[node].b <= maximum
            && (final(tree)@[node].b > 0) == (old(tree)@[node].a > 0),
        final(tree).len() == old(tree).len(),
        forall|node: int| max_code < node < first_parent && node < old(tree).len() ==>
            #[trigger] final(tree)@[node].b == old(tree)@[node].b,
        forall|node: int| 0 <= node < old(tree).len() ==> #[trigger] final(tree)@[node].a == old(tree)@[node].a,
        *final(fixed) == *old(fixed) + weights::sum(heap@.subrange(start as int + 1, heap.len() as int),
            cost::fixed(old(tree)@, static_tree@, max_code as nat, extra@, base as nat)),
        *final(optimal) == *old(optimal) + weights::sum(heap@.subrange(start as int + 1, heap.len() as int),
            encoded::weight(final(tree)@, max_code as nat, extra@, base as nat)),
        *old(optimal) + initial::frequency_sum(old(tree)@, max_code as nat + 1) <= *final(optimal)
            <= *old(optimal) + initial::frequency_sum(old(tree)@, max_code as nat + 1) * 28,
        *old(fixed) <= *final(fixed)
            <= *old(fixed) + initial::frequency_sum(old(tree)@, max_code as nat + 1) * 28,
        forall|minimum: u16| #[trigger] encoded::static_minimum(static_tree@, max_code as nat + 1, minimum) ==>
            *final(fixed) >= *old(fixed) + initial::frequency_sum(old(tree)@, max_code as nat + 1) * minimum,
        exists|generated: Seq<Value>| #[trigger] lengths::prefix(old(tree)@, generated, heap@,
                start as nat, heap.len() as nat, heap@[start as int], maximum as nat)
            && reassign::untouched(generated, final(tree)@, heap@, start as nat + 1, max_code as nat)
            && *final(optimal) as int + reassign::cost(generated,
                heap@.subrange(start as int + 1, heap.len() as int), max_code as nat)
                == *old(optimal) as int + weights::sum(heap@.subrange(start as int + 1, heap.len() as int),
                    cost::dynamic(old(tree)@, heap@[start as int], maximum as nat, max_code as nat, extra@, base as nat))
                    + reassign::cost(final(tree)@, heap@.subrange(start as int + 1, heap.len() as int), max_code as nat),
))]
pub(super) fn generate(
    tree: &mut [Value],
    heap: &[u32],
    depths: &[u8],
    start: usize,
    first_parent: usize,
    max_code: usize,
    maximum: u16,
    extra: &[u8],
    base: usize,
    static_tree: &[Value],
    optimal: &mut usize,
    fixed: &mut usize,
) -> [u16; 16] {
    #[cfg(verus_keep_ghost)]
    verus_exec_expr!({
        hide(archive::binary);
        hide(archive::finished);
        hide(frequency::ordered);
        hide(frequency::paired);
        hide(lengths::prefix);
        hide(reassign::untouched);
        hide(huffman::valid_histogram);
        hide(Seq::<_>::no_duplicates);
    });
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost original = tree@;
        let ghost initial_fixed = *fixed;
        let ghost root = heap@[start as int];
        let ghost nodes = heap@.subrange(start as int + 1, heap.len() as int);
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(root < tree.len() && root < 65536 && max_code < tree.len()) by {
            reveal(archive::finished);
            reveal(archive::binary);
        }
        assert forall|position: int| start <= position < heap.len() implies #[trigger] heap@[position] < tree.len() by {
            reveal(archive::finished);
        }
        let leaves = heap_model::selected(tree@, max_code as nat + 1);
        assert forall|index: int| 0 <= index < leaves.len() implies #[trigger] leaves[index] <= max_code by {
            crate::encoder_heap_proofs::selected_bounds(tree@, max_code as nat + 1);
        }
        assert(pipeline::leaves(heap@, start as nat, root, leaves, first_parent as nat, max_code as nat));
    }
    let (counts, reassign) = length_pipeline::generate(
        tree,
        heap,
        depths,
        start,
        first_parent,
        max_code,
        maximum,
        extra,
        base,
        static_tree,
        optimal,
        fixed,
    );
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost generated = tree@;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(tree.len() == original.len()
            && forall|node: int| 0 <= node < original.len() ==> #[trigger] tree@[node].a == original[node].a) by {
            reveal(lengths::prefix);
        }
        ready::generated_lengths(original, tree@, heap@, depths@, start as nat, root, maximum as nat);
        assert forall|index: int| 0 <= index < nodes.len() implies #[trigger] nodes[index] < original.len() by {
            assert(nodes[index] == heap@[start + 1 + index]);
        }
        ready::dynamic_bound(original, nodes, root, maximum as nat, max_code as nat, extra@, base as nat);
    }
    if reassign {
        #[cfg(verus_keep_ghost)]
        proof! {
            if maximum != 15 {
                assert forall|position: int| start < position < heap.len() && #[trigger] heap@[position] <= max_code implies {
                    let node = heap@[position] as int;
                    let assigned = reassign::assigned(counts@, maximum as nat,
                        selection::count(heap@.subrange(position + 1, heap.len() as int), max_code as nat) as nat);
                    assigned * tree@[node].a <= u16::MAX && tree@[node].b * tree@[node].a <= u16::MAX
                } by {
                    let node = heap@[position] as int;
                    let rank = selection::count(heap@.subrange(position + 1, heap.len() as int), max_code as nat) as nat;
                    ready::assigned_upper(counts@, maximum as nat, rank);
                    let assigned = reassign::assigned(counts@, maximum as nat, rank);
                    assert(assigned * tree@[node].a <= u16::MAX && tree@[node].b * tree@[node].a <= u16::MAX)
                        by(nonlinear_arith)
                        requires assigned <= maximum, tree@[node].b <= maximum,
                            maximum * tree@[node].a <= u16::MAX;
                }
            }
        }
        length_reassign::run(
            tree,
            heap,
            start + 1,
            max_code,
            maximum as usize,
            &counts,
            optimal,
        );
        #[cfg(verus_keep_ghost)]
        proof! {
            assert forall|bits: int| 0 <= bits < 16 implies #[trigger] counts@[bits]
                == histogram::bucket(nodes, reassign::levels(tree@, max_code as nat), bits as nat) by {
                assert(reassign::bucket(tree@, nodes, max_code as nat, bits as nat) == counts@[bits]);
            }
        }
    } else {
        #[cfg(verus_keep_ghost)]
        proof! {
            assignment::no_reassignment(original, tree@, heap@, start as nat, root,
                maximum as nat, max_code as nat, counts@);
            assert(reassign::untouched(generated, tree@, heap@, start as nat + 1, max_code as nat)) by {
                reveal(reassign::untouched);
            }
        }
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        crate::encoder_length_ready_proofs::count_zero_suffix(counts@, maximum as nat, 15);
        assignment::prepare_assignment(original, generated, tree@, heap@, start as nat,
            first_parent as nat, root, maximum as nat, max_code as nat, counts@);
        assert(lengths::prefix(original, generated, heap@, start as nat, heap.len() as nat, root, maximum as nat));
        assignment::unused_leaf_frame(original, generated, tree@, heap@, start as nat,
            first_parent as nat, root, max_code as nat, maximum as nat);
        assert(tree.len() == original.len()
            && forall|node: int| 0 <= node < original.len() ==> #[trigger] tree@[node].a == original[node].a) by {
            reveal(reassign::untouched);
            reveal(lengths::prefix);
        }
        assignment::maximum_bound(tree@, max_code as nat + 1, counts@, maximum as nat);
        encoded_lemmas::normalize(original, generated, tree@, heap@, start as nat, root,
            maximum as nat, max_code as nat, extra@, base as nat);
        assignment::bounded_levels(tree@, nodes, max_code as nat, counts@);
        initial_lemmas::frequency_frame(original, tree@, max_code as nat + 1);
        encoded_lemmas::archive_mass(tree@, heap@, start as nat, first_parent as nat, root, max_code as nat);
        encoded_lemmas::mass_lower_bound(tree@, nodes, max_code as nat, extra@, base as nat);
        encoded_lemmas::mass_upper_bound(tree@, nodes, max_code as nat, extra@, base as nat);
        encoded_lemmas::archive_mass(original, heap@, start as nat, first_parent as nat, root, max_code as nat);
        encoded_lemmas::fixed_bounds(original, static_tree@, nodes, max_code as nat, extra@, base as nat, 0);
        assert forall|minimum: u16| #[trigger] encoded::static_minimum(static_tree@, max_code as nat + 1, minimum)
            implies *fixed >= initial_fixed + initial::frequency_sum(original, max_code as nat + 1) * minimum by {
            encoded_lemmas::fixed_bounds(original, static_tree@, nodes, max_code as nat, extra@, base as nat, minimum);
        }
    }
    counts
}
