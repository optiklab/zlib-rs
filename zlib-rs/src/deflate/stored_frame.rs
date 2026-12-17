use core::mem::MaybeUninit;

use super::{
    bit_flush, bit_send,
    block_header::{self, BlockType},
    stored_block,
};
use crate::trace::trace;

#[cfg(verus_keep_ghost)]
use crate::{bit_specs as bits, pending_specs as pending_model, stored_block_specs as body_model};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[allow(clippy::too_many_arguments)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires *old(count) <= 64,
        bits::cached_suffix(*old(word), *old(count), Seq::<bool>::empty()),
        range.start <= range.end <= window.len(), range.end - range.start <= 65535,
        pending_model::valid(out, *old(pending), old(storage).len()),
        out as int + *old(pending) as int + (*old(count) as int + 10) / 8
            + 4 + range.end - range.start <= old(storage).len(),
    ensures final(storage).len() == old(storage).len(),
        *final(word) == 0, *final(count) == 0,
        bits::cached_suffix(*final(word), *final(count), Seq::<bool>::empty()),
        *final(pending) as int == *old(pending) as int
            + (*old(count) as int + 10) / 8 + 4 + range.end - range.start,
        1 <= *final(used) <= 8,
        pending_model::valid(out, *final(pending), final(storage).len()),
        forall|index: int| 0 <= index < old(storage).len()
            && (index < out as int + *old(pending) as int
                || out as int + *final(pending) as int <= index) ==>
            #[trigger] final(storage)@[index].mem_contents()
                == old(storage)@[index].mem_contents(),
        exists|emitted: Seq<u8>, body: Seq<u8>| #[trigger] body_model::body(
                body, window@.subrange(range.start as int, range.end as int))
            && crate::stored_start_specs::outcome(bits::input_bits(body), 0)
                == crate::stored_start::StoredOutcome::Length((range.end - range.start) as usize)
            && crate::stored_length_specs::decode(
                (body[0] as u32) | (body[1] as u32) << 8
                    | (body[2] as u32) << 16 | (body[3] as u32) << 24) == Some((range.end - range.start) as usize)
            && emitted.len() == *final(pending) as int - *old(pending) as int
            && #[trigger] pending_model::initialized_contents(
                final(storage)@, out as int + *old(pending) as int, emitted)
            && bits::input_bits(emitted)
                == bits::octet_padded(bits::buffered_bits(*old(word), *old(count))
                    + crate::block_header_specs::bits(BlockType::StoredBlock, last))
                    + bits::input_bits(body)
            && (forall|prefix: Seq<u8>| prefix.len() == *old(pending)
                && pending_model::initialized_contents(old(storage)@, out as int, prefix) ==>
                #[trigger] pending_model::initialized_contents(
                    final(storage)@, out as int, prefix + emitted)),
))]
pub(super) fn emit(
    storage: &mut [MaybeUninit<u8>],
    out: usize,
    pending: &mut usize,
    word: &mut u64,
    count: &mut u8,
    used: &mut u8,
    window: &[u8],
    range: core::ops::Range<usize>,
    last: bool,
    #[cfg(feature = "ZLIB_DEBUG")] compressed: &mut usize,
    #[cfg(feature = "ZLIB_DEBUG")] sent: &mut usize,
) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost initial_storage = storage@;
        let ghost initial_pending = *pending;
        let ghost initial_count = *count;
        let ghost incoming = bits::buffered_bits(*word, *count);
        let ghost tag = crate::block_header_specs::bits(BlockType::StoredBlock, last);
    }
    let value = block_header::encode(BlockType::StoredBlock, last);
    debug_assert!(*count <= 64);
    trace!(" l {:>2} v {:>4x} ", 3, value);
    #[cfg(feature = "ZLIB_DEBUG")]
    {
        *sent += 3;
    }
    bit_send::send_pending(storage, out, pending, word, count, value, 3);
    trace!("\n--- Emit Tree: Last: {}\n", last as u8);
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost sent_storage = storage@;
        let ghost sent_pending = *pending;
        let ghost sent_count = *count;
        let ghost sent_word = *word;
        let ghost sent_bytes = choose|emitted: Seq<u8>|
            emitted.len() == *pending as int - initial_pending as int
            && #[trigger] pending_model::initialized_contents(
                storage@, out as int + initial_pending as int, emitted)
            && bits::input_bits(emitted) + bits::buffered_bits(*word, *count) == incoming + tag;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(8 * ((initial_count as int + 3) / 64) + (sent_count as int + 7) / 8
            == (initial_count as int + 10) / 8) by (nonlinear_arith)
            requires sent_count as int == (initial_count as int + 3) % 64,
                0 <= initial_count <= 64;
    }
    debug_assert!(*count <= 64);
    bit_flush::align_pending(storage, out, pending, word, count, used);
    #[cfg(feature = "ZLIB_DEBUG")]
    {
        *sent = (*sent).next_multiple_of(8);
        *compressed = (*compressed).next_multiple_of(8);
    }
    let bytes = &window[range.start..range.end];
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost aligned_storage = storage@;
        let ghost aligned_pending = *pending;
        let ghost aligned_bytes = crate::crc_word_specs::little_endian(sent_word, 8)
            .take((sent_count as int + 7) / 8);
        let ghost framing = sent_bytes + aligned_bytes;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        crate::pending_proofs::initialized_join(sent_storage, storage@,
            out as int + initial_pending as int, sent_bytes, aligned_bytes);
        crate::bit_flush_proofs::aligned_history(sent_bytes, sent_word, sent_count);
        assert(bits::input_bits(framing) == bits::octet_padded(incoming + tag));
    }
    stored_block::emit(
        storage,
        out,
        pending,
        bytes,
        #[cfg(feature = "ZLIB_DEBUG")]
        compressed,
        #[cfg(feature = "ZLIB_DEBUG")]
        sent,
    );
    #[cfg(verus_keep_ghost)]
    proof! {
        let body = choose|body: Seq<u8>| #[trigger] body_model::body(body, bytes@)
            && crate::stored_start_specs::outcome(bits::input_bits(body), 0)
                == crate::stored_start::StoredOutcome::Length(bytes.len())
            && crate::stored_length_specs::decode(
                (body[0] as u32) | (body[1] as u32) << 8
                    | (body[2] as u32) << 16 | (body[3] as u32) << 24) == Some(bytes.len())
            && pending_model::initialized_contents(storage@, out as int + aligned_pending as int, body);
        let emitted = framing + body;
        crate::pending_proofs::initialized_join(aligned_storage, storage@,
            out as int + initial_pending as int, framing, body);
        crate::encoder_symbol_proofs::input_bits_concat(framing, body);
        assert forall|prefix: Seq<u8>| prefix.len() == initial_pending
            && pending_model::initialized_contents(initial_storage, out as int, prefix) implies
            #[trigger] pending_model::initialized_contents(storage@, out as int, prefix + emitted) by {
            crate::pending_proofs::initialized_join(initial_storage, storage@, out as int, prefix, emitted);
        }
    }
}
