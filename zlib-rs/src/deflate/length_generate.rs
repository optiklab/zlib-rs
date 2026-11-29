#[cfg(verus_keep_ghost)]
use crate::{
    encoder_heap_archive_specs as archive, encoder_heap_lengths_proofs as length_lemmas,
    encoder_heap_lengths_specs as lengths, encoder_length_cost_specs as cost,
    encoder_length_entry_proofs as entry_lemmas,
    encoder_length_histogram_proofs as histogram_lemmas,
    encoder_length_histogram_specs as histogram, encoder_tree_weight_specs as weights,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::{length_histogram, tree_length, Value};

// Each archived node reserves u16::MAX * (15 length bits + 13 extra bits) of counter headroom.
#[allow(clippy::too_many_arguments)]
#[cfg_attr(verus_keep_ghost, verifier::loop_isolation(false))]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires start < heap.len(),
        archive::finished(heap@, old(tree)@, depths@, start as nat, heap@[start as int]),
        heap.len() <= 575, max_code < 288, 1 <= maximum <= 15,
        max_code < base || max_code - base < extra.len(),
        forall|index: int| 0 <= index && index + base <= max_code ==> #[trigger] extra@[index] <= 13,
        static_tree.len() == 0 || (max_code < static_tree.len()
            && forall|node: int| 0 <= node <= max_code ==> #[trigger] static_tree@[node].b <= 15),
        *old(optimal) as int + (heap.len() - start - 1) * 1834980 <= usize::MAX,
        *old(fixed) as int + (heap.len() - start - 1) * 1834980 <= usize::MAX,
    ensures lengths::prefix(old(tree)@, final(tree)@, heap@, start as nat, heap.len() as nat,
            heap@[start as int], maximum as nat),
        histogram::histogram(heap@.subrange(start as int + 1, heap.len() as int),
            histogram::observed(old(tree)@, heap@[start as int], maximum as nat, max_code as nat), result.0@),
        result.1 == lengths::overflows(old(tree)@, heap@, start as nat + 1, heap.len() as nat,
            heap@[start as int], maximum as nat),
        *final(optimal) == *old(optimal) + weights::sum(heap@.subrange(start as int + 1, heap.len() as int),
            cost::dynamic(old(tree)@, heap@[start as int], maximum as nat, max_code as nat, extra@, base as nat)),
        *final(fixed) == *old(fixed) + weights::sum(heap@.subrange(start as int + 1, heap.len() as int),
            cost::fixed(old(tree)@, static_tree@, max_code as nat, extra@, base as nat)),
))]
pub(super) fn first_pass(
    tree: &mut [Value],
    heap: &[u32],
    depths: &[u8],
    start: usize,
    max_code: usize,
    maximum: u16,
    extra: &[u8],
    base: usize,
    static_tree: &[Value],
    optimal: &mut usize,
    fixed: &mut usize,
) -> ([u16; 16], i32) {
    #[cfg(verus_keep_ghost)]
    verus_exec_expr!({
        hide(archive::finished);
        hide(lengths::prefix);
        hide(histogram::histogram);
    });
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost original = tree@;
        let ghost root = heap@[start as int];
        let ghost initial_optimal = *optimal;
        let ghost initial_fixed = *fixed;
        let ghost level = histogram::observed(original, root, maximum as nat, max_code as nat);
        let ghost dynamic_cost = cost::dynamic(original, root, maximum as nat, max_code as nat, extra@, base as nat);
        let ghost fixed_cost = cost::fixed(original, static_tree@, max_code as nat, extra@, base as nat);
    }
    let mut counts = [0u16; 16];
    tree_length::initialize(tree, heap, depths, start, maximum);
    let mut overflow = 0;
    let mut position = start + 1;
    #[cfg(verus_keep_ghost)]
    proof! {
        histogram_lemmas::empty(counts@, level);
        assert(heap@.subrange(start as int + 1, position as int) =~= Seq::<u32>::empty());
    }
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant start < position <= heap.len(), heap.len() <= 575,
            max_code < 288, 1 <= maximum <= 15,
            max_code < base || max_code - base < extra.len(),
            forall|index: int| 0 <= index && index + base <= max_code ==> #[trigger] extra@[index] <= 13,
            static_tree.len() == 0 || (max_code < static_tree.len()
                && forall|node: int| 0 <= node <= max_code ==> #[trigger] static_tree@[node].b <= 15),
            archive::finished(heap@, original, depths@, start as nat, root),
            lengths::prefix(original, tree@, heap@, start as nat, position as nat, root, maximum as nat),
            histogram::histogram(heap@.subrange(start as int + 1, position as int), level, counts@),
            overflow == lengths::overflows(original, heap@, start as nat + 1, position as nat, root, maximum as nat),
            *optimal == initial_optimal + weights::sum(heap@.subrange(start as int + 1, position as int), dynamic_cost),
            *fixed == initial_fixed + weights::sum(heap@.subrange(start as int + 1, position as int), fixed_cost),
            *optimal as int <= initial_optimal + (position - start - 1) * 1834980,
            *fixed as int <= initial_fixed + (position - start - 1) * 1834980,
        decreases heap.len() - position,
    ))]
    while position < heap.len() {
        let node = heap[position] as usize;
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost before_tree = tree@;
            let ghost before_counts = counts@;
            let ghost processed = heap@.subrange(start as int + 1, position as int);
            let ghost before_optimal = *optimal;
            let ghost before_fixed = *fixed;
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            length_lemmas::parent_ready(original, tree@, heap@, depths@, start as nat,
                position as nat, root, maximum as nat);
            length_lemmas::overflow_step(original, tree@, heap@, depths@, start as nat,
                position as nat, root, maximum as nat, overflow);
        }
        let bits = tree_length::assign(tree, node, maximum, &mut overflow);
        #[cfg(verus_keep_ghost)]
        proof! {
            length_lemmas::advance(original, before_tree, tree@, heap@, depths@, start as nat,
                position as nat, root, maximum as nat);
        }
        if node <= max_code {
            #[cfg(verus_keep_ghost)]
            proof! {
                entry_lemmas::increment_ready(heap@, original, depths@, start as nat, root,
                    position as nat, maximum as nat, max_code as nat, counts@);
            }
            length_histogram::insert(&mut counts, bits);
            #[cfg(verus_keep_ghost)]
            proof! {
                histogram_lemmas::advance(processed, level, node as u32, before_counts, counts@);
            }
            let mut xbits = 0;
            if node >= base {
                #[cfg(verus_keep_ghost)]
                proof! {
                    assert(node - base < extra.len() && extra@[node as int - base as int] <= 13);
                }
                xbits = extra[node - base] as usize;
            }
            let frequency = tree[node].a as usize;
            #[cfg(verus_keep_ghost)]
            proof! {
                assert(tree@[node as int].a == original[node as int].a) by {
                    reveal(lengths::prefix);
                }
                assert(frequency * bits as int <= 1834980
                    && frequency * (bits as int + xbits) <= 1834980) by (nonlinear_arith)
                    requires frequency <= 65535, bits <= 15, xbits <= 13;
            }
            *optimal += frequency * (bits as usize + xbits);
            #[cfg(verus_keep_ghost)]
            proof! {
                assert(*optimal == before_optimal + dynamic_cost(node as u32));
            }
            if !static_tree.is_empty() {
                #[cfg(verus_keep_ghost)]
                proof! {
                    assert(frequency * (static_tree@[node as int].b as int + xbits) <= 1834980)
                        by (nonlinear_arith)
                        requires frequency <= 65535, static_tree@[node as int].b <= 15, xbits <= 13;
                }
                *fixed += frequency * (static_tree[node].b as usize + xbits);
                #[cfg(verus_keep_ghost)]
                proof! {
                    assert(*fixed == before_fixed + fixed_cost(node as u32));
                }
            }
        } else {
            #[cfg(verus_keep_ghost)]
            proof! {
                histogram_lemmas::skip(processed, level, node as u32, counts@);
            }
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(heap@.subrange(start as int + 1, position as int + 1) =~= processed.push(node as u32));
            assert(processed.push(node as u32).drop_last() =~= processed);
        }
        position += 1;
    }
    (counts, overflow)
}
