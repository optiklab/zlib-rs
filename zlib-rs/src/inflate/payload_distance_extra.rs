#![forbid(unsafe_code)]

#[cfg(not(verus_keep_ghost))]
use super::{header_state::Mode, payload_extra};
#[cfg(verus_keep_ghost)]
use crate::{
    bit_specs, header_state::Mode, huffman_specs as h, payload_distance_extra_proofs,
    payload_distance_extra_specs as model, payload_extra,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[allow(clippy::too_many_arguments)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires width <= 15, *old(count) <= 64, *old(offset) <= 65535, *old(back) <= 45,
        bit_specs::cached_suffix(*old(word), *old(count), bit_specs::input_bits(input@)),
    ensures result.0 <= input.len(), result.0 <= 2, *final(count) <= 64,
        *final(count) <= *old(count) || *final(count) <= 22,
        *final(offset) <= 98302, *final(back) <= 60,
        model::result(*old(word), *old(count), bit_specs::input_bits(input@), width,
            result.0 as nat, *final(word), *final(count), *old(offset), *old(back),
            *final(offset), *final(back), maximum, strict, result.1),
        bit_specs::cached_suffix(*final(word), *final(count), bit_specs::input_bits(input@).skip(8 * result.0 as int)),
        bit_specs::cached_suffix(*old(word), *old(count), Seq::empty()) ==>
            bit_specs::cached_suffix(*final(word), *final(count), Seq::empty()),
        match result.1 {
            Some(mode) => mode == if strict && *final(offset) > maximum { Mode::Bad } else { Mode::Match },
            None => result.0 == input.len() && *final(offset) == *old(offset) && *final(back) == *old(back),
        },
        forall|symbol: nat| #[trigger] h::distance_base(symbol) == *old(offset)
            && h::distance_extra(symbol) == width && symbol <= 29 && result.1.is_some() ==>
                model::distance_value(symbol,
                    bit_specs::buffered_bits(*old(word), *old(count)) + bit_specs::input_bits(input@), *final(offset))
                    && 1 <= *final(offset) <= 32768
                    && *final(back) as int == *old(back) as int + h::distance_extra(symbol)
                    && *final(count) as int == *old(count) as int + 8 * result.0 as int - h::distance_extra(symbol)
                    && bit_specs::buffered_bits(*final(word), *final(count))
                        + bit_specs::input_bits(input@).skip(8 * result.0 as int)
                        == (bit_specs::buffered_bits(*old(word), *old(count)) + bit_specs::input_bits(input@))
                            .skip(h::distance_extra(symbol) as int),
))]
pub(crate) fn read_distance_extra(
    word: &mut u64,
    count: &mut u8,
    input: &[u8],
    width: usize,
    offset: &mut usize,
    back: &mut usize,
    maximum: usize,
    strict: bool,
) -> (usize, Option<Mode>) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before = *word;
        let ghost before_count = *count;
        let ghost pending = bit_specs::input_bits(input@);
        let ghost old_offset = *offset;
        let ghost old_back = *back;
    }
    let (advanced, outcome) = payload_extra::read_extra(word, count, input, width);
    // Keep exact outcome variants visible to the field and source contracts.
    #[allow(clippy::manual_map)]
    let mode = match outcome {
        Some(value) => {
            *offset += value as usize;
            *back += width;
            if strict && *offset > maximum {
                Some(Mode::Bad)
            } else {
                Some(Mode::Match)
            }
        }
        None => None,
    };
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(model::path(before, before_count, pending, width, advanced as nat, *word, *count,
            old_offset, old_back, *offset, *back, maximum, strict, mode, outcome));
        if let Some(value) = outcome {
            assert forall|symbol: nat| #[trigger] h::distance_base(symbol) == old_offset
                && h::distance_extra(symbol) == width && symbol <= 29 implies
                    model::distance_value(symbol, bit_specs::buffered_bits(before, before_count) + pending, *offset)
                        && 1 <= *offset <= 32768
                        && *back as int == old_back as int + h::distance_extra(symbol)
                        && *count as int == before_count as int + 8 * advanced as int - h::distance_extra(symbol)
                        && bit_specs::buffered_bits(*word, *count) + pending.skip(8 * advanced as int)
                            == (bit_specs::buffered_bits(before, before_count) + pending)
                                .skip(h::distance_extra(symbol) as int) by {
                payload_distance_extra_proofs::distance_source_step(symbol, before, before_count, pending,
                    width, advanced as nat, *word, *count, value);
            }
        }
    }
    (advanced, mode)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_distance_extra_preserves_suspension_and_checks_the_completed_distance() {
        for (maximum, strict, bad) in [
            (32767, true, true),
            (32768, true, false),
            (0, false, false),
            (0, true, true),
        ] {
            let (mut word, mut count) = (31, 5);
            let (mut offset, mut back) = (24577, 35);
            let (advanced, mode) = read_distance_extra(
                &mut word,
                &mut count,
                &[],
                13,
                &mut offset,
                &mut back,
                maximum,
                strict,
            );
            assert!(mode.is_none());
            assert_eq!((advanced, word, count, offset, back), (0, 31, 5, 24577, 35));
            let (advanced, mode) = read_distance_extra(
                &mut word,
                &mut count,
                &[0xff, 0xee],
                13,
                &mut offset,
                &mut back,
                maximum,
                strict,
            );
            assert_eq!(matches!(mode, Some(Mode::Bad)), bad);
            assert_eq!(matches!(mode, Some(Mode::Match)), !bad);
            assert_eq!((advanced, word, count, offset, back), (1, 0, 0, 32768, 48));
        }
        let (mut word, mut count) = (0xa5, 0);
        let (mut offset, mut back) = (1, 12);
        let (advanced, mode) = read_distance_extra(
            &mut word,
            &mut count,
            &[0xa5],
            0,
            &mut offset,
            &mut back,
            32768,
            true,
        );
        assert!(matches!(mode, Some(Mode::Match)));
        assert_eq!((advanced, word, count, offset, back), (0, 0xa5, 0, 1, 12));
    }
}
