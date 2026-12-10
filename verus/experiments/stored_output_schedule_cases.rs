use super::{
    frame_bytes, frame_encoding, history, positive_offers, resume_header_schedule, resume_state_output,
    bits_injective, split_first, stored_dispatch, stream_encoding, type_dispatch, wire_bytes, Mode, State, StoredFrame,
};
use crate::{bit_specs as bits, writer_owned::Writer};
use vstd::{prelude::*, raw_slice::PointsToSlice};

#[path = "stored_allocator_cases.rs"]
mod stored_allocator_cases;

verus! {

// RFC mapping: DEFLATE (RFC 1951), section 3.2.4 (copying stored-block payloads).
// Internal scheduling model: sums capacities of supplied output buffers.
pub(super) open spec fn capacity_sum(outputs: Seq<Writer<'_>>) -> int
    decreases outputs.len(),
{
    if outputs.len() == 0 { 0 }
    else { capacity_sum(outputs.drop_last()) + outputs.last().capacity_spec() }
}

// RFC mapping: DEFLATE (RFC 1951), section 3.2.4 (copying stored-block payloads).
// Concatenates produced output bytes across the supplied writers.
pub(super) open spec fn output_bytes(outputs: Seq<Writer<'_>>) -> Seq<u8>
    decreases outputs.len(),
{
    if outputs.len() == 0 { Seq::empty() }
    else { output_bytes(outputs.drop_last()) + outputs.last().bytes() }
}

// RFC mapping: DEFLATE (RFC 1951), section 3.2.4 (copying stored-block payloads).
// Internal precondition: writers are valid, empty, and bounded by the API's 32-bit capacity field.
spec fn empty_bounded_outputs(outputs: Seq<Writer<'_>>) -> bool {
    forall|i: int| 0 <= i < outputs.len() ==>
        (#[trigger] outputs[i]).valid() && outputs[i].filled_spec() == 0
            && outputs[i].capacity_spec() <= u32::MAX
}

// RFC mapping: DEFLATE (RFC 1951), section 3.2.4 (copying stored-block payloads).
// Internal sum of usable output capacities, capped by each byte-sized offer.
spec fn offered_capacity(outputs: Seq<Writer<'_>>, offers: Seq<u8>) -> int
    decreases outputs.len(),
{
    if outputs.len() == 0 { 0 }
    else {
        offered_capacity(outputs.drop_last(), offers)
            + vstd::math::min(outputs.last().capacity_spec() as int, offers[outputs.len() - 1] as int)
    }
}

#[verifier::spinoff_prover]
fn supplied_copy_call_schedule<'a>(
    state: &mut State<'a>, ptr: *const u8, start: Ghost<nat>,
    permission: Tracked<&'a PointsToSlice<u8>>, offers: &[u8], mut outputs: Vec<Writer<'a>>,
    flush: crate::InflateFlush, mut total_in: core::ffi::c_ulong,
) -> (result: (Vec<Writer<'a>>, Vec<Writer<'a>>, core::ffi::c_ulong, core::ffi::c_ulong))
    requires
        old(state).mode == Mode::CopyBlock, old(state).wrap == 0,
        old(state).length <= 65535, old(state).writer.valid(),
        old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0,
        old(state).window.valid(), old(state).window.ring_valid(), old(state).window.storage_initialized(),
        old(state).window.capacity_spec() == 0 || old(state).window.capacity_spec() >= 64,
        matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
        permission@.matches_range(ptr as *mut u8, start@, old(state).length as nat),
        permission@.initialized(start@, old(state).length as nat),
        outputs.len() == offers.len(), outputs.len() > 0,
        offered_capacity(outputs@, offers@) >= old(state).length,
        empty_bounded_outputs(outputs@),
    ensures
        final(state).mode == if old(state).flags.0 & 1 != 0 { Mode::Done } else { Mode::TypeDo },
        final(state).length == 0,
        final(state).wrap == 0, final(state).flags.0 == old(state).flags.0,
        final(state).flush == flush, final(state).checksum == old(state).checksum,
        final(state).total as nat
            == (old(state).total as nat + old(state).length as nat) % (usize::MAX as nat + 1),
        result.2 as nat
            == (total_in as nat + old(state).length as nat) % (core::ffi::c_ulong::MAX as nat + 1),
        result.3 as nat == final(state).total as nat % (core::ffi::c_ulong::MAX as nat + 1),
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.count() == 0, final(state).bit_reader.remaining() == 0,
        final(state).writer.valid(),
        final(state).window.valid(), final(state).window.ring_valid(), final(state).window.storage_initialized(),
        final(state).window.pointer_spec() == old(state).window.pointer_spec(),
        final(state).window.capacity_spec() == old(state).window.capacity_spec(),
        final(state).window.size_spec() == old(state).window.size_spec(),
        final(state).window.released() == old(state).window.released(),
        final(state).window.owns_storage() == old(state).window.owns_storage(),
        result.0.len() > 0, result.0.len() + result.1.len() == outputs.len(),
        result.0@[0] == old(state).writer,
        result.1@ == outputs@.take(result.1.len() as int),
        forall|i: int| 0 <= i < result.0.len() ==> (#[trigger] result.0@[i]).valid(),
        forall|i: int| 1 <= i < result.0.len() ==>
            same_storage(#[trigger] result.0@[i], outputs@[outputs.len() as int - i])
                && result.0@[i].contents().skip(result.0@[i].filled_spec() as int)
                    == outputs@[outputs.len() as int - i].contents().skip(result.0@[i].filled_spec() as int),
        same_storage(final(state).writer, outputs@[result.1.len() as int]),
        final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
            == outputs@[result.1.len() as int].contents().skip(final(state).writer.filled_spec() as int),
        output_bytes(result.0@.skip(1)) + final(state).writer.bytes()
            == permission@.values(start@, old(state).length as nat),
{
    let ghost initial = *state;
    let ghost supplied = outputs@;
    let ghost initial_total_in = total_in;
    let tracked lender = permission.get();
    let length = state.length;
    let ghost payload = lender.values(start@, length as nat);
    let mut consumed = 0usize;
    let mut retired: Vec<Writer<'a>> = Vec::new();
    let mut done = false;
    let mut total_out = 0;
    proof {
        assert(supplied.take(supplied.len() as int) =~= supplied);
        assert(payload.take(0) =~= Seq::<u8>::empty());
        vstd::arithmetic::div_mod::lemma_small_mod(total_in as nat, core::ffi::c_ulong::MAX as nat + 1);
        vstd::arithmetic::div_mod::lemma_small_mod(state.total as nat, usize::MAX as nat + 1);
    }
    vstd::layout::layout_for_type_is_valid::<u8>();
    while outputs.len() > 0 && !done
        invariant
            initial == *old(state), length == initial.length, length <= 65535,
            lender.matches_range(ptr as *mut u8, start@, length as nat),
            lender.initialized(start@, length as nat), payload == lender.values(start@, length as nat),
            matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
            supplied.len() == offers.len(), supplied.len() > 0,
            offered_capacity(supplied, offers@) >= length,
            consumed <= length, state.length == length - consumed,
            done == (retired.len() > 0 && state.length == 0),
            state.mode == if done {
                if initial.flags.0 & 1 != 0 { Mode::Done } else { Mode::TypeDo }
            } else { Mode::CopyBlock },
            state.wrap == 0, state.flags.0 == initial.flags.0,
            state.checksum == initial.checksum,
            state.total as nat == (initial.total as nat + consumed as nat) % (usize::MAX as nat + 1),
            total_in as nat
                == (initial_total_in as nat + consumed as nat) % (core::ffi::c_ulong::MAX as nat + 1),
            retired.len() > 0 ==> total_out as nat == state.total as nat % (core::ffi::c_ulong::MAX as nat + 1),
            state.bit_reader.cache_valid(), state.bit_reader.clean_cache(), state.bit_reader.count() == 0,
            done ==> state.bit_reader.remaining() == 0,
            retired.len() > 0 ==> state.flush == flush,
            state.window.valid(), state.window.ring_valid(), state.window.storage_initialized(),
            state.window.pointer_spec() == initial.window.pointer_spec(),
            state.window.capacity_spec() == initial.window.capacity_spec(),
            state.window.size_spec() == initial.window.size_spec(),
            state.window.released() == initial.window.released(),
            state.window.owns_storage() == initial.window.owns_storage(),
            state.window.capacity_spec() == 0 || state.window.capacity_spec() >= 64,
            state.writer.valid(),
            retired.len() + outputs.len() == supplied.len(),
            outputs@ == supplied.take(outputs.len() as int),
            empty_bounded_outputs(supplied),
            forall|i: int| 0 <= i < retired.len() ==> (#[trigger] retired@[i]).valid(),
            forall|i: int| 1 <= i < retired.len() ==>
                same_storage(#[trigger] retired@[i], supplied[supplied.len() as int - i])
                    && retired@[i].contents().skip(retired@[i].filled_spec() as int)
                        == supplied[supplied.len() as int - i].contents().skip(retired@[i].filled_spec() as int),
            retired.len() == 0 ==> state.writer == initial.writer && consumed == 0,
            retired.len() > 0 ==> retired@[0] == initial.writer
                && same_storage(state.writer, supplied[outputs.len() as int])
                && state.writer.contents().skip(state.writer.filled_spec() as int)
                    == supplied[outputs.len() as int].contents().skip(state.writer.filled_spec() as int),
            !done ==> consumed + offered_capacity(outputs@, offers@) == offered_capacity(supplied, offers@),
            payload.take(consumed as int) == if retired.len() == 0 { Seq::<u8>::empty() }
                else { output_bytes(retired@.skip(1)) + state.writer.bytes() },
        decreases outputs.len(),
    {
        let ghost before = *state;
        let ghost previous_retired = retired@;
        let ghost previous_outputs = outputs@;
        let output = outputs.pop().unwrap();
        let ghost position = (start@ + consumed) as nat;
        proof {
            vstd::arithmetic::div_mod::lemma_small_mod(
                ptr.addr() as nat + consumed as nat, usize::MAX as nat + 1);
        }
        let next = ptr.wrapping_add(consumed);
        let amount = core::cmp::min(state.length, offers[outputs.len()] as usize);
        proof {
            assert(crate::reader_input::readable(next, amount, position, Some(lender)));
            assert(crate::reader_input::bytes(amount, position, Some(lender))
                =~= payload.subrange(consumed as int, consumed as int + amount));
            assert(output == supplied[outputs.len() as int]);
            assert(outputs@ =~= supplied.take(outputs.len() as int));
        }
        let (_, previous, next_total, next_total_out, copied, _) = super::supplied_copy_call(
            state, next, amount, Ghost(position), Tracked(Some(lender)), output, flush, total_in);
        proof {
            assert(payload.subrange(consumed as int, consumed as int + amount).take(copied as int)
                =~= payload.skip(consumed as int).take(copied as int));
            crate::output_count_proofs::append(
                (initial.total as nat + consumed as nat) as nat, before.total, copied, state.total);
            vstd::arithmetic::div_mod::lemma_add_mod_noop_right(
                copied as int, initial_total_in as int + consumed as int,
                core::ffi::c_ulong::MAX as int + 1);
        }
        total_in = next_total;
        total_out = next_total_out;
        retired.push(previous);
        done = state.length == 0;
        proof {
            if previous_retired.len() == 0 {
                assert(retired@.skip(1) =~= Seq::<Writer<'a>>::empty());
            } else {
                assert(retired@.skip(1).drop_last() =~= previous_retired.skip(1));
                assert(retired@.skip(1).last() == before.writer);
            }
            assert(payload.take(consumed as int) + payload.skip(consumed as int).take(copied as int)
                =~= payload.take(consumed as int + copied));
            assert(output_bytes(retired@.skip(1)) + state.writer.bytes()
                =~= payload.take(consumed as int + copied));
            assert forall|i: int| 1 <= i < retired.len() implies
                same_storage(#[trigger] retired@[i], supplied[supplied.len() as int - i])
                    && retired@[i].contents().skip(retired@[i].filled_spec() as int)
                        == supplied[supplied.len() as int - i].contents().skip(retired@[i].filled_spec() as int) by {
                if i < previous_retired.len() { assert(retired@[i] == previous_retired[i]); }
                else { assert(retired@[i] == before.writer); }
            }
            assert(previous_outputs.drop_last() =~= outputs@);
            assert(previous_outputs.last() == output);
        }
        consumed += copied;
    }
    proof {
        assert(done);
        assert(payload.take(length as int) =~= payload);
    }
    (retired, outputs, total_in, total_out)
}

#[verifier::prophetic]
// RFC mapping: DEFLATE (RFC 1951), section 3.2.4 (copying stored-block payloads).
// Internal frame condition: preserves an output buffer's address, capacity, and released
// permission.
pub(super) open spec fn same_storage(output: Writer<'_>, supplied: Writer<'_>) -> bool {
    output.pointer_spec() == supplied.pointer_spec()
        && output.capacity_spec() == supplied.capacity_spec()
        && output.released() == supplied.released()
}

// RFC mapping: DEFLATE (RFC 1951), section 3.2.4 (copying stored-block payloads).
// Models the consumed payload count after subtracting the five-byte aligned stored header.
spec fn frame_payload_consumed(consumed: nat) -> nat {
    if consumed < 5 { 0 } else { (consumed - 5) as nat }
}

#[verifier::spinoff_prover]
#[verifier::rlimit(40)]
fn supplied_cross_phase_frame_schedule<'a>(
    state: &mut State<'a>, ptr: *const u8, length: usize, start: Ghost<nat>,
    permission: Tracked<&'a PointsToSlice<u8>>, frame: Ghost<StoredFrame>,
    offers: &[u8], mut outputs: Vec<Writer<'a>>, flush: crate::InflateFlush,
    mut total_in: core::ffi::c_ulong,
) -> (result: (Vec<Writer<'a>>, Vec<Writer<'a>>, core::ffi::c_ulong, core::ffi::c_ulong))
    requires
        crate::stored_block_specs::body(frame@.body, frame@.payload),
        length == frame_bytes(frame@).len(), length <= u32::MAX,
        super::frame_cursor(old(state), frame@, 0), old(state).wrap == 0,
        old(state).writer.valid(), old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).window.valid(), old(state).window.ring_valid(), old(state).window.storage_initialized(),
        old(state).window.size_spec() == 0,
        old(state).window.capacity_spec() == 0 || old(state).window.capacity_spec() >= 64,
        permission@.matches_range(ptr as *mut u8, start@, length as nat),
        permission@.initialized(start@, length as nat),
        permission@.values(start@, length as nat) == frame_bytes(frame@),
        matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
        outputs.len() == offers.len(), offered_capacity(outputs@, offers@) >= length,
        empty_bounded_outputs(outputs@),
    ensures
        super::frame_cursor(final(state), frame@, length as nat),
        final(state).mode == if frame@.last { Mode::Done } else { Mode::TypeDo },
        final(state).length == 0, final(state).wrap == 0, final(state).flush == flush,
        final(state).flags.0 & !1u8 == old(state).flags.0 & !1u8,
        final(state).checksum == old(state).checksum,
        final(state).error_message == old(state).error_message,
        final(state).total as nat
            == (old(state).total as nat + frame@.payload.len()) % (usize::MAX as nat + 1),
        result.2 as nat == (total_in as nat + length as nat) % (core::ffi::c_ulong::MAX as nat + 1),
        result.3 as nat == final(state).total as nat % (core::ffi::c_ulong::MAX as nat + 1),
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.count() == 0, final(state).bit_reader.remaining() == 0,
        final(state).writer.valid(),
        final(state).window.valid(), final(state).window.ring_valid(), final(state).window.storage_initialized(),
        final(state).window.size_spec() == 0,
        final(state).window.pointer_spec() == old(state).window.pointer_spec(),
        final(state).window.capacity_spec() == old(state).window.capacity_spec(),
        final(state).window.released() == old(state).window.released(),
        final(state).window.owns_storage() == old(state).window.owns_storage(),
        result.0.len() > 0, result.0.len() + result.1.len() == outputs.len(),
        result.0@[0] == old(state).writer,
        result.1@ == outputs@.take(result.1.len() as int),
        forall|i: int| 0 <= i < result.0.len() ==> (#[trigger] result.0@[i]).valid(),
        forall|i: int| 1 <= i < result.0.len() ==>
            same_storage(#[trigger] result.0@[i], outputs@[outputs.len() as int - i])
                && result.0@[i].contents().skip(result.0@[i].filled_spec() as int)
                    == outputs@[outputs.len() as int - i].contents().skip(result.0@[i].filled_spec() as int),
        same_storage(final(state).writer, outputs@[result.1.len() as int]),
        final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
            == outputs@[result.1.len() as int].contents().skip(final(state).writer.filled_spec() as int),
        output_bytes(result.0@.skip(1)) + final(state).writer.bytes() == frame@.payload,
{
    let ghost initial = *state;
    let ghost supplied = outputs@;
    let ghost initial_total_in = total_in;
    let tracked lender = permission.get();
    let mut consumed = 0usize;
    let mut retired: Vec<Writer<'a>> = Vec::new();
    let mut total_out = 0;
    proof {
        assert(supplied.take(supplied.len() as int) =~= supplied);
        assert(frame@.payload.take(0) =~= Seq::<u8>::empty());
        vstd::arithmetic::div_mod::lemma_small_mod(total_in as nat, core::ffi::c_ulong::MAX as nat + 1);
        vstd::arithmetic::div_mod::lemma_small_mod(state.total as nat, usize::MAX as nat + 1);
    }
    vstd::layout::layout_for_type_is_valid::<u8>();
    while outputs.len() > 0 && consumed < length
        invariant
            initial == *old(state), length == frame_bytes(frame@).len(), length <= u32::MAX,
            crate::stored_block_specs::body(frame@.body, frame@.payload),
            lender.matches_range(ptr as *mut u8, start@, length as nat),
            lender.initialized(start@, length as nat),
            lender.values(start@, length as nat) == frame_bytes(frame@),
            matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
            supplied.len() == offers.len(), consumed <= length,
            super::frame_cursor(state, frame@, consumed as nat),
            state.wrap == 0, state.flags.0 & !1u8 == initial.flags.0 & !1u8,
            state.checksum == initial.checksum, state.error_message == initial.error_message,
            state.total as nat
                == (initial.total as nat + frame_payload_consumed(consumed as nat)) % (usize::MAX as nat + 1),
            total_in as nat == (initial_total_in as nat + consumed as nat) % (core::ffi::c_ulong::MAX as nat + 1),
            retired.len() > 0 ==> total_out as nat == state.total as nat % (core::ffi::c_ulong::MAX as nat + 1),
            state.bit_reader.cache_valid(), state.bit_reader.clean_cache(),
            consumed == length ==> state.bit_reader.remaining() == 0,
            retired.len() > 0 ==> state.flush == flush,
            state.window.valid(), state.window.ring_valid(), state.window.storage_initialized(),
            state.window.size_spec() == 0,
            state.window.pointer_spec() == initial.window.pointer_spec(),
            state.window.capacity_spec() == initial.window.capacity_spec(),
            state.window.released() == initial.window.released(),
            state.window.owns_storage() == initial.window.owns_storage(),
            state.window.capacity_spec() == 0 || state.window.capacity_spec() >= 64,
            state.writer.valid(),
            retired.len() + outputs.len() == supplied.len(),
            outputs@ == supplied.take(outputs.len() as int),
            empty_bounded_outputs(supplied),
            forall|i: int| 0 <= i < retired.len() ==> (#[trigger] retired@[i]).valid(),
            forall|i: int| 1 <= i < retired.len() ==>
                same_storage(#[trigger] retired@[i], supplied[supplied.len() as int - i])
                    && retired@[i].contents().skip(retired@[i].filled_spec() as int)
                        == supplied[supplied.len() as int - i].contents().skip(retired@[i].filled_spec() as int),
            retired.len() == 0 ==> state.writer == initial.writer && consumed == 0,
            retired.len() > 0 ==> retired@[0] == initial.writer
                && same_storage(state.writer, supplied[outputs.len() as int])
                && state.writer.contents().skip(state.writer.filled_spec() as int)
                    == supplied[outputs.len() as int].contents().skip(state.writer.filled_spec() as int),
            consumed < length ==> consumed + offered_capacity(outputs@, offers@) >= length,
            frame@.payload.take(frame_payload_consumed(consumed as nat) as int)
                == if retired.len() == 0 { Seq::<u8>::empty() }
                    else { output_bytes(retired@.skip(1)) + state.writer.bytes() },
        decreases outputs.len(),
    {
        let ghost before = *state;
        let ghost previous_retired = retired@;
        let ghost previous_outputs = outputs@;
        let output = outputs.pop().unwrap();
        let ghost position = (start@ + consumed) as nat;
        proof {
            vstd::arithmetic::div_mod::lemma_small_mod(ptr.addr() as nat + consumed as nat, usize::MAX as nat + 1);
        }
        let next = ptr.wrapping_add(consumed);
        let amount = core::cmp::min(length - consumed, offers[outputs.len()] as usize);
        proof {
            assert(crate::reader_input::readable(next, amount, position, Some(lender)));
            assert(crate::reader_input::bytes(amount, position, Some(lender))
                =~= frame_bytes(frame@).skip(consumed as int).take(amount as int));
            assert(output == supplied[outputs.len() as int]);
            assert(outputs@ =~= supplied.take(outputs.len() as int));
        }
        let (_, previous, next_total, next_total_out, read, _) = super::supplied_frame_call(
            state, next, amount, Ghost(position), Tracked(Some(lender)), output, flush, total_in,
            frame, Ghost(consumed as nat));
        proof {
            let copied = state.writer.filled_spec();
            assert(frame_payload_consumed((consumed + read) as nat)
                == frame_payload_consumed(consumed as nat) + copied);
            crate::output_count_proofs::append(
                (initial.total as nat + frame_payload_consumed(consumed as nat)) as nat, before.total, copied, state.total);
            vstd::arithmetic::div_mod::lemma_add_mod_noop_right(
                read as int, initial_total_in as int + consumed as int, core::ffi::c_ulong::MAX as int + 1);
        }
        total_in = next_total;
        total_out = next_total_out;
        retired.push(previous);
        proof {
            if previous_retired.len() == 0 {
                assert(retired@.skip(1) =~= Seq::<Writer<'a>>::empty());
            } else {
                assert(retired@.skip(1).drop_last() =~= previous_retired.skip(1));
                assert(retired@.skip(1).last() == before.writer);
            }
            let decoded = frame_payload_consumed(consumed as nat) as int;
            let copied = state.writer.filled_spec() as int;
            assert(frame@.payload.take(decoded) + frame@.payload.skip(decoded).take(copied)
                =~= frame@.payload.take(decoded + copied));
            assert(output_bytes(retired@.skip(1)) + state.writer.bytes()
                =~= frame@.payload.take(frame_payload_consumed((consumed + read) as nat) as int));
            assert forall|i: int| 1 <= i < retired.len() implies
                same_storage(#[trigger] retired@[i], supplied[supplied.len() as int - i])
                    && retired@[i].contents().skip(retired@[i].filled_spec() as int)
                        == supplied[supplied.len() as int - i].contents().skip(retired@[i].filled_spec() as int) by {
                if i < previous_retired.len() { assert(retired@[i] == previous_retired[i]); }
                else { assert(retired@[i] == before.writer); }
            }
            assert(previous_outputs.drop_last() =~= outputs@);
            assert(previous_outputs.last() == output);
            assert(consumed + read < length ==> read >= vstd::math::min(
                output.capacity_spec() as int, offers[outputs.len() as int] as int));
        }
        consumed += read;
    }
    proof {
        assert(consumed == length);
        assert(frame@.payload.take(frame@.payload.len() as int) =~= frame@.payload);
    }
    (retired, outputs, total_in, total_out)
}

// RFC mapping: DEFLATE (RFC 1951), section 3.2.4 (copying stored-block payloads).
// Internal output bound for payload copied during the header-processing call.
spec fn header_written(header_payload: usize, output: Writer<'_>) -> nat {
    vstd::math::min(header_payload as int, output.capacity_spec() as int) as nat
}

#[verifier::spinoff_prover]
#[verifier::rlimit(40)]
fn supplied_body_calls<'a>(
    state: &mut State<'a>, ptr: *const u8, start: Ghost<nat>,
    permission: Tracked<&'a PointsToSlice<u8>>, length: usize, header_payload: usize,
    header_output: Writer<'a>, offers: &[u8], outputs: Vec<Writer<'a>>,
    flush: crate::InflateFlush, total_in: core::ffi::c_ulong,
) -> (result: (Writer<'a>, Vec<Writer<'a>>, Vec<Writer<'a>>, core::ffi::c_ulong, core::ffi::c_ulong))
    requires
        old(state).mode == Mode::Stored, old(state).wrap == 0,
        old(state).writer.valid(), old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0,
        old(state).window.valid(), old(state).window.ring_valid(), old(state).window.storage_initialized(),
        old(state).window.size_spec() == 0,
        old(state).window.capacity_spec() == 0 || old(state).window.capacity_spec() >= 64,
        header_payload <= length <= 65535,
        permission@.matches_range(ptr as *mut u8, start@, length as nat + 4),
        permission@.initialized(start@, length as nat + 4),
        crate::stored_block_specs::body(
            permission@.values(start@, length as nat + 4), permission@.values(start@ + 4, length as nat)),
        header_output.valid(), header_output.filled_spec() == 0, header_output.capacity_spec() <= u32::MAX,
        matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
        outputs.len() == offers.len(),
        length > header_written(header_payload, header_output) ==> outputs.len() > 0,
        offered_capacity(outputs@, offers@) >= length - header_written(header_payload, header_output),
        empty_bounded_outputs(outputs@),
    ensures
        final(state).mode == if old(state).flags.0 & 1 != 0 { Mode::Done } else { Mode::TypeDo },
        final(state).length == 0, final(state).writer.valid(),
        final(state).wrap == 0, final(state).flags.0 == old(state).flags.0,
        final(state).window.valid(), final(state).window.ring_valid(), final(state).window.storage_initialized(),
        final(state).window.size_spec() == 0,
        final(state).window.capacity_spec() == old(state).window.capacity_spec(),
        final(state).window.pointer_spec() == old(state).window.pointer_spec(),
        final(state).window.released() == old(state).window.released(),
        final(state).window.owns_storage() == old(state).window.owns_storage(),
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.count() == 0, final(state).bit_reader.remaining() == 0,
        final(state).total as nat == (old(state).total as nat + length as nat) % (usize::MAX as nat + 1),
        result.3 as nat == (total_in as nat + 4 + length as nat) % (core::ffi::c_ulong::MAX as nat + 1),
        result.4 as nat == final(state).total as nat % (core::ffi::c_ulong::MAX as nat + 1),
        result.0 == old(state).writer, result.0.valid(),
        result.1.len() + result.2.len() == outputs.len(),
        length > header_written(header_payload, header_output) ==> result.1.len() > 0
            && same_storage(result.1@[0], header_output)
            && result.1@[0].filled_spec() == header_written(header_payload, header_output)
            && result.1@[0].contents().skip(result.1@[0].filled_spec() as int)
                == header_output.contents().skip(result.1@[0].filled_spec() as int),
        length == header_written(header_payload, header_output) ==> result.1.len() == 0
            && same_storage(final(state).writer, header_output)
            && final(state).writer.filled_spec() == length
            && final(state).writer.contents().skip(length as int) == header_output.contents().skip(length as int),
        result.2@ == outputs@.take(result.2.len() as int),
        forall|i: int| 0 <= i < result.1.len() ==> (#[trigger] result.1@[i]).valid(),
        forall|i: int| 1 <= i < result.1.len() ==>
            same_storage(#[trigger] result.1@[i], outputs@[outputs.len() as int - i])
                && result.1@[i].contents().skip(result.1@[i].filled_spec() as int)
                    == outputs@[outputs.len() as int - i].contents().skip(result.1@[i].filled_spec() as int),
        length > header_written(header_payload, header_output) ==>
            same_storage(final(state).writer, outputs@[result.2.len() as int])
            && final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
                == outputs@[result.2.len() as int].contents().skip(final(state).writer.filled_spec() as int),
        output_bytes(result.1@) + final(state).writer.bytes()
            == permission@.values(start@ + 4, length as nat),
{
    let ghost initial = *state;
    let tracked lender = permission.get();
    let ghost body = lender.values(start@, length as nat + 4);
    let ghost payload = lender.values(start@ + 4, length as nat);
    proof {
        assert(crate::reader_input::readable(ptr, (4 + header_payload) as usize, start@, Some(lender)));
        let header = crate::reader_input::bytes((4 + header_payload) as usize, start@, Some(lender));
        assert(header =~= body.take(4 + header_payload as int));
        assert(bits::input_bits(header) =~= bits::input_bits(body).take(32 + 8 * header_payload as int));
        crate::stored_start_proofs::emitted_body(body, payload);
        assert(bits::input_bits(header).skip(0) =~= bits::input_bits(header));
        assert(bits::input_bits(body).skip(0) =~= bits::input_bits(body));
        assert(bits::input_bits(header).take(32) =~= bits::input_bits(body).take(32));
        assert(bits::buffered_bits(state.bit_reader.word(), state.bit_reader.count()) =~= Seq::<bool>::empty());
    }
    let (_, original, header_total, header_out, _, _) = super::supplied_header_exit_call(
        state, ptr, 4 + header_payload, start, Tracked(Some(lender)), header_output, flush, total_in,
        Ghost(crate::stored_start::StoredOutcome::Length(length)));
    let copied = state.writer.len();
    proof {
        assert(copied == header_written(header_payload, header_output));
        assert(state.writer.bytes() =~= payload.take(copied as int));
    }
    if copied == length {
        let retired = Vec::new();
        proof {
            state.writer.storage_len();
            vstd::arithmetic::div_mod::lemma_small_mod(state.total as nat, usize::MAX as nat + 1);
            assert(outputs@.take(outputs.len() as int) =~= outputs@);
            assert(state.writer.bytes() =~= payload);
        }
        return (original, retired, outputs, header_total, header_out);
    }
    vstd::layout::layout_for_type_is_valid::<u8>();
    proof {
        vstd::arithmetic::div_mod::lemma_small_mod((ptr.addr() as nat + 4 + copied) as nat, usize::MAX as nat + 1);
    }
    let next = ptr.wrapping_add(4 + copied);
    let (retired, unused, final_in, final_out) = supplied_copy_call_schedule(
        state, next, Ghost((start@ + 4 + copied) as nat), Tracked(lender), offers, outputs, flush, header_total);
    proof {
        vstd::arithmetic::div_mod::lemma_add_mod_noop_right(
            length as int - copied, total_in as int + 4 + copied, core::ffi::c_ulong::MAX as int + 1);
        vstd::arithmetic::div_mod::lemma_add_mod_noop_right(
            length as int - copied, initial.total as int + copied, usize::MAX as int + 1);
        let ghost header = retired@[0];
        header.storage_len();
        assert(retired@.take(1).drop_last() =~= Seq::<Writer<'a>>::empty());
        assert(retired@.take(1).last() == header);
        assert(output_bytes(retired@.take(1)) =~= header.bytes()) by {
            reveal_with_fuel(output_bytes, 2);
        }
        output_bytes_concat(retired@.take(1), retired@.skip(1));
        assert(retired@.take(1) + retired@.skip(1) =~= retired@);
        assert(lender.values((start@ + 4 + copied) as nat, (length - copied) as nat) =~= payload.skip(copied as int));
        assert(header.bytes() + (output_bytes(retired@.skip(1)) + state.writer.bytes()) =~= payload);
        assert((header.bytes() + output_bytes(retired@.skip(1))) + state.writer.bytes() =~= payload);
    }
    (original, retired, unused, final_in, final_out)
}

#[verifier::spinoff_prover]
fn supplied_frame_calls<'a>(
    state: &mut State<'a>, ptr: *const u8, start: Ghost<nat>,
    permission: Tracked<&'a PointsToSlice<u8>>, length: usize, header_payload: usize, last: Ghost<bool>,
    tag_output: Writer<'a>, header_output: Writer<'a>, offers: &[u8], outputs: Vec<Writer<'a>>,
    flush: crate::InflateFlush, total_in: core::ffi::c_ulong,
) -> (result: (Writer<'a>, Writer<'a>, Vec<Writer<'a>>, Vec<Writer<'a>>, core::ffi::c_ulong, core::ffi::c_ulong))
    requires
        matches!(old(state).mode, Mode::Type | Mode::TypeDo),
        old(state).wrap == 0, old(state).flags.0 & 1 == 0,
        old(state).writer.valid(), old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0,
        old(state).window.valid(), old(state).window.ring_valid(), old(state).window.storage_initialized(),
        old(state).window.size_spec() == 0,
        old(state).window.capacity_spec() == 0 || old(state).window.capacity_spec() >= 64,
        header_payload <= length <= 65535,
        permission@.matches_range(ptr as *mut u8, start@, length as nat + 5),
        permission@.initialized(start@, length as nat + 5),
        bits::input_bits(permission@.values(start@, 1))
            == bits::octet_padded(crate::block_header_specs::bits(crate::block_header::BlockType::StoredBlock, last@)),
        crate::stored_block_specs::body(
            permission@.values(start@ + 1, length as nat + 4), permission@.values(start@ + 5, length as nat)),
        tag_output.valid(), tag_output.filled_spec() == 0, tag_output.capacity_spec() <= u32::MAX,
        header_output.valid(), header_output.filled_spec() == 0, header_output.capacity_spec() <= u32::MAX,
        matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
        outputs.len() == offers.len(),
        length > header_written(header_payload, header_output) ==> outputs.len() > 0,
        offered_capacity(outputs@, offers@) >= length - header_written(header_payload, header_output),
        empty_bounded_outputs(outputs@),
    ensures
        final(state).mode == if last@ { Mode::Done } else { Mode::TypeDo },
        final(state).length == 0, final(state).writer.valid(),
        final(state).wrap == 0,
        final(state).flags.0 == if last@ { old(state).flags.0 | 1 } else { old(state).flags.0 & !1u8 },
        (final(state).flags.0 & 1 != 0) == last@,
        final(state).window.valid(), final(state).window.ring_valid(), final(state).window.storage_initialized(),
        final(state).window.size_spec() == 0,
        final(state).window.capacity_spec() == old(state).window.capacity_spec(),
        final(state).window.pointer_spec() == old(state).window.pointer_spec(),
        final(state).window.released() == old(state).window.released(),
        final(state).window.owns_storage() == old(state).window.owns_storage(),
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.count() == 0, final(state).bit_reader.remaining() == 0,
        final(state).total as nat == (old(state).total as nat + length as nat) % (usize::MAX as nat + 1),
        result.4 as nat == (total_in as nat + 5 + length as nat) % (core::ffi::c_ulong::MAX as nat + 1),
        result.5 as nat == final(state).total as nat % (core::ffi::c_ulong::MAX as nat + 1),
        result.0 == old(state).writer, result.0.valid(),
        result.1 == tag_output, result.1.valid(),
        result.2.len() + result.3.len() == outputs.len(),
        length > header_written(header_payload, header_output) ==> result.2.len() > 0
            && same_storage(result.2@[0], header_output)
            && result.2@[0].filled_spec() == header_written(header_payload, header_output)
            && result.2@[0].contents().skip(result.2@[0].filled_spec() as int)
                == header_output.contents().skip(result.2@[0].filled_spec() as int),
        length == header_written(header_payload, header_output) ==> result.2.len() == 0
            && same_storage(final(state).writer, header_output)
            && final(state).writer.filled_spec() == length
            && final(state).writer.contents().skip(length as int) == header_output.contents().skip(length as int),
        result.3@ == outputs@.take(result.3.len() as int),
        forall|i: int| 0 <= i < result.2.len() ==> (#[trigger] result.2@[i]).valid(),
        forall|i: int| 1 <= i < result.2.len() ==>
            same_storage(#[trigger] result.2@[i], outputs@[outputs.len() as int - i])
                && result.2@[i].contents().skip(result.2@[i].filled_spec() as int)
                    == outputs@[outputs.len() as int - i].contents().skip(result.2@[i].filled_spec() as int),
        length > header_written(header_payload, header_output) ==>
            same_storage(final(state).writer, outputs@[result.3.len() as int])
            && final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
                == outputs@[result.3.len() as int].contents().skip(final(state).writer.filled_spec() as int),
        output_bytes(result.2@) + final(state).writer.bytes()
            == permission@.values(start@ + 5, length as nat),
{
    let tracked lender = permission.get();
    proof {
        assert(crate::reader_input::readable(ptr, 1, start@, Some(lender)));
        assert(crate::reader_input::bytes(1, start@, Some(lender)) =~= lender.values(start@, 1));
    }
    let (_, original, tag_total, _, _) = super::supplied_tag_call(
        state, ptr, start, Tracked(Some(lender)), tag_output, flush, total_in, last);
    vstd::layout::layout_for_type_is_valid::<u8>();
    proof {
        vstd::arithmetic::div_mod::lemma_small_mod(ptr.addr() as nat + 1, usize::MAX as nat + 1);
    }
    let next = ptr.wrapping_add(1);
    let (tag_writer, retired, unused, final_in, final_out) = supplied_body_calls(
        state, next, Ghost((start@ + 1) as nat), Tracked(lender), length, header_payload,
        header_output, offers, outputs, flush, tag_total);
    proof {
        vstd::arithmetic::div_mod::lemma_add_mod_noop_right(
            length as int + 4, total_in as int + 1, core::ffi::c_ulong::MAX as int + 1);
    }
    (original, tag_writer, retired, unused, final_in, final_out)
}

struct FrameCallSupply<'a> {
    length: usize,
    header_payload: usize,
    tag: Writer<'a>,
    header: Writer<'a>,
    offers: Vec<u8>,
    outputs: Vec<Writer<'a>>,
}

// RFC mapping: DEFLATE (RFC 1951), section 3.2.4 (copying stored-block payloads).
// Internal supply invariant: empty writers and sufficient offered capacity for the stored payload.
spec fn frame_supply_valid(supply: FrameCallSupply<'_>, frame: StoredFrame) -> bool {
    &&& supply.length == frame.payload.len()
    &&& supply.header_payload <= supply.length
    &&& supply.tag.valid() && supply.tag.filled_spec() == 0 && supply.tag.capacity_spec() <= u32::MAX
    &&& supply.header.valid() && supply.header.filled_spec() == 0 && supply.header.capacity_spec() <= u32::MAX
    &&& supply.outputs.len() == supply.offers.len()
    &&& (supply.length > header_written(supply.header_payload, supply.header) ==> supply.outputs.len() > 0)
    &&& offered_capacity(supply.outputs@, supply.offers@)
        >= supply.length - header_written(supply.header_payload, supply.header)
    &&& empty_bounded_outputs(supply.outputs@)
}

#[verifier::spinoff_prover]
proof fn frame_wire_interval(
    permission: &PointsToSlice<u8>, start: nat, len: nat, consumed: nat, frames: Seq<StoredFrame>,
)
    requires
        permission.initialized(start, len), consumed <= len,
        history::frames_valid(frames), frames.len() > 0,
        permission.values(start, len).skip(consumed as int) == wire_bytes(frames),
    ensures
        consumed + frames[0].payload.len() + 5 <= len,
        permission.values(start + consumed + 1, frames[0].payload.len() + 4) == frames[0].body,
        permission.values(start + consumed + 5, frames[0].payload.len()) == frames[0].payload,
        bits::input_bits(permission.values(start + consumed, 1))
            == bits::octet_padded(crate::block_header_specs::bits(crate::block_header::BlockType::StoredBlock, frames[0].last)),
        permission.values(start, len).skip(consumed as int + frames[0].payload.len() + 5)
            == wire_bytes(frames.skip(1)),
        history::payloads(frames) == frames[0].payload + history::payloads(frames.skip(1)),
{
    let wire = permission.values(start, len);
    let frame = frames[0];
    let length = frame.payload.len();
    split_first(frames);
    assert(frame_bytes(frame).len() == length + 5);
    assert(wire.skip(consumed as int) == frame_bytes(frame) + wire_bytes(frames.skip(1)));
    assert(wire.skip(consumed as int).take(length as int + 5) =~= frame_bytes(frame));
    assert(wire.subrange(consumed as int, consumed as int + length + 5)
        =~= wire.skip(consumed as int).take(length as int + 5));
    assert(frame_bytes(frame).skip(1) =~= frame.body);
    assert(wire.subrange(consumed as int + 1, consumed as int + length + 5)
        =~= frame_bytes(frame).skip(1));
    assert(permission.values(start + consumed + 1, length + 4) =~= frame.body);
    assert(permission.values(start + consumed + 5, length) =~= frame.payload);
    frame_encoding(frame);
    let header = bits::octet_padded(crate::block_header_specs::bits(
        crate::block_header::BlockType::StoredBlock, frame.last));
    assert(header.len() == 8);
    assert(bits::input_bits(frame_bytes(frame)).take(8) =~= header);
    assert(bits::input_bits(permission.values(start + consumed, 1))
        =~= bits::input_bits(frame_bytes(frame)).take(8));
    assert(wire.skip(consumed as int).skip(length as int + 5) =~= wire_bytes(frames.skip(1)));
    assert(wire.skip(consumed as int + length + 5)
        =~= wire.skip(consumed as int).skip(length as int + 5));
}

#[verifier::spinoff_prover]
fn supplied_history_calls<'a>(
    state: &mut State<'a>, ptr: *const u8, len: usize, start: Ghost<nat>,
    permission: Tracked<&'a PointsToSlice<u8>>, frames: Ghost<Seq<StoredFrame>>,
    accepted: Ghost<Seq<u8>>, mut supplies: Vec<FrameCallSupply<'a>>,
    flush: crate::InflateFlush, mut total_in: core::ffi::c_ulong,
) -> (result: (Vec<Writer<'a>>, Vec<Vec<Writer<'a>>>, core::ffi::c_ulong, core::ffi::c_ulong))
    requires
        matches!(old(state).mode, Mode::Type | Mode::TypeDo),
        old(state).wrap == 0, old(state).flags.0 & 1 == 0,
        old(state).writer.valid(), old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0,
        old(state).window.valid(), old(state).window.ring_valid(), old(state).window.storage_initialized(),
        old(state).window.size_spec() == 0,
        old(state).window.capacity_spec() == 0 || old(state).window.capacity_spec() >= 64,
        matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
        permission@.matches_range(ptr as *mut u8, start@, len as nat),
        permission@.initialized(start@, len as nat),
        history::history_valid(frames@, accepted@, bits::input_bits(permission@.values(start@, len as nat)),
            Seq::empty(), Seq::empty(), true),
        supplies.len() == frames@.len(),
        forall|i: int| 0 <= i < supplies.len() ==>
            frame_supply_valid(#[trigger] supplies@[i], frames@[frames@.len() as int - 1 - i]),
    ensures
        final(state).mode == Mode::Done, final(state).length == 0, final(state).writer.valid(),
        final(state).wrap == 0, final(state).flags.0 & 1 != 0,
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.count() == 0, final(state).bit_reader.remaining() == 0,
        final(state).total as nat
            == (old(state).total as nat + accepted@.len()) % (usize::MAX as nat + 1),
        result.2 as nat == (total_in as nat + len as nat) % (core::ffi::c_ulong::MAX as nat + 1),
        result.3 as nat == final(state).total as nat % (core::ffi::c_ulong::MAX as nat + 1),
        result.0.len() > 0, result.0@[0] == old(state).writer,
        forall|i: int| 0 <= i < result.0.len() ==> (#[trigger] result.0@[i]).valid(),
        result.1.len() == supplies.len(),
        forall|i: int| 0 <= i < result.1.len() ==>
            (#[trigger] result.1@[i])@ == supplies@[supplies.len() as int - 1 - i].outputs@
                .take(result.1@[i].len() as int),
        output_bytes(result.0@) + final(state).writer.bytes() == old(state).writer.bytes() + accepted@,
{
    let ghost initial = *state;
    let ghost supplied = supplies@;
    let ghost initial_total_in = total_in;
    let tracked lender = permission.get();
    let ghost wire = lender.values(start@, len as nat);
    let ghost todo = frames@;
    let ghost decoded = Seq::<u8>::empty();
    let mut consumed = 0usize;
    let mut produced = 0usize;
    let mut index = 0usize;
    let mut total_out = 0;
    let mut retired: Vec<Writer<'a>> = Vec::new();
    let mut unused: Vec<Vec<Writer<'a>>> = Vec::new();
    proof {
        stream_encoding(frames@);
        assert(bits::input_bits(wire) =~= history::wire_bits(frames@));
        bits_injective(wire, wire_bytes(frames@));
        assert(accepted@ =~= history::payloads(frames@));
        assert(wire.skip(0) =~= wire);
        assert(supplied.take(supplied.len() as int) =~= supplied);
        assert(initial.writer.bytes() + decoded =~= initial.writer.bytes());
        vstd::arithmetic::div_mod::lemma_small_mod(total_in as nat, core::ffi::c_ulong::MAX as nat + 1);
        vstd::arithmetic::div_mod::lemma_small_mod(state.total as nat, usize::MAX as nat + 1);
    }
    vstd::layout::layout_for_type_is_valid::<u8>();
    while supplies.len() > 0
        invariant
            initial == *old(state), supplied.len() == frames@.len(), frames@.len() > 0,
            history::frames_valid(frames@), history::finished(frames@),
            matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
            lender.matches_range(ptr as *mut u8, start@, len as nat),
            lender.initialized(start@, len as nat), wire == lender.values(start@, len as nat),
            index + supplies.len() == supplied.len(), unused.len() == index,
            supplies@ == supplied.take(supplies.len() as int),
            todo == frames@.skip(index as int), todo.len() == supplies.len(),
            history::frames_valid(todo), todo.len() > 0 ==> history::finished(todo),
            produced == decoded.len(), produced <= consumed <= len,
            wire.skip(consumed as int) == wire_bytes(todo),
            accepted@ == decoded + history::payloads(todo),
            state.wrap == 0, state.writer.valid(),
            state.bit_reader.cache_valid(), state.bit_reader.clean_cache(), state.bit_reader.count() == 0,
            index > 0 ==> state.bit_reader.remaining() == 0 && state.length == 0,
            supplies.len() > 0 ==> matches!(state.mode, Mode::Type | Mode::TypeDo) && state.flags.0 & 1 == 0,
            supplies.len() == 0 ==> state.mode == Mode::Done && state.flags.0 & 1 != 0,
            state.window.valid(), state.window.ring_valid(), state.window.storage_initialized(),
            state.window.size_spec() == 0,
            state.window.capacity_spec() == initial.window.capacity_spec(),
            state.window.capacity_spec() == 0 || state.window.capacity_spec() >= 64,
            state.total as nat == (initial.total as nat + produced as nat) % (usize::MAX as nat + 1),
            total_in as nat == (initial_total_in as nat + consumed as nat) % (core::ffi::c_ulong::MAX as nat + 1),
            index > 0 ==> total_out as nat == state.total as nat % (core::ffi::c_ulong::MAX as nat + 1),
            output_bytes(retired@) + state.writer.bytes() == initial.writer.bytes() + decoded,
            index == 0 ==> retired.len() == 0 && state.writer == initial.writer,
            index > 0 ==> retired.len() > 0 && retired@[0] == initial.writer,
            forall|i: int| 0 <= i < supplied.len() ==>
                frame_supply_valid(#[trigger] supplied[i], frames@[frames@.len() as int - 1 - i]),
            forall|i: int| 0 <= i < retired.len() ==> (#[trigger] retired@[i]).valid(),
            forall|i: int| 0 <= i < unused.len() ==>
                (#[trigger] unused@[i])@ == supplied[supplied.len() as int - 1 - i].outputs@
                    .take(unused@[i].len() as int),
        decreases supplies.len(),
    {
        let ghost before = *state;
        let ghost before_retired = retired@;
        let ghost before_unused = unused@;
        let ghost frame = todo[0];
        let supply = supplies.pop().unwrap();
        let length = supply.length;
        proof {
            assert(supply == supplied[supplies.len() as int]);
            assert(frame_supply_valid(supply, frame));
            frame_wire_interval(lender, start@, len as nat, consumed as nat, todo);
            vstd::arithmetic::div_mod::lemma_small_mod(ptr.addr() as nat + consumed as nat, usize::MAX as nat + 1);
        }
        let next = ptr.wrapping_add(consumed);
        let (previous, tag, mut part, rest, next_total, next_out) = supplied_frame_calls(
            state, next, Ghost((start@ + consumed) as nat), Tracked(lender), length, supply.header_payload, Ghost(frame.last),
            supply.tag, supply.header, &supply.offers, supply.outputs, flush, total_in);
        let ghost part_bytes = output_bytes(part@);
        proof {
            tag.storage_len();
            assert(tag.bytes() =~= Seq::<u8>::empty());
            crate::output_count_proofs::append(
                (initial.total as nat + produced as nat) as nat, before.total, length, state.total);
            vstd::arithmetic::div_mod::lemma_add_mod_noop_right(
                length as int + 5, initial_total_in as int + consumed as int,
                core::ffi::c_ulong::MAX as int + 1);
        }
        retired.push(previous);
        assert(retired@.drop_last() =~= before_retired);
        assert(retired@.last() == before.writer);
        assert(output_bytes(retired@) == output_bytes(before_retired) + before.writer.bytes());
        let ghost with_previous = retired@;
        retired.push(tag);
        proof {
            assert(retired@.drop_last() =~= with_previous);
            assert(output_bytes(retired@) =~= output_bytes(with_previous));
            output_bytes_concat(retired@, part@);
        }
        let ghost prefix = retired@;
        let ghost portion = part@;
        retired.append(&mut part);
        unused.push(rest);
        proof {
            assert forall|i: int| 0 <= i < retired.len() implies (#[trigger] retired@[i]).valid() by {
                if i < prefix.len() { assert(retired@[i] == prefix[i]); }
                else { assert(retired@[i] == portion[i - prefix.len()]); }
            }
            vstd::seq_lib::lemma_concat_associative(
                output_bytes(with_previous), part_bytes, state.writer.bytes());
            assert(output_bytes(retired@) + state.writer.bytes()
                =~= initial.writer.bytes() + decoded + frame.payload);
            assert((initial.writer.bytes() + decoded) + frame.payload
                =~= initial.writer.bytes() + (decoded + frame.payload));
            assert forall|i: int| 0 <= i < unused.len() implies
                (#[trigger] unused@[i])@ == supplied[supplied.len() as int - 1 - i].outputs@
                    .take(unused@[i].len() as int) by {
                if i < before_unused.len() { assert(unused@[i] == before_unused[i]); }
                else { assert(i == index); }
            }
            assert(supplies@ =~= supplied.take(supplies.len() as int));
            assert(todo.skip(1) =~= frames@.skip(index as int + 1));
            assert(wire.skip(consumed as int + length + 5) =~= wire_bytes(todo.skip(1)));
            assert((decoded + frame.payload) + history::payloads(todo.skip(1)) =~= accepted@);
            assert(frame.last == (todo.len() == 1));
            assert forall|i: int| 0 <= i < todo.skip(1).len() implies
                crate::stored_block_specs::body((#[trigger] todo.skip(1)[i]).body, todo.skip(1)[i].payload)
                    && (i + 1 < todo.skip(1).len() ==> !todo.skip(1)[i].last) by {
                assert(todo.skip(1)[i] == todo[i + 1]);
            }
            if todo.len() > 1 {
                assert(todo.skip(1).last() == todo.last());
            }
            if before_retired.len() == 0 {
                assert(prefix[0] == before.writer);
            } else {
                assert(prefix[0] == before_retired[0]);
            }
            assert(retired@[0] == initial.writer);
        }
        consumed += length + 5;
        produced += length;
        index += 1;
        total_in = next_total;
        total_out = next_out;
        proof {
            decoded = decoded + frame.payload;
            todo = todo.skip(1);
        }
    }
    proof {
        assert(todo =~= Seq::<StoredFrame>::empty());
        assert(wire.skip(consumed as int).len() == len - consumed);
        assert(decoded =~= accepted@);
    }
    (retired, unused, total_in, total_out)
}

// RFC mapping: DEFLATE (RFC 1951), section 3.2.4 (copying stored-block payloads).
// Internal sum of usable output capacities, capped by each 32-bit offer across frames.
spec fn cross_frame_capacity(outputs: Seq<Writer<'_>>, offers: Seq<u32>) -> int
    decreases outputs.len(),
{
    if outputs.len() == 0 { 0 }
    else {
        cross_frame_capacity(outputs.drop_last(), offers)
            + vstd::math::min(outputs.last().capacity_spec() as int, offers[outputs.len() - 1] as int)
    }
}

#[verifier::spinoff_prover]
#[verifier::rlimit(40)]
fn supplied_cross_frame_calls<'a>(
    state: &mut State<'a>, ptr: *const u8, len: usize, start: Ghost<nat>,
    permission: Tracked<&'a PointsToSlice<u8>>, frames: Ghost<Seq<StoredFrame>>,
    accepted: Ghost<Seq<u8>>, offers: &[u32], mut outputs: Vec<Writer<'a>>,
    flush: crate::InflateFlush, mut total_in: core::ffi::c_ulong,
) -> (result: (Vec<Writer<'a>>, Vec<Writer<'a>>, core::ffi::c_ulong, core::ffi::c_ulong))
    requires
        matches!(old(state).mode, Mode::Type | Mode::TypeDo),
        old(state).wrap == 0, old(state).flags.0 & 1 == 0,
        old(state).writer.valid(), old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0,
        old(state).window.valid(), old(state).window.ring_valid(), old(state).window.storage_initialized(),
        old(state).window.size_spec() == 0,
        old(state).window.capacity_spec() == 0 || old(state).window.capacity_spec() >= 64,
        matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
        permission@.matches_range(ptr as *mut u8, start@, len as nat),
        permission@.initialized(start@, len as nat),
        history::history_valid(frames@, accepted@, bits::input_bits(permission@.values(start@, len as nat)),
            Seq::empty(), Seq::empty(), true),
        outputs.len() == offers.len(), cross_frame_capacity(outputs@, offers@) >= len,
        empty_bounded_outputs(outputs@),
    ensures
        final(state).mode == Mode::Done, final(state).length == 0, final(state).writer.valid(),
        final(state).wrap == 0, final(state).flags.0 & 1 != 0, final(state).flush == flush,
        final(state).checksum == old(state).checksum, final(state).error_message == old(state).error_message,
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.count() == 0, final(state).bit_reader.remaining() == 0,
        final(state).total as nat
            == (old(state).total as nat + accepted@.len()) % (usize::MAX as nat + 1),
        result.2 as nat == (total_in as nat + len as nat) % (core::ffi::c_ulong::MAX as nat + 1),
        result.3 as nat == final(state).total as nat % (core::ffi::c_ulong::MAX as nat + 1),
        final(state).window.valid(), final(state).window.ring_valid(), final(state).window.storage_initialized(),
        final(state).window.size_spec() == 0,
        final(state).window.pointer_spec() == old(state).window.pointer_spec(),
        final(state).window.capacity_spec() == old(state).window.capacity_spec(),
        final(state).window.released() == old(state).window.released(),
        final(state).window.owns_storage() == old(state).window.owns_storage(),
        result.0.len() > 0, result.0.len() + result.1.len() == outputs.len(),
        result.0@[0] == old(state).writer, result.1@ == outputs@.take(result.1.len() as int),
        forall|i: int| 0 <= i < result.0.len() ==> (#[trigger] result.0@[i]).valid(),
        forall|i: int| 1 <= i < result.0.len() ==>
            same_storage(#[trigger] result.0@[i], outputs@[outputs.len() as int - i])
                && result.0@[i].contents().skip(result.0@[i].filled_spec() as int)
                    == outputs@[outputs.len() as int - i].contents().skip(result.0@[i].filled_spec() as int),
        same_storage(final(state).writer, outputs@[result.1.len() as int]),
        final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
            == outputs@[result.1.len() as int].contents().skip(final(state).writer.filled_spec() as int),
        output_bytes(result.0@.skip(1)) + final(state).writer.bytes() == accepted@,
{
    hide(wire_bytes);
    hide(frame_bytes);
    hide(history::payloads);
    hide(super::frame_cursor);
    hide(output_bytes);
    hide(cross_frame_capacity);
    let ghost initial = *state;
    let ghost supplied = outputs@;
    let ghost initial_total_in = total_in;
    let tracked lender = permission.get();
    let ghost wire = lender.values(start@, len as nat);
    let ghost todo = frames@;
    let ghost local = 0nat;
    let ghost produced = 0nat;
    let mut consumed = 0usize;
    let mut retired: Vec<Writer<'a>> = Vec::new();
    let mut total_out = 0;
    proof {
        stream_encoding(frames@);
        bits_injective(wire, wire_bytes(frames@));
        split_first(frames@);
        assert(super::frame_cursor(state, frames@[0], 0)) by { reveal(super::frame_cursor); }
        assert(frame_bytes(frames@[0]).len() >= 5) by { reveal(frame_bytes); }
        assert(len >= 5);
        assert(accepted@ =~= history::payloads(frames@));
        assert(wire.skip(0) =~= wire);
        assert(accepted@.skip(0) =~= accepted@);
        assert(accepted@.take(0) =~= Seq::<u8>::empty());
        assert(supplied.take(supplied.len() as int) =~= supplied);
        vstd::arithmetic::div_mod::lemma_small_mod(total_in as nat, core::ffi::c_ulong::MAX as nat + 1);
        vstd::arithmetic::div_mod::lemma_small_mod(state.total as nat, usize::MAX as nat + 1);
    }
    vstd::layout::layout_for_type_is_valid::<u8>();
    while outputs.len() > 0 && consumed < len
        invariant
            initial == *old(state), supplied.len() == offers.len(), len >= 5, wire.len() == len,
            lender.matches_range(ptr as *mut u8, start@, len as nat),
            lender.initialized(start@, len as nat), wire == lender.values(start@, len as nat),
            matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
            consumed <= len, produced <= accepted@.len(),
            history::frames_valid(todo), local <= wire_bytes(todo).len(),
            todo.len() > 0 ==> history::finished(todo) && local < frame_bytes(todo[0]).len()
                && super::frame_cursor(state, todo[0], local),
            todo.len() == 0 ==> local == 0 && state.mode == Mode::Done
                && state.flags.0 & 1 != 0 && state.length == 0 && state.bit_reader.count() == 0,
            wire.skip(consumed as int) == wire_bytes(todo).skip(local as int),
            accepted@.skip(produced as int)
                == history::payloads(todo).skip(if local < 5 { 0 } else { local as int - 5 }),
            state.wrap == 0, state.writer.valid(),
            state.checksum == initial.checksum, state.error_message == initial.error_message,
            state.bit_reader.cache_valid(), state.bit_reader.clean_cache(),
            consumed == len ==> state.bit_reader.remaining() == 0,
            retired.len() > 0 ==> state.flush == flush,
            state.window.valid(), state.window.ring_valid(), state.window.storage_initialized(),
            state.window.size_spec() == 0,
            state.window.pointer_spec() == initial.window.pointer_spec(),
            state.window.capacity_spec() == initial.window.capacity_spec(),
            state.window.released() == initial.window.released(),
            state.window.owns_storage() == initial.window.owns_storage(),
            state.window.capacity_spec() == 0 || state.window.capacity_spec() >= 64,
            state.total as nat == (initial.total as nat + produced) % (usize::MAX as nat + 1),
            total_in as nat == (initial_total_in as nat + consumed as nat) % (core::ffi::c_ulong::MAX as nat + 1),
            retired.len() > 0 ==> total_out as nat == state.total as nat % (core::ffi::c_ulong::MAX as nat + 1),
            retired.len() + outputs.len() == supplied.len(),
            outputs@ == supplied.take(outputs.len() as int),
            empty_bounded_outputs(supplied),
            forall|i: int| 0 <= i < retired.len() ==> (#[trigger] retired@[i]).valid(),
            forall|i: int| 1 <= i < retired.len() ==>
                same_storage(#[trigger] retired@[i], supplied[supplied.len() as int - i])
                    && retired@[i].contents().skip(retired@[i].filled_spec() as int)
                        == supplied[supplied.len() as int - i].contents().skip(retired@[i].filled_spec() as int),
            retired.len() == 0 ==> state.writer == initial.writer && consumed == 0 && produced == 0,
            retired.len() > 0 ==> retired@[0] == initial.writer
                && same_storage(state.writer, supplied[outputs.len() as int])
                && state.writer.contents().skip(state.writer.filled_spec() as int)
                    == supplied[outputs.len() as int].contents().skip(state.writer.filled_spec() as int),
            consumed < len ==> consumed + cross_frame_capacity(outputs@, offers@) >= len,
            accepted@.take(produced as int) == if retired.len() == 0 { Seq::<u8>::empty() }
                else { output_bytes(retired@.skip(1)) + state.writer.bytes() },
        decreases outputs.len(),
    {
        let ghost before = *state;
        let ghost previous_retired = retired@;
        let ghost previous_outputs = outputs@;
        let output = outputs.pop().unwrap();
        let ghost position = (start@ + consumed) as nat;
        proof {
            if todo.len() == 0 {
                assert(wire_bytes(todo) =~= Seq::<u8>::empty()) by { reveal(wire_bytes); }
                assert(wire.skip(consumed as int).len() == len - consumed);
            }
            assert(todo.len() > 0);
            split_first(todo);
            vstd::arithmetic::div_mod::lemma_small_mod(ptr.addr() as nat + consumed as nat, usize::MAX as nat + 1);
        }
        let next = ptr.wrapping_add(consumed);
        let amount = core::cmp::min(len - consumed, offers[outputs.len()] as usize);
        proof {
            assert(crate::reader_input::readable(next, amount, position, Some(lender)));
            assert(crate::reader_input::bytes(amount, position, Some(lender))
                =~= wire.skip(consumed as int).take(amount as int));
            assert(output == supplied[outputs.len() as int]);
            assert(outputs@ =~= supplied.take(outputs.len() as int));
        }
        let (_, previous, next_total, next_out, read, cursor) = super::supplied_history_resume_call(
            state, next, amount, Ghost(position), Tracked(Some(lender)), output, flush, total_in,
            Ghost(todo), Ghost(local));
        let ghost copied = state.writer.filled_spec();
        proof {
            let prior = if local < 5 { 0nat } else { (local - 5) as nat };
            super::history_cursor_suffix(todo, (local + amount) as nat, prior + output.capacity_spec() as nat);
            assert(state.writer.bytes() =~= accepted@.skip(produced as int).take(copied as int));
            assert(wire.skip(consumed as int + read) =~= wire.skip(consumed as int).skip(read as int));
            assert(wire_bytes(todo).skip(local as int).skip(read as int)
                =~= wire_bytes(todo).skip(cursor@.read as int));
            assert(accepted@.skip(produced as int + copied) =~= accepted@.skip(produced as int).skip(copied as int));
            assert(history::payloads(todo).skip(prior as int).skip(copied as int)
                =~= history::payloads(todo).skip(cursor@.written as int));
            crate::output_count_proofs::append((initial.total as nat + produced) as nat, before.total, copied, state.total);
            vstd::arithmetic::div_mod::lemma_add_mod_noop_right(
                read as int, initial_total_in as int + consumed as int, core::ffi::c_ulong::MAX as int + 1);
        }
        total_in = next_total;
        total_out = next_out;
        retired.push(previous);
        proof {
            if previous_retired.len() == 0 {
                assert(retired@.skip(1) =~= Seq::<Writer<'a>>::empty());
                assert(output_bytes(retired@.skip(1)) =~= Seq::<u8>::empty()) by { reveal(output_bytes); }
            } else {
                assert(retired@.skip(1).drop_last() =~= previous_retired.skip(1));
                assert(retired@.skip(1).last() == before.writer);
                assert(output_bytes(retired@.skip(1))
                    == output_bytes(previous_retired.skip(1)) + before.writer.bytes()) by { reveal(output_bytes); }
                vstd::seq_lib::lemma_concat_associative(
                    output_bytes(previous_retired.skip(1)), before.writer.bytes(), state.writer.bytes());
            }
            assert(accepted@.take(produced as int) + accepted@.skip(produced as int).take(copied as int)
                =~= accepted@.take(produced as int + copied));
            assert(output_bytes(retired@.skip(1)) + state.writer.bytes() =~= accepted@.take(produced as int + copied));
            assert forall|i: int| 1 <= i < retired.len() implies
                same_storage(#[trigger] retired@[i], supplied[supplied.len() as int - i])
                    && retired@[i].contents().skip(retired@[i].filled_spec() as int)
                        == supplied[supplied.len() as int - i].contents().skip(retired@[i].filled_spec() as int) by {
                if i < previous_retired.len() { assert(retired@[i] == previous_retired[i]); }
                else { assert(retired@[i] == before.writer); }
            }
            assert(previous_outputs.drop_last() =~= outputs@);
            assert(previous_outputs.last() == output);
            assert(cross_frame_capacity(previous_outputs, offers@) == cross_frame_capacity(outputs@, offers@)
                + vstd::math::min(output.capacity_spec() as int, offers[outputs.len() as int] as int)) by {
                reveal(cross_frame_capacity);
            }
            assert(consumed + read < len ==> read >= vstd::math::min(
                output.capacity_spec() as int, offers[outputs.len() as int] as int));
            todo = todo.skip(cursor@.frame as int);
            local = cursor@.local;
            produced = (produced + copied) as nat;
            assert(history::frames_valid(todo));
            if todo.len() == 0 {
                assert(wire_bytes(todo) =~= Seq::<u8>::empty()) by { reveal(wire_bytes); }
                assert(local == 0);
                assert(state.mode == Mode::Done && state.length == 0
                    && state.flags.0 & 1 != 0 && state.bit_reader.count() == 0);
            }
            assert(todo.len() > 0 ==> local < frame_bytes(todo[0]).len()
                && super::frame_cursor(state, todo[0], local));
            assert(wire.skip(consumed as int + read) == wire_bytes(todo).skip(local as int));
            assert(accepted@.skip(produced as int)
                == history::payloads(todo).skip(if local < 5 { 0 } else { local as int - 5 }));
            assert(consumed + read < len ==> consumed + read + cross_frame_capacity(outputs@, offers@) >= len);
        }
        consumed += read;
    }
    proof {
        if outputs.len() == 0 {
            assert(cross_frame_capacity(outputs@, offers@) == 0) by { reveal(cross_frame_capacity); }
        }
        assert(consumed == len);
        if todo.len() > 0 {
            split_first(todo);
            assert(wire_bytes(todo).len() > local);
            assert(false);
        }
        assert(todo =~= Seq::<StoredFrame>::empty());
        reveal(history::payloads);
        assert(produced == accepted@.len());
        assert(accepted@.take(produced as int) =~= accepted@);
    }
    (retired, outputs, total_in, total_out)
}

proof fn append_retained_history(
    initial: Seq<u8>, observed: Seq<u8>, chunk: Seq<u8>,
    retained: Seq<u8>, updated: Seq<u8>, capacity: nat, have: nat, next_have: nat,
)
    requires
        initial.len() <= capacity,
        have == if initial.len() + observed.len() >= capacity { capacity }
            else { initial.len() + observed.len() },
        retained == (initial + observed).skip(initial.len() as int + observed.len() as int - have as int),
        next_have == if chunk.len() >= capacity - have { capacity } else { have + chunk.len() },
        updated == (retained + chunk).skip(have as int + chunk.len() as int - next_have as int),
    ensures
        next_have == if initial.len() + observed.len() + chunk.len() >= capacity { capacity }
            else { initial.len() + observed.len() + chunk.len() },
        updated == (initial + (observed + chunk))
            .skip(initial.len() as int + observed.len() as int + chunk.len() as int - next_have as int),
{
    let whole = initial + observed;
    let old_trim = initial.len() as int + observed.len() as int - have as int;
    let new_trim = have as int + chunk.len() as int - next_have as int;
    assert(0 <= old_trim <= whole.len());
    assert(0 <= new_trim <= have + chunk.len());
    assert((whole + chunk).skip(old_trim) =~= whole.skip(old_trim) + chunk);
    assert((whole + chunk).skip(old_trim).skip(new_trim)
        =~= (whole + chunk).skip(old_trim + new_trim));
    assert(updated =~= (initial + (observed + chunk)).skip(old_trim + new_trim));
}

struct RecycledStream<'a> {
    state: State<'a>,
    input: Tracked<PointsToSlice<u8>>,
    output: Tracked<PointsToSlice<u8>>,
    observed: Ghost<Seq<u8>>,
    code: crate::ReturnCode,
    total_in: core::ffi::c_ulong,
    total_out: core::ffi::c_ulong,
    last_written: usize,
    high_water: usize,
}

#[verifier::spinoff_prover]
#[verifier::rlimit(40)]
fn recycled_complete_calls<'a, 'b>(
    state: State<'a>, ptr: *const u8, len: usize, start: Ghost<nat>,
    permission: Tracked<PointsToSlice<u8>>, output_ptr: *mut u8, capacity: usize,
    output_permission: Tracked<PointsToSlice<u8>>, frames: Ghost<Seq<StoredFrame>>,
    accepted: Ghost<Seq<u8>>, flush: crate::InflateFlush, mut total_in: core::ffi::c_ulong,
) -> (result: RecycledStream<'b>)
    requires
        matches!(state.mode, Mode::Type | Mode::TypeDo), state.wrap == 0, state.flags.0 & 1 == 0,
        state.writer.valid(), state.writer.capacity_spec() == 0,
        state.bit_reader.cache_valid(), state.bit_reader.clean_cache(), state.bit_reader.count() == 0,
        state.window.valid(), state.window.ring_valid(), state.window.storage_initialized(),
        state.window.owns_storage(),
        state.head.is_none(),
        permission@.matches_range(ptr as *mut u8, start@, len as nat),
        permission@.initialized(start@, len as nat), len <= u32::MAX,
        history::history_valid(frames@, accepted@, bits::input_bits(permission@.values(start@, len as nat)),
            Seq::empty(), Seq::empty(), true),
        output_permission@.matches_range(output_ptr, 0, capacity as nat),
        output_permission@.len() == capacity, 0 < capacity <= u32::MAX,
        matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
    ensures
        result.input@ == permission@, result.observed@ == accepted@,
        result.output@.matches_range(output_ptr, 0, capacity as nat), result.output@.len() == capacity,
        result.last_written <= result.high_water <= capacity,
        result.last_written <= accepted@.len(),
        result.output@.initialized(0, result.last_written as nat),
        result.output@.values(0, result.last_written as nat)
            == accepted@.skip(accepted@.len() as int - result.last_written as int),
        result.output@.view().contents.skip(result.high_water as int)
            == output_permission@.view().contents.skip(result.high_water as int),
        result.code == crate::ReturnCode::StreamEnd, result.state.mode == Mode::Done,
        result.state.length == 0, result.state.flags.0 & 1 != 0, result.state.wrap == 0,
        result.state.flush == flush, result.state.head.is_none(),
        result.state.writer.retired(), result.state.writer.capacity_spec() == capacity,
        result.state.writer.pointer_spec() == output_ptr,
        result.state.writer.filled_spec() == result.last_written,
        result.state.bit_reader.input_retired(), result.state.bit_reader.clean_cache(),
        result.state.bit_reader.count() == 0, result.state.bit_reader.remaining() == 0,
        result.state.window.valid(), result.state.window.ring_valid(), result.state.window.storage_initialized(),
        result.state.window.capacity_spec() == state.window.capacity_spec(),
        result.state.window.size_spec() == state.window.size_spec(),
        result.state.window.pointer_spec() == state.window.pointer_spec(),
        result.state.window.have_spec() as nat ==
            if state.window.have_spec() as nat + accepted@.len() >= state.window.size_spec() as nat {
                state.window.size_spec() as nat
            } else { state.window.have_spec() as nat + accepted@.len() },
        result.state.window.history() == (state.window.history() + accepted@)
            .skip(state.window.have_spec() as int + accepted@.len() as int
                - result.state.window.have_spec() as int),
        result.state.window.contents().skip(result.state.window.size_spec() as int)
            == state.window.contents().skip(state.window.size_spec() as int),
        result.state.window.owns_storage(),
        result.state.allocation_start == state.allocation_start,
        result.state.total_allocation_size == state.total_allocation_size,
        result.state.checksum == state.checksum, result.state.error_message == state.error_message,
        result.state.total as nat == (state.total as nat + accepted@.len()) % (usize::MAX as nat + 1),
        result.total_in as nat == (total_in as nat + len as nat) % (core::ffi::c_ulong::MAX as nat + 1),
        result.total_out as nat == result.state.total as nat % (core::ffi::c_ulong::MAX as nat + 1),
{
    hide(wire_bytes);
    hide(history::payloads);
    hide(super::frame_cursor);
    let ghost initial = state;
    let ghost initial_total = total_in;
    let ghost initial_input = permission@;
    let ghost original_output = output_permission@.view().contents;
    let tracked mut input_owner = permission.get();
    let tracked mut output_owner = output_permission.get();
    let ghost wire = input_owner.values(start@, len as nat);
    let ghost todo = frames@;
    let ghost local = 0nat;
    let ghost produced = 0nat;
    let ghost observed = Seq::<u8>::empty();
    proof { state.window.history_frame(); }
    let (mut active, _initial_writer) = super::detach_state_io(state);
    let mut consumed = 0usize;
    let mut total_out = 0;
    let mut code = crate::ReturnCode::Ok;
    let mut last_written = 0usize;
    let mut high_water = 0usize;
    proof {
        stream_encoding(frames@);
        bits_injective(wire, wire_bytes(frames@));
        split_first(frames@);
        assert(super::frame_cursor(&active, frames@[0], 0)) by { reveal(super::frame_cursor); }
        assert(len >= 5);
        assert(accepted@ =~= history::payloads(frames@));
        assert(wire.skip(0) =~= wire);
        assert(accepted@.skip(0) =~= accepted@);
        assert(accepted@.take(0) =~= observed);
        assert((initial.window.history() + observed).skip(0) =~= initial.window.history());
        vstd::arithmetic::div_mod::lemma_small_mod(total_in as nat, core::ffi::c_ulong::MAX as nat + 1);
        vstd::arithmetic::div_mod::lemma_small_mod(active.total as nat, usize::MAX as nat + 1);
    }
    vstd::layout::layout_for_type_is_valid::<u8>();
    while consumed < len
        invariant
            len >= 5, wire.len() == len, consumed <= len, len <= u32::MAX,
            input_owner == initial_input,
            input_owner.matches_range(ptr as *mut u8, start@, len as nat),
            input_owner.initialized(start@, len as nat), wire == input_owner.values(start@, len as nat),
            output_owner.matches_range(output_ptr, 0, capacity as nat), output_owner.len() == capacity,
            original_output.len() == capacity,
            0 < capacity <= u32::MAX, last_written <= high_water <= capacity,
            output_owner.view().contents.skip(high_water as int) == original_output.skip(high_water as int),
            consumed > 0 ==> output_owner.initialized(0, last_written as nat),
            last_written <= produced,
            consumed > 0 ==> output_owner.values(0, last_written as nat)
                == observed.skip(observed.len() as int - last_written as int),
            matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
            produced <= accepted@.len(), observed == accepted@.take(produced as int),
            history::frames_valid(todo), local <= wire_bytes(todo).len(),
            todo.len() > 0 ==> history::finished(todo) && local < frame_bytes(todo[0]).len()
                && super::frame_cursor(&active, todo[0], local),
            todo.len() == 0 ==> local == 0 && active.mode == Mode::Done
                && active.flags.0 & 1 != 0 && active.length == 0 && active.bit_reader.count() == 0,
            (code == crate::ReturnCode::StreamEnd) == (todo.len() == 0),
            wire.skip(consumed as int) == wire_bytes(todo).skip(local as int),
            accepted@.skip(produced as int)
                == history::payloads(todo).skip(if local < 5 { 0 } else { local as int - 5 }),
            active.wrap == 0,
            consumed > 0 ==> active.writer.retired()
                && active.writer.capacity_spec() == capacity
                && active.writer.pointer_spec() == output_ptr
                && active.writer.filled_spec() == last_written,
            active.head.is_none(), active.bit_reader.count() <= 64, active.bit_reader.clean_cache(),
            consumed > 0 ==> active.bit_reader.input_retired()
                && active.bit_reader.remaining() == len - consumed,
            active.window.valid(), active.window.ring_valid(), active.window.storage_initialized(),
            active.window.owns_storage(),
            active.allocation_start == initial.allocation_start,
            active.total_allocation_size == initial.total_allocation_size,
            initial.window.have_spec() <= initial.window.size_spec(),
            initial.window.history().len() == initial.window.have_spec(),
            active.window.capacity_spec() == initial.window.capacity_spec(),
            active.window.size_spec() == initial.window.size_spec(),
            active.window.pointer_spec() == initial.window.pointer_spec(),
            active.window.have_spec() as nat ==
                if initial.window.have_spec() as nat + produced >= initial.window.size_spec() as nat {
                    initial.window.size_spec() as nat
                } else { initial.window.have_spec() as nat + produced },
            active.window.history() == (initial.window.history() + observed)
                .skip(initial.window.have_spec() as int + produced as int - active.window.have_spec() as int),
            active.window.contents().skip(active.window.size_spec() as int)
                == initial.window.contents().skip(initial.window.size_spec() as int),
            active.checksum == initial.checksum, active.error_message == initial.error_message,
            consumed > 0 ==> active.flush == flush,
            active.total as nat == (initial.total as nat + produced) % (usize::MAX as nat + 1),
            total_in as nat == (initial_total as nat + consumed as nat) % (core::ffi::c_ulong::MAX as nat + 1),
            consumed > 0 ==> total_out as nat == active.total as nat % (core::ffi::c_ulong::MAX as nat + 1),
        decreases len - consumed,
    {
        let ghost before = active;
        let ghost before_output = output_owner.view().contents;
        let ghost position = (start@ + consumed) as nat;
        let amount = len - consumed;
        proof {
            if todo.len() == 0 {
                assert(wire_bytes(todo) =~= Seq::<u8>::empty()) by { reveal(wire_bytes); }
                assert(wire.skip(consumed as int).len() == len - consumed);
            }
            assert(todo.len() > 0);
            split_first(todo);
            vstd::arithmetic::div_mod::lemma_small_mod(ptr.addr() as nat + consumed as nat, usize::MAX as nat + 1);
        }
        let next = ptr.wrapping_add(consumed);
        proof {
            assert(input_owner.matches_range(next as *mut u8, position, amount as nat));
            assert(input_owner.initialized(position, amount as nat));
            assert(input_owner.values(position, amount as nat) =~= wire.skip(consumed as int));
            assert(wire_bytes(todo).skip(local as int).take(amount as int) =~= wire.skip(consumed as int));
        }
        let iteration = super::recycle_history_call(
            active, next, amount, Ghost(position), Tracked(input_owner), output_ptr, capacity,
            Tracked(output_owner), Ghost(todo), Ghost(local), flush, total_in);
        let read = iteration.read;
        let copied = iteration.written;
        let cursor = iteration.cursor;
        let next_high = if copied > high_water { copied } else { high_water };
        proof {
            let prior = if local < 5 { 0nat } else { (local - 5) as nat };
            super::history_cursor_suffix(todo, (local + amount) as nat, prior + capacity as nat);
            assert(read > 0);
            let chunk = iteration.output@.values(0, copied as nat);
            assert(chunk =~= accepted@.skip(produced as int).take(copied as int));
            assert(observed + chunk =~= accepted@.take(produced as int + copied));
            assert(chunk.len() == copied);
            assert((observed + chunk).skip(observed.len() as int) =~= chunk);
            append_retained_history(initial.window.history(), observed, chunk,
                before.window.history(), iteration.state.window.history(),
                initial.window.size_spec() as nat, before.window.have_spec() as nat,
                iteration.state.window.have_spec() as nat);
            assert(iteration.output@.view().contents.skip(copied as int)
                == before_output.skip(copied as int));
            assert(iteration.output@.view().contents.skip(next_high as int)
                =~= iteration.output@.view().contents.skip(copied as int)
                    .skip(next_high as int - copied as int));
            assert(before_output.skip(next_high as int)
                =~= before_output.skip(copied as int).skip(next_high as int - copied as int));
            assert(iteration.output@.view().contents.skip(next_high as int)
                =~= before_output.skip(next_high as int));
            assert(before_output.skip(next_high as int)
                =~= before_output.skip(high_water as int).skip(next_high as int - high_water as int));
            assert(original_output.skip(next_high as int)
                =~= original_output.skip(high_water as int).skip(next_high as int - high_water as int));
            assert(before_output.skip(next_high as int) =~= original_output.skip(next_high as int));
            assert(wire.skip(consumed as int + read) =~= wire.skip(consumed as int).skip(read as int));
            assert(wire_bytes(todo).skip(local as int).skip(read as int)
                =~= wire_bytes(todo).skip(cursor@.read as int));
            assert(accepted@.skip(produced as int + copied) =~= accepted@.skip(produced as int).skip(copied as int));
            assert(history::payloads(todo).skip(prior as int).skip(copied as int)
                =~= history::payloads(todo).skip(cursor@.written as int));
            crate::output_count_proofs::append((initial.total as nat + produced) as nat,
                before.total, copied, iteration.state.total);
            vstd::arithmetic::div_mod::lemma_add_mod_noop_right(
                read as int, initial_total as int + consumed as int, core::ffi::c_ulong::MAX as int + 1);
            observed = observed + chunk;
            produced = (produced + copied) as nat;
            todo = todo.skip(cursor@.frame as int);
            local = cursor@.local;
            if todo.len() == 0 {
                assert(wire_bytes(todo) =~= Seq::<u8>::empty()) by { reveal(wire_bytes); }
                assert(local == 0);
            }
            assert(todo.len() > 0 ==> local < frame_bytes(todo[0]).len()
                && super::frame_cursor(&iteration.state, todo[0], local));
        }
        code = iteration.code;
        total_in = iteration.total_in;
        total_out = iteration.total_out;
        last_written = copied;
        high_water = next_high;
        active = iteration.state;
        proof {
            input_owner = iteration.input.get();
            output_owner = iteration.output.get();
        }
        consumed += read;
    }
    proof {
        assert(consumed == len);
        if todo.len() > 0 {
            split_first(todo);
            assert(wire_bytes(todo).len() > local);
            assert(false);
        }
        assert(todo =~= Seq::<StoredFrame>::empty());
        assert(history::payloads(todo) =~= Seq::<u8>::empty()) by { reveal(history::payloads); }
        assert(produced == accepted@.len());
        assert(observed =~= accepted@);
    }
    RecycledStream {
        state: active, input: Tracked(input_owner), output: Tracked(output_owner),
        observed: Ghost(observed), code, total_in, total_out, last_written, high_water,
    }
}

fn constructed_recycled_complete_calls<'a>(
    ptr: *const u8, len: usize, start: Ghost<nat>, permission: Tracked<PointsToSlice<u8>>,
    output_ptr: *mut u8, capacity: usize, output_permission: Tracked<PointsToSlice<u8>>,
    frames: Ghost<Seq<StoredFrame>>, accepted: Ghost<Seq<u8>>, flush: crate::InflateFlush,
    total_in: core::ffi::c_ulong, crc_fold: super::Crc32Fold,
) -> (result: RecycledStream<'a>)
    requires
        permission@.matches_range(ptr as *mut u8, start@, len as nat),
        permission@.initialized(start@, len as nat), len <= u32::MAX,
        history::history_valid(frames@, accepted@, bits::input_bits(permission@.values(start@, len as nat)),
            Seq::empty(), Seq::empty(), true),
        output_permission@.matches_range(output_ptr, 0, capacity as nat),
        output_permission@.len() == capacity, 0 < capacity <= u32::MAX,
        matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
    ensures
        result.input@ == permission@, result.observed@ == accepted@,
        result.output@.matches_range(output_ptr, 0, capacity as nat), result.output@.len() == capacity,
        result.last_written <= result.high_water <= capacity,
        result.last_written <= accepted@.len(),
        result.output@.initialized(0, result.last_written as nat),
        result.output@.values(0, result.last_written as nat)
            == accepted@.skip(accepted@.len() as int - result.last_written as int),
        result.output@.view().contents.skip(result.high_water as int)
            == output_permission@.view().contents.skip(result.high_water as int),
        result.code == crate::ReturnCode::StreamEnd, result.state.mode == Mode::Done,
        result.state.length == 0, result.state.flags.0 & 1 != 0, result.state.wrap == 0,
        result.state.flush == flush, result.state.head.is_none(),
        result.state.writer.retired(), result.state.writer.capacity_spec() == capacity,
        result.state.writer.pointer_spec() == output_ptr,
        result.state.writer.filled_spec() == result.last_written,
        result.state.bit_reader.input_retired(), result.state.bit_reader.clean_cache(),
        result.state.bit_reader.count() == 0, result.state.bit_reader.remaining() == 0,
        result.state.window.valid(), result.state.window.ring_valid(), result.state.window.storage_initialized(),
        result.state.window.capacity_spec() == 0, result.state.window.size_spec() == 0,
        result.state.window.owns_storage(),
        result.state.checksum == 0, result.state.error_message.is_none(),
        result.state.total as nat == accepted@.len() % (usize::MAX as nat + 1),
        result.total_in as nat == (total_in as nat + len as nat) % (core::ffi::c_ulong::MAX as nat + 1),
        result.total_out as nat == result.state.total as nat % (core::ffi::c_ulong::MAX as nat + 1),
{
    let mut state = State::new_with_crc(&[], Writer::new(&mut []), crc_fold);
    super::supplied_io::prepare_mode(&mut state.mode, state.wrap);
    assert(4u8 & 1u8 == 0u8) by (bit_vector);
    recycled_complete_calls(state, ptr, len, start, permission, output_ptr, capacity,
        output_permission, frames, accepted, flush, total_in)
}

fn initialized_window_recycled_complete_calls<'a>(
    ptr: *const u8, len: usize, start: Ghost<nat>, permission: Tracked<PointsToSlice<u8>>,
    output_ptr: *mut u8, capacity: usize, output_permission: Tracked<PointsToSlice<u8>>,
    window_ptr: *mut u8, window_permission: Tracked<PointsToSlice<u8>>,
    frames: Ghost<Seq<StoredFrame>>, accepted: Ghost<Seq<u8>>, flush: crate::InflateFlush,
    total_in: core::ffi::c_ulong, crc_fold: super::Crc32Fold,
) -> (result: RecycledStream<'a>)
    requires
        permission@.matches_range(ptr as *mut u8, start@, len as nat),
        permission@.initialized(start@, len as nat), len <= u32::MAX,
        history::history_valid(frames@, accepted@, bits::input_bits(permission@.values(start@, len as nat)),
            Seq::empty(), Seq::empty(), true),
        output_permission@.matches_range(output_ptr, 0, capacity as nat),
        output_permission@.len() == capacity, 0 < capacity <= u32::MAX,
        window_permission@.matches_range(window_ptr, 0, crate::allocation_layout::WINDOW_SIZE as nat),
        window_permission@.len() == crate::allocation_layout::WINDOW_SIZE,
        matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
    ensures
        result.input@ == permission@, result.observed@ == accepted@,
        result.output@.matches_range(output_ptr, 0, capacity as nat), result.output@.len() == capacity,
        result.last_written <= result.high_water <= capacity,
        result.last_written <= accepted@.len(),
        result.output@.initialized(0, result.last_written as nat),
        result.output@.values(0, result.last_written as nat)
            == accepted@.skip(accepted@.len() as int - result.last_written as int),
        result.output@.view().contents.skip(result.high_water as int)
            == output_permission@.view().contents.skip(result.high_water as int),
        result.code == crate::ReturnCode::StreamEnd, result.state.mode == Mode::Done,
        result.state.length == 0, result.state.flags.0 & 1 != 0, result.state.wrap == 0,
        result.state.flush == flush, result.state.head.is_none(),
        result.state.writer.retired(), result.state.writer.capacity_spec() == capacity,
        result.state.writer.pointer_spec() == output_ptr,
        result.state.writer.filled_spec() == result.last_written,
        result.state.bit_reader.input_retired(), result.state.bit_reader.clean_cache(),
        result.state.bit_reader.count() == 0, result.state.bit_reader.remaining() == 0,
        result.state.window.valid(), result.state.window.ring_valid(), result.state.window.storage_initialized(),
        result.state.window.capacity_spec() == crate::allocation_layout::WINDOW_SIZE,
        result.state.window.size_spec() == 32768, result.state.window.pointer_spec() == window_ptr,
        result.state.window.owns_storage(),
        result.state.window.have_spec() as nat == if accepted@.len() >= 32768 { 32768nat } else { accepted@.len() },
        result.state.window.history() == accepted@.skip(accepted@.len() as int - result.state.window.have_spec() as int),
        result.state.checksum == 0, result.state.error_message.is_none(),
        result.state.total as nat == accepted@.len() % (usize::MAX as nat + 1),
        result.total_in as nat == (total_in as nat + len as nat) % (core::ffi::c_ulong::MAX as nat + 1),
        result.total_out as nat == result.state.total as nat % (core::ffi::c_ulong::MAX as nat + 1),
{
    let mut state = State::new_with_crc(&[], Writer::new(&mut []), crc_fold);
    let mut window = unsafe {
        super::Window::from_raw_parts(window_ptr, crate::allocation_layout::WINDOW_SIZE,
            Tracked(crate::weak_slice::StoragePermission::Owned(window_permission.get())))
    };
    window.initialize_storage();
    state.window = window;
    super::supplied_io::prepare_mode(&mut state.mode, state.wrap);
    assert(4u8 & 1u8 == 0u8) by (bit_vector);
    let result = recycled_complete_calls(state, ptr, len, start, permission, output_ptr, capacity,
        output_permission, frames, accepted, flush, total_in);
    proof {
        assert(Seq::<u8>::empty() + accepted@ =~= accepted@);
    }
    result
}

struct ReclaimedArenaStream {
    input: Tracked<PointsToSlice<u8>>,
    output: Tracked<PointsToSlice<u8>>,
    arena: Tracked<vstd::raw_ptr::PointsToRaw>,
    observed: Ghost<Seq<u8>>,
    code: crate::ReturnCode,
    total_in: core::ffi::c_ulong,
    total_out: core::ffi::c_ulong,
    last_written: usize,
    high_water: usize,
}

#[verifier::spinoff_prover]
fn partitioned_recycled_complete_calls(
    allocation: *mut u8, layout: &crate::allocation_layout::InflateAllocOffsets,
    arena: Tracked<vstd::raw_ptr::PointsToRaw>,
    ptr: *const u8, len: usize, start: Ghost<nat>, permission: Tracked<PointsToSlice<u8>>,
    output_ptr: *mut u8, capacity: usize, output_permission: Tracked<PointsToSlice<u8>>,
    frames: Ghost<Seq<StoredFrame>>, accepted: Ghost<Seq<u8>>, flush: crate::InflateFlush,
    total_in: core::ffi::c_ulong, crc_fold: super::Crc32Fold,
) -> (result: ReclaimedArenaStream)
    requires
        allocation.addr() != 0, allocation.addr() + layout.total_size <= usize::MAX,
        arena@.is_range(allocation.addr() as int, layout.total_size as int),
        arena@.provenance() == allocation@.provenance,
        layout.state_pos == 0,
        vstd::layout::size_of::<State<'static>>() <= layout.window_pos,
        layout.window_pos % 64 == 0,
        63 + layout.window_pos + 32832 <= layout.total_size <= isize::MAX,
        64nat % vstd::layout::align_of::<State<'static>>() == 0,
        permission@.matches_range(ptr as *mut u8, start@, len as nat),
        permission@.initialized(start@, len as nat), len <= u32::MAX,
        history::history_valid(frames@, accepted@, bits::input_bits(permission@.values(start@, len as nat)),
            Seq::empty(), Seq::empty(), true),
        output_permission@.matches_range(output_ptr, 0, capacity as nat),
        output_permission@.len() == capacity, 0 < capacity <= u32::MAX,
        matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
    ensures
        result.input@ == permission@, result.observed@ == accepted@,
        result.output@.matches_range(output_ptr, 0, capacity as nat), result.output@.len() == capacity,
        result.last_written <= result.high_water <= capacity,
        result.last_written <= accepted@.len(),
        result.output@.initialized(0, result.last_written as nat),
        result.output@.values(0, result.last_written as nat)
            == accepted@.skip(accepted@.len() as int - result.last_written as int),
        result.output@.view().contents.skip(result.high_water as int)
            == output_permission@.view().contents.skip(result.high_water as int),
        result.arena@.is_range(allocation.addr() as int, layout.total_size as int),
        result.arena@.provenance() == allocation@.provenance,
        result.code == crate::ReturnCode::StreamEnd,
        result.total_in as nat == (total_in as nat + len as nat) % (core::ffi::c_ulong::MAX as nat + 1),
        result.total_out as nat ==
            (accepted@.len() % (usize::MAX as nat + 1)) % (core::ffi::c_ulong::MAX as nat + 1),
{
    let parts = unsafe {
        crate::allocation_partition::partition::<State<'static>>(allocation, layout, arena)
    };
    let tracked mut owners = parts.permission.get();
    let mut state: State<'static> = State::new_with_crc(&[], Writer::new(&mut []), crc_fold);
    let mut window = unsafe {
        super::Window::from_raw_parts(parts.window, crate::allocation_layout::WINDOW_SIZE,
            Tracked(crate::weak_slice::StoragePermission::Owned(owners.window)))
    };
    window.initialize_storage();
    state.window = window;
    state.chunksize = 32;
    vstd::raw_ptr::ptr_mut_write(parts.state, Tracked(&mut owners.state), state);
    let mut state = vstd::raw_ptr::ptr_mut_read(parts.state, Tracked(&mut owners.state));
    state.allocation_start = allocation;
    state.total_allocation_size = layout.total_size;
    super::supplied_io::prepare_mode(&mut state.mode, state.wrap);
    assert(4u8 & 1u8 == 0u8) by (bit_vector);
    let result = recycled_complete_calls(state, ptr, len, start, permission, output_ptr, capacity,
        output_permission, frames, accepted, flush, total_in);
    vstd::raw_ptr::ptr_mut_write(parts.state, Tracked(&mut owners.state), result.state);
    let mut finished = vstd::raw_ptr::ptr_mut_read(parts.state, Tracked(&mut owners.state));
    let original_base = finished.allocation_start;
    let original_size = finished.total_allocation_size;
    let mut returned_window = Tracked(None);
    let _ = finished.window.take().into_raw_parts(&mut returned_window);
    let tracked window_owner = match returned_window.get() {
        Some(permission) => permission,
        None => proof_from_false(),
    };
    proof {
        owners.window = window_owner;
        owners.window.leak_contents();
    }
    let tracked raw = owners.reclaim(original_base, original_size);
    ReclaimedArenaStream {
        input: result.input, output: result.output, arena: Tracked(raw),
        observed: result.observed, code: result.code, total_in: result.total_in,
        total_out: result.total_out, last_written: result.last_written, high_water: result.high_water,
    }
}

struct CrossPhaseFrameSupply<'a> {
    length: usize,
    offers: Vec<u8>,
    outputs: Vec<Writer<'a>>,
}

// RFC mapping: DEFLATE (RFC 1951), section 3.2.4 (copying stored-block payloads).
// Internal sufficient-supply condition for calls that cross stored-header and payload phases.
spec fn cross_phase_supply_valid(supply: CrossPhaseFrameSupply<'_>, frame: StoredFrame) -> bool {
    &&& supply.length == frame_bytes(frame).len()
    &&& supply.length <= u32::MAX
    &&& supply.outputs.len() == supply.offers.len()
    &&& offered_capacity(supply.outputs@, supply.offers@) >= supply.length
    &&& empty_bounded_outputs(supply.outputs@)
}

#[verifier::spinoff_prover]
#[verifier::rlimit(40)]
fn supplied_cross_phase_history_calls<'a>(
    state: &mut State<'a>, ptr: *const u8, len: usize, start: Ghost<nat>,
    permission: Tracked<&'a PointsToSlice<u8>>, frames: Ghost<Seq<StoredFrame>>,
    accepted: Ghost<Seq<u8>>, mut supplies: Vec<CrossPhaseFrameSupply<'a>>,
    flush: crate::InflateFlush, mut total_in: core::ffi::c_ulong,
) -> (result: (Vec<Writer<'a>>, Vec<Vec<Writer<'a>>>, core::ffi::c_ulong, core::ffi::c_ulong))
    requires
        matches!(old(state).mode, Mode::Type | Mode::TypeDo),
        old(state).wrap == 0, old(state).flags.0 & 1 == 0,
        old(state).writer.valid(), old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0,
        old(state).window.valid(), old(state).window.ring_valid(), old(state).window.storage_initialized(),
        old(state).window.size_spec() == 0,
        old(state).window.capacity_spec() == 0 || old(state).window.capacity_spec() >= 64,
        matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
        permission@.matches_range(ptr as *mut u8, start@, len as nat),
        permission@.initialized(start@, len as nat),
        history::history_valid(frames@, accepted@, bits::input_bits(permission@.values(start@, len as nat)),
            Seq::empty(), Seq::empty(), true),
        supplies.len() == frames@.len(),
        forall|i: int| 0 <= i < supplies.len() ==>
            cross_phase_supply_valid(#[trigger] supplies@[i], frames@[frames@.len() as int - 1 - i]),
    ensures
        final(state).mode == Mode::Done, final(state).length == 0, final(state).writer.valid(),
        final(state).wrap == 0, final(state).flags.0 & 1 != 0,
        final(state).checksum == old(state).checksum, final(state).error_message == old(state).error_message,
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.count() == 0, final(state).bit_reader.remaining() == 0,
        final(state).total as nat
            == (old(state).total as nat + accepted@.len()) % (usize::MAX as nat + 1),
        result.2 as nat == (total_in as nat + len as nat) % (core::ffi::c_ulong::MAX as nat + 1),
        result.3 as nat == final(state).total as nat % (core::ffi::c_ulong::MAX as nat + 1),
        result.0.len() > 0, result.0@[0] == old(state).writer,
        forall|i: int| 0 <= i < result.0.len() ==> (#[trigger] result.0@[i]).valid(),
        result.1.len() == supplies.len(),
        forall|i: int| 0 <= i < result.1.len() ==>
            (#[trigger] result.1@[i])@ == supplies@[supplies.len() as int - 1 - i].outputs@
                .take(result.1@[i].len() as int),
        output_bytes(result.0@) + final(state).writer.bytes() == old(state).writer.bytes() + accepted@,
{
    let ghost initial = *state;
    let ghost supplied = supplies@;
    let ghost initial_total_in = total_in;
    let tracked lender = permission.get();
    let ghost wire = lender.values(start@, len as nat);
    let ghost todo = frames@;
    let ghost decoded = Seq::<u8>::empty();
    let mut consumed = 0usize;
    let mut produced = 0usize;
    let mut index = 0usize;
    let mut total_out = 0;
    let mut retired: Vec<Writer<'a>> = Vec::new();
    let mut unused: Vec<Vec<Writer<'a>>> = Vec::new();
    proof {
        stream_encoding(frames@);
        assert(bits::input_bits(wire) =~= history::wire_bits(frames@));
        bits_injective(wire, wire_bytes(frames@));
        assert(accepted@ =~= history::payloads(frames@));
        assert(wire.skip(0) =~= wire);
        assert(supplied.take(supplied.len() as int) =~= supplied);
        assert(initial.writer.bytes() + decoded =~= initial.writer.bytes());
        vstd::arithmetic::div_mod::lemma_small_mod(total_in as nat, core::ffi::c_ulong::MAX as nat + 1);
        vstd::arithmetic::div_mod::lemma_small_mod(state.total as nat, usize::MAX as nat + 1);
    }
    vstd::layout::layout_for_type_is_valid::<u8>();
    while supplies.len() > 0
        invariant
            initial == *old(state), supplied.len() == frames@.len(), frames@.len() > 0,
            history::frames_valid(frames@), history::finished(frames@),
            matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
            lender.matches_range(ptr as *mut u8, start@, len as nat),
            lender.initialized(start@, len as nat), wire == lender.values(start@, len as nat),
            index + supplies.len() == supplied.len(), unused.len() == index,
            supplies@ == supplied.take(supplies.len() as int),
            todo == frames@.skip(index as int), todo.len() == supplies.len(),
            history::frames_valid(todo), todo.len() > 0 ==> history::finished(todo),
            produced == decoded.len(), produced <= consumed <= len,
            wire.skip(consumed as int) == wire_bytes(todo),
            accepted@ == decoded + history::payloads(todo),
            state.wrap == 0, state.writer.valid(),
            state.checksum == initial.checksum, state.error_message == initial.error_message,
            state.bit_reader.cache_valid(), state.bit_reader.clean_cache(), state.bit_reader.count() == 0,
            index > 0 ==> state.bit_reader.remaining() == 0 && state.length == 0,
            supplies.len() > 0 ==> matches!(state.mode, Mode::Type | Mode::TypeDo) && state.flags.0 & 1 == 0,
            supplies.len() == 0 ==> state.mode == Mode::Done && state.flags.0 & 1 != 0,
            state.window.valid(), state.window.ring_valid(), state.window.storage_initialized(),
            state.window.size_spec() == 0,
            state.window.capacity_spec() == initial.window.capacity_spec(),
            state.window.capacity_spec() == 0 || state.window.capacity_spec() >= 64,
            state.total as nat == (initial.total as nat + produced as nat) % (usize::MAX as nat + 1),
            total_in as nat == (initial_total_in as nat + consumed as nat) % (core::ffi::c_ulong::MAX as nat + 1),
            index > 0 ==> total_out as nat == state.total as nat % (core::ffi::c_ulong::MAX as nat + 1),
            output_bytes(retired@) + state.writer.bytes() == initial.writer.bytes() + decoded,
            index == 0 ==> retired.len() == 0 && state.writer == initial.writer,
            index > 0 ==> retired.len() > 0 && retired@[0] == initial.writer,
            forall|i: int| 0 <= i < supplied.len() ==>
                cross_phase_supply_valid(#[trigger] supplied[i], frames@[frames@.len() as int - 1 - i]),
            forall|i: int| 0 <= i < retired.len() ==> (#[trigger] retired@[i]).valid(),
            forall|i: int| 0 <= i < unused.len() ==>
                (#[trigger] unused@[i])@ == supplied[supplied.len() as int - 1 - i].outputs@
                    .take(unused@[i].len() as int),
        decreases supplies.len(),
    {
        let ghost before = *state;
        let ghost before_retired = retired@;
        let ghost before_unused = unused@;
        let ghost frame = todo[0];
        let supply = supplies.pop().unwrap();
        let length = supply.length;
        proof {
            assert(supply == supplied[supplies.len() as int]);
            assert(cross_phase_supply_valid(supply, frame));
            frame_wire_interval(lender, start@, len as nat, consumed as nat, todo);
            split_first(todo);
            assert(wire.skip(consumed as int) == frame_bytes(frame) + wire_bytes(todo.skip(1)));
            assert(wire.subrange(consumed as int, consumed as int + length)
                =~= frame_bytes(frame));
            assert(lender.values((start@ + consumed) as nat, length as nat)
                =~= wire.subrange(consumed as int, consumed as int + length));
            assert(lender.values((start@ + consumed) as nat, length as nat) =~= frame_bytes(frame));
            vstd::arithmetic::div_mod::lemma_small_mod(ptr.addr() as nat + consumed as nat, usize::MAX as nat + 1);
        }
        let next = ptr.wrapping_add(consumed);
        let (mut part, rest, next_total, next_out) = supplied_cross_phase_frame_schedule(
            state, next, length, Ghost((start@ + consumed) as nat), Tracked(lender), Ghost(frame),
            &supply.offers, supply.outputs, flush, total_in);
        proof {
            crate::output_count_proofs::append(
                (initial.total as nat + produced as nat) as nat, before.total, (length - 5) as usize, state.total);
            vstd::arithmetic::div_mod::lemma_add_mod_noop_right(
                length as int, initial_total_in as int + consumed as int, core::ffi::c_ulong::MAX as int + 1);
            assert(part@.take(1) + part@.skip(1) =~= part@);
            output_bytes_concat(part@.take(1), part@.skip(1));
            assert(part@.take(1).drop_last() =~= Seq::<Writer<'a>>::empty());
            assert(part@.take(1).last() == before.writer);
            reveal_with_fuel(output_bytes, 2);
            assert(output_bytes(part@.take(1)) =~= before.writer.bytes());
            assert(output_bytes(part@) + state.writer.bytes() =~= before.writer.bytes() + frame.payload);
            output_bytes_concat(retired@, part@);
        }
        let ghost portion = part@;
        retired.append(&mut part);
        unused.push(rest);
        proof {
            assert forall|i: int| 0 <= i < retired.len() implies (#[trigger] retired@[i]).valid() by {
                if i < before_retired.len() { assert(retired@[i] == before_retired[i]); }
                else { assert(retired@[i] == portion[i - before_retired.len()]); }
            }
            assert(retired@ =~= before_retired + portion);
            assert(output_bytes(retired@) == output_bytes(before_retired) + output_bytes(portion));
            vstd::seq_lib::lemma_concat_associative(
                output_bytes(before_retired), output_bytes(portion), state.writer.bytes());
            vstd::seq_lib::lemma_concat_associative(
                output_bytes(before_retired), before.writer.bytes(), frame.payload);
            vstd::seq_lib::lemma_concat_associative(initial.writer.bytes(), decoded, frame.payload);
            assert(output_bytes(retired@) + state.writer.bytes()
                =~= initial.writer.bytes() + (decoded + frame.payload));
            assert forall|i: int| 0 <= i < unused.len() implies
                (#[trigger] unused@[i])@ == supplied[supplied.len() as int - 1 - i].outputs@
                    .take(unused@[i].len() as int) by {
                if i < before_unused.len() { assert(unused@[i] == before_unused[i]); }
                else { assert(i == index); }
            }
            assert(supplies@ =~= supplied.take(supplies.len() as int));
            assert(todo.skip(1) =~= frames@.skip(index as int + 1));
            assert((decoded + frame.payload) + history::payloads(todo.skip(1)) =~= accepted@);
            assert(frame.last == (todo.len() == 1));
            assert forall|i: int| 0 <= i < todo.skip(1).len() implies
                crate::stored_block_specs::body((#[trigger] todo.skip(1)[i]).body, todo.skip(1)[i].payload)
                    && (i + 1 < todo.skip(1).len() ==> !todo.skip(1)[i].last) by {
                assert(todo.skip(1)[i] == todo[i + 1]);
            }
            if todo.len() > 1 {
                assert(todo.skip(1).last() == todo.last());
            }
            if before_retired.len() == 0 {
                assert(retired@[0] == before.writer);
            } else {
                assert(retired@[0] == before_retired[0]);
            }
        }
        consumed += length;
        produced += length - 5;
        index += 1;
        total_in = next_total;
        total_out = next_out;
        proof {
            decoded = decoded + frame.payload;
            todo = todo.skip(1);
        }
    }
    proof {
        assert(todo =~= Seq::<StoredFrame>::empty());
        assert(wire.skip(consumed as int).len() == len - consumed);
        assert(decoded =~= accepted@);
    }
    (retired, unused, total_in, total_out)
}

#[verifier::spinoff_prover]
fn resume_output_schedule<'a>(
    state: &mut State<'a>, mut outputs: Vec<Writer<'a>>,
) -> (result: (Vec<Writer<'a>>, Vec<Writer<'a>>))
    requires
        old(state).mode == Mode::CopyBlock,
        old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0,
        old(state).writer.valid(),
        old(state).writer.filled_spec() == old(state).writer.capacity_spec(),
        forall|i: int| 0 <= i < outputs.len() ==>
            (#[trigger] outputs@[i]).valid() && outputs@[i].filled_spec() == 0,
    ensures
        final(state).same_non_stored_control_context(old(state)),
        final(state).flags.0 == old(state).flags.0,
        final(state).error_message == old(state).error_message,
        final(state).len_table == old(state).len_table, final(state).dist_table == old(state).dist_table,
        final(state).mode == if final(state).length == 0 { Mode::Type } else { Mode::CopyBlock },
        final(state).length <= old(state).length,
        capacity_sum(outputs@) >= vstd::math::min(old(state).length as int, old(state).bit_reader.remaining() as int)
            ==> final(state).length == old(state).length as int
                - vstd::math::min(old(state).length as int, old(state).bit_reader.remaining() as int),
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.count() == 0,
        final(state).bit_reader.original_input() == old(state).bit_reader.original_input(),
        final(state).bit_reader.remaining()
            == old(state).bit_reader.remaining() - (old(state).length - final(state).length),
        final(state).bit_reader.consumed()
            == old(state).bit_reader.consumed() + old(state).length - final(state).length,
        final(state).bit_reader.source()
            == old(state).bit_reader.source().skip(old(state).length as int - final(state).length),
        final(state).writer.valid(),
        old(state).length - final(state).length
            + final(state).writer.capacity_spec() - final(state).writer.filled_spec()
            + capacity_sum(result.1@) == capacity_sum(outputs@),
        result.0.len() + result.1.len() == outputs.len(),
        result.1@ == outputs@.take(result.1.len() as int),
        forall|i: int| 0 <= i < result.0.len() ==> (#[trigger] result.0@[i]).valid(),
        result.0.len() == 0 ==> final(state).writer == old(state).writer && final(state).length == old(state).length,
        result.0.len() > 0 ==> result.0@[0] == old(state).writer
            && same_storage(final(state).writer, outputs@[result.1.len() as int])
            && final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
                == outputs@[result.1.len() as int].contents().skip(final(state).writer.filled_spec() as int),
        forall|i: int| 1 <= i < result.0.len() ==>
            same_storage(#[trigger] result.0@[i], outputs@[outputs.len() as int - i])
                && result.0@[i].filled_spec() == result.0@[i].capacity_spec(),
        old(state).bit_reader.source().take(old(state).length as int - final(state).length)
            == if result.0.len() == 0 { Seq::<u8>::empty() }
                else { output_bytes(result.0@.skip(1)) + final(state).writer.bytes() },
{
    let ghost initial = *state;
    let ghost supplied = outputs@;
    let mut retired: Vec<Writer<'a>> = Vec::new();
    proof {
        state.bit_reader.input_frame();
        assert(initial.bit_reader.source().skip(0) =~= initial.bit_reader.source());
        assert(initial.bit_reader.source().take(0) =~= Seq::<u8>::empty());
        assert(supplied.take(supplied.len() as int) =~= supplied);
    }
    let next = if state.length == 0 { Mode::Type } else { Mode::CopyBlock };
    state.publish_dispatch(next, crate::ReturnCode::Ok);
    while outputs.len() > 0 && state.length > 0 && state.bit_reader.bytes_remaining() > 0
        invariant
            initial == *old(state),
            outputs@ == supplied.take(outputs.len() as int),
            retired.len() + outputs.len() == supplied.len(),
            forall|i: int| 0 <= i < supplied.len() ==>
                (#[trigger] supplied[i]).valid() && supplied[i].filled_spec() == 0,
            forall|i: int| 0 <= i < retired.len() ==> (#[trigger] retired@[i]).valid(),
            forall|i: int| 1 <= i < retired.len() ==>
                same_storage(#[trigger] retired@[i], supplied[supplied.len() as int - i])
                    && retired@[i].filled_spec() == retired@[i].capacity_spec(),
            retired.len() == 0 ==> state.writer == initial.writer && state.length == initial.length,
            retired.len() > 0 ==> retired@[0] == initial.writer
                && same_storage(state.writer, supplied[outputs.len() as int])
                && state.writer.contents().skip(state.writer.filled_spec() as int)
                    == supplied[outputs.len() as int].contents().skip(state.writer.filled_spec() as int),
            state.same_non_stored_control_context(&initial),
            state.flags.0 == initial.flags.0, state.error_message == initial.error_message,
            state.len_table == initial.len_table, state.dist_table == initial.dist_table,
            state.mode == if state.length == 0 { Mode::Type } else { Mode::CopyBlock },
            state.length <= initial.length,
            initial.length - state.length + state.writer.capacity_spec() - state.writer.filled_spec()
                + capacity_sum(outputs@) == capacity_sum(supplied),
            state.bit_reader.cache_valid(), state.bit_reader.clean_cache(), state.bit_reader.count() == 0,
            initial.bit_reader.source().len() == initial.bit_reader.remaining(),
            state.bit_reader.original_input() == initial.bit_reader.original_input(),
            state.bit_reader.remaining() == initial.bit_reader.remaining() - (initial.length - state.length),
            state.bit_reader.consumed() == initial.bit_reader.consumed() + initial.length - state.length,
            state.bit_reader.source() == initial.bit_reader.source().skip(initial.length as int - state.length),
            state.writer.valid(),
            state.length > 0 && state.bit_reader.remaining() > 0 ==>
                state.writer.filled_spec() == state.writer.capacity_spec(),
            initial.bit_reader.source().take(initial.length as int - state.length)
                == if retired.len() == 0 { Seq::<u8>::empty() }
                    else { output_bytes(retired@.skip(1)) + state.writer.bytes() },
        decreases outputs.len(),
    {
        proof { state.bit_reader.input_frame(); }
        let ghost before = *state;
        let ghost previous_outputs = outputs@;
        let ghost previous_retired = retired@;
        let output = outputs.pop().unwrap();
        proof {
            output.storage_len();
            assert(output.bytes() =~= Seq::<u8>::empty());
            assert(output == supplied[outputs.len() as int]);
            assert(outputs@ =~= supplied.take(outputs.len() as int));
        }
        let previous = resume_state_output(state, output);
        retired.push(previous);
        proof {
            state.bit_reader.input_frame();
            let copied = before.length - state.length;
            assert(initial.bit_reader.source().skip(initial.length as int - before.length).skip(copied)
                =~= initial.bit_reader.source().skip(initial.length as int - state.length));
            assert(state.bit_reader.source()
                =~= initial.bit_reader.source().skip(initial.length as int - state.length));
            assert(before.bit_reader.source().take(copied)
                =~= initial.bit_reader.source().subrange(
                    initial.length as int - before.length, initial.length as int - state.length));
            assert(initial.bit_reader.source().take(initial.length as int - before.length)
                + before.bit_reader.source().take(copied)
                =~= initial.bit_reader.source().take(initial.length as int - state.length));
            if previous_retired.len() == 0 {
                assert(retired@.skip(1) =~= Seq::<Writer<'a>>::empty());
                assert(output_bytes(retired@.skip(1)) =~= Seq::<u8>::empty());
            } else {
                assert(retired@.skip(1).drop_last() =~= previous_retired.skip(1));
                assert(retired@.skip(1).last() == before.writer);
            }
            assert(initial.bit_reader.source().take(initial.length as int - state.length)
                =~= output_bytes(retired@.skip(1)) + state.writer.bytes());
            assert forall|i: int| 1 <= i < retired.len() implies
                same_storage(#[trigger] retired@[i], supplied[supplied.len() as int - i])
                    && retired@[i].filled_spec() == retired@[i].capacity_spec() by {
                if i < previous_retired.len() {
                    assert(retired@[i] == previous_retired[i]);
                } else {
                    assert(retired@[i] == before.writer);
                }
            }
            assert(previous_outputs.drop_last() =~= outputs@);
            assert(previous_outputs.last() == output);
        }
    }
    (retired, outputs)
}

proof fn split_output_bytes(outputs: Seq<Writer<'_>>)
    requires outputs.len() > 0,
    ensures output_bytes(outputs) == outputs[0].bytes() + output_bytes(outputs.skip(1)),
    decreases outputs.len(),
{
    if outputs.len() == 1 {
        assert(outputs.skip(1) =~= Seq::<Writer<'_>>::empty());
        assert(outputs.drop_last() =~= Seq::<Writer<'_>>::empty());
        assert(outputs[0] == outputs.last());
    } else {
        split_output_bytes(outputs.drop_last());
        assert(outputs.drop_last().skip(1) =~= outputs.skip(1).drop_last());
        assert(outputs.skip(1).last() == outputs.last());
        assert(outputs[0].bytes() + output_bytes(outputs.skip(1))
            =~= output_bytes(outputs.drop_last()) + outputs.last().bytes());
    }
}

#[verifier::spinoff_prover]
fn drain_supplied_input<'a>(
    state: &mut State<'a>, outputs: Vec<Writer<'a>>,
) -> (result: (Vec<Writer<'a>>, Vec<Writer<'a>>))
    requires
        old(state).mode == Mode::CopyBlock,
        old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0, old(state).writer.valid(),
        forall|i: int| 0 <= i < outputs.len() ==>
            (#[trigger] outputs@[i]).valid() && outputs@[i].filled_spec() == 0,
        old(state).writer.capacity_spec() - old(state).writer.filled_spec() + capacity_sum(outputs@)
            >= vstd::math::min(old(state).length as int, old(state).bit_reader.remaining() as int),
    ensures
        final(state).same_non_stored_control_context(old(state)),
        final(state).flags.0 == old(state).flags.0,
        final(state).error_message == old(state).error_message,
        final(state).len_table == old(state).len_table, final(state).dist_table == old(state).dist_table,
        final(state).mode == if final(state).length == 0 { Mode::Type } else { Mode::CopyBlock },
        final(state).length == old(state).length as int
            - vstd::math::min(old(state).length as int, old(state).bit_reader.remaining() as int),
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.count() == 0,
        final(state).bit_reader.original_input() == old(state).bit_reader.original_input(),
        final(state).bit_reader.remaining()
            == old(state).bit_reader.remaining() - (old(state).length - final(state).length),
        final(state).bit_reader.consumed()
            == old(state).bit_reader.consumed() + old(state).length - final(state).length,
        final(state).bit_reader.source()
            == old(state).bit_reader.source().skip(old(state).length as int - final(state).length),
        final(state).writer.valid(),
        result.0.len() + result.1.len() == outputs.len(),
        result.1@ == outputs@.take(result.1.len() as int),
        forall|i: int| 0 <= i < result.0.len() ==> (#[trigger] result.0@[i]).valid()
            && result.0@[i].filled_spec() == result.0@[i].capacity_spec(),
        result.0.len() == 0 ==> same_storage(final(state).writer, old(state).writer)
            && final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
                == old(state).writer.contents().skip(final(state).writer.filled_spec() as int),
        result.0.len() > 0 ==> same_storage(result.0@[0], old(state).writer)
            && same_storage(final(state).writer, outputs@[result.1.len() as int])
            && final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
                == outputs@[result.1.len() as int].contents().skip(final(state).writer.filled_spec() as int),
        forall|i: int| 1 <= i < result.0.len() ==>
            same_storage(#[trigger] result.0@[i], outputs@[outputs.len() as int - i]),
        old(state).length - final(state).length
            + final(state).writer.capacity_spec() - final(state).writer.filled_spec()
            + capacity_sum(result.1@)
            == old(state).writer.capacity_spec() - old(state).writer.filled_spec() + capacity_sum(outputs@),
        output_bytes(result.0@) + final(state).writer.bytes()
            == old(state).writer.bytes()
                + old(state).bit_reader.source().take(old(state).length as int - final(state).length),
{
    let ghost initial = *state;
    proof {
        state.bit_reader.input_frame();
        state.writer.storage_len();
    }
    let next = match state.advance_stored(Mode::CopyBlock) {
        stored_dispatch::StoredAction::Advance(next) => next,
        stored_dispatch::StoredAction::Yield => Mode::CopyBlock,
        _ => { assert(false); Mode::Bad }
    };
    state.publish_dispatch(next, crate::ReturnCode::Ok);
    if state.length == 0 || state.bit_reader.bytes_remaining() == 0 {
        let retired = Vec::new();
        proof {
            assert(outputs@.take(outputs.len() as int) =~= outputs@);
            assert(output_bytes(retired@) + state.writer.bytes() =~= state.writer.bytes());
        }
        return (retired, outputs);
    }
    let ghost middle = *state;
    assert(state.writer.filled_spec() == state.writer.capacity_spec());
    let (retired, remaining) = resume_output_schedule(state, outputs);
    proof {
        assert(retired.len() > 0);
        split_output_bytes(retired@);
        let first = initial.length as int - middle.length;
        let second = middle.length as int - state.length;
        assert(state.bit_reader.source() =~= initial.bit_reader.source().skip(first).skip(second));
        assert(initial.bit_reader.source().skip(first).skip(second)
            =~= initial.bit_reader.source().skip(first + second));
        assert(initial.bit_reader.source().take(first) + middle.bit_reader.source().take(second)
            =~= initial.bit_reader.source().take(first + second));
        assert(output_bytes(retired@) + state.writer.bytes()
            =~= initial.writer.bytes() + initial.bit_reader.source().take(first + second));
        assert forall|i: int| 0 <= i < retired.len() implies
            (#[trigger] retired@[i]).valid() && retired@[i].filled_spec() == retired@[i].capacity_spec() by {
            if i == 0 { assert(retired@[i] == middle.writer); }
        }
    }
    (retired, remaining)
}

pub(super) proof fn output_bytes_concat(left: Seq<Writer<'_>>, right: Seq<Writer<'_>>)
    ensures output_bytes(left + right) == output_bytes(left) + output_bytes(right),
    decreases right.len(),
{
    if right.len() == 0 {
        assert(left + right =~= left);
        assert(output_bytes(left) + output_bytes(right) =~= output_bytes(left));
    } else {
        output_bytes_concat(left, right.drop_last());
        assert((left + right).drop_last() =~= left + right.drop_last());
        assert((left + right).last() == right.last());
        assert(output_bytes(left + right) =~= output_bytes(left) + output_bytes(right));
    }
}

proof fn suffix_frame<T>(left: Seq<T>, right: Seq<T>, start: int, end: int)
    requires 0 <= start <= end <= left.len(), end <= right.len(),
        left.skip(start) == right.skip(start),
    ensures left.skip(end) == right.skip(end),
{
    assert(left.skip(end) =~= left.skip(start).skip(end - start));
    assert(right.skip(end) =~= right.skip(start).skip(end - start));
}

#[verifier::spinoff_prover]
fn resume_payload_io_schedule<'a>(
    state: &mut State<'a>, ptr: *const u8, start: Ghost<nat>,
    permission: Tracked<&'a PointsToSlice<u8>>, offers: &[u8], mut outputs: Vec<Writer<'a>>,
) -> (result: (usize, Vec<Writer<'a>>, Vec<Writer<'a>>))
    requires
        old(state).mode == Mode::CopyBlock, old(state).length <= 65535,
        old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0, old(state).bit_reader.remaining() == 0,
        old(state).writer.valid(),
        permission@.matches_range(ptr as *mut u8, start@, old(state).length as nat),
        permission@.initialized(start@, old(state).length as nat),
        forall|i: int| 0 <= i < outputs.len() ==>
            (#[trigger] outputs@[i]).valid() && outputs@[i].filled_spec() == 0,
        old(state).writer.capacity_spec() - old(state).writer.filled_spec() + capacity_sum(outputs@)
            >= old(state).length,
    ensures
        result.0 <= old(state).length, final(state).length == old(state).length - result.0,
        positive_offers(offers@) >= old(state).length ==> result.0 == old(state).length,
        final(state).same_non_stored_control_context(old(state)),
        final(state).flags.0 == old(state).flags.0,
        final(state).error_message == old(state).error_message,
        final(state).len_table == old(state).len_table, final(state).dist_table == old(state).dist_table,
        final(state).mode == if final(state).length == 0 { Mode::Type } else { Mode::CopyBlock },
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.count() == 0, final(state).bit_reader.remaining() == 0,
        final(state).writer.valid(),
        result.1.len() + result.2.len() == outputs.len(),
        result.2@ == outputs@.take(result.2.len() as int),
        forall|i: int| 0 <= i < result.1.len() ==> (#[trigger] result.1@[i]).valid()
            && result.1@[i].filled_spec() == result.1@[i].capacity_spec(),
        result.1.len() == 0 ==> same_storage(final(state).writer, old(state).writer)
            && final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
                == old(state).writer.contents().skip(final(state).writer.filled_spec() as int),
        result.1.len() > 0 ==> same_storage(result.1@[0], old(state).writer)
            && same_storage(final(state).writer, outputs@[result.2.len() as int])
            && final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
                == outputs@[result.2.len() as int].contents().skip(final(state).writer.filled_spec() as int),
        forall|i: int| 1 <= i < result.1.len() ==>
            same_storage(#[trigger] result.1@[i], outputs@[outputs.len() as int - i]),
        result.0 + final(state).writer.capacity_spec() - final(state).writer.filled_spec()
            + capacity_sum(result.2@)
            == old(state).writer.capacity_spec() - old(state).writer.filled_spec() + capacity_sum(outputs@),
        output_bytes(result.1@) + final(state).writer.bytes()
            == old(state).writer.bytes() + permission@.values(start@, result.0 as nat),
{
    let ghost initial = *state;
    let ghost supplied = outputs@;
    let length = state.length;
    let tracked lender = permission.get();
    let ghost payload = lender.values(start@, length as nat);
    let mut retired = Vec::new();
    let mut offered = 0usize;
    let mut index = 0usize;
    let next = if length == 0 { Mode::Type } else { Mode::CopyBlock };
    state.publish_dispatch(next, crate::ReturnCode::Ok);
    proof {
        state.writer.storage_len();
        assert(supplied.take(supplied.len() as int) =~= supplied);
        assert(initial.writer.bytes() + payload.take(0) =~= initial.writer.bytes());
        assert(output_bytes(retired@) + state.writer.bytes() =~= initial.writer.bytes());
    }
    vstd::layout::layout_for_type_is_valid::<u8>();
    while index < offers.len() && offered < length
        invariant
            initial == *old(state), length == initial.length, length <= 65535,
            lender.matches_range(ptr as *mut u8, start@, length as nat),
            lender.initialized(start@, length as nat), payload == lender.values(start@, length as nat),
            index <= offers.len(), offered <= length,
            positive_offers(offers@.take(index as int)) <= offered,
            retired.len() + outputs.len() == supplied.len(),
            outputs@ == supplied.take(outputs.len() as int),
            forall|i: int| 0 <= i < supplied.len() ==>
                (#[trigger] supplied[i]).valid() && supplied[i].filled_spec() == 0,
            forall|i: int| 0 <= i < retired.len() ==> (#[trigger] retired@[i]).valid()
                && retired@[i].filled_spec() == retired@[i].capacity_spec(),
            retired.len() == 0 ==> same_storage(state.writer, initial.writer)
                && state.writer.contents().skip(state.writer.filled_spec() as int)
                    == initial.writer.contents().skip(state.writer.filled_spec() as int),
            retired.len() > 0 ==> same_storage(retired@[0], initial.writer)
                && same_storage(state.writer, supplied[outputs.len() as int])
                && state.writer.contents().skip(state.writer.filled_spec() as int)
                    == supplied[outputs.len() as int].contents().skip(state.writer.filled_spec() as int),
            forall|i: int| 1 <= i < retired.len() ==>
                same_storage(#[trigger] retired@[i], supplied[supplied.len() as int - i]),
            initial.writer.contents().len() == initial.writer.capacity_spec(),
            state.same_non_stored_control_context(&initial),
            state.flags.0 == initial.flags.0, state.error_message == initial.error_message,
            state.len_table == initial.len_table, state.dist_table == initial.dist_table,
            state.length == length - offered,
            state.mode == if offered == length { Mode::Type } else { Mode::CopyBlock },
            state.bit_reader.cache_valid(), state.bit_reader.clean_cache(),
            state.bit_reader.count() == 0, state.bit_reader.remaining() == 0,
            state.writer.valid(),
            initial.writer.capacity_spec() - initial.writer.filled_spec() + capacity_sum(supplied) >= length,
            offered + state.writer.capacity_spec() - state.writer.filled_spec() + capacity_sum(outputs@)
                == initial.writer.capacity_spec() - initial.writer.filled_spec() + capacity_sum(supplied),
            output_bytes(retired@) + state.writer.bytes() == initial.writer.bytes() + payload.take(offered as int),
        decreases offers.len() - index,
    {
        let amount = core::cmp::min(offers[index] as usize, length - offered);
        proof { state.writer.storage_len(); }
        let ghost position = (start@ + offered) as nat;
        let ghost before_retired = retired@;
        let ghost before_outputs = outputs@;
        let ghost before_writer = state.writer;
        proof {
            vstd::arithmetic::div_mod::lemma_small_mod(
                ptr.addr() as nat + offered as nat, usize::MAX as nat + 1);
        }
        let next = ptr.wrapping_add(offered);
        proof {
            assert(crate::reader_input::readable(next, amount, position, Some(lender)));
            let chunk = crate::reader_input::bytes(amount, position, Some(lender));
            assert(chunk =~= payload.subrange(offered as int, offered as int + amount));
            assert(payload.take(offered as int) + chunk =~= payload.take(offered as int + amount));
        }
        unsafe { state.supply_input(next, amount, Ghost(position), Tracked(Some(lender))); }
        let (mut part, remaining) = drain_supplied_input(state, outputs);
        let ghost part_bytes = output_bytes(part@);
        proof {
            state.writer.storage_len();
            if part.len() == 0 {
                let original = if before_retired.len() == 0 {
                    initial.writer
                } else {
                    supplied[before_outputs.len() as int]
                };
                if before_retired.len() > 0 { original.storage_len(); }
                assert(output_bytes(part@) =~= Seq::<u8>::empty());
                assert(state.writer.filled_spec() >= before_writer.filled_spec());
                suffix_frame(before_writer.contents(), original.contents(),
                    before_writer.filled_spec() as int, state.writer.filled_spec() as int);
            } else {
                assert(before_outputs[remaining.len() as int] == supplied[remaining.len() as int]);
            }
            let combined = before_retired + part@;
            if before_retired.len() > 0 {
                assert(combined[0] == before_retired[0]);
            } else if part.len() > 0 {
                assert(combined[0] == part@[0]);
            }
            assert forall|i: int| 1 <= i < combined.len() implies
                same_storage(#[trigger] combined[i], supplied[supplied.len() as int - i]) by {
                if i < before_retired.len() {
                    assert(combined[i] == before_retired[i]);
                } else {
                    let j = i - before_retired.len();
                    assert(combined[i] == part@[j]);
                    if j == 0 {
                        assert(same_storage(part@[j], before_writer));
                    } else {
                        assert(before_outputs[before_outputs.len() as int - j]
                            == supplied[supplied.len() as int - i]);
                    }
                }
            }
            output_bytes_concat(before_retired, part@);
            assert(crate::reader_input::bytes(amount, position, Some(lender)).take(amount as int)
                =~= payload.subrange(offered as int, offered as int + amount));
            assert(part_bytes + state.writer.bytes()
                == before_writer.bytes() + payload.subrange(offered as int, offered as int + amount));
            vstd::seq_lib::lemma_concat_associative(
                output_bytes(before_retired), part_bytes, state.writer.bytes());
            vstd::seq_lib::lemma_concat_associative(
                output_bytes(before_retired), before_writer.bytes(),
                payload.subrange(offered as int, offered as int + amount));
            assert(output_bytes(before_retired) + part_bytes + state.writer.bytes()
                =~= (output_bytes(before_retired) + before_writer.bytes())
                    + payload.subrange(offered as int, offered as int + amount));
            assert(payload.take(offered as int) + payload.subrange(offered as int, offered as int + amount)
                =~= payload.take(offered as int + amount));
            assert(output_bytes(before_retired) + part_bytes + state.writer.bytes()
                =~= initial.writer.bytes() + payload.take(offered as int + amount));
        }
        retired.append(&mut part);
        outputs = remaining;
        offered += amount;
        index += 1;
        proof {
            assert(offers@.take(index as int).drop_last() =~= offers@.take(index as int - 1));
            assert(offers@.take(index as int).last() == offers@[index as int - 1]);
            assert(outputs@ =~= supplied.take(outputs.len() as int));
        }
    }
    proof {
        if offered < length { assert(offers@.take(index as int) =~= offers@); }
        assert(payload.take(offered as int) =~= lender.values(start@, offered as nat));
    }
    (offered, retired, outputs)
}

#[verifier::spinoff_prover]
fn decode_body_io_schedule<'a>(
    state: &mut State<'a>, ptr: *const u8, start: Ghost<nat>,
    permission: Tracked<&'a PointsToSlice<u8>>, payload: Ghost<Seq<u8>>,
    header_offers: &[u8], payload_offers: &[u8], outputs: Vec<Writer<'a>>,
) -> (result: (usize, Vec<Writer<'a>>, Vec<Writer<'a>>))
    requires
        old(state).mode == Mode::Stored,
        matches!(old(state).flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
        old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0, old(state).bit_reader.remaining() == 0,
        old(state).writer.valid(),
        forall|i: int| 0 <= i < outputs.len() ==>
            (#[trigger] outputs@[i]).valid() && outputs@[i].filled_spec() == 0,
        old(state).writer.capacity_spec() - old(state).writer.filled_spec() + capacity_sum(outputs@)
            >= payload@.len(),
        permission@.matches_range(ptr as *mut u8, start@, payload@.len() + 4),
        permission@.initialized(start@, payload@.len() + 4),
        crate::stored_block_specs::body(permission@.values(start@, payload@.len() + 4), payload@),
        positive_offers(header_offers@) >= 4,
    ensures
        result.0 <= payload@.len(), final(state).length == payload@.len() - result.0,
        positive_offers(payload_offers@) >= payload@.len() ==> result.0 == payload@.len(),
        final(state).same_non_stored_control_context(old(state)),
        final(state).flags.0 == old(state).flags.0,
        final(state).error_message == old(state).error_message,
        final(state).len_table == old(state).len_table, final(state).dist_table == old(state).dist_table,
        final(state).mode == if final(state).length == 0 { Mode::Type } else { Mode::CopyBlock },
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.count() == 0, final(state).bit_reader.remaining() == 0,
        final(state).writer.valid(),
        result.1.len() + result.2.len() == outputs.len(),
        result.2@ == outputs@.take(result.2.len() as int),
        forall|i: int| 0 <= i < result.1.len() ==> (#[trigger] result.1@[i]).valid()
            && result.1@[i].filled_spec() == result.1@[i].capacity_spec(),
        result.1.len() == 0 ==> same_storage(final(state).writer, old(state).writer)
            && final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
                == old(state).writer.contents().skip(final(state).writer.filled_spec() as int),
        result.1.len() > 0 ==> same_storage(result.1@[0], old(state).writer)
            && same_storage(final(state).writer, outputs@[result.2.len() as int])
            && final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
                == outputs@[result.2.len() as int].contents().skip(final(state).writer.filled_spec() as int),
        forall|i: int| 1 <= i < result.1.len() ==>
            same_storage(#[trigger] result.1@[i], outputs@[outputs.len() as int - i]),
        result.0 + final(state).writer.capacity_spec() - final(state).writer.filled_spec()
            + capacity_sum(result.2@)
            == old(state).writer.capacity_spec() - old(state).writer.filled_spec() + capacity_sum(outputs@),
        output_bytes(result.1@) + final(state).writer.bytes()
            == old(state).writer.bytes() + payload@.take(result.0 as int),
{
    let tracked lender = permission.get();
    let ghost body = lender.values(start@, payload@.len() + 4);
    let ghost header = lender.values(start@, 4);
    proof {
        assert(header =~= body.take(4));
        crate::stored_start_proofs::emitted_body(body, payload@);
        assert(bits::input_bits(header).len() == 32);
        assert(bits::input_bits(body).skip(0) =~= bits::input_bits(body));
        assert(bits::input_bits(header).take(32) =~= bits::input_bits(body).take(32));
        assert(bits::input_bits(header).skip(0) =~= bits::input_bits(header));
        assert(crate::stored_start_specs::outcome(bits::input_bits(header), 0)
            == crate::stored_start::StoredOutcome::Length(payload@.len() as usize));
        assert(header.take(4) =~= header);
    }
    let result = resume_header_schedule(state, ptr, start, Tracked(lender), header_offers);
    assert(result.0 == 4 && result.1 == crate::ReturnCode::Ok);
    assert(state.mode == Mode::CopyBlock && state.length == payload@.len());
    vstd::layout::layout_for_type_is_valid::<u8>();
    proof {
        vstd::arithmetic::div_mod::lemma_small_mod(ptr.addr() as nat + 4, usize::MAX as nat + 1);
    }
    let next = ptr.wrapping_add(4);
    proof {
        assert(lender.matches_range(next as *mut u8, (start@ + 4) as nat, payload@.len()));
        assert(lender.values((start@ + 4) as nat, payload@.len()) =~= payload@);
    }
    let result = resume_payload_io_schedule(
        state, next, Ghost((start@ + 4) as nat), Tracked(lender), payload_offers, outputs);
    proof {
        assert(lender.values((start@ + 4) as nat, result.0 as nat) =~= payload@.take(result.0 as int));
    }
    result
}

#[verifier::spinoff_prover]
fn decode_frame_io_schedule<'a>(
    state: &mut State<'a>, ptr: *const u8, start: Ghost<nat>,
    permission: Tracked<&'a PointsToSlice<u8>>, frame: Ghost<StoredFrame>,
    header_offers: &[u8], payload_offers: &[u8], outputs: Vec<Writer<'a>>,
) -> (result: (bool, usize, Vec<Writer<'a>>, Vec<Writer<'a>>))
    requires
        old(state).mode == Mode::TypeDo, old(state).flags.0 & 1 == 0,
        matches!(old(state).flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
        old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0, old(state).bit_reader.remaining() == 0,
        old(state).writer.valid(),
        forall|i: int| 0 <= i < outputs.len() ==>
            (#[trigger] outputs@[i]).valid() && outputs@[i].filled_spec() == 0,
        old(state).writer.capacity_spec() - old(state).writer.filled_spec() + capacity_sum(outputs@)
            >= frame@.payload.len(),
        crate::stored_block_specs::body(frame@.body, frame@.payload),
        permission@.matches_range(ptr as *mut u8, start@, frame_bytes(frame@).len()),
        permission@.initialized(start@, frame_bytes(frame@).len()),
        permission@.values(start@, frame_bytes(frame@).len()) == frame_bytes(frame@),
        positive_offers(header_offers@) >= 4,
        positive_offers(payload_offers@) >= frame@.payload.len(),
    ensures
        result.0 == frame@.last, result.1 == frame_bytes(frame@).len(),
        final(state).same_non_stored_control_context(old(state)),
        final(state).error_message == old(state).error_message,
        final(state).flags.0 == if frame@.last { old(state).flags.0 | 1 } else { old(state).flags.0 & !1u8 },
        final(state).len_table == old(state).len_table, final(state).dist_table == old(state).dist_table,
        final(state).mode == Mode::Type, final(state).length == 0,
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.count() == 0, final(state).bit_reader.remaining() == 0,
        final(state).writer.valid(),
        result.2.len() + result.3.len() == outputs.len(),
        result.3@ == outputs@.take(result.3.len() as int),
        forall|i: int| 0 <= i < result.2.len() ==> (#[trigger] result.2@[i]).valid()
            && result.2@[i].filled_spec() == result.2@[i].capacity_spec(),
        result.2.len() == 0 ==> same_storage(final(state).writer, old(state).writer)
            && final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
                == old(state).writer.contents().skip(final(state).writer.filled_spec() as int),
        result.2.len() > 0 ==> same_storage(result.2@[0], old(state).writer)
            && same_storage(final(state).writer, outputs@[result.3.len() as int])
            && final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
                == outputs@[result.3.len() as int].contents().skip(final(state).writer.filled_spec() as int),
        forall|i: int| 1 <= i < result.2.len() ==>
            same_storage(#[trigger] result.2@[i], outputs@[outputs.len() as int - i]),
        frame@.payload.len() + final(state).writer.capacity_spec() - final(state).writer.filled_spec()
            + capacity_sum(result.3@)
            == old(state).writer.capacity_spec() - old(state).writer.filled_spec() + capacity_sum(outputs@),
        output_bytes(result.2@) + final(state).writer.bytes() == old(state).writer.bytes() + frame@.payload,
{
    let tracked lender = permission.get();
    proof {
        frame_encoding(frame@);
        assert(frame_bytes(frame@).len() == frame@.payload.len() + 5);
        assert(crate::reader_input::readable(ptr, 1, start@, Some(lender)));
    }
    unsafe { state.supply_input(ptr, 1, start, Tracked(Some(lender))); }
    proof {
        let header = crate::block_header_specs::bits(crate::block_header::BlockType::StoredBlock, frame@.last);
        let suffix = Seq::new(5, |_: int| false);
        assert(state.bit_reader.source() =~= frame_bytes(frame@).take(1));
        assert(bits::input_bits(state.bit_reader.source()) =~= bits::input_bits(frame_bytes(frame@)).take(8));
        assert(bits::input_bits(frame_bytes(frame@)).take(8) =~= bits::octet_padded(header));
        assert(bits::octet_padded(header) =~= header + suffix);
        assert(bits::buffered_bits(state.bit_reader.word(), 0) =~= Seq::<bool>::empty());
        crate::block_start_proofs::emitted(crate::block_header::BlockType::StoredBlock, frame@.last, suffix);
    }
    let last = match state.advance_block_type() {
        type_dispatch::TypeAction::Advance { next, last } => {
            assert(next == Mode::Stored);
            state.publish_dispatch(next, crate::ReturnCode::Ok);
            last
        }
        _ => { assert(false); false }
    };
    assert(state.bit_reader.count() == 5 && state.bit_reader.remaining() == 0);
    proof {
        state.bit_reader.input_frame();
        assert(state.bit_reader.source() =~= Seq::<u8>::empty());
        assert((bits::buffered_bits(state.bit_reader.word(), 5)
            + bits::input_bits(state.bit_reader.source())).skip(5) =~= Seq::<bool>::empty());
    }
    let action = state.advance_stored(Mode::Stored);
    assert(matches!(action, stored_dispatch::StoredAction::NeedHeader));
    assert(state.bit_reader.count() == 0);
    vstd::layout::layout_for_type_is_valid::<u8>();
    proof {
        vstd::arithmetic::div_mod::lemma_small_mod(ptr.addr() as nat + 1, usize::MAX as nat + 1);
    }
    let body_ptr = ptr.wrapping_add(1);
    proof {
        assert(lender.matches_range(body_ptr as *mut u8, (start@ + 1) as nat, frame@.body.len()));
        assert(lender.values((start@ + 1) as nat, frame@.body.len())
            =~= lender.values(start@, frame_bytes(frame@).len()).skip(1));
        assert(frame_bytes(frame@).skip(1) =~= frame@.body);
    }
    let (copied, retired, remaining) = decode_body_io_schedule(
        state, body_ptr, Ghost((start@ + 1) as nat), Tracked(lender),
        Ghost(frame@.payload), header_offers, payload_offers, outputs);
    proof { assert(frame@.payload.take(copied as int) =~= frame@.payload); }
    (last, 5 + copied, retired, remaining)
}

#[verifier::spinoff_prover]
fn decode_stream_io_schedule<'a>(
    state: &mut State<'a>, ptr: *const u8, start: Ghost<nat>,
    permission: Tracked<&'a PointsToSlice<u8>>, frames: Ghost<Seq<StoredFrame>>,
    header_offers: &[u8], payload_offers: &[u8], mut outputs: Vec<Writer<'a>>,
) -> (result: (crate::ReturnCode, usize, Vec<Writer<'a>>, Vec<Writer<'a>>))
    requires
        old(state).mode == Mode::TypeDo, old(state).flags.0 & 1 == 0, old(state).wrap == 0,
        matches!(old(state).flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
        old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0, old(state).bit_reader.remaining() == 0,
        old(state).writer.valid(),
        forall|i: int| 0 <= i < outputs.len() ==>
            (#[trigger] outputs@[i]).valid() && outputs@[i].filled_spec() == 0,
        old(state).writer.capacity_spec() - old(state).writer.filled_spec() + capacity_sum(outputs@)
            >= history::payloads(frames@).len(),
        history::frames_valid(frames@), history::finished(frames@),
        permission@.matches_range(ptr as *mut u8, start@, wire_bytes(frames@).len()),
        permission@.initialized(start@, wire_bytes(frames@).len()),
        permission@.values(start@, wire_bytes(frames@).len()) == wire_bytes(frames@),
        positive_offers(header_offers@) >= 4,
        forall|i: int| 0 <= i < frames@.len() ==>
            positive_offers(payload_offers@) >= (#[trigger] frames@[i]).payload.len(),
    ensures
        result.0 == crate::ReturnCode::StreamEnd, result.1 == wire_bytes(frames@).len(),
        final(state).same_non_stored_control_context(old(state)),
        final(state).error_message == old(state).error_message,
        final(state).flags.0 == old(state).flags.0 | 1,
        final(state).len_table == old(state).len_table, final(state).dist_table == old(state).dist_table,
        final(state).mode == Mode::Done, final(state).length == 0,
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.count() == 0, final(state).bit_reader.remaining() == 0,
        final(state).writer.valid(),
        result.2.len() + result.3.len() == outputs.len(),
        result.3@ == outputs@.take(result.3.len() as int),
        forall|i: int| 0 <= i < result.2.len() ==> (#[trigger] result.2@[i]).valid()
            && result.2@[i].filled_spec() == result.2@[i].capacity_spec(),
        result.2.len() == 0 ==> same_storage(final(state).writer, old(state).writer)
            && final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
                == old(state).writer.contents().skip(final(state).writer.filled_spec() as int),
        result.2.len() > 0 ==> same_storage(result.2@[0], old(state).writer)
            && same_storage(final(state).writer, outputs@[result.3.len() as int])
            && final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
                == outputs@[result.3.len() as int].contents().skip(final(state).writer.filled_spec() as int),
        forall|i: int| 1 <= i < result.2.len() ==>
            same_storage(#[trigger] result.2@[i], outputs@[outputs.len() as int - i]),
        history::payloads(frames@).len() + final(state).writer.capacity_spec() - final(state).writer.filled_spec()
            + capacity_sum(result.3@)
            == old(state).writer.capacity_spec() - old(state).writer.filled_spec() + capacity_sum(outputs@),
        output_bytes(result.2@) + final(state).writer.bytes()
            == old(state).writer.bytes() + history::payloads(frames@),
{
    let tracked lender = permission.get();
    let ghost initial = *state;
    let ghost supplied = outputs@;
    let ghost wire = wire_bytes(frames@);
    let ghost todo = frames@;
    let ghost decoded = Seq::<u8>::empty();
    let mut retired = Vec::new();
    let mut used = 0usize;
    let mut last = false;
    proof {
        state.writer.storage_len();
        assert(wire.skip(0) =~= wire);
        assert(supplied.take(supplied.len() as int) =~= supplied);
        assert(initial.writer.bytes() + decoded =~= initial.writer.bytes());
        assert(output_bytes(retired@) + state.writer.bytes() =~= initial.writer.bytes());
    }
    vstd::layout::layout_for_type_is_valid::<u8>();
    while !last
        invariant
            initial == *old(state), wire == wire_bytes(frames@),
            lender.matches_range(ptr as *mut u8, start@, wire.len()),
            lender.initialized(start@, wire.len()), lender.values(start@, wire.len()) == wire,
            used <= wire.len(), wire.skip(used as int) == wire_bytes(todo),
            used + wire_bytes(todo).len() == wire.len(),
            history::frames_valid(todo), todo.len() > 0 ==> history::finished(todo),
            last == (todo.len() == 0),
            positive_offers(header_offers@) >= 4,
            forall|i: int| 0 <= i < todo.len() ==>
                positive_offers(payload_offers@) >= (#[trigger] todo[i]).payload.len(),
            decoded + history::payloads(todo) == history::payloads(frames@),
            retired.len() + outputs.len() == supplied.len(),
            outputs@ == supplied.take(outputs.len() as int),
            forall|i: int| 0 <= i < supplied.len() ==>
                (#[trigger] supplied[i]).valid() && supplied[i].filled_spec() == 0,
            forall|i: int| 0 <= i < retired.len() ==> (#[trigger] retired@[i]).valid()
                && retired@[i].filled_spec() == retired@[i].capacity_spec(),
            retired.len() == 0 ==> same_storage(state.writer, initial.writer)
                && state.writer.contents().skip(state.writer.filled_spec() as int)
                    == initial.writer.contents().skip(state.writer.filled_spec() as int),
            retired.len() > 0 ==> same_storage(retired@[0], initial.writer)
                && same_storage(state.writer, supplied[outputs.len() as int])
                && state.writer.contents().skip(state.writer.filled_spec() as int)
                    == supplied[outputs.len() as int].contents().skip(state.writer.filled_spec() as int),
            forall|i: int| 1 <= i < retired.len() ==>
                same_storage(#[trigger] retired@[i], supplied[supplied.len() as int - i]),
            initial.writer.contents().len() == initial.writer.capacity_spec(),
            state.same_non_stored_control_context(&initial),
            state.error_message == initial.error_message,
            state.len_table == initial.len_table, state.dist_table == initial.dist_table,
            state.wrap == 0,
            matches!(state.flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
            state.flags.0 & !1u8 == initial.flags.0 & !1u8,
            !last ==> state.flags.0 & 1 == 0,
            last ==> state.flags.0 == initial.flags.0 | 1 && state.length == 0,
            state.bit_reader.cache_valid(), state.bit_reader.clean_cache(),
            state.bit_reader.count() == 0, state.bit_reader.remaining() == 0,
            state.writer.valid(),
            state.writer.capacity_spec() - state.writer.filled_spec() + capacity_sum(outputs@)
                >= history::payloads(todo).len(),
            decoded.len() + state.writer.capacity_spec() - state.writer.filled_spec() + capacity_sum(outputs@)
                == initial.writer.capacity_spec() - initial.writer.filled_spec() + capacity_sum(supplied),
            output_bytes(retired@) + state.writer.bytes() == initial.writer.bytes() + decoded,
        decreases todo.len(),
    {
        proof { state.writer.storage_len(); }
        let ghost current = todo[0];
        let ghost rest = todo.skip(1);
        let ghost before = *state;
        let ghost before_retired = retired@;
        let ghost before_outputs = outputs@;
        let ghost before_used = used;
        proof {
            split_first(todo);
            assert(crate::stored_block_specs::body(current.body, current.payload));
            assert(history::frames_valid(rest)) by {
                assert forall|i: int| 0 <= i < rest.len() implies
                    crate::stored_block_specs::body((#[trigger] rest[i]).body, rest[i].payload)
                        && (i + 1 < rest.len() ==> !rest[i].last) by {
                    assert(rest[i] == todo[i + 1]);
                }
            }
            assert forall|i: int| 0 <= i < rest.len() implies
                positive_offers(payload_offers@) >= (#[trigger] rest[i]).payload.len() by {
                assert(rest[i] == todo[i + 1]);
            }
            if todo.len() > 1 {
                assert(rest.last() == todo.last());
                assert(!current.last);
            } else {
                assert(current == todo.last());
            }
            vstd::arithmetic::div_mod::lemma_small_mod(
                ptr.addr() as nat + used as nat, usize::MAX as nat + 1);
        }
        let next = ptr.wrapping_add(used);
        proof {
            assert(lender.matches_range(next as *mut u8, (start@ + used) as nat, frame_bytes(current).len()));
            assert(lender.values((start@ + used) as nat, frame_bytes(current).len())
                =~= wire.subrange(used as int, used as int + frame_bytes(current).len()));
            assert(wire.subrange(used as int, used as int + frame_bytes(current).len())
                =~= wire_bytes(todo).take(frame_bytes(current).len() as int));
            assert(wire_bytes(todo).take(frame_bytes(current).len() as int) =~= frame_bytes(current));
        }
        let next_mode = state.next_block_mode();
        assert(next_mode == Some(Mode::TypeDo));
        state.publish_dispatch(Mode::TypeDo, crate::ReturnCode::Ok);
        let (is_last, consumed, mut part, remaining) = decode_frame_io_schedule(
            state, next, Ghost((start@ + used) as nat), Tracked(lender),
            Ghost(current), header_offers, payload_offers, outputs);
        let ghost part_bytes = output_bytes(part@);
        proof {
            state.writer.storage_len();
            if part.len() == 0 {
                let original = if before_retired.len() == 0 {
                    initial.writer
                } else {
                    supplied[before_outputs.len() as int]
                };
                if before_retired.len() > 0 { original.storage_len(); }
                assert(output_bytes(part@) =~= Seq::<u8>::empty());
                assert(state.writer.filled_spec() >= before.writer.filled_spec());
                suffix_frame(before.writer.contents(), original.contents(),
                    before.writer.filled_spec() as int, state.writer.filled_spec() as int);
            } else {
                assert(before_outputs[remaining.len() as int] == supplied[remaining.len() as int]);
            }
            let combined = before_retired + part@;
            if before_retired.len() > 0 {
                assert(combined[0] == before_retired[0]);
            } else if part.len() > 0 {
                assert(combined[0] == part@[0]);
            }
            assert forall|i: int| 1 <= i < combined.len() implies
                same_storage(#[trigger] combined[i], supplied[supplied.len() as int - i]) by {
                if i < before_retired.len() {
                    assert(combined[i] == before_retired[i]);
                } else {
                    let j = i - before_retired.len();
                    assert(combined[i] == part@[j]);
                    if j == 0 {
                        assert(same_storage(part@[j], before.writer));
                    } else {
                        assert(before_outputs[before_outputs.len() as int - j]
                            == supplied[supplied.len() as int - i]);
                    }
                }
            }
            output_bytes_concat(before_retired, part@);
            vstd::seq_lib::lemma_concat_associative(
                output_bytes(before_retired), part_bytes, state.writer.bytes());
            vstd::seq_lib::lemma_concat_associative(
                output_bytes(before_retired), before.writer.bytes(), current.payload);
            assert(output_bytes(before_retired) + part_bytes + state.writer.bytes()
                =~= initial.writer.bytes() + decoded + current.payload);
        }
        retired.append(&mut part);
        outputs = remaining;
        last = is_last;
        used += consumed;
        proof {
            let flag = state.flags.0;
            let previous_flag = before.flags.0;
            let initial_flag = initial.flags.0;
            assert(flag & !1u8 == initial_flag & !1u8
                && (last ==> flag == initial_flag | 1) && (!last ==> flag & 1 == 0))
                by (bit_vector)
                requires previous_flag & !1u8 == initial_flag & !1u8,
                    flag == if last { previous_flag | 1 } else { previous_flag & !1u8 };
            assert(wire.skip(used as int) =~= wire.skip(before_used as int).skip(consumed as int));
            assert(wire_bytes(todo).skip(consumed as int) =~= wire_bytes(rest));
            assert(outputs@ =~= supplied.take(outputs.len() as int));
            decoded = decoded + current.payload;
            todo = rest;
            assert(output_bytes(retired@) + state.writer.bytes() =~= initial.writer.bytes() + decoded);
            assert(decoded + history::payloads(todo) =~= history::payloads(frames@));
        }
    }
    proof {
        assert(history::payloads(todo) =~= Seq::<u8>::empty());
        assert(wire_bytes(todo) =~= Seq::<u8>::empty());
        assert(decoded =~= history::payloads(frames@));
        let flag = state.flags.0;
        let initial_flag = initial.flags.0;
        assert(flag & 1 != 0) by (bit_vector) requires flag == initial_flag | 1;
    }
    let action = state.advance_block_type();
    assert(matches!(action, type_dispatch::TypeAction::Advance { next: Mode::Check, last: true }));
    let check = state.checksum_required();
    assert(!check);
    state.publish_dispatch(Mode::Length, crate::ReturnCode::Ok);
    let code = state.finish_stream_length();
    (code, used, retired, outputs)
}

fn decode_history_io_schedule<'a>(
    state: &mut State<'a>, ptr: *const u8, len: usize, start: Ghost<nat>,
    permission: Tracked<&'a PointsToSlice<u8>>, frames: Ghost<Seq<StoredFrame>>,
    accepted: Ghost<Seq<u8>>, header_offers: &[u8], payload_offers: &[u8], outputs: Vec<Writer<'a>>,
) -> (result: (crate::ReturnCode, usize, Vec<Writer<'a>>, Vec<Writer<'a>>))
    requires
        old(state).mode == Mode::TypeDo, old(state).flags.0 & 1 == 0, old(state).wrap == 0,
        matches!(old(state).flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
        old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0, old(state).bit_reader.remaining() == 0,
        old(state).writer.valid(),
        forall|i: int| 0 <= i < outputs.len() ==>
            (#[trigger] outputs@[i]).valid() && outputs@[i].filled_spec() == 0,
        old(state).writer.capacity_spec() - old(state).writer.filled_spec() + capacity_sum(outputs@)
            >= accepted@.len(),
        permission@.matches_range(ptr as *mut u8, start@, len as nat),
        permission@.initialized(start@, len as nat),
        history::history_valid(frames@, accepted@, bits::input_bits(permission@.values(start@, len as nat)),
            Seq::empty(), Seq::empty(), true),
        positive_offers(header_offers@) >= 4,
        forall|i: int| 0 <= i < frames@.len() ==>
            positive_offers(payload_offers@) >= (#[trigger] frames@[i]).payload.len(),
    ensures
        result.0 == crate::ReturnCode::StreamEnd, result.1 == len,
        final(state).same_non_stored_control_context(old(state)),
        final(state).error_message == old(state).error_message,
        final(state).flags.0 == old(state).flags.0 | 1,
        final(state).len_table == old(state).len_table, final(state).dist_table == old(state).dist_table,
        final(state).mode == Mode::Done, final(state).length == 0,
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.count() == 0, final(state).bit_reader.remaining() == 0,
        final(state).writer.valid(),
        result.2.len() + result.3.len() == outputs.len(),
        result.3@ == outputs@.take(result.3.len() as int),
        forall|i: int| 0 <= i < result.2.len() ==> (#[trigger] result.2@[i]).valid()
            && result.2@[i].filled_spec() == result.2@[i].capacity_spec(),
        result.2.len() == 0 ==> same_storage(final(state).writer, old(state).writer)
            && final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
                == old(state).writer.contents().skip(final(state).writer.filled_spec() as int),
        result.2.len() > 0 ==> same_storage(result.2@[0], old(state).writer)
            && same_storage(final(state).writer, outputs@[result.3.len() as int])
            && final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
                == outputs@[result.3.len() as int].contents().skip(final(state).writer.filled_spec() as int),
        forall|i: int| 1 <= i < result.2.len() ==>
            same_storage(#[trigger] result.2@[i], outputs@[outputs.len() as int - i]),
        accepted@.len() + final(state).writer.capacity_spec() - final(state).writer.filled_spec()
            + capacity_sum(result.3@)
            == old(state).writer.capacity_spec() - old(state).writer.filled_spec() + capacity_sum(outputs@),
        output_bytes(result.2@) + final(state).writer.bytes() == old(state).writer.bytes() + accepted@,
{
    proof {
        stream_encoding(frames@);
        assert(accepted@ =~= history::payloads(frames@));
        assert(bits::input_bits(permission@.values(start@, len as nat)) =~= history::wire_bits(frames@));
        bits_injective(permission@.values(start@, len as nat), wire_bytes(frames@));
    }
    decode_stream_io_schedule(state, ptr, start, permission, frames, header_offers, payload_offers, outputs)
}

}
