#[cfg(not(verus_keep_ghost))]
use crate::deflate::{
    bit_flush, bit_send, dynamic_frame, fixed_frame, pending_state, pending_storage, stored_frame,
    Value,
};
use crate::weak_slice::WeakSliceMut;
#[cfg(verus_keep_ghost)]
use crate::{
    bit_flush, bit_send, bit_specs as bits, crc_word_specs as octets, dynamic_frame,
    encoder_dynamic_stream_specs as dynamic_model, encoder_header_stream_specs as header,
    encoder_history_specs as token_history, encoder_match_word_specs as words,
    encoder_payload_specs as payload, encoder_symbol_specs as records,
    encoder_tree_cursor_specs as cursor, encoder_tree_run_specs as runs,
    encoder_tree_specs as tree, fixed_frame, fixed_tree_specs as fixed,
    payload_history_specs as decoded, pending_state, pending_storage, stored_frame,
    weak_slice::StoragePermission, Value,
};
#[cfg(not(verus_keep_ghost))]
use core::slice::{
    from_raw_parts as slice_ref, from_raw_parts as slice_uninit_ref,
    from_raw_parts_mut as slice_uninit_mut,
};
use core::{marker::PhantomData, mem::MaybeUninit};
#[cfg(verus_keep_ghost)]
use vstd::{prelude::*, raw_ptr::MemContents, raw_slice::*};

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub struct Pending<'a> {
    pub(super) buf: WeakSliceMut<'a, MaybeUninit<u8>>,
    pub(super) out: usize,
    pub(crate) pending: usize,
    _marker: PhantomData<&'a mut [u8]>,
    #[cfg(verus_keep_ghost)]
    permission: Tracked<StoragePermission<'a, u8>>,
}

#[cfg(verus_keep_ghost)]
verus! {
impl<'a> Pending<'a> {
    // RFC mapping: DEFLATE (RFC 1951), section 3.1.1 (packed output bytes). No RFC buffer-ownership
    // requirement.
    // Internal invariant: pending byte range fits initialized storage with the required permission.
    pub closed spec fn valid(&self) -> bool {
        crate::pending_specs::valid(self.out, self.pending, self.buf.length())
            && self.permission@.current().matches_range(self.buf.pointer() as *mut u8,
                0, self.buf.length() as nat)
            && self.permission@.current().len() == self.buf.length()
            && self.permission@.current().initialized(self.out as nat, self.pending as nat)
    }
    // RFC mapping: DEFLATE (RFC 1951), section 3.1.1 (packed output bytes). No RFC buffer-ownership
    // requirement.
    // Internal model of pending-buffer capacity.
    pub closed spec fn capacity_spec(&self) -> usize { self.buf.length() }
    // RFC mapping: DEFLATE (RFC 1951), section 3.1.1 (packed output bytes). No RFC buffer-ownership
    // requirement.
    // Internal offset of the first pending output byte.
    pub closed spec fn out_spec(&self) -> usize { self.out }
    // RFC mapping: DEFLATE (RFC 1951), section 3.1.1 (packed output bytes). No RFC buffer-ownership
    // requirement.
    // Internal count of pending output bytes.
    pub closed spec fn pending_spec(&self) -> usize { self.pending }
    // RFC mapping: DEFLATE (RFC 1951), section 3.1.1 (packed output bytes). No RFC buffer-ownership
    // requirement.
    // Internal model of the pending-buffer address.
    pub closed spec fn pointer_spec(&self) -> *mut u8 { self.buf.pointer() as *mut u8 }
    // RFC mapping: DEFLATE (RFC 1951), section 3.1.1 (packed output bytes). No RFC buffer-ownership
    // requirement.
    // Internal permission view of all pending-buffer memory cells.
    pub closed spec fn contents(&self) -> Seq<MemContents<u8>> {
        self.permission@.current().view().contents
    }
    // RFC mapping: DEFLATE (RFC 1951), section 3.1.1 (packed output bytes). No RFC buffer-ownership
    // requirement.
    // Models the initialized output bytes that remain pending.
    pub closed spec fn bytes(&self) -> Seq<u8> {
        self.permission@.current().values(self.out as nat, self.pending as nat)
    }
    // RFC mapping: DEFLATE (RFC 1951), section 3.1.1 (packed output bytes). No RFC buffer-ownership
    // requirement.
    // Internal distinction between owned and borrowed pending storage.
    pub closed spec fn owns_storage(&self) -> bool { self.permission@.owned() }
    #[verifier::prophetic]
    // RFC mapping: DEFLATE (RFC 1951), section 3.1.1 (packed output bytes). No RFC buffer-ownership
    // requirement.
    // Internal permission returned for borrowed storage on release, or no borrowed permission for
    // owned storage.
    pub closed spec fn released(&self) -> Option<SliceData<u8>> {
        self.permission@.released()
    }
    pub proof fn release_frame(&self)
        requires self.valid(),
        ensures self.contents().len() == self.capacity_spec(),
            self.out_spec() as int + self.pending_spec() <= self.capacity_spec(),
            self.bytes().len() == self.pending_spec(),
            forall|i: int| 0 <= i < self.pending_spec() ==>
                #[trigger] self.contents()[self.out_spec() as int + i] == MemContents::Init(self.bytes()[i]),
            has_resolved(*self) && self.released().is_some()
                ==> self.released().unwrap().contents == self.contents(),
            has_resolved(*self) && self.released().is_some()
                ==> self.released().unwrap().ptr == self.pointer_spec(),
    {
        self.permission@.release_frame();
        assert(has_resolved(*self) ==> has_resolved(self.permission@));
        assert forall|i: int| 0 <= i < self.pending_spec() implies
            #[trigger] self.contents()[self.out_spec() as int + i] == MemContents::Init(self.bytes()[i]) by {
            assert(self.permission@.current().view().contents[self.out as int + i].is_init());
        }
    }
}
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl<'a> Pending<'a> {
    #[allow(clippy::too_many_arguments)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(),
            header::ready(literal@, distance@, codes@, lcodes as nat, dcodes as nat, blcodes as nat),
            payload::table_ready(literal@, lcodes as nat), payload::table_ready(distance@, dcodes as nat),
            payload::records_domain(lcodes as nat, dcodes as nat, records::records(bytes@, bytes@.len())),
            records::dynamic_records_ready(literal@, distance@, records::records(bytes@, bytes@.len())),
            words::node_ready(literal@[256]), *old(count) <= 64,
            bits::cached_suffix(*old(word), *old(count), Seq::<bool>::empty()),
            exists|schedules: (Seq<int>, Seq<int>)| #[trigger] cursor::complete_pair(
                runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat), schedules)
                && runs::coded_tokens_ready(codes@, cursor::pair_tokens(
                    runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat), schedules))
                && old(self).out_spec() as int + old(self).pending_spec() + 8 * ((*old(count) as int + 3
                    + dynamic_model::cost(literal@, distance@, codes@, blcodes as nat,
                        runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat),
                        schedules, records::records(bytes@, bytes@.len()))) / 64) <= old(self).capacity_spec(),
        ensures final(self).valid(), final(self).out_spec() == old(self).out_spec(),
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).released() == old(self).released(),
            final(self).owns_storage() == old(self).owns_storage(),
            *final(count) < 64,
            bits::cached_suffix(*final(word), *final(count), Seq::<bool>::empty()),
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
                && final(self).pending_spec() as int == old(self).pending_spec() as int + 8 * ((*old(count) as int + 3
                    + dynamic_model::cost(literal@, distance@, codes@, blcodes as nat,
                        runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat),
                        schedules, records::records(bytes@, bytes@.len()))) / 64)
                && *final(count) as int == (*old(count) as int + 3
                    + dynamic_model::cost(literal@, distance@, codes@, blcodes as nat,
                        runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat),
                        schedules, records::records(bytes@, bytes@.len()))) % 64
                && emitted.len() == final(self).pending_spec() as int - old(self).pending_spec() as int
                && final(self).bytes() == old(self).bytes() + emitted
                && #[trigger] bits::input_bits(emitted) + bits::buffered_bits(*final(word), *final(count))
                    == bits::buffered_bits(*old(word), *old(count))
                        + crate::block_header_specs::bits(crate::block_header::BlockType::DynamicTrees, last)
                        + header::wire_bits(codes@, lcodes as nat, dcodes as nat, blcodes as nat,
                            runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat), schedules)
                        + records::field_bits(fields) + payload::codeword(tree::lengths(literal@, lcodes as nat), 256),
            forall|i: int| 0 <= i < old(self).capacity_spec()
                && (i < old(self).out_spec() as int + old(self).pending_spec()
                    || old(self).out_spec() as int + final(self).pending_spec() <= i) ==>
                #[trigger] final(self).contents()[i] == old(self).contents()[i],
    ))]
    pub(crate) fn emit_dynamic_frame(
        &mut self,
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
        #[cfg(verus_keep_ghost)]
        proof! { self.release_frame(); }
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost before_bytes = self.bytes();
            let ghost before_pending = self.pending;
            let ghost before_count = *count;
            let ghost incoming = bits::buffered_bits(*word, *count);
            let ghost tokens = records::records(bytes@, bytes@.len());
            let ghost left = runs::lengths(literal@, lcodes as nat);
            let ghost right = runs::lengths(distance@, dcodes as nat);
            let ghost emitted;
            let ghost after_storage;
        }
        {
            let storage = unsafe {
                slice_uninit_mut(
                    self.buf.as_mut_ptr(),
                    self.buf.len(),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Ghost(0)),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Tracked(self.permission.borrow_mut().borrow_mut())),
                )
            };
            #[cfg(verus_keep_ghost)]
            proof! {
                assert forall|i: int| 0 <= i < before_bytes.len() implies
                    #[trigger] storage@[self.out as int + i].mem_contents()
                        == MemContents::Init(before_bytes[i]) by {}
                assert(crate::pending_specs::initialized_contents(storage@, self.out as int, before_bytes));
            }
            dynamic_frame::emit(
                storage,
                self.out,
                &mut self.pending,
                word,
                count,
                bytes,
                literal,
                distance,
                codes,
                lcodes,
                dcodes,
                blcodes,
                last,
                #[cfg(feature = "ZLIB_DEBUG")]
                bits_sent,
            );
            #[cfg(verus_keep_ghost)]
            proof! {
                let result = choose|schedules: (Seq<int>, Seq<int>), emitted: Seq<u8>, fields: Seq<(u64, u8)>|
                    #[trigger] cursor::complete_pair(left, right, schedules)
                    && #[trigger] payload::fields(tree::lengths(literal@, lcodes as nat),
                        tree::lengths(distance@, dcodes as nat), tokens, fields)
                    && (forall|input: Seq<u8>, origin: nat, position: nat|
                        #[trigger] token_history::prefix(input, origin, tokens, position) ==>
                            decoded::payload(tree::lengths(literal@, lcodes as nat), tree::lengths(distance@, dcodes as nat),
                                records::field_bits(fields) + payload::codeword(tree::lengths(literal@, lcodes as nat), 256),
                                input.take(origin as int), input.take(position as int)))
                    && self.pending as int == before_pending as int + 8 * ((before_count as int + 3
                        + dynamic_model::cost(literal@, distance@, codes@, blcodes as nat, left, right, schedules, tokens)) / 64)
                    && *count as int == (before_count as int + 3
                        + dynamic_model::cost(literal@, distance@, codes@, blcodes as nat, left, right, schedules, tokens)) % 64
                    && emitted.len() == self.pending as int - before_pending as int
                    && crate::pending_specs::initialized_contents(storage@, self.out as int, before_bytes + emitted)
                    && #[trigger] bits::input_bits(emitted) + bits::buffered_bits(*word, *count)
                        == incoming + crate::block_header_specs::bits(crate::block_header::BlockType::DynamicTrees, last)
                            + header::wire_bits(codes@, lcodes as nat, dcodes as nat, blcodes as nat, left, right, schedules)
                            + records::field_bits(fields) + payload::codeword(tree::lengths(literal@, lcodes as nat), 256);
                emitted = result.1;
                after_storage = storage@;
            }
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            assert forall|i: int| 0 <= i < self.buf.length() implies
                #[trigger] self.contents()[i] == after_storage[i].mem_contents() by {}
            assert(self.bytes() =~= before_bytes + emitted);
            assert forall|i: int| self.out <= i < self.out as int + self.pending implies
                #[trigger] self.contents()[i].is_init() by {
                assert(after_storage[i].mem_contents() == MemContents::Init(
                    (before_bytes + emitted)[i - self.out]));
            }
        }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(), *old(count) <= 64,
            bits::cached_suffix(*old(word), *old(count), Seq::<bool>::empty()),
            records::valid_records(records::records(bytes@, bytes@.len())),
            old(self).out_spec() as int + old(self).pending_spec() + 8 * ((*old(count) as int
                + records::fixed_record_sum(records::records(bytes@, bytes@.len())) + 10) / 64)
                    <= old(self).capacity_spec(),
        ensures final(self).valid(), final(self).out_spec() == old(self).out_spec(),
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).released() == old(self).released(),
            final(self).owns_storage() == old(self).owns_storage(),
            *final(count) < 64,
            bits::cached_suffix(*final(word), *final(count), Seq::<bool>::empty()),
            final(self).pending_spec() == old(self).pending_spec() + 8 * ((*old(count) as int
                + records::fixed_record_sum(records::records(bytes@, bytes@.len())) + 10) / 64),
            *final(count) as int == (*old(count) as int
                + records::fixed_record_sum(records::records(bytes@, bytes@.len())) + 10) % 64,
            exists|emitted: Seq<u8>, fields: Seq<(u64, u8)>|
                #[trigger] records::fixed_record_fields(records::records(bytes@, bytes@.len()), fields)
                && (forall|input: Seq<u8>, origin: nat, position: nat|
                    #[trigger] token_history::prefix(input, origin, records::records(bytes@, bytes@.len()), position) ==>
                        decoded::payload(fixed::literal_lengths(), fixed::distance_lengths(),
                            records::field_bits(fields)
                                + bits::buffered_bits(crate::encoder_fixed_specs::literal(256).a as u64, 7),
                            input.take(origin as int), input.take(position as int)))
                && emitted.len() == final(self).pending_spec() as int - old(self).pending_spec() as int
                && final(self).bytes() == old(self).bytes() + emitted
                && #[trigger] bits::input_bits(emitted) + bits::buffered_bits(*final(word), *final(count))
                    == bits::buffered_bits(*old(word), *old(count))
                        + crate::block_header_specs::bits(crate::block_header::BlockType::StaticTrees, last)
                        + records::field_bits(fields)
                        + bits::buffered_bits(crate::encoder_fixed_specs::literal(256).a as u64, 7),
            forall|i: int| 0 <= i < old(self).capacity_spec()
                && (i < old(self).out_spec() as int + old(self).pending_spec()
                    || old(self).out_spec() as int + final(self).pending_spec() <= i) ==>
                #[trigger] final(self).contents()[i] == old(self).contents()[i],
    ))]
    pub(crate) fn emit_fixed_frame(
        &mut self,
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
        proof! { self.release_frame(); }
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost before_bytes = self.bytes();
            let ghost before_pending = self.pending;
            let ghost incoming = bits::buffered_bits(*word, *count);
            let ghost tokens = records::records(bytes@, bytes@.len());
            let ghost emitted;
            let ghost after_storage;
        }
        {
            let storage = unsafe {
                slice_uninit_mut(
                    self.buf.as_mut_ptr(),
                    self.buf.len(),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Ghost(0)),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Tracked(self.permission.borrow_mut().borrow_mut())),
                )
            };
            #[cfg(verus_keep_ghost)]
            proof! {
                assert forall|i: int| 0 <= i < before_bytes.len() implies
                    #[trigger] storage@[self.out as int + i].mem_contents()
                        == MemContents::Init(before_bytes[i]) by {}
                assert(crate::pending_specs::initialized_contents(storage@, self.out as int, before_bytes));
            }
            fixed_frame::emit(
                storage,
                self.out,
                &mut self.pending,
                word,
                count,
                bytes,
                last,
                #[cfg(feature = "ZLIB_DEBUG")]
                bits_sent,
            );
            #[cfg(verus_keep_ghost)]
            proof! {
                let result = choose|emitted: Seq<u8>, fields: Seq<(u64, u8)>|
                    #[trigger] records::fixed_record_fields(tokens, fields)
                    && (forall|input: Seq<u8>, origin: nat, position: nat|
                        #[trigger] token_history::prefix(input, origin, tokens, position) ==>
                            decoded::payload(fixed::literal_lengths(), fixed::distance_lengths(),
                                records::field_bits(fields)
                                    + bits::buffered_bits(crate::encoder_fixed_specs::literal(256).a as u64, 7),
                                input.take(origin as int), input.take(position as int)))
                    && emitted.len() == self.pending as int - before_pending as int
                    && crate::pending_specs::initialized_contents(storage@, self.out as int, before_bytes + emitted)
                    && #[trigger] bits::input_bits(emitted) + bits::buffered_bits(*word, *count)
                        == incoming + crate::block_header_specs::bits(crate::block_header::BlockType::StaticTrees, last)
                            + records::field_bits(fields)
                            + bits::buffered_bits(crate::encoder_fixed_specs::literal(256).a as u64, 7);
                emitted = result.0;
                after_storage = storage@;
            }
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            assert forall|i: int| 0 <= i < self.buf.length() implies
                #[trigger] self.contents()[i] == after_storage[i].mem_contents() by {}
            assert(self.bytes() =~= before_bytes + emitted);
            assert forall|i: int| self.out <= i < self.out as int + self.pending implies
                #[trigger] self.contents()[i].is_init() by {
                assert(after_storage[i].mem_contents() == MemContents::Init(
                    (before_bytes + emitted)[i - self.out]));
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(), *old(count) <= 64,
            bits::cached_suffix(*old(word), *old(count), Seq::<bool>::empty()),
            range.start <= range.end <= window.len(), range.end - range.start <= 65535,
            old(self).out_spec() as int + old(self).pending_spec()
                + (*old(count) as int + 10) / 8 + 4 + range.end - range.start <= old(self).capacity_spec(),
        ensures final(self).valid(), final(self).out_spec() == old(self).out_spec(),
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).released() == old(self).released(),
            final(self).owns_storage() == old(self).owns_storage(),
            final(self).pending_spec() == old(self).pending_spec()
                + (*old(count) as int + 10) / 8 + 4 + range.end - range.start,
            *final(word) == 0, *final(count) == 0,
            bits::cached_suffix(*final(word), *final(count), Seq::<bool>::empty()),
            1 <= *final(used) <= 8,
            exists|emitted: Seq<u8>, body: Seq<u8>| #[trigger] crate::stored_block_specs::body(
                    body, window@.subrange(range.start as int, range.end as int))
                && crate::stored_start_specs::outcome(bits::input_bits(body), 0)
                    == crate::stored_start::StoredOutcome::Length((range.end - range.start) as usize)
                && crate::stored_length_specs::decode(
                    (body[0] as u32) | (body[1] as u32) << 8
                        | (body[2] as u32) << 16 | (body[3] as u32) << 24) == Some((range.end - range.start) as usize)
                && emitted.len() == final(self).pending_spec() as int - old(self).pending_spec() as int
                && final(self).bytes() == old(self).bytes() + emitted
                && #[trigger] bits::input_bits(emitted)
                    == bits::octet_padded(bits::buffered_bits(*old(word), *old(count))
                        + crate::block_header_specs::bits(crate::block_header::BlockType::StoredBlock, last))
                        + bits::input_bits(body),
            forall|i: int| 0 <= i < old(self).capacity_spec()
                && (i < old(self).out_spec() as int + old(self).pending_spec()
                    || old(self).out_spec() as int + final(self).pending_spec() <= i) ==>
                #[trigger] final(self).contents()[i] == old(self).contents()[i],
    ))]
    pub(crate) fn emit_stored_frame(
        &mut self,
        word: &mut u64,
        count: &mut u8,
        used: &mut u8,
        window: &[u8],
        range: core::ops::Range<usize>,
        last: bool,
        #[cfg(feature = "ZLIB_DEBUG")] compressed: &mut usize,
        #[cfg(feature = "ZLIB_DEBUG")] sent: &mut usize,
    ) {
        #[cfg(verus_keep_ghost)]
        proof! { self.release_frame(); }
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost before_bytes = self.bytes();
            let ghost before_pending = self.pending;
            let ghost incoming = bits::buffered_bits(*word, *count);
            let ghost source = window@.subrange(range.start as int, range.end as int);
            let ghost emitted;
            let ghost after_storage;
        }
        {
            let storage = unsafe {
                slice_uninit_mut(
                    self.buf.as_mut_ptr(),
                    self.buf.len(),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Ghost(0)),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Tracked(self.permission.borrow_mut().borrow_mut())),
                )
            };
            #[cfg(verus_keep_ghost)]
            proof! {
                assert forall|i: int| 0 <= i < before_bytes.len() implies
                    #[trigger] storage@[self.out as int + i].mem_contents()
                        == MemContents::Init(before_bytes[i]) by {}
                assert(crate::pending_specs::initialized_contents(storage@, self.out as int, before_bytes));
            }
            stored_frame::emit(
                storage,
                self.out,
                &mut self.pending,
                word,
                count,
                used,
                window,
                range,
                last,
                #[cfg(feature = "ZLIB_DEBUG")]
                compressed,
                #[cfg(feature = "ZLIB_DEBUG")]
                sent,
            );
            #[cfg(verus_keep_ghost)]
            proof! {
                let result = choose|emitted: Seq<u8>, body: Seq<u8>| #[trigger] crate::stored_block_specs::body(body, source)
                    && crate::stored_start_specs::outcome(bits::input_bits(body), 0)
                        == crate::stored_start::StoredOutcome::Length(source.len() as usize)
                    && crate::stored_length_specs::decode(
                        (body[0] as u32) | (body[1] as u32) << 8
                            | (body[2] as u32) << 16 | (body[3] as u32) << 24) == Some(source.len() as usize)
                    && emitted.len() == self.pending as int - before_pending as int
                    && crate::pending_specs::initialized_contents(storage@, self.out as int, before_bytes + emitted)
                    && #[trigger] bits::input_bits(emitted)
                        == bits::octet_padded(incoming
                            + crate::block_header_specs::bits(crate::block_header::BlockType::StoredBlock, last))
                            + bits::input_bits(body);
                emitted = result.0;
                after_storage = storage@;
            }
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            assert forall|i: int| 0 <= i < self.buf.length() implies
                #[trigger] self.contents()[i] == after_storage[i].mem_contents() by {}
            assert(self.bytes() =~= before_bytes + emitted);
            assert forall|i: int| self.out <= i < self.out as int + self.pending implies
                #[trigger] self.contents()[i].is_init() by {
                assert(after_storage[i].mem_contents() == MemContents::Init(
                    (before_bytes + emitted)[i - self.out]));
            }
        }
    }

    #[inline]
    #[track_caller]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(), *old(count) <= 64,
            bits::cached_suffix(*old(word), *old(count), Seq::<bool>::empty()),
            old(self).out_spec() as int + old(self).pending_spec()
                + *old(count) as int / 8 <= old(self).capacity_spec(),
        ensures final(self).valid(), final(self).out_spec() == old(self).out_spec(),
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).released() == old(self).released(),
            final(self).owns_storage() == old(self).owns_storage(),
            final(self).pending_spec() == old(self).pending_spec() + *old(count) as int / 8,
            final(self).bytes() == old(self).bytes()
                + octets::little_endian(*old(word), 8).take(*old(count) as int / 8),
            *final(count) == *old(count) % 8, *final(count) < 8,
            *final(word) == if *old(count) == 64 { 0 }
                else { *old(word) >> (8 * (*old(count) / 8)) },
            bits::cached_suffix(*final(word), *final(count), Seq::<bool>::empty()),
            bits::input_bits(final(self).bytes()) + bits::buffered_bits(*final(word), *final(count))
                == bits::input_bits(old(self).bytes()) + bits::buffered_bits(*old(word), *old(count)),
            forall|i: int| 0 <= i < old(self).capacity_spec()
                && (i < old(self).out_spec() as int + old(self).pending_spec()
                    || old(self).out_spec() as int + final(self).pending_spec() <= i) ==>
                #[trigger] final(self).contents()[i] == old(self).contents()[i],
    ))]
    pub(crate) fn flush_bits(&mut self, word: &mut u64, count: &mut u8) {
        #[cfg(verus_keep_ghost)]
        proof! { self.release_frame(); }
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost before_bytes = self.bytes();
            let ghost emitted = octets::little_endian(*word, 8).take(*count as int / 8);
            let ghost after_storage;
        }
        {
            let storage = unsafe {
                slice_uninit_mut(
                    self.buf.as_mut_ptr(),
                    self.buf.len(),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Ghost(0)),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Tracked(self.permission.borrow_mut().borrow_mut())),
                )
            };
            #[cfg(verus_keep_ghost)]
            proof! {
                assert forall|i: int| 0 <= i < before_bytes.len() implies
                    #[trigger] storage@[self.out as int + i].mem_contents()
                        == MemContents::Init(before_bytes[i]) by {}
                assert(crate::pending_specs::initialized_contents(storage@, self.out as int, before_bytes));
            }
            bit_flush::flush_pending(storage, self.out, &mut self.pending, word, count);
            #[cfg(verus_keep_ghost)]
            proof! {
                assert(crate::pending_specs::initialized_contents(storage@, self.out as int, before_bytes + emitted));
                after_storage = storage@;
            }
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            assert forall|i: int| 0 <= i < self.buf.length() implies
                #[trigger] self.contents()[i] == after_storage[i].mem_contents() by {}
            assert(self.bytes() =~= before_bytes + emitted);
            assert forall|i: int| self.out <= i < self.out as int + self.pending implies
                #[trigger] self.contents()[i].is_init() by {
                assert(after_storage[i].mem_contents() == MemContents::Init(
                    (before_bytes + emitted)[i - self.out]));
            }
            crate::encoder_symbol_proofs::input_bits_concat(before_bytes, emitted);
        }
    }

    #[inline]
    #[track_caller]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(), *old(count) <= 64,
            bits::cached_suffix(*old(word), *old(count), Seq::<bool>::empty()),
            old(self).out_spec() as int + old(self).pending_spec()
                + (*old(count) as int + 7) / 8 <= old(self).capacity_spec(),
        ensures final(self).valid(), final(self).out_spec() == old(self).out_spec(),
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).released() == old(self).released(),
            final(self).owns_storage() == old(self).owns_storage(),
            final(self).pending_spec() == old(self).pending_spec() + (*old(count) as int + 7) / 8,
            final(self).bytes() == old(self).bytes()
                + octets::little_endian(*old(word), 8).take((*old(count) as int + 7) / 8),
            *final(word) == 0, *final(count) == 0,
            bits::cached_suffix(*final(word), *final(count), Seq::<bool>::empty()),
            1 <= *final(used) <= 8,
            *final(used) as int == if *old(count) == 0 { 8 }
                else { ((*old(count) as int - 1) % 8) + 1 },
            bits::input_bits(final(self).bytes()) == bits::octet_padded(
                bits::input_bits(old(self).bytes()) + bits::buffered_bits(*old(word), *old(count))),
            forall|i: int| 0 <= i < old(self).capacity_spec()
                && (i < old(self).out_spec() as int + old(self).pending_spec()
                    || old(self).out_spec() as int + final(self).pending_spec() <= i) ==>
                #[trigger] final(self).contents()[i] == old(self).contents()[i],
    ))]
    pub(crate) fn align_bits(&mut self, word: &mut u64, count: &mut u8, used: &mut u8) {
        #[cfg(verus_keep_ghost)]
        proof! { self.release_frame(); }
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost before_bytes = self.bytes();
            let ghost before_bits = bits::input_bits(before_bytes) + bits::buffered_bits(*word, *count);
            let ghost emitted = octets::little_endian(*word, 8).take((*count as int + 7) / 8);
            let ghost after_storage;
        }
        {
            let storage = unsafe {
                slice_uninit_mut(
                    self.buf.as_mut_ptr(),
                    self.buf.len(),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Ghost(0)),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Tracked(self.permission.borrow_mut().borrow_mut())),
                )
            };
            #[cfg(verus_keep_ghost)]
            proof! {
                assert forall|i: int| 0 <= i < before_bytes.len() implies
                    #[trigger] storage@[self.out as int + i].mem_contents()
                        == MemContents::Init(before_bytes[i]) by {}
                assert(crate::pending_specs::initialized_contents(storage@, self.out as int, before_bytes));
            }
            bit_flush::align_pending(storage, self.out, &mut self.pending, word, count, used);
            #[cfg(verus_keep_ghost)]
            proof! {
                assert(crate::pending_specs::initialized_contents(storage@, self.out as int, before_bytes + emitted));
                let complete = choose|complete: Seq<u8>| complete.len() == self.pending
                    && crate::pending_specs::initialized_contents(storage@, self.out as int, complete)
                    && bits::input_bits(complete) == bits::octet_padded(before_bits);
                assert(complete =~= before_bytes + emitted) by {
                    assert forall|i: int| 0 <= i < complete.len() implies
                        #[trigger] complete[i] == (before_bytes + emitted)[i] by {
                        assert(storage@[self.out as int + i].mem_contents() == MemContents::Init(complete[i]));
                    }
                }
                after_storage = storage@;
            }
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            assert forall|i: int| 0 <= i < self.buf.length() implies
                #[trigger] self.contents()[i] == after_storage[i].mem_contents() by {}
            assert(self.bytes() =~= before_bytes + emitted);
            assert forall|i: int| self.out <= i < self.out as int + self.pending implies
                #[trigger] self.contents()[i].is_init() by {
                assert(after_storage[i].mem_contents() == MemContents::Init(
                    (before_bytes + emitted)[i - self.out]));
            }
        }
    }

    #[inline]
    #[track_caller]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(), *old(count) <= 64, len <= 64,
            bits::cached_suffix(*old(word), *old(count), Seq::<bool>::empty()),
            bits::cached_suffix(value, len, Seq::<bool>::empty()),
            *old(count) as int + len as int >= 64 ==>
                old(self).out_spec() as int + old(self).pending_spec() + 8 <= old(self).capacity_spec(),
        ensures final(self).valid(), final(self).out_spec() == old(self).out_spec(),
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).released() == old(self).released(),
            final(self).owns_storage() == old(self).owns_storage(),
            final(self).pending_spec() == old(self).pending_spec()
                + if *old(count) as int + len as int >= 64 { 8int } else { 0int },
            final(self).bytes().take(old(self).pending_spec() as int) == old(self).bytes(),
            *final(count) as int == *old(count) as int + len as int
                - if *old(count) as int + len as int >= 64 { 64int } else { 0int },
            *final(count) <= 64,
            bits::cached_suffix(*final(word), *final(count), Seq::<bool>::empty()),
            bits::input_bits(final(self).bytes()) + bits::buffered_bits(*final(word), *final(count))
                == bits::input_bits(old(self).bytes()) + bits::buffered_bits(*old(word), *old(count))
                    + bits::buffered_bits(value, len),
            forall|i: int| 0 <= i < old(self).capacity_spec()
                && (i < old(self).out_spec() as int + old(self).pending_spec()
                    || old(self).out_spec() as int + final(self).pending_spec() <= i) ==>
                #[trigger] final(self).contents()[i] == old(self).contents()[i],
    ))]
    pub(crate) fn send_bits(&mut self, word: &mut u64, count: &mut u8, value: u64, len: u8) {
        #[cfg(verus_keep_ghost)]
        proof! { self.release_frame(); }
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost before_bytes = self.bytes();
            let ghost before_pending = self.pending;
            let ghost before_bits = bits::buffered_bits(*word, *count);
            let ghost emitted;
            let ghost after_storage;
        }
        {
            let storage = unsafe {
                slice_uninit_mut(
                    self.buf.as_mut_ptr(),
                    self.buf.len(),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Ghost(0)),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Tracked(self.permission.borrow_mut().borrow_mut())),
                )
            };
            #[cfg(verus_keep_ghost)]
            proof! {
                assert forall|i: int| 0 <= i < before_bytes.len() implies
                    #[trigger] storage@[self.out as int + i].mem_contents()
                        == MemContents::Init(before_bytes[i]) by {}
                assert(crate::pending_specs::initialized_contents(storage@, self.out as int, before_bytes));
            }
            bit_send::send_pending(
                storage,
                self.out,
                &mut self.pending,
                word,
                count,
                value,
                len,
            );
            #[cfg(verus_keep_ghost)]
            proof! {
                emitted = choose|emitted: Seq<u8>| emitted.len() == self.pending as int - before_pending as int
                    && crate::pending_specs::initialized_contents(storage@, self.out as int, before_bytes + emitted)
                    && bits::input_bits(emitted) + bits::buffered_bits(*word, *count)
                        == before_bits + bits::buffered_bits(value, len);
                after_storage = storage@;
            }
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            assert forall|i: int| 0 <= i < self.buf.length() implies
                #[trigger] self.contents()[i] == after_storage[i].mem_contents() by {}
            assert(self.bytes() =~= before_bytes + emitted);
            assert forall|i: int| self.out <= i < self.out as int + self.pending implies
                #[trigger] self.contents()[i].is_init() by {
                assert(after_storage[i].mem_contents() == MemContents::Init(
                    (before_bytes + emitted)[i - self.out]));
            }
            assert(self.bytes().take(before_pending as int) =~= before_bytes);
            crate::encoder_symbol_proofs::input_bits_concat(before_bytes, emitted);
            assert(bits::input_bits(before_bytes)
                + (before_bits + bits::buffered_bits(value, len))
                =~= bits::input_bits(before_bytes) + before_bits + bits::buffered_bits(value, len));
        }
    }

    /// # Safety
    ///
    /// The caller must exclusively own the live writable range for `'a`.
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires permission@.current().matches_range(ptr as *mut u8, 0, len as nat),
            permission@.current().len() == len,
        ensures result.valid(), result.capacity_spec() == len,
            result.pointer_spec() == ptr as *mut u8,
            result.out_spec() == 0, result.pending_spec() == 0,
            result.bytes() == Seq::<u8>::empty(),
            result.contents() == permission@.current().view().contents,
            result.owns_storage() == permission@.owned(),
            result.released() == permission@.released(),
            result.released().is_none() == result.owns_storage(),
    ))]
    pub(crate) unsafe fn from_raw_parts(
        ptr: *mut MaybeUninit<u8>,
        len: usize,
        #[cfg(verus_keep_ghost)] permission: Tracked<StoragePermission<'a, u8>>,
    ) -> Self {
        let buf = unsafe { WeakSliceMut::from_raw_parts_mut(ptr, len) };
        Self {
            buf,
            out: 0,
            pending: 0,
            _marker: PhantomData,
            #[cfg(verus_keep_ghost)]
            permission,
        }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(),
        ensures final(self).valid(), final(self).out_spec() == 0,
            final(self).pending_spec() == 0, final(self).bytes() == Seq::<u8>::empty(),
            final(self).contents() == old(self).contents(),
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).released() == old(self).released(),
            final(self).owns_storage() == old(self).owns_storage(),
    ))]
    pub fn reset_keep(&mut self) {
        pending_state::reset(&mut self.out, &mut self.pending);
    }

    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(),
        ensures result@ == self.bytes(), result.len() == self.pending_spec(),
    ))]
    pub fn pending(&self) -> &[u8] {
        let ptr = self.buf.as_ptr() as *const u8;
        #[cfg(verus_keep_ghost)]
        proof! {
            broadcast use vstd::layout::group_layout_axioms;
            vstd::arithmetic::div_mod::lemma_small_mod(
                ptr.addr() as nat + self.out as nat, usize::MAX as nat + 1);
        }
        unsafe {
            slice_ref(
                ptr.wrapping_add(self.out),
                self.pending,
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Ghost(self.out as nat)),
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Tracked(self.permission.borrow().borrow())),
            )
        }
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(),
        ensures result == if self.pending_spec() < old(output).len() {
                self.pending_spec() } else { old(output).len() },
            final(output).len() == old(output).len(),
            crate::pending_specs::initialized_contents(final(output)@, 0, self.bytes().take(result as int)),
            forall|i: int| 0 <= i < old(output).len() ==>
                #[trigger] final(output)@[i].mem_contents() == if i < result {
                    MemContents::Init(self.bytes()[i])
                } else { old(output)@[i].mem_contents() },
    ))]
    pub(crate) fn copy_into(&self, output: &mut [MaybeUninit<u8>]) -> usize {
        let bytes = self.pending();
        let amount = if bytes.len() < output.len() {
            bytes.len()
        } else {
            output.len()
        };
        pending_storage::append(output, 0, &bytes[..amount]);
        amount
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(),
            number_of_bytes <= old(self).pending_spec(),
            number_of_bytes <= *old(available),
            *old(total) as int + number_of_bytes <= core::ffi::c_ulong::MAX,
        ensures final(self).valid(),
            *final(total) == *old(total) as int + number_of_bytes,
            *final(available) == *old(available) as int - number_of_bytes,
            (*final(next)).addr() == ((*old(next)).addr() as int + number_of_bytes)
                % (usize::MAX as int + 1),
            (*final(next))@.provenance == (*old(next))@.provenance,
            final(self).pending_spec() == old(self).pending_spec() - number_of_bytes,
            final(self).out_spec() == if number_of_bytes == old(self).pending_spec() {
                0int } else { old(self).out_spec() as int + number_of_bytes },
            final(self).bytes() == old(self).bytes().skip(number_of_bytes as int),
            final(self).contents() == old(self).contents(),
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).released() == old(self).released(),
            final(self).owns_storage() == old(self).owns_storage(),
    ))]
    pub(crate) fn advance_output(
        &mut self,
        next: &mut *mut u8,
        total: &mut core::ffi::c_ulong,
        available: &mut core::ffi::c_uint,
        number_of_bytes: usize,
    ) {
        #[cfg(verus_keep_ghost)]
        proof! { broadcast use vstd::layout::group_layout_axioms; }
        *next = next.wrapping_add(number_of_bytes);
        *total = total.wrapping_add(number_of_bytes as core::ffi::c_ulong);
        *available -= number_of_bytes as core::ffi::c_uint;
        self.advance(number_of_bytes);
    }

    /// # Safety
    ///
    /// `next` must describe a nonnull, writable range of `number_of_bytes`
    /// bytes, disjoint from Pending storage, valid for an exclusive slice.
    #[inline]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(),
            number_of_bytes <= old(self).pending_spec(),
            number_of_bytes <= *old(available),
            *old(total) as int + number_of_bytes <= core::ffi::c_ulong::MAX,
            permission@.matches_range(*old(next), start@, number_of_bytes as nat),
        ensures final(self).valid(),
            *final(total) == *old(total) as int + number_of_bytes,
            *final(available) == *old(available) as int - number_of_bytes,
            (*final(next)).addr() == ((*old(next)).addr() as int + number_of_bytes)
                % (usize::MAX as int + 1),
            (*final(next))@.provenance == (*old(next))@.provenance,
            final(self).pending_spec() == old(self).pending_spec() - number_of_bytes,
            final(self).out_spec() == if number_of_bytes == old(self).pending_spec() {
                0int } else { old(self).out_spec() as int + number_of_bytes },
            final(self).bytes() == old(self).bytes().skip(number_of_bytes as int),
            final(self).contents() == old(self).contents(),
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).released() == old(self).released(),
            final(self).owns_storage() == old(self).owns_storage(),
            mut_ref_future(permission@).ptr() == permission@.ptr(),
            mut_ref_future(permission@).len() == permission@.len(),
            mut_ref_future(permission@).matches_range(*old(next), start@, number_of_bytes as nat),
            mut_ref_future(permission@).initialized(start@, number_of_bytes as nat),
            mut_ref_future(permission@).values(start@, number_of_bytes as nat)
                == old(self).bytes().take(number_of_bytes as int),
            forall|i: int| 0 <= i < permission@.len() ==>
                #[trigger] mut_ref_future(permission@).view().contents[i] ==
                    if start@ <= i < start@ + number_of_bytes {
                        MemContents::Init(old(self).bytes()[i - start@])
                    } else { permission@.view().contents[i] },
    ))]
    pub(crate) unsafe fn flush_to_raw_output(
        &mut self,
        next: &mut *mut u8,
        total: &mut core::ffi::c_ulong,
        available: &mut core::ffi::c_uint,
        number_of_bytes: usize,
        #[cfg(verus_keep_ghost)] start: Ghost<nat>,
        #[cfg(verus_keep_ghost)] permission: Tracked<&mut PointsToSlice<u8>>,
    ) {
        let output = unsafe {
            slice_uninit_mut(
                *next as *mut MaybeUninit<u8>,
                number_of_bytes,
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Ghost(start@)),
                #[cfg(verus_keep_ghost)]
                permission,
            )
        };
        let copied = self.copy_into(output);
        self.advance_output(next, total, available, copied);
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(),
        ensures result as int == self.capacity_spec() - self.out_spec() - self.pending_spec(),
    ))]
    pub(crate) fn remaining(&self) -> usize {
        pending_state::remaining(self.out, self.pending, self.buf.len())
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == self.capacity_spec(),
    ))]
    pub(crate) fn capacity(&self) -> usize {
        self.buf.len()
    }

    #[inline(always)]
    #[track_caller]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(), number_of_bytes <= old(self).pending_spec(),
        ensures final(self).valid(),
            final(self).pending_spec() == old(self).pending_spec() - number_of_bytes,
            final(self).out_spec() == if number_of_bytes == old(self).pending_spec() {
                0int
            } else { old(self).out_spec() as int + number_of_bytes },
            final(self).bytes() == old(self).bytes().skip(number_of_bytes as int),
            final(self).contents() == old(self).contents(),
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).released() == old(self).released(),
            final(self).owns_storage() == old(self).owns_storage(),
    ))]
    pub fn advance(&mut self, number_of_bytes: usize) {
        debug_assert!(self.pending >= number_of_bytes);
        pending_state::advance(&mut self.out, &mut self.pending, number_of_bytes);
    }

    #[inline(always)]
    #[track_caller]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(), n <= old(self).pending_spec(),
        ensures final(self).valid(),
            final(self).pending_spec() == old(self).pending_spec() - n,
            final(self).out_spec() == if n == old(self).pending_spec() { 0 } else { old(self).out_spec() },
            final(self).bytes() == old(self).bytes().take((old(self).pending_spec() - n) as int),
            final(self).contents() == old(self).contents(),
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).released() == old(self).released(),
            final(self).owns_storage() == old(self).owns_storage(),
    ))]
    pub fn rewind(&mut self, n: usize) {
        assert!(n <= self.pending, "rewinding past then start");
        pending_state::rewind(&mut self.out, &mut self.pending, n);
    }

    #[inline(always)]
    #[track_caller]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(),
            old(self).out_spec() as int + old(self).pending_spec() + buf.len() <= old(self).capacity_spec(),
        ensures final(self).valid(), final(self).out_spec() == old(self).out_spec(),
            final(self).pending_spec() == old(self).pending_spec() + buf.len(),
            final(self).bytes() == old(self).bytes() + buf@,
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).released() == old(self).released(),
            final(self).owns_storage() == old(self).owns_storage(),
            forall|i: int| 0 <= i < old(self).capacity_spec() ==>
                #[trigger] final(self).contents()[i] ==
                    if old(self).out_spec() as int + old(self).pending_spec() <= i
                        < old(self).out_spec() as int + old(self).pending_spec() + buf.len() {
                        MemContents::Init(buf@[i - old(self).out_spec() - old(self).pending_spec()])
                    } else { old(self).contents()[i] },
    ))]
    pub fn extend(&mut self, buf: &[u8]) {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost before_bytes = self.bytes();
            let ghost after_storage;
        }
        {
            let storage = unsafe {
                slice_uninit_mut(
                    self.buf.as_mut_ptr(),
                    self.buf.len(),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Ghost(0)),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Tracked(self.permission.borrow_mut().borrow_mut())),
                )
            };
            #[cfg(verus_keep_ghost)]
            proof! {
                assert(crate::pending_specs::initialized_contents(
                    storage@, self.out as int, before_bytes));
            }
            pending_storage::extend(storage, self.out, &mut self.pending, buf);
            #[cfg(verus_keep_ghost)]
            proof! {
                assert(crate::pending_specs::initialized_contents(
                    storage@, self.out as int, before_bytes + buf@));
                after_storage = storage@;
            }
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            assert forall|i: int| 0 <= i < self.buf.length() implies
                #[trigger] self.contents()[i] == after_storage[i].mem_contents() by {}
            assert(self.bytes() =~= before_bytes + buf@);
        }
    }

    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(), self.owns_storage(), old(output)@.is_none(),
        ensures result.0 as *mut u8 == self.pointer_spec(), result.1 == self.capacity_spec(),
            final(output)@.is_some(),
            final(output)@.unwrap().matches_range(result.0 as *mut u8, 0, result.1 as nat),
            final(output)@.unwrap().len() == result.1,
            final(output)@.unwrap().view().contents == self.contents(),
    ))]
    #[cfg_attr(
        not(any(test, verus_keep_ghost)),
        expect(dead_code, reason = "Awaiting native State ownership integration")
    )]
    pub(crate) fn into_owned_raw_parts(
        self,
        #[cfg(verus_keep_ghost)] output: &mut Tracked<Option<PointsToSlice<u8>>>,
    ) -> (*mut MaybeUninit<u8>, usize) {
        #[cfg(verus_keep_ghost)]
        proof! { *output = Tracked(Some(self.permission.get().into_owned())); }
        self.buf.into_raw_parts()
    }

    /// # Safety
    ///
    /// `ptr` must exclusively own a writable range of this buffer's capacity
    /// for `'a`, disjoint from this buffer's storage.
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(),
            permission@.current().matches_range(ptr, 0, self.capacity_spec() as nat),
            permission@.current().len() == self.capacity_spec(),
        ensures result.valid(), result.pointer_spec() == ptr,
            result.capacity_spec() == self.capacity_spec(),
            result.out_spec() == self.out_spec(), result.pending_spec() == self.pending_spec(),
            result.contents() == self.contents(), result.bytes() == self.bytes(),
            result.owns_storage() == permission@.owned(),
            result.released() == permission@.released(),
    ))]
    pub(crate) unsafe fn clone_to(
        &self,
        ptr: *mut u8,
        #[cfg(verus_keep_ghost)] mut permission: Tracked<StoragePermission<'a, u8>>,
    ) -> Self {
        let ptr = ptr as *mut MaybeUninit<u8>;
        {
            let source = unsafe {
                slice_uninit_ref(
                    self.buf.as_ptr(),
                    self.buf.len(),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Ghost(0)),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Tracked(self.permission.borrow().borrow())),
                )
            };
            let destination = unsafe {
                slice_uninit_mut(
                    ptr,
                    self.buf.len(),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Ghost(0)),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Tracked(permission.borrow_mut().borrow_mut())),
                )
            };
            destination.copy_from_slice(source);
        }
        Self {
            buf: unsafe { WeakSliceMut::from_raw_parts_mut(ptr, self.buf.len()) },
            out: self.out,
            pending: self.pending,
            _marker: PhantomData,
            #[cfg(verus_keep_ghost)]
            permission,
        }
    }
}
