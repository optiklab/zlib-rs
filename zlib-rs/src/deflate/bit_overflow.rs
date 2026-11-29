#[cfg(verus_keep_ghost)]
use crate::{bit_flush_proofs, bit_proofs, bit_specs, reader_state_proofs};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires count < 64,
        bit_specs::cached_suffix(*old(word), count, Seq::<bool>::empty()),
    ensures *final(word) == *old(word) | (value << count),
        bit_specs::buffered_bits(*final(word), 64)
            == bit_specs::buffered_bits(*old(word), count)
                + bit_specs::buffered_bits(value, (64 - count) as u8),
))]
pub(super) fn merge(word: &mut u64, count: u8, value: u64) {
    #[cfg(verus_keep_ghost)]
    proof! {
        let added = (64 - count) as u8;
        let pending = bit_specs::buffered_bits(value, 64);
        assert(pending.take(64) == pending);
        bit_proofs::full_read_agrees(value, pending, added);
        reader_state_proofs::clean_cache_retarget(*word, count, pending);
        assert(bit_specs::buffered_bits(value, added) =~= pending.take(added as int));
        bit_proofs::cached_append(*word, count, value, added, pending);
    }
    *word |= value << count;
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires *old(count) <= 64, 64 <= total as int <= *old(count) as int + 64,
        bit_specs::cached_suffix(value, (total - *old(count)) as u8, Seq::<bool>::empty()),
    ensures *final(count) == total - 64, *final(count) <= 64,
        *final(word) == if *old(count) == 64 { value }
            else if *old(count) == 0 { 0 }
            else { value >> (64 - *old(count)) },
        bit_specs::buffered_bits(*final(word), *final(count))
            == bit_specs::buffered_bits(value, (total - *old(count)) as u8)
                .skip(64 - *old(count) as int),
        bit_specs::cached_suffix(*final(word), *final(count), Seq::<bool>::empty()),
))]
pub(super) fn finish(word: &mut u64, count: &mut u8, value: u64, total: u8) {
    #[cfg(verus_keep_ghost)]
    proof! {
        if *count == 0 {
            bit_flush_proofs::zero_clean();
            assert(bit_specs::buffered_bits(value, 64).skip(64) =~= Seq::<bool>::empty());
        } else {
            let width = (total - *count) as u8;
            let removed = (64 - *count) as u8;
            bit_proofs::shifted_buffer(value, width, removed);
            bit_proofs::cached_consume(value, width, removed, Seq::<bool>::empty());
            if *count == 64 {
                assert(value >> 0u8 == value) by (bit_vector);
            }
        }
    }
    *word = if *count == 64 {
        value
    } else if *count == 0 {
        0
    } else {
        value >> (64 - *count)
    };
    *count = total - 64;
}

#[inline]
#[track_caller]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires *old(count) <= 64,
        64 <= prepared.1 as int <= *old(count) as int + 64,
        bit_specs::cached_suffix(
            value, (prepared.1 - *old(count)) as u8, Seq::<bool>::empty()),
        prepared.0@ == crate::crc_word_specs::little_endian(*old(word), 8),
        bit_specs::input_bits(prepared.0@)
            == (bit_specs::buffered_bits(*old(word), *old(count))
                + bit_specs::buffered_bits(value, (prepared.1 - *old(count)) as u8)).take(64),
        crate::pending_specs::valid(out, *old(pending), old(storage).len()),
        out as int + *old(pending) as int + 8 <= old(storage).len(),
    ensures final(storage).len() == old(storage).len(),
        *final(pending) as int == *old(pending) as int + 8,
        crate::pending_specs::valid(out, *final(pending), final(storage).len()),
        *final(count) == prepared.1 - 64, *final(count) <= 64,
        *final(word) == if *old(count) == 64 { value }
            else if *old(count) == 0 { 0 }
            else { value >> (64 - *old(count)) },
        bit_specs::cached_suffix(*final(word), *final(count), Seq::<bool>::empty()),
        crate::pending_specs::initialized_contents(
            final(storage)@, out as int + *old(pending) as int, prepared.0@),
        bit_specs::input_bits(prepared.0@)
            + bit_specs::buffered_bits(*final(word), *final(count))
                == bit_specs::buffered_bits(*old(word), *old(count))
                    + bit_specs::buffered_bits(value, (prepared.1 - *old(count)) as u8),
        forall|index: int| 0 <= index < old(storage).len()
            && (index < out as int + *old(pending) as int
                || out as int + *old(pending) as int + 8 <= index) ==>
            #[trigger] final(storage)@[index].mem_contents()
                == old(storage)@[index].mem_contents(),
        forall|prefix: Seq<u8>| prefix.len() == *old(pending)
            && crate::pending_specs::initialized_contents(old(storage)@, out as int, prefix) ==>
            #[trigger] crate::pending_specs::initialized_contents(
                final(storage)@, out as int, prefix + prepared.0@),
))]
pub(super) fn emit_pending(
    storage: &mut [MaybeUninit<u8>],
    out: usize,
    pending: &mut usize,
    word: &mut u64,
    count: &mut u8,
    value: u64,
    prepared: ([u8; 8], u8),
) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before = bit_specs::buffered_bits(*word, *count);
        let ghost field = bit_specs::buffered_bits(value, (prepared.1 - *count) as u8);
    }
    let (bytes, total) = prepared;
    super::pending_storage::extend(storage, out, pending, &bytes);
    finish(word, count, value, total);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert((before + field).skip(64) =~= field.skip(64 - before.len() as int));
        assert((before + field).take(64) + (before + field).skip(64) =~= before + field);
    }
}
use core::mem::MaybeUninit;
