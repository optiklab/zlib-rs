#![forbid(unsafe_code)]

#[cfg(not(verus_keep_ghost))]
use super::{bitreader::buffer, inftrees::lookup_root_entry};
use crate::Code;
#[cfg(verus_keep_ghost)]
use crate::{
    bit_proofs, bit_specs, buffer, huffman::lookup_root_entry, huffman_proofs, huffman_specs,
    linked_table_specs, payload_child_proofs, payload_child_specs, payload_root_proofs,
    payload_root_specs as model,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, verifier::spinoff_prover)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires model::ready(table@, root), *old(count) <= 64,
        bit_specs::cached_suffix(*old(word), *old(count), bit_specs::input_bits(input@)),
    ensures result.0 <= input.len(), result.0 <= 2, *final(count) <= 64,
        *final(count) <= *old(count) || *final(count) <= 22,
        *final(count) as int == *old(count) as int + 8 * result.0 as int,
        model::result(table@, root, *old(word), *old(count), bit_specs::input_bits(input@),
            result.0 as nat, *final(word), *final(count), result.1),
        bit_specs::buffered_bits(*final(word), *final(count))
            + bit_specs::input_bits(input@).skip(8 * result.0 as int)
                == bit_specs::buffered_bits(*old(word), *old(count)) + bit_specs::input_bits(input@),
        bit_specs::cached_suffix(*final(word), *final(count),
            bit_specs::input_bits(input@).skip(8 * result.0 as int)),
        bit_specs::cached_suffix(*old(word), *old(count), Seq::empty()) ==>
            bit_specs::cached_suffix(*final(word), *final(count), Seq::empty()),
        match result.1 {
            Some(code) => forall|alphabet: huffman_specs::Alphabet, lengths: Seq<u16>, used: nat|
                #[trigger] linked_table_specs::table(alphabet, lengths, root as nat, used, table@)
                    ==> model::selected(alphabet, lengths, root as nat, used, code, *final(word))
                        && (linked_table_specs::is_link(code) ==>
                            payload_child_specs::ready(table@, code, *final(word))),
            None => true,
        },
))]
pub(crate) fn read_root(
    word: &mut u64,
    count: &mut u8,
    input: &[u8],
    table: &[Code],
    root: usize,
) -> (usize, Option<Code>) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost original_word = *word;
        let ghost original_count = *count;
        let ghost pending = bit_specs::input_bits(input@);
    }
    let mut consumed = 0usize;
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(bit_specs::filled_word(*word, *count, *word, pending.take(0)));
        assert(pending.skip(0) =~= pending);
    }
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant model::ready(table@, root), original_count <= 64,
            original_word == *old(word), original_count == *old(count),
            consumed <= input.len(), consumed <= 2, *count <= 64,
            *count <= original_count || *count <= 22,
            *count as int == original_count as int + 8 * consumed as int,
            pending == bit_specs::input_bits(input@),
            bit_specs::filled_word(original_word, original_count, *word,
                pending.take(8 * consumed as int)),
            model::skipped(table@, root, original_word, original_count, pending, consumed as nat),
            bit_specs::buffered_bits(*word, *count) + pending.skip(8 * consumed as int)
                == bit_specs::buffered_bits(original_word, original_count) + pending,
            bit_specs::cached_suffix(*word, *count, pending.skip(8 * consumed as int)),
            bit_specs::cached_suffix(original_word, original_count, Seq::empty()) ==>
                bit_specs::cached_suffix(*word, *count, Seq::empty()),
        decreases input.len() - consumed,
    ))]
    loop {
        let here = lookup_root_entry(table, root, *word);
        #[cfg(verus_keep_ghost)]
        proof! {
            huffman_proofs::capacity_positive(root as nat);
            assert(1 <= here.bits <= 15);
        }
        if here.bits <= *count {
            #[cfg(verus_keep_ghost)]
            proof! {
                assert forall|alphabet: huffman_specs::Alphabet, lengths: Seq<u16>, used: nat|
                    #[trigger] linked_table_specs::table(alphabet, lengths, root as nat, used, table@)
                        implies model::selected(alphabet, lengths, root as nat, used, here, *word) by {
                    reveal(linked_table_specs::table);
                    if linked_table_specs::is_link(here) {
                        payload_root_proofs::selected_link(alphabet, lengths, root as nat, used, here, *word);
                    }
                }
                assert forall|alphabet: huffman_specs::Alphabet, lengths: Seq<u16>, used: nat|
                    #[trigger] linked_table_specs::table(alphabet, lengths, root as nat, used, table@)
                        && linked_table_specs::is_link(here)
                        implies payload_child_specs::ready(table@, here, *word) by {
                    assert(here.bits as usize == root);
                    payload_child_proofs::selected_link_ready(alphabet, lengths, used,
                        table@, here, *word);
                }
            }
            return (consumed, Some(here));
        }
        if consumed == input.len() {
            return (consumed, None);
        }
        let target = *count as usize + 1;
        let remaining = &input[consumed..];
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost previous_word = *word;
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(*count < 15 && consumed < 2);
            bit_proofs::header_fill_bounds(*count, target);
            bit_proofs::needed_bytes_bounds(*count, target);
            assert(bit_specs::needed_bytes(*count, target) == 1);
            bit_proofs::input_suffix(input@, consumed as int);
            assert(remaining@ =~= input@.skip(consumed as int));
            assert(model::waiting_at(table@, root, original_word, original_count,
                pending, consumed as nat, *word));
            assert forall|earlier: nat| earlier < consumed + 1 implies
                #[trigger] model::waited(table@, root, original_word,
                    original_count, pending, earlier) by {
                if earlier == consumed {
                    assert(model::waiting_at(table@, root, original_word, original_count,
                        pending, earlier, *word));
                }
            }
        }
        let (loaded, _) = buffer::fill_from_slice(word, count, remaining, target);
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(loaded == 1);
            let added = pending.skip(8 * consumed as int).take(8);
            assert(pending.take(8 * consumed as int) + added
                =~= pending.take(8 * (consumed as int + 1)));
            bit_proofs::filled_word_composes(original_word, original_count, previous_word, *word,
                pending.take(8 * consumed as int), added);
            assert(pending.skip(8 * consumed as int).skip(8)
                =~= pending.skip(8 * (consumed as int + 1)));
        }
        consumed += loaded;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_root_stops_at_first_ready_octet_and_resumes_nine_bit_codes() {
        let table = super::super::inffixed_tbl::fixed_literal_table();
        let literal = Code {
            op: 0,
            bits: 8,
            val: 65,
        };
        let long = Code {
            op: 0,
            bits: 9,
            val: 144,
        };
        let eob = Code {
            op: 96,
            bits: 7,
            val: 0,
        };
        // RFC 1951 fixed codes: reversed 0x71 for literal 65 and 0x190 for 144.
        for (mut word, mut count, input, expected) in [
            (0u64, 0u8, &[0x8e, 0xab][..], (1, 0x8e, 8, Some(literal))),
            (0, 0, &[0x13, 0, 0xee][..], (2, 0x13, 16, Some(long))),
            (0, 0, &[0x13][..], (1, 0x13, 8, None)),
            (0x13, 8, &[][..], (0, 0x13, 8, None)),
            (0x13, 8, &[0][..], (1, 0x13, 16, Some(long))),
            (0, 7, &[0xff][..], (0, 0, 7, Some(eob))),
            (0x8e, 0, &[0x8e][..], (1, 0x8e, 8, Some(literal))),
        ] {
            let (advanced, code) = read_root(&mut word, &mut count, input, table, 9);
            assert_eq!((advanced, word, count, code), expected);
        }
        let link = Code {
            op: 1,
            bits: 1,
            val: 2,
        };
        let linked = [
            Code {
                op: 0,
                bits: 1,
                val: 65,
            },
            link,
            Code {
                op: 0,
                bits: 1,
                val: 66,
            },
            Code {
                op: 0,
                bits: 1,
                val: 67,
            },
        ];
        let mut word = 1;
        let mut count = 1;
        assert_eq!(
            read_root(&mut word, &mut count, &[0xff], &linked, 1),
            (0, Some(link))
        );
        assert_eq!((word, count), (1, 1));
    }
}
