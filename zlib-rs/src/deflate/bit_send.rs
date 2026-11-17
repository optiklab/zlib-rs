#[cfg(verus_keep_ghost)]
use crate::{bit_specs, crc_word_specs};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::{bit_append, bit_flush, bit_overflow};

#[inline(always)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires *old(count) <= 64, len <= 64,
        bit_specs::cached_suffix(*old(word), *old(count), Seq::<bool>::empty()),
        bit_specs::cached_suffix(value, len, Seq::<bool>::empty()),
    ensures *final(count) <= 64,
        *final(word) == if *old(count) == 64 { *old(word) }
            else { *old(word) | (value << *old(count)) },
        match result {
            None => (*old(count) as int + len as int) < 64
                && *final(count) as int == *old(count) as int + len as int
                && bit_specs::buffered_bits(*final(word), *final(count))
                    == bit_specs::buffered_bits(*old(word), *old(count))
                        + bit_specs::buffered_bits(value, len)
                && bit_specs::cached_suffix(*final(word), *final(count), Seq::<bool>::empty()),
            Some((bytes, total_bits)) => 64 <= total_bits <= 128
                && total_bits as int == *old(count) as int + len as int
                && *final(count) == *old(count)
                && bytes@ == crc_word_specs::little_endian(*final(word), 8)
                && bit_specs::input_bits(bytes@)
                    == (bit_specs::buffered_bits(*old(word), *old(count))
                        + bit_specs::buffered_bits(value, len)).take(64),
        },
))]
pub(super) fn prepare(
    word: &mut u64,
    count: &mut u8,
    value: u64,
    len: u8,
) -> Option<([u8; 8], u8)> {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before = bit_specs::buffered_bits(*word, *count);
        let ghost field = bit_specs::buffered_bits(value, len);
    }
    let total = *count + len;
    if total < 64 {
        bit_append::append(word, count, value, total);
        None
    } else {
        if *count < 64 {
            bit_overflow::merge(word, *count, value);
            #[cfg(verus_keep_ghost)]
            proof! {
                let taken = (64 - *count) as u8;
                assert(field.take(taken as int) =~= bit_specs::buffered_bits(value, taken));
                assert((before + field).take(64) =~= before + field.take(taken as int));
            }
        } else {
            #[cfg(verus_keep_ghost)]
            proof! { assert((before + field).take(64) =~= before); }
        }
        let bytes = bit_flush::word_bytes(*word);
        Some((bytes, total))
    }
}
