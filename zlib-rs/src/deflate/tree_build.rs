#[cfg(verus_keep_ghost)]
use crate::{
    encoder_heap_archive_specs as archive, encoder_heap_initial_specs as initial,
    encoder_heap_lengths_specs as lengths, encoder_heap_padding_specs as padding,
    encoder_heap_preparation_specs as preparation, encoder_heap_specs as heap_model,
    encoder_length_cost_specs as cost, encoder_length_encoded_cost_proofs as encoded_lemmas,
    encoder_length_encoded_cost_specs as encoded, encoder_length_reassign_specs as reassign,
    encoder_match_word_proofs as word_lemmas, encoder_match_word_specs as words,
    encoder_tree_entry_ready_proofs as ready, encoder_tree_specs as tree_model,
    encoder_tree_weight_specs as weights, huffman_specs as huffman,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::{heap_build, tree_finish, Value};

#[allow(clippy::too_many_arguments)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires 3 <= elements <= 288, 2 * elements - 1 <= old(tree).len(),
        2 * elements - 1 <= old(depths).len(), 2 * elements <= old(heap).len() <= 575,
        1 <= maximum <= 15, elements <= huffman::capacity(maximum as nat),
        initial::frequency_sum(old(tree)@, elements as nat)
            + padding::count(heap_model::selected(old(tree)@, elements as nat).len()) <= 65535,
        maximum != 15 ==> forall|node: int| 0 <= node < elements ==>
            maximum * #[trigger] old(tree)@[node].a <= u16::MAX,
        elements <= base || elements - base <= extra.len(),
        forall|index: int| 0 <= index && index + base < elements ==> #[trigger] extra@[index] <= 13,
        static_tree.len() == 0 || (elements <= static_tree.len()
            && forall|node: int| 0 <= node < elements ==> #[trigger] static_tree@[node].b <= 15),
        *old(optimal) >= padding::count(heap_model::selected(old(tree)@, elements as nat).len()),
        *old(fixed) >= padding::cost(static_tree@, heap_model::selected(old(tree)@, elements as nat).len(),
            heap_model::maximum(old(tree)@, elements as nat)),
        *old(optimal) as int + (old(heap).len() - 1) * 1900515 <= usize::MAX,
        *old(fixed) as int + (old(heap).len() - 1) * 1834980 <= usize::MAX,
    ensures *final(max_code) < elements, *final(used) == 1,
        forall|node: int| *final(max_code) < node < elements ==> #[trigger] final(tree)@[node].b == 0,
        tree_model::assigned(final(tree)@, final(tree)@, elements as nat, elements as nat),
        huffman::valid_histogram(tree_model::lengths(final(tree)@, elements as nat), result@),
        forall|node: int| 0 <= node <= *final(max_code) ==> #[trigger] final(tree)@[node].b <= maximum,
        forall|node: int| 0 <= node < elements && #[trigger] old(tree)@[node].a > 0 ==>
            node <= *final(max_code) && 1 <= final(tree)@[node].b <= maximum
                && words::node_ready(final(tree)@[node]),
        *old(optimal) + initial::frequency_sum(old(tree)@, elements as nat) <= *final(optimal),
        encoded::zero_dummy_extra(extra@, base as nat) ==>
            *final(optimal) as int >= *old(optimal) as int
                + encoded::fixed_prefix(old(tree)@, final(tree)@, extra@, base as nat, elements as nat),
        *final(optimal) <= *old(optimal) + 28 * (initial::frequency_sum(old(tree)@, elements as nat)
            + padding::count(heap_model::selected(old(tree)@, elements as nat).len())),
        *final(fixed) <= *old(fixed) + 28 * (initial::frequency_sum(old(tree)@, elements as nat)
            + padding::count(heap_model::selected(old(tree)@, elements as nat).len())),
        (static_tree.len() == 0 || encoded::zero_dummy_extra(extra@, base as nat)) ==>
            *final(fixed) as int == *old(fixed) as int
                + encoded::fixed_prefix(old(tree)@, static_tree@, extra@, base as nat, elements as nat),
        forall|bound: u16| #[trigger] encoded::static_maximum(static_tree@, extra@, base as nat, elements as nat, bound) ==>
            *final(fixed) as int + padding::cost(static_tree@,
                heap_model::selected(old(tree)@, elements as nat).len(), heap_model::maximum(old(tree)@, elements as nat))
                <= *old(fixed) as int + (initial::frequency_sum(old(tree)@, elements as nat)
                    + padding::count(heap_model::selected(old(tree)@, elements as nat).len())) * bound,
        forall|minimum: u16| #[trigger] encoded::static_minimum(static_tree@, elements as nat, minimum) ==>
            *final(fixed) as int + padding::cost(static_tree@,
                heap_model::selected(old(tree)@, elements as nat).len(), heap_model::maximum(old(tree)@, elements as nat))
                >= *old(fixed) as int + (initial::frequency_sum(old(tree)@, elements as nat)
                    + padding::count(heap_model::selected(old(tree)@, elements as nat).len())) * minimum,
        final(tree).len() == old(tree).len(), final(heap).len() == old(heap).len(),
        final(depths).len() == old(depths).len(), *final(end) < final(heap).len(),
        final(heap)@[*final(end) as int] == final(heap)@[1],
        final(heap)@[0] == old(heap)@[0],
        forall|index: int| final(heap)@[1] < index < old(depths).len() ==>
            #[trigger] final(depths)@[index] == old(depths)@[index],
        huffman::valid_prefix(result@, 15), huffman::slots(result@, 15) == 0,
        huffman::valid_histogram(tree_model::lengths(final(tree)@, *final(max_code) as nat + 1), result@),
        tree_model::assigned(final(tree)@, final(tree)@, *final(max_code) as nat + 1, *final(max_code) as nat + 1),
        result@[0] == 0,
        forall|bits: int| maximum < bits < 16 ==> #[trigger] result@[bits] == 0,
        exists|constructed: Seq<Value>, generated: Seq<Value>|
            constructed.len() == old(tree).len() && generated.len() == old(tree).len()
            && #[trigger] tree_model::assigned(generated, final(tree)@, *final(max_code) as nat + 1, *final(max_code) as nat + 1)
            && #[trigger] archive::finished(final(heap)@, constructed, final(depths)@, *final(end) as nat, final(heap)@[1])
            && (forall|node: int| 0 <= node < elements ==> #[trigger] constructed[node].a
                == preparation::frequency(old(tree)@, heap_model::maximum(old(tree)@, elements as nat),
                    padding::count(heap_model::selected(old(tree)@, elements as nat).len()), node))
            && (forall|node: int| 0 <= node < old(tree).len() ==> #[trigger] generated[node].a == constructed[node].a)
            && (forall|node: int| 0 <= node <= *final(max_code) ==> #[trigger] generated[node].b <= 15)
            && huffman::valid_histogram(tree_model::lengths(generated, *final(max_code) as nat + 1), result@)
            && *final(fixed) as int + padding::cost(static_tree@,
                heap_model::selected(old(tree)@, elements as nat).len(), heap_model::maximum(old(tree)@, elements as nat))
                == *old(fixed) as int + weights::sum(final(heap)@.subrange(*final(end) as int + 1, final(heap).len() as int),
                    cost::fixed(constructed, static_tree@, *final(max_code) as nat, extra@, base as nat))
            && *final(fixed) as int + padding::cost(static_tree@,
                heap_model::selected(old(tree)@, elements as nat).len(), heap_model::maximum(old(tree)@, elements as nat))
                == *old(fixed) as int + encoded::fixed_prefix(constructed, static_tree@,
                    extra@, base as nat, *final(max_code) as nat + 1)
            && exists|first: Seq<Value>| #[trigger] lengths::prefix(constructed, first, final(heap)@,
                    *final(end) as nat, final(heap).len() as nat, final(heap)@[1], maximum as nat)
                && reassign::untouched(first, generated, final(heap)@, *final(end) as nat + 1, *final(max_code) as nat)
                && *final(optimal) as int + padding::count(heap_model::selected(old(tree)@, elements as nat).len())
                    + reassign::cost(first, final(heap)@.subrange(*final(end) as int + 1, final(heap).len() as int), *final(max_code) as nat)
                    == *old(optimal) as int + weights::sum(final(heap)@.subrange(*final(end) as int + 1, final(heap).len() as int),
                        cost::dynamic(constructed, final(heap)@[1], maximum as nat, *final(max_code) as nat, extra@, base as nat))
                        + reassign::cost(generated, final(heap)@.subrange(*final(end) as int + 1, final(heap).len() as int), *final(max_code) as nat),
))]
pub(super) fn build(
    tree: &mut [Value],
    elements: usize,
    heap: &mut [u32],
    depths: &mut [u8],
    used: &mut usize,
    end: &mut usize,
    max_code: &mut usize,
    maximum: u16,
    extra: &[u8],
    base: usize,
    static_tree: &[Value],
    optimal: &mut usize,
    fixed: &mut usize,
) -> [u16; 16] {
    #[cfg(verus_keep_ghost)]
    verus_exec_expr!({
        hide(archive::finished);
        hide(archive::binary);
        hide(crate::encoder_heap_frequency_order_specs::ordered);
        hide(crate::encoder_heap_frequency_order_specs::paired);
        hide(lengths::prefix);
        hide(reassign::untouched);
        hide(tree_model::assigned);
    });
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost original = tree@;
        let ghost initial_fixed = *fixed;
    }
    *max_code = heap_build::build(
        tree,
        elements,
        heap,
        depths,
        used,
        end,
        optimal,
        fixed,
        static_tree,
    );
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost constructed = tree@;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        ready::prepare(original, tree@, heap@, *end as nat, heap@[1], elements as nat,
            *max_code as nat, maximum as nat, heap_model::maximum(original, elements as nat),
            padding::count(heap_model::selected(original, elements as nat).len()));
        encoded_lemmas::maximum_mass(tree@, elements as nat, *max_code as nat);
        assert forall|node: int| *max_code < node < elements implies
            #[trigger] constructed[node].b == 0 by {
            assert(constructed[node].a == 0);
        }
    }
    let counts = tree_finish::generate(
        tree,
        heap,
        depths,
        *end,
        elements,
        *max_code,
        maximum,
        extra,
        base,
        static_tree,
        optimal,
        fixed,
    );
    #[cfg(verus_keep_ghost)]
    proof! {
        crate::encoder_heap_proofs::selected_maximum(constructed, elements as nat);
        encoded_lemmas::maximum_fixed(constructed, static_tree@, extra@, base as nat,
            elements as nat, *max_code as nat);
        if encoded::zero_dummy_extra(extra@, base as nat) {
            encoded_lemmas::maximum_fixed(constructed, tree@, extra@, base as nat,
                elements as nat, *max_code as nat);
            encoded_lemmas::padded_fixed(original, constructed, tree@, extra@,
                base as nat, elements as nat);
            assert forall|node: int| 0 <= node < elements && #[trigger] constructed[node].a > 0 implies
                tree@[node].b >= 1 by {
                assert(node <= *max_code);
            }
            encoded_lemmas::dummy_code_minimum(original, constructed, tree@, elements as nat);
        }
        if static_tree.len() == 0 || encoded::zero_dummy_extra(extra@, base as nat) {
            encoded_lemmas::padded_fixed(original, constructed, static_tree@, extra@,
                base as nat, elements as nat);
        }
        assert forall|node: int| 0 <= node < elements && #[trigger] original[node].a > 0 implies
            node <= *max_code && 1 <= tree@[node].b <= maximum by {
            if constructed[node].a == 0 {
                crate::encoder_heap_build_ready_proofs::zero_origin(original,
                    heap_model::maximum(original, elements as nat),
                    padding::count(heap_model::selected(original, elements as nat).len()), node);
            }
        }
        assert(archive::finished(heap@, constructed, depths@, *end as nat, heap@[1]));
        let generated = choose|generated: Seq<Value>| generated.len() == constructed.len()
            && #[trigger] tree_model::assigned(generated, tree@, *max_code as nat + 1, *max_code as nat + 1)
            && huffman::valid_histogram(tree_model::lengths(generated, *max_code as nat + 1), counts@);
        assert(tree.len() == original.len()) by {
            reveal(tree_model::assigned);
        }
        crate::encoder_tree_proofs::self_assigned(generated, tree@, *max_code as nat + 1);
        assert forall|node: int| 0 <= node < elements && #[trigger] original[node].a > 0 implies
            words::node_ready(tree@[node]) by {
            word_lemmas::assigned_node_ready(tree@, *max_code as nat + 1, node);
        }
        assert(tree_model::lengths(generated, *max_code as nat + 1)
            =~= tree_model::lengths(tree@, *max_code as nat + 1)) by {
            reveal(tree_model::assigned);
        }
        crate::encoder_tree_proofs::assigned_zero_suffix(tree@, *max_code as nat + 1, elements as nat);
        assert forall|minimum: u16| #[trigger] encoded::static_minimum(static_tree@, elements as nat, minimum)
            implies *fixed as int + padding::cost(static_tree@,
                heap_model::selected(original, elements as nat).len(), heap_model::maximum(original, elements as nat))
                >= initial_fixed as int + (initial::frequency_sum(original, elements as nat)
                    + padding::count(heap_model::selected(original, elements as nat).len())) * minimum by {
            assert(encoded::static_minimum(static_tree@, *max_code as nat + 1, minimum));
        }
        assert forall|bound: u16| #[trigger] encoded::static_maximum(
            static_tree@, extra@, base as nat, elements as nat, bound) implies
            *fixed as int + padding::cost(static_tree@,
                heap_model::selected(original, elements as nat).len(), heap_model::maximum(original, elements as nat))
                <= initial_fixed as int + (initial::frequency_sum(original, elements as nat)
                    + padding::count(heap_model::selected(original, elements as nat).len())) * bound by {
            assert(encoded::static_maximum(static_tree@, extra@, base as nat, *max_code as nat + 1, bound));
        }
    }
    counts
}
