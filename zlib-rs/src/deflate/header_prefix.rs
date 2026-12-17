use core::mem::MaybeUninit;

use super::{bit_send, header_counts, static_tree_desc::StaticTreeDesc, Value};
use crate::trace::trace;

#[cfg(verus_keep_ghost)]
use crate::{
    bit_specs as bits, dynamic_header_specs as header, encoder_header_prefix_specs as model,
    pending_specs as pending_model,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires model::short_lengths(tree@), rank < 19,
    ensures result == tree@[header::wire_symbol(rank as nat) as int].b, result <= 7,
        bits::cached_suffix(result, 3, Seq::<bool>::empty()),
        bits::three_bit_value(bits::buffered_bits(result, 3)) == result,
))]
pub(super) fn length_word(tree: &[Value], rank: usize) -> u64 {
    let symbol = StaticTreeDesc::BL_ORDER[rank];
    trace!("\nbl code {:>2} ", symbol);
    let value = tree[symbol as usize].len() as u64;
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(crate::huffman_specs::capacity(3) == 8) by(compute);
        crate::encoder_match_word_proofs::numeric_extra(value, 3);
        crate::bit_proofs::three_bit_word(value, 3);
        assert(value & 7 == value) by(bit_vector) requires value <= 7;
    }
    value
}

#[allow(clippy::too_many_arguments)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires 257 <= lcodes <= 286, 1 <= dcodes <= 30, 4 <= blcodes <= 19,
        model::short_lengths(tree@),
        forall|rank: nat| blcodes <= rank < 19 ==>
            #[trigger] tree@[header::wire_symbol(rank) as int].b == 0,
        *old(count) <= 64,
        bits::cached_suffix(*old(word), *old(count), Seq::<bool>::empty()),
        pending_model::valid(out, *old(pending), old(storage).len()),
        out as int + *old(pending) as int
            + 8 * ((*old(count) as int + 14 + 3 * blcodes as int) / 64) <= old(storage).len(),
    ensures final(storage).len() == old(storage).len(),
        *final(pending) as int == *old(pending) as int
            + 8 * ((*old(count) as int + 14 + 3 * blcodes as int) / 64),
        *final(count) as int == (*old(count) as int + 14 + 3 * blcodes as int) % 64,
        *final(count) < 64,
        bits::cached_suffix(*final(word), *final(count), Seq::<bool>::empty()),
        pending_model::valid(out, *final(pending), final(storage).len()),
        forall|index: int| 0 <= index < old(storage).len()
            && (index < out as int + *old(pending) as int
                || out as int + *final(pending) as int <= index) ==>
            #[trigger] final(storage)@[index].mem_contents()
                == old(storage)@[index].mem_contents(),
        exists|emitted: Seq<u8>, fields: Seq<bool>|
            fields.len() == 14 + 3 * blcodes
            && fields == model::prefix((lcodes - 257) as u64, (dcodes - 1) as u64,
                (blcodes - 4) as u64, tree@, blcodes as nat + 3)
            && #[trigger] header::header_counts(fields) == (lcodes as nat, dcodes as nat, blcodes as nat)
            && header::length_header(Seq::new(19, |index: int| 0u16), 0, blcodes as nat,
                fields.skip(14), true) == crate::encoder_tree_run_specs::lengths(tree@, 19)
            && (model::canonical_codes(tree@) ==>
                forall|symbol: int| 0 <= symbol < 19 && tree@[symbol].b > 0 ==>
                    #[trigger] bits::low_first_value(bits::buffered_bits(
                        tree@[symbol].a as u64, tree@[symbol].b as u8).reverse())
                        == crate::huffman_specs::canonical_code(
                            header::length_header(Seq::new(19, |index: int| 0u16), 0, blcodes as nat,
                                fields.skip(14), true), symbol))
            && emitted.len() == *final(pending) as int - *old(pending) as int
            && #[trigger] pending_model::initialized_contents(
                final(storage)@, out as int + *old(pending) as int, emitted)
            && bits::input_bits(emitted) + bits::buffered_bits(*final(word), *final(count))
                == bits::buffered_bits(*old(word), *old(count)) + fields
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
    lcodes: usize,
    dcodes: usize,
    blcodes: usize,
    #[cfg(feature = "ZLIB_DEBUG")] bits_sent: &mut usize,
) {
    trace!("\nbl counts: ");
    let (literal, distance, code_length) = header_counts::fields(lcodes, dcodes, blcodes);
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost initial_storage = storage@;
        let ghost initial_pending = *pending;
        let ghost incoming = bits::buffered_bits(*word, *count);
        let ghost total = *count as int + 14 + 3 * blcodes as int;
        let ghost mut emitted = Seq::<u8>::empty();
    }
    let mut position = 0usize;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant position <= blcodes + 3, 4 <= blcodes <= 19,
            model::short_lengths(tree@),
            forall|rank: nat| blcodes <= rank < 19 ==>
                #[trigger] tree@[header::wire_symbol(rank) as int].b == 0,
            bits::cached_suffix(literal, 5, Seq::<bool>::empty()),
            bits::cached_suffix(distance, 5, Seq::<bool>::empty()),
            bits::cached_suffix(code_length, 4, Seq::<bool>::empty()),
            header::header_counts(bits::buffered_bits(literal, 5)
                + bits::buffered_bits(distance, 5) + bits::buffered_bits(code_length, 4))
                    == (lcodes as nat, dcodes as nat, blcodes as nat),
            storage.len() == initial_storage.len(),
            initial_pending <= *pending, (*pending as int - initial_pending as int) % 8 == 0,
            *count <= 64, position > 0 ==> *count < 64,
            bits::cached_suffix(*word, *count, Seq::<bool>::empty()),
            pending_model::valid(out, *pending, storage.len()),
            8 * (*pending as int - initial_pending as int) + *count as int
                + 14 + 3 * blcodes as int - model::size(position as nat) == total,
            out as int + *pending as int
                + 8 * ((*count as int + 14 + 3 * blcodes as int - model::size(position as nat)) / 64)
                    <= storage.len(),
            emitted.len() == *pending as int - initial_pending as int,
            pending_model::initialized_contents(
                storage@, out as int + initial_pending as int, emitted),
            bits::input_bits(emitted) + bits::buffered_bits(*word, *count)
                == incoming + model::prefix(literal, distance, code_length, tree@, position as nat),
            forall|cell: int| 0 <= cell < storage.len()
                && (cell < out as int + initial_pending as int
                    || out as int + *pending as int <= cell) ==>
                #[trigger] storage@[cell].mem_contents() == initial_storage[cell].mem_contents(),
        ensures position == blcodes + 3,
        decreases blcodes + 3 - position,
    ))]
    while position < blcodes + 3 {
        let (value, width): (u64, u8) = match position {
            0 => (literal, 5),
            1 => (distance, 5),
            2 => (code_length, 4),
            _ => (length_word(tree, position - 3), 3),
        };
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost before_storage = storage@;
            let ghost before_pending = *pending;
            let ghost before_bits = bits::buffered_bits(*word, *count);
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(model::size((position + 1) as nat) == model::size(position as nat) + width);
            assert(model::prefix(literal, distance, code_length, tree@, (position + 1) as nat)
                =~= model::prefix(literal, distance, code_length, tree@, position as nat)
                    + bits::buffered_bits(value, width));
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
                bits::input_bits(emitted), before_bits, incoming,
                model::prefix(literal, distance, code_length, tree@, position as nat),
                bits::input_bits(added), bits::buffered_bits(*word, *count),
                bits::buffered_bits(value, width));
            emitted = emitted + added;
        }
        position += 1;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        let fields = model::prefix(literal, distance, code_length, tree@, position as nat);
        let counts = bits::buffered_bits(literal, 5) + bits::buffered_bits(distance, 5)
            + bits::buffered_bits(code_length, 4);
        crate::encoder_header_prefix_proofs::reconstruct_lengths(tree@, blcodes as nat);
        assert(fields =~= counts + model::length_fields(tree@, blcodes as nat));
        assert(fields.len() == 14 + 3 * blcodes);
        assert(fields.take(5) =~= counts.take(5));
        assert(fields.subrange(5, 10) =~= counts.subrange(5, 10));
        assert(fields.subrange(10, 14) =~= counts.subrange(10, 14));
        assert(fields.skip(14) =~= model::length_fields(tree@, blcodes as nat));
        if model::canonical_codes(tree@) {
            crate::encoder_header_prefix_proofs::reconstruct_codebook(tree@, blcodes as nat);
        }
        assert(header::header_counts(fields) == (lcodes as nat, dcodes as nat, blcodes as nat));
        assert(header::length_header(Seq::new(19, |index: int| 0u16), 0, blcodes as nat,
            fields.skip(14), true) == crate::encoder_tree_run_specs::lengths(tree@, 19));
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
