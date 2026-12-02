#![forbid(unsafe_code)]

#[cfg(not(verus_keep_ghost))]
use super::{payload_child, payload_root};
use crate::Code;
#[cfg(verus_keep_ghost)]
use crate::{
    bit_proofs, bit_specs, huffman_proofs, huffman_specs, linked_table_specs, payload_child,
    payload_root, payload_symbol_proofs, payload_symbol_specs as model,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires model::ready(table@, width, literals), *old(count) <= 64,
        bit_specs::cached_suffix(*old(word), *old(count), bit_specs::input_bits(input@)),
    ensures result.0 <= input.len(), result.0 <= 2, *final(count) <= 64,
        *final(count) <= *old(count) || *final(count) <= 22,
        *final(count) as int == *old(count) as int + 8 * result.0 as int,
        model::result(table@, width, literals, *old(word), *old(count),
            bit_specs::input_bits(input@), result.0 as nat, *final(word), *final(count), result.1),
        bit_specs::buffered_bits(*final(word), *final(count))
            + bit_specs::input_bits(input@).skip(8 * result.0 as int)
                == bit_specs::buffered_bits(*old(word), *old(count)) + bit_specs::input_bits(input@),
        bit_specs::cached_suffix(*final(word), *final(count),
            bit_specs::input_bits(input@).skip(8 * result.0 as int)),
        bit_specs::cached_suffix(*old(word), *old(count), Seq::empty()) ==>
            bit_specs::cached_suffix(*final(word), *final(count), Seq::empty()),
        match result.1 {
            Some((code, dropped)) => 1 <= code.bits && dropped as int + code.bits <= 15
                && dropped as int + code.bits <= *final(count)
                && forall|alphabet: huffman_specs::Alphabet, lengths: Seq<u16>, used: nat|
                    #[trigger] linked_table_specs::table(alphabet, lengths, width as nat, used, table@)
                        ==> linked_table_specs::leaf(alphabet, lengths, code, *final(word) as u32, dropped as nat),
            None => result.0 == input.len() && *final(count) < 15,
        },
        *old(count) as int + 8 * input.len() >= 15 ==> result.1.is_some(),
))]
pub(crate) fn read_symbol(
    word: &mut u64,
    count: &mut u8,
    input: &[u8],
    table: &[Code],
    width: usize,
    literals: bool,
) -> (usize, Option<(Code, u8)>) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before = *word;
        let ghost before_count = *count;
        let ghost pending = bit_specs::input_bits(input@);
    }
    let (root_advanced, first) = payload_root::read_root(word, count, input, table, width);
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost middle = *word;
        let ghost middle_count = *count;
    }
    let Some(link) = first else {
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(model::path(table@, width, literals, before, before_count, pending,
                root_advanced as nat, middle, middle_count, first,
                root_advanced as nat, *word, *count, None));
            assert(model::result(table@, width, literals, before, before_count, pending,
                root_advanced as nat, *word, *count, None));
            payload_symbol_proofs::incomplete_bits(table@, width, literals, before, before_count,
                pending, root_advanced as nat, *word, *count);
        }
        return (root_advanced, None);
    };
    #[cfg(verus_keep_ghost)]
    proof! {
        huffman_proofs::capacity_positive(width as nat);
        vstd::arithmetic::div_mod::lemma_mod_bound(*word as u32 as int,
            huffman_specs::capacity(width as nat));
        assert(1 <= link.bits <= 15);
    }
    if link.op & 0xf0 == 0 && (!literals || link.op != 0) {
        let remaining = &input[root_advanced..];
        #[cfg(verus_keep_ghost)]
        proof! {
            bit_proofs::input_suffix(input@, root_advanced as int);
            assert(remaining@ =~= input@.skip(root_advanced as int));
            assert(crate::payload_child_specs::ready(table@, link, *word));
        }
        let (child_advanced, child) =
            payload_child::read_child(word, count, remaining, table, link);
        #[cfg(verus_keep_ghost)]
        proof! {
            if child_advanced > 0 {
                payload_symbol_proofs::child_advance_bound(table@, link, middle, middle_count,
                    bit_specs::input_bits(remaining@), child_advanced as nat, *word, *count, child);
            }
            assert(root_advanced + child_advanced <= 2);
            let added = pending.skip(8 * root_advanced as int).take(8 * child_advanced as int);
            assert(pending.take(8 * root_advanced as int) + added
                =~= pending.take(8 * (root_advanced as int + child_advanced as int)));
            bit_proofs::filled_word_composes(before, before_count, middle, *word,
                pending.take(8 * root_advanced as int), added);
            assert(pending.skip(8 * root_advanced as int).skip(8 * child_advanced as int)
                =~= pending.skip(8 * (root_advanced as int + child_advanced as int)));
        }
        let advanced = root_advanced + child_advanced;
        // Keep exact variant results visible to Verus without a closure contract.
        #[allow(clippy::manual_map)]
        let outcome = match child {
            Some(code) => Some((code, link.bits)),
            None => None,
        };
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(model::path(table@, width, literals, before, before_count, pending,
                root_advanced as nat, middle, middle_count, first,
                advanced as nat, *word, *count, outcome));
            if outcome.is_none() {
                assert(model::result(table@, width, literals, before, before_count, pending,
                    advanced as nat, *word, *count, None));
                payload_symbol_proofs::incomplete_bits(table@, width, literals, before, before_count,
                    pending, advanced as nat, *word, *count);
            }
            assert forall|alphabet: huffman_specs::Alphabet, lengths: Seq<u16>, used: nat|
                #[trigger] linked_table_specs::table(alphabet, lengths, width as nat, used, table@)
                    implies match child {
                        Some(code) => linked_table_specs::leaf(alphabet, lengths,
                            code, *word as u32, link.bits as nat),
                        None => true,
                    } by {
                assert(link.bits as usize == width);
            }
        }

        (advanced, outcome)
    } else {
        #[cfg(verus_keep_ghost)]
        proof! {
            let op = link.op;
            assert(op == 0 || op >= 16) by (bit_vector)
                requires !(op & 0xf0 == 0 && (!literals || op != 0));
            assert(model::path(table@, width, literals, before, before_count, pending,
                root_advanced as nat, middle, middle_count, first,
                root_advanced as nat, *word, *count, Some((link, 0u8))));
        }
        (root_advanced, Some((link, 0)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_symbol_composes_direct_and_linked_reads_without_dropping_bits() {
        let link = Code {
            op: 1,
            bits: 1,
            val: 2,
        };
        for literals in [true, false] {
            let a = Code {
                op: if literals { 0 } else { 16 },
                bits: 1,
                val: 1,
            };
            let b = Code { val: 2, ..a };
            let c = Code { val: 3, ..a };
            let table = [a, link, b, c];
            for (mut word, mut count, input, expected) in [
                (0u64, 0u8, &[][..], (0, 0, 0, None)),
                (0, 1, &[0xff][..], (0, 0, 1, Some((a, 0)))),
                (0, 0, &[1, 0xee][..], (1, 1, 8, Some((b, 1)))),
                (1, 1, &[][..], (0, 1, 1, None)),
                (1, 1, &[1, 0xee][..], (1, 3, 9, Some((c, 1)))),
                (3, 1, &[1][..], (1, 3, 9, Some((c, 1)))),
                (3, 2, &[0xee][..], (0, 3, 2, Some((c, 1)))),
            ] {
                let (advanced, outcome) =
                    read_symbol(&mut word, &mut count, input, &table, 1, literals);
                assert_eq!((advanced, word, count, outcome), expected);
            }
        }
        let invalid = Code {
            op: 64,
            bits: 1,
            val: 0,
        };
        let mut word = 0;
        let mut count = 1;
        assert_eq!(
            read_symbol(&mut word, &mut count, &[], &[invalid; 2], 1, false),
            (0, Some((invalid, 0)))
        );
        assert_eq!((word, count), (0, 1));
    }
}
