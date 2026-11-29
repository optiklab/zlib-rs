use core::mem::MaybeUninit;

use super::{header_run, tree_cursor, Value};

#[cfg(verus_keep_ghost)]
use crate::{
    bit_specs as bits, encoder_tree_cursor_proofs as cursor_facts,
    encoder_tree_cursor_specs as model, encoder_tree_run_proofs as facts,
    encoder_tree_run_specs as runs, pending_specs as pending_model,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[allow(clippy::too_many_arguments)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires max_code < 288, max_code + 1 < tree.len(),
        tree@[max_code as int + 1].b == u16::MAX,
        forall|node: int| 0 <= node <= max_code ==> #[trigger] tree@[node].b <= 15,
        *old(count) <= 64,
        bits::cached_suffix(*old(word), *old(count), Seq::<bool>::empty()),
        pending_model::valid(out, *old(pending), old(storage).len()),
        exists|ends: Seq<int>| #[trigger] model::complete(
            runs::lengths(tree@, (max_code + 1) as nat), 0, ends)
            && runs::coded_tokens_ready(codes@,
                model::tokens(runs::lengths(tree@, (max_code + 1) as nat), 0, ends))
            && out as int + *old(pending) as int + 8 * ((*old(count) as int
                + runs::coded_tokens_cost(codes@,
                    model::tokens(runs::lengths(tree@, (max_code + 1) as nat), 0, ends))) / 64)
                    <= old(storage).len(),
    ensures final(storage).len() == old(storage).len(),
        *old(pending) <= *final(pending), *final(count) < 64,
        bits::cached_suffix(*final(word), *final(count), Seq::<bool>::empty()),
        pending_model::valid(out, *final(pending), final(storage).len()),
        forall|index: int| 0 <= index < old(storage).len()
            && (index < out as int + *old(pending) as int
                || out as int + *final(pending) as int <= index) ==>
            #[trigger] final(storage)@[index].mem_contents()
                == old(storage)@[index].mem_contents(),
        exists|ends: Seq<int>, emitted: Seq<u8>|
            #[trigger] model::complete(runs::lengths(tree@, (max_code + 1) as nat), 0, ends)
            && runs::coded_tokens_ready(codes@,
                model::tokens(runs::lengths(tree@, (max_code + 1) as nat), 0, ends))
            && runs::expand(Seq::empty(),
                model::tokens(runs::lengths(tree@, (max_code + 1) as nat), 0, ends))
                    == Some(runs::lengths(tree@, (max_code + 1) as nat))
            && *final(pending) as int == *old(pending) as int + 8 * ((*old(count) as int
                + runs::coded_tokens_cost(codes@,
                    model::tokens(runs::lengths(tree@, (max_code + 1) as nat), 0, ends))) / 64)
            && *final(count) as int == (*old(count) as int + runs::coded_tokens_cost(codes@,
                model::tokens(runs::lengths(tree@, (max_code + 1) as nat), 0, ends))) % 64
            && emitted.len() == *final(pending) as int - *old(pending) as int
            && #[trigger] pending_model::initialized_contents(
                final(storage)@, out as int + *old(pending) as int, emitted)
            && bits::input_bits(emitted) + bits::buffered_bits(*final(word), *final(count))
                == bits::buffered_bits(*old(word), *old(count))
                    + runs::coded_tokens_bits(codes@,
                        model::tokens(runs::lengths(tree@, (max_code + 1) as nat), 0, ends))
            && (crate::encoder_header_prefix_specs::canonical_codes(codes@) ==>
                bits::input_bits(emitted) + bits::buffered_bits(*final(word), *final(count))
                    == bits::buffered_bits(*old(word), *old(count))
                        + runs::canonical_tokens_bits(runs::lengths(codes@, 19),
                            model::tokens(runs::lengths(tree@, (max_code + 1) as nat), 0, ends)))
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
    codes: &[Value],
    max_code: usize,
    #[cfg(feature = "ZLIB_DEBUG")] bits_sent: &mut usize,
) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost values = runs::lengths(tree@, (max_code + 1) as nat);
        let ghost complete_ends = choose|ends: Seq<int>| #[trigger] model::complete(values, 0, ends)
            && runs::coded_tokens_ready(codes@, model::tokens(values, 0, ends))
            && out as int + *pending as int + 8 * ((*count as int
                + runs::coded_tokens_cost(codes@, model::tokens(values, 0, ends))) / 64) <= storage.len();
        let ghost tokens = model::tokens(values, 0, complete_ends);
        let ghost mut ends = complete_ends;
        let ghost initial_storage = storage@;
        let ghost initial_pending = *pending;
        let ghost incoming = bits::buffered_bits(*word, *count);
        let ghost total = *count as int + runs::coded_tokens_cost(codes@, tokens);
        let ghost mut consumed = Seq::<(nat, nat)>::empty();
        let ghost mut emitted = Seq::<u8>::empty();
    }
    let mut previous = -1;
    let mut cursor = 0;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant max_code < 288, max_code + 1 < tree.len(),
            tree@[max_code as int + 1].b == u16::MAX,
            forall|node: int| 0 <= node <= max_code ==> #[trigger] tree@[node].b <= 15,
            cursor <= max_code + 1,
            previous == if cursor == 0 { -1int } else { tree@[cursor as int - 1].b as int },
            values == runs::lengths(tree@, (max_code + 1) as nat),
            model::complete(values, 0, complete_ends), model::complete(values, cursor as int, ends),
            tokens == model::tokens(values, 0, complete_ends),
            tokens == consumed + model::tokens(values, cursor as int, ends),
            runs::coded_tokens_ready(codes@, tokens),
            runs::coded_tokens_ready(codes@, model::tokens(values, cursor as int, ends)),
            storage.len() == initial_storage.len(),
            initial_pending <= *pending, (*pending as int - initial_pending as int) % 8 == 0,
            *count <= 64, cursor > 0 ==> *count < 64,
            bits::cached_suffix(*word, *count, Seq::<bool>::empty()),
            pending_model::valid(out, *pending, storage.len()),
            8 * (*pending as int - initial_pending as int) + *count as int
                + runs::coded_tokens_cost(codes@, model::tokens(values, cursor as int, ends)) == total,
            out as int + *pending as int + 8 * ((*count as int
                + runs::coded_tokens_cost(codes@, model::tokens(values, cursor as int, ends))) / 64)
                    <= storage.len(),
            emitted.len() == *pending as int - initial_pending as int,
            pending_model::initialized_contents(
                storage@, out as int + initial_pending as int, emitted),
            bits::input_bits(emitted) + bits::buffered_bits(*word, *count)
                == incoming + runs::coded_tokens_bits(codes@, consumed),
            forall|cell: int| 0 <= cell < storage.len()
                && (cell < out as int + initial_pending as int
                    || out as int + *pending as int <= cell) ==>
                #[trigger] storage@[cell].mem_contents() == initial_storage[cell].mem_contents(),
        ensures cursor == max_code + 1,
        decreases max_code + 1 - cursor,
    ))]
    while cursor <= max_code {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost start = cursor;
            let ghost before_storage = storage@;
            let ghost before_pending = *pending;
            let ghost before_count = *count;
            let ghost before_bits = bits::buffered_bits(*word, *count);
        }
        let run = tree_cursor::next(tree, max_code, &mut cursor, &mut previous);
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(ends.len() > 0);
            cursor_facts::unique_boundary(values, start as int, cursor as int, ends[0]);
            assert(model::tokens(values, start as int, ends)
                == runs::tokens(run) + model::tokens(values, cursor as int, ends.drop_first()));
            facts::coded_concat(codes@, runs::tokens(run),
                model::tokens(values, cursor as int, ends.drop_first()));
            assert(tokens =~= (consumed + runs::tokens(run))
                + model::tokens(values, cursor as int, ends.drop_first()));
            facts::coded_concat(codes@, consumed + runs::tokens(run),
                model::tokens(values, cursor as int, ends.drop_first()));
            facts::coded_concat(codes@, consumed, runs::tokens(run));
        }
        header_run::emit(
            storage,
            out,
            pending,
            word,
            count,
            codes,
            run,
            #[cfg(feature = "ZLIB_DEBUG")]
            bits_sent,
        );
        #[cfg(verus_keep_ghost)]
        proof! {
            vstd::arithmetic::div_mod::lemma_fundamental_div_mod(
                before_count as int + runs::coded_tokens_cost(codes@, runs::tokens(run)), 64);
            let added = choose|added: Seq<u8>|
                added.len() == *pending as int - before_pending as int
                && pending_model::initialized_contents(
                    storage@, out as int + before_pending as int, added)
                && bits::input_bits(added) + bits::buffered_bits(*word, *count)
                    == before_bits + runs::coded_tokens_bits(codes@, runs::tokens(run));
            crate::pending_proofs::initialized_join(before_storage, storage@,
                out as int + initial_pending as int, emitted, added);
            crate::encoder_symbol_proofs::input_bits_concat(emitted, added);
            crate::encoder_symbol_proofs::append_bit_history(
                bits::input_bits(emitted), before_bits, incoming, runs::coded_tokens_bits(codes@, consumed),
                bits::input_bits(added), bits::buffered_bits(*word, *count),
                runs::coded_tokens_bits(codes@, runs::tokens(run)));
            consumed = consumed + runs::tokens(run);
            emitted = emitted + added;
            ends = ends.drop_first();
        }
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(ends.len() == 0);
        assert(model::tokens(values, cursor as int, ends) =~= Seq::<(nat, nat)>::empty());
        assert(tokens =~= consumed);
        cursor_facts::schedule_roundtrip(values, 0, complete_ends);
        if crate::encoder_header_prefix_specs::canonical_codes(codes@) {
            facts::canonical_tokens(codes@, tokens);
        }
        assert(values.take(0) =~= Seq::<u16>::empty());
        assert forall|prefix: Seq<u8>| prefix.len() == initial_pending
            && pending_model::initialized_contents(initial_storage, out as int, prefix) implies
            #[trigger] pending_model::initialized_contents(
                storage@, out as int, prefix + emitted) by {
            crate::pending_proofs::initialized_join(
                initial_storage, storage@, out as int, prefix, emitted);
        }
        assert(*pending as int - initial_pending as int
            == 8 * ((*pending as int - initial_pending as int) / 8));
        vstd::arithmetic::div_mod::lemma_fundamental_div_mod_converse(
            total, 64, (*pending as int - initial_pending as int) / 8, *count as int);
    }
}
