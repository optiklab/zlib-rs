use core::mem::MaybeUninit;

use super::{
    bit_send,
    block_header::{self, BlockType},
    fixed_block,
};
use crate::trace::trace;

#[cfg(verus_keep_ghost)]
use crate::{
    bit_specs as bits, encoder_history_specs as token_history, encoder_symbol_specs as records,
    fixed_tree_specs as fixed, payload_history_specs as decoded, pending_specs as pending_model,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_spec(
    requires *old(count) <= 64,
        bits::cached_suffix(*old(word), *old(count), Seq::<bool>::empty()),
        records::valid_records(records::records(bytes@, bytes@.len())),
        pending_model::valid(out, *old(pending), old(storage).len()),
        out as int + *old(pending) as int + 8 * ((*old(count) as int
            + records::fixed_record_sum(records::records(bytes@, bytes@.len())) + 10) / 64)
                <= old(storage).len(),
    ensures final(storage).len() == old(storage).len(), *final(count) < 64,
        bits::cached_suffix(*final(word), *final(count), Seq::<bool>::empty()),
        pending_model::valid(out, *final(pending), final(storage).len()),
        *final(pending) as int == *old(pending) as int + 8 * ((*old(count) as int
            + records::fixed_record_sum(records::records(bytes@, bytes@.len())) + 10) / 64),
        *final(count) as int == (*old(count) as int
            + records::fixed_record_sum(records::records(bytes@, bytes@.len())) + 10) % 64,
        forall|index: int| 0 <= index < old(storage).len()
            && (index < out as int + *old(pending) as int || out as int + *final(pending) as int <= index) ==>
            #[trigger] final(storage)@[index].mem_contents() == old(storage)@[index].mem_contents(),
        exists|emitted: Seq<u8>, fields: Seq<(u64, u8)>|
            records::fixed_record_fields(records::records(bytes@, bytes@.len()), fields)
            && (forall|input: Seq<u8>, origin: nat, position: nat|
                #[trigger] token_history::prefix(input, origin, records::records(bytes@, bytes@.len()), position) ==>
                    decoded::payload(fixed::literal_lengths(), fixed::distance_lengths(),
                        records::field_bits(fields)
                            + bits::buffered_bits(crate::encoder_fixed_specs::literal(256).a as u64, 7),
                        input.take(origin as int), input.take(position as int)))
            && emitted.len() == *final(pending) as int - *old(pending) as int
            && pending_model::initialized_contents(final(storage)@, out as int + *old(pending) as int, emitted)
            && bits::input_bits(emitted) + bits::buffered_bits(*final(word), *final(count))
                == bits::buffered_bits(*old(word), *old(count))
                    + crate::block_header_specs::bits(BlockType::StaticTrees, last)
                    + records::field_bits(fields)
                    + bits::buffered_bits(crate::encoder_fixed_specs::literal(256).a as u64, 7)
            && (forall|prefix: Seq<u8>| prefix.len() == *old(pending)
                && pending_model::initialized_contents(old(storage)@, out as int, prefix) ==>
                #[trigger] pending_model::initialized_contents(final(storage)@, out as int, prefix + emitted)),
))]
pub(super) fn emit(
    storage: &mut [MaybeUninit<u8>],
    out: usize,
    pending: &mut usize,
    word: &mut u64,
    count: &mut u8,
    bytes: &[u8],
    last: bool,
    #[cfg(feature = "ZLIB_DEBUG")] bits_sent: &mut usize,
) {
    #[cfg(verus_keep_ghost)]
    verus_exec_expr!({
        hide(decoded::payload);
        hide(token_history::prefix);
        hide(records::fixed_record_fields);
        hide(records::field_bits);
        hide(records::fixed_record_sum);
        hide(bits::input_bits);
        hide(bits::buffered_bits);
    });
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost initial_storage = storage@;
        let ghost initial_pending = *pending;
        let ghost initial_count = *count;
        let ghost incoming = bits::buffered_bits(*word, *count);
        let ghost framing = crate::block_header_specs::bits(BlockType::StaticTrees, last);
        let ghost tokens = records::records(bytes@, bytes@.len());
        let ghost body_cost = records::fixed_record_sum(tokens) + 7;
    }
    let value = block_header::encode(BlockType::StaticTrees, last);
    debug_assert!(*count <= 64);
    trace!(" l {:>2} v {:>4x} ", 3, value);
    #[cfg(feature = "ZLIB_DEBUG")]
    {
        *bits_sent += 3;
    }
    bit_send::send_pending(storage, out, pending, word, count, value, 3);
    trace!("\n--- Emit Tree: Last: {}\n", last as u8);
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost prefix_storage = storage@;
        let ghost prefix_pending = *pending;
        let ghost prefix_count = *count;
        let ghost prefix_buffer = bits::buffered_bits(*word, *count);
        let ghost prefix_bytes = choose|emitted: Seq<u8>|
            emitted.len() == *pending as int - initial_pending as int
            && pending_model::initialized_contents(storage@, out as int + initial_pending as int, emitted)
            && bits::input_bits(emitted) + prefix_buffer == incoming + framing;
    }
    #[cfg(verus_keep_ghost)]
    proof! { vstd::arithmetic::div_mod::lemma_fundamental_div_mod(initial_count as int + 3, 64); }
    fixed_block::emit(
        storage,
        out,
        pending,
        word,
        count,
        bytes,
        #[cfg(feature = "ZLIB_DEBUG")]
        bits_sent,
    );
    #[cfg(verus_keep_ghost)]
    proof! {
        let (body, fields) = choose|emitted: Seq<u8>, fields: Seq<(u64, u8)>|
            records::fixed_record_fields(tokens, fields)
            && (forall|input: Seq<u8>, origin: nat, position: nat|
                #[trigger] token_history::prefix(input, origin, tokens, position) ==>
                    decoded::payload(fixed::literal_lengths(), fixed::distance_lengths(),
                        records::field_bits(fields)
                            + bits::buffered_bits(crate::encoder_fixed_specs::literal(256).a as u64, 7),
                        input.take(origin as int), input.take(position as int)))
            && emitted.len() == *pending as int - prefix_pending as int
            && pending_model::initialized_contents(storage@, out as int + prefix_pending as int, emitted)
            && bits::input_bits(emitted) + bits::buffered_bits(*word, *count)
                == prefix_buffer + records::field_bits(fields)
                    + bits::buffered_bits(crate::encoder_fixed_specs::literal(256).a as u64, 7);
        let body_bits = records::field_bits(fields)
            + bits::buffered_bits(crate::encoder_fixed_specs::literal(256).a as u64, 7);
        assert(prefix_buffer + body_bits =~= prefix_buffer + records::field_bits(fields)
            + bits::buffered_bits(crate::encoder_fixed_specs::literal(256).a as u64, 7));
        let emitted = prefix_bytes + body;
        crate::pending_proofs::initialized_join(prefix_storage, storage@,
            out as int + initial_pending as int, prefix_bytes, body);
        crate::encoder_symbol_proofs::input_bits_concat(prefix_bytes, body);
        crate::encoder_symbol_proofs::append_bit_history(bits::input_bits(prefix_bytes), prefix_buffer, incoming, framing,
            bits::input_bits(body), bits::buffered_bits(*word, *count), body_bits);
        assert((incoming + framing) + body_bits =~= incoming + framing + records::field_bits(fields)
            + bits::buffered_bits(crate::encoder_fixed_specs::literal(256).a as u64, 7));
        assert forall|prefix: Seq<u8>| prefix.len() == initial_pending
            && pending_model::initialized_contents(initial_storage, out as int, prefix) implies
            #[trigger] pending_model::initialized_contents(storage@, out as int, prefix + emitted) by {
            crate::pending_proofs::initialized_join(initial_storage, storage@, out as int, prefix, emitted);
        }
        vstd::arithmetic::div_mod::lemma_fundamental_div_mod(prefix_count as int + body_cost, 64);
        assert((*pending as int - initial_pending as int) % 8 == 0);
        assert(*pending as int - initial_pending as int == 8 * ((*pending as int - initial_pending as int) / 8));
        vstd::arithmetic::div_mod::lemma_fundamental_div_mod_converse(
            initial_count as int + 3 + body_cost, 64, (*pending as int - initial_pending as int) / 8, *count as int);
    }
}
