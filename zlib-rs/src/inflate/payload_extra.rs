#![forbid(unsafe_code)]

#[cfg(not(verus_keep_ghost))]
use super::bitreader::buffer;
#[cfg(verus_keep_ghost)]
use crate::{
    bit_proofs, bit_specs, buffer, huffman_specs as h, payload_extra_proofs,
    payload_extra_specs as model,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires width <= 15, *old(count) <= 64,
        bit_specs::cached_suffix(*old(word), *old(count), bit_specs::input_bits(input@)),
    ensures result.0 <= input.len(), result.0 <= 2, *final(count) <= 64,
        *final(count) <= *old(count) || *final(count) <= 22,
        model::field_result(*old(word), *old(count), bit_specs::input_bits(input@), width,
            result.0 as nat, *final(word), *final(count), result.1),
        bit_specs::cached_suffix(*final(word), *final(count), bit_specs::input_bits(input@).skip(8 * result.0 as int)),
        bit_specs::cached_suffix(*old(word), *old(count), Seq::empty()) ==>
            bit_specs::cached_suffix(*final(word), *final(count), Seq::empty()),
        match result.1 { Some(value) => value < 32768, None => result.0 == input.len() },
))]
pub(crate) fn read_extra(
    word: &mut u64,
    count: &mut u8,
    input: &[u8],
    width: usize,
) -> (usize, Option<u16>) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before = *word;
        let ghost before_count = *count;
        let ghost pending = bit_specs::input_bits(input@);
        let ghost source = bit_specs::buffered_bits(before, before_count) + pending;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        bit_proofs::header_fill_bounds(*count, width);
        bit_proofs::needed_bytes_bounds(*count, width);
        assert(bit_specs::needed_bytes(*count, width) <= 2);
    }
    let (advanced, complete) = buffer::fill_from_slice(word, count, input, width);
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost loaded = *word;
        let ghost loaded_count = *count;
        let ghost rest = pending.skip(8 * advanced as int);
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(bit_specs::buffered_bits(loaded, loaded_count) + rest =~= source);
        assert(complete == (width <= source.len()));
    }
    if !complete {
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(source.skip(0) =~= source);
            assert(loaded >> 0u8 == loaded) by (bit_vector);
            assert(model::field_result(before, before_count, pending, width,
                advanced as nat, *word, *count, None));
        }
        return (advanced, None);
    }
    let value = buffer::peek_bits(*word, width);
    #[cfg(verus_keep_ghost)]
    proof! {
        bit_proofs::numeric_field(*word, *count, width as u8, source, rest);
        let shift = width as u64;
        assert(value < 32768) by (bit_vector) requires shift <= 15, value < (1u64 << shift);
    }
    let used = width as u8;
    buffer::consume_bits(word, count, used);
    let outcome = Some(value as u16);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(bit_specs::buffered_bits(*word, *count) + rest =~= source.skip(used as int));
        assert(model::field_result(before, before_count, pending, width,
            advanced as nat, *word, *count, outcome));
    }
    (advanced, outcome)
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires width <= 15, *old(count) <= 64, *old(length) <= 65535, *old(back) <= 15,
        bit_specs::cached_suffix(*old(word), *old(count), bit_specs::input_bits(input@)),
    ensures result.0 <= input.len(), result.0 <= 2, *final(count) <= 64,
        *final(count) <= *old(count) || *final(count) <= 22,
        model::length_result(*old(word), *old(count), bit_specs::input_bits(input@), width,
            result.0 as nat, *final(word), *final(count), *old(length), *old(back), *old(was),
            *final(length), *final(back), *final(was), result.1),
        *final(length) <= 98302, *final(back) <= 30,
        bit_specs::cached_suffix(*final(word), *final(count), bit_specs::input_bits(input@).skip(8 * result.0 as int)),
        bit_specs::cached_suffix(*old(word), *old(count), Seq::empty()) ==>
            bit_specs::cached_suffix(*final(word), *final(count), Seq::empty()),
        forall|symbol: nat| #[trigger] h::length_base(symbol) == *old(length)
            && h::length_extra(symbol) == width && 257 <= symbol <= 285 && result.1 ==>
                model::length_value(symbol,
                    bit_specs::buffered_bits(*old(word), *old(count)) + bit_specs::input_bits(input@), *final(length))
                    && 3 <= *final(length) <= 258 && *final(back) <= 20
                    && *final(count) as int == *old(count) as int + 8 * result.0 as int - h::length_extra(symbol)
                    && bit_specs::buffered_bits(*final(word), *final(count))
                        + bit_specs::input_bits(input@).skip(8 * result.0 as int)
                        == (bit_specs::buffered_bits(*old(word), *old(count)) + bit_specs::input_bits(input@))
                            .skip(h::length_extra(symbol) as int),
))]
pub(crate) fn read_length_extra(
    word: &mut u64,
    count: &mut u8,
    input: &[u8],
    width: usize,
    length: &mut usize,
    back: &mut usize,
    was: &mut usize,
) -> (usize, bool) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before = *word;
        let ghost before_count = *count;
        let ghost old_length = *length;
        let ghost old_back = *back;
        let ghost old_was = *was;
        let ghost pending = bit_specs::input_bits(input@);
    }
    let (advanced, outcome) = read_extra(word, count, input, width);
    let complete = match outcome {
        Some(value) => {
            *length += value as usize;
            *back += width;
            *was = *length;
            true
        }
        None => false,
    };
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(model::length_path(before, before_count, pending, width, advanced as nat,
            *word, *count, old_length, old_back, old_was, *length, *back, *was, complete, outcome));
        if let Some(value) = outcome {
            assert forall|symbol: nat| #[trigger] h::length_base(symbol) == old_length
                && h::length_extra(symbol) == width && 257 <= symbol <= 285 implies
                    model::length_value(symbol, bit_specs::buffered_bits(before, before_count) + pending, *length)
                        && 3 <= *length <= 258 && *back <= 20
                        && *count as int == before_count as int + 8 * advanced as int - h::length_extra(symbol)
                        && bit_specs::buffered_bits(*word, *count) + pending.skip(8 * advanced as int)
                            == (bit_specs::buffered_bits(before, before_count) + pending)
                                .skip(h::length_extra(symbol) as int) by {
                payload_extra_proofs::length_source_step(symbol, before, before_count, pending, width,
                    advanced as nat, *word, *count, value);
            }
        }
    }
    (advanced, complete)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_extra_reads_zero_and_partial_fields_without_losing_state() {
        let (mut word, mut count) = (0xa5, 0);
        assert_eq!(read_extra(&mut word, &mut count, &[0xa5], 0), (0, Some(0)));
        assert_eq!((word, count), (0xa5, 0));
        assert_eq!(read_extra(&mut word, &mut count, &[0xa5], 13), (1, None));
        assert_eq!((word, count), (0xa5, 8));
        assert_eq!(read_extra(&mut word, &mut count, &[], 13), (0, None));
        assert_eq!((word, count), (0xa5, 8));
        assert_eq!(
            read_extra(&mut word, &mut count, &[0x1f, 0xee], 13),
            (1, Some(0x1fa5))
        );
        assert_eq!((word, count), (0, 3));
    }

    #[test]
    fn payload_extra_length_updates_only_after_the_complete_field() {
        let (mut word, mut count) = (7, 3);
        let (mut length, mut back, mut was) = (227, 15, 123);
        assert_eq!(
            read_length_extra(
                &mut word,
                &mut count,
                &[],
                5,
                &mut length,
                &mut back,
                &mut was
            ),
            (0, false)
        );
        assert_eq!((word, count, length, back, was), (7, 3, 227, 15, 123));
        assert_eq!(
            read_length_extra(
                &mut word,
                &mut count,
                &[3],
                5,
                &mut length,
                &mut back,
                &mut was
            ),
            (1, true)
        );
        assert_eq!((word, count, length, back, was), (0, 6, 258, 20, 258));
    }
}
