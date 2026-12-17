#[cfg(verus_keep_ghost)]
use crate::{encoder_tree_proofs, encoder_tree_specs, huffman_proofs, huffman_specs};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg(not(verus_keep_ghost))]
use crate::trace;

use super::{code_bits, code_starts, Value};

#[cfg_attr(verus_keep_ghost, verifier::loop_isolation(false))]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires max_code < tree.len(), max_code < 288,
        forall|index: int| 0 <= index <= max_code ==> #[trigger] old(tree)@[index].b <= 15,
        huffman_specs::valid_histogram(
            encoder_tree_specs::lengths(old(tree)@, max_code as nat + 1), counts@),
        huffman_specs::valid_prefix(counts@, 15),
        huffman_specs::slots(counts@, 15) == 0,
    ensures encoder_tree_specs::assigned(
        old(tree)@, final(tree)@, max_code as nat + 1, max_code as nat + 1),
))]
pub(super) fn generate(tree: &mut [Value], max_code: usize, counts: &[u16]) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before = tree@;
        let ghost lengths = encoder_tree_specs::lengths(before, max_code as nat + 1);
    }
    let mut next_code = code_starts::generate(counts);
    #[cfg(not(verus_keep_ghost))]
    trace!("\ngen_codes: max_code {max_code} ");
    let mut symbol = 0;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant symbol <= max_code + 1,
            encoder_tree_specs::assigned(before, tree@, max_code as nat + 1, symbol as nat),
            forall|level: int| #![trigger next_code@[level]] 1 <= level <= 15 ==>
                next_code@[level] as nat == huffman_specs::first_code(counts@, level as nat)
                    + huffman_specs::occurrences(lengths.take(symbol as int), level as u16),
        decreases max_code + 1 - symbol,
    ))]
    while symbol <= max_code {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost previous_codes = next_code@;
            let ghost previous_tree = tree@;
        }
        let length = tree[symbol].b;
        if length != 0 {
            assert!((1..=15).contains(&length), "code length must be 1-15");
            #[cfg(verus_keep_ghost)]
            proof! {
                huffman_proofs::first_code_from_histogram(lengths, counts@, length as nat);
                huffman_proofs::canonical_code_bound(lengths, counts@, symbol as int);
                huffman_proofs::u32_shift_capacity(length as u32);
                assert((1u32 << length) <= 32768) by (bit_vector)
                    requires 1 <= length <= 15;
                assert(next_code@[length as int]
                    == huffman_specs::canonical_code(lengths, symbol as int));
            }
            tree[symbol].a = code_bits::reverse_code(next_code[length as usize], length);
            next_code[length as usize] += 1;
            #[cfg(not(verus_keep_ghost))]
            if tree != super::trees_tbl::STATIC_LTREE.as_slice() {
                trace!(
                    "\nn {:>3} {} l {:>2} c {:>4x} ({:x}) ",
                    symbol,
                    if super::isgraph(symbol as u8) {
                        char::from_u32(symbol as u32).unwrap()
                    } else {
                        ' '
                    },
                    length,
                    tree[symbol].code(),
                    next_code[length as usize] - 1
                );
            }
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(tree@[symbol as int].b == before[symbol as int].b);
            assert forall|level: int| #![trigger next_code@[level]] 1 <= level <= 15 implies
                next_code@[level] as nat == huffman_specs::first_code(counts@, level as nat)
                    + huffman_specs::occurrences(lengths.take(symbol as int + 1), level as u16) by {
                huffman_proofs::histogram_prefix_step(lengths, symbol as int, level as u16);
                assert(next_code@[level] as int == previous_codes[level] as int
                    + if length == level { 1int } else { 0int });
            }
            assert(encoder_tree_specs::entry(
                before, max_code as nat + 1, symbol as int, tree@[symbol as int])) by {
                reveal(encoder_tree_specs::entry);
            }
            encoder_tree_proofs::assignment_step(
                before, previous_tree, tree@, max_code as nat + 1, symbol as int);
        }
        symbol += 1;
    }
}
