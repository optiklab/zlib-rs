use super::{state::Status, stored_raw_stream::BlockState, DeflateStreamView};
#[cfg(verus_keep_ghost)]
use super::{
    stored_direct_stream::{direct_batch, StoredDirectStep},
    State,
};
use crate::ReturnCode;
#[cfg(verus_keep_ghost)]
use vstd::{prelude::*, raw_slice::PointsToSlice};

#[cfg_attr(verus_keep_ghost, verus_verify)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires -2 <= f <= 6,
    ensures result == 2 * f - if f > 4 { 9int } else { 0int },
))]
pub(super) const fn rank_flush(f: i8) -> i8 {
    // Rank Z_BLOCK between Z_NO_FLUSH and Z_PARTIAL_FLUSH.
    f * 2 - if f > 4 { 9 } else { 0 }
}

#[cfg(verus_keep_ghost)]
verus! {
#[verifier::opaque]
// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (BFINAL and stored blocks).
// Internal composition of stored-block steps: accounts for window/input consumption, output,
// pending bytes, and completion.
pub(super) open spec fn controller_trace(
    window: Seq<u8>, range: (int, int), input: Seq<u8>, accepted: nat,
    queued: Seq<u8>, old_pending: Seq<u8>, output: Seq<u8>, pending: Seq<u8>, finished: bool,
) -> bool {
    exists|trace: Seq<StoredDirectStep>, wire: Seq<u8>, end: int, used: nat|
        range.0 <= end <= range.1
        && used <= accepted <= input.len()
        && (used > 0 ==> end == range.1)
        && queued == window.subrange(end, range.1) + input.subrange(used as int, accepted as int)
        && crate::bit_specs::input_bits(output) + crate::bit_specs::input_bits(pending)
            == crate::bit_specs::input_bits(old_pending) + crate::bit_specs::input_bits(wire)
        && #[trigger] direct_batch(trace, window, range.0, range.1, input, wire, end, used, finished)
}

proof fn establish_controller_trace(
    window: Seq<u8>, range: (int, int), input: Seq<u8>, accepted: nat,
    queued: Seq<u8>, old_pending: Seq<u8>, output: Seq<u8>, pending: Seq<u8>, finished: bool,
    trace: Seq<StoredDirectStep>, wire: Seq<u8>, end: int, used: nat,
)
    requires
        range.0 <= end <= range.1,
        used <= accepted <= input.len(),
        used > 0 ==> end == range.1,
        queued == window.subrange(end, range.1) + input.subrange(used as int, accepted as int),
        crate::bit_specs::input_bits(output) + crate::bit_specs::input_bits(pending)
            == crate::bit_specs::input_bits(old_pending) + crate::bit_specs::input_bits(wire),
        direct_batch(trace, window, range.0, range.1, input, wire, end, used, finished),
    ensures controller_trace(window, range, input, accepted, queued, old_pending, output, pending, finished),
{
    reveal(controller_trace);
}

proof fn prepend_controller_trace(
    window: Seq<u8>, range: (int, int), input: Seq<u8>, accepted: nat,
    queued: Seq<u8>, old_pending: Seq<u8>, prefix: Seq<u8>, suffix: Seq<u8>, pending: Seq<u8>, finished: bool,
)
    requires
        controller_trace(window, range, input, accepted, queued, Seq::empty(), suffix, pending, finished),
        crate::bit_specs::input_bits(prefix) == crate::bit_specs::input_bits(old_pending),
    ensures controller_trace(window, range, input, accepted, queued, old_pending, prefix + suffix, pending, finished),
{
    reveal(controller_trace);
    let (trace, wire, end, used) = choose|trace: Seq<StoredDirectStep>, wire: Seq<u8>, end: int, used: nat|
        range.0 <= end <= range.1
        && used <= accepted <= input.len()
        && (used > 0 ==> end == range.1)
        && queued == window.subrange(end, range.1) + input.subrange(used as int, accepted as int)
        && crate::bit_specs::input_bits(suffix) + crate::bit_specs::input_bits(pending)
            == crate::bit_specs::input_bits(Seq::empty()) + crate::bit_specs::input_bits(wire)
        && #[trigger] direct_batch(trace, window, range.0, range.1, input, wire, end, used, finished);
    crate::encoder_symbol_proofs::input_bits_concat(prefix, suffix);
    assert(crate::bit_specs::input_bits(prefix + suffix) + crate::bit_specs::input_bits(pending)
        =~= crate::bit_specs::input_bits(old_pending) + crate::bit_specs::input_bits(wire));
    establish_controller_trace(window, range, input, accepted, queued, old_pending,
        prefix + suffix, pending, finished, trace, wire, end, used);
}

impl<'a> State<'a> {
    // RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (BFINAL and stored blocks).
    // Internal state invariant for raw level-zero stored streams. Wrap mode, flush state, and
    // buffer layout are not RFC requirements.
    pub(super) open spec fn raw_stored_stream_valid(&self) -> bool {
        &&& self.wrap == 0 && self.level == 0 && self.lookahead == 0
        &&& matches!(self.status, Status::Init | Status::Busy | Status::Finish)
        &&& -2 <= self.last_flush <= 6
        &&& self.bit_writer.valid() && self.bit_writer.bits_valid == 0
        &&& self.bit_writer.pending.pending_spec() == 0 ==> self.bit_writer.pending.out_spec() == 0
        &&& 5 < self.bit_writer.pending.capacity_spec()
        &&& self.window.valid() && self.window.storage_initialized()
        &&& 512 <= self.w_size <= 32768
        &&& self.window_size == 2 * self.w_size
        &&& self.window.capacity_spec() == self.window_size
        &&& 0 <= self.block_start <= self.strstart <= self.window_size
        &&& self.insert <= self.w_size && self.insert <= self.strstart
        &&& self.status == Status::Finish ==>
            self.block_start == self.strstart && self.bit_writer.bits_used == 8
    }
}
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl<'a, 'storage> DeflateStreamView<'a, 'storage> {
    /// # Safety
    ///
    /// The fixed raw stored profile requires valid, disjoint State/input/output
    /// storage. The public controller validates pointers and positive output first.
    #[cfg_attr(verus_keep_ghost, verifier::spinoff_prover)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires
            flush == 0 || flush == 4,
            old(self).state.raw_stored_stream_valid(),
            old(self).state.status == Status::Finish ==> flush == 4,
            old(self).avail_out > 0,
            old(self).state.strstart as int - old(self).state.block_start + old(self).avail_in <= usize::MAX,
            old(self).total_in as int + old(self).avail_in <= core::ffi::c_ulong::MAX,
            old(self).total_out as int + old(self).avail_out <= core::ffi::c_ulong::MAX,
            destination_start@ <= output@.len(),
            output@.matches_range(old(self).next_out, destination_start@, old(self).avail_out as nat),
            old(self).state.window.pointer_spec().addr() + old(self).state.window.capacity_spec() <= old(self).next_out.addr()
                || old(self).next_out.addr() + old(self).avail_out <= old(self).state.window.pointer_spec().addr(),
            old(self).avail_in > 0 ==> input@.matches_range(old(self).next_in, source_start@, old(self).avail_in as nat),
            old(self).avail_in > 0 ==> input@.initialized(source_start@, old(self).avail_in as nat),
            old(self).avail_in > 0 ==> (
                old(self).next_in.addr() + old(self).avail_in <= old(self).next_out.addr()
                || old(self).next_out.addr() + old(self).avail_out <= old(self).next_in.addr()),
            old(self).avail_in > 0 ==> (
                input@.ptr().addr() + input@.len() <= old(self).state.window.pointer_spec().addr()
                || old(self).state.window.pointer_spec().addr() + old(self).state.window.capacity_spec() <= input@.ptr().addr()),
        ensures
            flush == 4 && old(self).state.status != Status::Finish
                && old(self).state.bit_writer.pending.pending_spec() == 0
                && old(self).state.stored_finish_fits(old(self).avail_in, old(self).avail_out)
                ==> result == ReturnCode::StreamEnd && old(self).avail_out - final(self).avail_out
                    == old(self).state.strstart as int - old(self).state.block_start + old(self).avail_in + 5,
            matches!(result, ReturnCode::Ok | ReturnCode::BufError | ReturnCode::StreamEnd),
            final(self).state.raw_stored_stream_valid(),
            (Self {
                next_in: old(self).next_in, avail_in: old(self).avail_in, total_in: old(self).total_in,
                next_out: old(self).next_out, avail_out: old(self).avail_out, total_out: old(self).total_out,
                state: old(self).state, ..*final(self)
            }) == *old(self),
            (State {
                status: old(self).state.status, last_flush: old(self).state.last_flush,
                bit_writer: old(self).state.bit_writer, window: old(self).state.window,
                matches: old(self).state.matches, strstart: old(self).state.strstart,
                insert: old(self).state.insert, block_start: old(self).state.block_start, ..*final(self).state
            }) == *old(self).state,
            mut_ref_future(old(self).state) == mut_ref_future(final(self).state),
            final(self).state.window.pointer_spec() == old(self).state.window.pointer_spec(),
            final(self).state.window.capacity_spec() == old(self).state.window.capacity_spec(),
            final(self).state.window.owns_storage() == old(self).state.window.owns_storage(),
            final(self).state.window.released() == old(self).state.window.released(),
            final(self).state.bit_writer.pending.pointer_spec() == old(self).state.bit_writer.pending.pointer_spec(),
            final(self).state.bit_writer.pending.capacity_spec() == old(self).state.bit_writer.pending.capacity_spec(),
            final(self).state.bit_writer.pending.owns_storage() == old(self).state.bit_writer.pending.owns_storage(),
            final(self).state.bit_writer.pending.released() == old(self).state.bit_writer.pending.released(),
            final(self).avail_in <= old(self).avail_in, final(self).avail_out <= old(self).avail_out,
            final(self).total_in as int + final(self).avail_in == old(self).total_in as int + old(self).avail_in,
            final(self).total_out as int + final(self).avail_out == old(self).total_out as int + old(self).avail_out,
            final(self).next_in.addr() as int + final(self).avail_in == old(self).next_in.addr() as int + old(self).avail_in,
            final(self).next_out.addr() as int + final(self).avail_out == old(self).next_out.addr() as int + old(self).avail_out,
            final(self).next_in@.provenance == old(self).next_in@.provenance,
            final(self).next_out@.provenance == old(self).next_out@.provenance,
            final(self).state.bit_writer.pending.pending_spec() > 0 ==> final(self).avail_out == 0,
            old(self).state.status == Status::Finish ==> final(self).state.status == Status::Finish,
            old(self).state.status == Status::Finish ==> final(self).avail_in == old(self).avail_in
                && crate::bit_specs::input_bits(mut_ref_future(output@).values(
                    destination_start@, (old(self).avail_out - final(self).avail_out) as nat))
                    + crate::bit_specs::input_bits(final(self).state.bit_writer.pending.bytes())
                    == crate::bit_specs::input_bits(old(self).state.bit_writer.pending.bytes()),
            result == ReturnCode::StreamEnd ==> flush == 4 && final(self).state.status == Status::Finish
                && final(self).avail_in == 0 && final(self).state.bit_writer.pending.pending_spec() == 0,
            result == ReturnCode::BufError ==> final(self).avail_in == old(self).avail_in,
            final(self).state.last_flush ==
                if result == ReturnCode::Ok && final(self).avail_out == 0 { -1int } else { flush as int },
            mut_ref_future(output@).ptr() == output@.ptr(),
            mut_ref_future(output@).len() == output@.len(),
            mut_ref_future(output@).initialized(destination_start@,
                (old(self).avail_out - final(self).avail_out) as nat),
            forall|i: int| 0 <= i < output@.len()
                && !(destination_start@ <= i < destination_start@ + old(self).avail_out - final(self).avail_out) ==>
                #[trigger] mut_ref_future(output@).view().contents[i] == output@.view().contents[i],
            controller_trace(old(self).state.window.values(),
                (old(self).state.block_start as int, old(self).state.strstart as int),
                input@.values(source_start@, old(self).avail_in as nat),
                (old(self).avail_in - final(self).avail_in) as nat,
                final(self).state.window.values().subrange(
                    final(self).state.block_start as int, final(self).state.strstart as int),
                old(self).state.bit_writer.pending.bytes(),
                mut_ref_future(output@).values(destination_start@, (old(self).avail_out - final(self).avail_out) as nat),
                final(self).state.bit_writer.pending.bytes(),
                final(self).state.status == Status::Finish && old(self).state.status != Status::Finish),
    ))]
    #[cfg_attr(verus_keep_ghost, verifier::rlimit(40))]
    pub(super) unsafe fn deflate_stored_raw_controller(
        &mut self,
        flush: i8,
        #[cfg(verus_keep_ghost)] source_start: Ghost<nat>,
        #[cfg(verus_keep_ghost)] destination_start: Ghost<nat>,
        #[cfg(verus_keep_ghost)] input: Tracked<&PointsToSlice<u8>>,
        #[cfg(verus_keep_ghost)] output: Tracked<&mut PointsToSlice<u8>>,
    ) -> ReturnCode {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost initial = *self;
            let tracked destination = output.get();
            let ghost original_input = input@.values(source_start@, initial.avail_in as nat);
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            self.state.window.storage_values();
            self.state.bit_writer.pending.release_frame();
            assert(self.state.bit_writer.stream_bits() =~=
                crate::bit_specs::input_bits(self.state.bit_writer.pending.bytes()));
            assert(input@.values(source_start@, 0) =~= Seq::<u8>::empty());
            assert(direct_batch(Seq::empty(), initial.state.window.values(),
                initial.state.block_start as int, initial.state.strstart as int,
                original_input, Seq::empty(), initial.state.block_start as int, 0, false)) by {
                reveal(direct_batch);
            }
            establish_controller_trace(initial.state.window.values(),
                (initial.state.block_start as int, initial.state.strstart as int),
                original_input, 0,
                self.state.window.values().subrange(self.state.block_start as int, self.state.strstart as int),
                initial.state.bit_writer.pending.bytes(), destination.values(destination_start@, 0),
                self.state.bit_writer.pending.bytes(), false, Seq::empty(), Seq::empty(),
                initial.state.block_start as int, 0);
        }
        let old_flush = self.state.last_flush;
        self.state.last_flush = flush;
        if !self.state.bit_writer.pending.pending().is_empty() {
            unsafe {
                self.flush_to_raw_output(
                    #[cfg(verus_keep_ghost)]
                    destination_start,
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Tracked(&mut *destination)),
                );
            }
            #[cfg(verus_keep_ghost)]
            proof! {
                self.state.bit_writer.pending.release_frame();
                vstd::arithmetic::div_mod::lemma_small_mod(
                    initial.next_out.addr() as nat + (initial.avail_out - self.avail_out) as nat,
                    usize::MAX as nat + 1);
                assert(self.state.bit_writer.stream_bits() =~=
                    crate::bit_specs::input_bits(self.state.bit_writer.pending.bytes()));
                establish_controller_trace(initial.state.window.values(),
                    (initial.state.block_start as int, initial.state.strstart as int),
                    original_input, 0,
                    self.state.window.values().subrange(self.state.block_start as int, self.state.strstart as int),
                    initial.state.bit_writer.pending.bytes(),
                    destination.values(destination_start@, (initial.avail_out - self.avail_out) as nat),
                    self.state.bit_writer.pending.bytes(), false, Seq::empty(), Seq::empty(),
                    initial.state.block_start as int, 0);
            }
            if self.avail_out == 0 {
                self.state.last_flush = -1;
                return ReturnCode::Ok;
            }
        } else if self.avail_in == 0 && rank_flush(flush) <= rank_flush(old_flush) && flush != 4 {
            return ReturnCode::BufError;
        }
        if matches!(self.state.status, Status::Finish) && self.avail_in != 0 {
            return ReturnCode::BufError;
        }
        if matches!(self.state.status, Status::Init) {
            self.state.status = Status::Busy;
        }
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost drained = (initial.avail_out - self.avail_out) as nat;
            let ghost drained_output = *destination;
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            self.state.bit_writer.pending.release_frame();
            assert(self.state.bit_writer.pending.bytes() =~= Seq::<u8>::empty());
            assert(crate::bit_specs::input_bits(destination.values(destination_start@, drained))
                =~= crate::bit_specs::input_bits(initial.state.bit_writer.pending.bytes()));
        }
        if self.avail_in != 0 || (flush == 4 && !matches!(self.state.status, Status::Finish)) {
            #[cfg(verus_keep_ghost)]
            proof! { assert(self.state.status == Status::Busy); }
            let result = unsafe {
                self.run_stored_raw_controller(
                    flush,
                    #[cfg(verus_keep_ghost)]
                    source_start,
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Ghost(destination_start@ + drained)),
                    #[cfg(verus_keep_ghost)]
                    input,
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Tracked(&mut *destination)),
                )
            };
            #[cfg(verus_keep_ghost)]
            proof! {
                self.state.window.storage_values();
                self.state.bit_writer.pending.release_frame();
                let written = (initial.avail_out - self.avail_out) as nat;
                let consumed = (initial.avail_in - self.avail_in) as nat;
                let prefix = destination.values(destination_start@, drained);
                let suffix = destination.values(destination_start@ + drained, (written - drained) as nat);
                let bytes = destination.values(destination_start@, written);
                assert forall|i: int| 0 <= i < drained implies
                    #[trigger] destination.view().contents[destination_start@ + i]
                        == drained_output.view().contents[destination_start@ + i] by {}
                assert(prefix =~= drained_output.values(destination_start@, drained));
                assert(bytes =~= prefix + suffix);
                prepend_controller_trace(initial.state.window.values(),
                    (initial.state.block_start as int, initial.state.strstart as int),
                    original_input, consumed,
                    self.state.window.values().subrange(self.state.block_start as int, self.state.strstart as int),
                    initial.state.bit_writer.pending.bytes(), prefix, suffix,
                    self.state.bit_writer.pending.bytes(), self.state.status == Status::Finish);
                assert forall|i: int| 0 <= i < written implies
                    #[trigger] destination.view().contents[destination_start@ + i].is_init() by {
                    if i < drained {
                        assert(drained_output.view().contents[destination_start@ + i].is_init());
                    }
                }
            }
            return result;
        }
        if flush != 4 {
            return ReturnCode::Ok;
        }
        #[cfg(verus_keep_ghost)]
        proof_decl! { let ghost finished_output = *destination; }
        unsafe {
            self.flush_to_raw_output(
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Ghost(destination_start@ + (initial.avail_out - self.avail_out) as nat)),
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Tracked(&mut *destination)),
            );
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            self.state.bit_writer.pending.release_frame();
            assert(self.state.bit_writer.pending.bytes() =~= Seq::<u8>::empty());
            assert(destination.values(destination_start@, (initial.avail_out - self.avail_out) as nat)
                =~= finished_output.values(destination_start@, (initial.avail_out - self.avail_out) as nat));
        }
        assert_eq!(self.state.bit_writer.bits_valid, 0, "bi_buf not flushed");
        ReturnCode::StreamEnd
    }

    /// # Safety
    ///
    /// Requires the raw controller's disjoint resources after Pending is drained.
    #[cfg_attr(verus_keep_ghost, verifier::spinoff_prover)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires
            flush == 0 || flush == 4,
            old(self).state.raw_stored_stream_valid(),
            old(self).state.status == Status::Busy, old(self).state.last_flush == flush,
            old(self).state.bit_writer.pending.pending_spec() == 0,
            old(self).avail_out > 0,
            old(self).state.strstart as int - old(self).state.block_start + old(self).avail_in <= usize::MAX,
            old(self).total_in as int + old(self).avail_in <= core::ffi::c_ulong::MAX,
            old(self).total_out as int + old(self).avail_out <= core::ffi::c_ulong::MAX,
            destination_start@ <= output@.len(),
            output@.matches_range(old(self).next_out, destination_start@, old(self).avail_out as nat),
            old(self).state.window.pointer_spec().addr() + old(self).state.window.capacity_spec() <= old(self).next_out.addr()
                || old(self).next_out.addr() + old(self).avail_out <= old(self).state.window.pointer_spec().addr(),
            old(self).avail_in > 0 ==> input@.matches_range(old(self).next_in, source_start@, old(self).avail_in as nat),
            old(self).avail_in > 0 ==> input@.initialized(source_start@, old(self).avail_in as nat),
            old(self).avail_in > 0 ==> (
                old(self).next_in.addr() + old(self).avail_in <= old(self).next_out.addr()
                || old(self).next_out.addr() + old(self).avail_out <= old(self).next_in.addr()),
            old(self).avail_in > 0 ==> (
                input@.ptr().addr() + input@.len() <= old(self).state.window.pointer_spec().addr()
                || old(self).state.window.pointer_spec().addr() + old(self).state.window.capacity_spec() <= input@.ptr().addr()),
        ensures
            flush == 4 && old(self).state.stored_finish_fits(old(self).avail_in, old(self).avail_out)
                ==> result == ReturnCode::StreamEnd && old(self).avail_out - final(self).avail_out
                    == old(self).state.strstart as int - old(self).state.block_start + old(self).avail_in + 5,
            result == ReturnCode::Ok || result == ReturnCode::StreamEnd,
            final(self).state.raw_stored_stream_valid(),
            (Self {
                next_in: old(self).next_in, avail_in: old(self).avail_in, total_in: old(self).total_in,
                next_out: old(self).next_out, avail_out: old(self).avail_out, total_out: old(self).total_out,
                state: old(self).state, ..*final(self)
            }) == *old(self),
            (State {
                status: old(self).state.status, last_flush: old(self).state.last_flush,
                bit_writer: old(self).state.bit_writer, window: old(self).state.window,
                matches: old(self).state.matches, strstart: old(self).state.strstart,
                insert: old(self).state.insert, block_start: old(self).state.block_start, ..*final(self).state
            }) == *old(self).state,
            mut_ref_future(old(self).state) == mut_ref_future(final(self).state),
            final(self).state.window.pointer_spec() == old(self).state.window.pointer_spec(),
            final(self).state.window.capacity_spec() == old(self).state.window.capacity_spec(),
            final(self).state.window.owns_storage() == old(self).state.window.owns_storage(),
            final(self).state.window.released() == old(self).state.window.released(),
            final(self).state.bit_writer.pending.pointer_spec() == old(self).state.bit_writer.pending.pointer_spec(),
            final(self).state.bit_writer.pending.capacity_spec() == old(self).state.bit_writer.pending.capacity_spec(),
            final(self).state.bit_writer.pending.owns_storage() == old(self).state.bit_writer.pending.owns_storage(),
            final(self).state.bit_writer.pending.released() == old(self).state.bit_writer.pending.released(),
            final(self).avail_in <= old(self).avail_in, final(self).avail_out <= old(self).avail_out,
            final(self).total_in as int + final(self).avail_in == old(self).total_in as int + old(self).avail_in,
            final(self).total_out as int + final(self).avail_out == old(self).total_out as int + old(self).avail_out,
            final(self).next_in.addr() as int + final(self).avail_in == old(self).next_in.addr() as int + old(self).avail_in,
            final(self).next_out.addr() as int + final(self).avail_out == old(self).next_out.addr() as int + old(self).avail_out,
            final(self).next_in@.provenance == old(self).next_in@.provenance,
            final(self).next_out@.provenance == old(self).next_out@.provenance,
            final(self).state.bit_writer.pending.pending_spec() > 0 ==> final(self).avail_out == 0,
            result == ReturnCode::StreamEnd ==> flush == 4 && final(self).state.status == Status::Finish
                && final(self).avail_in == 0 && final(self).state.bit_writer.pending.pending_spec() == 0,
            final(self).state.last_flush ==
                if result == ReturnCode::Ok && final(self).avail_out == 0 { -1int } else { flush as int },
            mut_ref_future(output@).ptr() == output@.ptr(),
            mut_ref_future(output@).len() == output@.len(),
            mut_ref_future(output@).initialized(destination_start@,
                (old(self).avail_out - final(self).avail_out) as nat),
            forall|i: int| 0 <= i < output@.len()
                && !(destination_start@ <= i < destination_start@ + old(self).avail_out - final(self).avail_out) ==>
                #[trigger] mut_ref_future(output@).view().contents[i] == output@.view().contents[i],
            controller_trace(old(self).state.window.values(),
                (old(self).state.block_start as int, old(self).state.strstart as int),
                input@.values(source_start@, old(self).avail_in as nat),
                (old(self).avail_in - final(self).avail_in) as nat,
                final(self).state.window.values().subrange(
                    final(self).state.block_start as int, final(self).state.strstart as int),
                Seq::empty(),
                mut_ref_future(output@).values(destination_start@, (old(self).avail_out - final(self).avail_out) as nat),
                final(self).state.bit_writer.pending.bytes(), final(self).state.status == Status::Finish),
    ))]
    unsafe fn run_stored_raw_controller(
        &mut self,
        flush: i8,
        #[cfg(verus_keep_ghost)] source_start: Ghost<nat>,
        #[cfg(verus_keep_ghost)] destination_start: Ghost<nat>,
        #[cfg(verus_keep_ghost)] input: Tracked<&PointsToSlice<u8>>,
        #[cfg(verus_keep_ghost)] output: Tracked<&mut PointsToSlice<u8>>,
    ) -> ReturnCode {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost initial = *self;
            let tracked destination = output.get();
        }
        #[cfg(verus_keep_ghost)]
        proof! { self.state.window.storage_values(); }
        let block = unsafe {
            self.deflate_stored_raw(
                flush == 4,
                #[cfg(verus_keep_ghost)]
                source_start,
                #[cfg(verus_keep_ghost)]
                destination_start,
                #[cfg(verus_keep_ghost)]
                input,
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Tracked(&mut *destination)),
            )
        };
        if matches!(block, BlockState::FinishStarted | BlockState::FinishDone) {
            self.state.status = Status::Finish;
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            self.state.window.storage_values();
            self.state.bit_writer.pending.release_frame();
            let consumed = (initial.avail_in - self.avail_in) as nat;
            let bytes = destination.values(destination_start@, (initial.avail_out - self.avail_out) as nat);
            let wire = bytes + self.state.bit_writer.pending.bytes();
            let original_input = input@.values(source_start@, initial.avail_in as nat);
            let (trace, end, used, last) = choose|
                trace: Seq<StoredDirectStep>, end: int, used: nat, last: bool|
                last == (block != BlockState::NeedMore)
                && initial.state.block_start <= end <= initial.state.strstart
                && used <= consumed
                && (used > 0 ==> end == initial.state.strstart)
                && self.state.window.values().subrange(self.state.block_start as int, self.state.strstart as int)
                    == initial.state.window.values().subrange(end, initial.state.strstart as int)
                        + input@.values(source_start@ + used, (consumed - used) as nat)
                && #[trigger] direct_batch(trace, initial.state.window.values(),
                    initial.state.block_start as int, initial.state.strstart as int,
                    original_input, wire, end, used, last);
            crate::encoder_symbol_proofs::input_bits_concat(bytes, self.state.bit_writer.pending.bytes());
            assert(input@.values(source_start@ + used, (consumed - used) as nat)
                =~= original_input.subrange(used as int, consumed as int));
            establish_controller_trace(initial.state.window.values(),
                (initial.state.block_start as int, initial.state.strstart as int),
                original_input, consumed,
                self.state.window.values().subrange(self.state.block_start as int, self.state.strstart as int),
                Seq::empty(), bytes, self.state.bit_writer.pending.bytes(), last, trace, wire, end, used);
        }
        if matches!(block, BlockState::NeedMore | BlockState::FinishStarted) {
            if self.avail_out == 0 {
                self.state.last_flush = -1;
            }
            return ReturnCode::Ok;
        }
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost finished_output = *destination;
            let ghost finished_next = self.next_out;
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            self.state.bit_writer.pending.release_frame();
            assert(self.state.bit_writer.pending.bytes() =~= Seq::<u8>::empty());
        }
        unsafe {
            self.flush_to_raw_output(
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Ghost(destination_start@ + (initial.avail_out - self.avail_out) as nat)),
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Tracked(&mut *destination)),
            );
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            self.state.bit_writer.pending.release_frame();
            assert(self.state.bit_writer.pending.bytes() =~= Seq::<u8>::empty());
            vstd::arithmetic::div_mod::lemma_small_mod(finished_next.addr() as nat, usize::MAX as nat + 1);
            assert(self.next_out.addr() == finished_next.addr());
            assert(destination.values(destination_start@, (initial.avail_out - self.avail_out) as nat)
                =~= finished_output.values(destination_start@, (initial.avail_out - self.avail_out) as nat));
        }
        assert_eq!(self.state.bit_writer.bits_valid, 0, "bi_buf not flushed");
        ReturnCode::StreamEnd
    }
}
