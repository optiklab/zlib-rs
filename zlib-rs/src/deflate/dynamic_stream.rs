use core::mem::MaybeUninit;

use super::{dynamic_block, header_stream, Value};

#[cfg(verus_keep_ghost)]
use crate::{
    bit_specs as bits, encoder_dynamic_stream_specs as model,
    encoder_header_stream_specs as header, encoder_history_specs as token_history,
    encoder_match_word_specs as words, encoder_payload_specs as payload_model,
    encoder_symbol_specs as records, encoder_tree_cursor_proofs as cursor_facts,
    encoder_tree_cursor_specs as cursor, encoder_tree_run_specs as runs,
    encoder_tree_specs as tree, payload_history_specs as decoded, pending_specs as pending_model,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[allow(clippy::too_many_arguments)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires header::ready(literal@, distance@, codes@, lcodes as nat, dcodes as nat, blcodes as nat),
        records::dynamic_records_ready(literal@, distance@, records::records(bytes@, bytes@.len())),
        words::node_ready(literal@[256]),
        *old(count) <= 64,
        bits::cached_suffix(*old(word), *old(count), Seq::<bool>::empty()),
        pending_model::valid(out, *old(pending), old(storage).len()),
        exists|schedules: (Seq<int>, Seq<int>)| #[trigger] cursor::complete_pair(
            runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat), schedules)
            && runs::coded_tokens_ready(codes@, cursor::pair_tokens(
                runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat), schedules))
            && out as int + *old(pending) as int + 8 * ((*old(count) as int
                + model::cost(literal@, distance@, codes@, blcodes as nat,
                    runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat),
                    schedules, records::records(bytes@, bytes@.len()))) / 64) <= old(storage).len(),
    ensures final(storage).len() == old(storage).len(), *final(count) < 64,
        bits::cached_suffix(*final(word), *final(count), Seq::<bool>::empty()),
        pending_model::valid(out, *final(pending), final(storage).len()),
        forall|index: int| 0 <= index < old(storage).len()
            && (index < out as int + *old(pending) as int
                || out as int + *final(pending) as int <= index) ==>
            #[trigger] final(storage)@[index].mem_contents() == old(storage)@[index].mem_contents(),
        exists|schedules: (Seq<int>, Seq<int>), emitted: Seq<u8>, fields: Seq<(u64, u8)>|
            #[trigger] cursor::complete_pair(runs::lengths(literal@, lcodes as nat),
                runs::lengths(distance@, dcodes as nat), schedules)
            && runs::coded_tokens_ready(codes@, cursor::pair_tokens(
                runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat), schedules))
            && runs::expand(Seq::empty(), cursor::pair_tokens(
                runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat), schedules))
                == Some(runs::lengths(literal@, lcodes as nat) + runs::lengths(distance@, dcodes as nat))
            && #[trigger] records::dynamic_record_fields(literal@, distance@,
                records::records(bytes@, bytes@.len()), fields)
            && *final(pending) as int == *old(pending) as int + 8 * ((*old(count) as int
                + model::cost(literal@, distance@, codes@, blcodes as nat,
                    runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat),
                    schedules, records::records(bytes@, bytes@.len()))) / 64)
            && *final(count) as int == (*old(count) as int
                + model::cost(literal@, distance@, codes@, blcodes as nat,
                    runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat),
                    schedules, records::records(bytes@, bytes@.len()))) % 64
            && emitted.len() == *final(pending) as int - *old(pending) as int
            && #[trigger] pending_model::initialized_contents(
                final(storage)@, out as int + *old(pending) as int, emitted)
            && bits::input_bits(emitted) + bits::buffered_bits(*final(word), *final(count))
                == bits::buffered_bits(*old(word), *old(count))
                    + header::wire_bits(codes@, lcodes as nat, dcodes as nat, blcodes as nat,
                        runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat), schedules)
                    + records::field_bits(fields)
                    + bits::buffered_bits(literal@[256].a as u64, literal@[256].b as u8)
            && (payload_model::table_ready(literal@, lcodes as nat)
                && payload_model::table_ready(distance@, dcodes as nat)
                && payload_model::records_domain(lcodes as nat, dcodes as nat,
                    records::records(bytes@, bytes@.len())) ==>
                payload_model::fields(tree::lengths(literal@, lcodes as nat), tree::lengths(distance@, dcodes as nat),
                    records::records(bytes@, bytes@.len()), fields)
                && (forall|input: Seq<u8>, origin: nat, position: nat|
                    #[trigger] token_history::prefix(input, origin, records::records(bytes@, bytes@.len()), position) ==>
                        decoded::payload(tree::lengths(literal@, lcodes as nat), tree::lengths(distance@, dcodes as nat),
                            records::field_bits(fields) + payload_model::codeword(tree::lengths(literal@, lcodes as nat), 256),
                            input.take(origin as int), input.take(position as int)))
                && bits::input_bits(emitted) + bits::buffered_bits(*final(word), *final(count))
                    == bits::buffered_bits(*old(word), *old(count))
                        + header::wire_bits(codes@, lcodes as nat, dcodes as nat, blcodes as nat,
                            runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat), schedules)
                        + records::field_bits(fields)
                        + payload_model::codeword(tree::lengths(literal@, lcodes as nat), 256))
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
    #[cfg(feature = "ZLIB_DEBUG")] bits_sent: &mut usize,
) {
    #[cfg(verus_keep_ghost)]
    verus_exec_expr!({
        hide(header::ready);
        hide(header::cost);
        hide(header::wire_bits);
        hide(payload_model::table_ready);
        hide(payload_model::records_domain);
        hide(payload_model::fields);
        hide(payload_model::codeword);
        hide(decoded::payload);
        hide(token_history::prefix);
        hide(crate::encoder_header_prefix_specs::canonical_codes);
        hide(crate::encoder_header_prefix_specs::prefix);
        hide(cursor::complete);
        hide(cursor::tokens);
        hide(cursor::pair_tokens);
        hide(runs::coded_tokens_ready);
        hide(runs::coded_tokens_cost);
        hide(runs::canonical_tokens_bits);
        hide(runs::expand);
        hide(runs::lengths);
        hide(tree::lengths);
        hide(records::records);
        hide(records::dynamic_records_ready);
        hide(records::dynamic_record_fields);
        hide(records::dynamic_record_sum);
        hide(records::field_bits);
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
            && out as int + *pending as int + 8 * ((*count as int
                + model::cost(literal@, distance@, codes@, blcodes as nat, left, right, schedules, tokens)) / 64)
                    <= storage.len();
        let ghost header_cost = header::cost(codes@, blcodes as nat, left, right, schedules);
        let ghost payload_cost = literal@[256].b as int + records::dynamic_record_sum(literal@, distance@, tokens);
        let ghost total = initial_count as int + header_cost + payload_cost;
    }
    header_stream::emit(
        storage,
        out,
        pending,
        word,
        count,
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
    proof_decl! {
        let ghost header_storage = storage@;
        let ghost header_pending = *pending;
        let ghost header_count = *count;
        let ghost header_buffer = bits::buffered_bits(*word, *count);
        let ghost header_result = choose|ends: (Seq<int>, Seq<int>), emitted: Seq<u8>|
            #[trigger] cursor::complete_pair(left, right, ends)
            && runs::coded_tokens_ready(codes@, cursor::pair_tokens(left, right, ends))
            && runs::expand(Seq::empty(), cursor::pair_tokens(left, right, ends)) == Some(left + right)
            && *pending as int == initial_pending as int
                + 8 * ((initial_count as int + header::cost(codes@, blcodes as nat, left, right, ends)) / 64)
            && *count as int == (initial_count as int + header::cost(codes@, blcodes as nat, left, right, ends)) % 64
            && emitted.len() == *pending as int - initial_pending as int
            && #[trigger] pending_model::initialized_contents(storage@, out as int + initial_pending as int, emitted)
            && bits::input_bits(emitted) + header_buffer == incoming
                + header::wire_bits(codes@, lcodes as nat, dcodes as nat, blcodes as nat, left, right, ends);
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        cursor_facts::unique_schedule(left, 0, header_result.0.0, schedules.0);
        cursor_facts::unique_schedule(right, 0, header_result.0.1, schedules.1);
        assert(header_result.0 == schedules);
        vstd::arithmetic::div_mod::lemma_fundamental_div_mod(initial_count as int + header_cost, 64);
    }
    dynamic_block::emit(
        storage,
        out,
        pending,
        word,
        count,
        bytes,
        literal,
        distance,
        #[cfg(feature = "ZLIB_DEBUG")]
        bits_sent,
    );
    #[cfg(verus_keep_ghost)]
    proof! {
        let (payload, fields) = choose|emitted: Seq<u8>, fields: Seq<(u64, u8)>|
            #[trigger] records::dynamic_record_fields(literal@, distance@, tokens, fields)
            && emitted.len() == *pending as int - header_pending as int
            && #[trigger] pending_model::initialized_contents(storage@, out as int + header_pending as int, emitted)
            && bits::input_bits(emitted) + bits::buffered_bits(*word, *count)
                == header_buffer + records::field_bits(fields)
                    + bits::buffered_bits(literal@[256].a as u64, literal@[256].b as u8);
        let emitted = header_result.1 + payload;
        crate::pending_proofs::initialized_join(header_storage, storage@,
            out as int + initial_pending as int, header_result.1, payload);
        crate::encoder_symbol_proofs::input_bits_concat(header_result.1, payload);
        assert(header_buffer + (records::field_bits(fields)
                + bits::buffered_bits(literal@[256].a as u64, literal@[256].b as u8))
            =~= header_buffer + records::field_bits(fields)
                + bits::buffered_bits(literal@[256].a as u64, literal@[256].b as u8));
        crate::encoder_symbol_proofs::append_bit_history(
            bits::input_bits(header_result.1), header_buffer, incoming,
            header::wire_bits(codes@, lcodes as nat, dcodes as nat, blcodes as nat, left, right, schedules),
            bits::input_bits(payload), bits::buffered_bits(*word, *count),
            records::field_bits(fields) + bits::buffered_bits(literal@[256].a as u64, literal@[256].b as u8));
        assert((incoming
            + header::wire_bits(codes@, lcodes as nat, dcodes as nat, blcodes as nat, left, right, schedules))
            + (records::field_bits(fields) + bits::buffered_bits(literal@[256].a as u64, literal@[256].b as u8))
            =~= incoming + header::wire_bits(codes@, lcodes as nat, dcodes as nat, blcodes as nat, left, right, schedules)
                + records::field_bits(fields) + bits::buffered_bits(literal@[256].a as u64, literal@[256].b as u8));
        if payload_model::table_ready(literal@, lcodes as nat)
            && payload_model::table_ready(distance@, dcodes as nat)
            && payload_model::records_domain(lcodes as nat, dcodes as nat, tokens) {
            assert(256 < lcodes) by { reveal(header::ready); }
            crate::encoder_payload_proofs::fields(literal@, distance@, lcodes as nat, dcodes as nat, tokens, fields);
            crate::encoder_payload_proofs::codeword(literal@, lcodes as nat, 256);
            assert forall|input: Seq<u8>, origin: nat, position: nat|
                #[trigger] token_history::prefix(input, origin, tokens, position) implies
                    decoded::payload(tree::lengths(literal@, lcodes as nat), tree::lengths(distance@, dcodes as nat),
                        records::field_bits(fields) + payload_model::codeword(tree::lengths(literal@, lcodes as nat), 256),
                        input.take(origin as int), input.take(position as int)) by {
                crate::encoder_payload_history_proofs::dynamic_payload(
                    literal@, distance@, lcodes as nat, dcodes as nat, tokens, fields, input, origin, position);
            }
        }
        assert forall|prefix: Seq<u8>| prefix.len() == initial_pending
            && pending_model::initialized_contents(initial_storage, out as int, prefix) implies
            #[trigger] pending_model::initialized_contents(storage@, out as int, prefix + emitted) by {
            crate::pending_proofs::initialized_join(initial_storage, storage@, out as int, prefix, emitted);
        }
        vstd::arithmetic::div_mod::lemma_fundamental_div_mod(header_count as int + payload_cost, 64);
        assert((*pending as int - initial_pending as int) % 8 == 0);
        assert(*pending as int - initial_pending as int
            == 8 * ((*pending as int - initial_pending as int) / 8));
        vstd::arithmetic::div_mod::lemma_fundamental_div_mod_converse(
            total, 64, (*pending as int - initial_pending as int) / 8, *count as int);
    }
}
