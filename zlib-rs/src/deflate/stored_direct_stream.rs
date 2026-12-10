use super::DeflateStreamView;
#[cfg(verus_keep_ghost)]
use vstd::{prelude::*, raw_slice::PointsToSlice};

#[cfg(verus_keep_ghost)]
verus! {
pub(super) struct StoredDirectStep {
    pub output_end: nat,
    pub input_end: nat,
    pub window_end: int,
    pub last: bool,
    pub body: Seq<u8>,
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (BFINAL, LEN/NLEN, and stored bytes).
// Models one aligned stored block assembled from window bytes and input bytes, with byte counts and
// final-flag constraints.
pub(super) open spec fn direct_step(
    trace: Seq<StoredDirectStep>, window: Seq<u8>, window_start: int, window_limit: int,
    input: Seq<u8>, wire: Seq<u8>, i: int,
) -> bool {
    let step = trace[i];
    let out_start = if i == 0 { 0nat } else { trace[i - 1].output_end };
    let in_start = if i == 0 { 0nat } else { trace[i - 1].input_end };
    let win_start = if i == 0 { window_start } else { trace[i - 1].window_end };
    &&& out_start + 5 <= step.output_end <= wire.len()
    &&& 0 <= win_start <= step.window_end <= window_limit
    &&& in_start <= step.input_end <= input.len()
    &&& (step.input_end > in_start ==> step.window_end == window_limit)
    &&& step.output_end - out_start == 5 + step.window_end - win_start + step.input_end - in_start
    &&& (i + 1 < trace.len() ==> !step.last)
    &&& crate::stored_block_specs::body(step.body,
        window.subrange(win_start, step.window_end) + input.subrange(in_start as int, step.input_end as int))
    &&& crate::bit_specs::input_bits(wire.subrange(out_start as int, step.output_end as int))
        == crate::bit_specs::octet_padded(crate::block_header_specs::bits(
            crate::block_header::BlockType::StoredBlock, step.last)) + crate::bit_specs::input_bits(step.body)
}

#[verifier::opaque]
// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (BFINAL, LEN/NLEN, and stored bytes).
// Composes stored-block steps and relates final input/output positions to the final block flag.
pub(super) open spec fn direct_batch(
    trace: Seq<StoredDirectStep>, window: Seq<u8>, window_start: int, window_limit: int,
    input: Seq<u8>, wire: Seq<u8>, window_end: int, input_used: nat, finished: bool,
) -> bool {
    &&& 0 <= window_start <= window_end <= window_limit <= window.len()
    &&& input_used <= input.len()
    &&& (trace.len() == 0 ==> window_end == window_start && input_used == 0 && wire.len() == 0 && !finished)
    &&& (trace.len() > 0 ==> trace.last().window_end == window_end
        && trace.last().input_end == input_used && trace.last().output_end == wire.len()
        && trace.last().last == finished)
    &&& forall|i: int| 0 <= i < trace.len() ==>
        #[trigger] direct_step(trace, window, window_start, window_limit, input, wire, i)
}

pub(super) proof fn append_direct_batch(
    trace: Seq<StoredDirectStep>, window: Seq<u8>, window_start: int, window_limit: int,
    input: Seq<u8>, previous_wire: Seq<u8>, wire: Seq<u8>,
    win_start: int, in_start: nat, step: StoredDirectStep,
)
    requires
        direct_batch(trace, window, window_start, window_limit, input, previous_wire, win_start, in_start, false),
        wire.take(previous_wire.len() as int) == previous_wire,
        previous_wire.len() + 5 <= wire.len(),
        step.output_end == wire.len(),
        win_start <= step.window_end <= window_limit,
        in_start <= step.input_end <= input.len(),
        step.input_end > in_start ==> step.window_end == window_limit,
        wire.len() - previous_wire.len() == 5 + step.window_end - win_start + step.input_end - in_start,
        crate::stored_block_specs::body(step.body,
            window.subrange(win_start, step.window_end) + input.subrange(in_start as int, step.input_end as int)),
        crate::bit_specs::input_bits(wire.subrange(previous_wire.len() as int, wire.len() as int))
            == crate::bit_specs::octet_padded(crate::block_header_specs::bits(
                crate::block_header::BlockType::StoredBlock, step.last)) + crate::bit_specs::input_bits(step.body),
    ensures direct_batch(trace.push(step), window, window_start, window_limit, input, wire,
        step.window_end, step.input_end, step.last),
{
    reveal(direct_batch);
    let next = trace.push(step);
    assert forall|i: int| 0 <= i < next.len() implies
        #[trigger] direct_step(next, window, window_start, window_limit, input, wire, i) by {
        if i < trace.len() {
            assert(direct_step(trace, window, window_start, window_limit, input, previous_wire, i));
            let start = if i == 0 { 0int } else { trace[i - 1].output_end as int };
            assert(wire.subrange(start, trace[i].output_end as int)
                =~= previous_wire.subrange(start, trace[i].output_end as int));
        }
    }
}
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl<'a, 'storage> DeflateStreamView<'a, 'storage> {
    /// # Safety
    ///
    /// The queued Window bytes and available input/output must be valid and
    /// disjoint for every selected block. No wrapper checksum is updated.
    #[cfg_attr(verus_keep_ghost, verifier::spinoff_prover)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires
            minimum > 0,
            old(self).state.bit_writer.valid(),
            old(self).state.bit_writer.bits_valid == 0,
            old(self).state.bit_writer.pending.pending_spec() == 0,
            old(self).state.bit_writer.pending.out_spec() as int + 5
                <= old(self).state.bit_writer.pending.capacity_spec(),
            old(self).state.window.valid(), old(self).state.window.storage_initialized(),
            0 <= old(self).state.block_start <= old(self).state.strstart <= old(self).state.window.capacity_spec(),
            old(self).state.strstart <= isize::MAX,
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
        ensures
            finish && !no_flush && old(self).state.stored_finish_fits(old(self).avail_in, old(self).avail_out)
                ==> result && old(self).avail_out - final(self).avail_out
                    == old(self).state.strstart as int - old(self).state.block_start + old(self).avail_in + 5,
            mut_ref_future(old(self).state) == mut_ref_future(final(self).state),
            (Self {
                next_in: old(self).next_in, avail_in: old(self).avail_in, total_in: old(self).total_in,
                next_out: old(self).next_out, avail_out: old(self).avail_out, total_out: old(self).total_out,
                state: old(self).state, ..*final(self)
            }) == *old(self),
            final(self).state.same_non_buffered_state(&old(self).state),
            final(self).state.bit_writer.valid(),
            final(self).state.bit_writer.bits_valid == 0,
            final(self).state.bit_writer.pending.pending_spec() == 0,
            old(self).state.bit_writer.pending.out_spec() == 0 ==>
                final(self).state.bit_writer.pending.out_spec() == 0,
            final(self).state.bit_writer.pending.out_spec() as int + 5
                <= final(self).state.bit_writer.pending.capacity_spec(),
            final(self).state.bit_writer.pending.pointer_spec() == old(self).state.bit_writer.pending.pointer_spec(),
            final(self).state.bit_writer.pending.capacity_spec() == old(self).state.bit_writer.pending.capacity_spec(),
            final(self).state.bit_writer.pending.owns_storage() == old(self).state.bit_writer.pending.owns_storage(),
            final(self).state.bit_writer.pending.released() == old(self).state.bit_writer.pending.released(),
            old(self).state.block_start <= final(self).state.block_start <= old(self).state.strstart,
            final(self).avail_in <= old(self).avail_in,
            final(self).avail_out <= old(self).avail_out,
            final(self).avail_in < old(self).avail_in ==> final(self).state.block_start == old(self).state.strstart,
            final(self).total_in as int + final(self).avail_in == old(self).total_in as int + old(self).avail_in,
            final(self).total_out as int + final(self).avail_out == old(self).total_out as int + old(self).avail_out,
            final(self).next_in.addr() as int + final(self).avail_in == old(self).next_in.addr() as int + old(self).avail_in,
            final(self).next_out.addr() as int + final(self).avail_out == old(self).next_out.addr() as int + old(self).avail_out,
            final(self).next_in@.provenance == old(self).next_in@.provenance,
            final(self).next_out@.provenance == old(self).next_out@.provenance,
            result ==> finish && final(self).avail_in == 0
                && final(self).state.block_start == final(self).state.strstart
                && final(self).avail_out < old(self).avail_out,
            !result ==> final(self).state.stored_direct_selection(
                final(self).avail_in, final(self).avail_out, minimum, no_flush, finish).is_none(),
            mut_ref_future(output@).ptr() == output@.ptr(),
            mut_ref_future(output@).len() == output@.len(),
            mut_ref_future(output@).initialized(destination_start@,
                (old(self).avail_out - final(self).avail_out) as nat),
            forall|i: int| 0 <= i < output@.len()
                && !(destination_start@ <= i < destination_start@ + old(self).avail_out - final(self).avail_out) ==>
                #[trigger] mut_ref_future(output@).view().contents[i] == output@.view().contents[i],
            exists|trace: Seq<StoredDirectStep>| #[trigger] direct_batch(
                trace, old(self).state.window.values(), old(self).state.block_start as int, old(self).state.strstart as int,
                input@.values(source_start@, old(self).avail_in as nat),
                mut_ref_future(output@).values(destination_start@, (old(self).avail_out - final(self).avail_out) as nat),
                final(self).state.block_start as int, (old(self).avail_in - final(self).avail_in) as nat, result),
    ))]
    #[cfg_attr(verus_keep_ghost, verifier::rlimit(40))]
    pub(super) unsafe fn emit_stored_direct_batch(
        &mut self,
        minimum: usize,
        no_flush: bool,
        finish: bool,
        #[cfg(verus_keep_ghost)] source_start: Ghost<nat>,
        #[cfg(verus_keep_ghost)] destination_start: Ghost<nat>,
        #[cfg(verus_keep_ghost)] input: Tracked<&PointsToSlice<u8>>,
        #[cfg(verus_keep_ghost)] output: Tracked<&mut PointsToSlice<u8>>,
    ) -> bool {
        #[cfg(verus_keep_ghost)]
        verus_exec_expr!({
            hide(super::State::stored_finish_fits);
        });
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let tracked destination = output.get();
            let ghost initial = *self;
            let ghost initial_output = *destination;
            let ghost mut trace = Seq::<StoredDirectStep>::empty();
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            self.state.window.storage_values();
            assert(direct_batch(trace, initial.state.window.values(),
                initial.state.block_start as int, initial.state.strstart as int,
                input@.values(source_start@, initial.avail_in as nat),
                destination.values(destination_start@, 0), initial.state.block_start as int, 0, false)) by {
                reveal(direct_batch);
            }
        }
        #[cfg_attr(verus_keep_ghost, verus_spec(
            invariant
                minimum > 0,
                initial == *old(self),
                mut_ref_future(initial.state) == mut_ref_future(self.state),
                initial_output == *output@,
                finish && !no_flush && initial.state.stored_finish_fits(initial.avail_in, initial.avail_out)
                    ==> self.avail_in == initial.avail_in && self.avail_out == initial.avail_out
                        && self.state.block_start == initial.state.block_start,
                mut_ref_future(output@) == mut_ref_future(destination),
                initial.state.window.values().len() == initial.state.window.capacity_spec(),
                direct_batch(trace, initial.state.window.values(), initial.state.block_start as int, initial.state.strstart as int,
                    input@.values(source_start@, initial.avail_in as nat),
                    destination.values(destination_start@, (initial.avail_out - self.avail_out) as nat),
                    self.state.block_start as int, (initial.avail_in - self.avail_in) as nat, false),
                (Self {
                    next_in: initial.next_in, avail_in: initial.avail_in, total_in: initial.total_in,
                    next_out: initial.next_out, avail_out: initial.avail_out, total_out: initial.total_out,
                    state: initial.state, ..*self
                }) == initial,
                self.state.same_non_buffered_state(&initial.state),
                self.state.bit_writer.valid(),
                self.state.bit_writer.bits_valid == 0,
                self.state.bit_writer.pending.pending_spec() == 0,
                initial.state.bit_writer.pending.out_spec() == 0 ==>
                    self.state.bit_writer.pending.out_spec() == 0,
                self.state.bit_writer.pending.out_spec() as int + 5 <= self.state.bit_writer.pending.capacity_spec(),
                self.state.bit_writer.pending.pointer_spec() == initial.state.bit_writer.pending.pointer_spec(),
                self.state.bit_writer.pending.capacity_spec() == initial.state.bit_writer.pending.capacity_spec(),
                self.state.bit_writer.pending.owns_storage() == initial.state.bit_writer.pending.owns_storage(),
                self.state.bit_writer.pending.released() == initial.state.bit_writer.pending.released(),
                self.state.window.valid(), self.state.window.storage_initialized(),
                0 <= initial.state.block_start <= self.state.block_start <= self.state.strstart,
                self.state.strstart <= self.state.window.capacity_spec(),
                self.state.strstart <= isize::MAX,
                self.state.strstart as int - self.state.block_start + self.avail_in <= usize::MAX,
                self.avail_in <= initial.avail_in, self.avail_out <= initial.avail_out,
                self.avail_in < initial.avail_in ==> self.state.block_start == self.state.strstart,
                self.total_in as int + self.avail_in == initial.total_in as int + initial.avail_in,
                self.total_out as int + self.avail_out == initial.total_out as int + initial.avail_out,
                self.total_in as int + self.avail_in <= core::ffi::c_ulong::MAX,
                self.total_out as int + self.avail_out <= core::ffi::c_ulong::MAX,
                self.next_in.addr() as int + self.avail_in == initial.next_in.addr() as int + initial.avail_in,
                self.next_out.addr() as int + self.avail_out == initial.next_out.addr() as int + initial.avail_out,
                self.next_in@.provenance == initial.next_in@.provenance,
                self.next_out@.provenance == initial.next_out@.provenance,
                destination.ptr() == initial_output.ptr(), destination.len() == initial_output.len(),
                destination_start@ + initial.avail_out <= destination.len(),
                destination.matches_range(self.next_out,
                    (destination_start@ + initial.avail_out - self.avail_out) as nat, self.avail_out as nat),
                destination.initialized(destination_start@, (initial.avail_out - self.avail_out) as nat),
                forall|i: int| 0 <= i < destination.len()
                    && !(destination_start@ <= i < destination_start@ + initial.avail_out - self.avail_out) ==>
                    #[trigger] destination.view().contents[i] == initial_output.view().contents[i],
                self.state.window.pointer_spec().addr() + self.state.window.capacity_spec() <= self.next_out.addr()
                    || self.next_out.addr() + self.avail_out <= self.state.window.pointer_spec().addr(),
                self.avail_in > 0 ==> input@.matches_range(self.next_in,
                    (source_start@ + initial.avail_in - self.avail_in) as nat, self.avail_in as nat),
                self.avail_in > 0 ==> input@.initialized(
                    (source_start@ + initial.avail_in - self.avail_in) as nat, self.avail_in as nat),
                self.avail_in > 0 ==> (
                    self.next_in.addr() + self.avail_in <= self.next_out.addr()
                    || self.next_out.addr() + self.avail_out <= self.next_in.addr()),
            decreases self.avail_out,
        ))]
        loop {
            #[cfg(verus_keep_ghost)]
            proof! {
                assert(finish && !no_flush
                    && initial.state.stored_finish_fits(initial.avail_in, initial.avail_out)
                    ==> self.state.stored_direct_selection(
                        self.avail_in, self.avail_out, minimum, no_flush, finish)
                        == Some(((self.state.strstart as int - self.state.block_start + self.avail_in) as usize,
                            (self.state.strstart as int - self.state.block_start) as usize, true))) by {
                    reveal(super::State::stored_finish_fits);
                }
            }
            let Some((length, left, last)) = self.state.plan_stored_direct(
                self.avail_in,
                self.avail_out,
                minimum,
                no_flush,
                finish,
            ) else {
                return false;
            };
            #[cfg(verus_keep_ghost)]
            proof_decl! {
                let ghost before = *self;
                let ghost before_output = *destination;
                let ghost previous_trace = trace;
            }
            // SAFETY: the planner reserves the header and bounds both payload sources.
            unsafe {
                self.emit_stored_direct(
                    length, left, last,
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Ghost((source_start@ + initial.avail_in - self.avail_in) as nat)),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Ghost((destination_start@ + initial.avail_out - self.avail_out) as nat)),
                    #[cfg(verus_keep_ghost)]
                    input,
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Tracked(&mut *destination)),
                )
            };
            #[cfg(verus_keep_ghost)]
            proof! {
                let consumed = (before.avail_in - self.avail_in) as nat;
                vstd::arithmetic::div_mod::lemma_small_mod(
                    before.total_in as nat + consumed, core::ffi::c_ulong::MAX as nat + 1);
                vstd::arithmetic::div_mod::lemma_small_mod(
                    before.next_in.addr() as nat + consumed, usize::MAX as nat + 1);
                vstd::arithmetic::div_mod::lemma_small_mod(
                    before.next_out.addr() as nat + length as nat + 5, usize::MAX as nat + 1);
                assert forall|i: int| 0 <= i < initial.avail_out - self.avail_out implies
                    #[trigger] destination.view().contents[destination_start@ + i].is_init() by {
                    if i < initial.avail_out - before.avail_out {
                        assert(destination.view().contents[destination_start@ + i]
                            == before_output.view().contents[destination_start@ + i]);
                    }
                }
                let out_start = (initial.avail_out - before.avail_out) as nat;
                let out_end = (initial.avail_out - self.avail_out) as nat;
                let in_start = (initial.avail_in - before.avail_in) as nat;
                let in_end = (initial.avail_in - self.avail_in) as nat;
                let all_input = input@.values(source_start@, initial.avail_in as nat);
                let copied = if consumed > 0 {
                    input@.values(source_start@ + in_start, consumed)
                } else { Seq::<u8>::empty() };
                assert(copied =~= all_input.subrange(in_start as int, in_end as int));
                let payload = before.state.window.values().subrange(
                    before.state.block_start as int, self.state.block_start as int) + copied;
                let emitted = destination.values(destination_start@ + out_start, length as nat + 5);
                let body = choose|body: Seq<u8>|
                    crate::stored_block_specs::body(body, payload)
                    && crate::bit_specs::input_bits(emitted) ==
                        crate::bit_specs::octet_padded(crate::block_header_specs::bits(
                            crate::block_header::BlockType::StoredBlock, last)) + #[trigger] crate::bit_specs::input_bits(body);
                let wire = destination.values(destination_start@, out_end);
                let previous_wire = before_output.values(destination_start@, out_start);
                assert(wire.take(out_start as int) =~= previous_wire);
                assert(wire.subrange(out_start as int, out_end as int) =~= emitted);
                let step = StoredDirectStep {
                    output_end: out_end, input_end: in_end,
                    window_end: self.state.block_start as int, last, body,
                };
                append_direct_batch(previous_trace, initial.state.window.values(),
                    initial.state.block_start as int, initial.state.strstart as int,
                    all_input, previous_wire, wire, before.state.block_start as int, in_start, step);
                trace = trace.push(step);
            }
            if last {
                return true;
            }
        }
    }

    /// # Safety
    ///
    /// Input, Window and output ranges must satisfy the stored-block selection
    /// bounds and remain valid and disjoint. No wrapper checksum is updated.
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires
            old(self).state.bit_writer.valid(),
            old(self).state.bit_writer.bits_valid == 0,
            old(self).state.bit_writer.pending.pending_spec() == 0,
            old(self).state.bit_writer.pending.out_spec() as int + 5
                <= old(self).state.bit_writer.pending.capacity_spec(),
            old(self).state.window.valid(), old(self).state.window.storage_initialized(),
            0 <= old(self).state.block_start <= old(self).state.strstart <= old(self).state.window.capacity_spec(),
            old(self).state.strstart <= isize::MAX,
            left == old(self).state.strstart as int - old(self).state.block_start,
            length <= 65535,
            length <= left as int + old(self).avail_in,
            length as int + 5 <= old(self).avail_out,
            old(self).total_out as int + length + 5 <= core::ffi::c_ulong::MAX,
            destination_start@ <= output@.len(),
            output@.matches_range(old(self).next_out, destination_start@, old(self).avail_out as nat),
            old(self).state.window.pointer_spec().addr() + old(self).state.window.capacity_spec() <= old(self).next_out.addr()
                || old(self).next_out.addr() + old(self).avail_out <= old(self).state.window.pointer_spec().addr(),
            length > left ==> input@.matches_range(old(self).next_in, source_start@, old(self).avail_in as nat),
            length > left ==> input@.initialized(source_start@, old(self).avail_in as nat),
            length > left ==> (
                old(self).next_in.addr() + old(self).avail_in <= old(self).next_out.addr()
                || old(self).next_out.addr() + old(self).avail_out <= old(self).next_in.addr()),
        ensures
            mut_ref_future(old(self).state) == mut_ref_future(final(self).state),
            (Self {
                next_in: old(self).next_in, avail_in: old(self).avail_in, total_in: old(self).total_in,
                next_out: old(self).next_out, avail_out: old(self).avail_out, total_out: old(self).total_out,
                state: old(self).state, ..*final(self)
            }) == *old(self),
            final(self).state.same_non_buffered_state(&old(self).state),
            final(self).state.bit_writer.valid(),
            final(self).state.bit_writer.bits_valid == 0,
            final(self).state.bit_writer.pending.pending_spec() == 0,
            final(self).state.bit_writer.pending.out_spec() == 0,
            final(self).state.bit_writer.pending.pointer_spec() == old(self).state.bit_writer.pending.pointer_spec(),
            final(self).state.bit_writer.pending.capacity_spec() == old(self).state.bit_writer.pending.capacity_spec(),
            final(self).state.bit_writer.pending.owns_storage() == old(self).state.bit_writer.pending.owns_storage(),
            final(self).state.bit_writer.pending.released() == old(self).state.bit_writer.pending.released(),
            result as int == length as int - vstd::math::min(left as int, length as int),
            final(self).state.block_start == old(self).state.block_start + length - result,
            final(self).avail_in as int + result == old(self).avail_in,
            final(self).avail_out as int + length + 5 == old(self).avail_out,
            final(self).total_in == (old(self).total_in as int + result) % (core::ffi::c_ulong::MAX as int + 1),
            final(self).total_out == old(self).total_out as int + length + 5,
            final(self).next_in.addr() == (old(self).next_in.addr() as int + result) % (usize::MAX as int + 1),
            final(self).next_out.addr() == (old(self).next_out.addr() as int + length + 5) % (usize::MAX as int + 1),
            final(self).next_in@.provenance == old(self).next_in@.provenance,
            final(self).next_out@.provenance == old(self).next_out@.provenance,
            mut_ref_future(output@).ptr() == output@.ptr(),
            mut_ref_future(output@).len() == output@.len(),
            mut_ref_future(output@).initialized(destination_start@, length as nat + 5),
            exists|body: Seq<u8>|
                crate::stored_block_specs::body(body,
                    old(self).state.window.values().subrange(
                        old(self).state.block_start as int, old(self).state.block_start + length - result)
                        + if result > 0 { input@.values(source_start@, result as nat) } else { Seq::<u8>::empty() })
                && crate::bit_specs::input_bits(mut_ref_future(output@).values(destination_start@, length as nat + 5))
                    == crate::bit_specs::octet_padded(crate::block_header_specs::bits(
                        crate::block_header::BlockType::StoredBlock, last)) + #[trigger] crate::bit_specs::input_bits(body),
            forall|i: int| 0 <= i < output@.len() && !(destination_start@ <= i < destination_start@ + length + 5) ==>
                #[trigger] mut_ref_future(output@).view().contents[i] == output@.view().contents[i],
    ))]
    pub(super) unsafe fn emit_stored_direct(
        &mut self,
        length: usize,
        left: usize,
        last: bool,
        #[cfg(verus_keep_ghost)] source_start: Ghost<nat>,
        #[cfg(verus_keep_ghost)] destination_start: Ghost<nat>,
        #[cfg(verus_keep_ghost)] input: Tracked<&PointsToSlice<u8>>,
        #[cfg(verus_keep_ghost)] output: Tracked<&mut PointsToSlice<u8>>,
    ) -> usize {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let tracked destination = output.get();
            let ghost initial = *self;
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            self.state.window.storage_values();
            vstd::arithmetic::div_mod::lemma_small_mod(
                self.next_out.addr() as nat + 5, usize::MAX as nat + 1);
        }
        unsafe {
            self.emit_stored_header(
                length as u16,
                last,
                #[cfg(verus_keep_ghost)]
                destination_start,
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Tracked(&mut *destination)),
            )
        };
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost header = destination.values(destination_start@, 5);
            let ghost wire = choose|wire: Seq<u8>|
                #[trigger] crate::stored_block_specs::direct_header(wire, Seq::<bool>::empty(), last, length as nat)
                    && wire.len() == 5 && crate::bit_specs::input_bits(header) == crate::bit_specs::input_bits(wire);
        }
        self.state.bit_writer.cmpr_bits_add(length << 3);
        self.state.bit_writer.sent_bits_add(length << 3);
        let consumed = unsafe {
            self.copy_stored_payload(
                length,
                left,
                #[cfg(verus_keep_ghost)]
                source_start,
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Ghost(destination_start@ + 5)),
                #[cfg(verus_keep_ghost)]
                input,
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Tracked(&mut *destination)),
            )
        };
        #[cfg(verus_keep_ghost)]
        proof! {
            let payload = initial.state.window.values().subrange(
                initial.state.block_start as int, initial.state.block_start + length - consumed)
                + if consumed > 0 { input@.values(source_start@, consumed as nat) } else { Seq::<u8>::empty() };
            let body = wire.skip(1) + payload;
            assert(payload.len() == length);
            assert(body.take(2) =~= wire.subrange(1, 3));
            assert(body.subrange(2, 4) =~= wire.skip(3));
            assert(body.skip(4) =~= payload);
            assert(crate::stored_block_specs::body(body, payload));
            assert(destination.values(destination_start@, length as nat + 5) =~= header + payload);
            assert(wire + payload =~= wire.take(1) + body);
            crate::encoder_symbol_proofs::input_bits_concat(header, payload);
            crate::encoder_symbol_proofs::input_bits_concat(wire, payload);
            crate::encoder_symbol_proofs::input_bits_concat(wire.take(1), body);
            vstd::arithmetic::div_mod::lemma_small_mod(
                initial.next_out.addr() as nat + length as nat + 5, usize::MAX as nat + 1);
        }
        consumed
    }
}
