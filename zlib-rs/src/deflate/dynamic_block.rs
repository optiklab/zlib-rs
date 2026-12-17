use core::mem::MaybeUninit;

use super::{bit_send, match_words, symbol_buffer, Value};
use crate::trace::trace;

#[cfg(verus_keep_ghost)]
use crate::{
    bit_specs as bits, encoder_match_word_specs as words, encoder_symbol_specs as records,
    pending_specs as pending_model,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

// Ghost snapshots must precede the state-changing iterator call.
#[allow(clippy::while_let_loop, clippy::too_many_arguments)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires *old(count) <= 64,
        bits::cached_suffix(*old(word), *old(count), Seq::<bool>::empty()),
        records::dynamic_records_ready(ltree@, dtree@, records::records(bytes@, bytes@.len())),
        words::node_ready(ltree@[256]),
        pending_model::valid(out, *old(pending), old(storage).len()),
        out as int + *old(pending) as int
            + 8 * ((*old(count) as int + ltree@[256].b as int
                + records::dynamic_record_sum(ltree@, dtree@,
                    records::records(bytes@, bytes@.len()))) / 64) <= old(storage).len(),
    ensures final(storage).len() == old(storage).len(),
        *final(pending) as int == *old(pending) as int
            + 8 * ((*old(count) as int + ltree@[256].b as int
                + records::dynamic_record_sum(ltree@, dtree@,
                    records::records(bytes@, bytes@.len()))) / 64),
        *final(count) as int == (*old(count) as int + ltree@[256].b as int
            + records::dynamic_record_sum(ltree@, dtree@,
                records::records(bytes@, bytes@.len()))) % 64,
        *final(count) < 64,
        bits::cached_suffix(*final(word), *final(count), Seq::<bool>::empty()),
        pending_model::valid(out, *final(pending), final(storage).len()),
        forall|index: int| 0 <= index < old(storage).len()
            && (index < out as int + *old(pending) as int
                || out as int + *final(pending) as int <= index) ==>
            #[trigger] final(storage)@[index].mem_contents()
                == old(storage)@[index].mem_contents(),
        exists|emitted: Seq<u8>, fields: Seq<(u64, u8)>|
            records::dynamic_record_fields(ltree@, dtree@,
                records::records(bytes@, bytes@.len()), fields)
            && emitted.len() == *final(pending) as int - *old(pending) as int
            && pending_model::initialized_contents(
                final(storage)@, out as int + *old(pending) as int, emitted)
            && bits::input_bits(emitted) + bits::buffered_bits(*final(word), *final(count))
                == bits::buffered_bits(*old(word), *old(count)) + records::field_bits(fields)
                    + bits::buffered_bits(ltree@[256].a as u64, ltree@[256].b as u8)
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
    bytes: &[u8],
    ltree: &[Value],
    dtree: &[Value],
    #[cfg(feature = "ZLIB_DEBUG")] bits_sent: &mut usize,
) {
    #[cfg(verus_keep_ghost)]
    proof! {
        crate::encoder_symbol_proofs::dynamic_ready_valid(
            ltree@, dtree@, records::records(bytes@, bytes@.len()));
    }
    let mut cursor = symbol_buffer::iter(bytes);
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost initial_storage = storage@;
        let ghost initial_pending = *pending;
        let ghost tokens = records::records(bytes@, bytes@.len());
        let ghost end_width = ltree@[256].b as int;
        let ghost total = *count as int + end_width
            + records::dynamic_record_sum(ltree@, dtree@, tokens);
        let ghost incoming = bits::buffered_bits(*word, *count);
        let ghost mut consumed = Seq::<(u16, u8)>::empty();
        let ghost mut fields = Seq::<(u64, u8)>::empty();
        let ghost mut emitted = Seq::<u8>::empty();
    }
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant cursor.valid_records(), cursor@.len() <= bytes.len(),
            1 <= end_width <= 15, end_width == ltree@[256].b as int,
            records::dynamic_records_ready(ltree@, dtree@,
                records::records(cursor@, cursor@.len())),
            tokens == consumed + records::records(cursor@, cursor@.len()),
            records::dynamic_record_fields(ltree@, dtree@, consumed, fields),
            emitted.len() == *pending as int - initial_pending as int,
            pending_model::initialized_contents(
                storage@, out as int + initial_pending as int, emitted),
            bits::input_bits(emitted) + bits::buffered_bits(*word, *count)
                == incoming + records::field_bits(fields),
            storage.len() == initial_storage.len(),
            initial_pending <= *pending, (*pending as int - initial_pending as int) % 8 == 0,
            *count <= 64, bits::cached_suffix(*word, *count, Seq::<bool>::empty()),
            pending_model::valid(out, *pending, storage.len()),
            8 * (*pending as int - initial_pending as int) + *count as int + end_width
                + records::dynamic_record_sum(ltree@, dtree@,
                    records::records(cursor@, cursor@.len())) == total,
            out as int + *pending as int
                + 8 * ((*count as int + end_width + records::dynamic_record_sum(
                    ltree@, dtree@, records::records(cursor@, cursor@.len()))) / 64)
                    <= storage.len(),
            forall|index: int| 0 <= index < storage.len()
                && (index < out as int + initial_pending as int
                    || out as int + *pending as int <= index) ==>
                #[trigger] storage@[index].mem_contents()
                    == initial_storage[index].mem_contents(),
        ensures cursor@.len() < 3,
        decreases cursor@.len(),
    ))]
    loop {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost remaining = records::records(cursor@, cursor@.len());
            let ghost before_storage = storage@;
            let ghost before_pending = *pending;
            let ghost before_bits = bits::buffered_bits(*word, *count);
        }
        let Some((distance, byte)) = cursor.next() else {
            break;
        };
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(remaining =~= seq![(distance, byte)]
                + records::records(cursor@, cursor@.len()));
            assert(remaining.first() == (distance, byte));
            assert(remaining.skip(1) =~= records::records(cursor@, cursor@.len()));
            crate::encoder_symbol_proofs::dynamic_record_head(ltree@, dtree@, remaining);
            assert(tokens =~= consumed.push((distance, byte))
                + records::records(cursor@, cursor@.len()));
        }
        let (field, width) = match_words::dynamic_record(ltree, dtree, byte, distance);
        debug_assert!(width <= 64);
        debug_assert!(*count <= 64);
        trace!(" l {:>2} v {:>4x} ", width, field);
        #[cfg(feature = "ZLIB_DEBUG")]
        {
            *bits_sent += width;
        }
        bit_send::send_pending(storage, out, pending, word, count, field, width as u8);
        #[cfg(verus_keep_ghost)]
        proof! {
            let added = choose|added: Seq<u8>|
                added.len() == *pending as int - before_pending as int
                && pending_model::initialized_contents(
                    storage@, out as int + before_pending as int, added)
                && bits::input_bits(added) + bits::buffered_bits(*word, *count)
                    == before_bits + bits::buffered_bits(field, width as u8);
            crate::pending_proofs::initialized_join(before_storage, storage@,
                out as int + initial_pending as int, emitted, added);
            crate::encoder_symbol_proofs::input_bits_concat(emitted, added);
            crate::encoder_symbol_proofs::dynamic_fields_append(ltree@, dtree@,
                consumed, fields, (distance, byte), (field, width as u8));
            crate::encoder_symbol_proofs::append_bit_history(
                bits::input_bits(emitted), before_bits, incoming, records::field_bits(fields),
                bits::input_bits(added), bits::buffered_bits(*word, *count),
                bits::buffered_bits(field, width as u8));
            consumed = consumed.push((distance, byte));
            fields = fields.push((field, width as u8));
            emitted = emitted + added;
        }
        #[cfg(feature = "ZLIB_DEBUG")]
        if distance == 0 {
            if let Some(c) = char::from_u32(byte as u32) {
                if super::isgraph(c as u8) {
                    trace!(" '{}' ", c);
                }
            }
        }
    }
    let end = ltree[256];
    let value = end.code() as u64;
    let width = end.len() as u8;
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before_storage = storage@;
        let ghost before_pending = *pending;
        let ghost before_bits = bits::buffered_bits(*word, *count);
    }
    debug_assert!(width <= 64);
    debug_assert!(*count <= 64);
    trace!(" l {:>2} v {:>4x} ", width, value);
    #[cfg(feature = "ZLIB_DEBUG")]
    {
        *bits_sent += width as usize;
    }
    bit_send::send_pending(storage, out, pending, word, count, value, width);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(records::records(cursor@, cursor@.len()) =~= Seq::<(u16, u8)>::empty());
        assert(tokens == consumed);
        let added = choose|added: Seq<u8>|
            added.len() == *pending as int - before_pending as int
            && pending_model::initialized_contents(
                storage@, out as int + before_pending as int, added)
            && bits::input_bits(added) + bits::buffered_bits(*word, *count)
                == before_bits + bits::buffered_bits(value, width);
        crate::pending_proofs::initialized_join(before_storage, storage@,
            out as int + initial_pending as int, emitted, added);
        crate::encoder_symbol_proofs::input_bits_concat(emitted, added);
        crate::encoder_symbol_proofs::append_bit_history(
            bits::input_bits(emitted), before_bits, incoming, records::field_bits(fields),
            bits::input_bits(added), bits::buffered_bits(*word, *count),
            bits::buffered_bits(value, width));
        assert(incoming + (records::field_bits(fields) + bits::buffered_bits(value, width))
            =~= incoming + records::field_bits(fields) + bits::buffered_bits(value, width));
        emitted = emitted + added;
        assert forall|prefix: Seq<u8>| prefix.len() == initial_pending
            && pending_model::initialized_contents(initial_storage, out as int, prefix) implies
            #[trigger] pending_model::initialized_contents(
                storage@, out as int, prefix + emitted) by {
            crate::pending_proofs::initialized_join(
                initial_storage, storage@, out as int, prefix, emitted);
        }
        assert(*pending as int - initial_pending as int
            == 8 * ((*pending as int - initial_pending as int) / 8));
        assert(total == 8 * (*pending as int - initial_pending as int) + *count as int);
        vstd::arithmetic::div_mod::lemma_fundamental_div_mod_converse(
            total, 64, (*pending as int - initial_pending as int) / 8, *count as int);
    }
}
