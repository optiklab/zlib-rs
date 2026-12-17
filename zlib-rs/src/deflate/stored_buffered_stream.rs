use super::DeflateStreamView;
#[cfg(verus_keep_ghost)]
use super::{
    stored_direct_stream::{append_direct_batch, direct_batch, StoredDirectStep},
    State,
};
#[cfg(verus_keep_ghost)]
use vstd::{prelude::*, raw_slice::PointsToSlice};

#[cfg(verus_keep_ghost)]
verus! {
// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (BFINAL and stored blocks).
// Relates an emitted aligned stored block to the consumed input prefix and the queued suffix.
pub(super) open spec fn buffered_result(
    accepted: Seq<u8>, queued: Seq<u8>, wire: Seq<bool>, last: bool,
) -> bool {
    let length = (accepted.len() - queued.len()) as nat;
    &&& queued.len() <= accepted.len()
    &&& queued == accepted.skip(length as int)
    &&& if wire.len() == 0 {
        length == 0 && !last
    } else {
        exists|body: Seq<u8>| crate::stored_block_specs::body(body, accepted.take(length as int))
            && wire == crate::bit_specs::octet_padded(crate::block_header_specs::bits(
                crate::block_header::BlockType::StoredBlock, last)) + #[trigger] crate::bit_specs::input_bits(body)
    }
}

pub(super) proof fn join_direct_buffered(
    trace: Seq<StoredDirectStep>, window: Seq<u8>, window_start: int, window_limit: int,
    input: Seq<u8>, direct_wire: Seq<u8>, window_end: int, input_used: nat,
    accepted_input: nat, buffered_wire: Seq<u8>, queued: Seq<u8>, last: bool,
) -> (joined: (Seq<StoredDirectStep>, int, nat))
    requires
        direct_batch(trace, window, window_start, window_limit, input, direct_wire, window_end, input_used, false),
        0 <= window_start <= window_end <= window_limit <= window.len(),
        input_used <= accepted_input <= input.len(),
        input_used > 0 ==> window_end == window_limit,
        buffered_result(window.subrange(window_end, window_limit)
            + input.subrange(input_used as int, accepted_input as int),
            queued, crate::bit_specs::input_bits(buffered_wire), last),
    ensures
        direct_batch(joined.0, window, window_start, window_limit, input,
            direct_wire + buffered_wire, joined.1, joined.2, last),
        window_end <= joined.1 <= window_limit,
        input_used <= joined.2 <= accepted_input,
        joined.2 > 0 ==> joined.1 == window_limit,
        queued == window.subrange(joined.1, window_limit)
            + input.subrange(joined.2 as int, accepted_input as int),
{
    let accepted = window.subrange(window_end, window_limit)
        + input.subrange(input_used as int, accepted_input as int);
    if buffered_wire.len() == 0 {
        assert(direct_wire + buffered_wire =~= direct_wire);
        assert(accepted.skip(0) =~= accepted);
        (trace, window_end, input_used)
    } else {
        let length = (accepted.len() - queued.len()) as nat;
        let from_window = vstd::math::min(length as int, window_limit - window_end);
        let next_window = window_end + from_window;
        let next_input = (input_used + length - from_window) as nat;
        assert(accepted.take(length as int) =~= window.subrange(window_end, next_window)
            + input.subrange(input_used as int, next_input as int));
        assert(accepted.skip(length as int) =~= window.subrange(next_window, window_limit)
            + input.subrange(next_input as int, accepted_input as int));
        let body = choose|body: Seq<u8>| crate::stored_block_specs::body(body, accepted.take(length as int))
            && crate::bit_specs::input_bits(buffered_wire)
                == crate::bit_specs::octet_padded(crate::block_header_specs::bits(
                    crate::block_header::BlockType::StoredBlock, last)) + #[trigger] crate::bit_specs::input_bits(body);
        assert(buffered_wire.len() == length + 5);
        let wire = direct_wire + buffered_wire;
        assert(wire.take(direct_wire.len() as int) =~= direct_wire);
        assert(wire.subrange(direct_wire.len() as int, wire.len() as int) =~= buffered_wire);
        let step = StoredDirectStep {
            output_end: wire.len(), input_end: next_input,
            window_end: next_window, last, body,
        };
        append_direct_batch(trace, window, window_start, window_limit, input,
            direct_wire, wire, window_end, input_used, step);
        (trace.push(step), next_window, next_input)
    }
}
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl<'a, 'storage> DeflateStreamView<'a, 'storage> {
    /// # Safety
    ///
    /// Input, output and the initialized two-half Window must be valid and
    /// disjoint. Pending storage must be empty and reset.
    #[cfg_attr(verus_keep_ghost, verifier::spinoff_prover)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires
            old(self).state.bit_writer.valid(),
            old(self).state.bit_writer.bits_valid == 0,
            old(self).state.bit_writer.pending.pending_spec() == 0,
            old(self).state.bit_writer.pending.out_spec() == 0,
            5 < old(self).state.bit_writer.pending.capacity_spec(),
            old(self).state.window.valid(), old(self).state.window.storage_initialized(),
            512 <= old(self).state.w_size <= 32768,
            old(self).state.window_size == 2 * old(self).state.w_size,
            old(self).state.window.capacity_spec() == old(self).state.window_size,
            0 <= old(self).state.block_start <= old(self).state.strstart <= old(self).state.window_size,
            old(self).state.insert <= old(self).state.w_size,
            old(self).state.insert <= old(self).state.strstart,
            old(self).total_in as int + old(self).avail_in <= core::ffi::c_ulong::MAX,
            old(self).total_out as int + old(self).avail_out <= core::ffi::c_ulong::MAX,
            destination_start@ <= output@.len(),
            output@.matches_range(old(self).next_out, destination_start@, old(self).avail_out as nat),
            old(self).state.window.pointer_spec().addr() + old(self).state.window.capacity_spec() <= old(self).next_out.addr()
                || old(self).next_out.addr() + old(self).avail_out <= old(self).state.window.pointer_spec().addr(),
            old(self).avail_in > 0 ==> input@.matches_range(old(self).next_in, source_start@, old(self).avail_in as nat),
            old(self).avail_in > 0 ==> input@.initialized(source_start@, old(self).avail_in as nat),
            old(self).avail_in > 0 ==> (
                old(self).next_in.addr() + old(self).avail_in <= old(self).state.window.pointer_spec().addr()
                || old(self).state.window.pointer_spec().addr() + old(self).state.window.capacity_spec() <= old(self).next_in.addr()),
            old(self).avail_in > 0 ==> (
                old(self).next_in.addr() + old(self).avail_in <= old(self).next_out.addr()
                || old(self).next_out.addr() + old(self).avail_out <= old(self).next_in.addr()),
        ensures
            mut_ref_future(old(self).state) == mut_ref_future(final(self).state),
            (Self {
                next_in: old(self).next_in, avail_in: old(self).avail_in, total_in: old(self).total_in,
                next_out: old(self).next_out, avail_out: old(self).avail_out, total_out: old(self).total_out,
                state: old(self).state, ..*final(self)
            }) == *old(self),
            (State {
                bit_writer: old(self).state.bit_writer, window: old(self).state.window,
                matches: old(self).state.matches, strstart: old(self).state.strstart,
                insert: old(self).state.insert, block_start: old(self).state.block_start, ..*final(self).state
            }) == *old(self).state,
            final(self).state.window.valid(), final(self).state.window.storage_initialized(),
            final(self).state.window.pointer_spec() == old(self).state.window.pointer_spec(),
            final(self).state.window.capacity_spec() == old(self).state.window.capacity_spec(),
            final(self).state.window.owns_storage() == old(self).state.window.owns_storage(),
            final(self).state.window.released() == old(self).state.window.released(),
            0 <= final(self).state.block_start <= final(self).state.strstart <= final(self).state.window_size,
            final(self).state.insert <= final(self).state.w_size,
            final(self).state.insert <= final(self).state.strstart,
            final(self).state.bit_writer.valid(),
            final(self).state.bit_writer.bits_valid == 0,
            final(self).state.bit_writer.pending.pending_spec() > 0 ==> final(self).avail_out == 0,
            final(self).state.bit_writer.pending.out_spec() ==
                if final(self).state.bit_writer.pending.pending_spec() == 0 { 0int }
                else { old(self).avail_out as int - final(self).avail_out },
            final(self).state.bit_writer.pending.pointer_spec() == old(self).state.bit_writer.pending.pointer_spec(),
            final(self).state.bit_writer.pending.capacity_spec() == old(self).state.bit_writer.pending.capacity_spec(),
            final(self).state.bit_writer.pending.owns_storage() == old(self).state.bit_writer.pending.owns_storage(),
            final(self).state.bit_writer.pending.released() == old(self).state.bit_writer.pending.released(),
            final(self).avail_in <= old(self).avail_in, final(self).avail_out <= old(self).avail_out,
            old(self).avail_in - final(self).avail_in == vstd::math::min(old(self).avail_in as int,
                old(self).state.window_size as int - old(self).state.strstart
                    + if old(self).state.stored_refill_slide(old(self).avail_in) { old(self).state.w_size as int } else { 0int }),
            final(self).state.strstart as int == old(self).state.strstart as int + old(self).avail_in - final(self).avail_in
                - if old(self).state.stored_refill_slide(old(self).avail_in) { old(self).state.w_size as int } else { 0int },
            final(self).state.matches ==
                if old(self).state.stored_refill_slide(old(self).avail_in) && old(self).state.matches < 2 {
                    old(self).state.matches + 1
                } else { old(self).state.matches as int },
            final(self).state.insert == vstd::math::min(old(self).state.w_size as int,
                vstd::math::min(old(self).state.insert as int,
                    final(self).state.strstart as int - old(self).avail_in + final(self).avail_in)
                    + old(self).avail_in - final(self).avail_in),
            forall|i: int| 0 <= i < old(self).state.window.capacity_spec() ==>
                #[trigger] final(self).state.window.values()[i] ==
                    if final(self).state.strstart as int - old(self).avail_in + final(self).avail_in <= i < final(self).state.strstart {
                        input@.values(source_start@, (old(self).avail_in - final(self).avail_in) as nat)[
                            i - (final(self).state.strstart as int - old(self).avail_in + final(self).avail_in)]
                    } else if old(self).state.stored_refill_slide(old(self).avail_in)
                        && i < final(self).state.strstart as int - old(self).avail_in + final(self).avail_in {
                        old(self).state.window.values()[old(self).state.w_size + i]
                    } else { old(self).state.window.values()[i] },
            final(self).total_in as int + final(self).avail_in == old(self).total_in as int + old(self).avail_in,
            final(self).total_out as int + final(self).avail_out == old(self).total_out as int + old(self).avail_out,
            final(self).next_in.addr() as int + final(self).avail_in == old(self).next_in.addr() as int + old(self).avail_in,
            final(self).next_out.addr() as int + final(self).avail_out == old(self).next_out.addr() as int + old(self).avail_out,
            final(self).next_in@.provenance == old(self).next_in@.provenance,
            final(self).next_out@.provenance == old(self).next_out@.provenance,
            result ==> finish && final(self).avail_in == 0
                && final(self).state.block_start == final(self).state.strstart,
            mut_ref_future(output@).ptr() == output@.ptr(),
            mut_ref_future(output@).len() == output@.len(),
            mut_ref_future(output@).initialized(destination_start@,
                (old(self).avail_out - final(self).avail_out) as nat),
            forall|i: int| 0 <= i < output@.len()
                && !(destination_start@ <= i < destination_start@ + old(self).avail_out - final(self).avail_out) ==>
                #[trigger] mut_ref_future(output@).view().contents[i] == output@.view().contents[i],
            buffered_result(
                old(self).state.window.values().subrange(old(self).state.block_start as int, old(self).state.strstart as int)
                    + input@.values(source_start@, (old(self).avail_in - final(self).avail_in) as nat),
                final(self).state.window.values().subrange(final(self).state.block_start as int, final(self).state.strstart as int),
                crate::bit_specs::input_bits(mut_ref_future(output@).values(
                    destination_start@, (old(self).avail_out - final(self).avail_out) as nat))
                    + final(self).state.bit_writer.stream_bits(), result),
    ))]
    #[cfg_attr(verus_keep_ghost, verifier::rlimit(40))]
    pub(super) unsafe fn emit_stored_buffered_input(
        &mut self,
        no_flush: bool,
        finish: bool,
        #[cfg(verus_keep_ghost)] source_start: Ghost<nat>,
        #[cfg(verus_keep_ghost)] destination_start: Ghost<nat>,
        #[cfg(verus_keep_ghost)] input: Tracked<&PointsToSlice<u8>>,
        #[cfg(verus_keep_ghost)] output: Tracked<&mut PointsToSlice<u8>>,
    ) -> bool {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost initial = *self;
            let tracked destination = output.get();
        }
        #[cfg(verus_keep_ghost)]
        proof! { self.state.window.storage_values(); }
        let consumed = unsafe {
            self.buffer_stored_input(
                #[cfg(verus_keep_ghost)]
                source_start,
                #[cfg(verus_keep_ghost)]
                input,
            )
        };
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost accepted = initial.state.window.values().subrange(
                initial.state.block_start as int, initial.state.strstart as int)
                + input@.values(source_start@, consumed as nat);
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            self.state.window.storage_values();
            self.state.bit_writer.pending.release_frame();
            vstd::arithmetic::div_mod::lemma_small_mod(
                initial.total_in as nat + consumed as nat, core::ffi::c_ulong::MAX as nat + 1);
            vstd::arithmetic::div_mod::lemma_small_mod(
                initial.next_in.addr() as nat + consumed as nat, usize::MAX as nat + 1);
            assert(input@.values(source_start@, 0) =~= Seq::<u8>::empty());
            assert(self.state.bit_writer.stream_bits() =~= Seq::<bool>::empty());
            assert(self.state.window.values().subrange(
                self.state.block_start as int, self.state.strstart as int) == accepted);
            assert(crate::bit_specs::buffered_bits(self.state.bit_writer.bit_buffer, 0) =~= Seq::<bool>::empty());
        }
        let Some((length, last)) = self
            .state
            .plan_stored_buffered(self.avail_in, no_flush, finish)
        else {
            #[cfg(verus_keep_ghost)]
            proof! {
                assert(accepted.skip(0) =~= accepted);
                assert(crate::bit_specs::input_bits(destination.values(destination_start@, 0))
                    =~= Seq::<bool>::empty());
                assert(buffered_result(accepted, accepted, Seq::<bool>::empty(), false));
            }
            return false;
        };
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost queued = self.state.window.values().subrange(
                self.state.block_start as int, self.state.strstart as int);
            let ghost start = self.state.block_start as int;
        }
        self.state.emit_stored_buffered(length, last);
        #[cfg(verus_keep_ghost)]
        proof! {
            self.state.bit_writer.pending.release_frame();
            assert(self.state.window.values().subrange(start, start + length) =~= queued.take(length as int));
            assert(self.state.window.values().subrange(self.state.block_start as int, self.state.strstart as int)
                =~= queued.skip(length as int));
        }
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost wire = self.state.bit_writer.stream_bits();
            let ghost body = choose|body: Seq<u8>|
                crate::stored_block_specs::body(body, queued.take(length as int))
                && wire == crate::bit_specs::octet_padded(crate::block_header_specs::bits(
                    crate::block_header::BlockType::StoredBlock, last)) + #[trigger] crate::bit_specs::input_bits(body);
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(wire.len() > 0);
            assert(buffered_result(accepted, queued.skip(length as int), wire, last));
        }
        let written = unsafe {
            self.flush_to_raw_output(
                #[cfg(verus_keep_ghost)]
                destination_start,
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Tracked(&mut *destination)),
            )
        };
        #[cfg(verus_keep_ghost)]
        proof! {
            vstd::arithmetic::div_mod::lemma_small_mod(
                initial.next_out.addr() as nat + written as nat, usize::MAX as nat + 1);
            assert(crate::bit_specs::input_bits(destination.values(destination_start@, written as nat))
                + self.state.bit_writer.stream_bits() == wire);
        }
        let _ = (consumed, written);
        last
    }
}
