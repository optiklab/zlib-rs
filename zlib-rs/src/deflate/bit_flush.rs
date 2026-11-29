#[cfg(verus_keep_ghost)]
use crate::{bit_flush_proofs, bit_proofs, bit_specs, crc_word_specs};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, verifier::loop_isolation(false))]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result@ == crc_word_specs::little_endian(word, 8),
        bit_specs::input_bits(result@) == bit_specs::buffered_bits(word, 64),
))]
pub(super) fn word_bytes(word: u64) -> [u8; 8] {
    let mut bytes = [0u8; 8];
    let mut index = 0;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant index <= 8,
            forall|slot: int| 0 <= slot < index ==>
                #[trigger] bytes@[slot] == crc_word_specs::little_endian(word, 8)[slot],
        decreases 8 - index,
    ))]
    while index < 8 {
        let shift = (8 * index) as u32;
        bytes[index] = (word >> shift) as u8;
        index += 1;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(bytes@ =~= crc_word_specs::little_endian(word, 8));
        bit_flush_proofs::word_bits(word);
    }
    bytes
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires count <= 64,
    ensures result.1 == count / 8, result.1 <= 8,
        result.0@ == crc_word_specs::little_endian(word, 8),
        bit_specs::input_bits(result.0@.take(result.1 as int))
            == bit_specs::buffered_bits(word, count).take(8 * (count as int / 8)),
))]
pub(super) fn flush_bytes(word: u64, count: u8) -> ([u8; 8], usize) {
    let bytes = word_bytes(word);
    #[cfg(verus_keep_ghost)]
    proof! { bit_flush_proofs::flush_prefix(word, count); }
    (bytes, (count / 8) as usize)
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires count <= 64,
        bit_specs::cached_suffix(word, count, Seq::<bool>::empty()),
    ensures result.1 as int == (count as int + 7) / 8, result.1 <= 8,
        result.0@ == crc_word_specs::little_endian(word, 8),
        bit_specs::input_bits(result.0@.take(result.1 as int))
            == bit_specs::buffered_bits(word, count)
                + Seq::<bool>::new((8 * result.1 as int - count as int) as nat, |_: int| false),
))]
// The pinned verifier has no contract for u8::div_ceil.
#[allow(clippy::manual_div_ceil)]
pub(super) fn aligned_bytes(word: u64, count: u8) -> ([u8; 8], usize) {
    let bytes = word_bytes(word);
    #[cfg(verus_keep_ghost)]
    proof! { bit_flush_proofs::alignment_padding(word, count); }
    (bytes, ((count + 7) / 8) as usize)
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires *old(count) <= 64,
        bit_specs::cached_suffix(*old(word), *old(count), Seq::<bool>::empty()),
    ensures *final(count) == *old(count) % 8, *final(count) < 8,
        *final(word) == if *old(count) == 64 { 0 }
            else { *old(word) >> (8 * (*old(count) / 8)) },
        bit_specs::buffered_bits(*final(word), *final(count))
            == bit_specs::buffered_bits(*old(word), *old(count))
                .skip((8 * (*old(count) as int / 8)) as int),
        bit_specs::cached_suffix(*final(word), *final(count), Seq::<bool>::empty()),
))]
pub(super) fn finish_flush(word: &mut u64, count: &mut u8) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost original_word = *word;
        let ghost original_count = *count;
    }
    #[cfg(verus_keep_ghost)]
    proof! { bit_proofs::alignment(*count); }
    let removed = (*count / 8) * 8;
    *count -= removed;
    if removed == 64 {
        *word = 0;
        #[cfg(verus_keep_ghost)]
        proof! {
            bit_flush_proofs::zero_clean();
            assert(bit_specs::buffered_bits(original_word, original_count).skip(64)
                =~= Seq::<bool>::empty());
        }
    } else {
        #[cfg(verus_keep_ghost)]
        proof! {
            bit_proofs::shifted_buffer(*word, original_count, removed);
            bit_proofs::cached_consume(*word, original_count, removed, Seq::<bool>::empty());
        }
        *word >>= removed;
    }
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires *old(count) <= 64,
    ensures *final(word) == 0, *final(count) == 0,
        bit_specs::cached_suffix(*final(word), *final(count), Seq::<bool>::empty()),
        1 <= *final(used) <= 8,
        *final(used) as int == if *old(count) == 0 { 8 }
            else { ((*old(count) as int - 1) % 8) + 1 },
        8 * ((*old(count) as int + 7) / 8) == *old(count) as int
            + if *old(count) == 0 { 0 } else { 8 - *final(used) as int },
))]
pub(super) fn finish_align(word: &mut u64, count: &mut u8, used: &mut u8) {
    #[cfg(verus_keep_ghost)]
    proof! {
        if *count > 0 {
            bit_proofs::alignment((*count - 1) as u8);
        }
        bit_flush_proofs::zero_clean();
    }
    *used = match *count {
        0 => 8,
        _ => ((*count - 1) & 7) + 1,
    };
    *word = 0;
    *count = 0;
}

#[inline]
#[track_caller]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires *old(count) <= 64,
        bit_specs::cached_suffix(*old(word), *old(count), Seq::<bool>::empty()),
        crate::pending_specs::valid(out, *old(pending), old(storage).len()),
        out as int + *old(pending) as int + *old(count) as int / 8 <= old(storage).len(),
    ensures final(storage).len() == old(storage).len(),
        *final(pending) as int == *old(pending) as int + *old(count) as int / 8,
        crate::pending_specs::valid(out, *final(pending), final(storage).len()),
        *final(count) == *old(count) % 8, *final(count) < 8,
        *final(word) == if *old(count) == 64 { 0 }
            else { *old(word) >> (8 * (*old(count) / 8)) },
        bit_specs::cached_suffix(*final(word), *final(count), Seq::<bool>::empty()),
        crate::pending_specs::initialized_contents(
            final(storage)@, out as int + *old(pending) as int,
            crc_word_specs::little_endian(*old(word), 8).take(*old(count) as int / 8)),
        bit_specs::input_bits(
            crc_word_specs::little_endian(*old(word), 8).take(*old(count) as int / 8))
            + bit_specs::buffered_bits(*final(word), *final(count))
                == bit_specs::buffered_bits(*old(word), *old(count)),
        forall|index: int| 0 <= index < old(storage).len()
            && (index < out as int + *old(pending) as int
                || out as int + *old(pending) as int + *old(count) as int / 8 <= index) ==>
            #[trigger] final(storage)@[index].mem_contents()
                == old(storage)@[index].mem_contents(),
        forall|prefix: Seq<u8>| prefix.len() == *old(pending)
            && crate::pending_specs::initialized_contents(old(storage)@, out as int, prefix) ==>
            #[trigger] crate::pending_specs::initialized_contents(
                final(storage)@, out as int,
                prefix + crc_word_specs::little_endian(*old(word), 8).take(*old(count) as int / 8)),
))]
pub(super) fn flush_pending(
    storage: &mut [MaybeUninit<u8>],
    out: usize,
    pending: &mut usize,
    word: &mut u64,
    count: &mut u8,
) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before_bits = bit_specs::buffered_bits(*word, *count);
    }
    let (src, keep_bytes) = flush_bytes(*word, *count);
    super::pending_storage::extend(storage, out, pending, &src[..keep_bytes]);
    finish_flush(word, count);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(before_bits.take(8 * keep_bytes as int)
            + before_bits.skip(8 * keep_bytes as int) =~= before_bits);
    }
}

#[inline]
#[track_caller]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires *old(count) <= 64,
        bit_specs::cached_suffix(*old(word), *old(count), Seq::<bool>::empty()),
        crate::pending_specs::valid(out, *old(pending), old(storage).len()),
        out as int + *old(pending) as int + (*old(count) as int + 7) / 8 <= old(storage).len(),
    ensures final(storage).len() == old(storage).len(),
        *final(pending) as int == *old(pending) as int + (*old(count) as int + 7) / 8,
        crate::pending_specs::valid(out, *final(pending), final(storage).len()),
        *final(word) == 0, *final(count) == 0,
        bit_specs::cached_suffix(*final(word), *final(count), Seq::<bool>::empty()),
        1 <= *final(used) <= 8,
        *final(used) as int == if *old(count) == 0 { 8 }
            else { ((*old(count) as int - 1) % 8) + 1 },
        8 * ((*old(count) as int + 7) / 8) == *old(count) as int
            + if *old(count) == 0 { 0 } else { 8 - *final(used) as int },
        crate::pending_specs::initialized_contents(
            final(storage)@, out as int + *old(pending) as int,
            crc_word_specs::little_endian(*old(word), 8).take((*old(count) as int + 7) / 8)),
        bit_specs::input_bits(
            crc_word_specs::little_endian(*old(word), 8).take((*old(count) as int + 7) / 8))
            == bit_specs::buffered_bits(*old(word), *old(count))
                + Seq::<bool>::new(
                    (8 * ((*old(count) as int + 7) / 8) - *old(count) as int) as nat,
                    |_: int| false),
        forall|index: int| 0 <= index < old(storage).len()
            && (index < out as int + *old(pending) as int
                || out as int + *old(pending) as int + (*old(count) as int + 7) / 8 <= index) ==>
            #[trigger] final(storage)@[index].mem_contents()
                == old(storage)@[index].mem_contents(),
        forall|prefix: Seq<u8>| prefix.len() == *old(pending)
            && crate::pending_specs::initialized_contents(old(storage)@, out as int, prefix) ==>
            #[trigger] crate::pending_specs::initialized_contents(
                final(storage)@, out as int,
                prefix + crc_word_specs::little_endian(*old(word), 8).take((*old(count) as int + 7) / 8)),
        forall|prefix: Seq<u8>| prefix.len() == *old(pending)
            && #[trigger] crate::pending_specs::initialized_contents(old(storage)@, out as int, prefix) ==>
            exists|complete: Seq<u8>| complete.len() == *final(pending)
                && #[trigger] crate::pending_specs::initialized_contents(final(storage)@, out as int, complete)
                && bit_specs::input_bits(complete) == bit_specs::octet_padded(
                    bit_specs::input_bits(prefix) + bit_specs::buffered_bits(*old(word), *old(count))),
))]
pub(super) fn align_pending(
    storage: &mut [MaybeUninit<u8>],
    out: usize,
    pending: &mut usize,
    word: &mut u64,
    count: &mut u8,
    used: &mut u8,
) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost initial_storage = storage@;
        let ghost initial_pending = *pending;
        let ghost initial_word = *word;
        let ghost initial_count = *count;
    }
    let (bytes, emitted) = aligned_bytes(*word, *count);
    super::pending_storage::extend(storage, out, pending, &bytes[..emitted]);
    finish_align(word, count, used);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|prefix: Seq<u8>| prefix.len() == initial_pending
            && #[trigger] crate::pending_specs::initialized_contents(initial_storage, out as int, prefix) implies
            exists|complete: Seq<u8>| complete.len() == *pending
                && #[trigger] crate::pending_specs::initialized_contents(storage@, out as int, complete)
                && bit_specs::input_bits(complete) == bit_specs::octet_padded(
                    bit_specs::input_bits(prefix) + bit_specs::buffered_bits(initial_word, initial_count)) by {
            bit_flush_proofs::aligned_history(prefix, initial_word, initial_count);
            let complete = prefix + bytes@.take(emitted as int);
            assert(crate::pending_specs::initialized_contents(storage@, out as int, complete));
        }
    }
}
use core::mem::MaybeUninit;
