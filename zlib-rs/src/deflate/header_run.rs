use core::mem::MaybeUninit;

use super::{header_token, tree_run::Run, Value};

#[cfg(verus_keep_ghost)]
use crate::{
    bit_specs as bits, encoder_tree_run_proofs as facts, encoder_tree_run_specs as runs,
    pending_specs as pending_model,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires runs::valid(run),
    ensures result.0 <= 15, result.1 <= 3,
        result.2 == 0 || 16 <= result.2 <= 18,
        result.2 == 0 ==> result.3 == 0,
        result.2 == 16 ==> result.3 < 4,
        result.2 == 17 ==> result.3 < 8,
        result.2 == 18 ==> result.3 < 128,
        1 <= result.1 as int + (if result.2 == 0 { 0int } else { 1int }) <= 3,
        runs::tokens(run) == runs::literals(result.0, result.1 as nat)
            + if result.2 == 0 { Seq::empty() } else { seq![(result.2 as nat, result.3 as nat)] },
))]
pub(super) fn plan(run: Run) -> (u16, u16, usize, u16) {
    match run {
        Run::Literals { value, count } => (value, count, 0, 0),
        Run::Previous {
            value,
            first,
            extra,
        } => {
            #[cfg(verus_keep_ghost)]
            proof! {
                assert(runs::literals(value, first as nat)
                    =~= if first { seq![(value as nat, 0nat)] } else { Seq::empty() });
            }
            (value, first as u16, 16, extra)
        }
        Run::ZeroShort { extra } => (0, 0, 17, extra),
        Run::ZeroLong { extra } => (0, 0, 18, extra),
    }
}

#[allow(clippy::too_many_arguments)]
#[cfg_attr(verus_keep_ghost, verus_spec(
                requires runs::valid(run), runs::coded_tokens_ready(tree@, runs::tokens(run)),
                    *old(count) <= 64,
                    bits::cached_suffix(*old(word), *old(count), Seq::<bool>::empty()),
                    pending_model::valid(out, *old(pending), old(storage).len()),
                    *old(count) as int + runs::coded_tokens_cost(tree@, runs::tokens(run)) >= 64 ==>
                        out as int + *old(pending) as int + 8 <= old(storage).len(),
                ensures final(storage).len() == old(storage).len(),
                    *final(pending) as int == *old(pending) as int
                        + 8 * ((*old(count) as int + runs::coded_tokens_cost(tree@, runs::tokens(run))) / 64),
                    *final(count) as int == (*old(count) as int
                        + runs::coded_tokens_cost(tree@, runs::tokens(run))) % 64,
                    *final(count) < 64,
                    bits::cached_suffix(*final(word), *final(count), Seq::<bool>::empty()),
                    pending_model::valid(out, *final(pending), final(storage).len()),
                    forall|index: int| 0 <= index < old(storage).len()
                        && (index < out as int + *old(pending) as int
                            || out as int + *final(pending) as int <= index) ==>
                        #[trigger] final(storage)@[index].mem_contents()
                            == old(storage)@[index].mem_contents(),
                    exists|emitted: Seq<u8>| emitted.len() == *final(pending) as int - *old(pending) as int
                        && pending_model::initialized_contents(
                            final(storage)@, out as int + *old(pending) as int, emitted)
                        && bits::input_bits(emitted) + bits::buffered_bits(*final(word), *final(count))
                            == bits::buffered_bits(*old(word), *old(count))
                                + runs::coded_tokens_bits(tree@, runs::tokens(run))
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
    tree: &[Value],
    run: Run,
    #[cfg(feature = "ZLIB_DEBUG")] bits_sent: &mut usize,
) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost tokens = runs::tokens(run);
        let ghost initial_storage = storage@;
        let ghost initial_pending = *pending;
        let ghost incoming = bits::buffered_bits(*word, *count);
        let ghost total = *count as int + runs::coded_tokens_cost(tree@, tokens);
        let ghost mut emitted = Seq::<u8>::empty();
    }
    let (value, literals, repeat, extra) = plan(run);
    let length = literals + (repeat != 0) as u16;
    #[cfg(verus_keep_ghost)]
    proof! {
        facts::coded_bounds(tree@, tokens);
        assert(tokens.skip(0) =~= tokens);
    }
    let mut index = 0u16;
    #[cfg_attr(verus_keep_ghost, verus_spec(
                    invariant 0 <= index <= length, 1 <= length <= 3,
                        length as int == tokens.len(), length == literals + (repeat != 0) as u16,
                        value <= 15, literals <= 3,
                        repeat == 0 || 16 <= repeat <= 18,
                        repeat == 16 ==> extra < 4,
                        tokens == runs::literals(value, literals as nat)
                            + if repeat == 0 { Seq::empty() } else { seq![(repeat as nat, extra as nat)] },
                        runs::coded_tokens_ready(tree@, tokens),
                        runs::coded_tokens_ready(tree@, tokens.skip(index as int)),
                        1 <= total <= 106,
                        total >= 64 ==> out as int + initial_pending as int + 8 <= storage.len(),
                        storage.len() == initial_storage.len(),
                        *pending as int - initial_pending as int == 0
                            || *pending as int - initial_pending as int == 8,
                        *count <= 64, index > 0 ==> *count < 64,
                        bits::cached_suffix(*word, *count, Seq::<bool>::empty()),
                        pending_model::valid(out, *pending, storage.len()),
                        8 * (*pending as int - initial_pending as int) + *count as int
                            + runs::coded_tokens_cost(tree@, tokens.skip(index as int)) == total,
                        emitted.len() == *pending as int - initial_pending as int,
                        pending_model::initialized_contents(
                            storage@, out as int + initial_pending as int, emitted),
                        bits::input_bits(emitted) + bits::buffered_bits(*word, *count)
                            == incoming + runs::coded_tokens_bits(tree@, tokens.take(index as int)),
                        forall|cell: int| 0 <= cell < storage.len()
                            && (cell < out as int + initial_pending as int
                                || out as int + *pending as int <= cell) ==>
                            #[trigger] storage@[cell].mem_contents()
                                == initial_storage[cell].mem_contents(),
                    ensures index == length,
                    decreases length - index,
                ))]
    while index < length {
        let (symbol, token_extra) = if index < literals {
            (value as usize, 0)
        } else {
            (repeat, extra)
        };
        if symbol == super::tree_scan::REP_3_6 {
            assert!(token_extra < 4, " 3_6?");
        }
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost token = (symbol as nat, token_extra as nat);
            let ghost before_storage = storage@;
            let ghost before_pending = *pending;
            let ghost before_count = *count;
            let ghost before_bits = bits::buffered_bits(*word, *count);
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(tokens[index as int] == token);
            assert(tokens.skip(index as int) =~= seq![token] + tokens.skip(index as int + 1));
            facts::coded_concat(tree@, seq![token], tokens.skip(index as int + 1));
            assert(seq![token].drop_last() =~= Seq::<(nat, nat)>::empty());
            assert(runs::coded_tokens_cost(tree@, seq![token]) == runs::coded_token_size(tree@, token)) by {
                reveal_with_fuel(runs::coded_tokens_cost, 2);
            }
        }
        header_token::emit(
            storage,
            out,
            pending,
            word,
            count,
            tree,
            symbol,
            token_extra,
            #[cfg(feature = "ZLIB_DEBUG")]
            bits_sent,
        );
        #[cfg(verus_keep_ghost)]
        proof! {
            vstd::arithmetic::div_mod::lemma_fundamental_div_mod(
                before_count as int + runs::coded_token_size(tree@, token), 64);
            assert(8 * (*pending as int - before_pending as int) + *count as int
                == before_count as int + runs::coded_token_size(tree@, token));
            let added = choose|added: Seq<u8>|
                added.len() == *pending as int - before_pending as int
                && pending_model::initialized_contents(
                    storage@, out as int + before_pending as int, added)
                && bits::input_bits(added) + bits::buffered_bits(*word, *count)
                    == before_bits + runs::coded_token_bits(tree@, token);
            crate::pending_proofs::initialized_join(before_storage, storage@,
                out as int + initial_pending as int, emitted, added);
            crate::encoder_symbol_proofs::input_bits_concat(emitted, added);
            crate::encoder_symbol_proofs::append_bit_history(
                bits::input_bits(emitted), before_bits, incoming,
                runs::coded_tokens_bits(tree@, tokens.take(index as int)),
                bits::input_bits(added), bits::buffered_bits(*word, *count),
                runs::coded_token_bits(tree@, token));
            assert(tokens.take(index as int + 1) =~= tokens.take(index as int).push(token));
            assert(tokens.take(index as int + 1).drop_last() =~= tokens.take(index as int));
            emitted = emitted + added;
        }
        index += 1;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(tokens.skip(index as int) =~= Seq::<(nat, nat)>::empty());
        assert(tokens.take(index as int) =~= tokens);
        assert forall|prefix: Seq<u8>| prefix.len() == initial_pending
            && pending_model::initialized_contents(initial_storage, out as int, prefix) implies
            #[trigger] pending_model::initialized_contents(
                storage@, out as int, prefix + emitted) by {
            crate::pending_proofs::initialized_join(
                initial_storage, storage@, out as int, prefix, emitted);
        }
        vstd::arithmetic::div_mod::lemma_fundamental_div_mod_converse(
            total, 64, (*pending as int - initial_pending as int) / 8, *count as int);
    }
}
