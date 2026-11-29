use core::mem::MaybeUninit;

use super::{bit_send, match_words, static_tables, symbol_buffer};
use crate::trace::trace;

#[cfg(verus_keep_ghost)]
use crate::{
    bit_specs as bits, encoder_history_specs as token_history, encoder_symbol_specs as records,
    fixed_tree_specs as fixed, payload_history_specs as decoded, pending_specs as pending_model,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

// Ghost snapshots must precede the state-changing iterator call.
#[allow(clippy::while_let_loop)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires *old(count) <= 64,
        bits::cached_suffix(*old(word), *old(count), Seq::<bool>::empty()),
        records::valid_records(records::records(bytes@, bytes@.len())),
        pending_model::valid(out, *old(pending), old(storage).len()),
        out as int + *old(pending) as int
            + 8 * ((*old(count) as int
                + records::fixed_record_sum(records::records(bytes@, bytes@.len())) + 7) / 64)
                <= old(storage).len(),
    ensures final(storage).len() == old(storage).len(),
        *final(pending) as int == *old(pending) as int
            + 8 * ((*old(count) as int
                + records::fixed_record_sum(records::records(bytes@, bytes@.len())) + 7) / 64),
        *final(count) as int == (*old(count) as int
            + records::fixed_record_sum(records::records(bytes@, bytes@.len())) + 7) % 64,
        *final(count) < 64,
        bits::cached_suffix(*final(word), *final(count), Seq::<bool>::empty()),
        pending_model::valid(out, *final(pending), final(storage).len()),
        forall|index: int| 0 <= index < old(storage).len()
            && (index < out as int + *old(pending) as int
                || out as int + *final(pending) as int <= index) ==>
            #[trigger] final(storage)@[index].mem_contents()
                == old(storage)@[index].mem_contents(),
        exists|emitted: Seq<u8>, fields: Seq<(u64, u8)>|
            records::fixed_record_fields(records::records(bytes@, bytes@.len()), fields)
            && (forall|input: Seq<u8>, origin: nat, position: nat|
                #[trigger] token_history::prefix(input, origin, records::records(bytes@, bytes@.len()), position) ==>
                    decoded::payload(fixed::literal_lengths(), fixed::distance_lengths(),
                        records::field_bits(fields)
                            + bits::buffered_bits(crate::encoder_fixed_specs::literal(256).a as u64, 7),
                        input.take(origin as int), input.take(position as int)))
            && emitted.len() == *final(pending) as int - *old(pending) as int
            && pending_model::initialized_contents(
                final(storage)@, out as int + *old(pending) as int, emitted)
            && bits::input_bits(emitted) + bits::buffered_bits(*final(word), *final(count))
                == bits::buffered_bits(*old(word), *old(count)) + records::field_bits(fields)
                    + bits::buffered_bits(crate::encoder_fixed_specs::literal(256).a as u64, 7)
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
    #[cfg(feature = "ZLIB_DEBUG")] bits_sent: &mut usize,
) {
    #[cfg(verus_keep_ghost)]
    verus_exec_expr!({
        hide(decoded::payload);
        hide(token_history::prefix);
    });
    let mut cursor = symbol_buffer::iter(bytes);
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost initial_storage = storage@;
        let ghost initial_pending = *pending;
        let ghost total = *count as int + cursor.fixed_cost() + 7;
        let ghost incoming = bits::buffered_bits(*word, *count);
        let ghost tokens = records::records(bytes@, bytes@.len());
        let ghost mut consumed = Seq::<(u16, u8)>::empty();
        let ghost mut fields = Seq::<(u64, u8)>::empty();
        let ghost mut emitted = Seq::<u8>::empty();
    }
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant cursor.valid_records(), cursor@.len() <= bytes.len(),
            tokens == consumed + records::records(cursor@, cursor@.len()),
            records::fixed_record_fields(consumed, fields),
            emitted.len() == *pending as int - initial_pending as int,
            pending_model::initialized_contents(
                storage@, out as int + initial_pending as int, emitted),
            bits::input_bits(emitted) + bits::buffered_bits(*word, *count)
                == incoming + records::field_bits(fields),
            storage.len() == initial_storage.len(),
            initial_pending <= *pending, (*pending as int - initial_pending as int) % 8 == 0,
            *count <= 64, bits::cached_suffix(*word, *count, Seq::<bool>::empty()),
            pending_model::valid(out, *pending, storage.len()),
            8 * (*pending as int - initial_pending as int) + *count as int
                + cursor.fixed_cost() + 7 == total,
            out as int + *pending as int
                + 8 * ((*count as int + cursor.fixed_cost() + 7) / 64) <= storage.len(),
            forall|index: int| 0 <= index < storage.len()
                && (index < out as int + initial_pending as int
                    || out as int + *pending as int <= index) ==>
                #[trigger] storage@[index].mem_contents()
                    == initial_storage[index].mem_contents(),
        ensures cursor.fixed_cost() == 0, cursor@.len() < 3,
        decreases cursor@.len(),
    ))]
    loop {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost before_cost = cursor.fixed_cost();
            let ghost remaining = cursor@;
            let ghost before_storage = storage@;
            let ghost before_pending = *pending;
            let ghost before_bits = bits::buffered_bits(*word, *count);
        }
        let Some((distance, byte)) = cursor.next() else {
            #[cfg(verus_keep_ghost)]
            proof! {
                assert(cursor.fixed_cost() == 0);
                assert(before_cost == 0);
            }
            break;
        };
        let (field, width) = match_words::fixed_record(byte, distance);
        #[cfg(verus_keep_ghost)]
        proof! {
            symbol_buffer::record_cost_model((distance, byte));
            assert(before_cost == symbol_buffer::RecordIter::record_cost((distance, byte))
                + cursor.fixed_cost());
            assert(records::records(remaining, remaining.len())
                =~= seq![(distance, byte)] + records::records(cursor@, cursor@.len()));
            assert(tokens =~= consumed.push((distance, byte))
                + records::records(cursor@, cursor@.len()));
        }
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
            crate::encoder_symbol_proofs::fixed_fields_append(
                consumed, fields, (distance, byte), (field, width as u8));
            crate::encoder_symbol_proofs::append_bit_history(
                bits::input_bits(emitted), before_bits, incoming, records::field_bits(fields),
                bits::input_bits(added), bits::buffered_bits(*word, *count),
                bits::buffered_bits(field, width as u8));
            assert(bits::input_bits(emitted + added) + bits::buffered_bits(*word, *count)
                =~= incoming + records::field_bits(fields.push((field, width as u8))));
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
    let end = static_tables::STATIC_LTREE[256];
    #[cfg(verus_keep_ghost)]
    proof! {
        crate::encoder_match_word_proofs::fixed_literal_ready(256);
        assert(end.b == 7);
        assert(total == 8 * (*pending as int - initial_pending as int) + *count as int + 7);
    }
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
        assert(bits::input_bits(emitted + added) + bits::buffered_bits(*word, *count)
            =~= incoming + records::field_bits(fields) + bits::buffered_bits(value, width));
        emitted = emitted + added;
        assert forall|input: Seq<u8>, origin: nat, position: nat|
            #[trigger] token_history::prefix(input, origin, tokens, position) implies
                decoded::payload(fixed::literal_lengths(), fixed::distance_lengths(),
                    records::field_bits(fields)
                        + bits::buffered_bits(crate::encoder_fixed_specs::literal(256).a as u64, 7),
                    input.take(origin as int), input.take(position as int)) by {
            crate::encoder_fixed_history_proofs::payload(tokens, fields, input, origin, position);
        }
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
