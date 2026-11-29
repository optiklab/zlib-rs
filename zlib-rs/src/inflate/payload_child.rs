#![forbid(unsafe_code)]

#[cfg(not(verus_keep_ghost))]
use super::{bitreader::buffer, inftrees::lookup_subtable_index};
use crate::Code;
#[cfg(verus_keep_ghost)]
use crate::{
    bit_proofs, bit_specs, buffer, huffman::lookup_subtable_index, huffman_specs,
    linked_table_specs, payload_child_proofs, payload_child_specs as model,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires model::ready(table@, link, *old(word)), link.bits <= *old(count) <= 64,
        bit_specs::cached_suffix(*old(word), *old(count), bit_specs::input_bits(input@)),
    ensures result.0 <= input.len(), result.0 <= 2, *final(count) <= 64,
        *final(count) <= *old(count) || *final(count) <= 22,
        *final(count) as int == *old(count) as int + 8 * result.0 as int,
        model::result(table@, link, *old(word), *old(count), bit_specs::input_bits(input@),
            result.0 as nat, *final(word), *final(count), result.1),
        bit_specs::buffered_bits(*final(word), *final(count))
            + bit_specs::input_bits(input@).skip(8 * result.0 as int)
                == bit_specs::buffered_bits(*old(word), *old(count)) + bit_specs::input_bits(input@),
        bit_specs::cached_suffix(*final(word), *final(count),
            bit_specs::input_bits(input@).skip(8 * result.0 as int)),
        bit_specs::cached_suffix(*old(word), *old(count), Seq::empty()) ==>
            bit_specs::cached_suffix(*final(word), *final(count), Seq::empty()),
        match result.1 {
            Some(code) =>
                1 <= code.bits && link.bits as int + code.bits <= *final(count)
                && forall|alphabet: huffman_specs::Alphabet, lengths: Seq<u16>, used: nat|
                    #[trigger] linked_table_specs::table(alphabet, lengths, link.bits as nat, used, table@)
                        && link == table@[model::root_key(*old(word), link.bits as nat)] ==>
                            linked_table_specs::leaf(alphabet, lengths, code, *final(word) as u32, link.bits as nat),
            None => true,
        },
))]
pub(crate) fn read_child(
    word: &mut u64,
    count: &mut u8,
    input: &[u8],
    table: &[Code],
    link: Code,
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
        invariant model::ready(table@, link, original_word),
            link.bits <= original_count <= 64,
            original_word == *old(word), original_count == *old(count),
            consumed <= input.len(), consumed <= 2, *count <= 64,
            *count <= original_count || *count <= 22,
            *count as int == original_count as int + 8 * consumed as int,
            pending == bit_specs::input_bits(input@),
            bit_specs::filled_word(original_word, original_count, *word,
                pending.take(8 * consumed as int)),
            model::root_key(*word, link.bits as nat) == model::root_key(original_word, link.bits as nat),
            model::skipped(table@, link, original_word, original_count, pending, consumed as nat),
            bit_specs::buffered_bits(*word, *count) + pending.skip(8 * consumed as int)
                == bit_specs::buffered_bits(original_word, original_count) + pending,
            bit_specs::cached_suffix(*word, *count, pending.skip(8 * consumed as int)),
            bit_specs::cached_suffix(original_word, original_count, Seq::empty()) ==>
                bit_specs::cached_suffix(*word, *count, Seq::empty()),
        decreases input.len() - consumed,
    ))]
    loop {
        let index = lookup_subtable_index(*word, link);
        let here = table[index];
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(here == model::entry(table@, link, *word));
            assert(1 <= here.bits && link.bits as int + here.bits <= 15);
        }
        if link.bits + here.bits <= *count {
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
            assert(model::waiting_at(table@, link, original_word, original_count,
                pending, consumed as nat, *word));
            assert forall|earlier: nat| earlier < consumed + 1 implies
                #[trigger] model::waited(table@, link, original_word, original_count, pending, earlier) by {
                if earlier == consumed {
                    assert(model::waiting_at(table@, link, original_word, original_count,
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
            payload_child_proofs::filled_keeps_root(original_word, *word, original_count,
                link.bits, pending.take(8 * (consumed as int + 1)));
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
    fn payload_child_preserves_root_and_defers_consumption_on_exhaustion() {
        let link = Code {
            op: 1,
            bits: 1,
            val: 2,
        };
        let a = Code {
            op: 0,
            bits: 1,
            val: 65,
        };
        let b = Code {
            op: 0,
            bits: 1,
            val: 66,
        };
        let c = Code {
            op: 0,
            bits: 1,
            val: 67,
        };
        let table = [a, link, b, c];
        for (mut word, mut count, input, expected) in [
            (1u64, 1u8, &[][..], (0, 1, 1, None)),
            (1, 1, &[0, 0xff][..], (1, 1, 9, Some(b))),
            (1, 1, &[1, 0xff][..], (1, 3, 9, Some(c))),
            (3, 1, &[1][..], (1, 3, 9, Some(c))),
            (3, 2, &[0xff][..], (0, 3, 2, Some(c))),
        ] {
            let (advanced, code) = read_child(&mut word, &mut count, input, &table, link);
            assert_eq!((advanced, word, count, code), expected);
        }
        let wide_link = Code { op: 14, ..link };
        let long = Code { bits: 14, ..b };
        let mut wide_table = vec![long; (1 << 14) + 2];
        wide_table[0] = a;
        wide_table[1] = wide_link;
        let mut word = 1;
        let mut count = 1;
        assert_eq!(
            read_child(&mut word, &mut count, &[0], &wide_table, wide_link),
            (1, None)
        );
        assert_eq!((word, count), (1, 9));
        assert_eq!(
            read_child(&mut word, &mut count, &[0, 0xff], &wide_table, wide_link),
            (1, Some(long))
        );
        assert_eq!((word, count), (1, 17));
        word = 1;
        count = 1;
        assert_eq!(
            read_child(&mut word, &mut count, &[0, 0, 0xff], &wide_table, wide_link),
            (2, Some(long))
        );
        assert_eq!((word, count), (1, 17));
    }
}
