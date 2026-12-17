#[cfg(not(verus_keep_ghost))]
use super::{bitreader::buffer, stored_length};
#[cfg(verus_keep_ghost)]
use crate::{bit_specs as bits, buffer, stored_length};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_verify)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StoredOutcome {
    NeedInput,
    InvalidLength,
    Length(usize),
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires *old(count) <= 64,
        bits::cached_suffix(*old(word), *old(count), bits::input_bits(input@)),
    ensures result.0 <= input.len(), result.0 <= 4,
        result.0 as int == if input.len() < bits::needed_bytes(
                (*old(count) - *old(count) % 8) as u8, 32) {
            input.len() as int
        } else { bits::needed_bytes((*old(count) - *old(count) % 8) as u8, 32) as int },
        *final(count) == *old(count) as int - *old(count) as int % 8 + 8 * result.0 as int,
        *final(count) <= 64, *final(count) % 8 == 0,
        *old(count) <= 32 ==> *final(count) <= 32,
        *old(count) <= 32 && !matches!(result.1, StoredOutcome::NeedInput) ==>
            *final(count) == 32
            && (bits::buffered_bits(*old(word), *old(count)) + bits::input_bits(input@))
                .skip(*old(count) as int % 8 + 32)
                    == bits::input_bits(input@).skip(8 * result.0 as int),
        bits::buffered_bits(*final(word), *final(count))
            == bits::buffered_bits(*old(word), *old(count)).skip(*old(count) as int % 8)
                + bits::input_bits(input@).take(8 * result.0 as int),
        bits::cached_suffix(*final(word), *final(count),
            bits::input_bits(input@).skip(8 * result.0 as int)),
        bits::cached_suffix(*old(word), *old(count), Seq::empty()) ==>
            bits::cached_suffix(*final(word), *final(count), Seq::empty()),
        result.1 == crate::stored_start_specs::outcome(
            bits::buffered_bits(*old(word), *old(count)) + bits::input_bits(input@),
            (*old(count) as nat % 8) as nat),
        match result.1 {
            StoredOutcome::NeedInput => *final(count) < 32 && result.0 == input.len(),
            StoredOutcome::InvalidLength => *final(count) >= 32,
            StoredOutcome::Length(length) => *final(count) >= 32 && length <= 65535,
        },
))]
pub(crate) fn read(word: &mut u64, count: &mut u8, input: &[u8]) -> (usize, StoredOutcome) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost initial_count = *count;
        let ghost initial_word = *word;
        let ghost source = bits::buffered_bits(*word, *count) + bits::input_bits(input@);
    }
    buffer::align_to_byte(word, count);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(*count as int + 8 * bits::needed_bytes(*count, 32) <= 64);
        if initial_count <= 32 {
            assert(*count as int + 8 * bits::needed_bytes(*count, 32) == 32);
        }
    }
    let (advanced, complete) = buffer::fill_from_slice(word, count, input, 32);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(source.skip(initial_count as int % 8)
            =~= bits::buffered_bits(initial_word, initial_count).skip(initial_count as int % 8)
                + bits::input_bits(input@));
        assert(bits::buffered_bits(*word, *count)
            + bits::input_bits(input@).skip(8 * advanced as int)
                =~= source.skip(initial_count as int % 8));
        if initial_count <= 32 && complete {
            assert(*count == 32);
            assert(source.skip(initial_count as int % 8).skip(32)
                =~= bits::input_bits(input@).skip(8 * advanced as int));
            assert(source.skip(initial_count as int % 8 + 32)
                =~= source.skip(initial_count as int % 8).skip(32));
        }
    }
    if !complete {
        return (advanced, StoredOutcome::NeedInput);
    }
    let hold = buffer::peek_bits(*word, 32) as u32;
    crate::trace::trace!("hold {hold:#x}\n");
    #[cfg(verus_keep_ghost)]
    proof! {
        crate::bit_proofs::numeric_field(*word, *count, 32,
            source.skip(initial_count as int % 8), bits::input_bits(input@).skip(8 * advanced as int));
    }
    let result = match stored_length::decode(hold) {
        Some(length) => StoredOutcome::Length(length),
        None => StoredOutcome::InvalidLength,
    };
    (advanced, result)
}
