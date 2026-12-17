#[cfg(verus_keep_ghost)]
use crate::{
    encoder_heap_archive_specs as archive, encoder_heap_frequency_order_specs as frequency,
    encoder_heap_initial_specs as initial, encoder_heap_inventory_specs as inventory,
    encoder_heap_lengths_specs as lengths, encoder_heap_specs as heap_model,
    encoder_length_cost_specs as cost, encoder_length_encoded_cost_proofs as encoded_lemmas,
    encoder_length_encoded_cost_specs as encoded, encoder_length_reassign_specs as reassign,
    encoder_tree_specs as tree_model, encoder_tree_weight_specs as weights,
    huffman_specs as huffman,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::{code_assign, length_complete, Value};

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
        max_code < first_parent <= heap@[start as int], 1 <= maximum <= 15,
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
    ensures huffman::valid_prefix(result@, 15), huffman::slots(result@, 15) == 0,
        final(tree).len() == old(tree).len(),
        forall|node: int| max_code < node < first_parent && node < old(tree).len() ==>
            #[trigger] final(tree)@[node].b == old(tree)@[node].b,
        forall|node: int| 0 <= node <= max_code ==> #[trigger] final(tree)@[node].b <= maximum
            && (final(tree)@[node].b > 0) == (old(tree)@[node].a > 0),
        result@[0] == 0,
        forall|bits: int| maximum < bits < 16 ==> #[trigger] result@[bits] == 0,
        *final(fixed) == *old(fixed) + weights::sum(heap@.subrange(start as int + 1, heap.len() as int),
            cost::fixed(old(tree)@, static_tree@, max_code as nat, extra@, base as nat)),
        *final(fixed) as int == *old(fixed) as int
            + encoded::fixed_prefix(old(tree)@, static_tree@, extra@, base as nat, max_code as nat + 1),
        *final(optimal) as int == *old(optimal) as int
            + encoded::fixed_prefix(old(tree)@, final(tree)@, extra@, base as nat, max_code as nat + 1),
        *old(optimal) + initial::frequency_sum(old(tree)@, max_code as nat + 1) <= *final(optimal)
            <= *old(optimal) + initial::frequency_sum(old(tree)@, max_code as nat + 1) * 28,
        *old(fixed) <= *final(fixed)
            <= *old(fixed) + initial::frequency_sum(old(tree)@, max_code as nat + 1) * 28,
        forall|minimum: u16| #[trigger] encoded::static_minimum(static_tree@, max_code as nat + 1, minimum) ==>
            *final(fixed) >= *old(fixed) + initial::frequency_sum(old(tree)@, max_code as nat + 1) * minimum,
        forall|bound: u16| #[trigger] encoded::static_maximum(static_tree@, extra@, base as nat, max_code as nat + 1, bound) ==>
            *final(fixed) <= *old(fixed) + initial::frequency_sum(old(tree)@, max_code as nat + 1) * bound,
        exists|generated: Seq<Value>| #[trigger] tree_model::assigned(
                generated, final(tree)@, max_code as nat + 1, max_code as nat + 1)
            && generated.len() == old(tree).len()
            && (forall|node: int| 0 <= node < old(tree).len() ==> #[trigger] generated[node].a == old(tree)@[node].a)
            && (forall|node: int| 0 <= node <= max_code ==> #[trigger] generated[node].b <= 15)
            && huffman::valid_histogram(tree_model::lengths(generated, max_code as nat + 1), result@)
            && *final(optimal) == *old(optimal) + weights::sum(heap@.subrange(start as int + 1, heap.len() as int),
                encoded::weight(generated, max_code as nat, extra@, base as nat))
            && exists|first: Seq<Value>| #[trigger] lengths::prefix(old(tree)@, first, heap@,
                    start as nat, heap.len() as nat, heap@[start as int], maximum as nat)
                && reassign::untouched(first, generated, heap@, start as nat + 1, max_code as nat)
                && *final(optimal) as int + reassign::cost(first,
                    heap@.subrange(start as int + 1, heap.len() as int), max_code as nat)
                    == *old(optimal) as int + weights::sum(heap@.subrange(start as int + 1, heap.len() as int),
                        cost::dynamic(old(tree)@, heap@[start as int], maximum as nat, max_code as nat, extra@, base as nat))
                        + reassign::cost(generated, heap@.subrange(start as int + 1, heap.len() as int), max_code as nat),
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
        hide(archive::finished);
        hide(archive::binary);
        hide(frequency::ordered);
        hide(frequency::paired);
        hide(lengths::prefix);
        hide(reassign::untouched);
        hide(tree_model::assigned);
    });
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost original = tree@;
        let ghost initial_fixed = *fixed;
    }
    let counts = length_complete::generate(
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
    code_assign::generate(tree, max_code, &counts);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(tree_model::assigned(generated, tree@, max_code as nat + 1, max_code as nat + 1));
        reveal(tree_model::assigned);
        assert(heap@[start as int] < 65536) by {
            reveal(archive::binary);
        }
        encoded_lemmas::archive_mass(original, heap@, start as nat, first_parent as nat,
            heap@[start as int], max_code as nat);
        encoded_lemmas::archive_fixed(original, static_tree@, extra@, base as nat,
            heap@, start as nat, first_parent as nat, heap@[start as int], max_code as nat);
        encoded_lemmas::archive_encoded(original, generated, tree@, extra@, base as nat,
            heap@, start as nat, first_parent as nat, heap@[start as int], max_code as nat);
        assert forall|bound: u16| #[trigger] encoded::static_maximum(
            static_tree@, extra@, base as nat, max_code as nat + 1, bound) implies
            *fixed <= initial_fixed + initial::frequency_sum(original, max_code as nat + 1) * bound by {
            encoded_lemmas::fixed_upper_bound(original, static_tree@,
                heap@.subrange(start as int + 1, heap.len() as int), max_code as nat,
                extra@, base as nat, bound);
        }
    }
    counts
}
