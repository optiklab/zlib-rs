use core::mem::MaybeUninit;

use super::{bit_send, header_words, Value};
use crate::trace::trace;

#[cfg(verus_keep_ghost)]
use crate::{bit_specs as bits, encoder_tree_run_specs as runs, pending_specs as pending_model};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[allow(clippy::too_many_arguments)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires runs::coded_token_ready(tree@, (symbol as nat, extra as nat)),
        *old(count) <= 64,
        bits::cached_suffix(*old(word), *old(count), Seq::<bool>::empty()),
        pending_model::valid(out, *old(pending), old(storage).len()),
        *old(count) as int + runs::coded_token_size(tree@, (symbol as nat, extra as nat)) >= 64 ==>
            out as int + *old(pending) as int + 8 <= old(storage).len(),
    ensures final(storage).len() == old(storage).len(),
        *final(pending) as int == *old(pending) as int
            + 8 * ((*old(count) as int
                + runs::coded_token_size(tree@, (symbol as nat, extra as nat))) / 64),
        *final(count) as int == (*old(count) as int
            + runs::coded_token_size(tree@, (symbol as nat, extra as nat))) % 64,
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
                    + runs::coded_token_bits(tree@, (symbol as nat, extra as nat))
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
    symbol: usize,
    extra: u16,
    #[cfg(feature = "ZLIB_DEBUG")] bits_sent: &mut usize,
) {
    let (code, width, extra, extra_width) = header_words::fields(tree, symbol, extra);
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost initial_storage = storage@;
        let ghost initial_pending = *pending;
        let ghost incoming = bits::buffered_bits(*word, *count);
        let ghost total = *count as int + width as int + extra_width as int;
    }
    debug_assert!(width <= 64);
    debug_assert!(*count <= 64);
    trace!(" l {:>2} v {:>4x} ", width, code);
    #[cfg(feature = "ZLIB_DEBUG")]
    {
        *bits_sent += width as usize;
    }
    bit_send::send_pending(storage, out, pending, word, count, code, width);
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost mut emitted = choose|emitted: Seq<u8>|
            emitted.len() == *pending as int - initial_pending as int
            && pending_model::initialized_contents(
                storage@, out as int + initial_pending as int, emitted)
            && bits::input_bits(emitted) + bits::buffered_bits(*word, *count)
                == incoming + bits::buffered_bits(code, width);
    }
    if extra_width != 0 {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost before_storage = storage@;
            let ghost before_pending = *pending;
            let ghost before_bits = bits::buffered_bits(*word, *count);
        }
        debug_assert!(extra_width <= 64);
        debug_assert!(*count <= 64);
        trace!(" l {:>2} v {:>4x} ", extra_width, extra);
        #[cfg(feature = "ZLIB_DEBUG")]
        {
            *bits_sent += extra_width as usize;
        }
        bit_send::send_pending(storage, out, pending, word, count, extra, extra_width);
        #[cfg(verus_keep_ghost)]
        proof! {
            let added = choose|added: Seq<u8>|
                added.len() == *pending as int - before_pending as int
                && pending_model::initialized_contents(
                    storage@, out as int + before_pending as int, added)
                && bits::input_bits(added) + bits::buffered_bits(*word, *count)
                    == before_bits + bits::buffered_bits(extra, extra_width);
            crate::pending_proofs::initialized_join(before_storage, storage@,
                out as int + initial_pending as int, emitted, added);
            crate::encoder_symbol_proofs::input_bits_concat(emitted, added);
            crate::encoder_symbol_proofs::append_bit_history(
                bits::input_bits(emitted), before_bits, incoming, bits::buffered_bits(code, width),
                bits::input_bits(added), bits::buffered_bits(*word, *count),
                bits::buffered_bits(extra, extra_width));
            emitted = emitted + added;
        }
    } else {
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(bits::buffered_bits(extra, extra_width) =~= Seq::<bool>::empty());
        }
    }
    #[cfg(verus_keep_ghost)]
    proof! {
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
        assert(incoming + (bits::buffered_bits(code, width) + bits::buffered_bits(extra, extra_width))
            =~= incoming + bits::buffered_bits(code, width) + bits::buffered_bits(extra, extra_width));
    }
}
