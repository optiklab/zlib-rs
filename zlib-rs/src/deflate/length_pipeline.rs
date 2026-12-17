#[cfg(verus_keep_ghost)]
use crate::{
    encoder_heap_archive_specs as archive, encoder_heap_frequency_order_proofs as frequency_lemmas,
    encoder_heap_frequency_order_specs as frequency, encoder_heap_lengths_specs as lengths,
    encoder_length_balance_specs as balance, encoder_length_cost_ready_proofs as cost_ready,
    encoder_length_cost_specs as cost, encoder_length_entry_specs as selection,
    encoder_length_histogram_specs as histogram, encoder_length_pipeline_specs as model,
    encoder_length_rank_product_proofs as rank_products, encoder_length_ready_proofs as ready,
    encoder_length_reassign_specs as reassign, encoder_length_strict_prefix_proofs as strict,
    encoder_tree_weight_specs as weights, huffman_specs as huffman,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::{length_finish, length_generate, Value};

#[allow(clippy::too_many_arguments)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires start < heap.len(), heap.len() <= 575,
        archive::finished(heap@, old(tree)@, depths@, start as nat, heap@[start as int]),
        archive::binary(heap@.subrange(start as int + 1, heap.len() as int), old(tree)@,
            _first_parent as nat, heap@[start as int] as nat + 1),
        exists|leaves: Seq<u32>| model::leaves(heap@, start as nat, heap@[start as int], leaves,
            _first_parent as nat, max_code as nat),
        max_code < _first_parent <= heap@[start as int], max_code < 288, 1 <= maximum <= 15,
        max_code + 1 <= huffman::capacity(maximum as nat),
        max_code < base || max_code - base < extra.len(),
        forall|index: int| 0 <= index && index + base <= max_code ==> #[trigger] extra@[index] <= 13,
        static_tree.len() == 0 || (max_code < static_tree.len()
            && forall|node: int| 0 <= node <= max_code ==> #[trigger] static_tree@[node].b <= 15),
        *old(optimal) as int + (heap.len() - start - 1) * 1834980 <= usize::MAX,
        *old(fixed) as int + (heap.len() - start - 1) * 1834980 <= usize::MAX,
    ensures huffman::valid_prefix(result.0@, 15), huffman::slots(result.0@, 15) == 0,
        balance::count(result.0@, maximum as nat)
            == selection::count(heap@.subrange(start as int + 1, heap.len() as int), max_code as nat),
        result.0@[0] == 0,
        forall|index: int| maximum < index < 16 ==> #[trigger] result.0@[index] == 0,
        maximum == 15 ==> forall|bits: int| 1 <= bits <= 6 ==> #[trigger] result.0@[bits]
            == histogram::bucket(heap@.subrange(start as int + 1, heap.len() as int),
                histogram::observed(old(tree)@, heap@[start as int], maximum as nat, max_code as nat), bits as nat),
        result.1 == (lengths::overflows(old(tree)@, heap@, start as nat + 1, heap.len() as nat,
            heap@[start as int], maximum as nat) != 0),
        lengths::prefix(old(tree)@, final(tree)@, heap@, start as nat, heap.len() as nat,
            heap@[start as int], maximum as nat),
        !result.1 ==> histogram::histogram(heap@.subrange(start as int + 1, heap.len() as int),
            histogram::observed(old(tree)@, heap@[start as int], maximum as nat, max_code as nat), result.0@),
        *final(optimal) == *old(optimal) + weights::sum(heap@.subrange(start as int + 1, heap.len() as int),
            cost::dynamic(old(tree)@, heap@[start as int], maximum as nat, max_code as nat, extra@, base as nat)),
        *final(fixed) == *old(fixed) + weights::sum(heap@.subrange(start as int + 1, heap.len() as int),
            cost::fixed(old(tree)@, static_tree@, max_code as nat, extra@, base as nat)),
        *final(optimal) as int >= reassign::cost(final(tree)@,
            heap@.subrange(start as int + 1, heap.len() as int), max_code as nat),
        maximum == 15
            && frequency::ordered(old(tree)@, heap@.subrange(start as int, heap.len() as int))
            && frequency::paired(old(tree)@, heap@.subrange(start as int + 1, heap.len() as int)) ==>
            forall|position: int| start < position < heap.len() && #[trigger] heap@[position] <= max_code ==> {
                let node = heap@[position] as int;
                let assigned = reassign::assigned(result.0@, 15,
                    selection::count(heap@.subrange(position + 1, heap.len() as int), max_code as nat) as nat);
                assigned * final(tree)@[node].a <= u16::MAX
                    && final(tree)@[node].b * final(tree)@[node].a <= u16::MAX
            },
))]
pub(super) fn generate(
    tree: &mut [Value],
    heap: &[u32],
    depths: &[u8],
    start: usize,
    _first_parent: usize,
    max_code: usize,
    maximum: u16,
    extra: &[u8],
    base: usize,
    static_tree: &[Value],
    optimal: &mut usize,
    fixed: &mut usize,
) -> ([u16; 16], bool) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost original = tree@;
        let ghost root = heap@[start as int];
        let ghost leaves = choose|leaves: Seq<u32>| model::leaves(heap@, start as nat, root,
            leaves, _first_parent as nat, max_code as nat);
    }
    let (mut counts, mut overflow) = length_generate::first_pass(
        tree,
        heap,
        depths,
        start,
        max_code,
        maximum,
        extra,
        base,
        static_tree,
        optimal,
        fixed,
    );
    #[cfg(verus_keep_ghost)]
    proof! {
        ready::prepare(heap@, original, depths@, start as nat, root, leaves,
            _first_parent as nat, maximum as nat, max_code as nat, counts@);
        cost_ready::generated_cost_covers_lengths(original, tree@, heap@, start as nat,
            root, maximum as nat, max_code as nat, extra@, base as nat);
        if overflow > 0 {
            strict::prepare(heap@, original, depths@, start as nat, root, leaves,
                _first_parent as nat, maximum as nat, max_code as nat, counts@);
        }
    }
    let reassign = length_finish::finish(&mut counts, maximum as usize, &mut overflow);
    #[cfg(verus_keep_ghost)]
    proof! {
        if maximum == 15
            && frequency::ordered(original, heap@.subrange(start as int, heap.len() as int))
            && frequency::paired(original, heap@.subrange(start as int + 1, heap.len() as int)) {
            assert forall|position: int| start < position < heap.len() && #[trigger] heap@[position] <= max_code implies {
                let node = heap@[position] as int;
                let assigned = reassign::assigned(counts@, 15,
                    selection::count(heap@.subrange(position + 1, heap.len() as int), max_code as nat) as nat);
                assigned * tree@[node].a <= u16::MAX && tree@[node].b * tree@[node].a <= u16::MAX
            } by {
                rank_products::assigned_product(heap@, original, depths@, start as nat, root,
                    position as nat, max_code as nat, counts@);
                frequency_lemmas::clamped_product(heap@, original, depths@, start as nat, root,
                    position as nat, 15, 0);
            }
        }
    }
    (counts, reassign)
}
