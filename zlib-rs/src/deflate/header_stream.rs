use core::mem::MaybeUninit;

use super::{header_prefix, header_tree, Value};
use crate::trace::trace;

#[cfg(verus_keep_ghost)]
use crate::{
    bit_specs as bits, encoder_header_stream_specs as model,
    encoder_tree_cursor_proofs as cursor_facts, encoder_tree_cursor_specs as cursor,
    encoder_tree_run_proofs as facts, encoder_tree_run_specs as runs,
    pending_specs as pending_model,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[allow(clippy::too_many_arguments)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires model::ready(literal@, distance@, codes@, lcodes as nat, dcodes as nat, blcodes as nat),
        *old(count) <= 64,
        bits::cached_suffix(*old(word), *old(count), Seq::<bool>::empty()),
        pending_model::valid(out, *old(pending), old(storage).len()),
        exists|schedules: (Seq<int>, Seq<int>)| #[trigger] cursor::complete_pair(
            runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat), schedules)
            && runs::coded_tokens_ready(codes@, cursor::pair_tokens(
                runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat), schedules))
            && out as int + *old(pending) as int + 8 * ((*old(count) as int
                + model::cost(codes@, blcodes as nat, runs::lengths(literal@, lcodes as nat),
                    runs::lengths(distance@, dcodes as nat), schedules)) / 64) <= old(storage).len(),
    ensures final(storage).len() == old(storage).len(), *final(count) < 64,
        bits::cached_suffix(*final(word), *final(count), Seq::<bool>::empty()),
        pending_model::valid(out, *final(pending), final(storage).len()),
        forall|index: int| 0 <= index < old(storage).len()
            && (index < out as int + *old(pending) as int
                || out as int + *final(pending) as int <= index) ==>
            #[trigger] final(storage)@[index].mem_contents() == old(storage)@[index].mem_contents(),
        exists|schedules: (Seq<int>, Seq<int>), emitted: Seq<u8>|
            #[trigger] cursor::complete_pair(runs::lengths(literal@, lcodes as nat),
                runs::lengths(distance@, dcodes as nat), schedules)
            && runs::coded_tokens_ready(codes@, cursor::pair_tokens(
                runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat), schedules))
            && runs::expand(Seq::empty(), cursor::pair_tokens(
                runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat), schedules))
                == Some(runs::lengths(literal@, lcodes as nat) + runs::lengths(distance@, dcodes as nat))
            && *final(pending) as int == *old(pending) as int + 8 * ((*old(count) as int
                + model::cost(codes@, blcodes as nat, runs::lengths(literal@, lcodes as nat),
                    runs::lengths(distance@, dcodes as nat), schedules)) / 64)
            && *final(count) as int == (*old(count) as int
                + model::cost(codes@, blcodes as nat, runs::lengths(literal@, lcodes as nat),
                    runs::lengths(distance@, dcodes as nat), schedules)) % 64
            && emitted.len() == *final(pending) as int - *old(pending) as int
            && #[trigger] pending_model::initialized_contents(
                final(storage)@, out as int + *old(pending) as int, emitted)
            && bits::input_bits(emitted) + bits::buffered_bits(*final(word), *final(count))
                == bits::buffered_bits(*old(word), *old(count))
                    + model::wire_bits(codes@, lcodes as nat, dcodes as nat, blcodes as nat,
                        runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat), schedules)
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
        hide(crate::encoder_header_prefix_specs::canonical_codes);
        hide(crate::encoder_header_prefix_specs::prefix);
        hide(crate::dynamic_header_specs::header_counts);
        hide(crate::dynamic_header_specs::length_header);
        hide(cursor::complete);
        hide(cursor::tokens);
        hide(runs::coded_tokens_ready);
        hide(runs::coded_tokens_cost);
        hide(runs::coded_tokens_bits);
        hide(runs::canonical_tokens_bits);
        hide(runs::expand);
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
        let ghost schedules = choose|schedules: (Seq<int>, Seq<int>)|
            #[trigger] cursor::complete_pair(left, right, schedules)
            && runs::coded_tokens_ready(codes@, cursor::pair_tokens(left, right, schedules))
            && out as int + *pending as int
                + 8 * ((*count as int + model::cost(codes@, blcodes as nat, left, right, schedules)) / 64)
                    <= storage.len();
        let ghost left_tokens = cursor::tokens(left, 0, schedules.0);
        let ghost right_tokens = cursor::tokens(right, 0, schedules.1);
        let ghost prefix_bits = model::prefix_bits(codes@, lcodes as nat, dcodes as nat, blcodes as nat);
        let ghost total = *count as int + model::cost(codes@, blcodes as nat, left, right, schedules);
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        facts::coded_concat(codes@, left_tokens, right_tokens);
    }
    header_prefix::emit(
        storage,
        out,
        pending,
        word,
        count,
        codes,
        lcodes,
        dcodes,
        blcodes,
        #[cfg(feature = "ZLIB_DEBUG")]
        bits_sent,
    );
    trace!("\nbl tree: sent {}", *bits_sent);
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost prefix_storage = storage@;
        let ghost prefix_pending = *pending;
        let ghost prefix_count = *count;
        let ghost prefix_buffer = bits::buffered_bits(*word, *count);
        let ghost prefix_bytes = choose|emitted: Seq<u8>|
            emitted.len() == *pending as int - initial_pending as int
            && pending_model::initialized_contents(storage@, out as int + initial_pending as int, emitted)
            && bits::input_bits(emitted) + bits::buffered_bits(*word, *count) == incoming + prefix_bits;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        vstd::arithmetic::div_mod::lemma_fundamental_div_mod(initial_count as int + 14 + 3 * blcodes as int, 64);
        assert(cursor::complete(left, 0, schedules.0));
        assert(left =~= runs::lengths(literal@, ((lcodes - 1) as usize + 1) as nat));
        assert(runs::coded_tokens_ready(codes@, left_tokens));
        assert(out as int + *pending as int
            + 8 * ((*count as int + runs::coded_tokens_cost(codes@, left_tokens)) / 64) <= storage.len());
        assert(exists|ends: Seq<int>| #[trigger] cursor::complete(left, 0, ends)
            && runs::coded_tokens_ready(codes@, cursor::tokens(left, 0, ends))
            && out as int + *pending as int
                + 8 * ((*count as int + runs::coded_tokens_cost(codes@, cursor::tokens(left, 0, ends))) / 64)
                    <= storage.len());
    }
    header_tree::emit(
        storage,
        out,
        pending,
        word,
        count,
        literal,
        codes,
        lcodes - 1,
        #[cfg(feature = "ZLIB_DEBUG")]
        bits_sent,
    );
    trace!("\nlit tree: sent {}", *bits_sent);
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost left_storage = storage@;
        let ghost left_pending = *pending;
        let ghost left_count = *count;
        let ghost left_buffer = bits::buffered_bits(*word, *count);
    }
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost left_result = choose|ends: Seq<int>, emitted: Seq<u8>|
            #[trigger] cursor::complete(left, 0, ends)
            && emitted.len() == *pending as int - prefix_pending as int
            && #[trigger] pending_model::initialized_contents(storage@, out as int + prefix_pending as int, emitted)
            && bits::input_bits(emitted) + bits::buffered_bits(*word, *count)
                == prefix_buffer + runs::coded_tokens_bits(codes@, cursor::tokens(left, 0, ends))
            && *pending as int == prefix_pending as int
                + 8 * ((prefix_count as int + runs::coded_tokens_cost(codes@, cursor::tokens(left, 0, ends))) / 64)
            && *count as int == (prefix_count as int
                + runs::coded_tokens_cost(codes@, cursor::tokens(left, 0, ends))) % 64;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        cursor_facts::unique_schedule(left, 0, left_result.0, schedules.0);
        vstd::arithmetic::div_mod::lemma_fundamental_div_mod(
            prefix_count as int + runs::coded_tokens_cost(codes@, left_tokens), 64);
        crate::pending_proofs::initialized_join(prefix_storage, storage@,
            out as int + initial_pending as int, prefix_bytes, left_result.1);
        crate::encoder_symbol_proofs::input_bits_concat(prefix_bytes, left_result.1);
        crate::encoder_symbol_proofs::append_bit_history(
            bits::input_bits(prefix_bytes), prefix_buffer, incoming, prefix_bits,
            bits::input_bits(left_result.1), left_buffer, runs::coded_tokens_bits(codes@, left_tokens));
        assert(cursor::complete(right, 0, schedules.1));
        assert(right =~= runs::lengths(distance@, ((dcodes - 1) as usize + 1) as nat));
        assert(runs::coded_tokens_ready(codes@, right_tokens));
        assert(out as int + *pending as int
            + 8 * ((*count as int + runs::coded_tokens_cost(codes@, right_tokens)) / 64) <= storage.len());
        assert(exists|ends: Seq<int>| #[trigger] cursor::complete(right, 0, ends)
            && runs::coded_tokens_ready(codes@, cursor::tokens(right, 0, ends))
            && out as int + *pending as int
                + 8 * ((*count as int + runs::coded_tokens_cost(codes@, cursor::tokens(right, 0, ends))) / 64)
                    <= storage.len());
    }
    header_tree::emit(
        storage,
        out,
        pending,
        word,
        count,
        distance,
        codes,
        dcodes - 1,
        #[cfg(feature = "ZLIB_DEBUG")]
        bits_sent,
    );
    trace!("\ndist tree: sent {}", *bits_sent);
    #[cfg(verus_keep_ghost)]
    proof! {
        let (right_ends, right_bytes) = choose|ends: Seq<int>, emitted: Seq<u8>|
            #[trigger] cursor::complete(right, 0, ends)
            && emitted.len() == *pending as int - left_pending as int
            && #[trigger] pending_model::initialized_contents(storage@, out as int + left_pending as int, emitted)
            && bits::input_bits(emitted) + bits::buffered_bits(*word, *count)
                == left_buffer + runs::coded_tokens_bits(codes@, cursor::tokens(right, 0, ends))
            && *pending as int == left_pending as int
                + 8 * ((left_count as int + runs::coded_tokens_cost(codes@, cursor::tokens(right, 0, ends))) / 64)
            && *count as int == (left_count as int
                + runs::coded_tokens_cost(codes@, cursor::tokens(right, 0, ends))) % 64;
        cursor_facts::unique_schedule(right, 0, right_ends, schedules.1);
        vstd::arithmetic::div_mod::lemma_fundamental_div_mod(
            left_count as int + runs::coded_tokens_cost(codes@, right_tokens), 64);
        let emitted = prefix_bytes + left_result.1 + right_bytes;
        crate::pending_proofs::initialized_join(left_storage, storage@,
            out as int + initial_pending as int, prefix_bytes + left_result.1, right_bytes);
        crate::encoder_symbol_proofs::input_bits_concat(prefix_bytes + left_result.1, right_bytes);
        crate::encoder_symbol_proofs::append_bit_history(
            bits::input_bits(prefix_bytes + left_result.1), left_buffer, incoming,
            prefix_bits + runs::coded_tokens_bits(codes@, left_tokens),
            bits::input_bits(right_bytes), bits::buffered_bits(*word, *count),
            runs::coded_tokens_bits(codes@, right_tokens));
        cursor_facts::canonical_pair(codes@, left, right, schedules);
        assert(bits::input_bits(emitted) + bits::buffered_bits(*word, *count)
            == incoming + model::wire_bits(codes@, lcodes as nat, dcodes as nat, blcodes as nat,
                left, right, schedules));
        assert forall|prefix: Seq<u8>| prefix.len() == initial_pending
            && pending_model::initialized_contents(initial_storage, out as int, prefix) implies
            #[trigger] pending_model::initialized_contents(storage@, out as int, prefix + emitted) by {
            crate::pending_proofs::initialized_join(initial_storage, storage@, out as int, prefix, emitted);
        }
        assert((*pending as int - initial_pending as int) % 8 == 0);
        assert(*pending as int - initial_pending as int
            == 8 * ((*pending as int - initial_pending as int) / 8));
        vstd::arithmetic::div_mod::lemma_fundamental_div_mod_converse(
            total, 64, (*pending as int - initial_pending as int) / 8, *count as int);
    }
}
