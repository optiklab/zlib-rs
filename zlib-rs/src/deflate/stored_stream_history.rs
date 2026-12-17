use super::{
    state::Status,
    stored_controller::controller_trace,
    stored_direct_stream::{direct_batch, direct_step, StoredDirectStep},
    DeflateStreamView, State,
};
use vstd::{prelude::*, raw_slice::PointsToSlice};

verus! {

pub(super) struct StoredFrame {
    pub payload: Seq<u8>,
    pub body: Seq<u8>,
    pub last: bool,
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (stored-block sequences and BFINAL).
// Models valid stored bodies with no final flag before the last frame in the sequence.
pub(super) open spec fn frames_valid(frames: Seq<StoredFrame>) -> bool {
    forall|i: int| 0 <= i < frames.len() ==>
        crate::stored_block_specs::body((#[trigger] frames[i]).body, frames[i].payload)
        && (i + 1 < frames.len() ==> !frames[i].last)
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (stored-block sequences and BFINAL).
// Concatenates the uncompressed payload bytes of the stored-block sequence.
pub(super) open spec fn payloads(frames: Seq<StoredFrame>) -> Seq<u8>
    decreases frames.len(),
{
    if frames.len() == 0 { Seq::empty() } else { payloads(frames.drop_last()) + frames.last().payload }
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (stored-block sequences and BFINAL).
// Concatenates aligned stored headers and bodies in stream order.
pub(super) open spec fn wire_bits(frames: Seq<StoredFrame>) -> Seq<bool>
    decreases frames.len(),
{
    if frames.len() == 0 { Seq::empty() } else {
        wire_bits(frames.drop_last())
            + (crate::bit_specs::octet_padded(crate::block_header_specs::bits(
                crate::block_header::BlockType::StoredBlock, frames.last().last))
                + crate::bit_specs::input_bits(frames.last().body))
    }
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (stored-block sequences and BFINAL).
// Models completion as a nonempty frame sequence whose last frame sets BFINAL.
pub(super) open spec fn finished(frames: Seq<StoredFrame>) -> bool {
    frames.len() > 0 && frames.last().last
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (stored-block sequences and BFINAL).
// Internal trace helper: extracts window, input, and output positions after a given number of
// steps.
spec fn positions(trace: Seq<StoredDirectStep>, n: nat, start: int) -> (int, nat, nat) {
    if n == 0 { (start, 0, 0) }
    else { (trace[n - 1].window_end, trace[n - 1].input_end, trace[n - 1].output_end) }
}

proof fn direct_prefix(
    trace: Seq<StoredDirectStep>, window: Seq<u8>, range: (int, int),
    input: Seq<u8>, wire: Seq<u8>, end: int, used: nat, last: bool, n: nat,
) -> (frames: Seq<StoredFrame>)
    requires
        direct_batch(trace, window, range.0, range.1, input, wire, end, used, last),
        n <= trace.len(),
    ensures
        frames.len() == n, frames_valid(frames),
        range.0 <= positions(trace, n, range.0).0 <= range.1,
        positions(trace, n, range.0).1 <= input.len(),
        positions(trace, n, range.0).2 <= wire.len(),
        positions(trace, n, range.0).1 > 0 ==> positions(trace, n, range.0).0 == range.1,
        payloads(frames) == window.subrange(range.0, positions(trace, n, range.0).0)
            + input.take(positions(trace, n, range.0).1 as int),
        wire_bits(frames) == crate::bit_specs::input_bits(wire.take(positions(trace, n, range.0).2 as int)),
        finished(frames) == (n > 0 && trace[n - 1].last),
        n < trace.len() ==> !finished(frames),
    decreases n,
{
    reveal(direct_batch);
    if n == 0 {
        assert(window.subrange(range.0, range.0) =~= Seq::<u8>::empty());
        Seq::empty()
    } else {
        let previous = direct_prefix(trace, window, range, input, wire, end, used, last, (n - 1) as nat);
        let before = positions(trace, (n - 1) as nat, range.0);
        let current = trace[n - 1];
        assert(direct_step(trace, window, range.0, range.1, input, wire, n - 1));
        let frame = StoredFrame {
            payload: window.subrange(before.0, current.window_end)
                + input.subrange(before.1 as int, current.input_end as int),
            body: current.body,
            last: current.last,
        };
        let next = previous.push(frame);
        assert(next.drop_last() =~= previous);
        if before.1 > 0 {
            assert(before.0 == range.1);
            assert(window.subrange(before.0, current.window_end) =~= Seq::<u8>::empty());
        } else {
            assert(input.take(before.1 as int) =~= Seq::<u8>::empty());
        }
        assert(payloads(previous) + frame.payload =~=
            window.subrange(range.0, current.window_end) + input.take(current.input_end as int));
        let prefix = wire.take(before.2 as int);
        let suffix = wire.subrange(before.2 as int, current.output_end as int);
        assert(wire.take(current.output_end as int) =~= prefix + suffix);
        crate::encoder_symbol_proofs::input_bits_concat(prefix, suffix);
        assert forall|i: int| 0 <= i < next.len() implies
            crate::stored_block_specs::body((#[trigger] next[i]).body, next[i].payload)
                && (i + 1 < next.len() ==> !next[i].last) by {
            if i < previous.len() {
                assert(crate::stored_block_specs::body(previous[i].body, previous[i].payload));
            }
        }
        next
    }
}

proof fn concatenate_frames(left: Seq<StoredFrame>, right: Seq<StoredFrame>)
    requires frames_valid(left), frames_valid(right), !finished(left),
    ensures frames_valid(left + right),
        payloads(left + right) == payloads(left) + payloads(right),
        wire_bits(left + right) == wire_bits(left) + wire_bits(right),
        finished(left + right) == finished(right),
    decreases right.len(),
{
    if right.len() == 0 {
        assert(left + right =~= left);
    } else {
        let prefix = right.drop_last();
        assert(frames_valid(prefix));
        concatenate_frames(left, prefix);
        assert((left + right).drop_last() =~= left + prefix);
        assert forall|i: int| 0 <= i < left.len() + right.len() implies
            crate::stored_block_specs::body((#[trigger] (left + right)[i]).body, (left + right)[i].payload)
                && (i + 1 < left.len() + right.len() ==> !(left + right)[i].last) by {
            if i < left.len() {
                assert(crate::stored_block_specs::body(left[i].body, left[i].payload));
            } else {
                assert(crate::stored_block_specs::body(right[i - left.len()].body, right[i - left.len()].payload));
            }
        }
        assert(payloads(left + right) =~= payloads(left) + payloads(right));
        assert(wire_bits(left + right) =~= wire_bits(left) + wire_bits(right));
    }
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (stored-block sequences and BFINAL).
// Relates accepted input to block payloads and queued bytes, and relates encoded bits to emitted
// and pending output.
pub(super) open spec fn history_valid(
    frames: Seq<StoredFrame>, accepted: Seq<u8>, emitted: Seq<bool>,
    pending: Seq<bool>, queued: Seq<u8>, done: bool,
) -> bool {
    &&& frames_valid(frames)
    &&& accepted == payloads(frames) + queued
    &&& wire_bits(frames) == emitted + pending
    &&& done == finished(frames)
    &&& done ==> queued.len() == 0
}

pub(super) proof fn initial_history(state: &State<'_>)
    requires state.raw_stored_stream_valid(), state.status == Status::Init,
        state.block_start == state.strstart, state.bit_writer.pending.pending_spec() == 0,
    ensures history_valid(Seq::empty(), Seq::empty(), Seq::empty(),
        crate::bit_specs::input_bits(state.bit_writer.pending.bytes()),
        state.window.values().subrange(state.block_start as int, state.strstart as int), false),
{
    state.window.storage_values();
    state.bit_writer.pending.release_frame();
    assert(state.bit_writer.pending.bytes() =~= Seq::<u8>::empty());
    assert(state.window.values().subrange(state.block_start as int, state.strstart as int) =~= Seq::<u8>::empty());
}

pub(super) proof fn advance_history(
    frames: Seq<StoredFrame>, accepted: Seq<u8>, emitted: Seq<bool>,
    window: Seq<u8>, range: (int, int), input: Seq<u8>, consumed: nat,
    old_pending: Seq<u8>, output: Seq<u8>, pending: Seq<u8>, queued: Seq<u8>, done: bool,
) -> (next: Seq<StoredFrame>)
    requires
        0 <= range.0 <= range.1 <= window.len(),
        history_valid(frames, accepted, emitted, crate::bit_specs::input_bits(old_pending),
            window.subrange(range.0, range.1), false),
        controller_trace(window, range, input, consumed, queued, old_pending, output, pending, done),
        done ==> queued.len() == 0,
    ensures history_valid(next, accepted + input.take(consumed as int),
        emitted + crate::bit_specs::input_bits(output), crate::bit_specs::input_bits(pending), queued, done),
{
    reveal(controller_trace);
    let (trace, wire, end, used) = choose|trace: Seq<StoredDirectStep>, wire: Seq<u8>, end: int, used: nat|
        range.0 <= end <= range.1
        && used <= consumed <= input.len()
        && (used > 0 ==> end == range.1)
        && queued == window.subrange(end, range.1) + input.subrange(used as int, consumed as int)
        && crate::bit_specs::input_bits(output) + crate::bit_specs::input_bits(pending)
            == crate::bit_specs::input_bits(old_pending) + crate::bit_specs::input_bits(wire)
        && #[trigger] direct_batch(trace, window, range.0, range.1, input, wire, end, used, done);
    let addition = direct_prefix(trace, window, range, input, wire, end, used, done, trace.len());
    reveal(direct_batch);
    assert(positions(trace, trace.len(), range.0) == (end, used, wire.len()));
    assert(wire.take(wire.len() as int) =~= wire);
    concatenate_frames(frames, addition);
    if used > 0 {
        assert(window.subrange(end, range.1) =~= Seq::<u8>::empty());
    } else {
        assert(input.take(used as int) =~= Seq::<u8>::empty());
    }
    assert(window.subrange(range.0, range.1) + input.take(consumed as int)
        =~= payloads(addition) + queued);
    let before = crate::bit_specs::input_bits(old_pending) + crate::bit_specs::input_bits(wire);
    let after = crate::bit_specs::input_bits(output) + crate::bit_specs::input_bits(pending);
    assert(before == after);
    assert((emitted + crate::bit_specs::input_bits(old_pending)) + crate::bit_specs::input_bits(wire)
        =~= emitted + before);
    assert((emitted + crate::bit_specs::input_bits(output)) + crate::bit_specs::input_bits(pending)
        =~= emitted + after);
    assert(accepted + input.take(consumed as int) =~= payloads(frames + addition) + queued);
    frames + addition
}

pub(super) proof fn drain_finished_history(
    frames: Seq<StoredFrame>, accepted: Seq<u8>, emitted: Seq<bool>,
    old_pending: Seq<u8>, output: Seq<u8>, pending: Seq<u8>,
)
    requires
        history_valid(frames, accepted, emitted, crate::bit_specs::input_bits(old_pending), Seq::empty(), true),
        crate::bit_specs::input_bits(output) + crate::bit_specs::input_bits(pending)
            == crate::bit_specs::input_bits(old_pending),
    ensures history_valid(frames, accepted, emitted + crate::bit_specs::input_bits(output),
        crate::bit_specs::input_bits(pending), Seq::empty(), true),
{
    assert((emitted + crate::bit_specs::input_bits(output)) + crate::bit_specs::input_bits(pending)
        =~= emitted + crate::bit_specs::input_bits(old_pending));
}

#[verifier::spinoff_prover]
pub(super) fn actual_controller_history_step(
    stream: &mut DeflateStreamView<'_, '_>, flush: i8,
    previous: Ghost<(Seq<StoredFrame>, Seq<u8>, Seq<bool>)>,
    source_start: Ghost<nat>, destination_start: Ghost<nat>,
    input: Tracked<&PointsToSlice<u8>>, output: Tracked<&mut PointsToSlice<u8>>,
) -> (result: crate::ReturnCode)
    requires
        flush == 0 || flush == 4,
        old(stream).state.raw_stored_stream_valid(),
        old(stream).state.status == Status::Finish ==> flush == 4,
        old(stream).avail_out > 0,
        old(stream).state.strstart as int - old(stream).state.block_start + old(stream).avail_in <= usize::MAX,
        old(stream).total_in as int + old(stream).avail_in <= core::ffi::c_ulong::MAX,
        old(stream).total_out as int + old(stream).avail_out <= core::ffi::c_ulong::MAX,
        destination_start@ <= output@.len(),
        output@.matches_range(old(stream).next_out, destination_start@, old(stream).avail_out as nat),
        old(stream).state.window.pointer_spec().addr() + old(stream).state.window.capacity_spec() <= old(stream).next_out.addr()
            || old(stream).next_out.addr() + old(stream).avail_out <= old(stream).state.window.pointer_spec().addr(),
        old(stream).avail_in > 0 ==> input@.matches_range(old(stream).next_in, source_start@, old(stream).avail_in as nat),
        old(stream).avail_in > 0 ==> input@.initialized(source_start@, old(stream).avail_in as nat),
        old(stream).avail_in > 0 ==> (
            old(stream).next_in.addr() + old(stream).avail_in <= old(stream).next_out.addr()
            || old(stream).next_out.addr() + old(stream).avail_out <= old(stream).next_in.addr()),
        old(stream).avail_in > 0 ==> (
            input@.ptr().addr() + input@.len() <= old(stream).state.window.pointer_spec().addr()
            || old(stream).state.window.pointer_spec().addr() + old(stream).state.window.capacity_spec() <= input@.ptr().addr()),
        history_valid(previous@.0, previous@.1, previous@.2,
            crate::bit_specs::input_bits(old(stream).state.bit_writer.pending.bytes()),
            old(stream).state.window.values().subrange(old(stream).state.block_start as int, old(stream).state.strstart as int),
            old(stream).state.status == Status::Finish),
    ensures
        flush == 4 && old(stream).state.status != Status::Finish
            && old(stream).state.bit_writer.pending.pending_spec() == 0
            && old(stream).state.stored_finish_fits(old(stream).avail_in, old(stream).avail_out)
            ==> result == crate::ReturnCode::StreamEnd && old(stream).avail_out - final(stream).avail_out
                == old(stream).state.strstart as int - old(stream).state.block_start + old(stream).avail_in + 5,
        final(stream).state.raw_stored_stream_valid(),
        mut_ref_future(old(stream).state) == mut_ref_future(final(stream).state),
        (State {
            status: old(stream).state.status, last_flush: old(stream).state.last_flush,
            bit_writer: old(stream).state.bit_writer, window: old(stream).state.window,
            matches: old(stream).state.matches, strstart: old(stream).state.strstart,
            insert: old(stream).state.insert, block_start: old(stream).state.block_start,
            ..*final(stream).state
        }) == *old(stream).state,
        final(stream).avail_in <= old(stream).avail_in, final(stream).avail_out <= old(stream).avail_out,
        final(stream).total_in as int + final(stream).avail_in == old(stream).total_in as int + old(stream).avail_in,
        final(stream).total_out as int + final(stream).avail_out == old(stream).total_out as int + old(stream).avail_out,
        final(stream).state.window.pointer_spec() == old(stream).state.window.pointer_spec(),
        final(stream).state.window.capacity_spec() == old(stream).state.window.capacity_spec(),
        final(stream).state.window.owns_storage() == old(stream).state.window.owns_storage(),
        final(stream).state.window.released() == old(stream).state.window.released(),
        final(stream).state.bit_writer.pending.pointer_spec() == old(stream).state.bit_writer.pending.pointer_spec(),
        final(stream).state.bit_writer.pending.capacity_spec() == old(stream).state.bit_writer.pending.capacity_spec(),
        final(stream).state.bit_writer.pending.owns_storage() == old(stream).state.bit_writer.pending.owns_storage(),
        final(stream).state.bit_writer.pending.released() == old(stream).state.bit_writer.pending.released(),
        mut_ref_future(output@).ptr() == output@.ptr(), mut_ref_future(output@).len() == output@.len(),
        mut_ref_future(output@).initialized(destination_start@, (old(stream).avail_out - final(stream).avail_out) as nat),
        forall|i: int| 0 <= i < output@.len()
            && !(destination_start@ <= i < destination_start@ + old(stream).avail_out - final(stream).avail_out) ==>
            #[trigger] mut_ref_future(output@).view().contents[i] == output@.view().contents[i],
        result == crate::ReturnCode::StreamEnd ==> final(stream).state.status == Status::Finish
            && final(stream).avail_in == 0 && final(stream).state.bit_writer.pending.pending_spec() == 0,
        exists|next: Seq<StoredFrame>, done: bool| done == (final(stream).state.status == Status::Finish)
            && #[trigger] history_valid(next,
            previous@.1 + input@.values(source_start@, (old(stream).avail_in - final(stream).avail_in) as nat),
            previous@.2 + crate::bit_specs::input_bits(mut_ref_future(output@).values(
                destination_start@, (old(stream).avail_out - final(stream).avail_out) as nat)),
            crate::bit_specs::input_bits(final(stream).state.bit_writer.pending.bytes()),
            final(stream).state.window.values().subrange(final(stream).state.block_start as int, final(stream).state.strstart as int),
            done)
            && (result == crate::ReturnCode::StreamEnd ==>
                payloads(next) == previous@.1 + input@.values(
                    source_start@, (old(stream).avail_in - final(stream).avail_in) as nat)
                && wire_bits(next) == previous@.2 + crate::bit_specs::input_bits(mut_ref_future(output@).values(
                    destination_start@, (old(stream).avail_out - final(stream).avail_out) as nat))),
{
    let ghost initial = *stream;
    let tracked destination = output.get();
    proof { stream.state.window.storage_values(); }
    let result = unsafe {
        stream.deflate_stored_raw_controller(flush, source_start, destination_start, input, Tracked(&mut *destination))
    };
    proof {
        stream.state.window.storage_values();
        stream.state.bit_writer.pending.release_frame();
        let consumed = (initial.avail_in - stream.avail_in) as nat;
        let original_input = input@.values(source_start@, initial.avail_in as nat);
        let written = destination.values(destination_start@, (initial.avail_out - stream.avail_out) as nat);
        let queued = stream.state.window.values().subrange(stream.state.block_start as int, stream.state.strstart as int);
        assert(input@.values(source_start@, consumed) =~= original_input.take(consumed as int));
        if result == crate::ReturnCode::StreamEnd {
            assert(queued =~= Seq::<u8>::empty());
            assert(stream.state.bit_writer.pending.bytes() =~= Seq::<u8>::empty());
        }
        if initial.state.status == Status::Finish {
            assert(queued =~= Seq::<u8>::empty());
            assert(initial.state.window.values().subrange(initial.state.block_start as int, initial.state.strstart as int)
                =~= Seq::<u8>::empty());
            assert(input@.values(source_start@, consumed) =~= Seq::<u8>::empty());
            drain_finished_history(previous@.0, previous@.1, previous@.2,
                initial.state.bit_writer.pending.bytes(), written, stream.state.bit_writer.pending.bytes());
        } else {
            advance_history(previous@.0, previous@.1, previous@.2, initial.state.window.values(),
                (initial.state.block_start as int, initial.state.strstart as int), original_input, consumed,
                initial.state.bit_writer.pending.bytes(), written, stream.state.bit_writer.pending.bytes(),
                queued, stream.state.status == Status::Finish);
        }
    }
    result
}

}
