#[cfg(not(verus_keep_ghost))]
use super::bitreader::buffer;
#[cfg(verus_keep_ghost)]
use crate::{bit_specs as bits, buffer};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires *old(count) <= 64,
        bits::cached_suffix(*old(word), *old(count), bits::input_bits(input@)),
    ensures result.0 <= input.len(), result.0 <= 1,
        result.0 as int == if input.len() < bits::needed_bytes(*old(count), 3) {
            input.len() as int
        } else { bits::needed_bytes(*old(count), 3) as int },
        *final(count) == *old(count) as int + 8 * result.0 as int,
        *final(count) <= 64, *old(count) <= 32 ==> *final(count) <= 32,
        bits::buffered_bits(*final(word), *final(count))
            == bits::buffered_bits(*old(word), *old(count))
                + bits::input_bits(input@).take(8 * result.0 as int),
        bits::buffered_bits(*final(word), *final(count))
            + bits::input_bits(input@).skip(8 * result.0 as int)
                == bits::buffered_bits(*old(word), *old(count)) + bits::input_bits(input@),
        bits::cached_suffix(*final(word), *final(count),
            bits::input_bits(input@).skip(8 * result.0 as int)),
        bits::cached_suffix(*old(word), *old(count), Seq::empty()) ==>
            bits::cached_suffix(*final(word), *final(count), Seq::empty()),
        result.1 == crate::block_start_specs::outcome(
            bits::buffered_bits(*old(word), *old(count)) + bits::input_bits(input@)),
        match result.1 {
            None => *final(count) < 3 && result.0 == input.len(),
            Some((_, kind)) => *final(count) >= 3 && kind < 4,
        },
))]
pub(crate) fn read(word: &mut u64, count: &mut u8, input: &[u8]) -> (usize, Option<(bool, u8)>) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost source = bits::buffered_bits(*word, *count) + bits::input_bits(input@);
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(*count as int + 8 * bits::needed_bytes(*count, 3) <= 64);
    }
    let (advanced, complete) = buffer::fill_from_slice(word, count, input, 3);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(bits::buffered_bits(*word, *count)
            + bits::input_bits(input@).skip(8 * advanced as int) =~= source);
    }
    if !complete {
        return (advanced, None);
    }
    let header = buffer::peek_bits(*word, 3);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(1u64 << 3usize == 8u64) by (bit_vector);
        assert(header < 8);
        assert(header >> 1u64 < 4u64) by (bit_vector) requires header < 8;
    }
    let last = header & 1 != 0;
    let kind = (header >> 1) as u8;
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|index: nat| index < 3 implies
            #[trigger] bits::word_bit(header, index) == source[index as int] by {
            assert(bits::buffered_bits(*word, *count)[index as int] == source[index as int]);
            assert(bits::word_bit(header, index) == bits::word_bit(*word, index));
        }
        assert(kind < 4
            && last == ((header >> 0u64) & 1u64 == 1)
            && (kind % 2 == 1) == ((header >> 1u64) & 1u64 == 1)
            && (kind / 2 == 1) == ((header >> 2u64) & 1u64 == 1))
            by (bit_vector) requires header < 8,
                last == (header & 1 != 0), kind == (header >> 1) as u8;
        assert(bits::word_bit(header, 0nat) == source[0]);
        assert(bits::word_bit(header, 1nat) == source[1]);
        assert(bits::word_bit(header, 2nat) == source[2]);
        assert(source[0] == last);
        assert(source[1] == (kind % 2 == 1));
        assert(source[2] == (kind / 2 == 1));
        assert(kind as int == (if source[1] { 1int } else { 0int })
            + (if source[2] { 2int } else { 0int }));
    }
    (advanced, Some((last, kind)))
}
