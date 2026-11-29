use core::mem::MaybeUninit;

use super::tree_parameters::{BL_CODES, D_CODES, L_CODES};
use super::{
    bit_send,
    block_header::{self, BlockType},
    dynamic_stream, Value,
};
use crate::trace::trace;

#[cfg(verus_keep_ghost)]
use crate::{
    bit_specs as bits, encoder_dynamic_stream_specs as model,
    encoder_header_stream_specs as header, encoder_history_specs as token_history,
    encoder_match_word_specs as words, encoder_payload_specs as payload,
    encoder_symbol_specs as records, encoder_tree_cursor_proofs as cursor_facts,
    encoder_tree_cursor_specs as cursor, encoder_tree_run_specs as runs,
    encoder_tree_specs as tree, payload_history_specs as decoded, pending_specs as pending_model,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[allow(clippy::too_many_arguments)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires header::ready(literal@, distance@, codes@, lcodes as nat, dcodes as nat, blcodes as nat),
        payload::table_ready(literal@, lcodes as nat), payload::table_ready(distance@, dcodes as nat),
        payload::records_domain(lcodes as nat, dcodes as nat, records::records(bytes@, bytes@.len())),
        records::dynamic_records_ready(literal@, distance@, records::records(bytes@, bytes@.len())),
        words::node_ready(literal@[256]), *old(count) <= 64,
        bits::cached_suffix(*old(word), *old(count), Seq::<bool>::empty()),
        pending_model::valid(out, *old(pending), old(storage).len()),
        exists|schedules: (Seq<int>, Seq<int>)| #[trigger] cursor::complete_pair(
            runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat), schedules)
            && runs::coded_tokens_ready(codes@, cursor::pair_tokens(
                runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat), schedules))
            && out as int + *old(pending) as int + 8 * ((*old(count) as int + 3
                + model::cost(literal@, distance@, codes@, blcodes as nat,
                    runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat),
                    schedules, records::records(bytes@, bytes@.len()))) / 64) <= old(storage).len(),
    ensures final(storage).len() == old(storage).len(), *final(count) < 64,
        bits::cached_suffix(*final(word), *final(count), Seq::<bool>::empty()),
        pending_model::valid(out, *final(pending), final(storage).len()),
        forall|index: int| 0 <= index < old(storage).len()
            && (index < out as int + *old(pending) as int || out as int + *final(pending) as int <= index) ==>
            #[trigger] final(storage)@[index].mem_contents() == old(storage)@[index].mem_contents(),
        exists|schedules: (Seq<int>, Seq<int>), emitted: Seq<u8>, fields: Seq<(u64, u8)>|
            #[trigger] cursor::complete_pair(runs::lengths(literal@, lcodes as nat),
                runs::lengths(distance@, dcodes as nat), schedules)
            && #[trigger] payload::fields(tree::lengths(literal@, lcodes as nat),
                tree::lengths(distance@, dcodes as nat), records::records(bytes@, bytes@.len()), fields)
            && (forall|input: Seq<u8>, origin: nat, position: nat|
                #[trigger] token_history::prefix(input, origin, records::records(bytes@, bytes@.len()), position) ==>
                    decoded::payload(tree::lengths(literal@, lcodes as nat), tree::lengths(distance@, dcodes as nat),
                        records::field_bits(fields) + payload::codeword(tree::lengths(literal@, lcodes as nat), 256),
                        input.take(origin as int), input.take(position as int)))
            && *final(pending) as int == *old(pending) as int + 8 * ((*old(count) as int + 3
                + model::cost(literal@, distance@, codes@, blcodes as nat,
                    runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat),
                    schedules, records::records(bytes@, bytes@.len()))) / 64)
            && *final(count) as int == (*old(count) as int + 3
                + model::cost(literal@, distance@, codes@, blcodes as nat,
                    runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat),
                    schedules, records::records(bytes@, bytes@.len()))) % 64
            && emitted.len() == *final(pending) as int - *old(pending) as int
            && #[trigger] pending_model::initialized_contents(final(storage)@, out as int + *old(pending) as int, emitted)
            && bits::input_bits(emitted) + bits::buffered_bits(*final(word), *final(count))
                == bits::buffered_bits(*old(word), *old(count))
                    + crate::block_header_specs::bits(BlockType::DynamicTrees, last)
                    + header::wire_bits(codes@, lcodes as nat, dcodes as nat, blcodes as nat,
                        runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat), schedules)
                    + records::field_bits(fields) + payload::codeword(tree::lengths(literal@, lcodes as nat), 256)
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
    literal: &[Value],
    distance: &[Value],
    codes: &[Value],
    lcodes: usize,
    dcodes: usize,
    blcodes: usize,
    last: bool,
    #[cfg(feature = "ZLIB_DEBUG")] bits_sent: &mut usize,
) {
    #[cfg(verus_keep_ghost)]
    verus_exec_expr!({
        hide(header::ready);
        hide(header::wire_bits);
        hide(model::cost);
        hide(payload::table_ready);
        hide(payload::records_domain);
        hide(payload::fields);
        hide(payload::codeword);
        hide(decoded::payload);
        hide(token_history::prefix);
        hide(records::dynamic_records_ready);
        hide(records::field_bits);
        hide(cursor::complete);
        hide(cursor::tokens);
        hide(cursor::pair_tokens);
        hide(runs::coded_tokens_ready);
        hide(bits::input_bits);
        hide(bits::buffered_bits);
    });
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost initial_storage = storage@;
        let ghost initial_pending = *pending;
        let ghost initial_count = *count;
        let ghost incoming = bits::buffered_bits(*word, *count);
        let ghost left = runs::lengths(literal@, lcodes as nat);
        let ghost right = runs::lengths(distance@, dcodes as nat);
        let ghost tokens = records::records(bytes@, bytes@.len());
        let ghost schedules = choose|schedules: (Seq<int>, Seq<int>)|
            #[trigger] cursor::complete_pair(left, right, schedules)
            && runs::coded_tokens_ready(codes@, cursor::pair_tokens(left, right, schedules))
            && out as int + *pending as int + 8 * ((*count as int + 3
                + model::cost(literal@, distance@, codes@, blcodes as nat, left, right, schedules, tokens)) / 64)
                    <= storage.len();
        let ghost body_cost = model::cost(literal@, distance@, codes@, blcodes as nat, left, right, schedules, tokens);
        let ghost framing = crate::block_header_specs::bits(BlockType::DynamicTrees, last);
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(cursor::complete_pair(left, right, schedules)
            && runs::coded_tokens_ready(codes@, cursor::pair_tokens(left, right, schedules))
            && out as int + *pending as int + 8 * ((*count as int + 3 + body_cost) / 64)
                <= storage.len());
    }
    let value = block_header::encode(BlockType::DynamicTrees, last);
    debug_assert!(*count <= 64);
    trace!(" l {:>2} v {:>4x} ", 3, value);
    #[cfg(feature = "ZLIB_DEBUG")]
    {
        *bits_sent += 3;
    }
    bit_send::send_pending(storage, out, pending, word, count, value, 3);
    trace!("\n--- Emit Tree: Last: {}\n", last as u8);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(257 <= lcodes <= 286 && 1 <= dcodes <= 30 && 4 <= blcodes <= 19) by {
            reveal(header::ready);
        }
    }
    assert!(
        lcodes >= 257 && dcodes >= 1 && blcodes >= 4,
        "not enough codes"
    );
    assert!(
        lcodes <= L_CODES && dcodes <= D_CODES && blcodes <= BL_CODES,
        "too many codes"
    );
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
    dynamic_stream::emit(
        storage,
        out,
        pending,
        word,
        count,
        bytes,
        literal,
        distance,
        codes,
        lcodes,
        dcodes,
        blcodes,
        #[cfg(feature = "ZLIB_DEBUG")]
        bits_sent,
    );
    #[cfg(verus_keep_ghost)]
    proof! {
        let (ends, body, fields) = choose|ends: (Seq<int>, Seq<int>), emitted: Seq<u8>, fields: Seq<(u64, u8)>|
            #[trigger] cursor::complete_pair(left, right, ends)
            && #[trigger] payload::fields(tree::lengths(literal@, lcodes as nat),
                tree::lengths(distance@, dcodes as nat), tokens, fields)
            && (forall|input: Seq<u8>, origin: nat, position: nat|
                #[trigger] token_history::prefix(input, origin, tokens, position) ==>
                    decoded::payload(tree::lengths(literal@, lcodes as nat), tree::lengths(distance@, dcodes as nat),
                        records::field_bits(fields) + payload::codeword(tree::lengths(literal@, lcodes as nat), 256),
                        input.take(origin as int), input.take(position as int)))
            && *pending as int == prefix_pending as int + 8 * ((prefix_count as int
                + model::cost(literal@, distance@, codes@, blcodes as nat, left, right, ends, tokens)) / 64)
            && *count as int == (prefix_count as int
                + model::cost(literal@, distance@, codes@, blcodes as nat, left, right, ends, tokens)) % 64
            && emitted.len() == *pending as int - prefix_pending as int
            && #[trigger] pending_model::initialized_contents(storage@, out as int + prefix_pending as int, emitted)
            && bits::input_bits(emitted) + bits::buffered_bits(*word, *count)
                == prefix_buffer + header::wire_bits(codes@, lcodes as nat, dcodes as nat, blcodes as nat, left, right, ends)
                    + records::field_bits(fields) + payload::codeword(tree::lengths(literal@, lcodes as nat), 256);
        cursor_facts::unique_schedule(left, 0, ends.0, schedules.0);
        cursor_facts::unique_schedule(right, 0, ends.1, schedules.1);
        assert(ends == schedules);
        let body_bits = header::wire_bits(codes@, lcodes as nat, dcodes as nat, blcodes as nat, left, right, schedules)
            + records::field_bits(fields) + payload::codeword(tree::lengths(literal@, lcodes as nat), 256);
        assert(prefix_buffer + body_bits =~= prefix_buffer
            + header::wire_bits(codes@, lcodes as nat, dcodes as nat, blcodes as nat, left, right, schedules)
            + records::field_bits(fields) + payload::codeword(tree::lengths(literal@, lcodes as nat), 256));
        let emitted = prefix_bytes + body;
        crate::pending_proofs::initialized_join(prefix_storage, storage@,
            out as int + initial_pending as int, prefix_bytes, body);
        crate::encoder_symbol_proofs::input_bits_concat(prefix_bytes, body);
        crate::encoder_symbol_proofs::append_bit_history(bits::input_bits(prefix_bytes), prefix_buffer, incoming, framing,
            bits::input_bits(body), bits::buffered_bits(*word, *count), body_bits);
        assert((incoming + framing) + body_bits =~= incoming + framing
            + header::wire_bits(codes@, lcodes as nat, dcodes as nat, blcodes as nat, left, right, schedules)
            + records::field_bits(fields) + payload::codeword(tree::lengths(literal@, lcodes as nat), 256));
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
