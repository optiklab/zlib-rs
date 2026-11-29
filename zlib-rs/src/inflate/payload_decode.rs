#![forbid(unsafe_code)]

#[cfg(not(verus_keep_ghost))]
use super::{bitreader::buffer, payload_symbol};
use crate::Code;
#[cfg(verus_keep_ghost)]
use crate::{
    bit_specs, buffer, huffman_specs, linked_table_specs, payload_decode_proofs,
    payload_decode_specs as model, payload_symbol, payload_symbol_specs, root_table_specs,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires payload_symbol_specs::ready(table@, width, literals), *old(count) <= 64,
        bit_specs::cached_suffix(*old(word), *old(count), bit_specs::input_bits(input@)),
    ensures result.0 <= input.len(), result.0 <= 2, *final(count) <= 64,
        *final(count) <= *old(count) || *final(count) <= 22,
        model::result(table@, width, literals, *old(word), *old(count),
            bit_specs::input_bits(input@), result.0 as nat, *final(word), *final(count), result.1),
        forall|alphabet: huffman_specs::Alphabet, lengths: Seq<u16>, used: nat|
            #[trigger] linked_table_specs::table(alphabet, lengths, width as nat, used, table@)
                ==> model::decoded(alphabet, lengths, table@, width, literals, *old(word), *old(count),
                    bit_specs::input_bits(input@), result.0 as nat, *final(word), *final(count), result.1),
        match result.1 {
            Some((code, root)) => code != root_table_specs::invalid_hole() ==>
                forall|alphabet: huffman_specs::Alphabet, lengths: Seq<u16>, used: nat|
                    #[trigger] linked_table_specs::table(alphabet, lengths, width as nat, used, table@) ==>
                        exists|symbol: int| #[trigger] model::source_prefix(lengths, symbol,
                            bit_specs::buffered_bits(*old(word), *old(count)) + bit_specs::input_bits(input@))
                            && lengths[symbol] == root as int + code.bits as int
                            && huffman_specs::symbol_domain(alphabet, symbol as nat)
                            && huffman_specs::entry_meaning(alphabet, symbol as nat, code.op, code.val)
                            && *final(count) as int == *old(count) as int + 8 * result.0 as int - lengths[symbol] as int
                            && bit_specs::buffered_bits(*final(word), *final(count))
                                + bit_specs::input_bits(input@).skip(8 * result.0 as int)
                                == (bit_specs::buffered_bits(*old(word), *old(count))
                                    + bit_specs::input_bits(input@)).skip(lengths[symbol] as int),
            None => true,
        },
        bit_specs::cached_suffix(*final(word), *final(count),
            bit_specs::input_bits(input@).skip(8 * result.0 as int)),
        bit_specs::cached_suffix(*old(word), *old(count), Seq::empty()) ==>
            bit_specs::cached_suffix(*final(word), *final(count), Seq::empty()),
        match result.1 {
            Some((code, root)) => 1 <= code.bits && root as int + code.bits <= 15,
            None => result.0 == input.len(),
        },
))]
pub(crate) fn read_and_consume(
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
    let (advanced, outcome) =
        payload_symbol::read_symbol(word, count, input, table, width, literals);
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost read_word = *word;
        let ghost read_count = *count;
    }
    if let Some((code, root)) = outcome {
        let used = root + code.bits;
        buffer::consume_bits(word, count, used);
        #[cfg(verus_keep_ghost)]
        proof! {
            let loaded = bit_specs::buffered_bits(read_word, read_count);
            let rest = pending.skip(8 * advanced as int);
            assert((loaded + rest).skip(used as int) =~= loaded.skip(used as int) + rest);
            assert(bit_specs::buffered_bits(*word, *count) =~= loaded.skip(used as int));
        }
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        let source = bit_specs::buffered_bits(before, before_count) + pending;
        assert(source.skip(0) =~= source);
        assert(*count as int == before_count as int + 8 * advanced as int - model::consumed(outcome) as int);
        assert(bit_specs::buffered_bits(*word, *count) + pending.skip(8 * advanced as int)
            == source.skip(model::consumed(outcome) as int));
        assert(model::path(table@, width, literals, before, before_count, pending,
            advanced as nat, *word, *count, outcome, read_word, read_count));
        assert(model::result(table@, width, literals, before, before_count, pending,
            advanced as nat, *word, *count, outcome));
        assert forall|alphabet: huffman_specs::Alphabet, lengths: Seq<u16>, used: nat|
            #[trigger] linked_table_specs::table(alphabet, lengths, width as nat, used, table@)
                implies model::decoded(alphabet, lengths, table@, width, literals, before, before_count,
                    pending, advanced as nat, *word, *count, outcome) by {
            assert(model::decoded_path(alphabet, lengths, table@, width, literals, before, before_count,
                pending, advanced as nat, *word, *count, outcome, read_word, read_count));
        }
        if let Some((code, root)) = outcome {
            if code != root_table_specs::invalid_hole() {
                assert forall|alphabet: huffman_specs::Alphabet, lengths: Seq<u16>, used: nat|
                    #[trigger] linked_table_specs::table(alphabet, lengths, width as nat, used, table@) implies
                        exists|symbol: int| #[trigger] model::source_prefix(lengths, symbol,
                            bit_specs::buffered_bits(before, before_count) + pending)
                            && lengths[symbol] == root as int + code.bits as int
                            && huffman_specs::symbol_domain(alphabet, symbol as nat)
                            && huffman_specs::entry_meaning(alphabet, symbol as nat, code.op, code.val)
                            && *count as int == before_count as int + 8 * advanced as int - lengths[symbol] as int
                            && bit_specs::buffered_bits(*word, *count) + pending.skip(8 * advanced as int)
                                == (bit_specs::buffered_bits(before, before_count) + pending).skip(lengths[symbol] as int) by {
                    payload_decode_proofs::decoded_source_symbol(alphabet, lengths, table@, width, literals,
                        before, before_count, pending, advanced as nat, *word, *count, code, root);
                }
            }
        }
    }
    (advanced, outcome)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_decode_drops_the_full_code_only_after_completion() {
        let a = Code {
            op: 0,
            bits: 1,
            val: 65,
        };
        let link = Code {
            op: 1,
            bits: 1,
            val: 2,
        };
        let b = Code { val: 66, ..a };
        let c = Code { val: 67, ..a };
        let table = [a, link, b, c];
        for (mut word, mut count, input, expected) in [
            (0u64, 0u8, &[][..], (0, 0, 0, None)),
            (1, 1, &[][..], (0, 1, 1, None)),
            (3, 2, &[][..], (0, 0, 0, Some((c, 1)))),
            (1, 1, &[1, 0xee][..], (1, 0, 7, Some((c, 1)))),
            (0xa5, 0, &[0xa5, 0xee][..], (1, 0x29, 6, Some((b, 1)))),
            (0xa4, 8, &[0xee][..], (0, 0x52, 7, Some((a, 0)))),
        ] {
            let (advanced, outcome) =
                read_and_consume(&mut word, &mut count, input, &table, 1, true);
            assert_eq!((advanced, word, count, outcome), expected);
        }
    }
}
