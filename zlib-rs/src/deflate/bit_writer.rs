#[cfg(not(verus_keep_ghost))]
use super::{
    block_header::{self, BlockType},
    match_words,
    pending::Pending,
    trees_tbl::STATIC_LTREE,
    Value,
};
use crate::trace::trace;
#[cfg(verus_keep_ghost)]
use crate::{
    bit_specs as bits,
    block_header::{self, BlockType},
    encoder_dynamic_stream_specs as dynamic_model, encoder_header_stream_specs as header,
    encoder_history_specs as token_history, encoder_match_word_specs as words,
    encoder_payload_specs as payload, encoder_symbol_specs as records,
    encoder_tree_cursor_specs as cursor, encoder_tree_run_specs as runs,
    encoder_tree_specs as tree, fixed_tree_specs as fixed, match_words,
    payload_history_specs as decoded,
    pending_owned::Pending,
    static_tables::STATIC_LTREE,
    Value,
};
#[cfg(verus_keep_ghost)]
use vstd::{prelude::*, raw_slice::PointsToSlice};

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(crate) struct BitWriter<'a> {
    pub(crate) pending: Pending<'a>, // output still pending

    /// Output buffer. bits are inserted starting at the bottom (least significant bits).
    pub(crate) bit_buffer: u64,

    /// Number of valid bits in bit_buffer. All bits above the last valid bit are always zero.
    pub(crate) bits_valid: u8,

    /// Last number of used bits when going to a byte boundary.
    pub(crate) bits_used: u8,

    /// total bit length of compressed file (NOTE: zlib-ng uses a 32-bit integer here)
    #[cfg(feature = "ZLIB_DEBUG")]
    pub(crate) compressed_len: usize,
    /// bit length of compressed data sent (NOTE: zlib-ng uses a 32-bit integer here)
    #[cfg(feature = "ZLIB_DEBUG")]
    pub(crate) bits_sent: usize,
}

#[cfg(verus_keep_ghost)]
verus! {
impl<'a> BitWriter<'a> {
    // RFC mapping: DEFLATE (RFC 1951), section 3.1.1 (packing bits into bytes).
    // Internal bit-writer invariant: bounded counters, valid pending storage, and a valid cached
    // bit suffix.
    pub(crate) open spec fn valid(&self) -> bool {
        self.pending.valid() && self.bits_valid <= 64 && self.bits_used <= 8
            && bits::cached_suffix(self.bit_buffer, self.bits_valid, Seq::<bool>::empty())
    }

    // RFC mapping: DEFLATE (RFC 1951), section 3.1.1 (packing bits into bytes).
    // Models the emitted byte bits followed by the buffered bits in output order.
    pub(crate) open spec fn stream_bits(&self) -> Seq<bool> {
        bits::input_bits(self.pending.bytes()) + bits::buffered_bits(self.bit_buffer, self.bits_valid)
    }

    #[verifier::prophetic]
    // RFC mapping: DEFLATE (RFC 1951), section 3.1.1 (packing bits into bytes).
    // Internal frame condition: preserves pending-buffer address, capacity, ownership, release
    // state, and output offset.
    pub(crate) open spec fn same_storage(&self, before: &Self) -> bool {
        self.pending.pointer_spec() == before.pending.pointer_spec()
            && self.pending.capacity_spec() == before.pending.capacity_spec()
            && self.pending.owns_storage() == before.pending.owns_storage()
            && self.pending.released() == before.pending.released()
            && self.pending.out_spec() == before.pending.out_spec()
    }
}
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl<'a> BitWriter<'a> {
    #[cfg_attr(verus_keep_ghost, verus_spec(
            requires old(self).valid(),
                range.start <= range.end <= window.len(), range.end - range.start <= 65535,
                old(self).pending.out_spec() as int + old(self).pending.pending_spec()
                    + (old(self).bits_valid as int + 10) / 8 + 4 + range.end - range.start
                    <= old(self).pending.capacity_spec(),
            ensures final(self).valid(), final(self).same_storage(old(self)),
                final(self).pending.pending_spec() == old(self).pending.pending_spec()
                    + (old(self).bits_valid as int + 10) / 8 + 4 + range.end - range.start,
                final(self).bit_buffer == 0, final(self).bits_valid == 0,
                1 <= final(self).bits_used <= 8,
                exists|emitted: Seq<u8>, body: Seq<u8>| #[trigger] crate::stored_block_specs::body(
                        body, window@.subrange(range.start as int, range.end as int))
                    && crate::stored_start_specs::outcome(bits::input_bits(body), 0)
                        == crate::stored_start::StoredOutcome::Length((range.end - range.start) as usize)
                    && crate::stored_length_specs::decode(
                        (body[0] as u32) | (body[1] as u32) << 8
                            | (body[2] as u32) << 16 | (body[3] as u32) << 24) == Some((range.end - range.start) as usize)
                    && emitted.len() == final(self).pending.pending_spec() as int - old(self).pending.pending_spec() as int
                    && final(self).pending.bytes() == old(self).pending.bytes() + emitted
                    && #[trigger] bits::input_bits(emitted)
                        == bits::octet_padded(bits::buffered_bits(old(self).bit_buffer, old(self).bits_valid)
                            + crate::block_header_specs::bits(BlockType::StoredBlock, last))
                            + bits::input_bits(body),
                forall|i: int| 0 <= i < old(self).pending.capacity_spec()
                    && (i < old(self).pending.out_spec() as int + old(self).pending.pending_spec()
                        || old(self).pending.out_spec() as int + final(self).pending.pending_spec() <= i) ==>
                    #[trigger] final(self).pending.contents()[i] == old(self).pending.contents()[i],
    ))]
    pub(crate) fn emit_stored_frame(
        &mut self,
        window: &[u8],
        range: core::ops::Range<usize>,
        last: bool,
    ) {
        self.pending.emit_stored_frame(
            &mut self.bit_buffer,
            &mut self.bits_valid,
            &mut self.bits_used,
            window,
            range,
            last,
            #[cfg(feature = "ZLIB_DEBUG")]
            &mut self.compressed_len,
            #[cfg(feature = "ZLIB_DEBUG")]
            &mut self.bits_sent,
        );
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(),
            old(self).pending.out_spec() as int + old(self).pending.pending_spec()
                + (old(self).bits_valid as int + 10) / 8 + 4
                <= old(self).pending.capacity_spec(),
        ensures final(self).valid(), final(self).same_storage(old(self)),
            final(self).pending.pending_spec() == old(self).pending.pending_spec()
                + (old(self).bits_valid as int + 10) / 8 + 4,
            final(self).bit_buffer == 0, final(self).bits_valid == 0,
            1 <= final(self).bits_used <= 8,
            exists|wire: Seq<u8>| #[trigger] crate::stored_block_specs::direct_header(
                    wire, bits::buffered_bits(old(self).bit_buffer, old(self).bits_valid),
                    last, length as nat)
                && final(self).pending.bytes() == old(self).pending.bytes() + wire,
            forall|i: int| 0 <= i < old(self).pending.capacity_spec()
                && (i < old(self).pending.out_spec() as int + old(self).pending.pending_spec()
                    || old(self).pending.out_spec() as int + final(self).pending.pending_spec() <= i) ==>
                #[trigger] final(self).pending.contents()[i] == old(self).pending.contents()[i],
    ))]
    pub(crate) fn emit_stored_direct_header(&mut self, length: u16, last: bool) {
        #[cfg(verus_keep_ghost)]
        proof! { self.pending.release_frame(); }
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost before = self.pending.bytes();
            let ghost incoming = bits::buffered_bits(self.bit_buffer, self.bits_valid);
            let ghost prefix;
        }
        let empty: &[u8] = &[];
        #[cfg(verus_keep_ghost)]
        proof! { assert(empty@.subrange(0, 0) =~= Seq::<u8>::empty()); }
        self.emit_stored_frame(empty, 0..0, last);
        #[cfg(verus_keep_ghost)]
        proof! {
            self.pending.release_frame();
            let frame = choose|emitted: Seq<u8>, body: Seq<u8>|
                #[trigger] crate::stored_block_specs::body(body, Seq::<u8>::empty())
                    && self.pending.bytes() == before + emitted
                    && #[trigger] bits::input_bits(emitted)
                        == bits::octet_padded(incoming
                            + crate::block_header_specs::bits(BlockType::StoredBlock, last))
                            + bits::input_bits(body);
            crate::stored_block_proofs::empty_frame_prefix(frame.0, frame.1, incoming, last);
            prefix = frame.0.take(frame.0.len() - 4);
            assert(self.pending.bytes().take(self.pending.pending_spec() - 4)
                =~= before + prefix);
        }
        self.pending.rewind(4);
        let (first, second) = super::stored_block::lengths(length);
        self.pending.extend(&first);
        self.pending.extend(&second);
        #[cfg(verus_keep_ghost)]
        proof! {
            let wire = prefix + first@ + second@;
            assert(wire.take(wire.len() - 4) =~= prefix);
            assert(wire.subrange(wire.len() - 4, wire.len() - 2) =~= first@);
            assert(wire.skip(wire.len() - 2) =~= second@);
            assert(crate::stored_block_specs::direct_header(wire, incoming, last, length as nat));
            assert(self.pending.bytes() =~= before + wire);
        }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(),
            records::valid_records(records::records(bytes@, bytes@.len())),
            old(self).pending.out_spec() as int + old(self).pending.pending_spec()
                + 8 * ((old(self).bits_valid as int
                    + records::fixed_record_sum(records::records(bytes@, bytes@.len())) + 10) / 64)
                <= old(self).pending.capacity_spec(),
        ensures final(self).valid(), final(self).same_storage(old(self)),
            final(self).bits_used == old(self).bits_used,
            final(self).bits_valid < 64,
            final(self).pending.pending_spec() == old(self).pending.pending_spec()
                + 8 * ((old(self).bits_valid as int
                    + records::fixed_record_sum(records::records(bytes@, bytes@.len())) + 10) / 64),
            final(self).bits_valid as int == (old(self).bits_valid as int
                + records::fixed_record_sum(records::records(bytes@, bytes@.len())) + 10) % 64,
            exists|emitted: Seq<u8>, fields: Seq<(u64, u8)>|
                #[trigger] records::fixed_record_fields(records::records(bytes@, bytes@.len()), fields)
                && (forall|input: Seq<u8>, origin: nat, position: nat|
                    #[trigger] token_history::prefix(input, origin, records::records(bytes@, bytes@.len()), position) ==>
                        decoded::payload(fixed::literal_lengths(), fixed::distance_lengths(),
                            records::field_bits(fields)
                                + bits::buffered_bits(crate::encoder_fixed_specs::literal(256).a as u64, 7),
                            input.take(origin as int), input.take(position as int)))
                && emitted.len() == final(self).pending.pending_spec() as int - old(self).pending.pending_spec() as int
                && final(self).pending.bytes() == old(self).pending.bytes() + emitted
                && #[trigger] bits::input_bits(emitted)
                    + bits::buffered_bits(final(self).bit_buffer, final(self).bits_valid)
                    == bits::buffered_bits(old(self).bit_buffer, old(self).bits_valid)
                        + crate::block_header_specs::bits(BlockType::StaticTrees, last)
                        + records::field_bits(fields)
                        + bits::buffered_bits(crate::encoder_fixed_specs::literal(256).a as u64, 7),
            forall|i: int| 0 <= i < old(self).pending.capacity_spec()
                && (i < old(self).pending.out_spec() as int + old(self).pending.pending_spec()
                    || old(self).pending.out_spec() as int + final(self).pending.pending_spec() <= i) ==>
                #[trigger] final(self).pending.contents()[i] == old(self).pending.contents()[i],
    ))]
    pub(crate) fn emit_fixed_frame(&mut self, bytes: &[u8], last: bool) {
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
        self.pending.emit_fixed_frame(
            &mut self.bit_buffer,
            &mut self.bits_valid,
            bytes,
            last,
            #[cfg(feature = "ZLIB_DEBUG")]
            &mut self.bits_sent,
        );
        self.trace_end_block(false);
    }

    #[allow(clippy::too_many_arguments)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(),
            header::ready(literal@, distance@, codes@, lcodes as nat, dcodes as nat, blcodes as nat),
            payload::table_ready(literal@, lcodes as nat), payload::table_ready(distance@, dcodes as nat),
            payload::records_domain(lcodes as nat, dcodes as nat, records::records(bytes@, bytes@.len())),
            records::dynamic_records_ready(literal@, distance@, records::records(bytes@, bytes@.len())),
            words::node_ready(literal@[256]),
            exists|schedules: (Seq<int>, Seq<int>)| #[trigger] cursor::complete_pair(
                runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat), schedules)
                && runs::coded_tokens_ready(codes@, cursor::pair_tokens(
                    runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat), schedules))
                && old(self).pending.out_spec() as int + old(self).pending.pending_spec()
                    + 8 * ((old(self).bits_valid as int + 3
                        + dynamic_model::cost(literal@, distance@, codes@, blcodes as nat,
                            runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat),
                            schedules, records::records(bytes@, bytes@.len()))) / 64)
                    <= old(self).pending.capacity_spec(),
        ensures final(self).valid(), final(self).same_storage(old(self)),
            final(self).bits_used == old(self).bits_used, final(self).bits_valid < 64,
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
                && final(self).pending.pending_spec() as int == old(self).pending.pending_spec() as int
                    + 8 * ((old(self).bits_valid as int + 3
                        + dynamic_model::cost(literal@, distance@, codes@, blcodes as nat,
                            runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat),
                            schedules, records::records(bytes@, bytes@.len()))) / 64)
                && final(self).bits_valid as int == (old(self).bits_valid as int + 3
                    + dynamic_model::cost(literal@, distance@, codes@, blcodes as nat,
                        runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat),
                        schedules, records::records(bytes@, bytes@.len()))) % 64
                && emitted.len() == final(self).pending.pending_spec() as int - old(self).pending.pending_spec() as int
                && final(self).pending.bytes() == old(self).pending.bytes() + emitted
                && #[trigger] bits::input_bits(emitted)
                    + bits::buffered_bits(final(self).bit_buffer, final(self).bits_valid)
                    == bits::buffered_bits(old(self).bit_buffer, old(self).bits_valid)
                        + crate::block_header_specs::bits(BlockType::DynamicTrees, last)
                        + header::wire_bits(codes@, lcodes as nat, dcodes as nat, blcodes as nat,
                            runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat), schedules)
                        + records::field_bits(fields) + payload::codeword(tree::lengths(literal@, lcodes as nat), 256),
            forall|i: int| 0 <= i < old(self).pending.capacity_spec()
                && (i < old(self).pending.out_spec() as int + old(self).pending.pending_spec()
                    || old(self).pending.out_spec() as int + final(self).pending.pending_spec() <= i) ==>
                #[trigger] final(self).pending.contents()[i] == old(self).pending.contents()[i],
    ))]
    pub(crate) fn emit_dynamic_frame(
        &mut self,
        bytes: &[u8],
        literal: &[Value],
        distance: &[Value],
        codes: &[Value],
        lcodes: usize,
        dcodes: usize,
        blcodes: usize,
        last: bool,
    ) {
        #[cfg(verus_keep_ghost)]
        verus_exec_expr!({
            hide(header::ready);
            hide(header::wire_bits);
            hide(dynamic_model::cost);
            hide(payload::table_ready);
            hide(payload::records_domain);
            hide(payload::fields);
            hide(payload::codeword);
            hide(decoded::payload);
            hide(token_history::prefix);
            hide(records::dynamic_records_ready);
            hide(records::field_bits);
            hide(records::records);
            hide(cursor::complete);
            hide(cursor::tokens);
            hide(cursor::pair_tokens);
            hide(runs::coded_tokens_ready);
            hide(runs::lengths);
            hide(tree::lengths);
            hide(bits::input_bits);
            hide(bits::buffered_bits);
        });
        self.pending.emit_dynamic_frame(
            &mut self.bit_buffer,
            &mut self.bits_valid,
            bytes,
            literal,
            distance,
            codes,
            lcodes,
            dcodes,
            blcodes,
            last,
            #[cfg(feature = "ZLIB_DEBUG")]
            &mut self.bits_sent,
        );
        self.trace_end_block(false);
    }

    /// Send one empty static block to give enough lookahead for inflate.
    /// This takes 10 bits, of which 7 may remain in the bit buffer.
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(),
            old(self).pending.out_spec() as int + old(self).pending.pending_spec()
                + (old(self).bits_valid as int + 10) / 8
                <= old(self).pending.capacity_spec(),
        ensures final(self).valid(), final(self).same_storage(old(self)),
            final(self).bits_used == old(self).bits_used,
            final(self).stream_bits() == old(self).stream_bits()
                + crate::block_header_specs::bits(BlockType::StaticTrees, false)
                + bits::buffered_bits(0, 7),
            final(self).bits_valid as int == (old(self).bits_valid as int + 10) % 8,
            final(self).pending.pending_spec() == old(self).pending.pending_spec()
                + (old(self).bits_valid as int + 10) / 8,
    ))]
    pub(crate) fn align(&mut self) {
        #[cfg(verus_keep_ghost)]
        proof! {
            crate::encoder_match_word_proofs::fixed_literal_ready(256);
            assert(crate::encoder_fixed_specs::literal(256) == Value { a: 0, b: 7 }) by (compute);
        }
        self.emit_tree(BlockType::StaticTrees, false);
        self.emit_end_block(&STATIC_LTREE, false);
        self.flush_bits();
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(), code < tree.len(), words::node_ready(tree@[code as int]),
            old(self).bits_valid as int + tree@[code as int].b >= 64 ==>
                old(self).pending.out_spec() as int + old(self).pending.pending_spec() + 8
                    <= old(self).pending.capacity_spec(),
        ensures final(self).valid(), final(self).same_storage(old(self)),
            final(self).bits_used == old(self).bits_used,
            final(self).stream_bits() == old(self).stream_bits()
                + bits::buffered_bits(tree@[code as int].a as u64, tree@[code as int].b as u8),
            final(self).pending.pending_spec() == old(self).pending.pending_spec()
                + if old(self).bits_valid as int + tree@[code as int].b >= 64 { 8int } else { 0int },
            final(self).bits_valid as int == (old(self).bits_valid as int + tree@[code as int].b) % 64,
    ))]
    pub(crate) fn send_code(&mut self, code: usize, tree: &[Value]) {
        let node = tree[code];
        self.send_bits(node.code() as u64, node.len() as u8)
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(),
            old(self).bits_valid as int + 3 >= 64 ==>
                old(self).pending.out_spec() as int + old(self).pending.pending_spec() + 8
                    <= old(self).pending.capacity_spec(),
        ensures final(self).valid(), final(self).same_storage(old(self)),
            final(self).bits_used == old(self).bits_used,
            final(self).stream_bits() == old(self).stream_bits()
                + crate::block_header_specs::bits(block_type, is_last_block),
            final(self).pending.pending_spec() == old(self).pending.pending_spec()
                + if old(self).bits_valid as int + 3 >= 64 { 8int } else { 0int },
            final(self).bits_valid as int == (old(self).bits_valid as int + 3) % 64,
    ))]
    pub(crate) fn emit_tree(&mut self, block_type: BlockType, is_last_block: bool) {
        let header_bits = block_header::encode(block_type, is_last_block);
        self.send_bits(header_bits, 3);
        trace!("\n--- Emit Tree: Last: {}\n", is_last_block as u8);
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(), ltree.len() > 256, words::node_ready(ltree@[256]),
            old(self).pending.out_spec() as int + old(self).pending.pending_spec()
                + (if is_last_block { (old(self).bits_valid as int + ltree@[256].b + 7) / 8 }
                    else if old(self).bits_valid as int + ltree@[256].b >= 64 { 8int } else { 0int })
                <= old(self).pending.capacity_spec(),
        ensures final(self).valid(), final(self).same_storage(old(self)),
            final(self).stream_bits() == if is_last_block {
                bits::octet_padded(old(self).stream_bits()
                    + bits::buffered_bits(ltree@[256].a as u64, ltree@[256].b as u8))
            } else {
                old(self).stream_bits() + bits::buffered_bits(ltree@[256].a as u64, ltree@[256].b as u8)
            },
            is_last_block ==> final(self).bit_buffer == 0 && final(self).bits_valid == 0,
            !is_last_block ==> final(self).bits_used == old(self).bits_used,
    ))]
    pub(crate) fn emit_end_block_and_align(&mut self, ltree: &[Value], is_last_block: bool) {
        self.emit_end_block(ltree, is_last_block);
        if is_last_block {
            self.emit_align();
        }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(), ltree.len() > 256, words::node_ready(ltree@[256]),
            old(self).bits_valid as int + ltree@[256].b >= 64 ==>
                old(self).pending.out_spec() as int + old(self).pending.pending_spec() + 8
                    <= old(self).pending.capacity_spec(),
        ensures final(self).valid(), final(self).same_storage(old(self)),
            final(self).bits_used == old(self).bits_used,
            final(self).stream_bits() == old(self).stream_bits()
                + bits::buffered_bits(ltree@[256].a as u64, ltree@[256].b as u8),
            final(self).pending.pending_spec() == old(self).pending.pending_spec()
                + if old(self).bits_valid as int + ltree@[256].b >= 64 { 8int } else { 0int },
            final(self).bits_valid as int == (old(self).bits_valid as int + ltree@[256].b) % 64,
    ))]
    pub(crate) fn emit_end_block(&mut self, ltree: &[Value], _is_last_block: bool) {
        const END_BLOCK: usize = 256;
        self.send_code(END_BLOCK, ltree);
        self.trace_end_block(_is_last_block);
    }

    pub(crate) fn trace_end_block(&self, _is_last_block: bool) {
        trace!(
            "\n+++ Emit End Block: Last: {} Pending: {} Total Out: {}\n",
            _is_last_block as u8,
            self.pending.pending().len(),
            "<unknown>"
        );
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).valid(), (c as usize) < ltree.len(), words::node_ready(ltree@[c as int]),
            old(self).bits_valid as int + ltree@[c as int].b >= 64 ==>
                old(self).pending.out_spec() as int + old(self).pending.pending_spec() + 8
                    <= old(self).pending.capacity_spec(),
        ensures final(self).valid(), final(self).same_storage(old(self)),
            final(self).bits_used == old(self).bits_used, result == ltree@[c as int].b,
            final(self).stream_bits() == old(self).stream_bits()
                + bits::buffered_bits(ltree@[c as int].a as u64, ltree@[c as int].b as u8),
            final(self).pending.pending_spec() == old(self).pending.pending_spec()
                + if old(self).bits_valid as int + ltree@[c as int].b >= 64 { 8int } else { 0int },
            final(self).bits_valid as int == (old(self).bits_valid as int + ltree@[c as int].b) % 64,
    ))]
    pub(crate) fn emit_lit(&mut self, ltree: &[Value], c: u8) -> u16 {
        self.send_code(c as usize, ltree);
        self.trace_literal(c);
        ltree[c as usize].len()
    }

    fn trace_literal(&self, _c: u8) {
        #[cfg(feature = "ZLIB_DEBUG")]
        if let Some(c) = char::from_u32(_c as u32) {
            if super::isgraph(c as u8) {
                trace!(" '{}' ", c);
            }
        }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).valid(), 1 <= dist <= 32768,
            old(self).bits_valid as int + words::fixed_match_size(lc, dist) >= 64 ==>
                old(self).pending.out_spec() as int + old(self).pending.pending_spec() + 8
                    <= old(self).pending.capacity_spec(),
        ensures final(self).valid(), final(self).same_storage(old(self)),
            final(self).bits_used == old(self).bits_used,
            result == words::fixed_match_size(lc, dist), result <= 31,
            final(self).pending.pending_spec() == old(self).pending.pending_spec()
                + if old(self).bits_valid as int + result >= 64 { 8int } else { 0int },
            final(self).bits_valid as int == (old(self).bits_valid as int + result) % 64,
            exists|encoded: u64| #[trigger] words::fixed_match_fields(lc, dist, encoded, result as nat)
                && final(self).stream_bits() == old(self).stream_bits() + bits::buffered_bits(encoded, result as u8),
    ))]
    pub(crate) fn emit_dist_static(&mut self, lc: u8, dist: u16) -> usize {
        let (match_bits, match_bits_len) = match_words::fixed_matched(lc, dist);
        self.send_bits(match_bits, match_bits_len as u8);
        match_bits_len
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires pending.valid(),
        ensures result.valid(), result.pending == pending,
            result.bit_buffer == 0, result.bits_valid == 0, result.bits_used == 0,
            result.stream_bits() == bits::input_bits(pending.bytes()),
    ))]
    pub(crate) fn from_pending(pending: Pending<'a>) -> Self {
        #[cfg(verus_keep_ghost)]
        proof! { crate::bit_flush_proofs::zero_clean(); }
        Self {
            pending,
            bit_buffer: 0,
            bits_valid: 0,
            bits_used: 0,

            #[cfg(feature = "ZLIB_DEBUG")]
            compressed_len: 0,
            #[cfg(feature = "ZLIB_DEBUG")]
            bits_sent: 0,
        }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(),
        ensures result.valid(), result == self.pending,
    ))]
    #[cfg_attr(
        not(any(test, verus_keep_ghost)),
        expect(dead_code, reason = "Awaiting native State ownership integration")
    )]
    pub(crate) fn into_pending(self) -> Pending<'a> {
        self.pending
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(),
            old(self).pending.out_spec() as int + old(self).pending.pending_spec()
                + old(self).bits_valid as int / 8 <= old(self).pending.capacity_spec(),
        ensures final(self).valid(), final(self).same_storage(old(self)),
            final(self).stream_bits() == old(self).stream_bits(),
            final(self).pending.pending_spec() == old(self).pending.pending_spec()
                + old(self).bits_valid as int / 8,
            final(self).bits_valid == old(self).bits_valid % 8,
            final(self).bits_used == old(self).bits_used,
    ))]
    pub(crate) fn flush_bits(&mut self) {
        debug_assert!(self.bits_valid <= 64);
        self.pending
            .flush_bits(&mut self.bit_buffer, &mut self.bits_valid);
    }

    /// # Safety
    ///
    /// When output is available, `next` must point to that many exclusively
    /// writable bytes, disjoint from pending storage.
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).valid(),
            old(self).pending.out_spec() as int + old(self).pending.pending_spec()
                + old(self).bits_valid as int / 8 <= old(self).pending.capacity_spec(),
            start@ <= permission@.len(),
            *old(available) > 0 ==> permission@.matches_range(
                *old(next), start@, *old(available) as nat),
            *old(total) as int + vstd::math::min(
                old(self).pending.pending_spec() as int + old(self).bits_valid as int / 8,
                *old(available) as int) <= core::ffi::c_ulong::MAX,
        ensures final(self).valid(),
            result as int == vstd::math::min(
                old(self).pending.pending_spec() as int + old(self).bits_valid as int / 8,
                *old(available) as int),
            final(self).bits_valid == old(self).bits_valid % 8,
            final(self).bits_used == old(self).bits_used,
            final(self).pending.pending_spec() == old(self).pending.pending_spec() as int
                + old(self).bits_valid as int / 8 - result,
            final(self).pending.out_spec() == if result == 0 { old(self).pending.out_spec() as int }
                else if final(self).pending.pending_spec() == 0 { 0int }
                else { old(self).pending.out_spec() as int + result },
            final(self).pending.pointer_spec() == old(self).pending.pointer_spec(),
            final(self).pending.capacity_spec() == old(self).pending.capacity_spec(),
            final(self).pending.owns_storage() == old(self).pending.owns_storage(),
            final(self).pending.released() == old(self).pending.released(),
            *final(total) == *old(total) as int + result,
            *final(available) == *old(available) as int - result,
            (*final(next)).addr() == ((*old(next)).addr() as int + result)
                % (usize::MAX as int + 1),
            (*final(next))@.provenance == (*old(next))@.provenance,
            mut_ref_future(permission@).ptr() == permission@.ptr(),
            mut_ref_future(permission@).len() == permission@.len(),
            result == 0 ==> final(self).stream_bits() == old(self).stream_bits(),
            result > 0 ==> mut_ref_future(permission@).matches_range(
                    *old(next), start@, result as nat)
                && mut_ref_future(permission@).initialized(start@, result as nat)
                && bits::input_bits(mut_ref_future(permission@).values(start@, result as nat))
                    + final(self).stream_bits() == old(self).stream_bits(),
            forall|i: int| 0 <= i < permission@.len()
                && !(start@ <= i < start@ + result) ==>
                #[trigger] mut_ref_future(permission@).view().contents[i]
                    == permission@.view().contents[i],
    ))]
    pub(crate) unsafe fn flush_to_raw_output(
        &mut self,
        next: &mut *mut u8,
        total: &mut core::ffi::c_ulong,
        available: &mut core::ffi::c_uint,
        #[cfg(verus_keep_ghost)] start: Ghost<nat>,
        #[cfg(verus_keep_ghost)] permission: Tracked<&mut PointsToSlice<u8>>,
    ) -> usize {
        self.flush_bits();
        let pending = self.pending.pending();
        let len = core::cmp::min(pending.len(), *available as usize);
        if len == 0 {
            #[cfg(verus_keep_ghost)]
            proof! {
                vstd::arithmetic::div_mod::lemma_small_mod(
                    (*next).addr() as nat, usize::MAX as nat + 1);
            }
            return 0;
        }
        trace!("\n[FLUSH {len} bytes]");
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost flushed = self.pending.bytes();
        }
        unsafe {
            self.pending.flush_to_raw_output(
                next,
                total,
                available,
                len,
                #[cfg(verus_keep_ghost)]
                start,
                #[cfg(verus_keep_ghost)]
                permission,
            );
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(flushed.take(len as int) + flushed.skip(len as int) =~= flushed);
            crate::encoder_symbol_proofs::input_bits_concat(
                flushed.take(len as int), flushed.skip(len as int));
            assert((bits::input_bits(flushed.take(len as int))
                + bits::input_bits(flushed.skip(len as int)))
                + bits::buffered_bits(self.bit_buffer, self.bits_valid)
                =~= bits::input_bits(flushed.take(len as int)) + self.stream_bits());
        }
        len
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(),
            old(self).pending.out_spec() as int + old(self).pending.pending_spec()
                + (old(self).bits_valid as int + 7) / 8 <= old(self).pending.capacity_spec(),
        ensures final(self).valid(), final(self).same_storage(old(self)),
            final(self).stream_bits() == bits::octet_padded(old(self).stream_bits()),
            final(self).pending.pending_spec() == old(self).pending.pending_spec()
                + (old(self).bits_valid as int + 7) / 8,
            final(self).bit_buffer == 0, final(self).bits_valid == 0,
            1 <= final(self).bits_used <= 8,
            final(self).bits_used as int == if old(self).bits_valid == 0 { 8 }
                else { (old(self).bits_valid as int - 1) % 8 + 1 },
            forall|i: int| 0 <= i < old(self).pending.capacity_spec()
                && (i < old(self).pending.out_spec() as int + old(self).pending.pending_spec()
                    || old(self).pending.out_spec() as int + final(self).pending.pending_spec() <= i) ==>
                #[trigger] final(self).pending.contents()[i] == old(self).pending.contents()[i],
    ))]
    pub(crate) fn emit_align(&mut self) {
        debug_assert!(self.bits_valid <= 64);
        self.pending.align_bits(
            &mut self.bit_buffer,
            &mut self.bits_valid,
            &mut self.bits_used,
        );

        self.sent_bits_align();
    }

    fn send_bits_trace(&self, _value: u64, _len: u8) {
        trace!(" l {:>2} v {:>4x} ", _len, _value);
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        ensures final(self).pending == old(self).pending,
            final(self).bit_buffer == old(self).bit_buffer,
            final(self).bits_valid == old(self).bits_valid,
            final(self).bits_used == old(self).bits_used,
    ))]
    pub(crate) fn sent_bits_add(&mut self, _len: usize) {
        #[cfg(feature = "ZLIB_DEBUG")]
        {
            self.bits_sent += _len;
        }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        ensures final(self).pending == old(self).pending,
            final(self).bit_buffer == old(self).bit_buffer,
            final(self).bits_valid == old(self).bits_valid,
            final(self).bits_used == old(self).bits_used,
    ))]
    pub(super) fn cmpr_bits_add(&mut self, _len: usize) {
        #[cfg(feature = "ZLIB_DEBUG")]
        {
            self.compressed_len += _len;
        }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        ensures final(self).pending == old(self).pending,
            final(self).bit_buffer == old(self).bit_buffer,
            final(self).bits_valid == old(self).bits_valid,
            final(self).bits_used == old(self).bits_used,
    ))]
    pub(crate) fn sent_bits_align(&mut self) {
        #[cfg(feature = "ZLIB_DEBUG")]
        {
            self.bits_sent = self.bits_sent.next_multiple_of(8);
        }
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(), len <= 64,
            bits::cached_suffix(val, len, Seq::<bool>::empty()),
            old(self).bits_valid as int + len as int >= 64 ==>
                old(self).pending.out_spec() as int + old(self).pending.pending_spec() + 8
                    <= old(self).pending.capacity_spec(),
        ensures final(self).valid(), final(self).same_storage(old(self)),
            final(self).stream_bits() == old(self).stream_bits() + bits::buffered_bits(val, len),
            final(self).pending.pending_spec() == old(self).pending.pending_spec()
                + if old(self).bits_valid as int + len as int >= 64 { 8int } else { 0int },
            final(self).bits_valid as int == old(self).bits_valid as int + len as int
                - if old(self).bits_valid as int + len as int >= 64 { 64int } else { 0int },
            final(self).bits_used == old(self).bits_used,
    ))]
    pub(crate) fn send_bits(&mut self, val: u64, len: u8) {
        debug_assert!(len <= 64);
        debug_assert!(self.bits_valid <= 64);

        self.send_bits_trace(val, len);
        self.sent_bits_add(len as usize);

        self.pending
            .send_bits(&mut self.bit_buffer, &mut self.bits_valid, val, len);
    }
}
