use super::stored_decode;
use super::{
    stored_roundtrip_cases::{bits_injective, frame_bytes, frame_encoding, split_first, stream_encoding, wire_bytes},
    stored_stream_history::{self as history, StoredFrame},
};
use crate::{
    bit_specs as bits,
    bitreader_owned::BitReader,
    crc32::Crc32Fold,
    header_state::{self, Mode, Table},
    input_count, output_count,
    stored_start,
    wrapper_word,
    window_owned::Window,
    writer_owned::Writer,
};
use vstd::{prelude::*, raw_slice::PointsToSlice};

#[path = "../../zlib-rs/src/inflate/state.rs"]
mod state;
#[path = "../../zlib-rs/src/inflate/stored_state.rs"]
mod stored_state;
#[path = "../../zlib-rs/src/inflate/stored_dispatch.rs"]
mod stored_dispatch;
#[path = "../../zlib-rs/src/inflate/type_dispatch.rs"]
mod type_dispatch;
#[path = "../../zlib-rs/src/inflate/control_state.rs"]
mod control_state;
#[path = "../../zlib-rs/src/inflate/supplied_io.rs"]
mod supplied_io;
#[path = "../../zlib-rs/src/inflate/stream_accounting.rs"]
mod stream_accounting;
#[path = "../../zlib-rs/src/inflate/stream.rs"]
mod stream;
use state::State;

#[path = "stored_output_schedule_cases.rs"]
mod stored_output_schedule_cases;

#[path = "stored_state_slot_cases.rs"]
mod stored_state_slot_cases;

verus! {

fn supplied_tag_call<'a>(
    state: &mut State<'a>, ptr: *const u8, start: Ghost<nat>,
    permission: Tracked<Option<&'a PointsToSlice<u8>>>, output: Writer<'a>,
    flush: crate::InflateFlush, mut total_in: core::ffi::c_ulong, last: Ghost<bool>,
) -> (result: (crate::ReturnCode, Writer<'a>, core::ffi::c_ulong, core::ffi::c_ulong, i32))
    requires
        matches!(old(state).mode, Mode::Type | Mode::TypeDo),
        old(state).wrap == 0, old(state).flags.0 & 1 == 0,
        old(state).window.size_spec() == 0,
        old(state).window.capacity_spec() == 0 || old(state).window.capacity_spec() >= 64,
        old(state).writer.valid(), old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0,
        crate::reader_input::readable(ptr, 1, start@, permission@),
        bits::input_bits(crate::reader_input::bytes(1, start@, permission@))
            == bits::octet_padded(crate::block_header_specs::bits(crate::block_header::BlockType::StoredBlock, last@)),
        output.valid(), output.filled_spec() == 0, output.capacity_spec() <= u32::MAX,
        matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
    ensures
        final(state).mode == Mode::Stored, final(state).wrap == 0, final(state).flush == flush,
        final(state).flags.0 == if last@ { old(state).flags.0 | 1 } else { old(state).flags.0 & !1u8 },
        (final(state).flags.0 & 1 != 0) == last@,
        final(state).length == old(state).length, final(state).error_message == old(state).error_message,
        final(state).writer == output, result.1 == old(state).writer, result.1.valid(),
        final(state).window == old(state).window, final(state).checksum == old(state).checksum,
        final(state).total == old(state).total,
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.count() == 0, final(state).bit_reader.remaining() == 0,
        result.2 as nat == (total_in as nat + 1) % (core::ffi::c_ulong::MAX as nat + 1),
        result.3 as nat == old(state).total as nat % (core::ffi::c_ulong::MAX as nat + 1),
        result.4 == if last@ { 64i32 } else { 0i32 },
        result.0 == if flush == crate::InflateFlush::Finish { crate::ReturnCode::BufError }
            else { crate::ReturnCode::Ok },
{
    let ghost initial_flags = state.flags.0;
    proof {
        output.storage_len();
        vstd::arithmetic::div_mod::lemma_small_mod(state.total as nat, usize::MAX as nat + 1);
    }
    let capacity = output.capacity();
    unsafe { state.prepare_call_input(ptr, 1, flush, start, permission); }
    let previous = state.install_call_output(output, 1, capacity);
    proof {
        state.bit_reader.input_frame();
        let suffix = Seq::new(5, |_: int| false);
        assert(bits::buffered_bits(state.bit_reader.word(), state.bit_reader.count()) =~= Seq::<bool>::empty());
        assert(bits::input_bits(state.bit_reader.source())
            =~= crate::block_header_specs::bits(crate::block_header::BlockType::StoredBlock, last@) + suffix);
        crate::block_start_proofs::emitted(crate::block_header::BlockType::StoredBlock, last@, suffix);
        let input = stored_dispatch::control_input(state);
        assert(input =~= crate::block_header_specs::bits(crate::block_header::BlockType::StoredBlock, last@) + suffix);
        assert(input.skip(3) =~= suffix);
        assert(suffix.skip(5) =~= Seq::<bool>::empty());
        reveal_with_fuel(stored_dispatch::control_run, 2);
        assert(stored_dispatch::control_state(state, Mode::TypeDo) == stored_dispatch::control_exit(
            type_dispatch::TypeStep::Return(crate::ReturnCode::Ok), Mode::Stored, last@,
            state.length as nat, Seq::empty()));
    }
    let step = state.dispatch_stored_modes(Mode::TypeDo);
    let code = match state.finish_stored_control(step) {
        type_dispatch::TypeStep::Return(code) => code,
        type_dispatch::TypeStep::Next(_) => { assert(false); crate::ReturnCode::Ok }
    };
    proof {
        state.bit_reader.input_frame();
        state.writer.storage_len();
        assert(state.bit_reader.count() == 0 && state.bit_reader.remaining() == 0);
        let flags = state.flags.0;
        let expected = last@;
        assert(flags == if expected { initial_flags | 1 } else { initial_flags & !1u8 }) by (bit_vector)
            requires flags & !1u8 == initial_flags & !1u8, (flags & 1 != 0) == expected;
    }
    let mut next_in = ptr as *mut u8;
    let mut avail_in = 1u32;
    let mut next_out = core::ptr::null_mut();
    let mut avail_out = capacity as u32;
    let mut total_out = 0;
    let (consumed, written) = stream_accounting::settle(
        &state.bit_reader, &mut state.writer, state.out_available, &mut state.total,
        &mut next_in, &mut avail_in, &mut total_in, &mut next_out, &mut avail_out, &mut total_out);
    assert(consumed == 1 && written == 0);
    let update = stream_accounting::window_update_required(state.window.size(), state.mode, flush, written);
    assert(!update);
    proof {
        let flags = state.flags.0;
        let expected = last@;
        assert((flags & 1 != 0) == expected) by (bit_vector)
            requires flags == if expected { initial_flags | 1 } else { initial_flags & !1u8 };
    }
    let data_type = state.decoding_state();
    assert((0i32 | 64i32 | 0i32) == 64i32) by (bit_vector);
    assert((0i32 | 0i32 | 0i32) == 0i32) by (bit_vector);
    let code = stream_accounting::finish_code(code, flush, consumed, written);
    (code, previous, total_in, total_out, data_type)
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (stored-block headers and payloads).
// Internal count of additional bytes needed for LEN/NLEN after cached header bits.
spec fn header_input_bytes(count: nat) -> nat {
    (4int - count / 8) as nat
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (stored-block headers and payloads).
// Internal output bound after LEN/NLEN parsing, limited by remaining input and output capacity.
spec fn header_output_bytes(
    outcome: stored_start::StoredOutcome, count: nat, len: nat, capacity: nat,
) -> nat {
    match outcome {
        stored_start::StoredOutcome::Length(length) =>
            vstd::math::min(length as int,
                vstd::math::min(len as int - header_input_bytes(count), capacity as int)) as nat,
        _ => 0,
    }
}

#[verifier::rlimit(40)]
fn supplied_header_exit_call<'a>(
    state: &mut State<'a>, ptr: *const u8, len: usize, start: Ghost<nat>,
    permission: Tracked<Option<&'a PointsToSlice<u8>>>, output: Writer<'a>,
    flush: crate::InflateFlush, mut total_in: core::ffi::c_ulong,
    outcome: Ghost<stored_start::StoredOutcome>,
) -> (result: (crate::ReturnCode, Writer<'a>, core::ffi::c_ulong, core::ffi::c_ulong, usize, i32))
    requires
        old(state).mode == Mode::Stored, old(state).wrap == 0, old(state).window.size_spec() == 0,
        old(state).window.capacity_spec() == 0 || old(state).window.capacity_spec() >= 64,
        old(state).writer.valid(), old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() <= 32,
        crate::reader_input::readable(ptr, len, start@, permission@), len <= u32::MAX,
        output.valid(), output.filled_spec() == 0, output.capacity_spec() <= u32::MAX,
        outcome@ == stored_start::StoredOutcome::NeedInput || outcome@ == stored_start::StoredOutcome::InvalidLength
            || match outcome@ {
                stored_start::StoredOutcome::Length(length) =>
                    matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish)
                    && len >= header_input_bytes(old(state).bit_reader.count() as nat)
                    && (old(state).flags.0 & 1 != 0
                        || len <= header_input_bytes(old(state).bit_reader.count() as nat) + length),
                _ => false,
            },
        header_output_bytes(outcome@, old(state).bit_reader.count() as nat, len as nat, output.capacity_spec() as nat) > 0
            ==> old(state).window.valid() && old(state).window.ring_valid() && old(state).window.storage_initialized(),
        outcome@ == crate::stored_start_specs::outcome(
            bits::buffered_bits(old(state).bit_reader.word(), old(state).bit_reader.count())
                + bits::input_bits(crate::reader_input::bytes(len, start@, permission@)),
            old(state).bit_reader.count() as nat % 8),
    ensures
        result.1 == old(state).writer, result.1.valid(),
        final(state).writer.valid(),
        final(state).writer.filled_spec() == header_output_bytes(
            outcome@, old(state).bit_reader.count() as nat, len as nat, output.capacity_spec() as nat),
        final(state).writer.pointer_spec() == output.pointer_spec(),
        final(state).writer.capacity_spec() == output.capacity_spec(),
        final(state).writer.released() == output.released(),
        final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
            == output.contents().skip(final(state).writer.filled_spec() as int),
        final(state).writer.filled_spec() == 0 ==> final(state).writer.contents() == output.contents()
            && final(state).window == old(state).window && final(state).total == old(state).total,
        final(state).writer.filled_spec() > 0 ==> final(state).window.valid()
            && final(state).window.ring_valid() && final(state).window.storage_initialized()
            && final(state).window.size_spec() == 0
            && final(state).window.capacity_spec() == old(state).window.capacity_spec()
            && final(state).window.pointer_spec() == old(state).window.pointer_spec()
            && final(state).window.released() == old(state).window.released()
            && final(state).window.owns_storage() == old(state).window.owns_storage(),
        final(state).checksum == old(state).checksum,
        final(state).total as nat == (old(state).total as nat + final(state).writer.filled_spec() as nat)
            % (usize::MAX as nat + 1),
        final(state).length == match outcome@ {
            stored_start::StoredOutcome::Length(length) => (length - final(state).writer.filled_spec()) as usize,
            _ => old(state).length,
        },
        final(state).flags.0 == old(state).flags.0, final(state).wrap == 0, final(state).flush == flush,
        result.4 <= len, final(state).writer.filled_spec() == 0 ==> result.4 <= 4,
        result.2 as nat == (total_in as nat + result.4 as nat) % (core::ffi::c_ulong::MAX as nat + 1),
        result.3 as nat == final(state).total as nat % (core::ffi::c_ulong::MAX as nat + 1),
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.count() <= 32,
        final(state).bit_reader.remaining() == len - result.4,
        final(state).bit_reader.source() == crate::reader_input::bytes(len, start@, permission@).skip(result.4 as int),
        outcome@ == stored_start::StoredOutcome::NeedInput || outcome@ == stored_start::StoredOutcome::InvalidLength ==>
            final(state).writer == output
            && final(state).bit_reader.count() == old(state).bit_reader.count() as int
                - old(state).bit_reader.count() as int % 8 + 8 * result.4
            && bits::buffered_bits(final(state).bit_reader.word(), final(state).bit_reader.count())
                + bits::input_bits(final(state).bit_reader.source())
                == (bits::buffered_bits(old(state).bit_reader.word(), old(state).bit_reader.count())
                    + bits::input_bits(crate::reader_input::bytes(len, start@, permission@)))
                    .skip(old(state).bit_reader.count() as int % 8)
            && result.5 == (final(state).bit_reader.count() as i32
                | if old(state).flags.0 & 1 != 0 { 64i32 } else { 0i32 }),
        outcome@ == stored_start::StoredOutcome::NeedInput ==>
            final(state).mode == Mode::Stored && final(state).bit_reader.count() < 32
                && final(state).bit_reader.remaining() == 0
                && final(state).error_message == old(state).error_message
                && result.0 == if result.4 == 0 || flush == crate::InflateFlush::Finish {
                    crate::ReturnCode::BufError
                } else { crate::ReturnCode::Ok },
        outcome@ == stored_start::StoredOutcome::InvalidLength ==>
            final(state).mode == Mode::Bad && final(state).bit_reader.count() == 32
                && final(state).error_message == Some("invalid stored block lengths\0")
                && result.0 == crate::ReturnCode::DataError,
        match outcome@ {
            stored_start::StoredOutcome::Length(_) =>
                final(state).mode == if final(state).length == 0 {
                    if old(state).flags.0 & 1 != 0 { Mode::Done } else { Mode::TypeDo }
                } else { Mode::CopyBlock }
                    && final(state).bit_reader.count() == 0
                    && result.4 == header_input_bytes(old(state).bit_reader.count() as nat)
                        + final(state).writer.filled_spec()
                    && final(state).writer.bytes()
                        == crate::reader_input::bytes(len, start@, permission@)
                            .skip(header_input_bytes(old(state).bit_reader.count() as nat) as int)
                            .take(final(state).writer.filled_spec() as int)
                    && final(state).error_message == old(state).error_message
                    && result.5 == if final(state).length == 0 {
                        if old(state).flags.0 & 1 != 0 { 64i32 } else { 0i32 }
                    }
                        else if old(state).flags.0 & 1 != 0 { 320i32 } else { 256i32 }
                    && result.0 == if final(state).length == 0 && old(state).flags.0 & 1 != 0 { crate::ReturnCode::StreamEnd }
                        else if result.4 == 0 || flush == crate::InflateFlush::Finish {
                        crate::ReturnCode::BufError
                    } else { crate::ReturnCode::Ok },
            _ => true,
        },
{
    let ghost initial = *state;
    let ghost supplied_output = output;
    proof {
        output.storage_len();
        vstd::arithmetic::div_mod::lemma_small_mod(state.total as nat, usize::MAX as nat + 1);
    }
    let capacity = output.capacity();
    unsafe { state.prepare_call_input(ptr, len, flush, start, permission); }
    let previous = state.install_call_output(output, len, capacity);
    proof { state.bit_reader.input_frame(); }
    let ghost supplied_input = state.bit_reader.source();
    let ghost input = stored_dispatch::control_input(state);
    let ghost count = state.bit_reader.count() as nat;
    proof {
        assert(input.len() % 8 == count % 8);
        match outcome@ {
            stored_start::StoredOutcome::Length(length) => {
                let rest = supplied_input.skip(header_input_bytes(count) as int);
                assert(input.skip(count as int % 8 + 32) =~= bits::input_bits(rest));
                stored_dispatch::control_stored_step(Mode::Stored, flush, state.flags.0 & 1 != 0,
                    input, state.length as nat, capacity as nat,
                    stored_dispatch::StoredAction::Advance(Mode::CopyBlock), length as nat, bits::input_bits(rest));
                control_copy_call(rest, length as nat, capacity as nat, flush, state.flags.0 & 1 != 0);
            },
            _ => {
                stored_dispatch::control_stored_step(Mode::Stored, flush, state.flags.0 & 1 != 0,
                    input, state.length as nat, capacity as nat,
                    if outcome@ == stored_start::StoredOutcome::NeedInput { stored_dispatch::StoredAction::NeedHeader }
                        else { stored_dispatch::StoredAction::InvalidLength },
                    state.length as nat, input.skip(count as int % 8));
            },
        }
    }
    let step = state.dispatch_stored_modes(Mode::Stored);
    proof {
        state.bit_reader.input_frame();
        state.writer.storage_len();
        assert(state.writer.filled_spec() == header_output_bytes(outcome@, count, len as nat, capacity as nat));
        match outcome@ {
            stored_start::StoredOutcome::Length(_) => {
                let copied = state.writer.filled_spec() as int;
                let rest = supplied_input.skip(header_input_bytes(count) as int);
                assert(state.bit_reader.count() == 0);
                assert(state.bit_reader.remaining() == len - header_input_bytes(count) - copied);
                assert(bits::input_bits(state.writer.bytes()) =~= bits::input_bits(rest.take(copied)));
                bits_injective(state.writer.bytes(), rest.take(copied));
            },
            _ => {
                assert(state.bit_reader.count() as int == count as int - count as int % 8
                    + 8 * (len as int - state.bit_reader.remaining()));
                assert(len - state.bit_reader.remaining() <= 4);
            }
        }
        let flags = state.flags.0;
        let old_flags = initial.flags.0;
        assert(flags == old_flags) by (bit_vector)
            requires flags & !1u8 == old_flags & !1u8, (flags & 1 != 0) == (old_flags & 1 != 0);
    }
    let code = match state.finish_stored_control(step) {
        type_dispatch::TypeStep::Return(code) => code,
        type_dispatch::TypeStep::Next(_) => { assert(false); crate::ReturnCode::Ok }
    };
    let mut next_in = ptr as *mut u8;
    let mut avail_in = len as u32;
    let mut next_out = core::ptr::null_mut();
    let mut avail_out = capacity as u32;
    let mut total_out = 0;
    let (consumed, written) = stream_accounting::settle(
        &state.bit_reader, &mut state.writer, state.out_available, &mut state.total,
        &mut next_in, &mut avail_in, &mut total_in, &mut next_out, &mut avail_out, &mut total_out);
    proof {
        state.writer.storage_len();
        assert(state.writer.bytes().take(written as int) =~= state.writer.bytes());
        if written == 0 {
            assert(state.writer.contents().skip(0) =~= state.writer.contents());
            assert(supplied_output.contents().skip(0) =~= supplied_output.contents());
        }
    }
    if stream_accounting::window_update_required(state.window.size(), state.mode, flush, written) {
        state.append_output_history(written);
    }
    let data_type = state.decoding_state();
    proof {
        let count = state.bit_reader.count() as i32;
        let last = if state.flags.0 & 1 != 0 { 64i32 } else { 0i32 };
        if state.mode == Mode::CopyBlock {
            assert((0i32 | last | 256i32) == if last == 64 { 320i32 } else { 256i32 })
                by (bit_vector) requires last == 0 || last == 64;
        } else if state.mode == Mode::Done || state.mode == Mode::TypeDo {
            assert((0i32 | last | 0i32) == last) by (bit_vector);
        } else {
            assert(((count | last) | 0i32) == (count | last)) by (bit_vector);
        }
    }
    let code = stream_accounting::finish_code(code, flush, consumed, written);
    (code, previous, total_in, total_out, consumed, data_type)
}

proof fn control_copy_call(
    source: Seq<u8>, length: nat, capacity: nat, flush: crate::InflateFlush, last: bool,
)
    requires source.len() < length || capacity < length
        || (last || source.len() == length)
            && matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
    ensures {
        let copied = vstd::math::min(length as int,
            vstd::math::min(source.len() as int, capacity as int)) as nat;
        stored_dispatch::control_run(Mode::CopyBlock, flush, last, bits::input_bits(source), length, capacity)
            == stored_dispatch::with_output(bits::input_bits(source.take(copied as int)),
                stored_dispatch::control_exit(
                    if copied == length && last { type_dispatch::TypeStep::Next(Mode::Check) }
                        else { type_dispatch::TypeStep::Return(crate::ReturnCode::Ok) },
                    if copied == length { Mode::TypeDo } else { Mode::CopyBlock },
                    last, (length - copied) as nat, bits::input_bits(source.skip(copied as int))))
    },
{
    let copied = vstd::math::min(length as int,
        vstd::math::min(source.len() as int, capacity as int)) as nat;
    assert(bits::input_bits(source).take(8 * copied as int)
        =~= bits::input_bits(source.take(copied as int)));
    assert(bits::input_bits(source).skip(8 * copied as int)
        =~= bits::input_bits(source.skip(copied as int)));
    let rest = bits::input_bits(source.skip(copied as int));
    assert(rest.skip(0) =~= rest);
    if copied == length && !last {
        assert(rest =~= Seq::<bool>::empty());
    }
    stored_dispatch::control_stored_step(Mode::CopyBlock, flush, last, bits::input_bits(source),
        length, capacity, if copied == length { stored_dispatch::StoredAction::Advance(Mode::Type) }
            else { stored_dispatch::StoredAction::Yield }, (length - copied) as nat, rest);
    if copied == length {
        stored_dispatch::control_type_step(flush, last, rest, 0, (capacity - copied) as nat);
        stored_dispatch::control_tag_step(flush, last, rest, 0, (capacity - copied) as nat,
            if last { type_dispatch::TypeAction::Advance { next: Mode::Check, last: true } }
                else { type_dispatch::TypeAction::NeedHeader }, last, rest);
    }
}

fn supplied_copy_call<'a>(
    state: &mut State<'a>, ptr: *const u8, len: usize, start: Ghost<nat>,
    permission: Tracked<Option<&'a PointsToSlice<u8>>>, output: Writer<'a>,
    flush: crate::InflateFlush, mut total_in: core::ffi::c_ulong,
) -> (result: (crate::ReturnCode, Writer<'a>, core::ffi::c_ulong, core::ffi::c_ulong, usize, i32))
    requires
        old(state).mode == Mode::CopyBlock, old(state).wrap == 0, old(state).writer.valid(),
        old(state).window.valid(), old(state).window.ring_valid(), old(state).window.storage_initialized(),
        old(state).window.capacity_spec() == 0 || old(state).window.capacity_spec() >= 64,
        old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0,
        crate::reader_input::readable(ptr, len, start@, permission@), len <= u32::MAX,
        output.valid(), output.filled_spec() == 0, output.capacity_spec() <= u32::MAX,
        len < old(state).length || output.capacity_spec() < old(state).length
            || (old(state).flags.0 & 1 != 0 || len == old(state).length)
                && matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
    ensures
        result.1 == old(state).writer, result.1.valid(),
        result.4 == vstd::math::min(old(state).length as int,
            vstd::math::min(len as int, output.capacity_spec() as int)),
        final(state).length == old(state).length - result.4,
        final(state).mode == if final(state).length == 0 {
            if old(state).flags.0 & 1 != 0 { Mode::Done } else { Mode::TypeDo }
        } else { Mode::CopyBlock },
        final(state).flush == flush,
        final(state).flags.0 == old(state).flags.0, final(state).wrap == old(state).wrap,
        final(state).error_message == old(state).error_message,
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.count() == 0, final(state).bit_reader.remaining() == len - result.4,
        final(state).bit_reader.source()
            == crate::reader_input::bytes(len, start@, permission@).skip(result.4 as int),
        final(state).writer.valid(), final(state).writer.filled_spec() == result.4,
        final(state).writer.pointer_spec() == output.pointer_spec(),
        final(state).writer.capacity_spec() == output.capacity_spec(),
        final(state).writer.released() == output.released(),
        final(state).writer.bytes()
            == crate::reader_input::bytes(len, start@, permission@).take(result.4 as int),
        final(state).writer.contents().skip(result.4 as int) == output.contents().skip(result.4 as int),
        result.2 as nat == (total_in as nat + result.4 as nat) % (core::ffi::c_ulong::MAX as nat + 1),
        final(state).total as nat == (old(state).total as nat + result.4 as nat) % (usize::MAX as nat + 1),
        result.3 as nat == final(state).total as nat % (core::ffi::c_ulong::MAX as nat + 1),
        result.0 == if final(state).length == 0 && old(state).flags.0 & 1 != 0 {
            crate::ReturnCode::StreamEnd
        } else if result.4 == 0 || flush == crate::InflateFlush::Finish {
            crate::ReturnCode::BufError
        } else { crate::ReturnCode::Ok },
        result.5 == (if final(state).length == 0 {
            if old(state).flags.0 & 1 != 0 { 64i32 } else { 0i32 }
        }
            else if old(state).flags.0 & 1 != 0 { 320i32 } else { 256i32 }),
        final(state).checksum == old(state).checksum,
        final(state).window.valid(), final(state).window.ring_valid(), final(state).window.storage_initialized(),
        final(state).window.capacity_spec() == old(state).window.capacity_spec(),
        final(state).window.size_spec() == old(state).window.size_spec(),
        final(state).window.pointer_spec() == old(state).window.pointer_spec(),
        final(state).window.released() == old(state).window.released(),
        final(state).window.owns_storage() == old(state).window.owns_storage(),
        final(state).window.contents().skip(final(state).window.size_spec() as int)
            == old(state).window.contents().skip(old(state).window.size_spec() as int),
        old(state).window.size_spec() == 0 && result.4 == 0 ==> final(state).window == old(state).window,
        old(state).window.size_spec() != 0 || result.4 != 0 ==>
            final(state).window.have_spec() == if result.4 >= old(state).window.size_spec() - old(state).window.have_spec() {
                old(state).window.size_spec()
            } else { (old(state).window.have_spec() + result.4) as usize },
        old(state).window.size_spec() != 0 || result.4 != 0 ==>
            final(state).window.history() == (old(state).window.history()
                + crate::reader_input::bytes(len, start@, permission@).take(result.4 as int))
                .skip(old(state).window.have_spec() as int + result.4 as int - final(state).window.have_spec()),
{
    proof {
        output.storage_len();
        assert(output.bytes() =~= Seq::<u8>::empty());
    }
    let capacity = output.capacity();
    unsafe { state.prepare_call_input(ptr, len, flush, start, permission); }
    let previous = state.install_call_output(output, len, capacity);
    let ghost before = *state;
    let ghost source = state.bit_reader.source();
    let ghost copied = vstd::math::min(state.length as int,
        vstd::math::min(len as int, capacity as int)) as nat;
    proof {
        state.bit_reader.input_frame();
        assert(source.len() == len && copied <= len);
        assert(stored_dispatch::control_input(state) =~= bits::input_bits(source));
        control_copy_call(source, state.length as nat, capacity as nat, flush, state.flags.0 & 1 != 0);
    }
    let step = state.dispatch_stored_modes(Mode::CopyBlock);
    proof {
        state.bit_reader.input_frame();
        state.writer.storage_len();
        assert(state.bit_reader.count() == 0);
        assert(stored_dispatch::control_input(state) == bits::input_bits(source.skip(copied as int)));
        assert(stored_dispatch::control_input(state).len() == 8 * state.bit_reader.remaining());
        assert(bits::input_bits(source.skip(copied as int)).len() == 8 * (len - copied));
        assert(state.bit_reader.remaining() == len - copied);
        assert(state.writer.filled_spec() == copied);
        assert(bits::input_bits(state.writer.bytes()) =~= bits::input_bits(source.take(copied as int)));
        bits_injective(state.writer.bytes(), source.take(copied as int));
        let flags = state.flags.0;
        let old_flags = before.flags.0;
        assert(flags == old_flags) by (bit_vector)
            requires flags & !1u8 == old_flags & !1u8, (flags & 1 != 0) == (old_flags & 1 != 0);
    }
    let code = match state.finish_stored_control(step) {
        type_dispatch::TypeStep::Return(code) => code,
        type_dispatch::TypeStep::Next(_) => { assert(false); crate::ReturnCode::Ok }
    };
    let mut next_in = ptr as *mut u8;
    let mut avail_in = len as u32;
    let mut next_out = core::ptr::null_mut();
    let mut avail_out = capacity as u32;
    let mut total_out = 0;
    let (consumed, written) = stream_accounting::settle(
        &state.bit_reader, &mut state.writer, state.out_available, &mut state.total,
        &mut next_in, &mut avail_in, &mut total_in, &mut next_out, &mut avail_out, &mut total_out);
    proof {
        state.writer.storage_len();
        assert(state.writer.bytes().take(written as int) =~= state.writer.bytes());
    }
    if stream_accounting::window_update_required(state.window.size(), state.mode, state.flush, written) {
        state.append_output_history(written);
    }
    let data_type = state.decoding_state();
    proof {
        let last = if state.flags.0 & 1 != 0 { 64i32 } else { 0i32 };
        if state.length == 0 {
            assert((0i32 | last | 0i32) == last) by (bit_vector);
        } else {
            assert((0i32 | last | 256i32) == if last == 64 { 320i32 } else { 256i32 })
                by (bit_vector) requires last == 0 || last == 64;
        }
    }
    let code = stream_accounting::finish_code(code, flush, consumed, written);
    (code, previous, total_in, total_out, consumed, data_type)
}

fn copy_and_settle_state(
    state: &mut State<'_>, mut total_in: core::ffi::c_ulong,
) -> (result: (bool, usize, usize, core::ffi::c_ulong, core::ffi::c_ulong))
    requires
        old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0, old(state).bit_reader.consumed() == 0,
        old(state).bit_reader.remaining() <= u32::MAX,
        old(state).writer.valid(), old(state).writer.capacity_spec() <= u32::MAX,
        old(state).out_available
            == old(state).writer.capacity_spec() - old(state).writer.filled_spec(),
    ensures
        result.0 == (final(state).length == 0),
        result.1 == old(state).length - final(state).length, result.2 == result.1,
        result.1 == vstd::math::min(old(state).length as int,
            vstd::math::min(old(state).bit_reader.remaining() as int, old(state).out_available as int)),
        result.3 as nat == (total_in as nat + result.1 as nat) % (core::ffi::c_ulong::MAX as nat + 1),
        final(state).total as nat == (old(state).total as nat + result.2 as nat) % (usize::MAX as nat + 1),
        result.4 as nat == final(state).total as nat % (core::ffi::c_ulong::MAX as nat + 1),
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.count() == 0,
        final(state).bit_reader.remaining() == old(state).bit_reader.remaining() - result.1,
        final(state).bit_reader.source() == old(state).bit_reader.source().skip(result.1 as int),
        final(state).writer.valid(),
        final(state).writer.pointer_spec() == old(state).writer.pointer_spec(),
        final(state).writer.capacity_spec() == old(state).writer.capacity_spec(),
        final(state).writer.released() == old(state).writer.released(),
        final(state).writer.filled_spec() == old(state).writer.filled_spec() + result.2,
        final(state).writer.bytes() == old(state).writer.bytes()
            + old(state).bit_reader.source().take(result.1 as int),
        final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
            == old(state).writer.contents().skip(final(state).writer.filled_spec() as int),
        final(state).mode == old(state).mode, final(state).flags.0 == old(state).flags.0,
        final(state).window == old(state).window, final(state).checksum == old(state).checksum,
{
    proof { state.writer.storage_len(); }
    let mut next_in = state.bit_reader.as_ptr() as *mut u8;
    let mut avail_in = 0u32;
    let mut next_out = core::ptr::null_mut();
    let mut avail_out = 0u32;
    let mut total_out = 0;
    let complete = state.copy_stored_block();
    let (consumed, written) = stream_accounting::settle(
        &state.bit_reader, &mut state.writer, state.out_available, &mut state.total,
        &mut next_in, &mut avail_in, &mut total_in, &mut next_out, &mut avail_out, &mut total_out);
    (complete, consumed, written, total_in, total_out)
}

#[verifier::spinoff_prover]
fn decode_state_frame(
    state: &mut state::State<'_>, frame: Ghost<StoredFrame>, tail: Ghost<Seq<u8>>,
) -> (last: bool)
    requires
        old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0, old(state).writer.valid(),
        old(state).flags.0 & 1 == 0,
        matches!(old(state).flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
        old(state).writer.filled_spec() + frame@.payload.len() <= old(state).writer.capacity_spec(),
        crate::stored_block_specs::body(frame@.body, frame@.payload),
        bits::input_bits(old(state).bit_reader.source())
            == bits::octet_padded(crate::block_header_specs::bits(crate::block_header::BlockType::StoredBlock, frame@.last))
                + bits::input_bits(frame@.body) + bits::input_bits(tail@),
    ensures
        last == frame@.last, final(state).same_non_stored_context(old(state)),
        final(state).flags.0 == if frame@.last { old(state).flags.0 | 1 } else { old(state).flags.0 & !1u8 },
        final(state).length == 0,
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.count() == 0, final(state).bit_reader.source() == tail@,
        final(state).bit_reader.original_input() == old(state).bit_reader.original_input(),
        final(state).bit_reader.consumed() == old(state).bit_reader.consumed() + 5 + frame@.payload.len(),
        final(state).bit_reader.pointer().addr() == old(state).bit_reader.pointer().addr() + 5 + frame@.payload.len(),
        final(state).bit_reader.remaining() == tail@.len(),
        final(state).writer.valid(),
        final(state).writer.pointer_spec() == old(state).writer.pointer_spec(),
        final(state).writer.capacity_spec() == old(state).writer.capacity_spec(),
        final(state).writer.released() == old(state).writer.released(),
        final(state).writer.filled_spec() == old(state).writer.filled_spec() + frame@.payload.len(),
        final(state).writer.bytes() == old(state).writer.bytes() + frame@.payload,
        final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
            == old(state).writer.contents().skip(final(state).writer.filled_spec() as int),
{
    let ghost initial = *state;
    proof {
        state.bit_reader.input_frame();
        state.writer.storage_len();
        let header = crate::block_header_specs::bits(crate::block_header::BlockType::StoredBlock, frame@.last);
        let suffix = Seq::new(5, |_: int| false) + bits::input_bits(frame@.body) + bits::input_bits(tail@);
        assert(bits::input_bits(state.bit_reader.source()) =~= header + suffix);
        crate::block_start_proofs::emitted(crate::block_header::BlockType::StoredBlock, frame@.last, suffix);
    }
    let last = match state.advance_block_type() {
        type_dispatch::TypeAction::Advance { next, last } => {
            assert(next == Mode::Stored);
            last
        }
        _ => { assert(false); false }
    };
    proof {
        let source = bits::buffered_bits(state.bit_reader.word(), state.bit_reader.count())
            + bits::input_bits(state.bit_reader.source());
        assert(state.bit_reader.count() == 5);
        assert(source =~= bits::input_bits(initial.bit_reader.source()).skip(3));
        assert(state.same_non_stored_context(&initial));
        assert(source.skip(5) =~= bits::input_bits(frame@.body) + bits::input_bits(tail@));
        crate::stored_start_proofs::emitted_body(frame@.body, frame@.payload);
        assert(bits::input_bits(frame@.body).len() >= 32);
        assert(bits::input_bits(frame@.body).skip(0) =~= bits::input_bits(frame@.body));
        assert(source.skip(5).take(32) =~= bits::input_bits(frame@.body).take(32));
        assert(crate::stored_start_specs::outcome(source, 5)
            == stored_start::StoredOutcome::Length(frame@.payload.len() as usize));
    }
    let action = state.advance_stored(Mode::Stored);
    assert(matches!(action, stored_dispatch::StoredAction::Advance(Mode::CopyBlock)));
    proof {
        crate::bit_proofs::input_suffix(frame@.body, 4);
        crate::encoder_symbol_proofs::input_bits_concat(frame@.payload, tail@);
        assert(bits::input_bits(state.bit_reader.source()) =~= bits::input_bits(frame@.payload + tail@));
        bits_injective(state.bit_reader.source(), frame@.payload + tail@);
        state.bit_reader.input_frame();
    }
    let action = state.advance_stored(Mode::CopyBlock);
    assert(matches!(action, stored_dispatch::StoredAction::Advance(Mode::Type)));
    proof {
        assert(state.bit_reader.source() =~= tail@);
        assert((frame@.payload + tail@).take(frame@.payload.len() as int) =~= frame@.payload);
    }
    let ghost flag = state.flags.0;
    let ghost initial_flag = initial.flags.0;
    assert((flag & 1 != 0) == last) by (bit_vector)
        requires flag == if last { initial_flag | 1 } else { initial_flag & !1u8 };
    if last {
        let action = state.advance_block_type();
        assert(matches!(action, type_dispatch::TypeAction::Advance { next: Mode::Check, last: true }));
    }
    last
}

fn decode_state_frame_prefix(
    state: &mut State<'_>, frame: Ghost<StoredFrame>, tail: Ghost<Seq<u8>>,
)
    requires
        old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0,
        old(state).bit_reader.source() == frame_bytes(frame@) + tail@,
        old(state).writer.valid(), old(state).writer.filled_spec() == 0,
        old(state).writer.capacity_spec() < frame@.payload.len(),
        old(state).flags.0 & 1 == 0,
        old(state).flush == crate::InflateFlush::Finish,
        crate::stored_block_specs::body(frame@.body, frame@.payload), frame@.last,
    ensures
        final(state).same_non_stored_context(old(state)),
        final(state).flags.0 == old(state).flags.0 | 1,
        final(state).length == frame@.payload.len() - old(state).writer.capacity_spec(),
        final(state).length > 0,
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.count() == 0,
        final(state).bit_reader.source()
            == frame@.payload.skip(old(state).writer.capacity_spec() as int) + tail@,
        final(state).bit_reader.original_input() == old(state).bit_reader.original_input(),
        final(state).bit_reader.consumed()
            == old(state).bit_reader.consumed() + 5 + old(state).writer.capacity_spec(),
        final(state).bit_reader.pointer().addr()
            == old(state).bit_reader.pointer().addr() + 5 + old(state).writer.capacity_spec(),
        final(state).bit_reader.remaining()
            == frame@.payload.len() - old(state).writer.capacity_spec() + tail@.len(),
        final(state).writer.valid(),
        final(state).writer.pointer_spec() == old(state).writer.pointer_spec(),
        final(state).writer.capacity_spec() == old(state).writer.capacity_spec(),
        final(state).writer.released() == old(state).writer.released(),
        final(state).writer.filled_spec() == old(state).writer.capacity_spec(),
        final(state).writer.bytes() == frame@.payload.take(old(state).writer.capacity_spec() as int),
{
    let ghost initial = *state;
    proof {
        state.bit_reader.input_frame();
        state.writer.storage_len();
        frame_encoding(frame@);
        crate::encoder_symbol_proofs::input_bits_concat(frame_bytes(frame@), tail@);
        let header = crate::block_header_specs::bits(crate::block_header::BlockType::StoredBlock, true);
        let suffix = Seq::new(5, |_: int| false) + bits::input_bits(frame@.body) + bits::input_bits(tail@);
        assert(bits::input_bits(state.bit_reader.source()) =~= header + suffix);
        crate::block_start_proofs::emitted(crate::block_header::BlockType::StoredBlock, true, suffix);
    }
    let action = state.advance_block_type();
    assert(matches!(action, type_dispatch::TypeAction::Advance { next: Mode::Stored, last: true }));
    proof {
        let source = bits::buffered_bits(state.bit_reader.word(), state.bit_reader.count())
            + bits::input_bits(state.bit_reader.source());
        assert(state.bit_reader.count() == 5);
        assert(source =~= bits::input_bits(initial.bit_reader.source()).skip(3));
        assert(source.skip(5) =~= bits::input_bits(frame@.body) + bits::input_bits(tail@));
        crate::stored_start_proofs::emitted_body(frame@.body, frame@.payload);
        assert(bits::input_bits(frame@.body).len() >= 32);
        assert(bits::input_bits(frame@.body).skip(0) =~= bits::input_bits(frame@.body));
        assert(source.skip(5).take(32) =~= bits::input_bits(frame@.body).take(32));
        assert(crate::stored_start_specs::outcome(source, 5)
            == stored_start::StoredOutcome::Length(frame@.payload.len() as usize));
    }
    let action = state.advance_stored(Mode::Stored);
    assert(matches!(action, stored_dispatch::StoredAction::Advance(Mode::CopyBlock)));
    proof {
        crate::bit_proofs::input_suffix(frame@.body, 4);
        crate::encoder_symbol_proofs::input_bits_concat(frame@.payload, tail@);
        assert(bits::input_bits(state.bit_reader.source()) =~= bits::input_bits(frame@.payload + tail@));
        bits_injective(state.bit_reader.source(), frame@.payload + tail@);
        state.bit_reader.input_frame();
    }
    let action = state.advance_stored(Mode::CopyBlock);
    proof {
        state.writer.storage_len();
        assert(state.length > 0);
        assert(state.bit_reader.remaining() > 0);
        assert(state.writer.filled_spec() == initial.writer.capacity_spec());
        assert((frame@.payload + tail@).take(initial.writer.capacity_spec() as int)
            =~= frame@.payload.take(initial.writer.capacity_spec() as int));
        assert(state.bit_reader.source()
            =~= frame@.payload.skip(initial.writer.capacity_spec() as int) + tail@);
    }
    assert(matches!(action, stored_dispatch::StoredAction::Yield));
}

#[cfg(target_arch = "x86")]
// RFC mapping: zlib (RFC 1950), sections 2.1 and 2.2 (ADLER32 byte order).
// Models the four ADLER32 bytes in most-significant-byte-first order.
spec fn zlib_stored_checksum_bytes(checksum: u32) -> Seq<u8> {
    seq![(checksum >> 24) as u8, (checksum >> 16) as u8, (checksum >> 8) as u8, checksum as u8]
}

#[cfg(target_arch = "x86")]
proof fn zlib_stored_checksum_wire(checksum: u32)
    ensures crate::wrapper_word_specs::identifier(
        bits::input_bits(zlib_stored_checksum_bytes(checksum))) == Some(checksum),
{
    let bytes = zlib_stored_checksum_bytes(checksum);
    crate::wrapper_word_proofs::rfc1950_identifier_stream(bytes);
    let first = (checksum >> 24) as u8;
    let second = (checksum >> 16) as u8;
    let third = (checksum >> 8) as u8;
    let fourth = checksum as u8;
    assert(first as u64 * 16777216 + second as u64 * 65536
        + third as u64 * 256 + fourth as u64 == checksum as u64) by (bit_vector)
        requires first == (checksum >> 24) as u8, second == (checksum >> 16) as u8,
            third == (checksum >> 8) as u8, fourth == checksum as u8;
}

#[cfg(target_arch = "x86")]
proof fn zlib_stored_header_word(word: u64)
    requires bits::cached_suffix(word, 16, Seq::empty()),
        bits::buffered_bits(word, 16) == bits::input_bits(seq![0x78u8, 0x01u8]),
    ensures word == 0x0178,
{
    reveal(bits::cached_suffix);
    let header = seq![0x78u8, 0x01u8];
    assert forall|index: int| 0 <= index < 64 implies
        #[trigger] bits::buffered_bits(word, 64)[index]
            == bits::buffered_bits(0x0178, 64)[index] by {
        let position = index as u64;
        if index < 16 {
            let octet = if index < 8 { 0x78u64 } else { 1u64 };
            assert(header[index / 8] as u64 == octet);
            assert(((0x0178u64 >> position) & 1) == ((octet >> (position % 8)) & 1))
                by (bit_vector) requires position < 16,
                    octet == if position < 8 { 0x78u64 } else { 1u64 };
            assert(bits::buffered_bits(word, 16)[index] == bits::input_bits(header)[index]);
            assert((index % 8) as u64 == position % 8);
        } else {
            assert(!bits::word_bit(word, index as nat));
            assert((0x0178u64 >> position) & 1 == 0) by (bit_vector) requires 16 <= position < 64;
        }
    }
    assert forall|index: u64| index < 64 implies
        #[trigger] ((word >> index) & 1) == ((0x0178u64 >> index) & 1) by {
        assert(bits::buffered_bits(word, 64)[index as int] == bits::buffered_bits(0x0178, 64)[index as int]);
        assert(bits::word_bit(word, index as nat) == bits::word_bit(0x0178, index as nat));
        assert(((word >> index) & 1) == ((0x0178u64 >> index) & 1)) by (bit_vector)
            requires (((word >> index) & 1) == 1) == (((0x0178u64 >> index) & 1) == 1);
    }
    assert(word == 0x0178) by (bit_vector)
        requires forall|index: u64| index < 64 ==>
            #[trigger] ((word >> index) & 1) == ((0x0178u64 >> index) & 1);
}

#[cfg(target_arch = "x86")]
// RFC mapping: zlib (RFC 1950), sections 2.2 and 2.3 (header and ADLER32); DEFLATE (RFC 1951),
// sections 3.2.3 and 3.2.4 (final stored block).
// Constructs the scoped 0x78/0x01 zlib header, one stored frame, and the supplied ADLER32 trailer.
spec fn zlib_stored_wire(frame: StoredFrame, checksum: u32) -> Seq<u8> {
    seq![0x78u8, 0x01u8] + frame_bytes(frame)
        + zlib_stored_checksum_bytes(checksum)
}

#[cfg(target_arch = "x86")]
fn zlib_stored_payload(
    state: &mut State<'_>, frame: Ghost<StoredFrame>, tail: Ghost<Seq<u8>>,
)
    requires
        crate::stored_block_specs::body(frame@.body, frame@.payload), frame@.last,
        old(state).mode == Mode::Head, old(state).wrap == 5, old(state).wbits == 15,
        old(state).flags.0 & 1 == 0, old(state).error_message.is_none(),
        old(state).flush == crate::InflateFlush::Finish,
        old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0,
        old(state).bit_reader.source() == seq![0x78u8, 0x01u8] + frame_bytes(frame@) + tail@,
        old(state).writer.valid(), old(state).writer.filled_spec() == 0,
        frame@.payload.len() <= old(state).writer.capacity_spec(),
    ensures
        final(state).same_control_payload(&State {
            bit_reader: final(state).bit_reader, writer: final(state).writer,
            flags: final(state).flags, length: 0, dmax: 32768, gzip_flags: 0,
            checksum: 1, ..*old(state)
        }),
        final(state).mode == Mode::Check, final(state).error_message.is_none(),
        final(state).flags.0 == old(state).flags.0 | 1,
        final(state).length == 0, final(state).dmax == 32768,
        final(state).gzip_flags == 0, final(state).checksum == 1,
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.count() == 0,
        final(state).bit_reader.original_input() == old(state).bit_reader.original_input(),
        final(state).bit_reader.consumed() == old(state).bit_reader.consumed() + 7 + frame@.payload.len(),
        final(state).bit_reader.pointer().addr()
            == old(state).bit_reader.pointer().addr() + 7 + frame@.payload.len(),
        final(state).bit_reader.remaining() == tail@.len(), final(state).bit_reader.source() == tail@,
        final(state).writer.valid(), final(state).writer.bytes() == frame@.payload,
        final(state).writer.filled_spec() == frame@.payload.len(),
        final(state).writer.pointer_spec() == old(state).writer.pointer_spec(),
        final(state).writer.capacity_spec() == old(state).writer.capacity_spec(),
        final(state).writer.released() == old(state).writer.released(),
        final(state).writer.contents().skip(frame@.payload.len() as int)
            == old(state).writer.contents().skip(frame@.payload.len() as int),
{
    let ghost initial = *state;
    proof {
        state.bit_reader.input_frame();
        state.writer.storage_len();
        frame_encoding(frame@);
    }
    let header = state.bit_reader.need_bits(16);
    assert(header.is_ok());
    proof {
        assert(initial.bit_reader.source().take(2) =~= seq![0x78u8, 0x01u8]);
        assert(bits::input_bits(initial.bit_reader.source()).take(16)
            =~= bits::input_bits(seq![0x78u8, 0x01u8]));
        assert(bits::buffered_bits(initial.bit_reader.word(), 0) =~= Seq::<bool>::empty());
        zlib_stored_header_word(state.bit_reader.word());
        crate::zlib_header_proofs::rfc1950(0x78, 0x01, 15, true);
        assert(5u8 & 1 != 0) by (bit_vector);
    }
    let dictionary = state.start_zlib_header();
    assert(dictionary == Ok(false));
    assert(1usize << 15u8 == 32768usize) by (bit_vector);
    assert(state.dmax == 32768 && state.gzip_flags == 0 && state.checksum == 1);
    assert(state.same_non_stored_control_context(&State {
        dmax: 32768, gzip_flags: 0, checksum: 1, ..initial
    }));
    let _ = state.publish_dispatch(Mode::TypeDo, crate::ReturnCode::Ok);
    proof {
        assert(state.bit_reader.source() =~= frame_bytes(frame@) + tail@);
        crate::encoder_symbol_proofs::input_bits_concat(frame_bytes(frame@), tail@);
    }
    let last = decode_state_frame(state, frame, tail);
    assert(last);
    let _ = state.publish_dispatch(Mode::Check, crate::ReturnCode::Ok);
    assert(state.writer.bytes() =~= frame@.payload);
    assert(state.wbits == initial.wbits);
    assert(state.same_non_stored_control_context(&State {
        dmax: 32768, gzip_flags: 0, checksum: 1, ..initial
    }));
}

#[cfg(target_arch = "x86")]
fn zlib_stored_output_prefix(
    state: &mut State<'_>, frame: Ghost<StoredFrame>, tail: Ghost<Seq<u8>>,
)
    requires
        crate::stored_block_specs::body(frame@.body, frame@.payload), frame@.last,
        old(state).mode == Mode::Head, old(state).wrap == 5, old(state).wbits == 15,
        old(state).flags.0 & 1 == 0, old(state).error_message.is_none(),
        old(state).flush == crate::InflateFlush::Finish,
        old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0,
        old(state).bit_reader.source() == seq![0x78u8, 0x01u8] + frame_bytes(frame@) + tail@,
        old(state).writer.valid(), old(state).writer.filled_spec() == 0,
        old(state).writer.capacity_spec() < frame@.payload.len(),
    ensures
        final(state).same_control_payload(&State {
            bit_reader: final(state).bit_reader, writer: final(state).writer,
            flags: final(state).flags, length: final(state).length, dmax: 32768,
            gzip_flags: 0, checksum: 1, ..*old(state)
        }),
        final(state).mode == Mode::CopyBlock, final(state).error_message.is_none(),
        final(state).flags.0 == old(state).flags.0 | 1,
        final(state).length == frame@.payload.len() - old(state).writer.capacity_spec(),
        final(state).length > 0, final(state).dmax == 32768,
        final(state).gzip_flags == 0, final(state).checksum == 1,
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.count() == 0,
        final(state).bit_reader.original_input() == old(state).bit_reader.original_input(),
        final(state).bit_reader.consumed()
            == old(state).bit_reader.consumed() + 7 + old(state).writer.capacity_spec(),
        final(state).bit_reader.pointer().addr()
            == old(state).bit_reader.pointer().addr() + 7 + old(state).writer.capacity_spec(),
        final(state).bit_reader.remaining()
            == frame@.payload.len() - old(state).writer.capacity_spec() + tail@.len(),
        final(state).bit_reader.source()
            == frame@.payload.skip(old(state).writer.capacity_spec() as int) + tail@,
        final(state).writer.valid(),
        final(state).writer.bytes() == frame@.payload.take(old(state).writer.capacity_spec() as int),
        final(state).writer.filled_spec() == old(state).writer.capacity_spec(),
        final(state).writer.pointer_spec() == old(state).writer.pointer_spec(),
        final(state).writer.capacity_spec() == old(state).writer.capacity_spec(),
        final(state).writer.released() == old(state).writer.released(),
{
    let ghost initial = *state;
    proof {
        state.bit_reader.input_frame();
        state.writer.storage_len();
        frame_encoding(frame@);
    }
    let header = state.bit_reader.need_bits(16);
    assert(header.is_ok());
    proof {
        assert(initial.bit_reader.source().take(2) =~= seq![0x78u8, 0x01u8]);
        assert(bits::input_bits(initial.bit_reader.source()).take(16)
            =~= bits::input_bits(seq![0x78u8, 0x01u8]));
        assert(bits::buffered_bits(initial.bit_reader.word(), 0) =~= Seq::<bool>::empty());
        zlib_stored_header_word(state.bit_reader.word());
        crate::zlib_header_proofs::rfc1950(0x78, 0x01, 15, true);
        assert(5u8 & 1 != 0) by (bit_vector);
    }
    let dictionary = state.start_zlib_header();
    assert(dictionary == Ok(false));
    assert(1usize << 15u8 == 32768usize) by (bit_vector);
    assert(state.dmax == 32768 && state.gzip_flags == 0 && state.checksum == 1);
    assert(state.same_non_stored_control_context(&State {
        dmax: 32768, gzip_flags: 0, checksum: 1, ..initial
    }));
    let _ = state.publish_dispatch(Mode::TypeDo, crate::ReturnCode::Ok);
    proof {
        assert(state.bit_reader.source() =~= frame_bytes(frame@) + tail@);
    }
    decode_state_frame_prefix(state, frame, tail);
    let _ = state.publish_dispatch(Mode::CopyBlock, crate::ReturnCode::Ok);
    assert(state.same_non_stored_control_context(&State {
        dmax: 32768, gzip_flags: 0, checksum: 1, ..initial
    }));
}

#[cfg(target_arch = "x86")]
fn zlib_stored_typed_output_prefix(
    stream: &mut stream::InflateStreamView<'_, '_>, frame: Ghost<StoredFrame>, tail: Ghost<Seq<u8>>,
) -> (result: crate::ReturnCode)
    requires
        crate::stored_block_specs::body(frame@.body, frame@.payload), frame@.last,
        old(stream).next_in.addr() != 0, old(stream).next_out.addr() != 0,
        old(stream).next_in == old(stream).state.bit_reader.pointer() as *mut u8,
        old(stream).avail_in == old(stream).state.bit_reader.remaining(),
        old(stream).next_out == old(stream).state.writer.pointer_spec() as *mut u8,
        old(stream).avail_out == old(stream).state.writer.capacity_spec(),
        old(stream).total_in == 0, old(stream).total_out == 0, old(stream).state.total == 0,
        old(stream).state.mode == Mode::Head, old(stream).state.wrap == 5,
        old(stream).state.wbits == 15, old(stream).state.flags.0 & 1 == 0,
        old(stream).state.error_message.is_none(), old(stream).state.flush == crate::InflateFlush::Finish,
        old(stream).state.bit_reader.cache_valid(), old(stream).state.bit_reader.clean_cache(),
        old(stream).state.bit_reader.count() == 0, old(stream).state.bit_reader.consumed() == 0,
        old(stream).state.bit_reader.source() == seq![0x78u8, 0x01u8] + frame_bytes(frame@) + tail@,
        old(stream).state.bit_reader.remaining() <= u32::MAX,
        old(stream).state.writer.valid(), old(stream).state.writer.filled_spec() == 0,
        old(stream).state.writer.capacity_spec() < frame@.payload.len(),
        old(stream).state.out_available == old(stream).state.writer.capacity_spec(),
        old(stream).state.window.valid(), old(stream).state.window.ring_valid(),
        old(stream).state.window.storage_initialized(),
        old(stream).state.window.have_spec() == 0, old(stream).state.window.next_spec() == 0,
    ensures
        result == crate::ReturnCode::BufError, final(stream).state.mode == Mode::CopyBlock,
        final(stream).state.error_message.is_none(), final(stream).state.gzip_flags == 0,
        final(stream).state.wrap == 5, final(stream).state.wbits == 15,
        final(stream).state.flags.0 == old(stream).state.flags.0 | 1,
        final(stream).state.flush == crate::InflateFlush::Finish,
        final(stream).state.length == frame@.payload.len() - old(stream).avail_out,
        final(stream).state.length > 0,
        final(stream).state.out_available == old(stream).avail_out,
        final(stream).total_in == 7 + old(stream).avail_out,
        final(stream).total_out == old(stream).avail_out,
        final(stream).state.total == old(stream).avail_out,
        final(stream).adler as int == crate::specs::checksum(frame@.payload.take(old(stream).avail_out as int)),
        final(stream).state.checksum as int == crate::specs::checksum(frame@.payload.take(old(stream).avail_out as int)),
        final(stream).avail_in == frame@.payload.len() - old(stream).avail_out + tail@.len(),
        final(stream).avail_out == 0, final(stream).data_type == 320,
        final(stream).next_in == final(stream).state.bit_reader.pointer() as *mut u8,
        final(stream).next_in.addr() == old(stream).next_in.addr() + 7 + old(stream).avail_out,
        final(stream).next_out.addr() == old(stream).next_out.addr() + old(stream).avail_out,
        final(stream).next_out@.provenance == old(stream).next_out@.provenance,
        final(stream).msg == old(stream).msg, final(stream).alloc == old(stream).alloc,
        final(stream).reserved == old(stream).reserved,
        mut_ref_future(old(stream).state) == mut_ref_future(final(stream).state),
        final(stream).state.writer.valid(),
        final(stream).state.writer.bytes() == frame@.payload.take(old(stream).avail_out as int),
        final(stream).state.writer.filled_spec() == old(stream).avail_out,
        final(stream).state.writer.pointer_spec() == old(stream).state.writer.pointer_spec(),
        final(stream).state.writer.capacity_spec() == old(stream).state.writer.capacity_spec(),
        final(stream).state.writer.released() == old(stream).state.writer.released(),
        final(stream).state.bit_reader.cache_valid(), final(stream).state.bit_reader.clean_cache(),
        final(stream).state.bit_reader.count() == 0,
        final(stream).state.bit_reader.original_input() == old(stream).state.bit_reader.original_input(),
        final(stream).state.bit_reader.consumed() == 7 + old(stream).avail_out,
        final(stream).state.bit_reader.remaining() == frame@.payload.len() - old(stream).avail_out + tail@.len(),
        final(stream).state.bit_reader.source() == frame@.payload.skip(old(stream).avail_out as int) + tail@,
        final(stream).state.window.valid(), final(stream).state.window.ring_valid(),
        final(stream).state.window.storage_initialized(),
        final(stream).state.window.capacity_spec() == old(stream).state.window.capacity_spec(),
        final(stream).state.window.pointer_spec() == old(stream).state.window.pointer_spec(),
        final(stream).state.window.size_spec() == old(stream).state.window.size_spec(),
        final(stream).state.window.have_spec()
            == if old(stream).avail_out >= old(stream).state.window.size_spec() {
                old(stream).state.window.size_spec()
            } else { old(stream).avail_out as usize },
        final(stream).state.window.next_spec()
            == if old(stream).avail_out >= old(stream).state.window.size_spec() { 0 }
                else { old(stream).avail_out as usize },
        final(stream).state.window.history()
            == frame@.payload.take(old(stream).avail_out as int).skip(
                old(stream).avail_out as int - final(stream).state.window.have_spec()),
        final(stream).state.window.released() == old(stream).state.window.released(),
        final(stream).state.window.owns_storage() == old(stream).state.window.owns_storage(),
        final(stream).state.window.contents().skip(final(stream).state.window.size_spec() as int)
            == old(stream).state.window.contents().skip(old(stream).state.window.size_spec() as int),
        final(stream).state.allocation_start == old(stream).state.allocation_start,
        final(stream).state.total_allocation_size == old(stream).state.total_allocation_size,
{
    let ghost initial = *stream;
    let ghost prefix = frame@.payload.take(stream.avail_out as int);
    let entry = stream.entry_pointers_valid();
    assert(entry);
    proof {
        stream.state.bit_reader.input_frame();
        stream.state.writer.storage_len();
        stream.state.window.history_frame();
        frame_encoding(frame@);
        crate::proofs::scalar_concatenation(1, prefix, Seq::empty());
        assert(crate::specs::scalar_update(1, prefix) == crate::specs::checksum(prefix)) by {
            assert((1u32 & 0xffff) == 1 && ((1u32 >> 16) & 0xffff) == 0) by (bit_vector);
            if prefix.len() == 0 { assert(prefix =~= Seq::<u8>::empty()); }
        }
    }
    zlib_stored_output_prefix(&mut stream.state, frame, tail);
    assert(stream.state.writer.bytes() =~= prefix);
    let ghost before_settlement = *stream;
    let (consumed, written) = stream.settle_adler_output();
    proof {
        assert(consumed == 7 + initial.avail_out && written == initial.avail_out);
        assert(before_settlement.state.writer.bytes().take(written as int) =~= prefix);
        assert(5u8 & 4 != 0) by (bit_vector);
        vstd::arithmetic::div_mod::lemma_small_mod(7 + initial.avail_out as nat, core::ffi::c_ulong::MAX as nat + 1);
        vstd::arithmetic::div_mod::lemma_small_mod(initial.avail_out as nat, usize::MAX as nat + 1);
        vstd::arithmetic::div_mod::lemma_small_mod(initial.avail_out as nat, core::ffi::c_ulong::MAX as nat + 1);
        if initial.state.window.size_spec() == 0 && written == 0 {
            assert(prefix =~= Seq::<u8>::empty());
            assert(crate::specs::checksum(prefix) == 1);
        } else if written < initial.state.window.size_spec() {
            vstd::arithmetic::div_mod::lemma_small_mod(written as nat, initial.state.window.size_spec() as nat);
        }
        assert(stream.state.checksum as int == crate::specs::checksum(prefix));
        let flags = stream.state.flags.0;
        let initial_flags = initial.state.flags.0;
        assert(flags & 1 != 0) by (bit_vector) requires flags == initial_flags | 1;
    }
    let prefix_code = stream.finish_status(crate::ReturnCode::Ok, crate::InflateFlush::Finish, consumed, written);
    assert((0i32 | 64i32 | 256i32) == 320i32) by (bit_vector);
    prefix_code
}

#[cfg(target_arch = "x86")]
fn resume_zlib_stored_output<'storage>(
    stream: &mut stream::InflateStreamView<'_, 'storage>,
    ptr: *const u8, len: usize, start: Ghost<nat>,
    permission: Tracked<Option<&'storage PointsToSlice<u8>>>, mut output: Writer<'storage>,
    frame: Ghost<StoredFrame>, offered: Ghost<nat>, checksum: Ghost<u32>, tail: Ghost<Seq<u8>>,
) -> (result: (Writer<'storage>, crate::ReturnCode))
    requires
        crate::stored_block_specs::body(frame@.body, frame@.payload), frame@.last,
        offered@ < frame@.payload.len(),
        ptr.addr() != 0, output.pointer_spec().addr() != 0,
        old(stream).next_in == ptr as *mut u8, old(stream).avail_in == len,
        crate::reader_input::readable(ptr, len, start@, permission@), len <= u32::MAX,
        crate::reader_input::bytes(len, start@, permission@)
            == frame@.payload.skip(offered@ as int) + zlib_stored_checksum_bytes(checksum@) + tail@,
        old(stream).total_in == 7 + offered@, old(stream).total_out == offered@,
        old(stream).state.total == offered@,
        old(stream).state.mode == Mode::CopyBlock, old(stream).state.wrap == 5,
        old(stream).state.gzip_flags == 0, old(stream).state.flags.0 & 1 != 0,
        old(stream).state.error_message.is_none(),
        old(stream).state.length == frame@.payload.len() - offered@,
        old(stream).state.checksum as int == crate::specs::checksum(frame@.payload.take(offered@ as int)),
        old(stream).state.bit_reader.cache_valid(), old(stream).state.bit_reader.clean_cache(),
        old(stream).state.bit_reader.count() == 0,
        old(stream).state.writer.valid(),
        output.valid(), output.filled_spec() == 0,
        frame@.payload.len() - offered@ <= output.capacity_spec() <= u32::MAX,
        old(stream).state.window.valid(), old(stream).state.window.ring_valid(),
        old(stream).state.window.storage_initialized(),
    ensures
        result.0 == old(stream).state.writer, result.0.valid(),
        result.1 == if checksum@ as int == crate::specs::checksum(frame@.payload) {
            crate::ReturnCode::StreamEnd
        } else { crate::ReturnCode::DataError },
        final(stream).state.mode == if checksum@ as int == crate::specs::checksum(frame@.payload) {
            Mode::Done
        } else { Mode::Bad },
        final(stream).state.error_message == if checksum@ as int == crate::specs::checksum(frame@.payload) {
            None
        } else { Some("incorrect data check\0") },
        final(stream).total_in == 11 + frame@.payload.len(),
        final(stream).total_out == frame@.payload.len(), final(stream).state.total == frame@.payload.len(),
        final(stream).adler as int == crate::specs::checksum(frame@.payload),
        final(stream).state.checksum as int == crate::specs::checksum(frame@.payload),
        final(stream).avail_in == tail@.len(),
        final(stream).avail_out == output.capacity_spec() - (frame@.payload.len() - offered@),
        final(stream).data_type == if checksum@ as int == crate::specs::checksum(frame@.payload) { 64i32 } else { 96i32 },
        final(stream).next_in.addr() == ptr.addr() + frame@.payload.len() - offered@ + 4,
        final(stream).next_out.addr() == output.pointer_spec().addr() + frame@.payload.len() - offered@,
        final(stream).next_out@.provenance == output.pointer_spec()@.provenance,
        final(stream).msg == old(stream).msg, final(stream).alloc == old(stream).alloc,
        final(stream).reserved == old(stream).reserved,
        mut_ref_future(old(stream).state) == mut_ref_future(final(stream).state),
        final(stream).state.writer.valid(),
        final(stream).state.writer.bytes() == frame@.payload.skip(offered@ as int),
        final(stream).state.writer.filled_spec() == frame@.payload.len() - offered@,
        final(stream).state.writer.pointer_spec() == output.pointer_spec(),
        final(stream).state.writer.capacity_spec() == output.capacity_spec(),
        final(stream).state.writer.released() == output.released(),
        final(stream).state.writer.contents().skip((frame@.payload.len() - offered@) as int)
            == output.contents().skip((frame@.payload.len() - offered@) as int),
        final(stream).state.bit_reader.cache_valid(), final(stream).state.bit_reader.clean_cache(),
        final(stream).state.bit_reader.remaining() == tail@.len(), final(stream).state.bit_reader.source() == tail@,
        final(stream).state.bit_reader.consumed() == frame@.payload.len() - offered@ + 4,
        final(stream).state.window.valid(), final(stream).state.window.ring_valid(),
        final(stream).state.window.storage_initialized(),
        final(stream).state.window.capacity_spec() == old(stream).state.window.capacity_spec(),
        final(stream).state.window.pointer_spec() == old(stream).state.window.pointer_spec(),
        final(stream).state.window.size_spec() == old(stream).state.window.size_spec(),
        final(stream).state.window.have_spec() == old(stream).state.window.have_spec(),
        final(stream).state.window.next_spec()
            == if old(stream).state.window.size_spec() == 0 { old(stream).state.window.next_spec() }
                else { old(stream).state.window.next_spec() % old(stream).state.window.size_spec() },
        final(stream).state.window.history() == old(stream).state.window.history(),
        final(stream).state.window.released() == old(stream).state.window.released(),
        final(stream).state.window.owns_storage() == old(stream).state.window.owns_storage(),
        final(stream).state.window.contents().skip(final(stream).state.window.size_spec() as int)
            == old(stream).state.window.contents().skip(old(stream).state.window.size_spec() as int),
        final(stream).state.allocation_start == old(stream).state.allocation_start,
        final(stream).state.total_allocation_size == old(stream).state.total_allocation_size,
{
    let ghost initial = *stream;
    let ghost prefix = frame@.payload.take(offered@ as int);
    let ghost suffix = frame@.payload.skip(offered@ as int);
    let ghost trailer = zlib_stored_checksum_bytes(checksum@);
    let ghost accepted = checksum@ as int == crate::specs::checksum(frame@.payload);
    proof {
        output.storage_len();
        stream.state.window.history_frame();
        frame_encoding(frame@);
        assert(prefix + suffix =~= frame@.payload);
        assert((1u32 & 0xffff) == 1 && ((1u32 >> 16) & 0xffff) == 0) by (bit_vector);
        if prefix.len() == 0 { assert(prefix =~= Seq::<u8>::empty()); }
        assert(crate::specs::scalar_update(1, prefix) == crate::specs::checksum(prefix));
        assert(crate::specs::scalar_update(1, frame@.payload) == crate::specs::checksum(frame@.payload));
        crate::proofs::scalar_concatenation(1, prefix, suffix);
        zlib_stored_checksum_wire(checksum@);
        assert(bits::input_bits(trailer).take(32) =~= bits::input_bits(trailer));
        assert(bits::input_bits(trailer + tail@).take(32) =~= bits::input_bits(trailer));
        assert(crate::wrapper_word_specs::identifier(bits::input_bits(trailer + tail@)) == Some(checksum@));
    }
    let capacity = output.capacity();
    stream.next_out = output.next_out() as *mut u8;
    stream.avail_out = capacity as u32;
    let entry = stream.entry_pointers_valid();
    assert(entry);
    unsafe {
        stream.state.prepare_call_input(ptr, len, crate::InflateFlush::Finish, start, permission);
    }
    let previous = stream.state.install_call_output(output, len, capacity);
    let action = stream.state.advance_stored(Mode::CopyBlock);
    assert(matches!(action, stored_dispatch::StoredAction::Advance(Mode::Type)));
    proof {
        stream.state.bit_reader.input_frame();
        assert(stream.state.writer.bytes() =~= suffix);
        assert(stream.state.bit_reader.source() =~= trailer + tail@);
        assert(crate::specs::scalar_update(stream.state.checksum, stream.state.writer.bytes())
            == crate::specs::checksum(frame@.payload));
    }
    let action = stream.state.advance_block_type();
    assert(matches!(action, type_dispatch::TypeAction::Advance { next: Mode::Check, last: true }));
    let _ = stream.state.publish_dispatch(Mode::Check, crate::ReturnCode::Ok);
    proof {
        assert(bits::buffered_bits(stream.state.bit_reader.word(), 0) =~= Seq::<bool>::empty());
        assert(5u8 & 4 != 0) by (bit_vector);
    }
    let resumed_code = stream.state.finish_zlib_trailer();
    assert(resumed_code == if accepted { crate::ReturnCode::StreamEnd } else { crate::ReturnCode::DataError });
    proof {
        stream.state.bit_reader.input_frame();
        assert((trailer + tail@).skip(4) =~= tail@);
        assert(stream.state.bit_reader.source() =~= tail@);
        vstd::arithmetic::div_mod::lemma_small_mod(frame@.payload.len(), usize::MAX as nat + 1);
    }
    let (consumed, written) = stream.settle_adler_output();
    assert(consumed == suffix.len() + 4 && written == 0);
    proof {
        vstd::arithmetic::div_mod::lemma_small_mod(11 + frame@.payload.len(), core::ffi::c_ulong::MAX as nat + 1);
        vstd::arithmetic::div_mod::lemma_small_mod(frame@.payload.len(), core::ffi::c_ulong::MAX as nat + 1);
        assert((initial.state.window.history() + Seq::<u8>::empty()).skip(0) =~= initial.state.window.history());
    }
    let resumed_code = stream.finish_status(resumed_code, crate::InflateFlush::Finish, consumed, written);
    assert((0i32 | 64i32 | 0i32) == 64i32 && (32i32 | 64i32 | 0i32) == 96i32) by (bit_vector);
    (previous, resumed_code)
}

#[cfg(target_arch = "x86")]
#[verifier::prophetic]
// RFC mapping: zlib (RFC 1950), sections 2.2 and 2.3 (header and ADLER32); DEFLATE (RFC 1951),
// sections 3.2.3 and 3.2.4 (final stored block).
// Internal streaming invariant for the scoped two-byte 0x78/0x01 header and initial Adler-32 value
// of one.
spec fn zlib_header_phase(stream: stream::InflateStreamView<'_, '_>, accepted: nat) -> bool {
    &&& accepted <= 2
    &&& stream.total_in == accepted
    &&& stream.total_out == 0
    &&& stream.state.total == 0
    &&& stream.state.mode == if accepted < 2 { Mode::Head } else { Mode::TypeDo }
    &&& stream.state.wrap == 5
    &&& stream.state.wbits == 15
    &&& stream.state.gzip_flags == if accepted < 2 { -1 } else { 0 }
    &&& stream.state.flags.0 & 1 == 0
    &&& stream.state.error_message.is_none()
    &&& stream.state.checksum == 1
    &&& stream.adler == 1
    &&& stream.state.bit_reader.cache_valid()
    &&& stream.state.bit_reader.clean_cache()
    &&& stream.state.bit_reader.count() == if accepted < 2 { 8 * accepted } else { 0 }
    &&& bits::buffered_bits(stream.state.bit_reader.word(), stream.state.bit_reader.count())
        == if accepted < 2 { bits::input_bits(seq![0x78u8, 0x01u8].take(accepted as int)) }
            else { Seq::<bool>::empty() }
    &&& stream.state.bit_reader.remaining() == 0
    &&& stream.state.bit_reader.source() == Seq::<u8>::empty()
    &&& stream.state.writer.valid()
    &&& stream.state.writer.filled_spec() == 0
    &&& stream.state.window.valid()
    &&& stream.state.window.ring_valid()
    &&& stream.state.window.storage_initialized()
}

#[cfg(target_arch = "x86")]
fn resume_zlib_header_fragment<'storage>(
    stream: &mut stream::InflateStreamView<'_, 'storage>,
    ptr: *const u8, len: usize, start: Ghost<nat>,
    permission: Tracked<Option<&'storage PointsToSlice<u8>>>, mut output: Writer<'storage>,
    accepted: Ghost<nat>,
) -> (result: (Writer<'storage>, crate::ReturnCode))
    requires
        zlib_header_phase(*old(stream), accepted@), accepted@ < 2,
        ptr.addr() != 0, output.pointer_spec().addr() != 0,
        old(stream).next_in == ptr as *mut u8, old(stream).avail_in == len,
        crate::reader_input::readable(ptr, len, start@, permission@),
        len <= 2 - accepted@,
        crate::reader_input::bytes(len, start@, permission@)
            == seq![0x78u8, 0x01u8].skip(accepted@ as int).take(len as int),
        output.valid(), output.filled_spec() == 0, output.capacity_spec() <= u32::MAX,
    ensures
        zlib_header_phase(*final(stream), accepted@ + len as nat),
        zlib_output_resources_same(*final(stream), *old(stream)),
        result.0 == old(stream).state.writer, result.0.valid(),
        result.1 == crate::ReturnCode::BufError,
        final(stream).state.writer == output,
        final(stream).next_in.addr() == ptr.addr() + len,
        final(stream).next_out.addr() == output.pointer_spec().addr(),
        final(stream).next_out@.provenance == output.pointer_spec()@.provenance,
        final(stream).avail_in == 0, final(stream).avail_out == output.capacity_spec(),
        final(stream).data_type == if accepted@ + len < 2 { 8 * (accepted@ + len as nat) } else { 0 },
        final(stream).state.flags == old(stream).state.flags,
        final(stream).state.crc_fold == old(stream).state.crc_fold,
        final(stream).state.dmax == if accepted@ + len == 2 { 32768 } else { old(stream).state.dmax },
        final(stream).state.window.have_spec() == old(stream).state.window.have_spec(),
        final(stream).state.window.history() == old(stream).state.window.history(),
{
    let ghost initial = *stream;
    let ghost header = seq![0x78u8, 0x01u8];
    let ghost offered = header.skip(accepted@ as int).take(len as int);
    let capacity = output.capacity();
    proof {
        output.storage_len();
        stream.state.window.history_frame();
        assert(output.bytes() =~= Seq::<u8>::empty());
        crate::encoder_symbol_proofs::input_bits_concat(header.take(accepted@ as int), offered);
        assert(header.take(accepted@ as int) + offered =~= header.take(accepted@ as int + len));
        assert(header.take(2) =~= header);
    }
    stream.next_out = output.next_out() as *mut u8;
    stream.avail_out = capacity as u32;
    let entry = stream.entry_pointers_valid();
    assert(entry);
    unsafe {
        stream.state.prepare_call_input(ptr, len, crate::InflateFlush::Finish, start, permission);
    }
    let previous = stream.state.install_call_output(output, len, capacity);
    let ready = stream.state.bit_reader.need_bits(16);
    proof {
        stream.state.bit_reader.input_frame();
        assert(stream.state.bit_reader.consumed() == len);
        assert(stream.state.bit_reader.remaining() == 0);
        assert(stream.state.bit_reader.source() =~= Seq::<u8>::empty());
        assert(ready.is_ok() == (accepted@ + len == 2));
        assert(bits::input_bits(offered).take(8 * len as int) =~= bits::input_bits(offered));
        assert(bits::buffered_bits(stream.state.bit_reader.word(), stream.state.bit_reader.count())
            =~= bits::input_bits(header.take(accepted@ as int + len)));
    }
    let (consumed, written) = if ready.is_ok() {
        proof {
            zlib_stored_header_word(stream.state.bit_reader.word());
            crate::zlib_header_proofs::rfc1950(0x78, 0x01, 15, true);
            assert(5u8 & 1 != 0) by (bit_vector);
        }
        let dictionary = stream.state.start_zlib_header();
        assert(dictionary == Ok(false));
        assert(1usize << 15u8 == 32768usize) by (bit_vector);
        let action = stream.state.advance_block_type();
        assert(matches!(action, type_dispatch::TypeAction::NeedHeader));
        let _ = stream.state.publish_dispatch(Mode::TypeDo, crate::ReturnCode::Ok);
        proof {
            assert((1u32 & 0xffff) == 1 && ((1u32 >> 16) & 0xffff) == 0) by (bit_vector);
            assert(crate::specs::scalar_update(1, Seq::<u8>::empty()) == 1);
        }
        stream.settle_adler_output()
    } else {
        stream.settle_empty_output()
    };
    proof {
        assert(consumed == len && written == 0);
        vstd::arithmetic::div_mod::lemma_small_mod(accepted@ + len as nat, core::ffi::c_ulong::MAX as nat + 1);
        vstd::arithmetic::div_mod::lemma_small_mod(0, usize::MAX as nat + 1);
        vstd::arithmetic::div_mod::lemma_small_mod(0, core::ffi::c_ulong::MAX as nat + 1);
        assert(initial.state.window.history() + Seq::<u8>::empty() =~= initial.state.window.history());
        assert(initial.state.window.history().skip(0) =~= initial.state.window.history());
    }
    assert(stream.total_in == accepted@ + len);
    assert(stream.total_out == 0 && stream.state.total == 0);
    assert(stream.state.mode == if accepted@ + len < 2 { Mode::Head } else { Mode::TypeDo });
    assert(stream.state.gzip_flags == if accepted@ + len < 2 { -1 } else { 0 });
    assert(stream.state.checksum == 1 && stream.adler == 1);
    assert(stream.state.bit_reader.count() == if accepted@ + len < 2 { 8 * (accepted@ + len as nat) } else { 0 });
    assert(bits::buffered_bits(stream.state.bit_reader.word(), stream.state.bit_reader.count())
        == if accepted@ + len < 2 { bits::input_bits(header.take(accepted@ as int + len)) }
            else { Seq::<bool>::empty() });
    proof {
        stream.state.bit_reader.input_frame();
        assert(stream.state.bit_reader.source() =~= Seq::<u8>::empty());
    }
    assert(stream.state.wrap == 5 && stream.state.wbits == 15);
    assert(stream.state.bit_reader.cache_valid() && stream.state.bit_reader.clean_cache());
    assert(zlib_header_phase(*stream, accepted@ + len as nat));
    let header_fragment_code = stream.finish_status(crate::ReturnCode::Ok, crate::InflateFlush::Finish, consumed, written);
    let ghost cached = stream.state.bit_reader.count();
    assert((cached as i32 | 0i32 | 0i32) == cached as i32) by (bit_vector);
    (previous, header_fragment_code)
}

#[cfg(target_arch = "x86")]
proof fn rejected_zlib_header_word(word: u64, first: u8, second: u8)
    requires bits::cached_suffix(word, 16, Seq::empty()),
        bits::buffered_bits(word, 16) == bits::input_bits(seq![first, second]),
    ensures word == (first as u64 | (second as u64) << 8),
{
    reveal(bits::cached_suffix);
    let header = seq![first, second];
    let packed = first as u64 | (second as u64) << 8;
    assert forall|index: int| 0 <= index < 64 implies
        #[trigger] bits::buffered_bits(word, 64)[index]
            == bits::buffered_bits(packed, 64)[index] by {
        let position = index as u64;
        if index < 16 {
            let octet = if index < 8 { first as u64 } else { second as u64 };
            assert(header[index / 8] as u64 == octet);
            assert(((packed >> position) & 1) == ((octet >> (position % 8)) & 1))
                by (bit_vector) requires position < 16,
                    packed == (first as u64 | (second as u64) << 8),
                    octet == if position < 8 { first as u64 } else { second as u64 };
            assert(bits::buffered_bits(word, 16)[index] == bits::input_bits(header)[index]);
            assert((index % 8) as u64 == position % 8);
        } else {
            assert(!bits::word_bit(word, index as nat));
            assert((packed >> position) & 1 == 0) by (bit_vector)
                requires 16 <= position < 64, packed == (first as u64 | (second as u64) << 8);
        }
    }
    assert forall|index: u64| index < 64 implies
        #[trigger] ((word >> index) & 1) == ((packed >> index) & 1) by {
        assert(bits::buffered_bits(word, 64)[index as int] == bits::buffered_bits(packed, 64)[index as int]);
        assert(((word >> index) & 1) == ((packed >> index) & 1)) by (bit_vector)
            requires (((word >> index) & 1) == 1) == (((packed >> index) & 1) == 1);
    }
    assert(word == packed) by (bit_vector)
        requires forall|index: u64| index < 64 ==>
            #[trigger] ((word >> index) & 1) == ((packed >> index) & 1);
}

#[cfg(target_arch = "x86")]
fn reject_zlib_header<'storage>(
    stream: &mut stream::InflateStreamView<'_, 'storage>,
    ptr: *const u8, len: usize, start: Ghost<nat>,
    permission: Tracked<Option<&'storage PointsToSlice<u8>>>, mut output: Writer<'storage>,
    header: Ghost<(u8, u8)>, error: Ghost<&'static str>,
) -> (result: (Writer<'storage>, crate::ReturnCode))
    requires
        zlib_header_phase(*old(stream), 0),
        ptr.addr() != 0, output.pointer_spec().addr() != 0,
        old(stream).next_in == ptr as *mut u8, old(stream).avail_in == len,
        2 <= len <= u32::MAX,
        crate::reader_input::readable(ptr, len, start@, permission@),
        crate::reader_input::bytes(len, start@, permission@).take(2) == seq![header@.0, header@.1],
        crate::zlib_header_specs::decode(header@.0 as u64 | (header@.1 as u64) << 8, 15, true)
            == Err(error@),
        output.valid(), output.filled_spec() == 0, output.capacity_spec() <= u32::MAX,
    ensures
        result.1 == crate::ReturnCode::DataError,
        result.0 == old(stream).state.writer, result.0.valid(),
        final(stream).state.writer == output,
        final(stream).state.mode == Mode::Bad,
        final(stream).state.error_message == Some(error@),
        zlib_output_resources_same(*final(stream), *old(stream)),
        final(stream).state.window.have_spec() == old(stream).state.window.have_spec(),
        final(stream).state.window.history() == old(stream).state.window.history(),
        final(stream).total_in == 2, final(stream).total_out == 0, final(stream).state.total == 0,
        final(stream).next_in.addr() == ptr.addr() + 2,
        final(stream).next_in@.provenance == ptr@.provenance,
        final(stream).avail_in == len - 2,
        final(stream).state.bit_reader.source()
            == crate::reader_input::bytes(len, start@, permission@).skip(2),
        final(stream).next_out.addr() == output.pointer_spec().addr(),
        final(stream).next_out@.provenance == output.pointer_spec()@.provenance,
        final(stream).avail_out == output.capacity_spec(),
        final(stream).state.checksum == 1, final(stream).adler == 1,
        final(stream).state.bit_reader.cache_valid(), final(stream).state.bit_reader.clean_cache(),
        final(stream).state.bit_reader.count() == 16 - crate::zlib_header_specs::consumed(
            header@.0 as u64 | (header@.1 as u64) << 8, true),
        final(stream).data_type == final(stream).state.bit_reader.count(),
        final(stream).state.wrap == 5, final(stream).state.wbits == 15,
        final(stream).state.gzip_flags == -1,
        final(stream).state.dmax == old(stream).state.dmax,
        final(stream).state.flags == old(stream).state.flags,
        final(stream).state.crc_fold == old(stream).state.crc_fold,
{
    let capacity = output.capacity();
    proof {
        output.storage_len();
        stream.state.window.history_frame();
        assert(5u8 & 1 != 0) by (bit_vector);
    }
    stream.next_out = output.next_out() as *mut u8;
    stream.avail_out = capacity as u32;
    let entry = stream.entry_pointers_valid();
    assert(entry);
    unsafe {
        stream.state.prepare_call_input(ptr, len, crate::InflateFlush::Finish, start, permission);
    }
    let previous = stream.state.install_call_output(output, len, capacity);
    let ready = stream.state.bit_reader.need_bits(16);
    assert(ready.is_ok());
    proof {
        stream.state.bit_reader.input_frame();
        assert(stream.state.bit_reader.consumed() == 2);
        assert(bits::buffered_bits(stream.state.bit_reader.word(), 16)
            =~= bits::input_bits(seq![header@.0, header@.1]));
        rejected_zlib_header_word(stream.state.bit_reader.word(), header@.0, header@.1);
    }
    let parsed = stream.state.start_zlib_header();
    assert(parsed == Err(error@));
    let code = match parsed {
        Err(message) => stream.state.bad(message),
        Ok(_) => { assert(false); crate::ReturnCode::Ok },
    };
    let code = stream.state.publish_dispatch(Mode::Bad, code);
    let (consumed, written) = stream.settle_empty_output();
    proof {
        vstd::arithmetic::div_mod::lemma_small_mod(2, core::ffi::c_ulong::MAX as nat + 1);
        vstd::arithmetic::div_mod::lemma_small_mod(0, core::ffi::c_ulong::MAX as nat + 1);
        stream.state.bit_reader.input_frame();
    }
    let code = stream.finish_status(code, crate::InflateFlush::Finish, consumed, written);
    let ghost cached = stream.state.bit_reader.count();
    assert((cached as i32 | 0i32 | 0i32) == cached as i32) by (bit_vector);
    (previous, code)
}

#[cfg(target_arch = "x86")]
fn retry_bad_zlib_stream<'storage>(
    stream: &mut stream::InflateStreamView<'_, 'storage>,
    ptr: *const u8, len: usize, start: Ghost<nat>,
    permission: Tracked<Option<&'storage PointsToSlice<u8>>>, mut output: Writer<'storage>,
    flush: crate::InflateFlush,
) -> (result: (Writer<'storage>, crate::ReturnCode))
    requires
        old(stream).state.mode == Mode::Bad,
        old(stream).state.wrap == 5, old(stream).state.gzip_flags <= 0,
        old(stream).state.bit_reader.cache_valid(), old(stream).state.bit_reader.clean_cache(),
        old(stream).state.bit_reader.count() < 64,
        old(stream).state.writer.valid(),
        old(stream).state.window.valid(), old(stream).state.window.ring_valid(),
        old(stream).state.window.storage_initialized(),
        old(stream).total_out as nat == old(stream).state.total as nat % (core::ffi::c_ulong::MAX as nat + 1),
        old(stream).adler == old(stream).state.checksum as crate::c_api::z_checksum,
        ptr.addr() != 0, output.pointer_spec().addr() != 0, len <= u32::MAX,
        old(stream).next_in == ptr as *mut u8, old(stream).avail_in == len,
        crate::reader_input::readable(ptr, len, start@, permission@),
        output.valid(), output.filled_spec() == 0, output.capacity_spec() <= u32::MAX,
    ensures
        result.1 == crate::ReturnCode::DataError,
        result.0 == old(stream).state.writer, result.0.valid(),
        final(stream).state.writer == output,
        final(stream).state.mode == Mode::Bad,
        final(stream).state.error_message == match old(stream).state.error_message {
            Some(message) => Some(message),
            None => Some("repeated call with bad state\0"),
        },
        zlib_output_resources_same(*final(stream), *old(stream)),
        final(stream).state.window.have_spec() == old(stream).state.window.have_spec(),
        final(stream).state.window.history() == old(stream).state.window.history(),
        final(stream).total_in == old(stream).total_in,
        final(stream).total_out == old(stream).total_out,
        final(stream).state.total == old(stream).state.total,
        final(stream).state.checksum == old(stream).state.checksum,
        final(stream).adler == old(stream).adler,
        final(stream).next_in == ptr as *mut u8, final(stream).avail_in == len,
        final(stream).state.bit_reader.consumed() == 0,
        final(stream).state.bit_reader.source() == crate::reader_input::bytes(len, start@, permission@),
        final(stream).state.bit_reader.cache_valid(), final(stream).state.bit_reader.clean_cache(),
        final(stream).state.bit_reader.count() == old(stream).state.bit_reader.count(),
        final(stream).state.bit_reader.word() == old(stream).state.bit_reader.word(),
        final(stream).next_out == output.pointer_spec(), final(stream).avail_out == output.capacity_spec(),
        final(stream).data_type == (old(stream).state.bit_reader.count() as i32
            | if old(stream).state.flags.0 & 1 != 0 { 64i32 } else { 0i32 }),
        final(stream).state.wrap == 5, final(stream).state.wbits == old(stream).state.wbits,
        final(stream).state.gzip_flags == old(stream).state.gzip_flags,
        final(stream).state.dmax == old(stream).state.dmax,
        final(stream).state.flags == old(stream).state.flags,
        final(stream).state.crc_fold == old(stream).state.crc_fold,
{
    let capacity = output.capacity();
    proof {
        output.storage_len();
        stream.state.window.history_frame();
    }
    stream.next_out = output.next_out() as *mut u8;
    stream.avail_out = capacity as u32;
    let entry = stream.entry_pointers_valid();
    assert(entry);
    unsafe { stream.state.prepare_call_input(ptr, len, flush, start, permission); }
    let previous = stream.state.install_call_output(output, len, capacity);
    let code = stream.state.retry_bad();
    let (consumed, written) = stream.settle_empty_output();
    proof {
        vstd::arithmetic::div_mod::lemma_small_mod(
            old(stream).total_in as nat, core::ffi::c_ulong::MAX as nat + 1);
    }
    let code = stream.finish_status(code, flush, consumed, written);
    let ghost cached = stream.state.bit_reader.count();
    let ghost last = if stream.state.flags.0 & 1 != 0 { 64i32 } else { 0i32 };
    assert((cached as i32 | last | 0i32) == (cached as i32 | last)) by (bit_vector);
    (previous, code)
}

#[cfg(target_arch = "x86")]
#[verifier::prophetic]
// RFC mapping: zlib (RFC 1950), sections 2.2 and 2.3 (header and ADLER32); DEFLATE (RFC 1951),
// sections 3.2.3 and 3.2.4 (final stored block).
// Internal parser invariant while consuming the final stored-block header after the scoped zlib
// header.
spec fn zlib_stored_header_phase(
    stream: stream::InflateStreamView<'_, '_>, frame: StoredFrame, accepted: nat,
) -> bool {
    &&& crate::stored_block_specs::body(frame.body, frame.payload)
    &&& frame.last
    &&& 2 <= accepted <= 7
    &&& stream.total_in == accepted
    &&& stream.total_out == 0 && stream.state.total == 0
    &&& stream.state.mode == if accepted == 2 { Mode::TypeDo }
        else if accepted < 7 { Mode::Stored }
        else if frame.payload.len() == 0 { Mode::Check } else { Mode::CopyBlock }
    &&& stream.state.wrap == 5 && stream.state.wbits == 15
    &&& stream.state.gzip_flags == 0 && stream.state.dmax == 32768
    &&& (stream.state.flags.0 & 1 != 0) == (accepted > 2)
    &&& stream.state.error_message.is_none()
    &&& stream.state.checksum == 1 && stream.adler == 1
    &&& accepted == 7 ==> stream.state.length == frame.payload.len()
    &&& stream.state.bit_reader.cache_valid() && stream.state.bit_reader.clean_cache()
    &&& stream.state.bit_reader.count() == if 3 <= accepted < 7 { 8 * (accepted - 3) } else { 0 }
    &&& bits::buffered_bits(stream.state.bit_reader.word(), stream.state.bit_reader.count())
        == if 3 <= accepted < 7 { bits::input_bits(frame.body.take(accepted as int - 3)) }
            else { Seq::<bool>::empty() }
    &&& stream.state.bit_reader.remaining() == 0
    &&& stream.state.bit_reader.source() == Seq::<u8>::empty()
    &&& stream.state.writer.valid() && stream.state.writer.filled_spec() == 0
    &&& stream.state.window.valid() && stream.state.window.ring_valid()
    &&& stream.state.window.storage_initialized()
}

#[cfg(target_arch = "x86")]
#[verifier::rlimit(40)]
proof fn zlib_stored_header_control(state: &State<'_>, frame: StoredFrame, accepted: nat, len: nat)
    requires
        crate::stored_block_specs::body(frame.body, frame.payload),
        frame.last, 2 <= accepted < 7, len <= 7 - accepted,
        state.mode == if accepted == 2 { Mode::TypeDo } else { Mode::Stored },
        state.flush == crate::InflateFlush::Finish,
        (state.flags.0 & 1 != 0) == (accepted > 2),
        state.bit_reader.count() == if accepted > 2 { 8 * (accepted - 3) } else { 0 },
        bits::buffered_bits(state.bit_reader.word(), state.bit_reader.count())
            == if accepted > 2 { bits::input_bits(frame.body.take(accepted as int - 3)) }
                else { Seq::<bool>::empty() },
        state.bit_reader.source() == frame_bytes(frame).skip(accepted as int - 2).take(len as int),
        state.writer.filled_spec() == 0,
    ensures
        stored_dispatch::control_state(state, state.mode) == stored_dispatch::control_exit(
            if accepted + len == 7 && frame.payload.len() == 0 {
                type_dispatch::TypeStep::Next(Mode::Check)
            } else { type_dispatch::TypeStep::Return(crate::ReturnCode::Ok) },
            if accepted + len == 2 { Mode::TypeDo }
                else if accepted + len < 7 { Mode::Stored }
                else if frame.payload.len() == 0 { Mode::TypeDo } else { Mode::CopyBlock },
            accepted + len > 2,
            if accepted + len == 7 { frame.payload.len() } else { state.length as nat },
            if 3 <= accepted + len < 7 { bits::input_bits(frame.body.take(accepted as int + len - 3)) }
                else { Seq::<bool>::empty() }),
{
    let after = accepted + len;
    let offered = frame_bytes(frame).skip(accepted as int - 2).take(len as int);
    let header = frame.body.take(4);
    assert(header.len() == 4);
    crate::stored_start_proofs::emitted_body(frame.body, frame.payload);
    assert(bits::input_bits(header) =~= bits::input_bits(frame.body).take(32));
    assert(bits::input_bits(header).skip(0) =~= bits::input_bits(header));
    assert(bits::input_bits(header).take(32) =~= bits::input_bits(header));
    assert(bits::input_bits(frame.body).skip(0) =~= bits::input_bits(frame.body));
    assert(crate::stored_start_specs::outcome(bits::input_bits(header), 0)
        == stored_start::StoredOutcome::Length(frame.payload.len() as usize));
    if accepted == 2 {
        if len > 0 {
            let part = frame.body.take(len as int - 1);
            assert(offered =~= seq![1u8] + part);
            frame_encoding(StoredFrame { last: true, body: part, payload: Seq::empty() });
            let tag = crate::block_header_specs::bits(crate::block_header::BlockType::StoredBlock, true);
            let suffix = Seq::new(5, |_: int| false) + bits::input_bits(part);
            assert(stored_dispatch::control_input(state) =~= tag + suffix);
            crate::block_start_proofs::emitted(crate::block_header::BlockType::StoredBlock, true, suffix);
            assert(suffix.skip(5) =~= bits::input_bits(part));
        } else {
            assert(stored_dispatch::control_input(state) =~= Seq::<bool>::empty());
        }
    } else {
        let prefix = frame.body.take(accepted as int - 3);
        assert(offered =~= frame.body.subrange(accepted as int - 3, after as int - 3));
        crate::encoder_symbol_proofs::input_bits_concat(prefix, offered);
        assert(prefix + offered =~= frame.body.take(after as int - 3));
        assert(stored_dispatch::control_input(state)
            =~= bits::input_bits(frame.body.take(after as int - 3)));
    }
    let input = stored_dispatch::control_input(state);
    let length = state.length as nat;
    let capacity = state.writer.capacity_spec() as nat;
    assert(Seq::<bool>::empty() + Seq::<bool>::empty() =~= Seq::<bool>::empty());
    assert(Seq::<bool>::empty().skip(0) =~= Seq::<bool>::empty());
    assert(Seq::<bool>::empty().take(0) =~= Seq::<bool>::empty());
    if after > 2 {
        let body_bits = bits::input_bits(frame.body.take(after as int - 3));
        let body_input = if accepted == 2 { input.skip(3) } else { input };
        let skip = body_input.len() % 8;
        if accepted == 2 {
            assert(input.skip(3).skip(5) =~= body_bits);
            assert(skip == 5);
        } else {
            assert(input.skip(0) =~= body_bits);
            assert(skip == 0);
        }
        assert(body_input.skip(skip as int) =~= body_bits);
        assert(body_bits.skip(0) =~= body_bits);
        if after == 7 {
            assert(body_bits =~= bits::input_bits(header));
            assert(body_bits.skip(32) =~= Seq::<bool>::empty());
            assert(body_input.skip(skip as int + 32) =~= Seq::<bool>::empty());
            if frame.payload.len() == 0 {
                stored_dispatch::control_tag_step(
                    crate::InflateFlush::Finish, true, Seq::empty(), 0, capacity,
                    type_dispatch::TypeAction::Advance { next: Mode::Check, last: true },
                    true, Seq::empty());
                stored_dispatch::control_type_step(
                    crate::InflateFlush::Finish, true, Seq::empty(), 0, capacity);
                stored_dispatch::control_stored_step(
                    Mode::CopyBlock, crate::InflateFlush::Finish, true, Seq::empty(),
                    0, capacity, stored_dispatch::StoredAction::Advance(Mode::Type), 0, Seq::empty());
            } else {
                stored_dispatch::control_stored_step(
                    Mode::CopyBlock, crate::InflateFlush::Finish, true, Seq::empty(),
                    frame.payload.len(), capacity, stored_dispatch::StoredAction::Yield,
                    frame.payload.len(), Seq::empty());
            }
            assert(stored_dispatch::control_run(
                Mode::CopyBlock, crate::InflateFlush::Finish, true, Seq::empty(), frame.payload.len(), capacity)
                == stored_dispatch::control_exit(
                    if frame.payload.len() == 0 { type_dispatch::TypeStep::Next(Mode::Check) }
                        else { type_dispatch::TypeStep::Return(crate::ReturnCode::Ok) },
                    if frame.payload.len() == 0 { Mode::TypeDo } else { Mode::CopyBlock },
                    true, frame.payload.len(), Seq::empty()));
            stored_dispatch::control_stored_step(
                Mode::Stored, crate::InflateFlush::Finish, true, body_input, length, capacity,
                stored_dispatch::StoredAction::Advance(Mode::CopyBlock), frame.payload.len(), Seq::empty());
        } else {
            stored_dispatch::control_stored_step(
                Mode::Stored, crate::InflateFlush::Finish, true, body_input, length, capacity,
                stored_dispatch::StoredAction::NeedHeader, length, body_bits);
        }
        assert(body_input.take(0) =~= Seq::<bool>::empty());
        assert(stored_dispatch::control_run(
            Mode::Stored, crate::InflateFlush::Finish, true, body_input, length, capacity)
            == stored_dispatch::control_exit(
                if after == 7 && frame.payload.len() == 0 { type_dispatch::TypeStep::Next(Mode::Check) }
                    else { type_dispatch::TypeStep::Return(crate::ReturnCode::Ok) },
                if after < 7 { Mode::Stored }
                    else if frame.payload.len() == 0 { Mode::TypeDo } else { Mode::CopyBlock }, true,
                if after < 7 { length } else { frame.payload.len() },
                if after < 7 { body_bits } else { Seq::empty() }));
        if accepted == 2 {
            stored_dispatch::control_tag_step(
                crate::InflateFlush::Finish, false, input, length, capacity,
                type_dispatch::TypeAction::Advance { next: Mode::Stored, last: true }, true, body_input);
        }
    } else {
        assert(input.skip(0) =~= Seq::<bool>::empty());
        stored_dispatch::control_tag_step(
            crate::InflateFlush::Finish, false, input, length, capacity,
            type_dispatch::TypeAction::NeedHeader, false, Seq::empty());
    }
}

#[cfg(target_arch = "x86")]
fn resume_zlib_stored_header_fragment<'storage>(
    stream: &mut stream::InflateStreamView<'_, 'storage>,
    ptr: *const u8, len: usize, start: Ghost<nat>,
    permission: Tracked<Option<&'storage PointsToSlice<u8>>>, mut output: Writer<'storage>,
    frame: Ghost<StoredFrame>, accepted: Ghost<nat>,
) -> (result: (Writer<'storage>, crate::ReturnCode))
    requires
        zlib_stored_header_phase(*old(stream), frame@, accepted@), accepted@ < 7,
        ptr.addr() != 0, output.pointer_spec().addr() != 0,
        old(stream).next_in == ptr as *mut u8, old(stream).avail_in == len,
        crate::reader_input::readable(ptr, len, start@, permission@),
        len <= 7 - accepted@,
        crate::reader_input::bytes(len, start@, permission@)
            == frame_bytes(frame@).skip(accepted@ as int - 2).take(len as int),
        output.valid(), output.filled_spec() == 0, output.capacity_spec() <= u32::MAX,
    ensures
        zlib_stored_header_phase(*final(stream), frame@, accepted@ + len as nat),
        accepted@ + len == 7 && frame@.payload.len() > 0 ==> zlib_output_pending(*final(stream), frame@, 0),
        zlib_output_resources_same(*final(stream), *old(stream)),
        result.0 == old(stream).state.writer, result.0.valid(),
        result.1 == crate::ReturnCode::BufError,
        final(stream).state.writer == output,
        final(stream).next_in.addr() == ptr.addr() + len,
        final(stream).next_out.addr() == output.pointer_spec().addr(),
        final(stream).next_out@.provenance == output.pointer_spec()@.provenance,
        final(stream).avail_in == 0, final(stream).avail_out == output.capacity_spec(),
        final(stream).data_type == if accepted@ + len == 2 { 0 }
            else if accepted@ + len < 7 { 64 + 8 * (accepted@ + len as nat - 3) }
            else if frame@.payload.len() == 0 { 64 } else { 320 },
        final(stream).state.flags.0 & !1u8 == old(stream).state.flags.0 & !1u8,
        final(stream).state.crc_fold == old(stream).state.crc_fold,
        final(stream).state.window.have_spec() == old(stream).state.window.have_spec(),
        final(stream).state.window.history() == old(stream).state.window.history(),
{
    let ghost initial = *stream;
    let ghost after = accepted@ + len as nat;
    let capacity = output.capacity();
    proof {
        output.storage_len();
        stream.state.window.history_frame();
        assert(output.bytes() =~= Seq::<u8>::empty());
    }
    stream.next_out = output.next_out() as *mut u8;
    stream.avail_out = capacity as u32;
    let entry = stream.entry_pointers_valid();
    assert(entry);
    unsafe {
        stream.state.prepare_call_input(ptr, len, crate::InflateFlush::Finish, start, permission);
    }
    let previous = stream.state.install_call_output(output, len, capacity);
    let mode = stream.state.mode;
    proof {
        stream.state.bit_reader.input_frame();
        zlib_stored_header_control(stream.state, frame@, accepted@, len as nat);
    }
    let step = stream.state.dispatch_stored_modes(mode);
    let code = match step {
        type_dispatch::TypeStep::Return(code) => code,
        type_dispatch::TypeStep::Next(Mode::Check) => {
            assert(after == 7 && frame@.payload.len() == 0);
            let _ = stream.state.publish_dispatch(Mode::Check, crate::ReturnCode::Ok);
            stream.state.finish_zlib_trailer()
        },
        _ => { assert(false); crate::ReturnCode::Ok }
    };
    proof {
        stream.state.bit_reader.input_frame();
        stream.state.writer.storage_len();
        assert(stream.state.writer.filled_spec() == 0);
        assert(stream.state.bit_reader.remaining() == 0);
        assert(stream.state.bit_reader.source() =~= Seq::<u8>::empty());
        assert(stream.state.bit_reader.consumed() == len);
        assert((1u32 & 0xffff) == 1 && ((1u32 >> 16) & 0xffff) == 0) by (bit_vector);
        assert(crate::specs::scalar_update(1, Seq::<u8>::empty()) == 1);
    }
    let (consumed, written) = stream.settle_adler_output();
    proof {
        vstd::arithmetic::div_mod::lemma_small_mod(after, core::ffi::c_ulong::MAX as nat + 1);
        vstd::arithmetic::div_mod::lemma_small_mod(0, usize::MAX as nat + 1);
        vstd::arithmetic::div_mod::lemma_small_mod(0, core::ffi::c_ulong::MAX as nat + 1);
        assert(initial.state.window.history() + Seq::<u8>::empty() =~= initial.state.window.history());
        assert(initial.state.window.history().skip(0) =~= initial.state.window.history());
    }
    let stored_header_code = stream.finish_status(code, crate::InflateFlush::Finish, consumed, written);
    let ghost cached = stream.state.bit_reader.count() as i32;
    proof {
        assert((cached | 64i32 | 0i32) == 64 + cached) by (bit_vector)
            requires 0 <= cached < 32;
        assert((0i32 | 64i32 | 256i32) == 320i32 && (0i32 | 0i32 | 0i32) == 0i32) by (bit_vector);
        assert(frame@.payload.take(0) =~= Seq::<u8>::empty());
    }
    (previous, stored_header_code)
}

#[cfg(target_arch = "x86")]
#[verifier::prophetic]
// RFC mapping: zlib (RFC 1950), sections 2.2 and 2.3 (header and ADLER32); DEFLATE (RFC 1951),
// sections 3.2.3 and 3.2.4 (final stored block).
// Combines the scoped zlib-header and final stored-header parser phases, not all zlib streams.
spec fn zlib_header_io_phase(
    stream: stream::InflateStreamView<'_, '_>, frame: StoredFrame, accepted: nat,
) -> bool {
    &&& crate::stored_block_specs::body(frame.body, frame.payload)
    &&& frame.last
    &&& if accepted < 2 { zlib_header_phase(stream, accepted) }
        else { zlib_stored_header_phase(stream, frame, accepted) }
}

#[cfg(target_arch = "x86")]
#[verifier::spinoff_prover]
fn resume_zlib_header_schedule<'storage>(
    stream: &mut stream::InflateStreamView<'_, 'storage>,
    ptr: *const u8, start: Ghost<nat>, permission: Tracked<&'storage PointsToSlice<u8>>,
    offers: &[u32], mut outputs: Vec<Writer<'storage>>, frame: Ghost<StoredFrame>,
) -> (result: (Vec<Writer<'storage>>, Vec<Writer<'storage>>))
    requires
        zlib_header_io_phase(*old(stream), frame@, 0),
        ptr.addr() != 0,
        crate::reader_input::readable(ptr, 7, start@, Some(permission@)),
        crate::reader_input::bytes(7, start@, Some(permission@))
            == seq![0x78u8, 0x01u8] + frame_bytes(frame@).take(5),
        outputs.len() == offers.len() + 2,
        forall|i: int| 0 <= i < outputs.len() ==>
            (#[trigger] outputs@[i]).valid() && outputs@[i].filled_spec() == 0
                && outputs@[i].pointer_spec().addr() != 0 && outputs@[i].capacity_spec() <= u32::MAX,
    ensures
        zlib_header_io_phase(*final(stream), frame@, 7),
        frame@.payload.len() > 0 ==> zlib_output_pending(*final(stream), frame@, 0),
        zlib_output_resources_same(*final(stream), *old(stream)),
        final(stream).next_in.addr() == ptr.addr() + 7, final(stream).avail_in == 0,
        final(stream).data_type == if frame@.payload.len() == 0 { 64i32 } else { 320i32 },
        final(stream).next_out.addr() == final(stream).state.writer.pointer_spec().addr(),
        final(stream).next_out@.provenance == final(stream).state.writer.pointer_spec()@.provenance,
        final(stream).avail_out == final(stream).state.writer.capacity_spec(),
        final(stream).state.crc_fold == old(stream).state.crc_fold,
        final(stream).state.window.have_spec() == old(stream).state.window.have_spec(),
        final(stream).state.window.history() == old(stream).state.window.history(),
        result.0.len() > 0, result.0.len() + result.1.len() == outputs.len(),
        result.0@[0] == old(stream).state.writer,
        result.1@ == outputs@.take(result.1.len() as int),
        forall|i: int| 0 <= i < result.0.len() ==> (#[trigger] result.0@[i]).valid(),
        forall|i: int| 1 <= i < result.0.len() ==>
            #[trigger] result.0@[i] == outputs@[outputs.len() as int - i],
        final(stream).state.writer == outputs@[result.1.len() as int],
{
    let ghost initial = *stream;
    let ghost supplied = outputs@;
    let ghost wire = seq![0x78u8, 0x01u8] + frame_bytes(frame@).take(5);
    let tracked lender = permission.get();
    let mut retired: Vec<Writer<'storage>> = Vec::new();
    let mut accepted = 0usize;
    proof {
        assert(wire.len() == 7);
        assert(supplied.take(supplied.len() as int) =~= supplied);
    }
    vstd::layout::layout_for_type_is_valid::<u8>();
    while accepted < 7
        invariant
            initial == *old(stream),
            crate::stored_block_specs::body(frame@.body, frame@.payload),
            frame@.last,
            ptr.addr() != 0,
            crate::reader_input::readable(ptr, 7, start@, Some(lender)),
            crate::reader_input::bytes(7, start@, Some(lender)) == wire,
            wire == seq![0x78u8, 0x01u8] + frame_bytes(frame@).take(5), wire.len() == 7,
            accepted <= 7,
            zlib_header_io_phase(*stream, frame@, accepted as nat),
            zlib_output_resources_same(*stream, initial),
            stream.state.crc_fold == initial.state.crc_fold,
            stream.state.window.have_spec() == initial.state.window.have_spec(),
            stream.state.window.history() == initial.state.window.history(),
            supplied.len() == offers.len() + 2,
            outputs@ == supplied.take(outputs.len() as int),
            retired.len() + outputs.len() == supplied.len(),
            accepted < 2 ==> outputs.len() >= 2,
            accepted < 7 ==> outputs.len() > 0,
            forall|i: int| 0 <= i < supplied.len() ==>
                (#[trigger] supplied[i]).valid() && supplied[i].filled_spec() == 0
                    && supplied[i].pointer_spec().addr() != 0 && supplied[i].capacity_spec() <= u32::MAX,
            forall|i: int| 0 <= i < retired.len() ==> (#[trigger] retired@[i]).valid(),
            forall|i: int| 1 <= i < retired.len() ==>
                #[trigger] retired@[i] == supplied[supplied.len() as int - i],
            retired.len() == 0 ==> accepted == 0 && stream.state.writer == initial.state.writer,
            retired.len() > 0 ==> retired@[0] == initial.state.writer
                && stream.state.writer == supplied[outputs.len() as int]
                && stream.next_in.addr() == ptr.addr() + accepted && stream.avail_in == 0
                && stream.next_out.addr() == stream.state.writer.pointer_spec().addr()
                && stream.next_out@.provenance == stream.state.writer.pointer_spec()@.provenance
                && stream.avail_out == stream.state.writer.capacity_spec(),
            accepted == 7 ==> stream.data_type == if frame@.payload.len() == 0 { 64i32 } else { 320i32 },
        decreases outputs.len(),
    {
        let ghost before = *stream;
        let ghost previous_retired = retired@;
        let output = outputs.pop().unwrap();
        let remaining = if accepted < 2 { 2 - accepted } else { 7 - accepted };
        let amount = if outputs.len() < 2 { remaining }
            else { core::cmp::min(offers[outputs.len() - 2] as usize, remaining) };
        let ghost position = (start@ + accepted) as nat;
        proof {
            vstd::arithmetic::div_mod::lemma_small_mod(
                ptr.addr() as nat + accepted as nat, usize::MAX as nat + 1);
        }
        let next = ptr.wrapping_add(accepted);
        stream.next_in = next as *mut u8;
        stream.avail_in = amount as u32;
        proof {
            assert(crate::reader_input::readable(next, amount, position, Some(lender)));
            assert(crate::reader_input::bytes(amount, position, Some(lender))
                =~= wire.subrange(accepted as int, accepted as int + amount));
            assert(output == supplied[outputs.len() as int]);
            assert(outputs@ =~= supplied.take(outputs.len() as int));
        }
        let (previous, code) = if accepted < 2 {
            proof {
                assert(crate::reader_input::bytes(amount, position, Some(lender))
                    =~= seq![0x78u8, 0x01u8].skip(accepted as int).take(amount as int));
            }
            resume_zlib_header_fragment(stream, next, amount, Ghost(position),
                Tracked(Some(lender)), output, Ghost(accepted as nat))
        } else {
            proof {
                assert(crate::reader_input::bytes(amount, position, Some(lender))
                    =~= frame_bytes(frame@).skip(accepted as int - 2).take(amount as int));
            }
            resume_zlib_stored_header_fragment(stream, next, amount, Ghost(position),
                Tracked(Some(lender)), output, frame, Ghost(accepted as nat))
        };
        assert(code == crate::ReturnCode::BufError);
        retired.push(previous);
        accepted += amount;
        proof {
            assert(zlib_header_io_phase(*stream, frame@, accepted as nat));
            assert forall|i: int| 1 <= i < retired.len() implies
                #[trigger] retired@[i] == supplied[supplied.len() as int - i] by {
                if i < previous_retired.len() { assert(retired@[i] == previous_retired[i]); }
                else { assert(retired@[i] == before.state.writer); }
            }
        }
    }
    proof { assert(frame@.payload.take(0) =~= Seq::<u8>::empty()); }
    (retired, outputs)
}

#[cfg(target_arch = "x86")]
#[verifier::prophetic]
// RFC mapping: zlib (RFC 1950), sections 2.2 and 2.3 (header and ADLER32); DEFLATE (RFC 1951),
// sections 3.2.3 and 3.2.4 (final stored block).
// Internal partial-copy invariant: tracks remaining stored bytes and Adler-32 of the decoded
// prefix.
spec fn zlib_output_pending(stream: stream::InflateStreamView<'_, '_>, frame: StoredFrame, copied: nat) -> bool {
    &&& crate::stored_block_specs::body(frame.body, frame.payload)
    &&& frame.last
    &&& copied < frame.payload.len()
    &&& stream.total_in == 7 + copied
    &&& stream.total_out == copied
    &&& stream.state.total == copied
    &&& stream.state.mode == Mode::CopyBlock
    &&& stream.state.wrap == 5
    &&& stream.state.gzip_flags == 0
    &&& stream.state.flags.0 & 1 != 0
    &&& stream.state.error_message.is_none()
    &&& stream.state.length == frame.payload.len() - copied
    &&& stream.state.checksum as int == crate::specs::checksum(frame.payload.take(copied as int))
    &&& stream.state.bit_reader.cache_valid()
    &&& stream.state.bit_reader.clean_cache()
    &&& stream.state.bit_reader.count() == 0
    &&& stream.state.writer.valid()
    &&& stream.state.window.valid()
    &&& stream.state.window.ring_valid()
    &&& stream.state.window.storage_initialized()
}

#[cfg(target_arch = "x86")]
fn resume_zlib_stored_output_fragment<'storage>(
    stream: &mut stream::InflateStreamView<'_, 'storage>,
    ptr: *const u8, len: usize, start: Ghost<nat>,
    permission: Tracked<Option<&'storage PointsToSlice<u8>>>, mut output: Writer<'storage>,
    frame: Ghost<StoredFrame>, copied: Ghost<nat>, tail: Ghost<Seq<u8>>,
) -> (result: (Writer<'storage>, crate::ReturnCode))
    requires
        zlib_output_pending(*old(stream), frame@, copied@),
        ptr.addr() != 0, output.pointer_spec().addr() != 0,
        old(stream).next_in == ptr as *mut u8, old(stream).avail_in == len,
        crate::reader_input::readable(ptr, len, start@, permission@), len <= u32::MAX,
        crate::reader_input::bytes(len, start@, permission@)
            == frame@.payload.skip(copied@ as int) + tail@,
        output.valid(), output.filled_spec() == 0,
        output.capacity_spec() < frame@.payload.len() - copied@,
    ensures
        zlib_output_pending(*final(stream), frame@, copied@ + output.capacity_spec() as nat),
        result.0 == old(stream).state.writer, result.0.valid(),
        result.1 == crate::ReturnCode::BufError,
        final(stream).adler as int
            == crate::specs::checksum(frame@.payload.take(copied@ as int + output.capacity_spec())),
        final(stream).avail_in == len - output.capacity_spec(),
        final(stream).avail_out == 0, final(stream).data_type == 320,
        final(stream).next_in.addr() == ptr.addr() + output.capacity_spec(),
        final(stream).next_out.addr() == output.pointer_spec().addr() + output.capacity_spec(),
        final(stream).next_out@.provenance == output.pointer_spec()@.provenance,
        final(stream).msg == old(stream).msg, final(stream).alloc == old(stream).alloc,
        final(stream).reserved == old(stream).reserved,
        mut_ref_future(old(stream).state) == mut_ref_future(final(stream).state),
        final(stream).state.writer.pointer_spec() == output.pointer_spec(),
        final(stream).state.writer.capacity_spec() == output.capacity_spec(),
        final(stream).state.writer.released() == output.released(),
        final(stream).state.writer.filled_spec() == output.capacity_spec(),
        final(stream).state.writer.bytes()
            == frame@.payload.subrange(copied@ as int, copied@ as int + output.capacity_spec()),
        final(stream).state.bit_reader.source()
            == frame@.payload.skip(copied@ as int + output.capacity_spec()) + tail@,
        final(stream).state.window.pointer_spec() == old(stream).state.window.pointer_spec(),
        final(stream).state.window.capacity_spec() == old(stream).state.window.capacity_spec(),
        final(stream).state.window.size_spec() == old(stream).state.window.size_spec(),
        final(stream).state.window.released() == old(stream).state.window.released(),
        final(stream).state.window.owns_storage() == old(stream).state.window.owns_storage(),
        final(stream).state.window.have_spec()
            == if output.capacity_spec() >= old(stream).state.window.size_spec() - old(stream).state.window.have_spec() {
                old(stream).state.window.size_spec()
            } else { (old(stream).state.window.have_spec() + output.capacity_spec()) as usize },
        final(stream).state.window.history()
            == (old(stream).state.window.history()
                + frame@.payload.subrange(copied@ as int, copied@ as int + output.capacity_spec()))
                .skip(old(stream).state.window.have_spec() as int + output.capacity_spec()
                    - final(stream).state.window.have_spec()),
        final(stream).state.window.contents().skip(final(stream).state.window.size_spec() as int)
            == old(stream).state.window.contents().skip(old(stream).state.window.size_spec() as int),
        final(stream).state.allocation_start == old(stream).state.allocation_start,
        final(stream).state.total_allocation_size == old(stream).state.total_allocation_size,
{
    let ghost initial = *stream;
    let ghost prefix = frame@.payload.take(copied@ as int);
    let ghost fragment = frame@.payload.subrange(copied@ as int, copied@ as int + output.capacity_spec());
    let ghost joined = frame@.payload.take(copied@ as int + output.capacity_spec());
    proof {
        output.storage_len();
        stream.state.window.history_frame();
        frame_encoding(frame@);
        assert(prefix + fragment =~= joined);
        assert((1u32 & 0xffff) == 1 && ((1u32 >> 16) & 0xffff) == 0) by (bit_vector);
        if prefix.len() == 0 { assert(prefix =~= Seq::<u8>::empty()); }
        if joined.len() == 0 { assert(joined =~= Seq::<u8>::empty()); }
        assert(crate::specs::scalar_update(1, prefix) == crate::specs::checksum(prefix));
        assert(crate::specs::scalar_update(1, joined) == crate::specs::checksum(joined));
        crate::proofs::scalar_concatenation(1, prefix, fragment);
    }
    let capacity = output.capacity();
    stream.next_out = output.next_out() as *mut u8;
    stream.avail_out = capacity as u32;
    let entry = stream.entry_pointers_valid();
    assert(entry);
    unsafe {
        stream.state.prepare_call_input(ptr, len, crate::InflateFlush::Finish, start, permission);
    }
    let previous = stream.state.install_call_output(output, len, capacity);
    let action = stream.state.advance_stored(Mode::CopyBlock);
    assert(matches!(action, stored_dispatch::StoredAction::Yield));
    proof {
        stream.state.bit_reader.input_frame();
        stream.state.writer.storage_len();
        assert(stream.state.writer.bytes() =~= fragment);
        assert(stream.state.bit_reader.source()
            =~= frame@.payload.skip(copied@ as int + capacity) + tail@);
        assert(stream.state.writer.filled_spec() == capacity);
    }
    let ghost before_settlement = *stream;
    let (consumed, written) = stream.settle_adler_output();
    proof {
        assert(consumed == capacity && written == capacity);
        assert(before_settlement.state.writer.bytes().take(written as int) =~= fragment);
        assert(5u8 & 4 != 0) by (bit_vector);
        vstd::arithmetic::div_mod::lemma_small_mod(7 + copied@ + capacity as nat, core::ffi::c_ulong::MAX as nat + 1);
        vstd::arithmetic::div_mod::lemma_small_mod(copied@ + capacity as nat, usize::MAX as nat + 1);
        vstd::arithmetic::div_mod::lemma_small_mod(copied@ + capacity as nat, core::ffi::c_ulong::MAX as nat + 1);
        if initial.state.window.size_spec() == 0 && capacity == 0 {
            assert(fragment =~= Seq::<u8>::empty());
            assert(joined =~= prefix);
            assert(initial.state.window.history() =~= Seq::<u8>::empty());
        }
        assert(stream.state.checksum as int == crate::specs::checksum(joined));
    }
    let fragment_code = stream.finish_status(crate::ReturnCode::Ok, crate::InflateFlush::Finish, consumed, written);
    assert((0i32 | 64i32 | 256i32) == 320i32) by (bit_vector);
    (previous, fragment_code)
}

#[cfg(target_arch = "x86")]
#[verifier::prophetic]
// RFC mapping: zlib (RFC 1950), sections 2.2 and 2.3 (header and ADLER32); DEFLATE (RFC 1951),
// sections 3.2.3 and 3.2.4 (final stored block).
// Internal ownership frame for scoped zlib output calls. Allocation identity and borrowing are not
// RFC requirements.
spec fn zlib_output_resources_same(
    after: stream::InflateStreamView<'_, '_>, before: stream::InflateStreamView<'_, '_>,
) -> bool {
    &&& after.msg == before.msg
    &&& after.alloc == before.alloc
    &&& after.reserved == before.reserved
    &&& mut_ref_future(after.state) == mut_ref_future(before.state)
    &&& after.state.window.valid()
    &&& after.state.window.ring_valid()
    &&& after.state.window.storage_initialized()
    &&& after.state.window.pointer_spec() == before.state.window.pointer_spec()
    &&& after.state.window.capacity_spec() == before.state.window.capacity_spec()
    &&& after.state.window.size_spec() == before.state.window.size_spec()
    &&& after.state.window.released() == before.state.window.released()
    &&& after.state.window.owns_storage() == before.state.window.owns_storage()
    &&& after.state.window.contents().skip(after.state.window.size_spec() as int)
        == before.state.window.contents().skip(before.state.window.size_spec() as int)
    &&& after.state.allocation_start == before.state.allocation_start
    &&& after.state.total_allocation_size == before.state.total_allocation_size
}

#[cfg(target_arch = "x86")]
fn resume_zlib_stored_io_fragment<'storage>(
    stream: &mut stream::InflateStreamView<'_, 'storage>,
    ptr: *const u8, len: usize, start: Ghost<nat>,
    permission: Tracked<Option<&'storage PointsToSlice<u8>>>, mut output: Writer<'storage>,
    frame: Ghost<StoredFrame>, copied: Ghost<nat>, tail: Ghost<Seq<u8>>,
) -> (result: (Writer<'storage>, crate::ReturnCode, usize))
    requires
        zlib_output_pending(*old(stream), frame@, copied@),
        ptr.addr() != 0, output.pointer_spec().addr() != 0,
        old(stream).next_in == ptr as *mut u8, old(stream).avail_in == len,
        crate::reader_input::readable(ptr, len, start@, permission@), len <= u32::MAX,
        len <= frame@.payload.len() - copied@ + tail@.len(),
        crate::reader_input::bytes(len, start@, permission@)
            == (frame@.payload.skip(copied@ as int) + tail@).take(len as int),
        output.valid(), output.filled_spec() == 0, output.capacity_spec() <= u32::MAX,
        len < frame@.payload.len() - copied@ || output.capacity_spec() < frame@.payload.len() - copied@,
    ensures
        result.2 == vstd::math::min(len as int, output.capacity_spec() as int),
        zlib_output_pending(*final(stream), frame@, copied@ + result.2 as nat),
        zlib_output_resources_same(*final(stream), *old(stream)),
        result.0 == old(stream).state.writer, result.0.valid(),
        result.1 == crate::ReturnCode::BufError,
        final(stream).adler as int == crate::specs::checksum(frame@.payload.take(copied@ as int + result.2)),
        final(stream).avail_in == len - result.2,
        final(stream).avail_out == output.capacity_spec() - result.2,
        final(stream).data_type == 320,
        final(stream).next_in.addr() == ptr.addr() + result.2,
        final(stream).next_out.addr() == output.pointer_spec().addr() + result.2,
        final(stream).next_out@.provenance == output.pointer_spec()@.provenance,
        final(stream).state.writer.pointer_spec() == output.pointer_spec(),
        final(stream).state.writer.capacity_spec() == output.capacity_spec(),
        final(stream).state.writer.released() == output.released(),
        final(stream).state.writer.filled_spec() == result.2,
        final(stream).state.writer.bytes() == frame@.payload.subrange(copied@ as int, copied@ as int + result.2),
        final(stream).state.writer.contents().skip(result.2 as int) == output.contents().skip(result.2 as int),
        final(stream).state.bit_reader.source()
            == (frame@.payload.skip(copied@ as int) + tail@).take(len as int).skip(result.2 as int),
        final(stream).state.window.have_spec()
            == if result.2 >= old(stream).state.window.size_spec() - old(stream).state.window.have_spec() {
                old(stream).state.window.size_spec()
            } else { (old(stream).state.window.have_spec() + result.2) as usize },
        final(stream).state.window.history()
            == (old(stream).state.window.history()
                + frame@.payload.subrange(copied@ as int, copied@ as int + result.2))
                .skip(old(stream).state.window.have_spec() as int + result.2 - final(stream).state.window.have_spec()),
{
    let ghost initial = *stream;
    let capacity = output.capacity();
    let amount = core::cmp::min(len, capacity);
    let ghost prefix = frame@.payload.take(copied@ as int);
    let ghost fragment = frame@.payload.subrange(copied@ as int, copied@ as int + amount);
    let ghost joined = frame@.payload.take(copied@ as int + amount);
    proof {
        output.storage_len();
        stream.state.window.history_frame();
        frame_encoding(frame@);
        assert(amount < frame@.payload.len() - copied@);
        assert(prefix + fragment =~= joined);
        assert((1u32 & 0xffff) == 1 && ((1u32 >> 16) & 0xffff) == 0) by (bit_vector);
        if prefix.len() == 0 { assert(prefix =~= Seq::<u8>::empty()); }
        if joined.len() == 0 { assert(joined =~= Seq::<u8>::empty()); }
        assert(crate::specs::scalar_update(1, prefix) == crate::specs::checksum(prefix));
        assert(crate::specs::scalar_update(1, joined) == crate::specs::checksum(joined));
        crate::proofs::scalar_concatenation(1, prefix, fragment);
    }
    stream.next_out = output.next_out() as *mut u8;
    stream.avail_out = capacity as u32;
    let entry = stream.entry_pointers_valid();
    assert(entry);
    unsafe {
        stream.state.prepare_call_input(ptr, len, crate::InflateFlush::Finish, start, permission);
    }
    let previous = stream.state.install_call_output(output, len, capacity);
    let action = stream.state.advance_stored(Mode::CopyBlock);
    assert(matches!(action, stored_dispatch::StoredAction::Yield));
    proof {
        stream.state.bit_reader.input_frame();
        stream.state.writer.storage_len();
        assert(stream.state.writer.filled_spec() == amount);
        assert(stream.state.writer.bytes() =~= fragment);
    }
    let ghost before_settlement = *stream;
    let (consumed, written) = stream.settle_adler_output();
    proof {
        assert(consumed == amount && written == amount);
        assert(before_settlement.state.writer.bytes().take(written as int) =~= fragment);
        assert(5u8 & 4 != 0) by (bit_vector);
        vstd::arithmetic::div_mod::lemma_small_mod(7 + copied@ + amount as nat, core::ffi::c_ulong::MAX as nat + 1);
        vstd::arithmetic::div_mod::lemma_small_mod(copied@ + amount as nat, usize::MAX as nat + 1);
        vstd::arithmetic::div_mod::lemma_small_mod(copied@ + amount as nat, core::ffi::c_ulong::MAX as nat + 1);
        if initial.state.window.size_spec() == 0 && amount == 0 {
            assert(fragment =~= Seq::<u8>::empty());
            assert(joined =~= prefix);
            assert(initial.state.window.history() =~= Seq::<u8>::empty());
        }
        assert(stream.state.checksum as int == crate::specs::checksum(joined));
    }
    let io_code = stream.finish_status(crate::ReturnCode::Ok, crate::InflateFlush::Finish, consumed, written);
    assert((0i32 | 64i32 | 256i32) == 320i32) by (bit_vector);
    (previous, io_code, amount)
}

#[cfg(target_arch = "x86")]
#[verifier::prophetic]
// RFC mapping: zlib (RFC 1950), sections 2.2 and 2.3 (header and ADLER32); DEFLATE (RFC 1951),
// sections 3.2.3 and 3.2.4 (final stored block).
// Models acceptance or rejection of ADLER32 after one stored frame, with trailing input left
// unconsumed.
spec fn zlib_output_completed(
    stream: stream::InflateStreamView<'_, '_>, frame: StoredFrame, checksum: u32, tail: Seq<u8>,
) -> bool {
    let accepted = checksum as int == crate::specs::checksum(frame.payload);
    &&& stream.state.mode == if accepted { Mode::Done } else { Mode::Bad }
    &&& stream.state.error_message == if accepted { None } else { Some("incorrect data check\0") }
    &&& stream.total_in == 11 + frame.payload.len()
    &&& stream.total_out == frame.payload.len()
    &&& stream.state.total == frame.payload.len()
    &&& stream.adler as int == crate::specs::checksum(frame.payload)
    &&& stream.state.checksum as int == crate::specs::checksum(frame.payload)
    &&& stream.avail_in == tail.len()
    &&& stream.avail_out == stream.state.writer.capacity_spec() - stream.state.writer.filled_spec()
    &&& stream.data_type == if accepted { 64i32 } else { 96i32 }
    &&& stream.next_out.addr() == stream.state.writer.pointer_spec().addr() + stream.state.writer.filled_spec()
    &&& stream.next_out@.provenance == stream.state.writer.pointer_spec()@.provenance
    &&& stream.state.writer.valid()
    &&& stream.state.bit_reader.cache_valid()
    &&& stream.state.bit_reader.clean_cache()
    &&& stream.state.bit_reader.remaining() == tail.len()
    &&& stream.state.bit_reader.source() == tail
}

#[cfg(target_arch = "x86")]
#[verifier::prophetic]
// RFC mapping: zlib (RFC 1950), sections 2.2 and 2.3 (header and ADLER32); DEFLATE (RFC 1951),
// sections 3.2.3 and 3.2.4 (final stored block).
// Internal partial-trailer invariant: accumulates fewer than four ADLER32 bytes after the stored
// payload.
spec fn zlib_trailer_pending(
    stream: stream::InflateStreamView<'_, '_>, frame: StoredFrame, checksum: u32, accepted: nat,
) -> bool {
    &&& crate::stored_block_specs::body(frame.body, frame.payload)
    &&& frame.last
    &&& accepted < 4
    &&& stream.total_in == 7 + frame.payload.len() + accepted
    &&& stream.total_out == frame.payload.len()
    &&& stream.state.total == frame.payload.len()
    &&& stream.state.mode == Mode::Check
    &&& stream.state.wrap == 5
    &&& stream.state.gzip_flags == 0
    &&& stream.state.flags.0 & 1 != 0
    &&& stream.state.error_message.is_none()
    &&& stream.adler as int == crate::specs::checksum(frame.payload)
    &&& stream.state.checksum as int == crate::specs::checksum(frame.payload)
    &&& stream.state.bit_reader.cache_valid()
    &&& stream.state.bit_reader.clean_cache()
    &&& stream.state.bit_reader.count() == 8 * accepted
    &&& bits::buffered_bits(stream.state.bit_reader.word(), stream.state.bit_reader.count())
        == bits::input_bits(zlib_stored_checksum_bytes(checksum).take(accepted as int))
    &&& stream.state.bit_reader.remaining() == 0
    &&& stream.state.bit_reader.source() == Seq::<u8>::empty()
    &&& stream.data_type == 64 + 8 * accepted
    &&& stream.state.writer.valid()
    &&& stream.state.window.valid()
    &&& stream.state.window.ring_valid()
    &&& stream.state.window.storage_initialized()
    &&& stream.state.window.size_spec() > 0
}

#[cfg(target_arch = "x86")]
fn finish_zlib_stored_payload_prefix<'storage>(
    stream: &mut stream::InflateStreamView<'_, 'storage>,
    ptr: *const u8, len: usize, start: Ghost<nat>,
    permission: Tracked<Option<&'storage PointsToSlice<u8>>>, mut output: Writer<'storage>,
    frame: Ghost<StoredFrame>, copied: Ghost<nat>, checksum: Ghost<u32>, accepted: Ghost<nat>,
) -> (result: (Writer<'storage>, crate::ReturnCode))
    requires
        zlib_output_pending(*old(stream), frame@, copied@),
        old(stream).state.window.size_spec() > 0, accepted@ < 4,
        ptr.addr() != 0, output.pointer_spec().addr() != 0,
        old(stream).next_in == ptr as *mut u8, old(stream).avail_in == len,
        crate::reader_input::readable(ptr, len, start@, permission@), len <= u32::MAX,
        crate::reader_input::bytes(len, start@, permission@)
            == frame@.payload.skip(copied@ as int) + zlib_stored_checksum_bytes(checksum@).take(accepted@ as int),
        output.valid(), output.filled_spec() == 0,
        frame@.payload.len() - copied@ <= output.capacity_spec() <= u32::MAX,
    ensures
        zlib_trailer_pending(*final(stream), frame@, checksum@, accepted@),
        final(stream).avail_in == 0,
        zlib_output_resources_same(*final(stream), *old(stream)),
        result.0 == old(stream).state.writer, result.0.valid(),
        result.1 == crate::ReturnCode::BufError,
        final(stream).next_in.addr() == ptr.addr() + len,
        final(stream).next_out.addr() == output.pointer_spec().addr() + frame@.payload.len() - copied@,
        final(stream).next_out@.provenance == output.pointer_spec()@.provenance,
        final(stream).avail_out == output.capacity_spec() - (frame@.payload.len() - copied@),
        final(stream).state.writer.pointer_spec() == output.pointer_spec(),
        final(stream).state.writer.capacity_spec() == output.capacity_spec(),
        final(stream).state.writer.released() == output.released(),
        final(stream).state.writer.filled_spec() == frame@.payload.len() - copied@,
        final(stream).state.writer.bytes() == frame@.payload.skip(copied@ as int),
        final(stream).state.writer.contents().skip((frame@.payload.len() - copied@) as int)
            == output.contents().skip((frame@.payload.len() - copied@) as int),
        final(stream).state.window.have_spec()
            == if frame@.payload.len() - copied@ >= old(stream).state.window.size_spec() - old(stream).state.window.have_spec() {
                old(stream).state.window.size_spec()
            } else { (old(stream).state.window.have_spec() + frame@.payload.len() - copied@) as usize },
        final(stream).state.window.history()
            == (old(stream).state.window.history() + frame@.payload.skip(copied@ as int))
                .skip(old(stream).state.window.have_spec() as int + frame@.payload.len() - copied@
                    - final(stream).state.window.have_spec()),
{
    let ghost prefix = frame@.payload.take(copied@ as int);
    let ghost suffix = frame@.payload.skip(copied@ as int);
    let ghost trailer = zlib_stored_checksum_bytes(checksum@).take(accepted@ as int);
    proof {
        output.storage_len();
        stream.state.window.history_frame();
        frame_encoding(frame@);
        assert(crate::reader_input::bytes(len, start@, permission@).len() == len);
        assert(len == suffix.len() + accepted@);
        assert(prefix + suffix =~= frame@.payload);
        assert((1u32 & 0xffff) == 1 && ((1u32 >> 16) & 0xffff) == 0) by (bit_vector);
        if prefix.len() == 0 { assert(prefix =~= Seq::<u8>::empty()); }
        assert(crate::specs::scalar_update(1, prefix) == crate::specs::checksum(prefix));
        assert(crate::specs::scalar_update(1, frame@.payload) == crate::specs::checksum(frame@.payload));
        crate::proofs::scalar_concatenation(1, prefix, suffix);
    }
    let capacity = output.capacity();
    stream.next_out = output.next_out() as *mut u8;
    stream.avail_out = capacity as u32;
    let entry = stream.entry_pointers_valid();
    assert(entry);
    unsafe {
        stream.state.prepare_call_input(ptr, len, crate::InflateFlush::Finish, start, permission);
    }
    let previous = stream.state.install_call_output(output, len, capacity);
    let action = stream.state.advance_stored(Mode::CopyBlock);
    assert(matches!(action, stored_dispatch::StoredAction::Advance(Mode::Type)));
    proof {
        stream.state.bit_reader.input_frame();
        assert(stream.state.writer.bytes() =~= suffix);
        assert(stream.state.bit_reader.source() =~= trailer);
    }
    let action = stream.state.advance_block_type();
    assert(matches!(action, type_dispatch::TypeAction::Advance { next: Mode::Check, last: true }));
    let _ = stream.state.publish_dispatch(Mode::Check, crate::ReturnCode::Ok);
    proof { assert(bits::buffered_bits(stream.state.bit_reader.word(), 0) =~= Seq::<bool>::empty()); }
    let code = stream.state.finish_zlib_trailer();
    assert(code == crate::ReturnCode::Ok);
    proof {
        assert(bits::input_bits(trailer).take(8 * accepted@ as int) =~= bits::input_bits(trailer));
        assert(trailer.skip(accepted@ as int) =~= Seq::<u8>::empty());
    }
    let ghost before_settlement = *stream;
    let (consumed, written) = stream.settle_adler_output();
    proof {
        assert(consumed == len && written == suffix.len());
        assert(before_settlement.state.writer.bytes().take(written as int) =~= suffix);
        assert(5u8 & 4 != 0) by (bit_vector);
        vstd::arithmetic::div_mod::lemma_small_mod(7 + frame@.payload.len() + accepted@, core::ffi::c_ulong::MAX as nat + 1);
        vstd::arithmetic::div_mod::lemma_small_mod(frame@.payload.len(), usize::MAX as nat + 1);
        vstd::arithmetic::div_mod::lemma_small_mod(frame@.payload.len(), core::ffi::c_ulong::MAX as nat + 1);
        assert(stream.state.checksum as int == crate::specs::checksum(frame@.payload));
    }
    let payload_prefix_code = stream.finish_status(code, crate::InflateFlush::Finish, consumed, written);
    let ghost cached = stream.state.bit_reader.count();
    assert((cached as i32 | 64i32 | 0i32) == 64 + cached as i32) by (bit_vector)
        requires cached < 32;
    (previous, payload_prefix_code)
}

#[cfg(target_arch = "x86")]
fn resume_zlib_typed_trailer<'storage>(
    stream: &mut stream::InflateStreamView<'_, 'storage>,
    ptr: *const u8, len: usize, start: Ghost<nat>,
    permission: Tracked<Option<&'storage PointsToSlice<u8>>>, mut output: Writer<'storage>,
    frame: Ghost<StoredFrame>, checksum: Ghost<u32>, accepted: Ghost<nat>, tail: Ghost<Seq<u8>>,
) -> (result: (Writer<'storage>, crate::ReturnCode, usize))
    requires
        zlib_trailer_pending(*old(stream), frame@, checksum@, accepted@),
        ptr.addr() != 0, output.pointer_spec().addr() != 0,
        old(stream).next_in == ptr as *mut u8, old(stream).avail_in == len,
        crate::reader_input::readable(ptr, len, start@, permission@), len <= u32::MAX,
        len <= 4 - accepted@ + tail@.len(),
        crate::reader_input::bytes(len, start@, permission@)
            == (zlib_stored_checksum_bytes(checksum@).skip(accepted@ as int) + tail@).take(len as int),
        output.valid(), output.filled_spec() == 0, output.capacity_spec() <= u32::MAX,
    ensures
        result.2 == vstd::math::min(len as int, 4 - accepted@ as int),
        result.0 == old(stream).state.writer, result.0.valid(),
        result.1 == if len < 4 - accepted@ { crate::ReturnCode::BufError }
            else if checksum@ as int == crate::specs::checksum(frame@.payload) { crate::ReturnCode::StreamEnd }
            else { crate::ReturnCode::DataError },
        if len < 4 - accepted@ {
            zlib_trailer_pending(*final(stream), frame@, checksum@, accepted@ + len as nat)
        } else {
            zlib_output_completed(*final(stream), frame@, checksum@, tail@.take(len as int - (4 - accepted@ as int)))
        },
        zlib_output_resources_same(*final(stream), *old(stream)),
        final(stream).state.writer == output,
        final(stream).next_in.addr() == ptr.addr() + result.2,
        final(stream).next_out == output.pointer_spec(),
        final(stream).avail_in == len - result.2,
        final(stream).avail_out == output.capacity_spec(),
        final(stream).state.window.have_spec() == old(stream).state.window.have_spec(),
        final(stream).state.window.history() == old(stream).state.window.history(),
        final(stream).state.window.next_spec()
            == old(stream).state.window.next_spec() % old(stream).state.window.size_spec(),
{
    let ghost initial = *stream;
    let ghost trailer = zlib_stored_checksum_bytes(checksum@);
    let ghost supplied = (trailer.skip(accepted@ as int) + tail@).take(len as int);
    let ghost ready = len >= 4 - accepted@;
    proof {
        output.storage_len();
        stream.state.window.history_frame();
        frame_encoding(frame@);
        assert(output.bytes() =~= Seq::<u8>::empty());
        assert((1u32 & 0xffff) == 1 && ((1u32 >> 16) & 0xffff) == 0) by (bit_vector);
        if frame@.payload.len() == 0 { assert(frame@.payload =~= Seq::<u8>::empty()); }
        assert(crate::specs::scalar_update(1, frame@.payload) == crate::specs::checksum(frame@.payload));
        crate::proofs::scalar_concatenation(1, frame@.payload, Seq::empty());
        assert(frame@.payload + Seq::<u8>::empty() =~= frame@.payload);
        zlib_stored_checksum_wire(checksum@);
        crate::encoder_symbol_proofs::input_bits_concat(trailer.take(accepted@ as int), supplied);
        if ready {
            let rest = tail@.take(len as int - (4 - accepted@ as int));
            assert(trailer.take(accepted@ as int) + supplied =~= trailer + rest);
            assert(bits::input_bits(trailer + rest).take(32) =~= bits::input_bits(trailer));
            assert(bits::input_bits(trailer).take(32) =~= bits::input_bits(trailer));
            assert(crate::wrapper_word_specs::identifier(bits::input_bits(trailer + rest)) == Some(checksum@));
        } else {
            assert(trailer.take(accepted@ as int) + supplied =~= trailer.take(accepted@ as int + len));
        }
    }
    let capacity = output.capacity();
    stream.next_out = output.next_out() as *mut u8;
    stream.avail_out = capacity as u32;
    let entry = stream.entry_pointers_valid();
    assert(entry);
    unsafe {
        stream.state.prepare_call_input(ptr, len, crate::InflateFlush::Finish, start, permission);
    }
    let previous = stream.state.install_call_output(output, len, capacity);
    proof {
        assert(bits::buffered_bits(stream.state.bit_reader.word(), stream.state.bit_reader.count())
            + bits::input_bits(stream.state.bit_reader.source())
            =~= bits::input_bits(trailer.take(accepted@ as int) + supplied));
        assert(5u8 & 4 != 0) by (bit_vector);
    }
    let code = stream.state.finish_zlib_trailer();
    proof {
        stream.state.bit_reader.input_frame();
        assert(stream.state.checksum == initial.state.checksum);
        if ready {
            assert(stream.state.bit_reader.source()
                =~= tail@.take(len as int - (4 - accepted@ as int)));
        } else {
            assert(bits::input_bits(supplied).take(8 * len as int) =~= bits::input_bits(supplied));
            assert(stream.state.bit_reader.source() =~= Seq::<u8>::empty());
        }
    }
    let (consumed, written) = stream.settle_adler_output();
    proof {
        assert(consumed == vstd::math::min(len as int, 4 - accepted@ as int) && written == 0);
        assert(stream.state.writer.bytes().take(0) =~= Seq::<u8>::empty());
        assert(initial.state.window.history() + Seq::<u8>::empty() =~= initial.state.window.history());
        assert(initial.state.window.history().skip(0) =~= initial.state.window.history());
        vstd::arithmetic::div_mod::lemma_small_mod(
            7 + frame@.payload.len() + accepted@ + consumed as nat, core::ffi::c_ulong::MAX as nat + 1);
        vstd::arithmetic::div_mod::lemma_small_mod(frame@.payload.len(), usize::MAX as nat + 1);
        vstd::arithmetic::div_mod::lemma_small_mod(frame@.payload.len(), core::ffi::c_ulong::MAX as nat + 1);
    }
    let trailer_code = stream.finish_status(code, crate::InflateFlush::Finish, consumed, written);
    proof {
        if ready {
            assert((0i32 | 64i32 | 0i32) == 64i32 && (32i32 | 64i32 | 0i32) == 96i32) by (bit_vector);
        } else {
            let cached = stream.state.bit_reader.count();
            assert((cached as i32 | 64i32 | 0i32) == 64 + cached as i32) by (bit_vector)
                requires cached < 32;
        }
    }
    (previous, trailer_code, consumed)
}

#[cfg(target_arch = "x86")]
#[verifier::prophetic]
// RFC mapping: zlib (RFC 1950), sections 2.2 and 2.3 (header and ADLER32); DEFLATE (RFC 1951),
// sections 3.2.3 and 3.2.4 (final stored block).
// Combines partial stored-output and partial ADLER32-trailer states for the scoped member.
spec fn zlib_io_pending(
    stream: stream::InflateStreamView<'_, '_>, frame: StoredFrame, checksum: u32,
    consumed: nat, decoded: nat,
) -> bool {
    &&& consumed < frame.payload.len() + 4
    &&& stream.state.window.size_spec() > 0
    &&& if consumed < frame.payload.len() {
        consumed == decoded && zlib_output_pending(stream, frame, decoded)
    } else {
        decoded == frame.payload.len()
            && zlib_trailer_pending(stream, frame, checksum, (consumed - frame.payload.len()) as nat)
    }
}

#[cfg(target_arch = "x86")]
#[verifier::spinoff_prover]
fn resume_zlib_stored_io_step<'storage>(
    stream: &mut stream::InflateStreamView<'_, 'storage>,
    ptr: *const u8, len: usize, start: Ghost<nat>,
    permission: Tracked<Option<&'storage PointsToSlice<u8>>>, output: Writer<'storage>,
    frame: Ghost<StoredFrame>, checksum: Ghost<u32>, consumed: Ghost<nat>, decoded: Ghost<nat>,
    tail: Ghost<Seq<u8>>,
) -> (result: (Writer<'storage>, crate::ReturnCode, usize, usize))
    requires
        zlib_io_pending(*old(stream), frame@, checksum@, consumed@, decoded@),
        ptr.addr() != 0, output.pointer_spec().addr() != 0,
        old(stream).next_in == ptr as *mut u8, old(stream).avail_in == len,
        crate::reader_input::readable(ptr, len, start@, permission@), len <= u32::MAX,
        len <= frame@.payload.len() + 4 + tail@.len() - consumed@,
        crate::reader_input::bytes(len, start@, permission@)
            == (frame@.payload + zlib_stored_checksum_bytes(checksum@) + tail@)
                .skip(consumed@ as int).take(len as int),
        output.valid(), output.filled_spec() == 0, output.capacity_spec() <= u32::MAX,
    ensures
        result.0 == old(stream).state.writer, result.0.valid(),
        result.3 == vstd::math::min(frame@.payload.len() - decoded@,
            vstd::math::min(len as int, output.capacity_spec() as int)),
        result.2 == if result.3 < frame@.payload.len() - decoded@ { result.3 as int }
            else { vstd::math::min(len as int, frame@.payload.len() + 4 - consumed@) },
        result.1 == if consumed@ + result.2 < frame@.payload.len() + 4 { crate::ReturnCode::BufError }
            else if checksum@ as int == crate::specs::checksum(frame@.payload) { crate::ReturnCode::StreamEnd }
            else { crate::ReturnCode::DataError },
        if consumed@ + result.2 < frame@.payload.len() + 4 {
            zlib_io_pending(*final(stream), frame@, checksum@,
                consumed@ + result.2 as nat, decoded@ + result.3 as nat)
        } else {
            zlib_output_completed(*final(stream), frame@, checksum@, tail@.take(len as int - result.2))
        },
        zlib_output_resources_same(*final(stream), *old(stream)),
        final(stream).total_in == 7 + consumed@ + result.2,
        final(stream).total_out == decoded@ + result.3,
        final(stream).state.total == decoded@ + result.3,
        final(stream).adler as int == crate::specs::checksum(frame@.payload.take(decoded@ as int + result.3)),
        final(stream).next_in.addr() == ptr.addr() + result.2,
        final(stream).next_out.addr() == output.pointer_spec().addr() + result.3,
        final(stream).next_out@.provenance == output.pointer_spec()@.provenance,
        final(stream).avail_in == len - result.2,
        final(stream).avail_out == output.capacity_spec() - result.3,
        final(stream).state.writer.valid(),
        final(stream).state.writer.pointer_spec() == output.pointer_spec(),
        final(stream).state.writer.capacity_spec() == output.capacity_spec(),
        final(stream).state.writer.released() == output.released(),
        final(stream).state.writer.filled_spec() == result.3,
        final(stream).state.writer.bytes() == frame@.payload.subrange(decoded@ as int, decoded@ as int + result.3),
        final(stream).state.writer.contents().skip(result.3 as int) == output.contents().skip(result.3 as int),
{
    let ghost trailer = zlib_stored_checksum_bytes(checksum@);
    let ghost wire = frame@.payload + trailer + tail@;
    proof { zlib_stored_checksum_wire(checksum@); }
    if matches!(stream.state.mode, Mode::CopyBlock) {
        let remaining = stream.state.length;
        let capacity = output.capacity();
        proof {
            assert(consumed@ == decoded@);
            assert(wire.skip(consumed@ as int) =~= frame@.payload.skip(decoded@ as int) + (trailer + tail@));
        }
        if len < remaining || capacity < remaining {
            let (previous, code, amount) = resume_zlib_stored_io_fragment(
                stream, ptr, len, start, permission, output, frame, decoded, Ghost(trailer + tail@));
            (previous, code, amount, amount)
        } else if len - remaining < 4 {
            let ghost accepted = (len - remaining) as nat;
            proof {
                assert(wire.skip(consumed@ as int).take(len as int)
                    =~= frame@.payload.skip(decoded@ as int) + trailer.take(accepted as int));
                assert(frame@.payload.subrange(decoded@ as int, frame@.payload.len() as int)
                    =~= frame@.payload.skip(decoded@ as int));
                assert(frame@.payload.take(frame@.payload.len() as int) =~= frame@.payload);
            }
            let (previous, code) = finish_zlib_stored_payload_prefix(
                stream, ptr, len, start, permission, output, frame, decoded, checksum, Ghost(accepted));
            (previous, code, len, remaining)
        } else {
            let ghost offered_tail = tail@.take(len as int - remaining - 4);
            proof {
                assert(wire.skip(consumed@ as int).take(len as int)
                    =~= frame@.payload.skip(decoded@ as int) + trailer + offered_tail);
                assert(frame@.payload.subrange(decoded@ as int, frame@.payload.len() as int)
                    =~= frame@.payload.skip(decoded@ as int));
                assert(frame@.payload.take(frame@.payload.len() as int) =~= frame@.payload);
            }
            let (previous, code) = resume_zlib_stored_output(
                stream, ptr, len, start, permission, output, frame, decoded, checksum, Ghost(offered_tail));
            (previous, code, remaining + 4, remaining)
        }
    } else {
        let ghost accepted = (consumed@ - frame@.payload.len()) as nat;
        proof {
            output.storage_len();
            assert(decoded@ == frame@.payload.len());
            assert(wire.skip(consumed@ as int) =~= trailer.skip(accepted as int) + tail@);
            assert(frame@.payload.subrange(decoded@ as int, decoded@ as int) =~= Seq::<u8>::empty());
            assert(output.bytes() =~= Seq::<u8>::empty());
            assert(frame@.payload.take(frame@.payload.len() as int) =~= frame@.payload);
        }
        let (previous, code, used) = resume_zlib_typed_trailer(
            stream, ptr, len, start, permission, output, frame, checksum, Ghost(accepted), tail);
        (previous, code, used, 0)
    }
}

#[cfg(target_arch = "x86")]
#[verifier::spinoff_prover]
fn resume_zlib_stored_outputs<'storage>(
    stream: &mut stream::InflateStreamView<'_, 'storage>,
    ptr: *const u8, len: usize, start: Ghost<nat>,
    permission: Tracked<&'storage PointsToSlice<u8>>, mut outputs: Vec<Writer<'storage>>,
    frame: Ghost<StoredFrame>, mut copied: usize, checksum: Ghost<u32>, tail: Ghost<Seq<u8>>,
) -> (result: (Vec<Writer<'storage>>, Vec<Writer<'storage>>, crate::ReturnCode))
    requires
        zlib_output_pending(*old(stream), frame@, copied as nat),
        ptr.addr() != 0, len <= u32::MAX,
        crate::reader_input::readable(ptr, len, start@, Some(permission@)),
        crate::reader_input::bytes(len, start@, Some(permission@))
            == frame@.payload.skip(copied as int) + zlib_stored_checksum_bytes(checksum@) + tail@,
        outputs.len() > 0,
        stored_output_schedule_cases::capacity_sum(outputs@) >= frame@.payload.len() - copied,
        forall|i: int| 0 <= i < outputs.len() ==>
            (#[trigger] outputs@[i]).valid() && outputs@[i].filled_spec() == 0
                && outputs@[i].pointer_spec().addr() != 0 && outputs@[i].capacity_spec() <= u32::MAX,
    ensures
        zlib_output_completed(*final(stream), frame@, checksum@, tail@),
        zlib_output_resources_same(*final(stream), *old(stream)),
        result.2 == if checksum@ as int == crate::specs::checksum(frame@.payload) {
            crate::ReturnCode::StreamEnd
        } else { crate::ReturnCode::DataError },
        final(stream).next_in.addr() == ptr.addr() + frame@.payload.len() - copied + 4,
        result.0.len() > 0, result.0.len() + result.1.len() == outputs.len(),
        result.0@[0] == old(stream).state.writer,
        result.1@ == outputs@.take(result.1.len() as int),
        forall|i: int| 0 <= i < result.0.len() ==> (#[trigger] result.0@[i]).valid(),
        forall|i: int| 1 <= i < result.0.len() ==>
            stored_output_schedule_cases::same_storage(#[trigger] result.0@[i], outputs@[outputs.len() as int - i])
                && result.0@[i].filled_spec() == outputs@[outputs.len() as int - i].capacity_spec(),
        stored_output_schedule_cases::same_storage(final(stream).state.writer, outputs@[result.1.len() as int]),
        final(stream).state.writer.contents().skip(final(stream).state.writer.filled_spec() as int)
            == outputs@[result.1.len() as int].contents().skip(final(stream).state.writer.filled_spec() as int),
        stored_output_schedule_cases::output_bytes(result.0@.skip(1)) + final(stream).state.writer.bytes()
            == frame@.payload.skip(copied as int),
{
    let ghost initial = *stream;
    let ghost supplied = outputs@;
    let first_copied = copied;
    let ghost trailer = zlib_stored_checksum_bytes(checksum@);
    let ghost input = frame@.payload.skip(copied as int) + trailer + tail@;
    let tracked lender = permission.get();
    let mut retired: Vec<Writer<'storage>> = Vec::new();
    let mut done = false;
    let mut result_code = crate::ReturnCode::BufError;
    proof {
        stream.state.window.history_frame();
        frame_encoding(frame@);
        assert(copied < frame@.payload.len());
        assert(crate::reader_input::bytes(len, start@, Some(lender)).len() == len);
        assert(input.len() == frame@.payload.len() - copied + 4 + tail@.len());
        assert(supplied.take(supplied.len() as int) =~= supplied);
        assert(frame@.payload.subrange(copied as int, copied as int) =~= Seq::<u8>::empty());
    }
    vstd::layout::layout_for_type_is_valid::<u8>();
    while outputs.len() > 0 && !done
        invariant
            initial == *old(stream),
            crate::stored_block_specs::body(frame@.body, frame@.payload), frame@.last,
            frame@.payload.len() <= 65535,
            ptr.addr() != 0, len <= u32::MAX,
            crate::reader_input::readable(ptr, len, start@, Some(lender)),
            crate::reader_input::bytes(len, start@, Some(lender)) == input,
            input == frame@.payload.skip(first_copied as int) + trailer + tail@,
            trailer == zlib_stored_checksum_bytes(checksum@), trailer.len() == 4,
            len == frame@.payload.len() - first_copied + 4 + tail@.len(),
            first_copied <= copied <= frame@.payload.len(),
            stream.state.total == copied,
            !done ==> zlib_output_pending(*stream, frame@, copied as nat),
            done ==> zlib_output_completed(*stream, frame@, checksum@, tail@)
                && copied == frame@.payload.len()
                && result_code == if checksum@ as int == crate::specs::checksum(frame@.payload) {
                    crate::ReturnCode::StreamEnd
                } else { crate::ReturnCode::DataError },
            zlib_output_resources_same(*stream, initial),
            stream.state.writer.valid(),
            retired.len() > 0 ==>
                stream.next_in.addr() == ptr.addr() + copied - first_copied + if done { 4int } else { 0int },
            outputs@ == supplied.take(outputs.len() as int),
            retired.len() + outputs.len() == supplied.len(),
            forall|i: int| 0 <= i < supplied.len() ==>
                (#[trigger] supplied[i]).valid() && supplied[i].filled_spec() == 0
                    && supplied[i].pointer_spec().addr() != 0 && supplied[i].capacity_spec() <= u32::MAX,
            forall|i: int| 0 <= i < retired.len() ==> (#[trigger] retired@[i]).valid(),
            forall|i: int| 1 <= i < retired.len() ==>
                stored_output_schedule_cases::same_storage(#[trigger] retired@[i], supplied[supplied.len() as int - i])
                    && retired@[i].filled_spec() == supplied[supplied.len() as int - i].capacity_spec(),
            retired.len() == 0 ==> stream.state.writer == initial.state.writer && copied == first_copied,
            retired.len() > 0 ==> retired@[0] == initial.state.writer
                && stored_output_schedule_cases::same_storage(stream.state.writer, supplied[outputs.len() as int])
                && stream.state.writer.contents().skip(stream.state.writer.filled_spec() as int)
                    == supplied[outputs.len() as int].contents().skip(stream.state.writer.filled_spec() as int),
            !done && retired.len() > 0 ==> stream.state.writer.filled_spec() == stream.state.writer.capacity_spec(),
            !done ==> stored_output_schedule_cases::capacity_sum(outputs@) >= frame@.payload.len() - copied,
            frame@.payload.subrange(first_copied as int, copied as int)
                == if retired.len() == 0 { Seq::<u8>::empty() } else {
                    stored_output_schedule_cases::output_bytes(retired@.skip(1)) + stream.state.writer.bytes()
                },
        decreases outputs.len(),
    {
        let ghost before = *stream;
        let ghost previous_retired = retired@;
        let ghost previous_outputs = outputs@;
        let output = outputs.pop().unwrap();
        let capacity = output.capacity();
        proof { output.storage_len(); }
        let offset = copied - first_copied;
        let ghost position = (start@ + offset) as nat;
        proof {
            vstd::arithmetic::div_mod::lemma_small_mod(ptr.addr() as nat + offset as nat, usize::MAX as nat + 1);
        }
        let next = ptr.wrapping_add(offset);
        let remaining = len - offset;
        stream.next_in = next as *mut u8;
        stream.avail_in = remaining as u32;
        proof {
            assert(crate::reader_input::readable(next, remaining, position, Some(lender)));
            assert(lender.values(position, remaining as nat)
                =~= lender.values(start@, len as nat).skip(offset as int));
            assert(input.skip(offset as int)
                =~= frame@.payload.skip(copied as int) + trailer + tail@);
            assert(crate::reader_input::bytes(remaining, position, Some(lender))
                =~= frame@.payload.skip(copied as int) + trailer + tail@);
            assert(frame@.payload.skip(copied as int) + trailer + tail@
                =~= frame@.payload.skip(copied as int) + (trailer + tail@));
            assert(output == supplied[outputs.len() as int]);
            assert(outputs@ =~= supplied.take(outputs.len() as int));
            assert(previous_outputs.drop_last() =~= outputs@);
            assert(previous_outputs.last() == output);
        }
        let (previous, code) = if capacity < stream.state.length {
            resume_zlib_stored_output_fragment(stream, next, remaining, Ghost(position),
                Tracked(Some(lender)), output, frame, Ghost(copied as nat), Ghost(trailer + tail@))
        } else {
            done = true;
            resume_zlib_stored_output(stream, next, remaining, Ghost(position),
                Tracked(Some(lender)), output, frame, Ghost(copied as nat), checksum, tail)
        };
        result_code = code;
        retired.push(previous);
        let next_copied = stream.state.total;
        proof {
            if previous_retired.len() == 0 {
                assert(retired@.skip(1) =~= Seq::<Writer<'storage>>::empty());
            } else {
                assert(retired@.skip(1).drop_last() =~= previous_retired.skip(1));
                assert(retired@.skip(1).last() == before.state.writer);
            }
            assert(stream.state.writer.bytes() =~= frame@.payload.subrange(copied as int, next_copied as int));
            assert(frame@.payload.subrange(first_copied as int, copied as int)
                + frame@.payload.subrange(copied as int, next_copied as int)
                =~= frame@.payload.subrange(first_copied as int, next_copied as int));
            assert(stored_output_schedule_cases::output_bytes(retired@.skip(1)) + stream.state.writer.bytes()
                =~= frame@.payload.subrange(first_copied as int, next_copied as int));
            assert forall|i: int| 1 <= i < retired.len() implies
                stored_output_schedule_cases::same_storage(#[trigger] retired@[i], supplied[supplied.len() as int - i])
                    && retired@[i].filled_spec() == supplied[supplied.len() as int - i].capacity_spec() by {
                if i < previous_retired.len() { assert(retired@[i] == previous_retired[i]); }
                else { assert(retired@[i] == before.state.writer); }
            }
            if !done {
                stream.state.writer.storage_len();
                assert(stream.state.writer.contents().skip(capacity as int) =~= Seq::empty());
                assert(output.contents().skip(capacity as int) =~= Seq::empty());
            }
        }
        copied = next_copied;
    }
    proof {
        assert(done);
        assert(frame@.payload.subrange(first_copied as int, copied as int)
            =~= frame@.payload.skip(first_copied as int));
    }
    (retired, outputs, result_code)
}

#[cfg(target_arch = "x86")]
#[verifier::spinoff_prover]
#[verifier::rlimit(40)]
fn resume_zlib_stored_io_schedule<'storage>(
    stream: &mut stream::InflateStreamView<'_, 'storage>,
    ptr: *const u8, len: usize, start: Ghost<nat>, permission: Tracked<&'storage PointsToSlice<u8>>,
    offers: &[u32], mut outputs: Vec<Writer<'storage>>,
    frame: Ghost<StoredFrame>, checksum: Ghost<u32>, mut consumed: usize, mut decoded: usize,
    tail: Ghost<Seq<u8>>,
) -> (result: (Vec<Writer<'storage>>, Vec<Writer<'storage>>, crate::ReturnCode))
    requires
        zlib_io_pending(*old(stream), frame@, checksum@, consumed as nat, decoded as nat),
        ptr.addr() != 0, len <= u32::MAX,
        crate::reader_input::readable(ptr, len, start@, Some(permission@)),
        crate::reader_input::bytes(len, start@, Some(permission@))
            == (frame@.payload + zlib_stored_checksum_bytes(checksum@) + tail@).skip(consumed as int),
        outputs.len() > 0, outputs.len() == offers.len(),
        outputs@[0].capacity_spec() >= frame@.payload.len() - decoded,
        forall|i: int| 0 <= i < outputs.len() ==>
            (#[trigger] outputs@[i]).valid() && outputs@[i].filled_spec() == 0
                && outputs@[i].pointer_spec().addr() != 0 && outputs@[i].capacity_spec() <= u32::MAX,
    ensures
        zlib_output_completed(*final(stream), frame@, checksum@, tail@.take(final(stream).avail_in as int)),
        final(stream).avail_in <= tail@.len(),
        result.1.len() == 0 ==> final(stream).avail_in == tail@.len(),
        zlib_output_resources_same(*final(stream), *old(stream)),
        result.2 == if checksum@ as int == crate::specs::checksum(frame@.payload) {
            crate::ReturnCode::StreamEnd
        } else { crate::ReturnCode::DataError },
        final(stream).next_in.addr() == ptr.addr() + frame@.payload.len() + 4 - consumed,
        result.0.len() > 0, result.0.len() + result.1.len() == outputs.len(),
        result.0@[0] == old(stream).state.writer,
        result.1@ == outputs@.take(result.1.len() as int),
        forall|i: int| 0 <= i < result.0.len() ==> (#[trigger] result.0@[i]).valid(),
        forall|i: int| 1 <= i < result.0.len() ==>
            stored_output_schedule_cases::same_storage(#[trigger] result.0@[i], outputs@[outputs.len() as int - i])
                && result.0@[i].contents().skip(result.0@[i].filled_spec() as int)
                    == outputs@[outputs.len() as int - i].contents().skip(result.0@[i].filled_spec() as int),
        stored_output_schedule_cases::same_storage(final(stream).state.writer, outputs@[result.1.len() as int]),
        final(stream).state.writer.contents().skip(final(stream).state.writer.filled_spec() as int)
            == outputs@[result.1.len() as int].contents().skip(final(stream).state.writer.filled_spec() as int),
        stored_output_schedule_cases::output_bytes(result.0@.skip(1)) + final(stream).state.writer.bytes()
            == frame@.payload.skip(decoded as int),
{
    let ghost initial = *stream;
    let ghost supplied = outputs@;
    let first_consumed = consumed;
    let first_decoded = decoded;
    let ghost wire = frame@.payload + zlib_stored_checksum_bytes(checksum@) + tail@;
    let tracked lender = permission.get();
    let mut retired: Vec<Writer<'storage>> = Vec::new();
    let mut done = false;
    let mut result_code = crate::ReturnCode::BufError;
    proof {
        stream.state.window.history_frame();
        frame_encoding(frame@);
        zlib_stored_checksum_wire(checksum@);
        assert(crate::reader_input::bytes(len, start@, Some(lender)).len() == len);
        assert(supplied.take(supplied.len() as int) =~= supplied);
        assert(frame@.payload.subrange(decoded as int, decoded as int) =~= Seq::<u8>::empty());
    }
    vstd::layout::layout_for_type_is_valid::<u8>();
    while outputs.len() > 0 && !done
        invariant
            initial == *old(stream),
            crate::stored_block_specs::body(frame@.body, frame@.payload), frame@.last,
            frame@.payload.len() <= 65535,
            ptr.addr() != 0, len <= u32::MAX,
            crate::reader_input::readable(ptr, len, start@, Some(lender)),
            crate::reader_input::bytes(len, start@, Some(lender)) == wire.skip(first_consumed as int),
            wire == frame@.payload + zlib_stored_checksum_bytes(checksum@) + tail@,
            wire.len() == frame@.payload.len() + 4 + tail@.len(),
            len == wire.len() - first_consumed,
            first_consumed <= consumed <= frame@.payload.len() + 4,
            first_decoded <= decoded <= frame@.payload.len(),
            stream.state.total == decoded,
            !done ==> zlib_io_pending(*stream, frame@, checksum@, consumed as nat, decoded as nat)
                && outputs.len() > 0,
            done ==> zlib_output_completed(*stream, frame@, checksum@, tail@.take(stream.avail_in as int))
                && stream.avail_in <= tail@.len()
                && consumed == frame@.payload.len() + 4 && decoded == frame@.payload.len()
                && result_code == if checksum@ as int == crate::specs::checksum(frame@.payload) {
                    crate::ReturnCode::StreamEnd
                } else { crate::ReturnCode::DataError },
            done && outputs.len() == 0 ==> stream.avail_in == tail@.len(),
            zlib_output_resources_same(*stream, initial),
            stream.state.writer.valid(),
            retired.len() > 0 ==> stream.next_in.addr() == ptr.addr() + consumed - first_consumed,
            supplied.len() == offers.len(), supplied.len() > 0,
            supplied[0].capacity_spec() >= frame@.payload.len() - first_decoded,
            outputs@ == supplied.take(outputs.len() as int),
            retired.len() + outputs.len() == supplied.len(),
            forall|i: int| 0 <= i < supplied.len() ==>
                (#[trigger] supplied[i]).valid() && supplied[i].filled_spec() == 0
                    && supplied[i].pointer_spec().addr() != 0 && supplied[i].capacity_spec() <= u32::MAX,
            forall|i: int| 0 <= i < retired.len() ==> (#[trigger] retired@[i]).valid(),
            forall|i: int| 1 <= i < retired.len() ==>
                stored_output_schedule_cases::same_storage(#[trigger] retired@[i], supplied[supplied.len() as int - i])
                    && retired@[i].contents().skip(retired@[i].filled_spec() as int)
                        == supplied[supplied.len() as int - i].contents().skip(retired@[i].filled_spec() as int),
            retired.len() == 0 ==> stream.state.writer == initial.state.writer
                && decoded == first_decoded && consumed == first_consumed,
            retired.len() > 0 ==> retired@[0] == initial.state.writer
                && stored_output_schedule_cases::same_storage(stream.state.writer, supplied[outputs.len() as int])
                && stream.state.writer.contents().skip(stream.state.writer.filled_spec() as int)
                    == supplied[outputs.len() as int].contents().skip(stream.state.writer.filled_spec() as int),
            frame@.payload.subrange(first_decoded as int, decoded as int)
                == if retired.len() == 0 { Seq::<u8>::empty() } else {
                    stored_output_schedule_cases::output_bytes(retired@.skip(1)) + stream.state.writer.bytes()
                },
        decreases outputs.len(),
    {
        let ghost before = *stream;
        let ghost previous_retired = retired@;
        let output = outputs.pop().unwrap();
        let offset = consumed - first_consumed;
        let ghost position = (start@ + offset) as nat;
        proof {
            vstd::arithmetic::div_mod::lemma_small_mod(ptr.addr() as nat + offset as nat, usize::MAX as nat + 1);
        }
        let next = ptr.wrapping_add(offset);
        let offered = if outputs.len() == 0 { len - offset }
            else { core::cmp::min(offers[outputs.len()] as usize, len - offset) };
        stream.next_in = next as *mut u8;
        stream.avail_in = offered as u32;
        proof {
            assert(crate::reader_input::readable(next, offered, position, Some(lender)));
            assert(lender.values(position, offered as nat)
                =~= lender.values(start@, len as nat).subrange(offset as int, offset as int + offered));
            assert(crate::reader_input::bytes(offered, position, Some(lender))
                =~= wire.skip(consumed as int).take(offered as int));
            assert(output == supplied[outputs.len() as int]);
            assert(outputs@ =~= supplied.take(outputs.len() as int));
        }
        let (previous, code, used, written) = resume_zlib_stored_io_step(
            stream, next, offered, Ghost(position), Tracked(Some(lender)), output,
            frame, checksum, Ghost(consumed as nat), Ghost(decoded as nat), tail);
        done = !matches!(code, crate::ReturnCode::BufError);
        result_code = code;
        retired.push(previous);
        proof {
            if previous_retired.len() == 0 {
                assert(retired@.skip(1) =~= Seq::<Writer<'storage>>::empty());
            } else {
                assert(retired@.skip(1).drop_last() =~= previous_retired.skip(1));
                assert(retired@.skip(1).last() == before.state.writer);
            }
            assert(frame@.payload.subrange(first_decoded as int, decoded as int)
                + frame@.payload.subrange(decoded as int, decoded as int + written)
                =~= frame@.payload.subrange(first_decoded as int, decoded as int + written));
            assert(stored_output_schedule_cases::output_bytes(retired@.skip(1)) + stream.state.writer.bytes()
                =~= frame@.payload.subrange(first_decoded as int, decoded as int + written));
            assert forall|i: int| 1 <= i < retired.len() implies
                stored_output_schedule_cases::same_storage(#[trigger] retired@[i], supplied[supplied.len() as int - i])
                    && retired@[i].contents().skip(retired@[i].filled_spec() as int)
                        == supplied[supplied.len() as int - i].contents().skip(retired@[i].filled_spec() as int) by {
                if i < previous_retired.len() { assert(retired@[i] == previous_retired[i]); }
                else { assert(retired@[i] == before.state.writer); }
            }
            if outputs.len() == 0 { assert(done); }
        }
        consumed += used;
        decoded += written;
    }
    proof {
        assert(done);
        assert(frame@.payload.subrange(first_decoded as int, decoded as int)
            =~= frame@.payload.skip(first_decoded as int));
    }
    (retired, outputs, result_code)
}

#[cfg(target_arch = "x86")]
#[verifier::spinoff_prover]
fn resume_zlib_stored_io_prefixes<'storage>(
    stream: &mut stream::InflateStreamView<'_, 'storage>,
    ptr: *const u8, len: usize, start: Ghost<nat>, permission: Tracked<&'storage PointsToSlice<u8>>,
    offers: &[u32], mut outputs: Vec<Writer<'storage>>, last_output: Writer<'storage>,
    frame: Ghost<StoredFrame>, mut copied: usize, checksum: Ghost<u32>, tail: Ghost<Seq<u8>>,
) -> (result: (Vec<Writer<'storage>>, crate::ReturnCode))
    requires
        zlib_output_pending(*old(stream), frame@, copied as nat),
        ptr.addr() != 0, len <= u32::MAX,
        crate::reader_input::readable(ptr, len, start@, Some(permission@)),
        crate::reader_input::bytes(len, start@, Some(permission@))
            == frame@.payload.skip(copied as int) + zlib_stored_checksum_bytes(checksum@) + tail@,
        outputs.len() == offers.len(),
        forall|i: int| 0 <= i < outputs.len() ==>
            (#[trigger] outputs@[i]).valid() && outputs@[i].filled_spec() == 0
                && outputs@[i].pointer_spec().addr() != 0 && outputs@[i].capacity_spec() <= u32::MAX,
        last_output.valid(), last_output.filled_spec() == 0, last_output.pointer_spec().addr() != 0,
        frame@.payload.len() - copied <= last_output.capacity_spec() <= u32::MAX,
    ensures
        zlib_output_completed(*final(stream), frame@, checksum@, tail@),
        zlib_output_resources_same(*final(stream), *old(stream)),
        result.1 == if checksum@ as int == crate::specs::checksum(frame@.payload) {
            crate::ReturnCode::StreamEnd
        } else { crate::ReturnCode::DataError },
        final(stream).next_in.addr() == ptr.addr() + frame@.payload.len() - copied + 4,
        result.0.len() == outputs.len() + 1, result.0@[0] == old(stream).state.writer,
        forall|i: int| 0 <= i < result.0.len() ==> (#[trigger] result.0@[i]).valid(),
        forall|i: int| 1 <= i < result.0.len() ==>
            stored_output_schedule_cases::same_storage(#[trigger] result.0@[i], outputs@[outputs.len() as int - i])
                && result.0@[i].contents().skip(result.0@[i].filled_spec() as int)
                    == outputs@[outputs.len() as int - i].contents().skip(result.0@[i].filled_spec() as int),
        stored_output_schedule_cases::same_storage(final(stream).state.writer, last_output),
        final(stream).state.writer.contents().skip(final(stream).state.writer.filled_spec() as int)
            == last_output.contents().skip(final(stream).state.writer.filled_spec() as int),
        stored_output_schedule_cases::output_bytes(result.0@.skip(1)) + final(stream).state.writer.bytes()
            == frame@.payload.skip(copied as int),
{
    let ghost initial = *stream;
    let ghost supplied = outputs@;
    let first_copied = copied;
    let ghost trailer = zlib_stored_checksum_bytes(checksum@);
    let ghost input = frame@.payload.skip(copied as int) + trailer + tail@;
    let tracked lender = permission.get();
    let mut retired: Vec<Writer<'storage>> = Vec::new();
    proof {
        stream.state.window.history_frame();
        frame_encoding(frame@);
        assert(crate::reader_input::bytes(len, start@, Some(lender)).len() == len);
        assert(input.len() == frame@.payload.len() - copied + 4 + tail@.len());
        assert(supplied.take(supplied.len() as int) =~= supplied);
        assert(frame@.payload.subrange(copied as int, copied as int) =~= Seq::<u8>::empty());
    }
    vstd::layout::layout_for_type_is_valid::<u8>();
    while outputs.len() > 0
        invariant
            initial == *old(stream),
            zlib_output_pending(*stream, frame@, copied as nat),
            zlib_output_resources_same(*stream, initial),
            first_copied <= copied < frame@.payload.len() <= 65535,
            ptr.addr() != 0, len <= u32::MAX,
            crate::reader_input::readable(ptr, len, start@, Some(lender)),
            crate::reader_input::bytes(len, start@, Some(lender)) == input,
            input == frame@.payload.skip(first_copied as int) + trailer + tail@,
            trailer == zlib_stored_checksum_bytes(checksum@), trailer.len() == 4,
            len == frame@.payload.len() - first_copied + 4 + tail@.len(),
            last_output.valid(), last_output.filled_spec() == 0, last_output.pointer_spec().addr() != 0,
            frame@.payload.len() - first_copied <= last_output.capacity_spec() <= u32::MAX,
            supplied.len() == offers.len(), outputs@ == supplied.take(outputs.len() as int),
            retired.len() + outputs.len() == supplied.len(),
            forall|i: int| 0 <= i < supplied.len() ==>
                (#[trigger] supplied[i]).valid() && supplied[i].filled_spec() == 0
                    && supplied[i].pointer_spec().addr() != 0 && supplied[i].capacity_spec() <= u32::MAX,
            forall|i: int| 0 <= i < retired.len() ==> (#[trigger] retired@[i]).valid(),
            forall|i: int| 1 <= i < retired.len() ==>
                stored_output_schedule_cases::same_storage(#[trigger] retired@[i], supplied[supplied.len() as int - i])
                    && retired@[i].contents().skip(retired@[i].filled_spec() as int)
                        == supplied[supplied.len() as int - i].contents().skip(retired@[i].filled_spec() as int),
            retired.len() == 0 ==> stream.state.writer == initial.state.writer && copied == first_copied,
            retired.len() > 0 ==> retired@[0] == initial.state.writer
                && stored_output_schedule_cases::same_storage(stream.state.writer, supplied[outputs.len() as int])
                && stream.state.writer.contents().skip(stream.state.writer.filled_spec() as int)
                    == supplied[outputs.len() as int].contents().skip(stream.state.writer.filled_spec() as int),
            frame@.payload.subrange(first_copied as int, copied as int)
                == if retired.len() == 0 { Seq::<u8>::empty() } else {
                    stored_output_schedule_cases::output_bytes(retired@.skip(1)) + stream.state.writer.bytes()
                },
        decreases outputs.len(),
    {
        let ghost before = *stream;
        let ghost previous_retired = retired@;
        let output = outputs.pop().unwrap();
        let offset = copied - first_copied;
        let ghost position = (start@ + offset) as nat;
        proof {
            vstd::arithmetic::div_mod::lemma_small_mod(ptr.addr() as nat + offset as nat, usize::MAX as nat + 1);
        }
        let next = ptr.wrapping_add(offset);
        let offered = core::cmp::min(offers[outputs.len()] as usize, stream.state.length - 1);
        stream.next_in = next as *mut u8;
        stream.avail_in = offered as u32;
        proof {
            assert(crate::reader_input::readable(next, offered, position, Some(lender)));
            assert(lender.values(position, offered as nat) =~= input.subrange(offset as int, offset as int + offered));
            assert(crate::reader_input::bytes(offered, position, Some(lender))
                =~= (frame@.payload.skip(copied as int) + trailer + tail@).take(offered as int));
            assert((frame@.payload.skip(copied as int) + trailer + tail@).take(offered as int)
                =~= (frame@.payload.skip(copied as int) + (trailer + tail@)).take(offered as int));
            assert(output == supplied[outputs.len() as int]);
            assert(outputs@ =~= supplied.take(outputs.len() as int));
        }
        let (previous, code, amount) = resume_zlib_stored_io_fragment(
            stream, next, offered, Ghost(position), Tracked(Some(lender)), output,
            frame, Ghost(copied as nat), Ghost(trailer + tail@));
        assert(code == crate::ReturnCode::BufError);
        retired.push(previous);
        proof {
            if previous_retired.len() == 0 {
                assert(retired@.skip(1) =~= Seq::<Writer<'storage>>::empty());
            } else {
                assert(retired@.skip(1).drop_last() =~= previous_retired.skip(1));
                assert(retired@.skip(1).last() == before.state.writer);
            }
            assert(frame@.payload.subrange(first_copied as int, copied as int)
                + frame@.payload.subrange(copied as int, copied as int + amount)
                =~= frame@.payload.subrange(first_copied as int, copied as int + amount));
            assert(stored_output_schedule_cases::output_bytes(retired@.skip(1)) + stream.state.writer.bytes()
                =~= frame@.payload.subrange(first_copied as int, copied as int + amount));
            assert forall|i: int| 1 <= i < retired.len() implies
                stored_output_schedule_cases::same_storage(#[trigger] retired@[i], supplied[supplied.len() as int - i])
                    && retired@[i].contents().skip(retired@[i].filled_spec() as int)
                        == supplied[supplied.len() as int - i].contents().skip(retired@[i].filled_spec() as int) by {
                if i < previous_retired.len() { assert(retired@[i] == previous_retired[i]); }
                else { assert(retired@[i] == before.state.writer); }
            }
        }
        copied += amount;
    }
    let ghost before_final = *stream;
    let ghost previous_retired = retired@;
    let offset = copied - first_copied;
    let ghost position = (start@ + offset) as nat;
    proof {
        vstd::arithmetic::div_mod::lemma_small_mod(ptr.addr() as nat + offset as nat, usize::MAX as nat + 1);
    }
    let next = ptr.wrapping_add(offset);
    let remaining = len - offset;
    stream.next_in = next as *mut u8;
    stream.avail_in = remaining as u32;
    proof {
        assert(crate::reader_input::readable(next, remaining, position, Some(lender)));
        assert(lender.values(position, remaining as nat) =~= input.skip(offset as int));
        assert(input.skip(offset as int) =~= frame@.payload.skip(copied as int) + trailer + tail@);
    }
    let (previous, io_schedule_code) = resume_zlib_stored_output(
        stream, next, remaining, Ghost(position), Tracked(Some(lender)), last_output,
        frame, Ghost(copied as nat), checksum, tail);
    retired.push(previous);
    proof {
        if previous_retired.len() == 0 {
            assert(retired@.skip(1) =~= Seq::<Writer<'storage>>::empty());
        } else {
            assert(retired@.skip(1).drop_last() =~= previous_retired.skip(1));
            assert(retired@.skip(1).last() == before_final.state.writer);
        }
        assert(frame@.payload.subrange(first_copied as int, copied as int) + frame@.payload.skip(copied as int)
            =~= frame@.payload.skip(first_copied as int));
        assert(stored_output_schedule_cases::output_bytes(retired@.skip(1)) + stream.state.writer.bytes()
            =~= frame@.payload.skip(first_copied as int));
        assert forall|i: int| 1 <= i < retired.len() implies
            stored_output_schedule_cases::same_storage(#[trigger] retired@[i], supplied[supplied.len() as int - i])
                && retired@[i].contents().skip(retired@[i].filled_spec() as int)
                    == supplied[supplied.len() as int - i].contents().skip(retired@[i].filled_spec() as int) by {
            if i < previous_retired.len() { assert(retired@[i] == previous_retired[i]); }
            else { assert(retired@[i] == before_final.state.writer); }
        }
    }
    (retired, io_schedule_code)
}

#[cfg(target_arch = "x86")]
fn zlib_stored_typed_call(
    stream: &mut stream::InflateStreamView<'_, '_>,
    frame: Ghost<StoredFrame>, checksum: Ghost<u32>, tail: Ghost<Seq<u8>>,
) -> (result: crate::ReturnCode)
    requires
        crate::stored_block_specs::body(frame@.body, frame@.payload), frame@.last,
        old(stream).next_in.addr() != 0, old(stream).next_out.addr() != 0,
        old(stream).next_in == old(stream).state.bit_reader.pointer() as *mut u8,
        old(stream).avail_in == old(stream).state.bit_reader.remaining(),
        old(stream).next_out == old(stream).state.writer.pointer_spec() as *mut u8,
        old(stream).avail_out == old(stream).state.writer.capacity_spec(),
        old(stream).total_in == 0, old(stream).total_out == 0,
        old(stream).state.mode == Mode::Head, old(stream).state.wrap == 5,
        old(stream).state.wbits == 15, old(stream).state.flags.0 & 1 == 0,
        old(stream).state.error_message.is_none(), old(stream).state.total == 0,
        old(stream).state.flush == crate::InflateFlush::Finish,
        old(stream).state.bit_reader.cache_valid(), old(stream).state.bit_reader.clean_cache(),
        old(stream).state.bit_reader.count() == 0, old(stream).state.bit_reader.consumed() == 0,
        old(stream).state.bit_reader.source() == zlib_stored_wire(frame@, checksum@) + tail@,
        old(stream).state.bit_reader.remaining() <= u32::MAX,
        old(stream).state.writer.valid(), old(stream).state.writer.filled_spec() == 0,
        frame@.payload.len() <= old(stream).state.writer.capacity_spec() <= u32::MAX,
        old(stream).state.out_available == old(stream).state.writer.capacity_spec(),
        old(stream).state.window.valid(), old(stream).state.window.ring_valid(),
        old(stream).state.window.storage_initialized(),
        old(stream).state.window.have_spec() == 0, old(stream).state.window.next_spec() == 0,
    ensures
        result == if checksum@ as int == crate::specs::checksum(frame@.payload) {
            crate::ReturnCode::StreamEnd
        } else { crate::ReturnCode::DataError },
        final(stream).state.mode == if checksum@ as int == crate::specs::checksum(frame@.payload) {
            Mode::Done
        } else { Mode::Bad },
        final(stream).state.error_message == if checksum@ as int == crate::specs::checksum(frame@.payload) {
            None
        } else { Some("incorrect data check\0") },
        final(stream).total_in == zlib_stored_wire(frame@, checksum@).len(),
        final(stream).total_out == frame@.payload.len(),
        final(stream).state.total == frame@.payload.len(),
        final(stream).adler as int == crate::specs::checksum(frame@.payload),
        final(stream).state.checksum as int == crate::specs::checksum(frame@.payload),
        final(stream).avail_in == tail@.len(),
        final(stream).avail_out == old(stream).avail_out - frame@.payload.len(),
        final(stream).data_type == if checksum@ as int == crate::specs::checksum(frame@.payload) {
            64i32
        } else { 96i32 },
        final(stream).next_in == final(stream).state.bit_reader.pointer() as *mut u8,
        final(stream).next_in.addr()
            == old(stream).next_in.addr() + zlib_stored_wire(frame@, checksum@).len(),
        final(stream).next_out.addr() == old(stream).next_out.addr() + frame@.payload.len(),
        final(stream).next_out@.provenance == old(stream).next_out@.provenance,
        final(stream).msg == old(stream).msg, final(stream).alloc == old(stream).alloc,
        final(stream).reserved == old(stream).reserved,
        mut_ref_future(old(stream).state) == mut_ref_future(final(stream).state),
        final(stream).state.writer.valid(), final(stream).state.writer.bytes() == frame@.payload,
        final(stream).state.writer.filled_spec() == frame@.payload.len(),
        final(stream).state.writer.pointer_spec() == old(stream).state.writer.pointer_spec(),
        final(stream).state.writer.capacity_spec() == old(stream).state.writer.capacity_spec(),
        final(stream).state.writer.released() == old(stream).state.writer.released(),
        final(stream).state.writer.contents().skip(frame@.payload.len() as int)
            == old(stream).state.writer.contents().skip(frame@.payload.len() as int),
        final(stream).state.bit_reader.cache_valid(), final(stream).state.bit_reader.clean_cache(),
        final(stream).state.bit_reader.original_input() == old(stream).state.bit_reader.original_input(),
        final(stream).state.bit_reader.consumed() == zlib_stored_wire(frame@, checksum@).len(),
        final(stream).state.bit_reader.remaining() == tail@.len(),
        final(stream).state.bit_reader.source() == tail@,
        final(stream).state.window.valid(), final(stream).state.window.ring_valid(),
        final(stream).state.window.storage_initialized(),
        final(stream).state.window.capacity_spec() == old(stream).state.window.capacity_spec(),
        final(stream).state.window.pointer_spec() == old(stream).state.window.pointer_spec(),
        final(stream).state.window.size_spec() == old(stream).state.window.size_spec(),
        final(stream).state.window.have_spec() == 0, final(stream).state.window.next_spec() == 0,
        final(stream).state.window.released() == old(stream).state.window.released(),
        final(stream).state.window.owns_storage() == old(stream).state.window.owns_storage(),
        final(stream).state.window.contents().skip(final(stream).state.window.size_spec() as int)
            == old(stream).state.window.contents().skip(old(stream).state.window.size_spec() as int),
        final(stream).state.allocation_start == old(stream).state.allocation_start,
        final(stream).state.total_allocation_size == old(stream).state.total_allocation_size,
{
    let ghost initial = *stream;
    let ghost trailer = zlib_stored_checksum_bytes(checksum@);
    let ghost accepted = checksum@ as int == crate::specs::checksum(frame@.payload);
    let entry = stream.entry_pointers_valid();
    assert(entry);
    proof {
        stream.state.bit_reader.input_frame();
        stream.state.writer.storage_len();
        stream.state.window.history_frame();
        frame_encoding(frame@);
        crate::proofs::scalar_concatenation(1, frame@.payload, Seq::empty());
        assert(crate::specs::scalar_update(1, frame@.payload) == crate::specs::checksum(frame@.payload)) by {
            assert((1u32 & 0xffff) == 1 && ((1u32 >> 16) & 0xffff) == 0) by (bit_vector);
            if frame@.payload.len() == 0 {
                assert(frame@.payload =~= Seq::<u8>::empty());
            }
        }
        zlib_stored_checksum_wire(checksum@);
        assert(bits::input_bits(trailer).take(32) =~= bits::input_bits(trailer));
        assert(bits::input_bits(trailer + tail@).take(32) =~= bits::input_bits(trailer));
        assert(crate::wrapper_word_specs::identifier(bits::input_bits(trailer + tail@)) == Some(checksum@));
        assert(initial.state.bit_reader.source()
            =~= seq![0x78u8, 0x01u8] + frame_bytes(frame@) + (trailer + tail@));
    }
    zlib_stored_payload(&mut stream.state, frame, Ghost(trailer + tail@));
    proof {
        assert(bits::buffered_bits(stream.state.bit_reader.word(), 0) =~= Seq::<bool>::empty());
        assert(stream.state.writer.bytes() =~= frame@.payload);
        assert(5u8 & 4 != 0) by (bit_vector);
    }
    let stream_code = stream.state.finish_zlib_trailer();
    assert(stream_code == if accepted { crate::ReturnCode::StreamEnd } else { crate::ReturnCode::DataError });
    proof {
        stream.state.bit_reader.input_frame();
        assert((trailer + tail@).skip(4) =~= tail@);
        assert(stream.state.bit_reader.source() =~= tail@);
        vstd::arithmetic::div_mod::lemma_small_mod(frame@.payload.len(), usize::MAX as nat + 1);
    }
    let (consumed, written) = stream.settle_adler_output();
    assert(consumed == zlib_stored_wire(frame@, checksum@).len() && written == 0);
    proof {
        vstd::arithmetic::div_mod::lemma_small_mod(zlib_stored_wire(frame@, checksum@).len(), core::ffi::c_ulong::MAX as nat + 1);
        let flags = stream.state.flags.0;
        let initial_flags = initial.state.flags.0;
        assert(flags & 1 != 0) by (bit_vector) requires flags == initial_flags | 1;
    }
    let stream_code = stream.finish_status(stream_code, crate::InflateFlush::Finish, consumed, written);
    assert((0i32 | 64i32 | 0i32) == 64i32 && (32i32 | 64i32 | 0i32) == 96i32) by (bit_vector);
    stream_code
}

#[cfg(target_arch = "x86")]
fn zlib_stored_checked_call(
    state: &mut State<'_>, frame: Ghost<StoredFrame>, checksum: Ghost<u32>, tail: Ghost<Seq<u8>>,
) -> (result: (crate::ReturnCode, core::ffi::c_ulong, core::ffi::c_ulong,
    crate::c_api::z_checksum, u32, i32, *mut u8, u32, *mut u8))
    requires
        crate::stored_block_specs::body(frame@.body, frame@.payload), frame@.last,
        old(state).mode == Mode::Head, old(state).wrap == 5, old(state).wbits == 15,
        old(state).flags.0 & 1 == 0, old(state).error_message.is_none(), old(state).total == 0,
        old(state).flush == crate::InflateFlush::Finish,
        old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0, old(state).bit_reader.consumed() == 0,
        old(state).bit_reader.source() == zlib_stored_wire(frame@, checksum@) + tail@,
        old(state).bit_reader.remaining() <= u32::MAX,
        old(state).writer.valid(), old(state).writer.filled_spec() == 0,
        frame@.payload.len() <= old(state).writer.capacity_spec() <= u32::MAX,
        old(state).out_available == old(state).writer.capacity_spec(),
        old(state).window.valid(), old(state).window.ring_valid(), old(state).window.storage_initialized(),
        old(state).window.have_spec() == 0, old(state).window.next_spec() == 0,
    ensures
        result.0 == if checksum@ as int == crate::specs::checksum(frame@.payload) {
            crate::ReturnCode::StreamEnd
        } else { crate::ReturnCode::DataError },
        final(state).mode == if checksum@ as int == crate::specs::checksum(frame@.payload) {
            Mode::Done
        } else { Mode::Bad },
        final(state).error_message == if checksum@ as int == crate::specs::checksum(frame@.payload) {
            None
        } else { Some("incorrect data check\0") },
        final(state).total == frame@.payload.len(),
        result.1 == zlib_stored_wire(frame@, checksum@).len(), result.2 == frame@.payload.len(),
        result.3 as int == crate::specs::checksum(frame@.payload),
        final(state).checksum as int == crate::specs::checksum(frame@.payload),
        result.4 == old(state).writer.capacity_spec() - frame@.payload.len(),
        result.5 == if checksum@ as int == crate::specs::checksum(frame@.payload) { 64i32 } else { 96i32 },
        result.6 == final(state).bit_reader.pointer() as *mut u8, result.7 == tail@.len(),
        result.6.addr() == old(state).bit_reader.pointer().addr() + zlib_stored_wire(frame@, checksum@).len(),
        result.8.addr() == old(state).writer.pointer_spec().addr() + frame@.payload.len(),
        result.8@.provenance == old(state).writer.pointer_spec()@.provenance,
        final(state).writer.valid(), final(state).writer.bytes() == frame@.payload,
        final(state).writer.filled_spec() == frame@.payload.len(),
        final(state).writer.capacity_spec() == old(state).writer.capacity_spec(),
        final(state).writer.pointer_spec() == old(state).writer.pointer_spec(),
        final(state).writer.released() == old(state).writer.released(),
        final(state).writer.contents().skip(frame@.payload.len() as int)
            == old(state).writer.contents().skip(frame@.payload.len() as int),
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        if checksum@ as int == crate::specs::checksum(frame@.payload) {
            final(state).bit_reader.word() == 0 && final(state).bit_reader.count() == 0
        } else {
            final(state).bit_reader.count() == 32
                && bits::buffered_bits(final(state).bit_reader.word(), 32)
                    == bits::input_bits(zlib_stored_checksum_bytes(checksum@))
        },
        final(state).bit_reader.remaining() == tail@.len(), final(state).bit_reader.source() == tail@,
        final(state).bit_reader.consumed() == zlib_stored_wire(frame@, checksum@).len(),
        final(state).bit_reader.original_input() == old(state).bit_reader.original_input(),
        final(state).window.valid(), final(state).window.ring_valid(), final(state).window.storage_initialized(),
        final(state).window.capacity_spec() == old(state).window.capacity_spec(),
        final(state).window.pointer_spec() == old(state).window.pointer_spec(),
        final(state).window.size_spec() == old(state).window.size_spec(),
        final(state).window.have_spec() == 0, final(state).window.next_spec() == 0,
        final(state).window.released() == old(state).window.released(),
        final(state).window.owns_storage() == old(state).window.owns_storage(),
        final(state).window.contents().skip(final(state).window.size_spec() as int)
            == old(state).window.contents().skip(old(state).window.size_spec() as int),
        final(state).allocation_start == old(state).allocation_start,
        final(state).total_allocation_size == old(state).total_allocation_size,
{
    let ghost initial = *state;
    let ghost trailer = zlib_stored_checksum_bytes(checksum@);
    let ghost accepted = checksum@ as int == crate::specs::checksum(frame@.payload);
    proof {
        state.bit_reader.input_frame();
        state.writer.storage_len();
        state.window.history_frame();
        frame_encoding(frame@);
        crate::proofs::scalar_concatenation(1, frame@.payload, Seq::empty());
        assert(crate::specs::scalar_update(1, frame@.payload) == crate::specs::checksum(frame@.payload)) by {
            assert((1u32 & 0xffff) == 1 && ((1u32 >> 16) & 0xffff) == 0) by (bit_vector);
            if frame@.payload.len() == 0 {
                assert(frame@.payload =~= Seq::<u8>::empty());
            }
        }
        zlib_stored_checksum_wire(checksum@);
        assert(bits::input_bits(trailer).take(32) =~= bits::input_bits(trailer));
        assert(bits::input_bits(trailer + tail@).take(32) =~= bits::input_bits(trailer));
        assert(crate::wrapper_word_specs::identifier(bits::input_bits(trailer + tail@)) == Some(checksum@));
    }
    let mut next_in = state.bit_reader.as_ptr() as *mut u8;
    let mut avail_in = state.bit_reader.bytes_remaining() as u32;
    let mut next_out = state.writer.next_out() as *mut u8;
    let mut avail_out = state.writer.capacity() as u32;
    let mut total_in = 0;
    let mut total_out = 0;
    let mut adler = 1;
    proof {
        assert(initial.bit_reader.source() =~= seq![0x78u8, 0x01u8] + frame_bytes(frame@) + (trailer + tail@));
    }
    zlib_stored_payload(state, frame, Ghost(trailer + tail@));
    proof {
        assert(bits::buffered_bits(state.bit_reader.word(), 0) =~= Seq::<bool>::empty());
        assert(state.writer.bytes() =~= frame@.payload);
        assert(5u8 & 4 != 0) by (bit_vector);
    }
    let code = state.finish_zlib_trailer();
    assert(code == if accepted { crate::ReturnCode::StreamEnd } else { crate::ReturnCode::DataError });
    assert(state.checksum as int == crate::specs::checksum(frame@.payload));
    proof {
        state.bit_reader.input_frame();
        assert((trailer + tail@).skip(4) =~= tail@);
        assert(state.bit_reader.source() =~= tail@);
        vstd::arithmetic::div_mod::lemma_small_mod(frame@.payload.len(), usize::MAX as nat + 1);
    }
    let (consumed, written) = state.settle_adler_output(
        &mut next_in, &mut avail_in, &mut total_in, &mut next_out, &mut avail_out,
        &mut total_out, &mut adler);
    assert(consumed == zlib_stored_wire(frame@, checksum@).len() && written == 0);
    proof {
        vstd::arithmetic::div_mod::lemma_small_mod(zlib_stored_wire(frame@, checksum@).len(), core::ffi::c_ulong::MAX as nat + 1);
        let flags = state.flags.0;
        let initial_flags = initial.flags.0;
        assert(flags & 1 != 0) by (bit_vector) requires flags == initial_flags | 1;
    }
    assert(avail_in == tail@.len());
    assert(next_in.addr() == initial.bit_reader.pointer().addr() + zlib_stored_wire(frame@, checksum@).len());
    assert(next_out.addr() == initial.writer.pointer_spec().addr() + frame@.payload.len());
    let data_type = state.decoding_state();
    assert((0i32 | 64i32 | 0i32) == 64i32 && (32i32 | 64i32 | 0i32) == 96i32) by (bit_vector);
    assert(data_type == if accepted { 64i32 } else { 96i32 });
    let code = stream_accounting::finish_code(code, state.flush, consumed, written);
    (code, total_in, total_out, adler, avail_out, data_type, next_in, avail_in, next_out)
}

#[cfg(target_arch = "x86")]
fn zlib_stored_partial_trailer(
    state: &mut State<'_>, frame: Ghost<StoredFrame>, checksum: Ghost<u32>, offered: Ghost<nat>,
) -> (result: (crate::ReturnCode, core::ffi::c_ulong, core::ffi::c_ulong,
    crate::c_api::z_checksum, u32, i32, *mut u8, u32, *mut u8))
    requires
        crate::stored_block_specs::body(frame@.body, frame@.payload), frame@.last, offered@ < 4,
        old(state).mode == Mode::Head, old(state).wrap == 5, old(state).wbits == 15,
        old(state).flags.0 & 1 == 0, old(state).error_message.is_none(), old(state).total == 0,
        old(state).flush == crate::InflateFlush::Finish,
        old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0, old(state).bit_reader.consumed() == 0,
        old(state).bit_reader.source() == seq![0x78u8, 0x01u8] + frame_bytes(frame@)
            + zlib_stored_checksum_bytes(checksum@).take(offered@ as int),
        old(state).bit_reader.remaining() <= u32::MAX,
        old(state).writer.valid(), old(state).writer.filled_spec() == 0,
        frame@.payload.len() <= old(state).writer.capacity_spec() <= u32::MAX,
        old(state).out_available == old(state).writer.capacity_spec(),
        old(state).window.valid(), old(state).window.ring_valid(), old(state).window.storage_initialized(),
        old(state).window.have_spec() == 0, old(state).window.next_spec() == 0,
        old(state).window.size_spec() > 0,
    ensures
        result.0 == crate::ReturnCode::BufError,
        final(state).mode == Mode::Check, final(state).error_message.is_none(),
        final(state).wrap == 5, final(state).flush == crate::InflateFlush::Finish,
        final(state).gzip_flags == 0, final(state).head == old(state).head,
        final(state).total == frame@.payload.len(), final(state).flags.0 == old(state).flags.0 | 1,
        final(state).out_available == old(state).out_available,
        result.1 == 7 + frame@.payload.len() + offered@, result.2 == frame@.payload.len(),
        result.3 as int == crate::specs::checksum(frame@.payload),
        final(state).checksum as int == crate::specs::checksum(frame@.payload),
        result.4 == old(state).writer.capacity_spec() - frame@.payload.len(),
        result.5 == 64 + 8 * offered@,
        result.6 == final(state).bit_reader.pointer() as *mut u8, result.7 == 0,
        result.6.addr() == old(state).bit_reader.pointer().addr() + 7 + frame@.payload.len() + offered@,
        result.8.addr() == old(state).writer.pointer_spec().addr() + frame@.payload.len(),
        result.8@.provenance == old(state).writer.pointer_spec()@.provenance,
        final(state).writer.valid(), final(state).writer.bytes() == frame@.payload,
        final(state).writer.filled_spec() == frame@.payload.len(),
        final(state).writer.capacity_spec() == old(state).writer.capacity_spec(),
        final(state).writer.pointer_spec() == old(state).writer.pointer_spec(),
        final(state).writer.released() == old(state).writer.released(),
        final(state).writer.contents().skip(frame@.payload.len() as int)
            == old(state).writer.contents().skip(frame@.payload.len() as int),
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.count() == 8 * offered@,
        bits::buffered_bits(final(state).bit_reader.word(), final(state).bit_reader.count())
            == bits::input_bits(zlib_stored_checksum_bytes(checksum@).take(offered@ as int)),
        final(state).bit_reader.remaining() == 0, final(state).bit_reader.source() == Seq::<u8>::empty(),
        final(state).bit_reader.consumed() == 7 + frame@.payload.len() + offered@,
        final(state).bit_reader.original_input() == old(state).bit_reader.original_input(),
        final(state).window.valid(), final(state).window.ring_valid(), final(state).window.storage_initialized(),
        final(state).window.size_spec() == old(state).window.size_spec(),
        final(state).window.have_spec() == if frame@.payload.len() >= old(state).window.size_spec() {
            old(state).window.size_spec()
        } else { frame@.payload.len() as usize },
        final(state).window.next_spec() as int == if frame@.payload.len() >= old(state).window.size_spec() { 0 }
            else { frame@.payload.len() as int % old(state).window.size_spec() as int },
        final(state).window.capacity_spec() == old(state).window.capacity_spec(),
        final(state).window.pointer_spec() == old(state).window.pointer_spec(),
        final(state).window.contents().skip(final(state).window.size_spec() as int)
            == old(state).window.contents().skip(old(state).window.size_spec() as int),
        final(state).window.history() == frame@.payload.skip(frame@.payload.len() as int
            - final(state).window.have_spec() as int),
        final(state).window.owns_storage() == old(state).window.owns_storage(),
        final(state).window.released() == old(state).window.released(),
        final(state).allocation_start == old(state).allocation_start,
        final(state).total_allocation_size == old(state).total_allocation_size,
{
    let ghost initial = *state;
    let ghost prefix = zlib_stored_checksum_bytes(checksum@).take(offered@ as int);
    proof {
        state.bit_reader.input_frame();
        state.writer.storage_len();
        state.window.history_frame();
        frame_encoding(frame@);
        crate::proofs::scalar_concatenation(1, frame@.payload, Seq::empty());
        assert(crate::specs::scalar_update(1, frame@.payload) == crate::specs::checksum(frame@.payload)) by {
            assert((1u32 & 0xffff) == 1 && ((1u32 >> 16) & 0xffff) == 0) by (bit_vector);
            if frame@.payload.len() == 0 {
                assert(frame@.payload =~= Seq::<u8>::empty());
            }
        }
    }
    let mut next_in = state.bit_reader.as_ptr() as *mut u8;
    let mut avail_in = state.bit_reader.bytes_remaining() as u32;
    let mut next_out = state.writer.next_out() as *mut u8;
    let mut avail_out = state.writer.capacity() as u32;
    let mut total_in = 0;
    let mut total_out = 0;
    let mut adler = 1;
    zlib_stored_payload(state, frame, Ghost(prefix));
    proof {
        assert(bits::buffered_bits(state.bit_reader.word(), 0) =~= Seq::<bool>::empty());
        assert(5u8 & 4 != 0) by (bit_vector);
    }
    let code = state.finish_zlib_trailer();
    assert(code == crate::ReturnCode::Ok && state.mode == Mode::Check);
    proof {
        assert(bits::input_bits(prefix).take(8 * offered@ as int) =~= bits::input_bits(prefix));
        assert(prefix.skip(offered@ as int) =~= Seq::<u8>::empty());
        vstd::arithmetic::div_mod::lemma_small_mod(frame@.payload.len(), usize::MAX as nat + 1);
        vstd::arithmetic::div_mod::lemma_small_mod(7 + frame@.payload.len() + offered@, core::ffi::c_ulong::MAX as nat + 1);
    }
    let (consumed, written) = state.settle_adler_output(
        &mut next_in, &mut avail_in, &mut total_in, &mut next_out, &mut avail_out,
        &mut total_out, &mut adler);
    assert(consumed == 7 + frame@.payload.len() + offered@ && written == frame@.payload.len());
    proof {
        state.window.history_frame();
        assert(initial.window.history() =~= Seq::<u8>::empty());
        assert(state.writer.bytes().take(frame@.payload.len() as int) =~= frame@.payload);
        let flags = state.flags.0;
        let initial_flags = initial.flags.0;
        assert(flags & 1 != 0) by (bit_vector) requires flags == initial_flags | 1;
    }
    let data_type = state.decoding_state();
    let ghost cached = state.bit_reader.count();
    assert((cached as i32 | 64i32 | 0i32) == 64 + cached as i32) by (bit_vector)
        requires cached < 32;
    assert(data_type == 64 + 8 * offered@);
    let partial_code = stream_accounting::finish_code(code, state.flush, consumed, written);
    (partial_code, total_in, total_out, adler, avail_out, data_type, next_in, avail_in, next_out)
}

#[cfg(target_arch = "x86")]
fn resume_zlib_stored_trailer<'a>(
    state: &mut State<'a>, ptr: *const u8, len: usize, start: Ghost<nat>,
    permission: Tracked<Option<&'a PointsToSlice<u8>>>, output: Writer<'a>,
    frame: Ghost<StoredFrame>, checksum: Ghost<u32>, offered: Ghost<nat>, tail: Ghost<Seq<u8>>,
    mut total_in: core::ffi::c_ulong,
) -> (result: (Writer<'a>, (crate::ReturnCode, core::ffi::c_ulong, core::ffi::c_ulong,
    crate::c_api::z_checksum, u32, i32, *mut u8, u32, *mut u8)))
    requires
        crate::stored_block_specs::body(frame@.body, frame@.payload), offered@ < 4,
        old(state).mode == Mode::Check, old(state).wrap == 5, old(state).gzip_flags == 0,
        old(state).flags.0 & 1 != 0, old(state).error_message.is_none(),
        old(state).total == frame@.payload.len(),
        old(state).checksum as int == crate::specs::checksum(frame@.payload),
        old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 8 * offered@,
        bits::buffered_bits(old(state).bit_reader.word(), old(state).bit_reader.count())
            == bits::input_bits(zlib_stored_checksum_bytes(checksum@).take(offered@ as int)),
        old(state).writer.valid(), output.valid(), output.filled_spec() == 0,
        output.capacity_spec() <= u32::MAX, len <= u32::MAX,
        crate::reader_input::readable(ptr, len, start@, permission@),
        crate::reader_input::bytes(len, start@, permission@)
            == zlib_stored_checksum_bytes(checksum@).skip(offered@ as int) + tail@,
        total_in == 7 + frame@.payload.len() + offered@,
        old(state).window.valid(), old(state).window.ring_valid(), old(state).window.storage_initialized(),
        old(state).window.size_spec() > 0,
    ensures
        result.0 == old(state).writer, final(state).writer == output,
        result.1.0 == if checksum@ as int == crate::specs::checksum(frame@.payload) {
            crate::ReturnCode::StreamEnd
        } else { crate::ReturnCode::DataError },
        final(state).mode == if checksum@ as int == crate::specs::checksum(frame@.payload) {
            Mode::Done
        } else { Mode::Bad },
        final(state).error_message == if checksum@ as int == crate::specs::checksum(frame@.payload) {
            None
        } else { Some("incorrect data check\0") },
        result.1.1 == 11 + frame@.payload.len(), result.1.2 == frame@.payload.len(),
        result.1.3 as int == crate::specs::checksum(frame@.payload),
        final(state).checksum == old(state).checksum, final(state).total == old(state).total,
        result.1.4 == output.capacity_spec(),
        result.1.5 == if checksum@ as int == crate::specs::checksum(frame@.payload) { 64i32 } else { 96i32 },
        result.1.6 == final(state).bit_reader.pointer() as *mut u8,
        result.1.6.addr() == ptr.addr() + 4 - offered@, result.1.7 == tail@.len(),
        result.1.8 == output.pointer_spec(),
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.remaining() == tail@.len(), final(state).bit_reader.source() == tail@,
        final(state).bit_reader.consumed() == 4 - offered@,
        final(state).bit_reader.count()
            == if checksum@ as int == crate::specs::checksum(frame@.payload) { 0int } else { 32int },
        final(state).window.valid(), final(state).window.ring_valid(), final(state).window.storage_initialized(),
        final(state).window.size_spec() == old(state).window.size_spec(),
        final(state).window.capacity_spec() == old(state).window.capacity_spec(),
        final(state).window.pointer_spec() == old(state).window.pointer_spec(),
        final(state).window.have_spec() == old(state).window.have_spec(),
        final(state).window.next_spec() as int
            == old(state).window.next_spec() as int % old(state).window.size_spec() as int,
        final(state).window.history() == old(state).window.history(),
        final(state).window.contents().skip(final(state).window.size_spec() as int)
            == old(state).window.contents().skip(old(state).window.size_spec() as int),
        final(state).window.owns_storage() == old(state).window.owns_storage(),
        final(state).window.released() == old(state).window.released(),
        final(state).head == old(state).head,
        final(state).allocation_start == old(state).allocation_start,
        final(state).total_allocation_size == old(state).total_allocation_size,
{
    let ghost initial = *state;
    let ghost trailer = zlib_stored_checksum_bytes(checksum@);
    proof {
        output.storage_len();
        state.window.history_frame();
        frame_encoding(frame@);
        crate::proofs::scalar_concatenation(1, frame@.payload, Seq::empty());
        assert(crate::specs::scalar_update(1, frame@.payload) == crate::specs::checksum(frame@.payload)) by {
            assert((1u32 & 0xffff) == 1 && ((1u32 >> 16) & 0xffff) == 0) by (bit_vector);
            if frame@.payload.len() == 0 {
                assert(frame@.payload =~= Seq::<u8>::empty());
            }
        }
        assert(frame@.payload + Seq::<u8>::empty() =~= frame@.payload);
        assert(output.bytes() =~= Seq::<u8>::empty());
        zlib_stored_checksum_wire(checksum@);
        crate::encoder_symbol_proofs::input_bits_concat(trailer.take(offered@ as int),
            trailer.skip(offered@ as int) + tail@);
        assert(trailer.take(offered@ as int) + (trailer.skip(offered@ as int) + tail@) =~= trailer + tail@);
        assert(bits::input_bits(trailer + tail@).take(32) =~= bits::input_bits(trailer));
        assert(bits::input_bits(trailer).take(32) =~= bits::input_bits(trailer));
        vstd::arithmetic::div_mod::lemma_small_mod(frame@.payload.len(), usize::MAX as nat + 1);
        vstd::arithmetic::div_mod::lemma_small_mod(11 + frame@.payload.len(), core::ffi::c_ulong::MAX as nat + 1);
    }
    let mut next_in = ptr as *mut u8;
    let mut avail_in = len as u32;
    let mut writer = output;
    let mut next_out = writer.next_out() as *mut u8;
    let mut avail_out = writer.capacity() as u32;
    let mut total_out = 0;
    let mut adler = 0;
    let capacity = writer.capacity();
    unsafe { state.prepare_call_input(ptr, len, crate::InflateFlush::Finish, start, permission); }
    let previous = state.install_call_output(writer, len, capacity);
    proof {
        assert(bits::buffered_bits(state.bit_reader.word(), state.bit_reader.count())
            + bits::input_bits(state.bit_reader.source()) =~= bits::input_bits(trailer + tail@));
        assert(crate::wrapper_word_specs::identifier(bits::input_bits(trailer + tail@)) == Some(checksum@));
        assert(5u8 & 4 != 0) by (bit_vector);
    }
    let code = state.finish_zlib_trailer();
    assert(state.checksum == initial.checksum);
    proof {
        assert((trailer.skip(offered@ as int) + tail@).skip(4 - offered@ as int) =~= tail@);
        assert(state.bit_reader.source() =~= tail@);
    }
    let (consumed, written) = state.settle_adler_output(
        &mut next_in, &mut avail_in, &mut total_in, &mut next_out, &mut avail_out,
        &mut total_out, &mut adler);
    assert(consumed == 4 - offered@ && written == 0);
    proof {
        state.window.history_frame();
        assert(state.writer.bytes().take(0) =~= Seq::<u8>::empty());
        assert(initial.window.history() + Seq::<u8>::empty() =~= initial.window.history());
        assert(initial.window.history().skip(0) =~= initial.window.history());
    }
    let data_type = state.decoding_state();
    assert((0i32 | 64i32 | 0i32) == 64i32 && (32i32 | 64i32 | 0i32) == 96i32) by (bit_vector);
    let resume_code = stream_accounting::finish_code(code, state.flush, consumed, written);
    (previous, (resume_code, total_in, total_out, adler, avail_out, data_type, next_in, avail_in, next_out))
}

#[cfg(target_arch = "x86")]
fn construct_and_reclaim_zlib_split(
    first_ptr: *const u8, first_len: usize, first: Tracked<PointsToSlice<u8>>,
    rest_ptr: *const u8, rest_len: usize, rest: Tracked<PointsToSlice<u8>>,
    output_ptr: *mut u8, capacity: usize, output: Tracked<PointsToSlice<u8>>,
    last_output_ptr: *mut u8, last_capacity: usize, last_output: Tracked<PointsToSlice<u8>>,
    window_ptr: *mut u8, window: Tracked<PointsToSlice<u8>>,
    frame: Ghost<StoredFrame>, checksum: Ghost<u32>, offered: Ghost<nat>, tail: Ghost<Seq<u8>>,
    crc_fold: Crc32Fold,
) -> (result: (Tracked<PointsToSlice<u8>>, Tracked<PointsToSlice<u8>>,
    Tracked<PointsToSlice<u8>>, Tracked<PointsToSlice<u8>>, Tracked<PointsToSlice<u8>>,
    (crate::ReturnCode, core::ffi::c_ulong, core::ffi::c_ulong,
        crate::c_api::z_checksum, u32, i32, *mut u8, u32, *mut u8)))
    requires
        crate::stored_block_specs::body(frame@.body, frame@.payload), frame@.last, offered@ < 4,
        first@.matches_range(first_ptr as *mut u8, 0, first_len as nat),
        first@.initialized(0, first_len as nat),
        first@.values(0, first_len as nat) == seq![0x78u8, 0x01u8] + frame_bytes(frame@)
            + zlib_stored_checksum_bytes(checksum@).take(offered@ as int),
        rest@.matches_range(rest_ptr as *mut u8, 0, rest_len as nat),
        rest@.initialized(0, rest_len as nat),
        rest@.values(0, rest_len as nat) == zlib_stored_checksum_bytes(checksum@).skip(offered@ as int) + tail@,
        first_len <= u32::MAX, rest_len <= u32::MAX,
        frame@.payload.len() <= capacity <= u32::MAX, last_capacity <= u32::MAX,
        output@.matches_range(output_ptr, 0, capacity as nat), output@.len() == capacity,
        last_output@.matches_range(last_output_ptr, 0, last_capacity as nat), last_output@.len() == last_capacity,
        window@.matches_range(window_ptr, 0, 32832), window@.len() == 32832,
    ensures
        result.0@ == first@, result.1@ == rest@,
        result.2@.matches_range(output_ptr, 0, capacity as nat), result.2@.len() == capacity,
        result.2@.initialized(0, frame@.payload.len()),
        result.2@.values(0, frame@.payload.len()) == frame@.payload,
        result.2@.view().contents.skip(frame@.payload.len() as int)
            == output@.view().contents.skip(frame@.payload.len() as int),
        result.3@.matches_range(last_output_ptr, 0, last_capacity as nat),
        result.3@.len() == last_capacity,
        result.3@.view().contents == last_output@.view().contents,
        result.4@.matches_range(window_ptr, 0, 32832), result.4@.len() == 32832,
        result.4@.values(32768, 64) == Seq::new(64, |_: int| 0u8),
        result.5.0 == if checksum@ as int == crate::specs::checksum(frame@.payload) {
            crate::ReturnCode::StreamEnd
        } else { crate::ReturnCode::DataError },
        result.5.1 == 11 + frame@.payload.len(), result.5.2 == frame@.payload.len(),
        result.5.3 as int == crate::specs::checksum(frame@.payload),
        result.5.4 == last_capacity,
        result.5.5 == if checksum@ as int == crate::specs::checksum(frame@.payload) { 64i32 } else { 96i32 },
        result.5.6.addr() == rest_ptr.addr() + 4 - offered@, result.5.7 == tail@.len(),
        result.5.8 == last_output_ptr,
{
    let tracked first_owner = first.get();
    let tracked rest_owner = rest.get();
    let tracked mut output_owner = output.get();
    let tracked mut last_owner = last_output.get();
    let tracked mut window_owner = window.get();
    let ghost released_output;
    let ghost released_last;
    let ghost released_window;
    let ghost zero_padding = Seq::new(64, |_: int| vstd::raw_ptr::MemContents::Init(0u8));
    let metadata;
    {
        let writer = unsafe { Writer::new_uninit(output_ptr, capacity, Tracked(&mut output_owner)) };
        let mut state = State::new_with_crc(&[], writer, crc_fold);
        state.window = unsafe {
            Window::from_raw_parts(window_ptr, 32832,
                Tracked(crate::weak_slice::StoragePermission::Borrowed(&mut window_owner)))
        };
        state.window.initialize_storage();
        proof { state.window.history_frame(); }
        assert(state.window.contents().skip(32768) =~= zero_padding);
        let configured = state.configure_reset_window(15);
        assert(configured.is_ok());
        let mut total_in = 0;
        let mut total_out = 0;
        let mut message = core::ptr::null_mut();
        let mut adler = 0;
        let reset = state.reset_keep_fields(&mut total_in, &mut total_out, &mut message, &mut adler);
        assert(reset == crate::ReturnCode::Ok);
        assert(((4u8 & 252u8) | 4u8) & 1u8 == 0u8) by (bit_vector);
        proof {
            frame_encoding(frame@);
            assert(first_owner.values(0, first_len as nat).len() == first_len);
            assert(rest_owner.values(0, rest_len as nat).len() == rest_len);
            assert(first_len == 7 + frame@.payload.len() + offered@);
            assert(rest_len == 4 - offered@ + tail@.len());
            assert(first_len > 0 && rest_len > 0);
        }
        unsafe {
            state.prepare_call_input(first_ptr, first_len, crate::InflateFlush::Finish,
                Ghost(0nat), Tracked(Some(&first_owner)));
        }
        let ghost first_flags = state.flags.0;
        let partial = zlib_stored_partial_trailer(&mut state, frame, checksum, offered);
        assert(partial.0 == crate::ReturnCode::BufError);
        proof {
            let flags = state.flags.0;
            assert(flags & 1 != 0) by (bit_vector) requires flags == first_flags | 1u8;
        }
        let last_writer = unsafe { Writer::new_uninit(last_output_ptr, last_capacity, Tracked(&mut last_owner)) };
        let (previous, completed) = resume_zlib_stored_trailer(
            &mut state, rest_ptr, rest_len, Ghost(0nat), Tracked(Some(&rest_owner)),
            last_writer, frame, checksum, offered, tail, partial.1);
        metadata = completed;
        proof {
            previous.storage_len();
            previous.initialized_frame();
            previous.release_frame();
            released_output = previous;
            state.writer.release_frame();
            released_last = state.writer;
            state.window.release_frame();
            released_window = state.window;
        }
    }
    proof {
        assert(has_resolved(released_output));
        assert(has_resolved(released_last));
        assert(has_resolved(released_window));
        assert(output_owner.view().contents == released_output.contents());
        assert(output_owner.values(0, frame@.payload.len()) =~= frame@.payload);
        assert(last_owner.view().contents == released_last.contents());
        assert(window_owner.view().contents == released_window.contents());
        assert(window_owner.view().contents.skip(32768) == zero_padding);
        assert forall|i: int| 0 <= i < 64 implies
            #[trigger] window_owner.values(32768, 64)[i] == 0u8 by {
            assert(window_owner.view().contents[32768 + i] == zero_padding[i]);
        }
        assert(window_owner.values(32768, 64) =~= Seq::new(64, |_: int| 0u8));
    }
    (Tracked(first_owner), Tracked(rest_owner), Tracked(output_owner),
        Tracked(last_owner), Tracked(window_owner), metadata)
}

#[cfg(target_arch = "x86")]
fn construct_and_reclaim_zlib_stored(
    ptr: *const u8, len: usize, start: Ghost<nat>, permission: Tracked<PointsToSlice<u8>>,
    output_ptr: *mut u8, capacity: usize, output_permission: Tracked<PointsToSlice<u8>>,
    frame: Ghost<StoredFrame>, checksum: Ghost<u32>, tail: Ghost<Seq<u8>>, crc_fold: Crc32Fold,
) -> (result: (Tracked<PointsToSlice<u8>>, Tracked<PointsToSlice<u8>>,
    (crate::ReturnCode, core::ffi::c_ulong, core::ffi::c_ulong,
        crate::c_api::z_checksum, u32, i32, *mut u8, u32, *mut u8)))
    requires
        crate::stored_block_specs::body(frame@.body, frame@.payload), frame@.last,
        permission@.matches_range(ptr as *mut u8, start@, len as nat),
        permission@.initialized(start@, len as nat),
        permission@.values(start@, len as nat) == zlib_stored_wire(frame@, checksum@) + tail@,
        len <= u32::MAX, frame@.payload.len() <= capacity <= u32::MAX,
        output_permission@.matches_range(output_ptr, 0, capacity as nat),
        output_permission@.len() == capacity,
    ensures
        result.0@ == permission@,
        result.1@.matches_range(output_ptr, 0, capacity as nat), result.1@.len() == capacity,
        result.1@.initialized(0, frame@.payload.len()),
        result.1@.values(0, frame@.payload.len()) == frame@.payload,
        result.1@.view().contents.skip(frame@.payload.len() as int)
            == output_permission@.view().contents.skip(frame@.payload.len() as int),
        result.2.0 == if checksum@ as int == crate::specs::checksum(frame@.payload) {
            crate::ReturnCode::StreamEnd
        } else { crate::ReturnCode::DataError },
        result.2.1 == zlib_stored_wire(frame@, checksum@).len(),
        result.2.2 == frame@.payload.len(),
        result.2.3 as int == crate::specs::checksum(frame@.payload),
        result.2.4 == capacity - frame@.payload.len(),
        result.2.5 == if checksum@ as int == crate::specs::checksum(frame@.payload) { 64i32 } else { 96i32 },
        result.2.6.addr() == ptr.addr() + zlib_stored_wire(frame@, checksum@).len(),
        result.2.7 == tail@.len(),
        result.2.8.addr() == output_ptr.addr() + frame@.payload.len(),
        result.2.8@.provenance == output_ptr@.provenance,
{
    let tracked input_owner = permission.get();
    let tracked mut output_owner = output_permission.get();
    let ghost released;
    let metadata;
    {
        let writer = unsafe { Writer::new_uninit(output_ptr, capacity, Tracked(&mut output_owner)) };
        let mut state = State::new_with_crc(&[], writer, crc_fold);
        let configured = state.configure_reset_window(15);
        assert(configured.is_ok());
        let mut total_in = 0;
        let mut total_out = 0;
        let mut message = core::ptr::null_mut();
        let mut adler = 0;
        let reset = state.reset_keep_fields(&mut total_in, &mut total_out, &mut message, &mut adler);
        assert(reset == crate::ReturnCode::Ok);
        assert(((4u8 & 252u8) | 4u8) & 1u8 == 0u8) by (bit_vector);
        proof {
            frame_encoding(frame@);
            assert(input_owner.values(start@, len as nat).len() == len);
            assert(zlib_stored_wire(frame@, checksum@).len() == 11 + frame@.payload.len());
            assert(len > 0);
            assert(crate::reader_input::bytes(len, start@, Some(&input_owner))
                =~= zlib_stored_wire(frame@, checksum@) + tail@);
        }
        unsafe {
            state.prepare_call_input(ptr, len, crate::InflateFlush::Finish,
                start, Tracked(Some(&input_owner)));
        }
        metadata = zlib_stored_checked_call(&mut state, frame, checksum, tail);
        proof {
            state.writer.storage_len();
            state.writer.initialized_frame();
            state.writer.release_frame();
            released = state.writer;
        }
    }
    proof {
        assert(has_resolved(released));
        assert(output_owner.view().contents == released.contents());
        assert(output_owner.values(0, frame@.payload.len()) =~= frame@.payload);
    }
    (Tracked(input_owner), Tracked(output_owner), metadata)
}

#[cfg(target_arch = "x86")]
fn construct_and_reclaim_zlib_typed(
    ptr: *const u8, len: usize, start: Ghost<nat>, permission: Tracked<PointsToSlice<u8>>,
    output_ptr: *mut u8, capacity: usize, output_permission: Tracked<PointsToSlice<u8>>,
    frame: Ghost<StoredFrame>, checksum: Ghost<u32>, tail: Ghost<Seq<u8>>, crc_fold: Crc32Fold,
    allocator: crate::allocate::Allocator<'_>,
) -> (result: (Tracked<PointsToSlice<u8>>, Tracked<PointsToSlice<u8>>,
    (crate::ReturnCode, core::ffi::c_ulong, core::ffi::c_ulong,
        crate::c_api::z_checksum, u32, i32, *mut u8, u32, *mut u8)))
    requires
        crate::stored_block_specs::body(frame@.body, frame@.payload), frame@.last,
        ptr.addr() != 0, output_ptr.addr() != 0,
        permission@.matches_range(ptr as *mut u8, start@, len as nat),
        permission@.initialized(start@, len as nat),
        permission@.values(start@, len as nat) == zlib_stored_wire(frame@, checksum@) + tail@,
        len <= u32::MAX, frame@.payload.len() <= capacity <= u32::MAX,
        output_permission@.matches_range(output_ptr, 0, capacity as nat),
        output_permission@.len() == capacity,
    ensures
        result.0@ == permission@,
        result.1@.matches_range(output_ptr, 0, capacity as nat), result.1@.len() == capacity,
        result.1@.initialized(0, frame@.payload.len()),
        result.1@.values(0, frame@.payload.len()) == frame@.payload,
        result.1@.view().contents.skip(frame@.payload.len() as int)
            == output_permission@.view().contents.skip(frame@.payload.len() as int),
        result.2.0 == if checksum@ as int == crate::specs::checksum(frame@.payload) {
            crate::ReturnCode::StreamEnd
        } else { crate::ReturnCode::DataError },
        result.2.1 == zlib_stored_wire(frame@, checksum@).len(),
        result.2.2 == frame@.payload.len(),
        result.2.3 as int == crate::specs::checksum(frame@.payload),
        result.2.4 == capacity - frame@.payload.len(),
        result.2.5 == if checksum@ as int == crate::specs::checksum(frame@.payload) { 64i32 } else { 96i32 },
        result.2.6.addr() == ptr.addr() + zlib_stored_wire(frame@, checksum@).len(),
        result.2.7 == tail@.len(),
        result.2.8.addr() == output_ptr.addr() + frame@.payload.len(),
        result.2.8@.provenance == output_ptr@.provenance,
{
    let tracked input_owner = permission.get();
    let tracked mut output_owner = output_permission.get();
    let ghost released;
    let typed_metadata;
    {
        let writer = unsafe { Writer::new_uninit(output_ptr, capacity, Tracked(&mut output_owner)) };
        let mut state = State::new_with_crc(&[], writer, crc_fold);
        let configured = state.configure_reset_window(15);
        assert(configured.is_ok());
        let mut total_in = 0;
        let mut total_out = 0;
        let mut message = core::ptr::null_mut();
        let mut adler = 0;
        let reset = state.reset_keep_fields(&mut total_in, &mut total_out, &mut message, &mut adler);
        assert(reset == crate::ReturnCode::Ok);
        assert(((4u8 & 252u8) | 4u8) & 1u8 == 0u8) by (bit_vector);
        proof {
            frame_encoding(frame@);
            assert(input_owner.values(start@, len as nat).len() == len);
            assert(zlib_stored_wire(frame@, checksum@).len() == 11 + frame@.payload.len());
            assert(len > 0);
            assert(crate::reader_input::bytes(len, start@, Some(&input_owner))
                =~= zlib_stored_wire(frame@, checksum@) + tail@);
        }
        unsafe {
            state.prepare_call_input(ptr, len, crate::InflateFlush::Finish,
                start, Tracked(Some(&input_owner)));
        }
        {
            let mut view = stream::InflateStreamView {
                next_in: ptr as *mut u8, avail_in: len as u32, total_in,
                next_out: output_ptr, avail_out: capacity as u32, total_out,
                msg: message, state: &mut state, alloc: allocator,
                data_type: 0, adler, reserved: 0,
            };
            let typed_code = zlib_stored_typed_call(&mut view, frame, checksum, tail);
            typed_metadata = (typed_code, view.total_in, view.total_out, view.adler, view.avail_out,
                view.data_type, view.next_in, view.avail_in, view.next_out);
        }
        proof {
            state.writer.storage_len();
            state.writer.initialized_frame();
            state.writer.release_frame();
            released = state.writer;
        }
    }
    proof {
        assert(has_resolved(released));
        assert(output_owner.view().contents == released.contents());
        assert(output_owner.values(0, frame@.payload.len()) =~= frame@.payload);
    }
    (Tracked(input_owner), Tracked(output_owner), typed_metadata)
}

#[cfg(target_arch = "x86")]
fn construct_and_reclaim_zlib_output(
    ptr: *const u8, len: usize, input: Tracked<PointsToSlice<u8>>,
    output_ptr: *mut u8, capacity: usize, output: Tracked<PointsToSlice<u8>>,
    last_output_ptr: *mut u8, last_capacity: usize, last_output: Tracked<PointsToSlice<u8>>,
    window_ptr: *mut u8, window: Tracked<PointsToSlice<u8>>,
    frame: Ghost<StoredFrame>, checksum: Ghost<u32>, tail: Ghost<Seq<u8>>,
    crc_fold: Crc32Fold, allocator: crate::allocate::Allocator<'_>,
) -> (result: (Tracked<PointsToSlice<u8>>, Tracked<PointsToSlice<u8>>,
    Tracked<PointsToSlice<u8>>, Tracked<PointsToSlice<u8>>,
    (crate::ReturnCode, core::ffi::c_ulong, core::ffi::c_ulong,
        crate::c_api::z_checksum, u32, i32, *mut u8, u32, *mut u8)))
    requires
        crate::stored_block_specs::body(frame@.body, frame@.payload), frame@.last,
        ptr.addr() != 0, output_ptr.addr() != 0, last_output_ptr.addr() != 0,
        input@.matches_range(ptr as *mut u8, 0, len as nat), input@.initialized(0, len as nat),
        input@.values(0, len as nat) == zlib_stored_wire(frame@, checksum@) + tail@,
        len <= u32::MAX, capacity < frame@.payload.len(),
        frame@.payload.len() - capacity <= last_capacity <= u32::MAX,
        output@.matches_range(output_ptr, 0, capacity as nat), output@.len() == capacity,
        last_output@.matches_range(last_output_ptr, 0, last_capacity as nat), last_output@.len() == last_capacity,
        window@.matches_range(window_ptr, 0, 32832), window@.len() == 32832,
    ensures
        result.0@ == input@,
        result.1@.matches_range(output_ptr, 0, capacity as nat), result.1@.len() == capacity,
        result.1@.initialized(0, capacity as nat),
        result.1@.values(0, capacity as nat) == frame@.payload.take(capacity as int),
        result.2@.matches_range(last_output_ptr, 0, last_capacity as nat), result.2@.len() == last_capacity,
        result.2@.initialized(0, (frame@.payload.len() - capacity) as nat),
        result.2@.values(0, (frame@.payload.len() - capacity) as nat) == frame@.payload.skip(capacity as int),
        result.2@.view().contents.skip((frame@.payload.len() - capacity) as int)
            == last_output@.view().contents.skip((frame@.payload.len() - capacity) as int),
        result.3@.matches_range(window_ptr, 0, 32832), result.3@.len() == 32832,
        result.3@.values(32768, 64) == Seq::new(64, |_: int| 0u8),
        result.4.0 == if checksum@ as int == crate::specs::checksum(frame@.payload) {
            crate::ReturnCode::StreamEnd
        } else { crate::ReturnCode::DataError },
        result.4.1 == 11 + frame@.payload.len(), result.4.2 == frame@.payload.len(),
        result.4.3 as int == crate::specs::checksum(frame@.payload),
        result.4.4 == last_capacity - (frame@.payload.len() - capacity),
        result.4.5 == if checksum@ as int == crate::specs::checksum(frame@.payload) { 64i32 } else { 96i32 },
        result.4.6.addr() == ptr.addr() + 11 + frame@.payload.len(), result.4.7 == tail@.len(),
        result.4.8.addr() == last_output_ptr.addr() + frame@.payload.len() - capacity,
        result.4.8@.provenance == last_output_ptr@.provenance,
{
    let tracked input_owner = input.get();
    let tracked mut output_owner = output.get();
    let tracked mut last_owner = last_output.get();
    let tracked mut window_owner = window.get();
    let ghost released_output;
    let ghost released_last;
    let ghost released_window;
    let ghost zero_padding = Seq::new(64, |_: int| vstd::raw_ptr::MemContents::Init(0u8));
    let pressure_metadata;
    {
        let writer = unsafe { Writer::new_uninit(output_ptr, capacity, Tracked(&mut output_owner)) };
        let mut state = State::new_with_crc(&[], writer, crc_fold);
        state.window = unsafe {
            Window::from_raw_parts(window_ptr, 32832,
                Tracked(crate::weak_slice::StoragePermission::Borrowed(&mut window_owner)))
        };
        state.window.initialize_storage();
        proof { state.window.history_frame(); }
        assert(state.window.contents().skip(32768) =~= zero_padding);
        let configured = state.configure_reset_window(15);
        assert(configured.is_ok());
        let mut total_in = 0;
        let mut total_out = 0;
        let mut message = core::ptr::null_mut();
        let mut adler = 0;
        let reset = state.reset_keep_fields(&mut total_in, &mut total_out, &mut message, &mut adler);
        assert(reset == crate::ReturnCode::Ok);
        assert(((4u8 & 252u8) | 4u8) & 1u8 == 0u8) by (bit_vector);
        proof {
            frame_encoding(frame@);
            assert(input_owner.values(0, len as nat).len() == len);
            assert(zlib_stored_wire(frame@, checksum@).len() == 11 + frame@.payload.len());
            assert(len == 11 + frame@.payload.len() + tail@.len());
            assert(len > 0);
        }
        unsafe {
            state.prepare_call_input(ptr, len, crate::InflateFlush::Finish,
                Ghost(0nat), Tracked(Some(&input_owner)));
        }
        let previous;
        {
            let mut view = stream::InflateStreamView {
                next_in: ptr as *mut u8, avail_in: len as u32, total_in,
                next_out: output_ptr, avail_out: capacity as u32, total_out,
                msg: message, state: &mut state, alloc: allocator,
                data_type: 0, adler, reserved: 0,
            };
            let ghost initial_flags = view.state.flags.0;
            proof {
                assert(view.state.bit_reader.source() =~= seq![0x78u8, 0x01u8] + frame_bytes(frame@)
                    + (zlib_stored_checksum_bytes(checksum@) + tail@));
            }
            let prefix_code = zlib_stored_typed_output_prefix(
                &mut view, frame, Ghost(zlib_stored_checksum_bytes(checksum@) + tail@));
            assert(prefix_code == crate::ReturnCode::BufError);
            let consumed = 7 + capacity;
            vstd::layout::layout_for_type_is_valid::<u8>();
            proof {
                assert(ptr.addr() as nat + consumed as nat <= usize::MAX);
                vstd::arithmetic::div_mod::lemma_small_mod(
                    ptr.addr() as nat + consumed as nat, usize::MAX as nat + 1);
                let flags = view.state.flags.0;
                assert(flags & 1 != 0) by (bit_vector) requires flags == initial_flags | 1;
            }
            let rest_ptr = ptr.wrapping_add(consumed);
            let rest_len = len - consumed;
            view.next_in = rest_ptr as *mut u8;
            proof {
                assert(input_owner.values(consumed as nat, rest_len as nat)
                    =~= input_owner.values(0, len as nat).skip(consumed as int));
                assert(frame_bytes(frame@).skip(5) =~= frame@.payload);
                assert(crate::reader_input::bytes(rest_len, consumed as nat, Some(&input_owner))
                    =~= frame@.payload.skip(capacity as int) + zlib_stored_checksum_bytes(checksum@) + tail@);
            }
            let last_writer = unsafe { Writer::new_uninit(last_output_ptr, last_capacity, Tracked(&mut last_owner)) };
            let (retired, completed) = resume_zlib_stored_output(
                &mut view, rest_ptr, rest_len, Ghost(consumed as nat), Tracked(Some(&input_owner)),
                last_writer, frame, Ghost(capacity as nat), checksum, tail);
            previous = retired;
            pressure_metadata = (completed, view.total_in, view.total_out, view.adler, view.avail_out,
                view.data_type, view.next_in, view.avail_in, view.next_out);
        }
        proof {
            previous.storage_len();
            previous.initialized_frame();
            previous.release_frame();
            released_output = previous;
            state.writer.storage_len();
            state.writer.initialized_frame();
            state.writer.release_frame();
            released_last = state.writer;
            state.window.release_frame();
            released_window = state.window;
        }
    }
    proof {
        assert(has_resolved(released_output));
        assert(has_resolved(released_last));
        assert(has_resolved(released_window));
        assert(output_owner.view().contents == released_output.contents());
        assert(output_owner.values(0, capacity as nat) =~= frame@.payload.take(capacity as int));
        assert(last_owner.view().contents == released_last.contents());
        assert(last_owner.values(0, (frame@.payload.len() - capacity) as nat) =~= frame@.payload.skip(capacity as int));
        assert(window_owner.view().contents == released_window.contents());
        assert(window_owner.view().contents.skip(32768) == zero_padding);
        assert forall|i: int| 0 <= i < 64 implies
            #[trigger] window_owner.values(32768, 64)[i] == 0u8 by {
            assert(window_owner.view().contents[32768 + i] == zero_padding[i]);
        }
        assert(window_owner.values(32768, 64) =~= Seq::new(64, |_: int| 0u8));
    }
    (Tracked(input_owner), Tracked(output_owner), Tracked(last_owner), Tracked(window_owner), pressure_metadata)
}

#[cfg(target_arch = "x86")]
fn release_schedule_writers(mut outputs: Vec<Writer<'_>>)
    requires forall|i: int| 0 <= i < outputs.len() ==> (#[trigger] outputs@[i]).valid(),
    ensures
        forall|i: int| 0 <= i < outputs.len() ==>
            (#[trigger] outputs@[i]).released().ptr == outputs@[i].pointer_spec()
                && outputs@[i].released().contents == outputs@[i].contents(),
{
    let ghost supplied = outputs@;
    while outputs.len() > 0
        invariant
            outputs@ == supplied.take(outputs.len() as int),
            outputs.len() <= supplied.len(),
            forall|i: int| 0 <= i < supplied.len() ==> (#[trigger] supplied[i]).valid(),
            forall|i: int| outputs.len() <= i < supplied.len() ==>
                (#[trigger] supplied[i]).released().ptr == supplied[i].pointer_spec()
                    && supplied[i].released().contents == supplied[i].contents(),
        decreases outputs.len(),
    {
        let ghost released;
        {
            let writer = outputs.pop().unwrap();
            proof {
                writer.release_frame();
                released = writer;
            }
        }
        proof {
            assert(has_resolved(released));
            assert(released == supplied[outputs.len() as int]);
            assert(outputs@ =~= supplied.take(outputs.len() as int));
        }
    }
}

#[cfg(target_arch = "x86")]
fn empty_header_writers<'storage>(count: usize) -> (outputs: Vec<Writer<'storage>>)
    ensures outputs.len() == count,
        forall|i: int| 0 <= i < outputs.len() ==>
            (#[trigger] outputs@[i]).valid() && outputs@[i].filled_spec() == 0
                && outputs@[i].capacity_spec() == 0 && outputs@[i].pointer_spec().addr() != 0,
{
    let mut outputs: Vec<Writer<'storage>> = Vec::new();
    while outputs.len() < count
        invariant outputs.len() <= count,
            forall|i: int| 0 <= i < outputs.len() ==>
                (#[trigger] outputs@[i]).valid() && outputs@[i].filled_spec() == 0
                    && outputs@[i].capacity_spec() == 0 && outputs@[i].pointer_spec().addr() != 0,
        decreases count - outputs.len(),
    {
        outputs.push(Writer::new(&mut []));
    }
    outputs
}

#[cfg(target_arch = "x86")]
fn construct_and_reclaim_zlib_headers(
    ptr: *const u8, len: usize, input: Tracked<PointsToSlice<u8>>,
    output_ptr: *mut u8, capacity: usize, output: Tracked<PointsToSlice<u8>>,
    window_ptr: *mut u8, window: Tracked<PointsToSlice<u8>>,
    offers: &[u32], frame: Ghost<StoredFrame>, checksum: Ghost<u32>, tail: Ghost<Seq<u8>>,
    crc_fold: Crc32Fold, allocator: crate::allocate::Allocator<'_>,
) -> (result: (Tracked<PointsToSlice<u8>>, Tracked<PointsToSlice<u8>>, Tracked<PointsToSlice<u8>>,
    (crate::ReturnCode, core::ffi::c_ulong, core::ffi::c_ulong,
        crate::c_api::z_checksum, u32, i32, *mut u8, u32, *mut u8)))
    requires
        crate::stored_block_specs::body(frame@.body, frame@.payload),
        frame@.last,
        ptr.addr() != 0, output_ptr.addr() != 0, len <= u32::MAX,
        input@.matches_range(ptr as *mut u8, 0, len as nat), input@.initialized(0, len as nat),
        input@.values(0, len as nat) == zlib_stored_wire(frame@, checksum@) + tail@,
        frame@.payload.len() <= capacity <= u32::MAX,
        output@.matches_range(output_ptr, 0, capacity as nat), output@.len() == capacity,
        window@.matches_range(window_ptr, 0, 32832), window@.len() == 32832,
        offers.len() <= usize::MAX - 2,
    ensures
        result.0@ == input@,
        result.1@.matches_range(output_ptr, 0, capacity as nat), result.1@.len() == capacity,
        result.1@.initialized(0, frame@.payload.len()),
        result.1@.values(0, frame@.payload.len()) == frame@.payload,
        result.1@.view().contents.skip(frame@.payload.len() as int)
            == output@.view().contents.skip(frame@.payload.len() as int),
        result.2@.matches_range(window_ptr, 0, 32832), result.2@.len() == 32832,
        result.2@.initialized(0, 32832),
        result.2@.values(32768, 64) == Seq::new(64, |_: int| 0u8),
        result.3.0 == if checksum@ as int == crate::specs::checksum(frame@.payload) {
            crate::ReturnCode::StreamEnd
        } else { crate::ReturnCode::DataError },
        result.3.1 == 11 + frame@.payload.len(), result.3.2 == frame@.payload.len(),
        result.3.3 as int == crate::specs::checksum(frame@.payload),
        result.3.4 == capacity - frame@.payload.len(),
        result.3.5 == if checksum@ as int == crate::specs::checksum(frame@.payload) { 64i32 } else { 96i32 },
        result.3.6.addr() == ptr.addr() + 11 + frame@.payload.len(),
        result.3.7 == tail@.len(),
        result.3.8.addr() == output_ptr.addr() + frame@.payload.len(),
        result.3.8@.provenance == output_ptr@.provenance,
{
    let tracked input_owner = input.get();
    let tracked mut output_owner = output.get();
    let tracked mut window_owner = window.get();
    let ghost released_output;
    let ghost released_window;
    let recovery_metadata;
    {
        let initial_output = Writer::new(&mut []);
        let header_outputs = empty_header_writers(offers.len() + 2);
        let writer = unsafe { Writer::new_uninit(output_ptr, capacity, Tracked(&mut output_owner)) };
        let mut payload_outputs = Vec::new();
        payload_outputs.push(writer);
        let payload_offers = [0u32];
        let (state, header_retired, header_unused, payload_retired, payload_unused, metadata)
            = construct_zlib_header_io_schedule(
                ptr, len, Tracked(&input_owner), window_ptr, Tracked(&mut window_owner),
                initial_output, offers, header_outputs, &payload_offers, payload_outputs,
                frame, checksum, tail, crc_fold, allocator);
        proof {
            assert(payload_unused.len() == 0 && payload_retired.len() == 1);
            assert(payload_retired@.skip(1) =~= Seq::<Writer>::empty());
            assert(stored_output_schedule_cases::output_bytes(payload_retired@.skip(1)) =~= Seq::<u8>::empty());
            state.writer.storage_len();
            state.writer.initialized_frame();
            state.writer.release_frame();
            state.window.initialized_storage_frame();
            state.window.release_frame();
            released_output = state.writer;
            released_window = state.window;
        }
        release_schedule_writers(header_retired);
        release_schedule_writers(header_unused);
        release_schedule_writers(payload_retired);
        release_schedule_writers(payload_unused);
        recovery_metadata = metadata;
    }
    proof {
        assert(has_resolved(released_output));
        assert(has_resolved(released_window));
        assert(output_owner.view().contents == released_output.contents());
        assert(output_owner.values(0, frame@.payload.len()) =~= frame@.payload);
        assert(window_owner.view().contents == released_window.contents());
        assert forall|i: int| 0 <= i < 32832 implies
            #[trigger] window_owner.view().contents[i].is_init() by {
            assert(released_window.contents()[i].is_init());
        }
        let padding = Seq::new(64, |_: int| vstd::raw_ptr::MemContents::Init(0u8));
        assert forall|i: int| 0 <= i < 64 implies
            #[trigger] window_owner.values(32768, 64)[i] == 0u8 by {
            assert(window_owner.view().contents[32768 + i] == padding[i]);
        }
        assert(window_owner.values(32768, 64) =~= Seq::new(64, |_: int| 0u8));
    }
    (Tracked(input_owner), Tracked(output_owner), Tracked(window_owner), recovery_metadata)
}

#[cfg(target_arch = "x86")]
fn construct_and_reclaim_zlib_header_outputs(
    ptr: *const u8, len: usize, input: Tracked<PointsToSlice<u8>>,
    output_ptr: *mut u8, capacity: usize, output: Tracked<PointsToSlice<u8>>,
    last_ptr: *mut u8, last_capacity: usize, last_output: Tracked<PointsToSlice<u8>>,
    window_ptr: *mut u8, window: Tracked<PointsToSlice<u8>>,
    offers: &[u32], payload_offer: u32,
    frame: Ghost<StoredFrame>, checksum: Ghost<u32>, tail: Ghost<Seq<u8>>,
    crc_fold: Crc32Fold, allocator: crate::allocate::Allocator<'_>,
) -> (result: (Tracked<PointsToSlice<u8>>, Tracked<PointsToSlice<u8>>,
    Tracked<PointsToSlice<u8>>, Tracked<PointsToSlice<u8>>,
    (crate::ReturnCode, core::ffi::c_ulong, core::ffi::c_ulong,
        crate::c_api::z_checksum, u32, i32, *mut u8, u32, *mut u8), usize))
    requires
        crate::stored_block_specs::body(frame@.body, frame@.payload), frame@.last,
        ptr.addr() != 0, output_ptr.addr() != 0, last_ptr.addr() != 0, len <= u32::MAX,
        input@.matches_range(ptr as *mut u8, 0, len as nat), input@.initialized(0, len as nat),
        input@.values(0, len as nat) == zlib_stored_wire(frame@, checksum@) + tail@,
        capacity < frame@.payload.len(), frame@.payload.len() <= last_capacity <= u32::MAX,
        output@.matches_range(output_ptr, 0, capacity as nat), output@.len() == capacity,
        last_output@.matches_range(last_ptr, 0, last_capacity as nat), last_output@.len() == last_capacity,
        window@.matches_range(window_ptr, 0, 32832), window@.len() == 32832,
        offers.len() <= usize::MAX - 2,
    ensures
        result.0@ == input@, result.5 <= capacity,
        result.1@.matches_range(output_ptr, 0, capacity as nat), result.1@.len() == capacity,
        result.1@.initialized(0, result.5 as nat),
        result.1@.values(0, result.5 as nat) == frame@.payload.take(result.5 as int),
        result.1@.view().contents.skip(result.5 as int) == output@.view().contents.skip(result.5 as int),
        result.2@.matches_range(last_ptr, 0, last_capacity as nat), result.2@.len() == last_capacity,
        result.2@.initialized(0, (frame@.payload.len() - result.5) as nat),
        result.2@.values(0, (frame@.payload.len() - result.5) as nat) == frame@.payload.skip(result.5 as int),
        result.2@.view().contents.skip((frame@.payload.len() - result.5) as int)
            == last_output@.view().contents.skip((frame@.payload.len() - result.5) as int),
        result.3@.matches_range(window_ptr, 0, 32832), result.3@.len() == 32832,
        result.3@.initialized(0, 32832), result.3@.values(32768, 64) == Seq::new(64, |_: int| 0u8),
        result.4.0 == if checksum@ as int == crate::specs::checksum(frame@.payload) {
            crate::ReturnCode::StreamEnd
        } else { crate::ReturnCode::DataError },
        result.4.1 == 11 + frame@.payload.len(), result.4.2 == frame@.payload.len(),
        result.4.3 as int == crate::specs::checksum(frame@.payload),
        result.4.4 == last_capacity - (frame@.payload.len() - result.5),
        result.4.5 == if checksum@ as int == crate::specs::checksum(frame@.payload) { 64i32 } else { 96i32 },
        result.4.6.addr() == ptr.addr() + 11 + frame@.payload.len(), result.4.7 == tail@.len(),
        result.4.8.addr() == last_ptr.addr() + frame@.payload.len() - result.5,
        result.4.8@.provenance == last_ptr@.provenance,
{
    let tracked input_owner = input.get();
    let tracked mut output_owner = output.get();
    let tracked mut last_owner = last_output.get();
    let tracked mut window_owner = window.get();
    let ghost released_output;
    let ghost released_last;
    let ghost released_window;
    let two_output_metadata;
    let copied;
    {
        let initial_output = Writer::new(&mut []);
        let header_outputs = empty_header_writers(offers.len() + 2);
        let first = unsafe { Writer::new_uninit(output_ptr, capacity, Tracked(&mut output_owner)) };
        let last = unsafe { Writer::new_uninit(last_ptr, last_capacity, Tracked(&mut last_owner)) };
        let mut payload_outputs = Vec::new();
        payload_outputs.push(last);
        payload_outputs.push(first);
        let payload_offers = [0u32, payload_offer];
        let (state, header_retired, header_unused, mut payload_retired, payload_unused, metadata)
            = construct_zlib_header_io_schedule(
                ptr, len, Tracked(&input_owner), window_ptr, Tracked(&mut window_owner),
                initial_output, offers, header_outputs, &payload_offers, payload_outputs,
                frame, checksum, tail, crc_fold, allocator);
        proof {
            state.writer.storage_len();
            if payload_unused.len() == 1 {
                assert(payload_retired@.skip(1) =~= Seq::<Writer>::empty());
                assert(stored_output_schedule_cases::output_bytes(payload_retired@.skip(1)) =~= Seq::<u8>::empty());
                assert(false);
            }
            assert(payload_unused.len() == 0 && payload_retired.len() == 2);
            reveal_with_fuel(stored_output_schedule_cases::output_bytes, 2);
            assert(payload_retired@.skip(1) =~= seq![payload_retired@[1]]);
            assert(seq![payload_retired@[1]].drop_last() =~= Seq::<Writer>::empty());
            assert(stored_output_schedule_cases::output_bytes(payload_retired@.skip(1))
                =~= payload_retired@[1].bytes());
        }
        let previous = payload_retired.pop().unwrap();
        copied = previous.len();
        proof {
            previous.storage_len();
            previous.initialized_frame();
            previous.release_frame();
            state.writer.initialized_frame();
            state.writer.release_frame();
            assert(previous.bytes() =~= frame@.payload.take(copied as int));
            assert(state.writer.bytes() =~= frame@.payload.skip(copied as int));
            state.window.initialized_storage_frame();
            state.window.release_frame();
            released_output = previous;
            released_last = state.writer;
            released_window = state.window;
        }
        release_schedule_writers(header_retired);
        release_schedule_writers(header_unused);
        release_schedule_writers(payload_retired);
        release_schedule_writers(payload_unused);
        two_output_metadata = metadata;
    }
    proof {
        assert(has_resolved(released_output));
        assert(has_resolved(released_last));
        assert(has_resolved(released_window));
        assert(output_owner.view().contents == released_output.contents());
        assert(last_owner.view().contents == released_last.contents());
        assert(output_owner.values(0, copied as nat) =~= frame@.payload.take(copied as int));
        assert(last_owner.values(0, (frame@.payload.len() - copied) as nat) =~= frame@.payload.skip(copied as int));
        assert(window_owner.view().contents == released_window.contents());
        assert forall|i: int| 0 <= i < 32832 implies
            #[trigger] window_owner.view().contents[i].is_init() by {
            assert(released_window.contents()[i].is_init());
        }
        let padding = Seq::new(64, |_: int| vstd::raw_ptr::MemContents::Init(0u8));
        assert forall|i: int| 0 <= i < 64 implies
            #[trigger] window_owner.values(32768, 64)[i] == 0u8 by {
            assert(window_owner.view().contents[32768 + i] == padding[i]);
        }
        assert(window_owner.values(32768, 64) =~= Seq::new(64, |_: int| 0u8));
    }
    (Tracked(input_owner), Tracked(output_owner), Tracked(last_owner), Tracked(window_owner), two_output_metadata, copied)
}

#[cfg(target_arch = "x86")]
fn construct_and_release_zlib_header_schedule<'storage>(
    ptr: *const u8, len: usize, input: Tracked<&'storage PointsToSlice<u8>>,
    window_ptr: *mut u8, window: Tracked<&'storage mut PointsToSlice<u8>>,
    header_offers: &[u32], payload_offers: &[u32], outputs: Vec<Writer<'storage>>,
    frame: Ghost<StoredFrame>, checksum: Ghost<u32>, tail: Ghost<Seq<u8>>,
    crc_fold: Crc32Fold, allocator: crate::allocate::Allocator<'_>,
) -> (result: (
    (crate::ReturnCode, core::ffi::c_ulong, core::ffi::c_ulong,
        crate::c_api::z_checksum, u32, i32, *mut u8, u32, *mut u8),
    Ghost<Seq<Writer<'storage>>>, Ghost<Seq<Writer<'storage>>>))
    requires
        crate::stored_block_specs::body(frame@.body, frame@.payload),
        frame@.last,
        ptr.addr() != 0, len <= u32::MAX,
        input@.matches_range(ptr as *mut u8, 0, len as nat), input@.initialized(0, len as nat),
        input@.values(0, len as nat) == zlib_stored_wire(frame@, checksum@) + tail@,
        window@.matches_range(window_ptr, 0, 32832), window@.len() == 32832,
        header_offers.len() <= usize::MAX - 2,
        outputs.len() > 0, outputs.len() == payload_offers.len(),
        outputs@[0].capacity_spec() >= frame@.payload.len(),
        forall|i: int| 0 <= i < outputs.len() ==>
            (#[trigger] outputs@[i]).valid() && outputs@[i].filled_spec() == 0
                && outputs@[i].pointer_spec().addr() != 0 && outputs@[i].capacity_spec() <= u32::MAX,
    ensures
        result.1@.len() > 0, result.1@.len() + result.2@.len() == outputs.len(),
        result.2@ == outputs@.take(result.2@.len() as int),
        forall|i: int| 0 <= i < result.1@.len() ==>
            (#[trigger] result.1@[i]).valid()
                && stored_output_schedule_cases::same_storage(result.1@[i], outputs@[outputs.len() as int - 1 - i])
                && result.1@[i].released().contents == result.1@[i].contents()
                && result.1@[i].released().ptr == result.1@[i].pointer_spec()
                && result.1@[i].contents().skip(result.1@[i].filled_spec() as int)
                    == outputs@[outputs.len() as int - 1 - i].contents().skip(result.1@[i].filled_spec() as int),
        forall|i: int| 0 <= i < result.2@.len() ==>
            (#[trigger] result.2@[i]).released().contents == result.2@[i].contents()
                && result.2@[i].released().ptr == result.2@[i].pointer_spec(),
        stored_output_schedule_cases::output_bytes(result.1@) == frame@.payload,
        mut_ref_future(window@).matches_range(window_ptr, 0, 32832),
        mut_ref_future(window@).len() == 32832, mut_ref_future(window@).initialized(0, 32832),
        mut_ref_future(window@).values(32768, 64) == Seq::new(64, |_: int| 0u8),
        result.0.0 == if checksum@ as int == crate::specs::checksum(frame@.payload) {
            crate::ReturnCode::StreamEnd
        } else { crate::ReturnCode::DataError },
        result.0.1 == 11 + frame@.payload.len(), result.0.2 == frame@.payload.len(),
        result.0.3 as int == crate::specs::checksum(frame@.payload),
        result.0.4 == result.1@.last().capacity_spec() - result.1@.last().filled_spec(),
        result.0.5 == if checksum@ as int == crate::specs::checksum(frame@.payload) { 64i32 } else { 96i32 },
        result.0.6.addr() == ptr.addr() + 11 + frame@.payload.len(),
        result.0.7 <= tail@.len(), result.2@.len() == 0 ==> result.0.7 == tail@.len(),
        result.0.8.addr() == result.1@.last().pointer_spec().addr() + result.1@.last().filled_spec(),
        result.0.8@.provenance == result.1@.last().pointer_spec()@.provenance,
{
    let ghost completed;
    let ghost unused;
    let ghost released_output;
    let ghost released_window;
    let released_metadata;
    {
        let initial_output = Writer::new(&mut []);
        let header_outputs = empty_header_writers(header_offers.len() + 2);
        let (state, header_retired, header_unused, payload_retired, payload_unused, metadata)
            = construct_zlib_header_io_schedule(
                ptr, len, input, window_ptr, window, initial_output,
                header_offers, header_outputs, payload_offers, outputs,
                frame, checksum, tail, crc_fold, allocator);
        proof {
            completed = payload_retired@.skip(1) + seq![state.writer];
            unused = payload_unused@;
            assert(completed.drop_last() =~= payload_retired@.skip(1));
            assert(completed.last() == state.writer);
            assert(stored_output_schedule_cases::output_bytes(completed) == frame@.payload);
            state.writer.release_frame();
            state.window.initialized_storage_frame();
            state.window.release_frame();
            released_output = state.writer;
            released_window = state.window;
        }
        release_schedule_writers(header_retired);
        release_schedule_writers(header_unused);
        release_schedule_writers(payload_retired);
        release_schedule_writers(payload_unused);
        released_metadata = metadata;
    }
    proof {
        assert(has_resolved(released_output));
        assert(has_resolved(released_window));
        assert forall|i: int| 0 <= i < completed.len() implies
            (#[trigger] completed[i]).released().contents == completed[i].contents()
                && completed[i].released().ptr == completed[i].pointer_spec() by {
            if i == completed.len() - 1 { assert(completed[i] == released_output); }
        }
        let ghost permission = mut_ref_future(window@);
        assert(permission.view().contents == released_window.contents());
        assert forall|i: int| 0 <= i < 32832 implies
            #[trigger] permission.view().contents[i].is_init() by {
            assert(released_window.contents()[i].is_init());
        }
        let padding = Seq::new(64, |_: int| vstd::raw_ptr::MemContents::Init(0u8));
        assert forall|i: int| 0 <= i < 64 implies
            #[trigger] permission.values(32768, 64)[i] == 0u8 by {
            assert(permission.view().contents[32768 + i] == padding[i]);
        }
        assert(permission.values(32768, 64) =~= Seq::new(64, |_: int| 0u8));
    }
    (released_metadata, Ghost(completed), Ghost(unused))
}

#[cfg(target_arch = "x86")]
fn construct_zlib_header_io_schedule<'storage>(
    ptr: *const u8, len: usize, input: Tracked<&'storage PointsToSlice<u8>>,
    window_ptr: *mut u8, window: Tracked<&'storage mut PointsToSlice<u8>>,
    mut initial_output: Writer<'storage>,
    header_offers: &[u32], header_outputs: Vec<Writer<'storage>>,
    payload_offers: &[u32], payload_outputs: Vec<Writer<'storage>>,
    frame: Ghost<StoredFrame>, checksum: Ghost<u32>, tail: Ghost<Seq<u8>>,
    crc_fold: Crc32Fold, allocator: crate::allocate::Allocator<'_>,
) -> (result: (State<'storage>, Vec<Writer<'storage>>, Vec<Writer<'storage>>,
    Vec<Writer<'storage>>, Vec<Writer<'storage>>,
    (crate::ReturnCode, core::ffi::c_ulong, core::ffi::c_ulong,
        crate::c_api::z_checksum, u32, i32, *mut u8, u32, *mut u8)))
    requires
        crate::stored_block_specs::body(frame@.body, frame@.payload),
        frame@.last,
        ptr.addr() != 0, len <= u32::MAX,
        input@.matches_range(ptr as *mut u8, 0, len as nat), input@.initialized(0, len as nat),
        input@.values(0, len as nat) == zlib_stored_wire(frame@, checksum@) + tail@,
        window@.matches_range(window_ptr, 0, 32832), window@.len() == 32832,
        initial_output.valid(), initial_output.filled_spec() == 0,
        initial_output.pointer_spec().addr() != 0, initial_output.capacity_spec() <= u32::MAX,
        header_outputs.len() == header_offers.len() + 2,
        payload_outputs.len() > 0, payload_outputs.len() == payload_offers.len(),
        payload_outputs@[0].capacity_spec() >= frame@.payload.len(),
        forall|i: int| 0 <= i < header_outputs.len() ==>
            (#[trigger] header_outputs@[i]).valid() && header_outputs@[i].filled_spec() == 0
                && header_outputs@[i].pointer_spec().addr() != 0 && header_outputs@[i].capacity_spec() <= u32::MAX,
        forall|i: int| 0 <= i < payload_outputs.len() ==>
            (#[trigger] payload_outputs@[i]).valid() && payload_outputs@[i].filled_spec() == 0
                && payload_outputs@[i].pointer_spec().addr() != 0 && payload_outputs@[i].capacity_spec() <= u32::MAX,
    ensures
        result.0.writer.valid(), result.0.window.valid(), result.0.window.ring_valid(),
        result.0.window.storage_initialized(), result.0.window.pointer_spec() == window_ptr,
        result.0.window.capacity_spec() == 32832, result.0.window.size_spec() == 32768,
        !result.0.window.owns_storage(),
        result.0.window.released() == Some(mut_ref_future(window@).view()),
        result.0.window.contents().skip(32768)
            == Seq::new(64, |_: int| vstd::raw_ptr::MemContents::Init(0u8)),
        result.0.mode == if checksum@ as int == crate::specs::checksum(frame@.payload) { Mode::Done } else { Mode::Bad },
        result.0.error_message == if checksum@ as int == crate::specs::checksum(frame@.payload) {
            None
        } else { Some("incorrect data check\0") },
        result.0.total == frame@.payload.len(),
        result.0.checksum as int == crate::specs::checksum(frame@.payload),
        result.0.bit_reader.cache_valid(), result.0.bit_reader.clean_cache(),
        result.0.bit_reader.source() == tail@.take(result.5.7 as int),
        result.0.bit_reader.remaining() == result.5.7,
        result.1.len() > 0, result.1.len() + result.2.len() == header_outputs.len(),
        result.1@[0] == initial_output, result.2@ == header_outputs@.take(result.2.len() as int),
        forall|i: int| 0 <= i < result.1.len() ==> (#[trigger] result.1@[i]).valid(),
        forall|i: int| 1 <= i < result.1.len() ==>
            #[trigger] result.1@[i] == header_outputs@[header_outputs.len() as int - i],
        result.3.len() > 0, result.3.len() + result.4.len() == payload_outputs.len(),
        result.3@[0] == header_outputs@[result.2.len() as int],
        result.4@ == payload_outputs@.take(result.4.len() as int),
        forall|i: int| 0 <= i < result.3.len() ==> (#[trigger] result.3@[i]).valid(),
        forall|i: int| 1 <= i < result.3.len() ==>
            stored_output_schedule_cases::same_storage(#[trigger] result.3@[i], payload_outputs@[payload_outputs.len() as int - i])
                && result.3@[i].contents().skip(result.3@[i].filled_spec() as int)
                    == payload_outputs@[payload_outputs.len() as int - i].contents().skip(result.3@[i].filled_spec() as int),
        stored_output_schedule_cases::same_storage(result.0.writer, payload_outputs@[result.4.len() as int]),
        result.0.writer.contents().skip(result.0.writer.filled_spec() as int)
            == payload_outputs@[result.4.len() as int].contents().skip(result.0.writer.filled_spec() as int),
        stored_output_schedule_cases::output_bytes(result.3@.skip(1)) + result.0.writer.bytes() == frame@.payload,
        result.5.0 == if checksum@ as int == crate::specs::checksum(frame@.payload) {
            crate::ReturnCode::StreamEnd
        } else { crate::ReturnCode::DataError },
        result.5.1 == 11 + frame@.payload.len(), result.5.2 == frame@.payload.len(),
        result.5.3 as int == crate::specs::checksum(frame@.payload),
        result.5.4 == result.0.writer.capacity_spec() - result.0.writer.filled_spec(),
        result.5.5 == if checksum@ as int == crate::specs::checksum(frame@.payload) { 64i32 } else { 96i32 },
        result.5.6.addr() == ptr.addr() + 11 + frame@.payload.len(),
        result.5.7 <= tail@.len(), result.4.len() == 0 ==> result.5.7 == tail@.len(),
        result.5.8.addr() == result.0.writer.pointer_spec().addr() + result.0.writer.filled_spec(),
        result.5.8@.provenance == result.0.writer.pointer_spec()@.provenance,
{
    let tracked lender = input.get();
    let capacity = initial_output.capacity();
    let output_ptr = initial_output.next_out() as *mut u8;
    let mut state = State::new_with_crc(&[], initial_output, crc_fold);
    state.window = unsafe {
        Window::from_raw_parts(window_ptr, 32832,
            Tracked(crate::weak_slice::StoragePermission::Borrowed(window.get())))
    };
    state.window.initialize_storage();
    proof { state.window.history_frame(); }
    let ghost zero_padding = Seq::new(64, |_: int| vstd::raw_ptr::MemContents::Init(0u8));
    assert(state.window.contents().skip(32768) =~= zero_padding);
    let configured = state.configure_reset_window(15);
    assert(configured.is_ok());
    let mut total_in = 0;
    let mut total_out = 0;
    let mut message = core::ptr::null_mut();
    let mut adler = 0;
    let reset = state.reset_keep_fields(&mut total_in, &mut total_out, &mut message, &mut adler);
    assert(reset == crate::ReturnCode::Ok);
    assert(((4u8 & 252u8) | 4u8) & 1u8 == 0u8) by (bit_vector);
    proof {
        assert(lender.values(0, len as nat).len() == len);
        assert(len == 11 + frame@.payload.len() + tail@.len());
        assert(frame_bytes(frame@).skip(5) =~= frame@.payload);
    }
    let (header_retired, header_unused, payload_retired, payload_unused, header_io_metadata);
    {
        let mut view = stream::InflateStreamView {
            next_in: ptr as *mut u8, avail_in: 0, total_in,
            next_out: output_ptr, avail_out: capacity as u32, total_out,
            msg: message, state: &mut state, alloc: allocator,
            data_type: 0, adler, reserved: 0,
        };
        proof {
            view.state.bit_reader.input_frame();
            assert(view.state.bit_reader.source() =~= Seq::<u8>::empty());
            assert(bits::buffered_bits(view.state.bit_reader.word(), 0) =~= Seq::<bool>::empty());
            assert(seq![0x78u8, 0x01u8].take(0) =~= Seq::<u8>::empty());
            assert(bits::input_bits(Seq::<u8>::empty()) =~= Seq::<bool>::empty());
            assert(5u8 & 1u8 == 1u8) by (bit_vector);
            assert(zlib_header_io_phase(view, frame@, 0));
            assert(crate::reader_input::readable(ptr, 7, 0, Some(lender)));
            assert(lender.values(0, 7) =~= lender.values(0, len as nat).take(7));
            assert(crate::reader_input::bytes(7, 0, Some(lender))
                =~= seq![0x78u8, 0x01u8] + frame_bytes(frame@).take(5));
        }
        let (retired_headers, unused_headers) = resume_zlib_header_schedule(
            &mut view, ptr, Ghost(0nat), Tracked(lender), header_offers, header_outputs, frame);
        proof {
            if frame@.payload.len() == 0 {
                assert(frame@.payload =~= Seq::<u8>::empty());
                assert(crate::specs::checksum(frame@.payload) == 1);
                assert(zlib_stored_checksum_bytes(checksum@).take(0) =~= Seq::<u8>::empty());
                assert(bits::input_bits(Seq::<u8>::empty()) =~= Seq::<bool>::empty());
            }
        }
        assert(zlib_io_pending(view, frame@, checksum@, 0, 0));
        vstd::layout::layout_for_type_is_valid::<u8>();
        proof {
            vstd::arithmetic::div_mod::lemma_small_mod(ptr.addr() as nat + 7, usize::MAX as nat + 1);
        }
        let rest_ptr = ptr.wrapping_add(7);
        let rest_len = len - 7;
        proof {
            assert(crate::reader_input::readable(rest_ptr, rest_len, 7, Some(lender)));
            assert(lender.values(7, rest_len as nat) =~= lender.values(0, len as nat).skip(7));
            assert(crate::reader_input::bytes(rest_len, 7, Some(lender))
                =~= frame@.payload + zlib_stored_checksum_bytes(checksum@) + tail@);
            assert((frame@.payload + zlib_stored_checksum_bytes(checksum@) + tail@).skip(0)
                =~= frame@.payload + zlib_stored_checksum_bytes(checksum@) + tail@);
        }
        let (retired_payload, unused_payload, completed_code) = resume_zlib_stored_io_schedule(
            &mut view, rest_ptr, rest_len, Ghost(7nat), Tracked(lender),
            payload_offers, payload_outputs, frame, checksum, 0, 0, tail);
        proof { assert(frame@.payload.skip(0) =~= frame@.payload); }
        header_retired = retired_headers;
        header_unused = unused_headers;
        payload_retired = retired_payload;
        payload_unused = unused_payload;
        header_io_metadata = (completed_code, view.total_in, view.total_out, view.adler,
            view.avail_out, view.data_type, view.next_in, view.avail_in, view.next_out);
    }
    (state, header_retired, header_unused, payload_retired, payload_unused, header_io_metadata)
}

#[cfg(target_arch = "x86")]
fn construct_zlib_stored_io_schedule<'storage>(
    ptr: *const u8, len: usize, input: Tracked<&'storage PointsToSlice<u8>>,
    window_ptr: *mut u8, window: Tracked<&'storage mut PointsToSlice<u8>>,
    offers: &[u32], mut outputs: Vec<Writer<'storage>>,
    frame: Ghost<StoredFrame>, checksum: Ghost<u32>, tail: Ghost<Seq<u8>>,
    crc_fold: Crc32Fold, allocator: crate::allocate::Allocator<'_>,
) -> (result: (State<'storage>, Vec<Writer<'storage>>, Vec<Writer<'storage>>,
    (crate::ReturnCode, core::ffi::c_ulong, core::ffi::c_ulong,
        crate::c_api::z_checksum, u32, i32, *mut u8, u32, *mut u8)))
    requires
        crate::stored_block_specs::body(frame@.body, frame@.payload), frame@.last,
        ptr.addr() != 0, len <= u32::MAX,
        input@.matches_range(ptr as *mut u8, 0, len as nat), input@.initialized(0, len as nat),
        input@.values(0, len as nat) == zlib_stored_wire(frame@, checksum@) + tail@,
        window@.matches_range(window_ptr, 0, 32832), window@.len() == 32832,
        outputs.len() > 1, outputs.len() == offers.len() + 1,
        outputs@.last().capacity_spec() < frame@.payload.len(),
        outputs@[0].capacity_spec() >= frame@.payload.len() - outputs@.last().capacity_spec(),
        forall|i: int| 0 <= i < outputs.len() ==>
            (#[trigger] outputs@[i]).valid() && outputs@[i].filled_spec() == 0
                && outputs@[i].pointer_spec().addr() != 0 && outputs@[i].capacity_spec() <= u32::MAX,
    ensures
        result.0.writer.valid(), result.0.window.valid(), result.0.window.ring_valid(),
        result.0.window.storage_initialized(), result.0.window.pointer_spec() == window_ptr,
        result.0.window.capacity_spec() == 32832, result.0.window.size_spec() == 32768,
        !result.0.window.owns_storage(),
        result.0.window.released() == Some(mut_ref_future(window@).view()),
        result.0.window.contents().skip(32768)
            == Seq::new(64, |_: int| vstd::raw_ptr::MemContents::Init(0u8)),
        result.0.mode == if checksum@ as int == crate::specs::checksum(frame@.payload) { Mode::Done } else { Mode::Bad },
        result.0.error_message == if checksum@ as int == crate::specs::checksum(frame@.payload) {
            None
        } else { Some("incorrect data check\0") },
        result.0.total == frame@.payload.len(),
        result.0.checksum as int == crate::specs::checksum(frame@.payload),
        result.0.bit_reader.cache_valid(), result.0.bit_reader.clean_cache(),
        result.0.bit_reader.source() == tail@.take(result.3.7 as int),
        result.0.bit_reader.remaining() == result.3.7,
        result.1.len() > 0, result.1.len() + result.2.len() + 1 == outputs.len(),
        result.2@ == outputs@.take(result.2.len() as int),
        forall|i: int| 0 <= i < result.1.len() ==> (#[trigger] result.1@[i]).valid()
            && stored_output_schedule_cases::same_storage(result.1@[i], outputs@[outputs.len() as int - 1 - i])
            && result.1@[i].contents().skip(result.1@[i].filled_spec() as int)
                == outputs@[outputs.len() as int - 1 - i].contents().skip(result.1@[i].filled_spec() as int),
        stored_output_schedule_cases::same_storage(result.0.writer, outputs@[result.2.len() as int]),
        result.0.writer.contents().skip(result.0.writer.filled_spec() as int)
            == outputs@[result.2.len() as int].contents().skip(result.0.writer.filled_spec() as int),
        stored_output_schedule_cases::output_bytes(result.1@) + result.0.writer.bytes() == frame@.payload,
        result.3.0 == if checksum@ as int == crate::specs::checksum(frame@.payload) {
            crate::ReturnCode::StreamEnd
        } else { crate::ReturnCode::DataError },
        result.3.1 == 11 + frame@.payload.len(), result.3.2 == frame@.payload.len(),
        result.3.3 as int == crate::specs::checksum(frame@.payload),
        result.3.4 == result.0.writer.capacity_spec() - result.0.writer.filled_spec(),
        result.3.5 == if checksum@ as int == crate::specs::checksum(frame@.payload) { 64i32 } else { 96i32 },
        result.3.6.addr() == ptr.addr() + 11 + frame@.payload.len(),
        result.3.7 <= tail@.len(), result.2.len() == 0 ==> result.3.7 == tail@.len(),
        result.3.8.addr() == result.0.writer.pointer_spec().addr() + result.0.writer.filled_spec(),
        result.3.8@.provenance == result.0.writer.pointer_spec()@.provenance,
{
    let ghost supplied = outputs@;
    let tracked lender = input.get();
    let mut first = outputs.pop().unwrap();
    let capacity = first.capacity();
    let output_ptr = first.next_out() as *mut u8;
    proof { first.storage_len(); }
    let mut state = State::new_with_crc(&[], first, crc_fold);
    state.window = unsafe {
        Window::from_raw_parts(window_ptr, 32832,
            Tracked(crate::weak_slice::StoragePermission::Borrowed(window.get())))
    };
    state.window.initialize_storage();
    proof { state.window.history_frame(); }
    let ghost zero_padding = Seq::new(64, |_: int| vstd::raw_ptr::MemContents::Init(0u8));
    assert(state.window.contents().skip(32768) =~= zero_padding);
    let configured = state.configure_reset_window(15);
    assert(configured.is_ok());
    let mut total_in = 0;
    let mut total_out = 0;
    let mut message = core::ptr::null_mut();
    let mut adler = 0;
    let reset = state.reset_keep_fields(&mut total_in, &mut total_out, &mut message, &mut adler);
    assert(reset == crate::ReturnCode::Ok);
    assert(((4u8 & 252u8) | 4u8) & 1u8 == 0u8) by (bit_vector);
    proof {
        frame_encoding(frame@);
        assert(lender.values(0, len as nat).len() == len);
        assert(zlib_stored_wire(frame@, checksum@).len() == 11 + frame@.payload.len());
        assert(len == 11 + frame@.payload.len() + tail@.len());
        assert(outputs@ =~= supplied.drop_last());
        assert(first == supplied.last());
    }
    unsafe {
        state.prepare_call_input(ptr, len, crate::InflateFlush::Finish,
            Ghost(0nat), Tracked(Some(lender)));
    }
    let (retired, unused, streaming_metadata);
    {
        let mut view = stream::InflateStreamView {
            next_in: ptr as *mut u8, avail_in: len as u32, total_in,
            next_out: output_ptr, avail_out: capacity as u32, total_out,
            msg: message, state: &mut state, alloc: allocator,
            data_type: 0, adler, reserved: 0,
        };
        proof {
            assert(view.state.bit_reader.source() =~= seq![0x78u8, 0x01u8] + frame_bytes(frame@)
                + (zlib_stored_checksum_bytes(checksum@) + tail@));
        }
        let ghost initial_flags = view.state.flags.0;
        let code = zlib_stored_typed_output_prefix(
            &mut view, frame, Ghost(zlib_stored_checksum_bytes(checksum@) + tail@));
        assert(code == crate::ReturnCode::BufError);
        let ghost first_written = view.state.writer;
        proof {
            let flags = view.state.flags.0;
            assert(flags & 1 != 0) by (bit_vector) requires flags == initial_flags | 1;
            assert(zlib_io_pending(view, frame@, checksum@, capacity as nat, capacity as nat));
            assert(first_written.bytes() == frame@.payload.take(capacity as int));
            first_written.storage_len();
            assert(first_written.contents().skip(capacity as int) =~= Seq::empty());
            assert(first.contents().skip(capacity as int) =~= Seq::empty());
        }
        let header_consumed = 7 + capacity;
        vstd::layout::layout_for_type_is_valid::<u8>();
        proof {
            vstd::arithmetic::div_mod::lemma_small_mod(
                ptr.addr() as nat + header_consumed as nat, usize::MAX as nat + 1);
        }
        let rest_ptr = ptr.wrapping_add(header_consumed);
        let rest_len = len - header_consumed;
        proof {
            assert(lender.values(header_consumed as nat, rest_len as nat)
                =~= lender.values(0, len as nat).skip(header_consumed as int));
            assert(frame_bytes(frame@).skip(5) =~= frame@.payload);
            assert(crate::reader_input::bytes(rest_len, header_consumed as nat, Some(lender))
                =~= (frame@.payload + zlib_stored_checksum_bytes(checksum@) + tail@).skip(capacity as int));
        }
        let (completed_outputs, remaining_outputs, completed_code) = resume_zlib_stored_io_schedule(
            &mut view, rest_ptr, rest_len, Ghost(header_consumed as nat), Tracked(lender),
            offers, outputs, frame, checksum, capacity, capacity, tail);
        proof {
            assert(completed_outputs@[0] == first_written);
            stored_output_schedule_cases::output_bytes_concat(
                completed_outputs@.take(1), completed_outputs@.skip(1));
            assert(completed_outputs@.take(1) + completed_outputs@.skip(1) =~= completed_outputs@);
            assert(completed_outputs@.take(1).drop_last() =~= Seq::<Writer<'storage>>::empty());
            assert(completed_outputs@.take(1).last() == first_written);
            reveal_with_fuel(stored_output_schedule_cases::output_bytes, 2);
            assert(stored_output_schedule_cases::output_bytes(completed_outputs@.take(1))
                =~= frame@.payload.take(capacity as int));
            assert(frame@.payload.take(capacity as int) + frame@.payload.skip(capacity as int) =~= frame@.payload);
            assert(stored_output_schedule_cases::output_bytes(completed_outputs@) + view.state.writer.bytes()
                =~= frame@.payload);
            assert forall|i: int| 0 <= i < completed_outputs.len() implies
                (#[trigger] completed_outputs@[i]).valid()
                && stored_output_schedule_cases::same_storage(completed_outputs@[i], supplied[supplied.len() as int - 1 - i])
                && completed_outputs@[i].contents().skip(completed_outputs@[i].filled_spec() as int)
                    == supplied[supplied.len() as int - 1 - i].contents().skip(completed_outputs@[i].filled_spec() as int) by {
                if i == 0 { assert(completed_outputs@[i] == first_written); }
                else { assert(outputs@[outputs.len() as int - i] == supplied[supplied.len() as int - 1 - i]); }
            }
            assert(remaining_outputs@ =~= supplied.take(remaining_outputs.len() as int));
        }
        retired = completed_outputs;
        unused = remaining_outputs;
        streaming_metadata = (completed_code, view.total_in, view.total_out, view.adler, view.avail_out,
            view.data_type, view.next_in, view.avail_in, view.next_out);
    }
    (state, retired, unused, streaming_metadata)
}

#[cfg(target_arch = "x86")]
fn construct_zlib_stored_outputs<'storage>(
    ptr: *const u8, len: usize, input: Tracked<&'storage PointsToSlice<u8>>,
    window_ptr: *mut u8, window: Tracked<&'storage mut PointsToSlice<u8>>,
    mut outputs: Vec<Writer<'storage>>,
    frame: Ghost<StoredFrame>, checksum: Ghost<u32>, tail: Ghost<Seq<u8>>,
    crc_fold: Crc32Fold, allocator: crate::allocate::Allocator<'_>,
) -> (result: (State<'storage>, Vec<Writer<'storage>>, Vec<Writer<'storage>>,
    (crate::ReturnCode, core::ffi::c_ulong, core::ffi::c_ulong,
        crate::c_api::z_checksum, u32, i32, *mut u8, u32, *mut u8)))
    requires
        crate::stored_block_specs::body(frame@.body, frame@.payload), frame@.last,
        ptr.addr() != 0, len <= u32::MAX,
        input@.matches_range(ptr as *mut u8, 0, len as nat), input@.initialized(0, len as nat),
        input@.values(0, len as nat) == zlib_stored_wire(frame@, checksum@) + tail@,
        window@.matches_range(window_ptr, 0, 32832), window@.len() == 32832,
        outputs.len() > 1, outputs@.last().capacity_spec() < frame@.payload.len(),
        stored_output_schedule_cases::capacity_sum(outputs@) >= frame@.payload.len(),
        forall|i: int| 0 <= i < outputs.len() ==>
            (#[trigger] outputs@[i]).valid() && outputs@[i].filled_spec() == 0
                && outputs@[i].pointer_spec().addr() != 0 && outputs@[i].capacity_spec() <= u32::MAX,
    ensures
        result.0.writer.valid(), result.0.window.valid(), result.0.window.ring_valid(),
        result.0.window.storage_initialized(), result.0.window.pointer_spec() == window_ptr,
        result.0.window.capacity_spec() == 32832, result.0.window.size_spec() == 32768,
        !result.0.window.owns_storage(),
        result.0.window.released() == Some(mut_ref_future(window@).view()),
        result.0.window.contents().skip(32768)
            == Seq::new(64, |_: int| vstd::raw_ptr::MemContents::Init(0u8)),
        result.0.mode == if checksum@ as int == crate::specs::checksum(frame@.payload) { Mode::Done } else { Mode::Bad },
        result.0.error_message == if checksum@ as int == crate::specs::checksum(frame@.payload) {
            None
        } else { Some("incorrect data check\0") },
        result.0.total == frame@.payload.len(),
        result.0.checksum as int == crate::specs::checksum(frame@.payload),
        result.0.bit_reader.cache_valid(), result.0.bit_reader.clean_cache(),
        result.0.bit_reader.source() == tail@, result.0.bit_reader.remaining() == tail@.len(),
        result.1.len() > 0, result.1.len() + result.2.len() + 1 == outputs.len(),
        result.2@ == outputs@.take(result.2.len() as int),
        forall|i: int| 0 <= i < result.1.len() ==> (#[trigger] result.1@[i]).valid()
            && stored_output_schedule_cases::same_storage(result.1@[i], outputs@[outputs.len() as int - 1 - i])
            && result.1@[i].filled_spec() == outputs@[outputs.len() as int - 1 - i].capacity_spec(),
        stored_output_schedule_cases::same_storage(result.0.writer, outputs@[result.2.len() as int]),
        result.0.writer.contents().skip(result.0.writer.filled_spec() as int)
            == outputs@[result.2.len() as int].contents().skip(result.0.writer.filled_spec() as int),
        stored_output_schedule_cases::output_bytes(result.1@) + result.0.writer.bytes() == frame@.payload,
        result.3.0 == if checksum@ as int == crate::specs::checksum(frame@.payload) {
            crate::ReturnCode::StreamEnd
        } else { crate::ReturnCode::DataError },
        result.3.1 == 11 + frame@.payload.len(), result.3.2 == frame@.payload.len(),
        result.3.3 as int == crate::specs::checksum(frame@.payload),
        result.3.4 == result.0.writer.capacity_spec() - result.0.writer.filled_spec(),
        result.3.5 == if checksum@ as int == crate::specs::checksum(frame@.payload) { 64i32 } else { 96i32 },
        result.3.6.addr() == ptr.addr() + 11 + frame@.payload.len(), result.3.7 == tail@.len(),
        result.3.8.addr() == result.0.writer.pointer_spec().addr() + result.0.writer.filled_spec(),
        result.3.8@.provenance == result.0.writer.pointer_spec()@.provenance,
{
    let ghost supplied = outputs@;
    let tracked lender = input.get();
    let mut first = outputs.pop().unwrap();
    let capacity = first.capacity();
    let output_ptr = first.next_out() as *mut u8;
    let mut state = State::new_with_crc(&[], first, crc_fold);
    state.window = unsafe {
        Window::from_raw_parts(window_ptr, 32832,
            Tracked(crate::weak_slice::StoragePermission::Borrowed(window.get())))
    };
    state.window.initialize_storage();
    proof { state.window.history_frame(); }
    let ghost zero_padding = Seq::new(64, |_: int| vstd::raw_ptr::MemContents::Init(0u8));
    assert(state.window.contents().skip(32768) =~= zero_padding);
    let configured = state.configure_reset_window(15);
    assert(configured.is_ok());
    let mut total_in = 0;
    let mut total_out = 0;
    let mut message = core::ptr::null_mut();
    let mut adler = 0;
    let reset = state.reset_keep_fields(&mut total_in, &mut total_out, &mut message, &mut adler);
    assert(reset == crate::ReturnCode::Ok);
    assert(((4u8 & 252u8) | 4u8) & 1u8 == 0u8) by (bit_vector);
    proof {
        frame_encoding(frame@);
        assert(lender.values(0, len as nat).len() == len);
        assert(zlib_stored_wire(frame@, checksum@).len() == 11 + frame@.payload.len());
        assert(len == 11 + frame@.payload.len() + tail@.len());
        assert(outputs@ =~= supplied.drop_last());
        assert(first == supplied.last());
    }
    unsafe {
        state.prepare_call_input(ptr, len, crate::InflateFlush::Finish,
            Ghost(0nat), Tracked(Some(lender)));
    }
    let (retired, unused, schedule_metadata);
    {
        let mut view = stream::InflateStreamView {
            next_in: ptr as *mut u8, avail_in: len as u32, total_in,
            next_out: output_ptr, avail_out: capacity as u32, total_out,
            msg: message, state: &mut state, alloc: allocator,
            data_type: 0, adler, reserved: 0,
        };
        proof {
            assert(view.state.bit_reader.source() =~= seq![0x78u8, 0x01u8] + frame_bytes(frame@)
                + (zlib_stored_checksum_bytes(checksum@) + tail@));
        }
        let ghost initial_flags = view.state.flags.0;
        let code = zlib_stored_typed_output_prefix(
            &mut view, frame, Ghost(zlib_stored_checksum_bytes(checksum@) + tail@));
        assert(code == crate::ReturnCode::BufError);
        let ghost first_written = view.state.writer;
        proof {
            let flags = view.state.flags.0;
            assert(flags & 1 != 0) by (bit_vector) requires flags == initial_flags | 1;
            assert(zlib_output_pending(view, frame@, capacity as nat));
            assert(first_written.bytes() == frame@.payload.take(capacity as int));
        }
        let consumed = 7 + capacity;
        vstd::layout::layout_for_type_is_valid::<u8>();
        proof {
            vstd::arithmetic::div_mod::lemma_small_mod(
                ptr.addr() as nat + consumed as nat, usize::MAX as nat + 1);
        }
        let rest_ptr = ptr.wrapping_add(consumed);
        let rest_len = len - consumed;
        proof {
            assert(lender.values(consumed as nat, rest_len as nat)
                =~= lender.values(0, len as nat).skip(consumed as int));
            assert(frame_bytes(frame@).skip(5) =~= frame@.payload);
            assert(crate::reader_input::bytes(rest_len, consumed as nat, Some(lender))
                =~= frame@.payload.skip(capacity as int) + zlib_stored_checksum_bytes(checksum@) + tail@);
        }
        let (completed_outputs, remaining_outputs, completed_code) = resume_zlib_stored_outputs(
            &mut view, rest_ptr, rest_len, Ghost(consumed as nat), Tracked(lender),
            outputs, frame, capacity, checksum, tail);
        proof {
            assert(completed_outputs@[0] == first_written);
            stored_output_schedule_cases::output_bytes_concat(
                completed_outputs@.take(1), completed_outputs@.skip(1));
            assert(completed_outputs@.take(1) + completed_outputs@.skip(1) =~= completed_outputs@);
            assert(completed_outputs@.take(1).drop_last() =~= Seq::<Writer<'storage>>::empty());
            assert(completed_outputs@.take(1).last() == first_written);
            reveal_with_fuel(stored_output_schedule_cases::output_bytes, 2);
            assert(stored_output_schedule_cases::output_bytes(completed_outputs@.take(1))
                =~= frame@.payload.take(capacity as int));
            assert(frame@.payload.take(capacity as int) + frame@.payload.skip(capacity as int) =~= frame@.payload);
            assert(stored_output_schedule_cases::output_bytes(completed_outputs@) + view.state.writer.bytes()
                =~= frame@.payload);
            assert forall|i: int| 0 <= i < completed_outputs.len() implies
                (#[trigger] completed_outputs@[i]).valid()
                && stored_output_schedule_cases::same_storage(completed_outputs@[i], supplied[supplied.len() as int - 1 - i])
                && completed_outputs@[i].filled_spec() == supplied[supplied.len() as int - 1 - i].capacity_spec() by {
                if i == 0 { assert(completed_outputs@[i] == first_written); }
                else { assert(outputs@[outputs.len() as int - i] == supplied[supplied.len() as int - 1 - i]); }
            }
            assert(remaining_outputs@ =~= supplied.take(remaining_outputs.len() as int));
        }
        retired = completed_outputs;
        unused = remaining_outputs;
        schedule_metadata = (completed_code, view.total_in, view.total_out, view.adler, view.avail_out,
            view.data_type, view.next_in, view.avail_in, view.next_out);
    }
    (state, retired, unused, schedule_metadata)
}

#[verifier::spinoff_prover]
proof fn control_prefix_header(
    frame: StoredFrame, offered: nat, length: nat, capacity: nat, flush: crate::InflateFlush,
)
    requires crate::stored_block_specs::body(frame.body, frame.payload),
        offered <= frame_bytes(frame).len(),
        matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
    ensures stored_dispatch::control_run(Mode::TypeDo, flush, false,
        bits::input_bits(frame_bytes(frame).take(offered as int)), length, capacity)
        == if offered == 0 {
            stored_dispatch::control_exit(type_dispatch::TypeStep::Return(crate::ReturnCode::Ok),
                Mode::TypeDo, false, length, Seq::empty())
        } else if offered < 5 {
            stored_dispatch::control_exit(type_dispatch::TypeStep::Return(crate::ReturnCode::Ok),
                Mode::Stored, frame.last, length, bits::input_bits(frame.body.take(offered as int - 1)))
        } else {
            stored_dispatch::control_run(Mode::CopyBlock, flush, frame.last,
                bits::input_bits(frame.payload.take(offered as int - 5)), frame.payload.len(), capacity)
        },
{
    let input = bits::input_bits(frame_bytes(frame).take(offered as int));
    if offered == 0 {
        assert(input =~= Seq::<bool>::empty());
        assert(input.skip(0) =~= input);
        stored_dispatch::control_tag_step(flush, false, input, length, capacity,
            type_dispatch::TypeAction::NeedHeader, false, input);
    } else {
        frame_encoding(frame);
        let body = frame.body.take(offered as int - 1);
        let after_tag = Seq::new(5, |_: int| false) + bits::input_bits(body);
        let tag = crate::block_header_specs::bits(crate::block_header::BlockType::StoredBlock, frame.last);
        assert(input =~= bits::input_bits(frame_bytes(frame)).take(8 * offered as int));
        assert(input =~= tag + after_tag);
        assert(input.skip(3) =~= after_tag);
        crate::block_start_proofs::emitted(crate::block_header::BlockType::StoredBlock, frame.last, after_tag);
        stored_dispatch::control_tag_step(flush, false, input, length, capacity,
            type_dispatch::TypeAction::Advance { next: Mode::Stored, last: frame.last }, frame.last, after_tag);
        assert(after_tag.len() % 8 == 5);
        assert(after_tag.skip(5) =~= bits::input_bits(body));
        assert(after_tag.take(0) =~= Seq::<bool>::empty());
        if offered < 5 {
            stored_dispatch::control_stored_step(Mode::Stored, flush, frame.last, after_tag,
                length, capacity, stored_dispatch::StoredAction::NeedHeader, length, bits::input_bits(body));
        } else {
            crate::stored_start_proofs::emitted_body(frame.body, frame.payload);
            assert(bits::input_bits(frame.body).skip(0) =~= bits::input_bits(frame.body));
            assert(after_tag.skip(5).take(32) =~= bits::input_bits(frame.body).take(32));
            assert(crate::stored_start_specs::outcome(after_tag, 5)
                == stored_start::StoredOutcome::Length(frame.payload.len() as usize));
            crate::bit_proofs::input_suffix(frame.body, 4);
            let payload = frame.payload.take(offered as int - 5);
            assert(after_tag.skip(37) =~= bits::input_bits(payload));
            stored_dispatch::control_stored_step(Mode::Stored, flush, frame.last, after_tag,
                length, capacity, stored_dispatch::StoredAction::Advance(Mode::CopyBlock),
                frame.payload.len(), bits::input_bits(payload));
        }
    }
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (stored-block headers and payloads).
// Internal capacity bound for copying after the five-byte aligned stored header.
spec fn frame_prefix_output(offered: nat, capacity: nat) -> nat {
    if offered < 5 { 0 } else { vstd::math::min(offered as int - 5, capacity as int) as nat }
}

fn supplied_frame_prefix_call<'a>(
    state: &mut State<'a>, ptr: *const u8, len: usize, start: Ghost<nat>,
    permission: Tracked<Option<&'a PointsToSlice<u8>>>, output: Writer<'a>,
    flush: crate::InflateFlush, mut total_in: core::ffi::c_ulong, frame: Ghost<StoredFrame>,
) -> (result: (crate::ReturnCode, Writer<'a>, core::ffi::c_ulong, core::ffi::c_ulong, usize, i32))
    requires
        matches!(old(state).mode, Mode::Type | Mode::TypeDo),
        old(state).wrap == 0, old(state).flags.0 & 1 == 0, old(state).writer.valid(),
        old(state).window.valid(), old(state).window.ring_valid(), old(state).window.storage_initialized(),
        old(state).window.size_spec() == 0,
        old(state).window.capacity_spec() == 0 || old(state).window.capacity_spec() >= 64,
        old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0,
        crate::stored_block_specs::body(frame@.body, frame@.payload),
        len <= frame_bytes(frame@).len(), len <= u32::MAX,
        crate::reader_input::readable(ptr, len, start@, permission@),
        crate::reader_input::bytes(len, start@, permission@) == frame_bytes(frame@).take(len as int),
        output.valid(), output.filled_spec() == 0, output.capacity_spec() <= u32::MAX,
        matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
    ensures
        result.1 == old(state).writer, result.1.valid(),
        final(state).writer.valid(),
        final(state).writer.filled_spec() == frame_prefix_output(len as nat, output.capacity_spec() as nat),
        final(state).writer.bytes() == frame@.payload.take(final(state).writer.filled_spec() as int),
        final(state).writer.pointer_spec() == output.pointer_spec(),
        final(state).writer.capacity_spec() == output.capacity_spec(),
        final(state).writer.released() == output.released(),
        final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
            == output.contents().skip(final(state).writer.filled_spec() as int),
        final(state).writer.filled_spec() == 0 ==> final(state).writer == output
            && final(state).window == old(state).window,
        final(state).window.valid(), final(state).window.ring_valid(), final(state).window.storage_initialized(),
        final(state).window.size_spec() == 0,
        final(state).window.capacity_spec() == old(state).window.capacity_spec(),
        final(state).window.pointer_spec() == old(state).window.pointer_spec(),
        final(state).window.released() == old(state).window.released(),
        final(state).window.owns_storage() == old(state).window.owns_storage(),
        final(state).checksum == old(state).checksum,
        final(state).total as nat == (old(state).total as nat + final(state).writer.filled_spec() as nat)
            % (usize::MAX as nat + 1),
        final(state).wrap == 0, final(state).flush == flush,
        final(state).error_message == old(state).error_message,
        final(state).flags.0 == if len > 0 && frame@.last { old(state).flags.0 | 1 } else { old(state).flags.0 },
        final(state).length == if len < 5 { old(state).length as int }
            else { frame@.payload.len() - final(state).writer.filled_spec() },
        final(state).mode == if len == 0 { Mode::TypeDo } else if len < 5 { Mode::Stored }
            else if final(state).length > 0 { Mode::CopyBlock }
            else if frame@.last { Mode::Done } else { Mode::TypeDo },
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.count() == if 0 < len < 5 { 8 * (len - 1) } else { 0 },
        0 < len < 5 ==> bits::buffered_bits(final(state).bit_reader.word(), final(state).bit_reader.count())
            == bits::input_bits(frame@.body.take(len as int - 1)),
        result.4 == if len < 5 { len as int } else { 5 + final(state).writer.filled_spec() },
        result.4 <= len, final(state).bit_reader.remaining() == len - result.4,
        final(state).bit_reader.source()
            == crate::reader_input::bytes(len, start@, permission@).skip(result.4 as int),
        result.2 as nat == (total_in as nat + result.4 as nat) % (core::ffi::c_ulong::MAX as nat + 1),
        result.3 as nat == final(state).total as nat % (core::ffi::c_ulong::MAX as nat + 1),
        result.0 == if len >= 5 && final(state).length == 0 && frame@.last { crate::ReturnCode::StreamEnd }
            else if len == 0 || flush == crate::InflateFlush::Finish { crate::ReturnCode::BufError }
            else { crate::ReturnCode::Ok },
        result.5 == (final(state).bit_reader.count() as i32
            | if len > 0 && frame@.last { 64i32 } else { 0i32 }
            | if final(state).mode == Mode::CopyBlock { 256i32 } else { 0i32 }),
{
    let ghost initial = *state;
    proof {
        output.storage_len();
        vstd::arithmetic::div_mod::lemma_small_mod(state.total as nat, usize::MAX as nat + 1);
    }
    let capacity = output.capacity();
    unsafe { state.prepare_call_input(ptr, len, flush, start, permission); }
    let previous = state.install_call_output(output, len, capacity);
    proof {
        state.bit_reader.input_frame();
        assert(stored_dispatch::control_input(state) =~= bits::input_bits(frame_bytes(frame@).take(len as int)));
        control_prefix_header(frame@, len as nat, state.length as nat, capacity as nat, flush);
        if len >= 5 {
            control_copy_call(frame@.payload.take(len as int - 5), frame@.payload.len(),
                capacity as nat, flush, frame@.last);
        }
    }
    let step = state.dispatch_stored_modes(Mode::TypeDo);
    proof {
        state.bit_reader.input_frame();
        state.writer.storage_len();
        let copied = frame_prefix_output(len as nat, capacity as nat);
        assert(state.writer.filled_spec() == copied);
        if len < 5 {
            assert(state.bit_reader.remaining() == 0);
            assert(state.bit_reader.count() == if len == 0 { 0 } else { 8 * (len - 1) });
            assert(bits::input_bits(state.writer.bytes()) =~= bits::input_bits(frame@.payload.take(0)));
        } else {
            let rest = frame@.payload.take(len as int - 5);
            assert(copied <= rest.len());
            assert(rest.take(copied as int) =~= frame@.payload.take(copied as int));
            assert(state.bit_reader.count() == 0);
            assert(stored_dispatch::control_input(state) == bits::input_bits(rest.skip(copied as int)));
            assert(rest.len() == len - 5);
            assert(state.bit_reader.source().len() == state.bit_reader.remaining());
            assert(stored_dispatch::control_input(state).len()
                == 8 * state.bit_reader.remaining());
            assert(bits::input_bits(rest.skip(copied as int)).len()
                == 8 * (len - 5 - copied));
            assert(state.bit_reader.remaining() == len - 5 - copied);
        }
        bits_injective(state.writer.bytes(), frame@.payload.take(copied as int));
        let flags = state.flags.0;
        let old_flags = initial.flags.0;
        let last = len > 0 && frame@.last;
        assert(flags == if last { old_flags | 1 } else { old_flags }) by (bit_vector)
            requires flags & !1u8 == old_flags & !1u8, old_flags & 1 == 0, (flags & 1 != 0) == last;
    }
    let code = match state.finish_stored_control(step) {
        type_dispatch::TypeStep::Return(code) => code,
        type_dispatch::TypeStep::Next(_) => { assert(false); crate::ReturnCode::Ok }
    };
    let mut next_in = ptr as *mut u8;
    let mut avail_in = len as u32;
    let mut next_out = core::ptr::null_mut();
    let mut avail_out = capacity as u32;
    let mut total_out = 0;
    let (consumed, written) = stream_accounting::settle(
        &state.bit_reader, &mut state.writer, state.out_available, &mut state.total,
        &mut next_in, &mut avail_in, &mut total_in, &mut next_out, &mut avail_out, &mut total_out);
    proof {
        state.writer.storage_len();
        assert(state.writer.bytes().take(written as int) =~= state.writer.bytes());
    }
    if stream_accounting::window_update_required(state.window.size(), state.mode, flush, written) {
        state.append_output_history(written);
    }
    let data_type = state.decoding_state();
    let code = stream_accounting::finish_code(code, flush, consumed, written);
    (code, previous, total_in, total_out, consumed, data_type)
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (stored-block headers and payloads).
// Internal count of aligned stored-header bytes not yet consumed.
spec fn frame_header_remaining(consumed: nat) -> nat {
    if consumed < 5 { (5 - consumed) as nat } else { 0 }
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (stored-block headers and payloads).
// Internal bound on bytes copied in a call after the remaining aligned stored header.
spec fn frame_call_output(consumed: nat, offered: nat, capacity: nat) -> nat {
    let header = frame_header_remaining(consumed);
    if offered < header { 0 } else { vstd::math::min(offered - header, capacity as int) as nat }
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (stored-block headers and payloads).
// Relates an aligned stored frame's consumed prefix to BFINAL, cached header bytes, remaining
// length, and parser mode.
spec fn frame_cursor(state: &State<'_>, frame: StoredFrame, consumed: nat) -> bool {
    &&& consumed <= frame_bytes(frame).len()
    &&& (state.flags.0 & 1 != 0) == (consumed > 0 && frame.last)
    &&& state.bit_reader.count() == if 0 < consumed < 5 { 8 * (consumed - 1) } else { 0 }
    &&& if consumed == 0 {
        matches!(state.mode, Mode::Type | Mode::TypeDo)
    } else if consumed < 5 {
        state.mode == Mode::Stored
            && bits::buffered_bits(state.bit_reader.word(), state.bit_reader.count())
                == bits::input_bits(frame.body.take(consumed as int - 1))
    } else {
        state.length == frame_bytes(frame).len() - consumed
            && state.mode == if consumed < frame_bytes(frame).len() { Mode::CopyBlock }
                else if frame.last { Mode::Done } else { Mode::TypeDo }
    }
}

#[verifier::spinoff_prover]
#[verifier::rlimit(40)]
fn supplied_frame_call<'a>(
    state: &mut State<'a>, ptr: *const u8, len: usize, start: Ghost<nat>,
    permission: Tracked<Option<&'a PointsToSlice<u8>>>, output: Writer<'a>,
    flush: crate::InflateFlush, total_in: core::ffi::c_ulong,
    frame: Ghost<StoredFrame>, consumed: Ghost<nat>,
) -> (result: (crate::ReturnCode, Writer<'a>, core::ffi::c_ulong, core::ffi::c_ulong, usize, i32))
    requires
        crate::stored_block_specs::body(frame@.body, frame@.payload),
        frame_cursor(old(state), frame@, consumed@), consumed@ < frame_bytes(frame@).len(),
        old(state).wrap == 0, old(state).writer.valid(),
        old(state).window.valid(), old(state).window.ring_valid(), old(state).window.storage_initialized(),
        old(state).window.size_spec() == 0,
        old(state).window.capacity_spec() == 0 || old(state).window.capacity_spec() >= 64,
        old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        len <= frame_bytes(frame@).len() - consumed@, len <= u32::MAX,
        crate::reader_input::readable(ptr, len, start@, permission@),
        crate::reader_input::bytes(len, start@, permission@)
            == frame_bytes(frame@).skip(consumed@ as int).take(len as int),
        output.valid(), output.filled_spec() == 0, output.capacity_spec() <= u32::MAX,
        matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
    ensures
        frame_cursor(final(state), frame@, (consumed@ + result.4) as nat),
        result.1 == old(state).writer, result.1.valid(),
        final(state).writer.valid(),
        final(state).writer.filled_spec() == frame_call_output(consumed@, len as nat, output.capacity_spec() as nat),
        final(state).writer.bytes() == frame@.payload
            .skip(if consumed@ < 5 { 0 } else { consumed@ as int - 5 })
            .take(final(state).writer.filled_spec() as int),
        final(state).writer.pointer_spec() == output.pointer_spec(),
        final(state).writer.capacity_spec() == output.capacity_spec(),
        final(state).writer.released() == output.released(),
        final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
            == output.contents().skip(final(state).writer.filled_spec() as int),
        final(state).writer.filled_spec() == 0 ==> final(state).window == old(state).window,
        final(state).window.valid(), final(state).window.ring_valid(), final(state).window.storage_initialized(),
        final(state).window.size_spec() == 0,
        final(state).window.capacity_spec() == old(state).window.capacity_spec(),
        final(state).window.pointer_spec() == old(state).window.pointer_spec(),
        final(state).window.released() == old(state).window.released(),
        final(state).window.owns_storage() == old(state).window.owns_storage(),
        final(state).checksum == old(state).checksum,
        final(state).total as nat == (old(state).total as nat + final(state).writer.filled_spec() as nat)
            % (usize::MAX as nat + 1),
        final(state).wrap == 0, final(state).flush == flush,
        final(state).error_message == old(state).error_message,
        final(state).flags.0 & !1u8 == old(state).flags.0 & !1u8,
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        result.4 == if len <= frame_header_remaining(consumed@) { len as int }
            else { frame_header_remaining(consumed@) + final(state).writer.filled_spec() },
        result.4 <= len, final(state).bit_reader.remaining() == len - result.4,
        final(state).bit_reader.source()
            == crate::reader_input::bytes(len, start@, permission@).skip(result.4 as int),
        result.2 as nat == (total_in as nat + result.4 as nat) % (core::ffi::c_ulong::MAX as nat + 1),
        result.3 as nat == final(state).total as nat % (core::ffi::c_ulong::MAX as nat + 1),
        result.0 == if consumed@ + result.4 == frame_bytes(frame@).len() && frame@.last { crate::ReturnCode::StreamEnd }
            else if result.4 == 0 || flush == crate::InflateFlush::Finish { crate::ReturnCode::BufError }
            else { crate::ReturnCode::Ok },
        result.5 == (final(state).bit_reader.count() as i32
            | if consumed@ + result.4 > 0 && frame@.last { 64i32 } else { 0i32 }
            | if final(state).mode == Mode::CopyBlock { 256i32 } else { 0i32 }),
{
    let ghost initial_flags = state.flags.0;
    let result = if matches!(state.mode, Mode::Type | Mode::TypeDo) {
        assert(consumed@ == 0);
        proof { assert(frame_bytes(frame@).skip(0) =~= frame_bytes(frame@)); }
        supplied_frame_prefix_call(state, ptr, len, start, permission, output, flush, total_in, frame)
    } else if matches!(state.mode, Mode::Stored) {
        assert(0 < consumed@ < 5);
        let ghost outcome = if consumed@ + len < 5 { stored_start::StoredOutcome::NeedInput }
            else { stored_start::StoredOutcome::Length(frame@.payload.len() as usize) };
        proof {
            let source = crate::reader_input::bytes(len, start@, permission@);
            let prefix = frame@.body.take(consumed@ as int - 1);
            assert(source =~= frame@.body.skip(consumed@ as int - 1).take(len as int));
            crate::encoder_symbol_proofs::input_bits_concat(prefix, source);
            assert(prefix + source =~= frame@.body.take(consumed@ as int + len - 1));
            let input = bits::buffered_bits(state.bit_reader.word(), state.bit_reader.count())
                + bits::input_bits(source);
            assert(input =~= bits::input_bits(frame@.body.take(consumed@ as int + len - 1)));
            assert(input.skip(0) =~= input);
            if consumed@ + len >= 5 {
                crate::stored_start_proofs::emitted_body(frame@.body, frame@.payload);
                assert(bits::input_bits(frame@.body).skip(0) =~= bits::input_bits(frame@.body));
                assert(input.take(32) =~= bits::input_bits(frame@.body).take(32));
            }
        }
        supplied_header_exit_call(state, ptr, len, start, permission, output, flush, total_in, Ghost(outcome))
    } else {
        assert(consumed@ >= 5 && state.mode == Mode::CopyBlock);
        supplied_copy_call(state, ptr, len, start, permission, output, flush, total_in)
    };
    proof {
        let flags = state.flags.0;
        if consumed@ == 0 {
            let last = len > 0 && frame@.last;
            assert((flags & 1 != 0) == last && flags & !1u8 == initial_flags & !1u8) by (bit_vector)
                requires initial_flags & 1 == 0, flags == if last { initial_flags | 1 } else { initial_flags };
        }
        if consumed@ + result.4 < 5 && consumed@ > 0 {
            assert(state.bit_reader.source() =~= Seq::<u8>::empty());
            assert(bits::buffered_bits(state.bit_reader.word(), state.bit_reader.count())
                =~= bits::input_bits(frame@.body.take(consumed@ as int + result.4 - 1)));
        }
        state.writer.storage_len();
        let copied = state.writer.filled_spec() as int;
        let previous = if consumed@ < 5 { 0 } else { consumed@ as int - 5 };
        let source = crate::reader_input::bytes(len, start@, permission@);
        assert(frame_bytes(frame@).skip(5) =~= frame@.payload);
        if 0 < consumed@ < 5 && consumed@ + len >= 5 {
            assert(source.skip(frame_header_remaining(consumed@) as int)
                =~= frame@.payload.take(len as int - frame_header_remaining(consumed@)));
        } else if consumed@ >= 5 {
            assert(source =~= frame@.payload.skip(previous).take(len as int));
        }
        assert(state.writer.bytes() =~= frame@.payload.skip(previous).take(copied));
        let count = state.bit_reader.count() as i32;
        let last = if consumed@ + result.4 > 0 && frame@.last { 64i32 } else { 0i32 };
        assert((count | last | 0i32) == (count | last)) by (bit_vector);
        assert((0i32 | last | 0i32) == last) by (bit_vector);
        assert((0i32 | last | 256i32) == if last == 64 { 320i32 } else { 256i32 })
            by (bit_vector) requires last == 0 || last == 64;
    }
    result
}

#[verifier::spinoff_prover]
proof fn control_frame_header(
    frame: StoredFrame, tail: Seq<u8>, length: nat, capacity: nat, flush: crate::InflateFlush,
)
    requires crate::stored_block_specs::body(frame.body, frame.payload),
        matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
    ensures stored_dispatch::control_run(Mode::TypeDo, flush, false,
        bits::input_bits(frame_bytes(frame) + tail), length, capacity)
        == stored_dispatch::control_run(Mode::CopyBlock, flush, frame.last,
            bits::input_bits(frame.payload + tail), frame.payload.len(), capacity),
{
    frame_encoding(frame);
    crate::encoder_symbol_proofs::input_bits_concat(frame_bytes(frame), tail);
    crate::encoder_symbol_proofs::input_bits_concat(frame.body, tail);
    crate::encoder_symbol_proofs::input_bits_concat(frame.payload, tail);
    let input = bits::input_bits(frame_bytes(frame) + tail);
    let header = crate::block_header_specs::bits(crate::block_header::BlockType::StoredBlock, frame.last);
    let after_tag = Seq::new(5, |_: int| false) + bits::input_bits(frame.body + tail);
    assert(input =~= header + after_tag);
    assert(input.skip(3) =~= after_tag);
    crate::block_start_proofs::emitted(crate::block_header::BlockType::StoredBlock, frame.last, after_tag);
    stored_dispatch::control_tag_step(flush, false, input, length, capacity,
        type_dispatch::TypeAction::Advance { next: Mode::Stored, last: frame.last }, frame.last, after_tag);
    crate::stored_start_proofs::emitted_body(frame.body, frame.payload);
    assert(bits::input_bits(frame.body).skip(0) =~= bits::input_bits(frame.body));
    assert(after_tag.len() % 8 == 5);
    assert(after_tag.skip(5) =~= bits::input_bits(frame.body + tail));
    assert(after_tag.skip(5).take(32) =~= bits::input_bits(frame.body).take(32));
    assert(crate::stored_start_specs::outcome(after_tag, 5)
        == stored_start::StoredOutcome::Length(frame.payload.len() as usize));
    crate::bit_proofs::input_suffix(frame.body, 4);
    let payload_input = bits::input_bits(frame.payload + tail);
    assert(after_tag.skip(37) =~= payload_input);
    stored_dispatch::control_stored_step(Mode::Stored, flush, frame.last, after_tag, length, capacity,
        stored_dispatch::StoredAction::Advance(Mode::CopyBlock), frame.payload.len(), payload_input);
    assert(after_tag.take(0) =~= Seq::<bool>::empty());
}

proof fn control_frame(
    frame: StoredFrame, tail: Seq<u8>, length: nat, capacity: nat, flush: crate::InflateFlush,
)
    requires crate::stored_block_specs::body(frame.body, frame.payload),
        frame.payload.len() <= capacity,
        matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
    ensures stored_dispatch::control_run(Mode::TypeDo, flush, false,
        bits::input_bits(frame_bytes(frame) + tail), length, capacity)
        == stored_dispatch::with_output(bits::input_bits(frame.payload),
            stored_dispatch::control_run(Mode::Type, flush, frame.last, bits::input_bits(tail),
                0, (capacity - frame.payload.len()) as nat)),
{
    control_frame_header(frame, tail, length, capacity, flush);
    crate::encoder_symbol_proofs::input_bits_concat(frame.payload, tail);
    let payload_input = bits::input_bits(frame.payload + tail);
    assert(payload_input.take(8 * frame.payload.len() as int) =~= bits::input_bits(frame.payload));
    assert(payload_input.skip(8 * frame.payload.len() as int) =~= bits::input_bits(tail));
    stored_dispatch::control_stored_step(Mode::CopyBlock, flush, frame.last, payload_input,
        frame.payload.len(), capacity, stored_dispatch::StoredAction::Advance(Mode::Type), 0, bits::input_bits(tail));
}

proof fn control_stored_alignment(
    input: Seq<bool>, last: bool, length: nat, capacity: nat, flush: crate::InflateFlush,
)
    requires input.len() % 8 == 0,
    ensures stored_dispatch::control_run(Mode::Stored, flush, last,
        Seq::new(5, |_: int| false) + input, length, capacity)
        == stored_dispatch::control_run(Mode::Stored, flush, last, input, length, capacity),
{
    let padded = Seq::new(5, |_: int| false) + input;
    assert(padded.len() % 8 == 5);
    assert(padded.skip(5) =~= input);
    assert(input.skip(0) =~= input);
    if input.len() >= 32 {
        assert(padded.skip(37) =~= input.skip(32));
    }
    assert(crate::stored_start_specs::outcome(padded, 5) == crate::stored_start_specs::outcome(input, 0));
    reveal(stored_dispatch::control_run);
}

proof fn control_tagged_body(
    source: Seq<u8>, last: bool, length: nat, capacity: nat, flush: crate::InflateFlush,
)
    ensures stored_dispatch::control_run(Mode::TypeDo, flush, false,
        bits::octet_padded(crate::block_header_specs::bits(crate::block_header::BlockType::StoredBlock, last))
            + bits::input_bits(source), length, capacity)
        == stored_dispatch::control_run(Mode::Stored, flush, last, bits::input_bits(source), length, capacity),
{
    let tag = crate::block_header_specs::bits(crate::block_header::BlockType::StoredBlock, last);
    let rest = Seq::new(5, |_: int| false) + bits::input_bits(source);
    let input = bits::octet_padded(tag) + bits::input_bits(source);
    assert(input =~= tag + rest);
    assert(input.skip(3) =~= rest);
    crate::block_start_proofs::emitted(crate::block_header::BlockType::StoredBlock, last, rest);
    stored_dispatch::control_tag_step(flush, false, input, length, capacity,
        type_dispatch::TypeAction::Advance { next: Mode::Stored, last }, last, rest);
    control_stored_alignment(bits::input_bits(source), last, length, capacity, flush);
}

proof fn control_copy_prefix(
    prefix: Seq<u8>, source: Seq<u8>, last: bool, length: nat, capacity: nat, flush: crate::InflateFlush,
)
    requires length > 0,
    ensures stored_dispatch::control_run(Mode::CopyBlock, flush, last, bits::input_bits(prefix + source),
        prefix.len() + length, prefix.len() + capacity)
        == stored_dispatch::with_output(bits::input_bits(prefix),
            stored_dispatch::control_run(Mode::CopyBlock, flush, last, bits::input_bits(source), length, capacity)),
{
    crate::encoder_symbol_proofs::input_bits_concat(prefix, source);
    let copied = vstd::math::min(length as int, vstd::math::min(source.len() as int, capacity as int)) as nat;
    let whole = bits::input_bits(prefix + source);
    let input = bits::input_bits(source);
    assert(whole.take(8 * (prefix.len() + copied) as int)
        =~= bits::input_bits(prefix) + input.take(8 * copied as int));
    assert(whole.skip(8 * (prefix.len() + copied) as int) =~= input.skip(8 * copied as int));
    reveal(stored_dispatch::control_run);
    let next = if copied == length {
        stored_dispatch::control_run(Mode::Type, flush, last, input.skip(8 * copied as int),
            0, (capacity - copied) as nat)
    } else {
        stored_dispatch::control_exit(type_dispatch::TypeStep::Return(crate::ReturnCode::Ok),
            Mode::CopyBlock, last, (length - copied) as nat, input.skip(8 * copied as int))
    };
    vstd::seq_lib::lemma_concat_associative(bits::input_bits(prefix), input.take(8 * copied as int), next.output);
}

struct HistoryCursor {
    frame: nat,
    local: nat,
    read: nat,
    written: nat,
}

#[verifier::opaque]
// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (stored-block headers and payloads).
// Internal bounded-input/output cursor over an aligned sequence of stored frames.
spec fn history_prefix_cursor(frames: Seq<StoredFrame>, offered: nat, capacity: nat) -> HistoryCursor
    decreases frames.len(),
{
    if frames.len() == 0 {
        HistoryCursor { frame: 0, local: 0, read: 0, written: 0 }
    } else if offered < 5 {
        HistoryCursor { frame: 0, local: offered, read: offered, written: 0 }
    } else {
        let copied = vstd::math::min(frames[0].payload.len() as int,
            vstd::math::min(offered as int - 5, capacity as int)) as nat;
        if copied < frames[0].payload.len() {
            HistoryCursor { frame: 0, local: 5 + copied, read: 5 + copied, written: copied }
        } else {
            let next = history_prefix_cursor(frames.skip(1),
                (offered - frame_bytes(frames[0]).len()) as nat, (capacity - copied) as nat);
            HistoryCursor { frame: 1 + next.frame, local: next.local,
                read: frame_bytes(frames[0]).len() + next.read, written: copied + next.written }
        }
    }
}

proof fn history_cursor_step(frames: Seq<StoredFrame>, offered: nat, capacity: nat)
    ensures history_prefix_cursor(frames, offered, capacity) == if frames.len() == 0 {
        HistoryCursor { frame: 0, local: 0, read: 0, written: 0 }
    } else if offered < 5 {
        HistoryCursor { frame: 0, local: offered, read: offered, written: 0 }
    } else {
        let copied = vstd::math::min(frames[0].payload.len() as int,
            vstd::math::min(offered as int - 5, capacity as int)) as nat;
        if copied < frames[0].payload.len() {
            HistoryCursor { frame: 0, local: 5 + copied, read: 5 + copied, written: copied }
        } else {
            let next = history_prefix_cursor(frames.skip(1),
                (offered - frame_bytes(frames[0]).len()) as nat, (capacity - copied) as nat);
            HistoryCursor { frame: 1 + next.frame, local: next.local,
                read: frame_bytes(frames[0]).len() + next.read, written: copied + next.written }
        }
    },
{
    reveal(history_prefix_cursor);
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (stored-block headers and payloads).
// Maps a stored-frame cursor to abstract control state, remaining input, output, and final-block
// status.
spec fn cursor_control(frames: Seq<StoredFrame>, offered: nat, length: nat, cursor: HistoryCursor)
    -> stored_dispatch::ControlResult
{
    let done = cursor.frame == frames.len();
    let partial_header = !done && 0 < cursor.local < 5;
    stored_dispatch::ControlResult {
        step: if done { type_dispatch::TypeStep::Next(Mode::Check) }
            else { type_dispatch::TypeStep::Return(crate::ReturnCode::Ok) },
        published: if done || cursor.local == 0 { Mode::TypeDo }
            else if partial_header { Mode::Stored } else { Mode::CopyBlock },
        last: done || cursor.local > 0 && frames[cursor.frame as int].last,
        length: if done { 0 } else if cursor.local < 5 {
            if cursor.frame == 0 { length } else { 0 }
        } else { (frames[cursor.frame as int].payload.len() + 5 - cursor.local) as nat },
        input: if partial_header { bits::input_bits(frames[cursor.frame as int].body.take(cursor.local as int - 1)) }
            else { bits::input_bits(wire_bytes(frames).take(offered as int).skip(cursor.read as int)) },
        output: bits::input_bits(history::payloads(frames).take(cursor.written as int)),
        error: None,
    }
}

#[verifier::spinoff_prover]
#[verifier::rlimit(40)]
proof fn control_history_cursor(
    frames: Seq<StoredFrame>, offered: nat, length: nat, capacity: nat, flush: crate::InflateFlush,
)
    requires history::frames_valid(frames), history::finished(frames),
        offered <= wire_bytes(frames).len(),
        matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
    ensures {
        let cursor = history_prefix_cursor(frames, offered, capacity);
        &&& cursor.frame <= frames.len()
        &&& cursor.read <= offered && cursor.written <= capacity
        &&& cursor.written <= history::payloads(frames).len()
        &&& cursor.frame < frames.len() ==> cursor.local < frame_bytes(frames[cursor.frame as int]).len()
        &&& cursor.frame == frames.len() ==> cursor.local == 0 && cursor.read == offered
        &&& stored_dispatch::control_run(Mode::TypeDo, flush, false,
            bits::input_bits(wire_bytes(frames).take(offered as int)), length, capacity)
            == cursor_control(frames, offered, length, cursor)
    },
    decreases frames.len(),
{
    history_cursor_step(frames, offered, capacity);
    split_first(frames);
    let first = frames[0];
    let rest = frames.skip(1);
    let input = wire_bytes(frames).take(offered as int);
    let cursor = history_prefix_cursor(frames, offered, capacity);
    if offered < 5 {
        assert(input =~= frame_bytes(first).take(offered as int));
        control_prefix_header(first, offered, length, capacity, flush);
        assert(input.skip(offered as int) =~= Seq::<u8>::empty());
        assert(history::payloads(frames).take(0) =~= Seq::<u8>::empty());
        assert(bits::input_bits(input.skip(offered as int)) =~= Seq::<bool>::empty());
        assert(bits::input_bits(history::payloads(frames).take(0)) =~= Seq::<bool>::empty());
    } else {
        let copied = vstd::math::min(first.payload.len() as int,
            vstd::math::min(offered as int - 5, capacity as int)) as nat;
        if copied < first.payload.len() {
            let source = input.skip(5);
            if offered <= frame_bytes(first).len() {
                assert(input =~= frame_bytes(first).take(offered as int));
                control_prefix_header(first, offered, length, capacity, flush);
                assert(source =~= first.payload.take(offered as int - 5));
            } else {
                let tail = wire_bytes(rest).take(offered as int - frame_bytes(first).len());
                assert(input =~= frame_bytes(first) + tail);
                control_frame_header(first, tail, length, capacity, flush);
                assert(source =~= first.payload + tail);
            }
            control_copy_call(source, first.payload.len(), capacity, flush, first.last);
            assert(source.take(copied as int) =~= history::payloads(frames).take(copied as int));
            assert(source.skip(copied as int) =~= input.skip(5 + copied as int));
        } else {
            let tail = wire_bytes(rest).take(offered as int - frame_bytes(first).len());
            assert(input =~= frame_bytes(first) + tail);
            control_frame(first, tail, length, capacity, flush);
            stored_dispatch::control_type_step(flush, first.last, bits::input_bits(tail),
                0, (capacity - copied) as nat);
            if rest.len() == 0 {
                history_cursor_step(rest, (offered - frame_bytes(first).len()) as nat,
                    (capacity - copied) as nat);
                assert(first == frames.last());
                assert(tail =~= Seq::<u8>::empty());
                assert(history::payloads(frames) =~= first.payload);
                assert(history::payloads(frames).take(copied as int) =~= first.payload);
                assert(input.skip(cursor.read as int) =~= Seq::<u8>::empty());
                let empty = bits::input_bits(tail);
                assert(empty.skip(0) =~= empty);
                stored_dispatch::control_tag_step(flush, true, empty, 0, (capacity - copied) as nat,
                    type_dispatch::TypeAction::Advance { next: Mode::Check, last: true }, true, empty);
            } else {
                assert(!first.last);
                assert(rest.last() == frames.last());
                assert(history::frames_valid(rest)) by {
                    assert forall|i: int| 0 <= i < rest.len() implies
                        crate::stored_block_specs::body((#[trigger] rest[i]).body, rest[i].payload)
                            && (i + 1 < rest.len() ==> !rest[i].last) by {
                        assert(rest[i] == frames[i + 1]);
                    }
                }
                control_history_cursor(rest, (offered - frame_bytes(first).len()) as nat,
                    0, (capacity - copied) as nat, flush);
                let next = history_prefix_cursor(rest, (offered - frame_bytes(first).len()) as nat,
                    (capacity - copied) as nat);
                if next.frame < rest.len() {
                    assert(rest[next.frame as int] == frames[cursor.frame as int]);
                }
                assert(input.skip(cursor.read as int) =~= tail.skip(next.read as int));
                let suffix = history::payloads(rest).take(next.written as int);
                assert(first.payload + suffix =~= history::payloads(frames).take(cursor.written as int));
                crate::encoder_symbol_proofs::input_bits_concat(first.payload, suffix);
            }
        }
    }
    assert(cursor.frame <= frames.len());
    assert(cursor.read <= offered && cursor.written <= capacity);
    assert(cursor.written <= history::payloads(frames).len());
    assert(cursor.frame < frames.len() ==> cursor.local < frame_bytes(frames[cursor.frame as int]).len());
    assert(cursor.frame == frames.len() ==> cursor.local == 0 && cursor.read == offered);
    assert(stored_dispatch::control_run(Mode::TypeDo, flush, false, bits::input_bits(input), length, capacity)
        == cursor_control(frames, offered, length, cursor));
}

#[verifier::spinoff_prover]
proof fn history_cursor_progress(frames: Seq<StoredFrame>, offered: nat, capacity: nat)
    requires history::frames_valid(frames), history::finished(frames),
        offered <= wire_bytes(frames).len(),
    ensures {
        let cursor = history_prefix_cursor(frames, offered, capacity);
        &&& cursor.frame <= frames.len()
        &&& cursor.read <= offered && cursor.written <= capacity
        &&& cursor.read == offered || cursor.written == capacity
        &&& cursor.read >= cursor.written + vstd::math::min(offered as int, 5)
        &&& cursor.frame < frames.len() && cursor.local < 5 ==> cursor.read == offered
        &&& cursor.frame == frames.len() ==> cursor.local == 0 && cursor.read == offered
            && cursor.read == wire_bytes(frames).len() && cursor.written == history::payloads(frames).len()
    },
    decreases frames.len(),
{
    history_cursor_step(frames, offered, capacity);
    split_first(frames);
    let first = frames[0];
    let rest = frames.skip(1);
    if offered >= 5 {
        let copied = vstd::math::min(first.payload.len() as int,
            vstd::math::min(offered as int - 5, capacity as int)) as nat;
        if copied == first.payload.len() {
            if rest.len() == 0 {
                history_cursor_step(rest, (offered - frame_bytes(first).len()) as nat,
                    (capacity - copied) as nat);
                assert(wire_bytes(rest) =~= Seq::<u8>::empty());
                assert(history::payloads(rest) =~= Seq::<u8>::empty());
            } else {
                assert(rest.last() == frames.last());
                assert(history::frames_valid(rest)) by {
                    assert forall|i: int| 0 <= i < rest.len() implies
                        crate::stored_block_specs::body((#[trigger] rest[i]).body, rest[i].payload)
                            && (i + 1 < rest.len() ==> !rest[i].last) by {
                        assert(rest[i] == frames[i + 1]);
                    }
                }
                history_cursor_progress(rest, (offered - frame_bytes(first).len()) as nat,
                    (capacity - copied) as nat);
            }
        }
    }
}

#[verifier::spinoff_prover]
proof fn history_cursor_suffix(frames: Seq<StoredFrame>, offered: nat, capacity: nat)
    requires history::frames_valid(frames), history::finished(frames),
        offered <= wire_bytes(frames).len(),
    ensures {
        let cursor = history_prefix_cursor(frames, offered, capacity);
        let rest = frames.skip(cursor.frame as int);
        &&& cursor.frame <= frames.len() && cursor.read <= offered
        &&& cursor.written <= history::payloads(frames).len()
        &&& history::frames_valid(rest)
        &&& rest.len() > 0 ==> history::finished(rest)
        &&& cursor.local <= wire_bytes(rest).len()
        &&& wire_bytes(frames).skip(cursor.read as int) == wire_bytes(rest).skip(cursor.local as int)
        &&& history::payloads(frames).skip(cursor.written as int)
            == history::payloads(rest).skip(if cursor.local < 5 { 0 } else { cursor.local as int - 5 })
    },
    decreases frames.len(),
{
    history_cursor_step(frames, offered, capacity);
    split_first(frames);
    let first = frames[0];
    let rest = frames.skip(1);
    let cursor = history_prefix_cursor(frames, offered, capacity);
    if offered < 5 {
        assert(frames.skip(0) =~= frames);
        assert(history::payloads(frames).skip(0) =~= history::payloads(frames));
    } else {
        let copied = vstd::math::min(first.payload.len() as int,
            vstd::math::min(offered as int - 5, capacity as int)) as nat;
        if copied < first.payload.len() {
            assert(frames.skip(0) =~= frames);
        } else if rest.len() == 0 {
            history_cursor_step(rest, (offered - frame_bytes(first).len()) as nat,
                (capacity - copied) as nat);
            assert(rest =~= Seq::<StoredFrame>::empty());
            assert(frames.skip(cursor.frame as int) =~= rest);
            assert(wire_bytes(frames).skip(cursor.read as int) =~= Seq::<u8>::empty());
            assert(history::payloads(frames).skip(cursor.written as int) =~= Seq::<u8>::empty());
            assert(wire_bytes(rest).skip(0) =~= Seq::<u8>::empty());
            assert(history::payloads(rest).skip(0) =~= Seq::<u8>::empty());
        } else {
            assert(rest.last() == frames.last());
            assert(history::frames_valid(rest)) by {
                assert forall|i: int| 0 <= i < rest.len() implies
                    crate::stored_block_specs::body((#[trigger] rest[i]).body, rest[i].payload)
                        && (i + 1 < rest.len() ==> !rest[i].last) by {
                    assert(rest[i] == frames[i + 1]);
                }
            }
            history_cursor_suffix(rest, (offered - frame_bytes(first).len()) as nat,
                (capacity - copied) as nat);
            let next = history_prefix_cursor(rest, (offered - frame_bytes(first).len()) as nat,
                (capacity - copied) as nat);
            assert(rest.skip(next.frame as int) =~= frames.skip(cursor.frame as int));
            assert(wire_bytes(frames).skip(cursor.read as int) =~= wire_bytes(rest).skip(next.read as int));
            assert(history::payloads(frames).skip(cursor.written as int)
                =~= history::payloads(rest).skip(next.written as int));
        }
    }
}

#[verifier::rlimit(40)]
proof fn control_history_prefix(
    frames: Seq<StoredFrame>, offered: nat, length: nat, capacity: nat, flush: crate::InflateFlush,
)
    requires history::frames_valid(frames), history::finished(frames),
        offered <= wire_bytes(frames).len(),
        matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
    ensures {
        let result = stored_dispatch::control_run(Mode::TypeDo, flush, false,
            bits::input_bits(wire_bytes(frames).take(offered as int)), length, capacity);
        &&& result.error == None
        &&& result.output.len() % 8 == 0
        &&& result.output.len() / 8 <= capacity
        &&& result.output.len() / 8 <= history::payloads(frames).len()
        &&& result.input.len() + result.output.len() <= 8 * offered
        &&& result.output == bits::input_bits(history::payloads(frames).take((result.output.len() / 8) as int))
        &&& matches!(result.published, Mode::TypeDo | Mode::Stored | Mode::CopyBlock)
        &&& result.step == type_dispatch::TypeStep::Next(Mode::Check) ==> result.last
            && result.input.len() == 0 && result.output.len() == 8 * history::payloads(frames).len()
        &&& result.step == if offered == wire_bytes(frames).len() && capacity >= history::payloads(frames).len() {
            type_dispatch::TypeStep::Next(Mode::Check)
        } else { type_dispatch::TypeStep::Return(crate::ReturnCode::Ok) }
    },
    decreases frames.len(),
{
    split_first(frames);
    let first = frames[0];
    let rest = frames.skip(1);
    let input = wire_bytes(frames).take(offered as int);
    if offered <= frame_bytes(first).len() {
        assert(input =~= frame_bytes(first).take(offered as int));
        control_prefix_header(first, offered, length, capacity, flush);
        if offered >= 5 {
            let payload = first.payload.take(offered as int - 5);
            control_copy_call(payload, first.payload.len(), capacity, flush, first.last);
            let copied = vstd::math::min(payload.len() as int, capacity as int) as nat;
            assert(payload.take(copied as int) =~= history::payloads(frames).take(copied as int));
        } else {
            assert(bits::input_bits(history::payloads(frames).take(0)) =~= Seq::<bool>::empty());
        }
        if first.last {
            assert(frames.len() == 1);
            assert(rest =~= Seq::<StoredFrame>::empty());
            assert(wire_bytes(frames) =~= frame_bytes(first));
            assert(history::payloads(frames) =~= first.payload);
        } else {
            assert(rest.len() > 0);
            split_first(rest);
            assert(wire_bytes(rest).len() >= 5);
        }
    } else {
        assert(rest.len() > 0 && !first.last);
        let tail = wire_bytes(rest).take(offered as int - frame_bytes(first).len());
        assert(input =~= frame_bytes(first) + tail);
        if capacity < first.payload.len() {
            control_frame_header(first, tail, length, capacity, flush);
            control_copy_call(first.payload + tail, first.payload.len(), capacity, flush, false);
            assert((first.payload + tail).take(capacity as int) =~= history::payloads(frames).take(capacity as int));
        } else {
            assert(rest.last() == frames.last());
            assert(history::frames_valid(rest)) by {
                assert forall|i: int| 0 <= i < rest.len() implies
                    crate::stored_block_specs::body((#[trigger] rest[i]).body, rest[i].payload)
                        && (i + 1 < rest.len() ==> !rest[i].last) by {
                    assert(rest[i] == frames[i + 1]);
                }
            }
            control_frame(first, tail, length, capacity, flush);
            control_history_prefix(rest, (offered - frame_bytes(first).len()) as nat, 0,
                (capacity - first.payload.len()) as nat, flush);
            stored_dispatch::control_type_step(flush, false, bits::input_bits(tail), 0,
                (capacity - first.payload.len()) as nat);
            let next = stored_dispatch::control_run(Mode::TypeDo, flush, false, bits::input_bits(tail),
                0, (capacity - first.payload.len()) as nat);
            let prefix = history::payloads(rest).take((next.output.len() / 8) as int);
            crate::encoder_symbol_proofs::input_bits_concat(first.payload, prefix);
            assert(first.payload + prefix =~= history::payloads(frames)
                .take(first.payload.len() as int + next.output.len() as int / 8));
        }
    }
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (stored-block headers and payloads).
// Relates the implementation parser state to a cursor within a stored-frame sequence.
spec fn cursor_state(state: &State<'_>, frames: Seq<StoredFrame>, cursor: HistoryCursor) -> bool {
    &&& cursor.frame <= frames.len()
    &&& if cursor.frame == frames.len() {
        state.mode == Mode::Done && state.length == 0 && state.flags.0 & 1 != 0
            && state.bit_reader.count() == 0
    } else {
        cursor.local < frame_bytes(frames[cursor.frame as int]).len()
            && frame_cursor(state, frames[cursor.frame as int], cursor.local)
    }
}

#[verifier::spinoff_prover]
proof fn control_resume_model(state: &State<'_>, frames: Seq<StoredFrame>, consumed: nat, len: nat)
    requires history::frames_valid(frames), history::finished(frames),
        consumed < frame_bytes(frames[0]).len(), consumed + len <= wire_bytes(frames).len(),
        frame_cursor(state, frames[0], consumed), state.mode != Mode::Type,
        state.writer.valid(), state.writer.filled_spec() == 0,
        state.bit_reader.source() == wire_bytes(frames).skip(consumed as int).take(len as int),
        matches!(state.flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
    ensures {
        let prior = if consumed < 5 { 0nat } else { (consumed - 5) as nat };
        let cursor = history_prefix_cursor(frames, consumed + len, prior + state.writer.capacity_spec() as nat);
        &&& cursor.written <= history::payloads(frames).len()
        &&& cursor.frame < frames.len() ==> cursor.local < frame_bytes(frames[cursor.frame as int]).len()
        &&& cursor_control(frames, consumed + len, state.length as nat, cursor)
            == stored_dispatch::with_output(bits::input_bits(frames[0].payload.take(prior as int)),
                stored_dispatch::control_state(state, state.mode))
    },
{
    let prior = if consumed < 5 { 0nat } else { (consumed - 5) as nat };
    let first = frames[0];
    let prefix = first.payload.take(prior as int);
    let offered = consumed + len;
    let capacity = state.writer.capacity_spec() as nat;
    let budget = prior + capacity;
    let virtual_input = wire_bytes(frames).take(offered as int);
    let source = state.bit_reader.source();
    let flush = state.flush;
    split_first(frames);
    control_history_cursor(frames, offered, state.length as nat, budget, flush);
    if consumed == 0 {
        assert(source =~= virtual_input);
        assert(prefix =~= Seq::<u8>::empty());
        assert(bits::input_bits(prefix) =~= Seq::<bool>::empty());
        assert(stored_dispatch::control_input(state) =~= bits::input_bits(virtual_input));
    } else if consumed < 5 {
        let body = first.body.take(consumed as int - 1);
        frame_encoding(first);
        crate::encoder_symbol_proofs::input_bits_concat(frame_bytes(first), wire_bytes(frames.skip(1)));
        crate::encoder_symbol_proofs::input_bits_concat(body, source);
        let tag = bits::octet_padded(crate::block_header_specs::bits(
            crate::block_header::BlockType::StoredBlock, first.last));
        let bytes = wire_bytes(frames).take(consumed as int);
        assert(bytes =~= frame_bytes(first).take(consumed as int));
        assert(virtual_input =~= bytes + source);
        crate::encoder_symbol_proofs::input_bits_concat(bytes, source);
        assert(bits::input_bits(bytes) =~= bits::input_bits(frame_bytes(first)).take(8 * consumed as int));
        assert(bits::input_bits(bytes) =~= tag + bits::input_bits(body));
        assert(bits::input_bits(virtual_input) =~= tag + bits::input_bits(body + source));
        assert(stored_dispatch::control_input(state) =~= bits::input_bits(body + source));
        control_tagged_body(body + source, first.last, state.length as nat, budget, flush);
        assert(prefix =~= Seq::<u8>::empty());
        assert(bits::input_bits(prefix) =~= Seq::<bool>::empty());
    } else {
        if offered <= frame_bytes(first).len() {
            assert(virtual_input =~= frame_bytes(first).take(offered as int));
            control_prefix_header(first, offered, state.length as nat, budget, flush);
            assert(first.payload.take(offered as int - 5) =~= prefix + source);
        } else {
            let tail = wire_bytes(frames.skip(1)).take(offered as int - frame_bytes(first).len());
            assert(virtual_input =~= frame_bytes(first) + tail);
            control_frame_header(first, tail, state.length as nat, budget, flush);
            assert(first.payload + tail =~= prefix + source);
        }
        assert(stored_dispatch::control_input(state) =~= bits::input_bits(source));
        control_copy_prefix(prefix, source, first.last, state.length as nat, capacity, flush);
    }
    let actual = stored_dispatch::control_state(state, state.mode);
    assert(bits::input_bits(prefix) + actual.output =~= if prior == 0 { actual.output }
        else { bits::input_bits(prefix) + actual.output });
}

#[verifier::spinoff_prover]
fn supplied_history_resume_call<'a>(
    state: &mut State<'a>, ptr: *const u8, len: usize, start: Ghost<nat>,
    permission: Tracked<Option<&'a PointsToSlice<u8>>>, output: Writer<'a>,
    flush: crate::InflateFlush, mut total_in: core::ffi::c_ulong,
    frames: Ghost<Seq<StoredFrame>>, consumed: Ghost<nat>,
) -> (result: (crate::ReturnCode, Writer<'a>, core::ffi::c_ulong, core::ffi::c_ulong, usize, Ghost<HistoryCursor>))
    requires
        history::frames_valid(frames@), history::finished(frames@),
        consumed@ < frame_bytes(frames@[0]).len(),
        frame_cursor(old(state), frames@[0], consumed@),
        old(state).wrap == 0,
        old(state).window.valid(), old(state).window.ring_valid(), old(state).window.storage_initialized(),
        old(state).window.capacity_spec() == 0 || old(state).window.capacity_spec() >= 64,
        old(state).bit_reader.cache_valid() || old(state).bit_reader.count() <= 64,
        old(state).bit_reader.clean_cache(),
        consumed@ + len <= wire_bytes(frames@).len(), len <= u32::MAX,
        crate::reader_input::readable(ptr, len, start@, permission@),
        crate::reader_input::bytes(len, start@, permission@)
            == wire_bytes(frames@).skip(consumed@ as int).take(len as int),
        output.valid(), output.filled_spec() == 0, output.capacity_spec() <= u32::MAX,
        matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
    ensures
        result.5@ == history_prefix_cursor(frames@, (consumed@ + len) as nat,
            (if consumed@ < 5 { 0 } else { consumed@ - 5 }) as nat + output.capacity_spec() as nat),
        final(state).head == old(state).head,
        final(state).allocation_start == old(state).allocation_start,
        final(state).total_allocation_size == old(state).total_allocation_size,
        cursor_state(final(state), frames@, result.5@),
        result.1 == old(state).writer, final(state).writer.valid(),
        final(state).writer.bytes() == history::payloads(frames@)
            .skip(if consumed@ < 5 { 0 } else { consumed@ as int - 5 })
            .take(final(state).writer.filled_spec() as int),
        final(state).writer.filled_spec() as nat + (if consumed@ < 5 { 0 } else { consumed@ - 5 }) as nat
            == result.5@.written,
        result.4 + consumed@ == result.5@.read,
        final(state).bit_reader.consumed() == result.4,
        final(state).writer.filled_spec() <= result.4 <= len,
        result.4 == len || final(state).writer.filled_spec() == output.capacity_spec(),
        final(state).writer.pointer_spec() == output.pointer_spec(),
        final(state).writer.capacity_spec() == output.capacity_spec(),
        final(state).writer.released() == output.released(),
        final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
            == output.contents().skip(final(state).writer.filled_spec() as int),
        final(state).writer.filled_spec() == 0 ==> final(state).writer == output,
        old(state).window.size_spec() == 0 && final(state).writer.filled_spec() == 0
            ==> final(state).window == old(state).window,
        final(state).window.valid(), final(state).window.ring_valid(), final(state).window.storage_initialized(),
        final(state).window.size_spec() == old(state).window.size_spec(),
        final(state).window.pointer_spec() == old(state).window.pointer_spec(),
        final(state).window.capacity_spec() == old(state).window.capacity_spec(),
        final(state).window.released() == old(state).window.released(),
        final(state).window.owns_storage() == old(state).window.owns_storage(),
        final(state).window.have_spec() == if final(state).writer.filled_spec()
                >= old(state).window.size_spec() - old(state).window.have_spec() {
            old(state).window.size_spec()
        } else { (old(state).window.have_spec() + final(state).writer.filled_spec()) as usize },
        final(state).window.history() == (old(state).window.history() + final(state).writer.bytes())
            .skip(old(state).window.have_spec() as int + final(state).writer.filled_spec() as int
                - final(state).window.have_spec() as int),
        final(state).window.contents().skip(final(state).window.size_spec() as int)
            == old(state).window.contents().skip(old(state).window.size_spec() as int),
        final(state).checksum == old(state).checksum, final(state).error_message == old(state).error_message,
        final(state).wrap == 0, final(state).flush == flush,
        final(state).flags.0 & !1u8 == old(state).flags.0 & !1u8,
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.remaining() == len - result.4,
        final(state).bit_reader.source() == crate::reader_input::bytes(len, start@, permission@).skip(result.4 as int),
        result.2 as nat == (total_in as nat + result.4 as nat) % (core::ffi::c_ulong::MAX as nat + 1),
        final(state).total as nat == (old(state).total as nat + final(state).writer.filled_spec() as nat)
            % (usize::MAX as nat + 1),
        result.3 as nat == final(state).total as nat % (core::ffi::c_ulong::MAX as nat + 1),
        result.0 == if result.5@.frame == frames@.len() { crate::ReturnCode::StreamEnd }
            else if result.4 == 0 || flush == crate::InflateFlush::Finish { crate::ReturnCode::BufError }
            else { crate::ReturnCode::Ok },
{
    let ghost prior = if consumed@ < 5 { 0nat } else { (consumed@ - 5) as nat };
    let ghost first = frames@[0];
    let ghost prefix = first.payload.take(prior as int);
    proof {
        if state.bit_reader.cache_valid() { state.bit_reader.input_frame(); }
        output.storage_len();
        split_first(frames@);
        vstd::arithmetic::div_mod::lemma_small_mod(state.total as nat, usize::MAX as nat + 1);
    }
    let capacity = output.capacity();
    unsafe { state.prepare_call_input(ptr, len, flush, start, permission); }
    let previous = state.install_call_output(output, len, capacity);
    let mode = state.mode;
    let ghost offered = (consumed@ + len) as nat;
    let ghost budget = prior + capacity as nat;
    let ghost cursor = history_prefix_cursor(frames@, offered, budget);
    proof {
        state.bit_reader.input_frame();
        control_resume_model(state, frames@, consumed@, len as nat);
        history_cursor_progress(frames@, offered, budget);
    }
    let step = state.dispatch_stored_modes(mode);
    proof {
        state.bit_reader.input_frame();
        state.writer.storage_len();
        crate::encoder_symbol_proofs::input_bits_concat(prefix, state.writer.bytes());
        bits_injective(prefix + state.writer.bytes(), history::payloads(frames@).take(cursor.written as int));
        assert(cursor.written == prior + state.writer.filled_spec());
        assert((prefix + state.writer.bytes()).skip(prior as int) =~= state.writer.bytes());
        assert(state.writer.bytes() =~= history::payloads(frames@).skip(prior as int)
            .take(state.writer.filled_spec() as int));
        if cursor.frame < frames@.len() && cursor.local < 5 {
            assert(state.bit_reader.remaining() == 0);
            assert(state.bit_reader.source() =~= Seq::<u8>::empty());
            assert(bits::input_bits(state.bit_reader.source()) =~= Seq::<bool>::empty());
        } else {
            assert(state.bit_reader.count() == 0);
        }
        assert(state.bit_reader.remaining() == offered - cursor.read);
        assert(len - state.bit_reader.remaining() >= state.writer.filled_spec());
    }
    let code = match state.finish_stored_control(step) {
        type_dispatch::TypeStep::Return(code) => code,
        type_dispatch::TypeStep::Next(_) => { assert(false); crate::ReturnCode::Ok }
    };
    assert(cursor_state(state, frames@, cursor));
    let mut next_in = ptr as *mut u8;
    let mut avail_in = len as u32;
    let mut next_out = core::ptr::null_mut();
    let mut avail_out = capacity as u32;
    let mut total_out = 0;
    let (read, written) = stream_accounting::settle(
        &state.bit_reader, &mut state.writer, state.out_available, &mut state.total,
        &mut next_in, &mut avail_in, &mut total_in, &mut next_out, &mut avail_out, &mut total_out);
    proof {
        state.writer.storage_len();
        assert(state.writer.bytes().take(written as int) =~= state.writer.bytes());
        assert(written == state.writer.filled_spec());
    }
    if stream_accounting::window_update_required(state.window.size(), state.mode, flush, written) {
        state.append_output_history(written);
    } else {
        assert(state.window.size_spec() == 0 && written == 0);
        assert(state.window.have_spec() == 0) by {
            state.window.history_frame();
        }
    }
    let code = stream_accounting::finish_code(code, flush, read, written);
    (code, previous, total_in, total_out, read, Ghost(cursor))
}

#[verifier::spinoff_prover]
fn borrowed_history_resume_call<'a>(
    state: &mut State<'a>, ptr: *const u8, len: usize, start: Ghost<nat>,
    permission: Tracked<Option<&'a PointsToSlice<u8>>>,
    output_ptr: *mut u8, capacity: usize,
    output_permission: Tracked<&'a mut PointsToSlice<u8>>,
    flush: crate::InflateFlush, total_in: core::ffi::c_ulong,
    frames: Ghost<Seq<StoredFrame>>, consumed: Ghost<nat>,
) -> (result: (crate::ReturnCode, Writer<'a>, core::ffi::c_ulong, core::ffi::c_ulong, usize, Ghost<HistoryCursor>))
    requires
        history::frames_valid(frames@), history::finished(frames@),
        consumed@ < frame_bytes(frames@[0]).len(),
        frame_cursor(old(state), frames@[0], consumed@),
        old(state).wrap == 0,
        old(state).window.valid(), old(state).window.ring_valid(), old(state).window.storage_initialized(),
        old(state).window.capacity_spec() == 0 || old(state).window.capacity_spec() >= 64,
        old(state).bit_reader.cache_valid() || old(state).bit_reader.count() <= 64,
        old(state).bit_reader.clean_cache(),
        consumed@ + len <= wire_bytes(frames@).len(), len <= u32::MAX,
        crate::reader_input::readable(ptr, len, start@, permission@),
        crate::reader_input::bytes(len, start@, permission@)
            == wire_bytes(frames@).skip(consumed@ as int).take(len as int),
        output_permission@.matches_range(output_ptr, 0, capacity as nat),
        output_permission@.len() == capacity, capacity <= u32::MAX,
        matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
    ensures
        result.5@ == history_prefix_cursor(frames@, (consumed@ + len) as nat,
            (if consumed@ < 5 { 0 } else { consumed@ - 5 }) as nat + capacity as nat),
        final(state).head == old(state).head,
        final(state).allocation_start == old(state).allocation_start,
        final(state).total_allocation_size == old(state).total_allocation_size,
        cursor_state(final(state), frames@, result.5@),
        result.1 == old(state).writer,
        final(state).writer.valid(), final(state).writer.pointer_spec() == output_ptr,
        final(state).writer.capacity_spec() == capacity,
        final(state).writer.released() == mut_ref_future(output_permission@)@,
        final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
            == output_permission@.view().contents.skip(final(state).writer.filled_spec() as int),
        final(state).writer.bytes() == history::payloads(frames@)
            .skip(if consumed@ < 5 { 0 } else { consumed@ as int - 5 })
            .take(final(state).writer.filled_spec() as int),
        final(state).writer.filled_spec() as nat + (if consumed@ < 5 { 0 } else { consumed@ - 5 }) as nat
            == result.5@.written,
        result.4 + consumed@ == result.5@.read,
        final(state).bit_reader.consumed() == result.4,
        final(state).writer.filled_spec() <= result.4 <= len,
        result.4 == len || final(state).writer.filled_spec() == capacity,
        final(state).window.valid(), final(state).window.ring_valid(), final(state).window.storage_initialized(),
        final(state).window.size_spec() == old(state).window.size_spec(),
        final(state).window.pointer_spec() == old(state).window.pointer_spec(),
        final(state).window.capacity_spec() == old(state).window.capacity_spec(),
        final(state).window.released() == old(state).window.released(),
        final(state).window.owns_storage() == old(state).window.owns_storage(),
        final(state).window.have_spec() == if final(state).writer.filled_spec()
                >= old(state).window.size_spec() - old(state).window.have_spec() {
            old(state).window.size_spec()
        } else { (old(state).window.have_spec() + final(state).writer.filled_spec()) as usize },
        final(state).window.history() == (old(state).window.history() + final(state).writer.bytes())
            .skip(old(state).window.have_spec() as int + final(state).writer.filled_spec() as int
                - final(state).window.have_spec() as int),
        final(state).window.contents().skip(final(state).window.size_spec() as int)
            == old(state).window.contents().skip(old(state).window.size_spec() as int),
        final(state).checksum == old(state).checksum, final(state).error_message == old(state).error_message,
        final(state).wrap == 0, final(state).flush == flush,
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.remaining() == len - result.4,
        result.2 as nat == (total_in as nat + result.4 as nat) % (core::ffi::c_ulong::MAX as nat + 1),
        final(state).total as nat == (old(state).total as nat + final(state).writer.filled_spec() as nat)
            % (usize::MAX as nat + 1),
        result.3 as nat == final(state).total as nat % (core::ffi::c_ulong::MAX as nat + 1),
        result.0 == if result.5@.frame == frames@.len() { crate::ReturnCode::StreamEnd }
            else if result.4 == 0 || flush == crate::InflateFlush::Finish { crate::ReturnCode::BufError }
            else { crate::ReturnCode::Ok },
{
    let output = unsafe { Writer::new_uninit(output_ptr, capacity, output_permission) };
    supplied_history_resume_call(state, ptr, len, start, permission, output, flush, total_in, frames, consumed)
}

fn shorten_decoder_state<'a: 'b, 'b>(state: State<'a>) -> (result: State<'b>)
    ensures result == state,
{
    state
}

fn detach_reader_input<'a, 'b>(reader: BitReader<'a>) -> (result: BitReader<'b>)
    requires reader.cache_valid(), reader.clean_cache(), reader.count() < 64,
    ensures result.cache_valid(), result.clean_cache(),
        result.word() == reader.word(), result.count() == reader.count(),
        result.remaining() == 0, result.consumed() == 0,
        result.source() == Seq::<u8>::empty(), result.original_input() == Seq::<u8>::empty(),
{
    let word = reader.hold();
    let count = reader.bits_in_buffer();
    let mut result = BitReader::new(&[]);
    proof {
        crate::reader_state_proofs::clean_cache_bound(word, count, count);
        assert(((word & (((1u64 << count) - 1) as u64)) << 0u8) == word) by (bit_vector)
            requires count < 64, word < (1u64 << count);
    }
    result.prime(count, word);
    proof {
        result.input_frame();
        assert(result.original_input() =~= Seq::<u8>::empty());
    }
    result
}

fn detach_state_io<'a, 'b>(state: State<'a>) -> (result: (State<'b>, Writer<'a>))
    requires
        state.bit_reader.cache_valid(), state.bit_reader.clean_cache(), state.bit_reader.count() < 64,
        state.window.valid(), state.window.ring_valid(), state.window.storage_initialized(),
        state.window.owns_storage(),
        state.head.is_none(),
    ensures
        result.1 == state.writer,
        result.0.same_non_stored_io(&State { window: result.0.window, ..state }),
        result.0.length == state.length,
        result.0.bit_reader.cache_valid(), result.0.bit_reader.clean_cache(),
        result.0.bit_reader.word() == state.bit_reader.word(),
        result.0.bit_reader.count() == state.bit_reader.count(),
        result.0.bit_reader.remaining() == 0, result.0.bit_reader.consumed() == 0,
        result.0.bit_reader.source() == Seq::<u8>::empty(),
        result.0.bit_reader.original_input() == Seq::<u8>::empty(),
        result.0.writer.valid(), result.0.writer.capacity_spec() == 0,
        result.0.window.valid(), result.0.window.ring_valid(), result.0.window.storage_initialized(),
        result.0.window.capacity_spec() == state.window.capacity_spec(),
        result.0.window.size_spec() == state.window.size_spec(),
        result.0.window.pointer_spec() == state.window.pointer_spec(),
        result.0.window.have_spec() == state.window.have_spec(),
        result.0.window.next_spec() == state.window.next_spec(),
        result.0.window.contents() == state.window.contents(),
        result.0.window.history() == state.window.history(),
        result.0.window.owns_storage(), result.0.window.released().is_none(),
{
    let reader = detach_reader_input(state.bit_reader);
    let previous = state.writer;
    let retained = State {
        bit_reader: reader,
        writer: Writer::new(&mut []),
        window: unsafe { state.window.rebind_owned() },
        head: None,
        ..state
    };
    (retained, previous)
}

struct RecycledCall<'a> {
    state: State<'a>,
    input: Tracked<PointsToSlice<u8>>,
    output: Tracked<PointsToSlice<u8>>,
    code: crate::ReturnCode,
    total_in: core::ffi::c_ulong,
    total_out: core::ffi::c_ulong,
    read: usize,
    written: usize,
    cursor: Ghost<HistoryCursor>,
}

#[verifier::spinoff_prover]
fn recycle_history_call<'a, 'b>(
    state: State<'a>, ptr: *const u8, len: usize, start: Ghost<nat>,
    permission: Tracked<PointsToSlice<u8>>, output_ptr: *mut u8, capacity: usize,
    output_permission: Tracked<PointsToSlice<u8>>, frames: Ghost<Seq<StoredFrame>>,
    consumed: Ghost<nat>, flush: crate::InflateFlush, total_in: core::ffi::c_ulong,
) -> (result: RecycledCall<'b>)
    requires
        history::frames_valid(frames@), history::finished(frames@),
        consumed@ < frame_bytes(frames@[0]).len(),
        frame_cursor(&state, frames@[0], consumed@),
        state.wrap == 0,
        state.window.valid(), state.window.ring_valid(), state.window.storage_initialized(),
        state.window.owns_storage(),
        state.head.is_none(),
        state.bit_reader.count() <= 64, state.bit_reader.clean_cache(),
        consumed@ + len <= wire_bytes(frames@).len(), len <= u32::MAX,
        permission@.matches_range(ptr as *mut u8, start@, len as nat),
        permission@.initialized(start@, len as nat),
        permission@.values(start@, len as nat)
            == wire_bytes(frames@).skip(consumed@ as int).take(len as int),
        output_permission@.matches_range(output_ptr, 0, capacity as nat),
        output_permission@.len() == capacity, capacity <= u32::MAX,
        matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
    ensures
        result.input@ == permission@,
        result.output@.matches_range(output_ptr, 0, capacity as nat), result.output@.len() == capacity,
        result.output@.initialized(0, result.written as nat),
        result.output@.values(0, result.written as nat) == history::payloads(frames@)
            .skip(if consumed@ < 5 { 0 } else { consumed@ as int - 5 })
            .take(result.written as int),
        result.output@.view().contents.skip(result.written as int)
            == output_permission@.view().contents.skip(result.written as int),
        result.cursor@ == history_prefix_cursor(frames@, (consumed@ + len) as nat,
            (if consumed@ < 5 { 0 } else { consumed@ - 5 }) as nat + capacity as nat),
        cursor_state(&result.state, frames@, result.cursor@),
        result.read + consumed@ == result.cursor@.read,
        result.written as nat + (if consumed@ < 5 { 0 } else { consumed@ - 5 }) as nat
            == result.cursor@.written,
        result.written <= result.read <= len,
        result.written <= capacity,
        result.read == len || result.written == capacity,
        result.state.writer.retired(), result.state.writer.capacity_spec() == capacity,
        result.state.writer.pointer_spec() == output_ptr,
        result.state.writer.filled_spec() == result.written,
        result.state.bit_reader.input_retired(), result.state.bit_reader.clean_cache(),
        result.state.bit_reader.remaining() == len - result.read,
        result.state.bit_reader.consumed() == result.read,
        result.state.bit_reader.count() < 64,
        result.state.window.valid(), result.state.window.ring_valid(), result.state.window.storage_initialized(),
        result.state.window.capacity_spec() == state.window.capacity_spec(),
        result.state.window.size_spec() == state.window.size_spec(),
        result.state.window.pointer_spec() == state.window.pointer_spec(),
        result.state.window.have_spec() == if result.written >= state.window.size_spec() - state.window.have_spec() {
            state.window.size_spec()
        } else { (state.window.have_spec() + result.written) as usize },
        result.state.window.history() == (state.window.history() + result.output@.values(0, result.written as nat))
            .skip(state.window.have_spec() as int + result.written as int - result.state.window.have_spec() as int),
        result.state.window.contents().skip(result.state.window.size_spec() as int)
            == state.window.contents().skip(state.window.size_spec() as int),
        result.state.window.owns_storage(), result.state.head.is_none(),
        result.state.allocation_start == state.allocation_start,
        result.state.total_allocation_size == state.total_allocation_size,
        result.state.wrap == 0, result.state.flush == flush,
        result.state.checksum == state.checksum, result.state.error_message == state.error_message,
        result.state.total as nat == (state.total as nat + result.written as nat) % (usize::MAX as nat + 1),
        result.total_in as nat == (total_in as nat + result.read as nat) % (core::ffi::c_ulong::MAX as nat + 1),
        result.total_out as nat == result.state.total as nat % (core::ffi::c_ulong::MAX as nat + 1),
        result.code == if result.cursor@.frame == frames@.len() { crate::ReturnCode::StreamEnd }
            else if result.read == 0 || flush == crate::InflateFlush::Finish { crate::ReturnCode::BufError }
            else { crate::ReturnCode::Ok },
{
    let tracked input_owner = permission.get();
    let tracked mut output_owner = output_permission.get();
    let ghost released;
    let retained;
    let code;
    let next_in;
    let next_out;
    let read;
    let written;
    let cursor;
    {
        let mut active = shorten_decoder_state(state);
        proof {
            active.window.history_frame();
            if len == 0 {
                assert(wire_bytes(frames@).skip(consumed@ as int).take(len as int)
                    =~= Seq::<u8>::empty());
            }
            assert(crate::reader_input::bytes(len, start@, Some(&input_owner))
                =~= wire_bytes(frames@).skip(consumed@ as int).take(len as int));
        }
        let (next_code, _previous, in_total, out_total, used, next_cursor) = borrowed_history_resume_call(
            &mut active, ptr, len, start, Tracked(Some(&input_owner)), output_ptr, capacity,
            Tracked(&mut output_owner), flush, total_in, frames, consumed);
        proof {
            assert(active.bit_reader.count() < 64);
            active.writer.storage_len();
            active.writer.initialized_frame();
            active.writer.release_frame();
            released = active.writer;
        }
        written = active.writer.len();
        code = next_code;
        next_in = in_total;
        next_out = out_total;
        read = used;
        cursor = next_cursor;
        retained = unsafe { active.retire_io() };
    }
    proof {
        assert(output_owner.view().contents == released.contents());
        assert forall|i: int| 0 <= i < written implies
            #[trigger] output_owner.view().contents[i].is_init() by {
            assert(released.contents()[i].is_init());
        }
        assert(output_owner.initialized(0, written as nat));
        assert(output_owner.values(0, written as nat) =~= released.bytes());
    }
    RecycledCall {
        state: retained, input: Tracked(input_owner), output: Tracked(output_owner),
        code, total_in: next_in, total_out: next_out, read, written, cursor,
    }
}

#[verifier::spinoff_prover]
fn reclaim_complete_history<'a>(
    state: State<'a>, ptr: *const u8, len: usize, start: Ghost<nat>,
    permission: Tracked<PointsToSlice<u8>>, output_ptr: *mut u8, capacity: usize,
    output_permission: Tracked<PointsToSlice<u8>>, frames: Ghost<Seq<StoredFrame>>,
    accepted: Ghost<Seq<u8>>, flush: crate::InflateFlush, total_in: core::ffi::c_ulong,
) -> (result: (Tracked<PointsToSlice<u8>>, Tracked<PointsToSlice<u8>>, usize,
    core::ffi::c_ulong, core::ffi::c_ulong, crate::ReturnCode))
    requires
        history::frames_valid(frames@), history::finished(frames@),
        accepted@ == history::payloads(frames@),
        matches!(state.mode, Mode::Type | Mode::TypeDo), state.wrap == 0, state.flags.0 & 1 == 0,
        state.writer.valid(), state.writer.capacity_spec() == 0, state.head.is_none(),
        state.window.valid(), state.window.ring_valid(), state.window.storage_initialized(),
        state.window.size_spec() == 0, state.window.capacity_spec() == 0,
        state.bit_reader.cache_valid(), state.bit_reader.clean_cache(), state.bit_reader.count() == 0,
        permission@.matches_range(ptr as *mut u8, start@, len as nat),
        permission@.initialized(start@, len as nat),
        permission@.values(start@, len as nat) == wire_bytes(frames@),
        len <= capacity <= u32::MAX,
        output_permission@.matches_range(output_ptr, 0, capacity as nat),
        output_permission@.len() == capacity,
        matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
    ensures
        result.5 == crate::ReturnCode::StreamEnd,
        result.0@ == permission@,
        result.1@.matches_range(output_ptr, 0, capacity as nat), result.1@.len() == capacity,
        result.2 == accepted@.len(), result.1@.initialized(0, result.2 as nat),
        result.1@.values(0, result.2 as nat) == accepted@,
        result.1@.view().contents.skip(result.2 as int)
            == output_permission@.view().contents.skip(result.2 as int),
        result.3 as nat == (total_in as nat + len as nat) % (core::ffi::c_ulong::MAX as nat + 1),
        result.4 as nat == ((state.total as nat + accepted@.len()) % (usize::MAX as nat + 1))
            % (core::ffi::c_ulong::MAX as nat + 1),
{
    let tracked input_owner = permission.get();
    let tracked mut output_owner = output_permission.get();
    let ghost released;
    let written;
    let next_total;
    let next_out;
    let return_code;
    {
        let mut active = shorten_decoder_state(state);
        proof {
            split_first(frames@);
            assert(frame_cursor(&active, frames@[0], 0));
            assert(wire_bytes(frames@).len() == len);
            assert(wire_bytes(frames@).skip(0).take(len as int) =~= wire_bytes(frames@));
        }
        let (code, previous, next_in_total, next_out_total, read, cursor) = borrowed_history_resume_call(
            &mut active, ptr, len, start, Tracked(Some(&input_owner)), output_ptr, capacity,
            Tracked(&mut output_owner), flush, total_in, frames, Ghost(0nat));
        proof {
            history_cursor_suffix(frames@, len as nat, capacity as nat);
            assert(read == len);
            let rest = frames@.skip(cursor@.frame as int);
            assert(wire_bytes(frames@).skip(cursor@.read as int) =~= Seq::<u8>::empty());
            if cursor@.frame < frames@.len() {
                assert(rest[0] == frames@[cursor@.frame as int]);
                split_first(rest);
                assert(wire_bytes(rest).len() > cursor@.local);
                assert(false);
            }
            assert(rest =~= Seq::<StoredFrame>::empty());
            assert(history::payloads(rest) =~= Seq::<u8>::empty());
            assert(cursor@.written == accepted@.len());
            assert(code == crate::ReturnCode::StreamEnd && active.mode == Mode::Done);
            assert(active.writer.bytes() =~= accepted@);
            active.writer.release_frame();
            released = active.writer;
        }
        written = active.writer.len();
        next_total = next_in_total;
        next_out = next_out_total;
        return_code = code;
    }
    proof {
        assert(has_resolved(released));
        assert(output_owner.view().contents == released.contents());
        assert(output_owner.values(0, written as nat) =~= accepted@);
    }
    (Tracked(input_owner), Tracked(output_owner), written, next_total, next_out, return_code)
}

fn construct_and_reclaim_history(
    ptr: *const u8, len: usize, start: Ghost<nat>, permission: Tracked<PointsToSlice<u8>>,
    output_ptr: *mut u8, capacity: usize, output_permission: Tracked<PointsToSlice<u8>>,
    frames: Ghost<Seq<StoredFrame>>, accepted: Ghost<Seq<u8>>,
    flush: crate::InflateFlush, total_in: core::ffi::c_ulong, crc_fold: Crc32Fold,
) -> (result: (Tracked<PointsToSlice<u8>>, Tracked<PointsToSlice<u8>>, usize,
    core::ffi::c_ulong, core::ffi::c_ulong, crate::ReturnCode))
    requires
        history::frames_valid(frames@), history::finished(frames@),
        accepted@ == history::payloads(frames@),
        permission@.matches_range(ptr as *mut u8, start@, len as nat),
        permission@.initialized(start@, len as nat),
        permission@.values(start@, len as nat) == wire_bytes(frames@),
        len <= capacity <= u32::MAX,
        output_permission@.matches_range(output_ptr, 0, capacity as nat),
        output_permission@.len() == capacity,
        matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
    ensures
        result.5 == crate::ReturnCode::StreamEnd,
        result.0@ == permission@,
        result.1@.matches_range(output_ptr, 0, capacity as nat), result.1@.len() == capacity,
        result.2 == accepted@.len(), result.1@.initialized(0, result.2 as nat),
        result.1@.values(0, result.2 as nat) == accepted@,
        result.1@.view().contents.skip(result.2 as int)
            == output_permission@.view().contents.skip(result.2 as int),
        result.3 as nat == (total_in as nat + len as nat) % (core::ffi::c_ulong::MAX as nat + 1),
        result.4 as nat == (accepted@.len() % (usize::MAX as nat + 1))
            % (core::ffi::c_ulong::MAX as nat + 1),
{
    let mut state = State::new_with_crc(&[], Writer::new(&mut []), crc_fold);
    supplied_io::prepare_mode(&mut state.mode, state.wrap);
    assert(4u8 & 1u8 == 0u8) by (bit_vector);
    reclaim_complete_history(state, ptr, len, start, permission, output_ptr, capacity,
        output_permission, frames, accepted, flush, total_in)
}

fn construct_completed_encoder_history(
    ptr: *const u8, len: usize, start: Ghost<nat>, permission: Tracked<PointsToSlice<u8>>,
    output_ptr: *mut u8, capacity: usize, output_permission: Tracked<PointsToSlice<u8>>,
    frames: Ghost<Seq<StoredFrame>>, accepted: Ghost<Seq<u8>>,
    flush: crate::InflateFlush, total_in: core::ffi::c_ulong, crc_fold: Crc32Fold,
) -> (result: (Tracked<PointsToSlice<u8>>, Tracked<PointsToSlice<u8>>, usize,
    core::ffi::c_ulong, core::ffi::c_ulong, crate::ReturnCode))
    requires
        permission@.matches_range(ptr as *mut u8, start@, len as nat),
        permission@.initialized(start@, len as nat),
        history::history_valid(frames@, accepted@,
            bits::input_bits(permission@.values(start@, len as nat)),
            Seq::empty(), Seq::empty(), true),
        len <= capacity <= u32::MAX,
        output_permission@.matches_range(output_ptr, 0, capacity as nat),
        output_permission@.len() == capacity,
        matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
    ensures
        result.5 == crate::ReturnCode::StreamEnd,
        result.0@ == permission@,
        result.1@.matches_range(output_ptr, 0, capacity as nat), result.1@.len() == capacity,
        result.2 == accepted@.len(), result.1@.initialized(0, result.2 as nat),
        result.1@.values(0, result.2 as nat) == accepted@,
        result.1@.view().contents.skip(result.2 as int)
            == output_permission@.view().contents.skip(result.2 as int),
        result.3 as nat == (total_in as nat + len as nat) % (core::ffi::c_ulong::MAX as nat + 1),
        result.4 as nat == (accepted@.len() % (usize::MAX as nat + 1))
            % (core::ffi::c_ulong::MAX as nat + 1),
{
    proof {
        stream_encoding(frames@);
        assert(accepted@ =~= history::payloads(frames@));
        assert(bits::input_bits(permission@.values(start@, len as nat))
            =~= history::wire_bits(frames@));
        bits_injective(permission@.values(start@, len as nat), wire_bytes(frames@));
    }
    construct_and_reclaim_history(ptr, len, start, permission, output_ptr, capacity,
        output_permission, frames, accepted, flush, total_in, crc_fold)
}

#[verifier::spinoff_prover]
pub(super) fn bounded_finish_roundtrip(
    encoder: &mut super::DeflateStreamView<'_, '_>,
    input: Tracked<&PointsToSlice<u8>>, wire: Tracked<PointsToSlice<u8>>,
    output_ptr: *mut u8, capacity: usize, output: Tracked<PointsToSlice<u8>>,
    crc_fold: Crc32Fold,
) -> (result: (Tracked<PointsToSlice<u8>>, Tracked<PointsToSlice<u8>>, usize,
    core::ffi::c_ulong, core::ffi::c_ulong, crate::ReturnCode))
    requires
        old(encoder).state.raw_stored_stream_valid(),
        old(encoder).state.status == super::state::Status::Init,
        old(encoder).state.block_start == old(encoder).state.strstart,
        old(encoder).state.bit_writer.pending.pending_spec() == 0,
        old(encoder).avail_in <= 65535,
        old(encoder).avail_in as int + 5 <= old(encoder).avail_out,
        old(encoder).total_in as int + old(encoder).avail_in <= core::ffi::c_ulong::MAX,
        old(encoder).total_out as int + old(encoder).avail_out <= core::ffi::c_ulong::MAX,
        input@.matches_range(old(encoder).next_in, 0, old(encoder).avail_in as nat),
        input@.initialized(0, old(encoder).avail_in as nat),
        wire@.matches_range(old(encoder).next_out, 0, old(encoder).avail_out as nat),
        old(encoder).state.window.pointer_spec().addr() + old(encoder).state.window.capacity_spec()
            <= old(encoder).next_out.addr()
            || old(encoder).next_out.addr() + old(encoder).avail_out
                <= old(encoder).state.window.pointer_spec().addr(),
        old(encoder).next_in.addr() + old(encoder).avail_in <= old(encoder).next_out.addr()
            || old(encoder).next_out.addr() + old(encoder).avail_out <= old(encoder).next_in.addr(),
        input@.ptr().addr() + input@.len() <= old(encoder).state.window.pointer_spec().addr()
            || old(encoder).state.window.pointer_spec().addr() + old(encoder).state.window.capacity_spec()
                <= input@.ptr().addr(),
        old(encoder).avail_in as int + 5 <= capacity <= u32::MAX,
        output@.matches_range(output_ptr, 0, capacity as nat), output@.len() == capacity,
    ensures
        result.5 == crate::ReturnCode::StreamEnd,
        final(encoder).state.raw_stored_stream_valid(),
        mut_ref_future(old(encoder).state) == mut_ref_future(final(encoder).state),
        final(encoder).state.status == super::state::Status::Finish,
        final(encoder).state.prev == old(encoder).state.prev,
        final(encoder).state.head == old(encoder).state.head,
        final(encoder).state.sym_buf == old(encoder).state.sym_buf,
        final(encoder).state.allocation_start == old(encoder).state.allocation_start,
        final(encoder).state.total_allocation_size == old(encoder).state.total_allocation_size,
        final(encoder).state.window.pointer_spec() == old(encoder).state.window.pointer_spec(),
        final(encoder).state.window.capacity_spec() == old(encoder).state.window.capacity_spec(),
        final(encoder).state.window.owns_storage() == old(encoder).state.window.owns_storage(),
        final(encoder).state.window.released() == old(encoder).state.window.released(),
        final(encoder).state.bit_writer.pending.pointer_spec() == old(encoder).state.bit_writer.pending.pointer_spec(),
        final(encoder).state.bit_writer.pending.capacity_spec() == old(encoder).state.bit_writer.pending.capacity_spec(),
        final(encoder).state.bit_writer.pending.owns_storage() == old(encoder).state.bit_writer.pending.owns_storage(),
        final(encoder).state.bit_writer.pending.released() == old(encoder).state.bit_writer.pending.released(),
        final(encoder).avail_in == 0,
        final(encoder).total_in == old(encoder).total_in as int + old(encoder).avail_in,
        final(encoder).total_out == old(encoder).total_out as int + old(encoder).avail_in + 5,
        final(encoder).avail_out == old(encoder).avail_out as int - old(encoder).avail_in - 5,
        result.0@.ptr() == wire@.ptr(), result.0@.len() == wire@.len(),
        result.0@.initialized(0, old(encoder).avail_in as nat + 5),
        result.0@.view().contents.skip(old(encoder).avail_in as int + 5)
            == wire@.view().contents.skip(old(encoder).avail_in as int + 5),
        result.1@.matches_range(output_ptr, 0, capacity as nat), result.1@.len() == capacity,
        result.2 == old(encoder).avail_in,
        result.1@.initialized(0, result.2 as nat),
        result.1@.values(0, result.2 as nat) == input@.values(0, old(encoder).avail_in as nat),
        result.1@.view().contents.skip(result.2 as int) == output@.view().contents.skip(result.2 as int),
        result.3 == old(encoder).avail_in as int + 5,
        result.4 == old(encoder).avail_in,
{
    let ghost initial = *encoder;
    let entry = encoder.classify_entry(4);
    assert(entry == super::stream::Entry::Stored);
    let ptr = encoder.next_out;
    let available = encoder.avail_out;
    let tracked mut encoded = wire.get();
    proof { history::initial_history(encoder.state); }
    let code = history::actual_controller_history_step(
        encoder, 4, Ghost((Seq::empty(), Seq::empty(), Seq::empty())),
        Ghost(0nat), Ghost(0nat), input, Tracked(&mut encoded));
    assert(code == crate::ReturnCode::StreamEnd);
    let written = (available - encoder.avail_out) as usize;
    let ghost accepted = input@.values(0, initial.avail_in as nat);
    let ghost frames;
    proof {
        encoder.state.window.storage_values();
        encoder.state.bit_writer.pending.release_frame();
        assert(encoder.state.window.values().subrange(
            encoder.state.block_start as int, encoder.state.strstart as int) =~= Seq::<u8>::empty());
        assert(encoder.state.bit_writer.pending.bytes() =~= Seq::<u8>::empty());
        assert(bits::input_bits(encoder.state.bit_writer.pending.bytes()) =~= Seq::<bool>::empty());
        assert(Seq::<u8>::empty() + accepted =~= accepted);
        assert(Seq::<bool>::empty() + bits::input_bits(encoded.values(0, written as nat))
            =~= bits::input_bits(encoded.values(0, written as nat)));
        frames = choose|next: Seq<StoredFrame>|
            #[trigger] history::history_valid(next, accepted, bits::input_bits(encoded.values(0, written as nat)),
                Seq::empty(), Seq::empty(), true);
        assert(encoded.view().contents.skip(written as int)
            =~= wire@.view().contents.skip(written as int));
    }
    let result = construct_completed_encoder_history(ptr, written, Ghost(0nat), Tracked(encoded),
        output_ptr, capacity, output, Ghost(frames), Ghost(accepted),
        crate::InflateFlush::Finish, 0, crc_fold);
    proof {
        vstd::arithmetic::div_mod::lemma_small_mod(written as nat, core::ffi::c_ulong::MAX as nat + 1);
        vstd::arithmetic::div_mod::lemma_small_mod(accepted.len(), usize::MAX as nat + 1);
        vstd::arithmetic::div_mod::lemma_small_mod(accepted.len(), core::ffi::c_ulong::MAX as nat + 1);
    }
    result
}

fn supplied_history_prefix_call<'a>(
    state: &mut State<'a>, ptr: *const u8, len: usize, start: Ghost<nat>,
    permission: Tracked<Option<&'a PointsToSlice<u8>>>, output: Writer<'a>,
    flush: crate::InflateFlush, mut total_in: core::ffi::c_ulong, frames: Ghost<Seq<StoredFrame>>,
) -> (result: (crate::ReturnCode, Writer<'a>, core::ffi::c_ulong, core::ffi::c_ulong, usize))
    requires
        history::frames_valid(frames@), history::finished(frames@),
        matches!(old(state).mode, Mode::Type | Mode::TypeDo),
        old(state).wrap == 0, old(state).flags.0 & 1 == 0, old(state).writer.valid(),
        old(state).window.valid(), old(state).window.ring_valid(), old(state).window.storage_initialized(),
        old(state).window.size_spec() == 0,
        old(state).window.capacity_spec() == 0 || old(state).window.capacity_spec() >= 64,
        old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0,
        len <= wire_bytes(frames@).len(), len <= u32::MAX,
        crate::reader_input::readable(ptr, len, start@, permission@),
        crate::reader_input::bytes(len, start@, permission@) == wire_bytes(frames@).take(len as int),
        output.valid(), output.filled_spec() == 0, output.capacity_spec() <= u32::MAX,
        matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
    ensures
        result.1 == old(state).writer, result.1.valid(), final(state).writer.valid(),
        final(state).writer.filled_spec() <= history::payloads(frames@).len(),
        final(state).writer.bytes() == history::payloads(frames@).take(final(state).writer.filled_spec() as int),
        final(state).writer.pointer_spec() == output.pointer_spec(),
        final(state).writer.capacity_spec() == output.capacity_spec(),
        final(state).writer.released() == output.released(),
        final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
            == output.contents().skip(final(state).writer.filled_spec() as int),
        final(state).writer.filled_spec() == 0 ==> final(state).writer == output
            && final(state).window == old(state).window,
        final(state).window.valid(), final(state).window.ring_valid(), final(state).window.storage_initialized(),
        final(state).window.size_spec() == 0,
        final(state).window.pointer_spec() == old(state).window.pointer_spec(),
        final(state).window.capacity_spec() == old(state).window.capacity_spec(),
        final(state).window.released() == old(state).window.released(),
        final(state).window.owns_storage() == old(state).window.owns_storage(),
        final(state).checksum == old(state).checksum, final(state).error_message == old(state).error_message,
        final(state).wrap == 0, final(state).flush == flush,
        final(state).flags.0 & !1u8 == old(state).flags.0 & !1u8,
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.count() <= 32,
        result.4 <= len, final(state).bit_reader.remaining() == len - result.4,
        final(state).bit_reader.source() == crate::reader_input::bytes(len, start@, permission@).skip(result.4 as int),
        result.2 as nat == (total_in as nat + result.4 as nat) % (core::ffi::c_ulong::MAX as nat + 1),
        final(state).total as nat == (old(state).total as nat + final(state).writer.filled_spec() as nat)
            % (usize::MAX as nat + 1),
        result.3 as nat == final(state).total as nat % (core::ffi::c_ulong::MAX as nat + 1),
        result.0 == if len == wire_bytes(frames@).len() && output.capacity_spec() >= history::payloads(frames@).len() {
            crate::ReturnCode::StreamEnd
        } else if result.4 == 0 || flush == crate::InflateFlush::Finish { crate::ReturnCode::BufError }
        else { crate::ReturnCode::Ok },
        result.0 == crate::ReturnCode::StreamEnd ==> final(state).mode == Mode::Done
            && final(state).flags.0 & 1 != 0 && result.4 == len
            && final(state).writer.bytes() == history::payloads(frames@),
        result.0 != crate::ReturnCode::StreamEnd ==> final(state).mode == Mode::TypeDo
            || final(state).mode == Mode::Stored || final(state).mode == Mode::CopyBlock,
{
    proof {
        output.storage_len();
        vstd::arithmetic::div_mod::lemma_small_mod(state.total as nat, usize::MAX as nat + 1);
    }
    let capacity = output.capacity();
    unsafe { state.prepare_call_input(ptr, len, flush, start, permission); }
    let previous = state.install_call_output(output, len, capacity);
    proof {
        state.bit_reader.input_frame();
        assert(stored_dispatch::control_input(state) =~= bits::input_bits(wire_bytes(frames@).take(len as int)));
        control_history_prefix(frames@, len as nat, state.length as nat, capacity as nat, flush);
    }
    let step = state.dispatch_stored_modes(Mode::TypeDo);
    proof {
        state.bit_reader.input_frame();
        state.writer.storage_len();
        bits_injective(state.writer.bytes(), history::payloads(frames@).take(state.writer.filled_spec() as int));
        assert(state.bit_reader.remaining() + state.writer.filled_spec() <= len);
        if matches!(step, type_dispatch::TypeStep::Next(Mode::Check)) {
            assert(state.bit_reader.remaining() == 0);
            assert(history::payloads(frames@).take(state.writer.filled_spec() as int) =~= history::payloads(frames@));
        }
    }
    let code = match state.finish_stored_control(step) {
        type_dispatch::TypeStep::Return(code) => code,
        type_dispatch::TypeStep::Next(_) => { assert(false); crate::ReturnCode::Ok }
    };
    let mut next_in = ptr as *mut u8;
    let mut avail_in = len as u32;
    let mut next_out = core::ptr::null_mut();
    let mut avail_out = capacity as u32;
    let mut total_out = 0;
    let (consumed, written) = stream_accounting::settle(
        &state.bit_reader, &mut state.writer, state.out_available, &mut state.total,
        &mut next_in, &mut avail_in, &mut total_in, &mut next_out, &mut avail_out, &mut total_out);
    proof {
        state.writer.storage_len();
        assert(state.writer.bytes().take(written as int) =~= state.writer.bytes());
    }
    if stream_accounting::window_update_required(state.window.size(), state.mode, flush, written) {
        state.append_output_history(written);
    }
    let code = stream_accounting::finish_code(code, flush, consumed, written);
    (code, previous, total_in, total_out, consumed)
}

proof fn control_complete_frames(
    frames: Seq<StoredFrame>, tail: Seq<u8>, length: nat, capacity: nat, flush: crate::InflateFlush,
)
    requires history::frames_valid(frames), history::finished(frames),
        history::payloads(frames).len() <= capacity,
        matches!(flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
    ensures stored_dispatch::control_run(Mode::TypeDo, flush, false,
        bits::input_bits(wire_bytes(frames) + tail), length, capacity)
        == stored_dispatch::with_output(bits::input_bits(history::payloads(frames)),
            stored_dispatch::control_exit(type_dispatch::TypeStep::Next(Mode::Check),
                Mode::TypeDo, true, 0, bits::input_bits(tail))),
    decreases frames.len(),
{
    split_first(frames);
    let first = frames[0];
    let rest = frames.skip(1);
    let suffix = wire_bytes(rest) + tail;
    assert(crate::stored_block_specs::body(first.body, first.payload));
    assert(wire_bytes(frames) + tail =~= frame_bytes(first) + suffix);
    control_frame(first, suffix, length, capacity, flush);
    stored_dispatch::control_type_step(flush, first.last, bits::input_bits(suffix),
        0, (capacity - first.payload.len()) as nat);
    if frames.len() == 1 {
        assert(first == frames.last());
        assert(rest =~= Seq::<StoredFrame>::empty());
        assert(suffix =~= tail);
        assert(history::payloads(frames) =~= first.payload);
        assert(bits::input_bits(tail).skip(0) =~= bits::input_bits(tail));
        stored_dispatch::control_tag_step(flush, true, bits::input_bits(tail),
            0, (capacity - first.payload.len()) as nat,
            type_dispatch::TypeAction::Advance { next: Mode::Check, last: true }, true, bits::input_bits(tail));
    } else {
        assert(!first.last);
        assert(rest.last() == frames.last());
        assert(history::frames_valid(rest)) by {
            assert forall|i: int| 0 <= i < rest.len() implies
                crate::stored_block_specs::body((#[trigger] rest[i]).body, rest[i].payload)
                    && (i + 1 < rest.len() ==> !rest[i].last) by {
                assert(rest[i] == frames[i + 1]);
            }
        }
        control_complete_frames(rest, tail, 0, (capacity - first.payload.len()) as nat, flush);
        crate::encoder_symbol_proofs::input_bits_concat(first.payload, history::payloads(rest));
        assert(bits::input_bits(first.payload) + bits::input_bits(history::payloads(rest))
            =~= bits::input_bits(history::payloads(frames)));
    }
}

#[verifier::spinoff_prover]
fn decode_state_stream(
    state: &mut State<'_>, frames: Ghost<Seq<StoredFrame>>, tail: Ghost<Seq<u8>>,
) -> (result: type_dispatch::TypeStep)
    requires
        old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0, old(state).writer.valid(),
        old(state).flags.0 & 1 == 0,
        matches!(old(state).flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
        history::frames_valid(frames@), history::finished(frames@),
        old(state).writer.filled_spec() + history::payloads(frames@).len()
            <= old(state).writer.capacity_spec(),
        bits::input_bits(old(state).bit_reader.source())
            == history::wire_bits(frames@) + bits::input_bits(tail@),
    ensures
        result == type_dispatch::TypeStep::Next(Mode::Check),
        final(state).same_non_stored_context(old(state)),
        final(state).flags.0 == old(state).flags.0 | 1, final(state).length == 0,
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.count() == 0, final(state).bit_reader.source() == tail@,
        final(state).bit_reader.original_input() == old(state).bit_reader.original_input(),
        final(state).bit_reader.consumed() == old(state).bit_reader.consumed() + wire_bytes(frames@).len(),
        final(state).bit_reader.remaining() == tail@.len(),
        final(state).writer.valid(),
        final(state).writer.pointer_spec() == old(state).writer.pointer_spec(),
        final(state).writer.capacity_spec() == old(state).writer.capacity_spec(),
        final(state).writer.released() == old(state).writer.released(),
        final(state).writer.filled_spec() == old(state).writer.filled_spec() + history::payloads(frames@).len(),
        final(state).writer.bytes() == old(state).writer.bytes() + history::payloads(frames@),
        final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
            == old(state).writer.contents().skip(final(state).writer.filled_spec() as int),
{
    let ghost initial = *state;
    proof {
        state.bit_reader.input_frame();
        state.writer.storage_len();
        stream_encoding(frames@);
        crate::encoder_symbol_proofs::input_bits_concat(wire_bytes(frames@), tail@);
        bits_injective(state.bit_reader.source(), wire_bytes(frames@) + tail@);
        assert(stored_dispatch::control_input(state) =~= bits::input_bits(state.bit_reader.source()));
        control_complete_frames(frames@, tail@, state.length as nat,
            (state.writer.capacity_spec() - state.writer.filled_spec()) as nat, state.flush);
    }
    let step = state.dispatch_stored_modes(Mode::TypeDo);
    assert(matches!(step, type_dispatch::TypeStep::Next(Mode::Check)));
    proof {
        state.bit_reader.input_frame();
        state.writer.storage_len();
        assert(state.bit_reader.count() == 0);
        assert(bits::input_bits(state.bit_reader.source()) =~= bits::input_bits(tail@));
        bits_injective(state.bit_reader.source(), tail@);
        crate::encoder_symbol_proofs::input_bits_concat(initial.writer.bytes(), history::payloads(frames@));
        bits_injective(state.writer.bytes(), initial.writer.bytes() + history::payloads(frames@));
        assert(state.bit_reader.source() =~= tail@);
        let flags = state.flags.0;
        let old_flags = initial.flags.0;
        assert(flags == old_flags | 1) by (bit_vector)
            requires flags & !1u8 == old_flags & !1u8, flags & 1 != 0;
    }
    step
}

fn decode_completed_state_history(
    state: &mut State<'_>, frames: Ghost<Seq<StoredFrame>>, accepted: Ghost<Seq<u8>>,
) -> (result: crate::ReturnCode)
    requires
        old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0, old(state).writer.valid(),
        old(state).flags.0 & 1 == 0,
        old(state).wrap == 0,
        matches!(old(state).flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
        history::history_valid(frames@, accepted@, bits::input_bits(old(state).bit_reader.source()),
            Seq::empty(), Seq::empty(), true),
        old(state).writer.filled_spec() + accepted@.len() <= old(state).writer.capacity_spec(),
    ensures
        result == crate::ReturnCode::StreamEnd, final(state).mode == Mode::Done,
        final(state).same_non_stored_control_context(old(state)),
        final(state).error_message == old(state).error_message,
        final(state).len_table == old(state).len_table, final(state).dist_table == old(state).dist_table,
        final(state).flags.0 == old(state).flags.0 | 1, final(state).length == 0,
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.count() == 0, final(state).bit_reader.remaining() == 0,
        final(state).bit_reader.consumed() == old(state).bit_reader.consumed() + old(state).bit_reader.remaining(),
        final(state).bit_reader.original_input() == old(state).bit_reader.original_input(),
        final(state).writer.valid(),
        final(state).writer.pointer_spec() == old(state).writer.pointer_spec(),
        final(state).writer.capacity_spec() == old(state).writer.capacity_spec(),
        final(state).writer.released() == old(state).writer.released(),
        final(state).writer.filled_spec() == old(state).writer.filled_spec() + accepted@.len(),
        final(state).writer.bytes() == old(state).writer.bytes() + accepted@,
        final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
            == old(state).writer.contents().skip(final(state).writer.filled_spec() as int),
{
    proof {
        state.bit_reader.input_frame();
        stream_encoding(frames@);
        assert(accepted@ =~= history::payloads(frames@));
        assert(bits::input_bits(state.bit_reader.source()) =~= history::wire_bits(frames@));
        bits_injective(state.bit_reader.source(), wire_bytes(frames@));
        assert(bits::input_bits(Seq::empty()) =~= Seq::<bool>::empty());
        assert(history::wire_bits(frames@) + bits::input_bits(Seq::empty()) =~= history::wire_bits(frames@));
    }
    let step = decode_state_stream(state, frames, Ghost(Seq::empty()));
    match state.finish_stored_control(step) {
        type_dispatch::TypeStep::Return(code) => code,
        type_dispatch::TypeStep::Next(_) => { assert(false); crate::ReturnCode::Ok }
    }
}

#[verifier::spinoff_prover]
fn resume_state_payload<'a>(
    state: &mut State<'a>, ptr: *const u8, len: usize, start: Ghost<nat>,
    permission: Tracked<Option<&'a PointsToSlice<u8>>>, output: Writer<'a>,
) -> (previous: Writer<'a>)
    requires
        old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0, old(state).bit_reader.remaining() == 0,
        old(state).writer.valid(), output.valid(),
        old(state).mode == Mode::CopyBlock,
        crate::reader_input::readable(ptr, len, start@, permission@),
    ensures
        previous == old(state).writer, previous.valid(),
        old(state).length > 0 && len > 0 && output.filled_spec() < output.capacity_spec()
            ==> final(state).length < old(state).length,
        final(state).same_non_stored_control_context(old(state)),
        final(state).error_message == old(state).error_message,
        final(state).len_table == old(state).len_table, final(state).dist_table == old(state).dist_table,
        final(state).flags.0 == old(state).flags.0,
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.count() == 0,
        final(state).bit_reader.original_input() == crate::reader_input::bytes(len, start@, permission@),
        final(state).writer.valid(),
        final(state).writer.pointer_spec() == output.pointer_spec(),
        final(state).writer.capacity_spec() == output.capacity_spec(),
        final(state).writer.released() == output.released(),
        {
            let copied = vstd::math::min(old(state).length as int,
                vstd::math::min(len as int, output.capacity_spec() as int - output.filled_spec()));
            let input = crate::reader_input::bytes(len, start@, permission@);
            &&& final(state).length == old(state).length as int - copied
            &&& final(state).bit_reader.consumed() == copied
            &&& final(state).bit_reader.remaining() == len as int - copied
            &&& final(state).bit_reader.source() == input.skip(copied)
            &&& final(state).writer.filled_spec() == output.filled_spec() as int + copied
            &&& final(state).writer.bytes() == output.bytes() + input.take(copied)
            &&& final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
                == output.contents().skip(final(state).writer.filled_spec() as int)
            &&& final(state).mode == if final(state).length == 0 { Mode::Type } else { Mode::CopyBlock }
            &&& final(state).length > 0 ==> final(state).bit_reader.remaining() == 0
                || final(state).writer.filled_spec() == final(state).writer.capacity_spec()
        },
{
    unsafe { state.supply_input(ptr, len, start, permission); }
    let previous = state.replace_output(output);
    let next = match state.advance_stored(Mode::CopyBlock) {
        stored_dispatch::StoredAction::Advance(next) => next,
        stored_dispatch::StoredAction::Yield => Mode::CopyBlock,
        _ => { assert(false); Mode::Bad }
    };
    state.publish_dispatch(next, crate::ReturnCode::Ok);
    previous
}

#[verifier::spinoff_prover]
fn resume_state_header<'a>(
    state: &mut State<'a>, ptr: *const u8, len: usize, start: Ghost<nat>,
    permission: Tracked<Option<&'a PointsToSlice<u8>>>,
) -> (result: crate::ReturnCode)
    requires
        old(state).mode == Mode::Stored,
        matches!(old(state).flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
        old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.remaining() == 0,
        old(state).bit_reader.count() < 32, old(state).bit_reader.count() % 8 == 0,
        old(state).writer.valid(),
        crate::reader_input::readable(ptr, len, start@, permission@),
    ensures
        len > 0 ==> final(state).mode != Mode::Stored
            || final(state).bit_reader.count() > old(state).bit_reader.count(),
        final(state).same_non_stored_control_context(old(state)),
        final(state).flags.0 == old(state).flags.0, final(state).writer == old(state).writer,
        final(state).len_table == old(state).len_table, final(state).dist_table == old(state).dist_table,
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.original_input() == crate::reader_input::bytes(len, start@, permission@),
        final(state).bit_reader.consumed() + final(state).bit_reader.remaining() == len,
        final(state).bit_reader.consumed() <= 4,
        final(state).bit_reader.source() == crate::reader_input::bytes(len, start@, permission@)
            .skip(final(state).bit_reader.consumed() as int),
        {
            let source = bits::buffered_bits(old(state).bit_reader.word(), old(state).bit_reader.count())
                + bits::input_bits(crate::reader_input::bytes(len, start@, permission@));
            let after = bits::buffered_bits(final(state).bit_reader.word(), final(state).bit_reader.count())
                + bits::input_bits(final(state).bit_reader.source());
            match crate::stored_start_specs::outcome(source, 0) {
                stored_start::StoredOutcome::NeedInput =>
                    result == crate::ReturnCode::Ok && final(state).mode == Mode::Stored
                    && final(state).length == old(state).length
                    && final(state).error_message == old(state).error_message
                    && final(state).bit_reader.remaining() == 0
                    && final(state).bit_reader.count() < 32 && final(state).bit_reader.count() % 8 == 0
                    && final(state).bit_reader.count() == old(state).bit_reader.count() as int + 8 * len
                    && after == source,
                stored_start::StoredOutcome::InvalidLength =>
                    result == crate::ReturnCode::DataError && final(state).mode == Mode::Bad
                    && final(state).length == old(state).length
                    && final(state).error_message == Some("invalid stored block lengths\0")
                    && final(state).bit_reader.count() == 32 && after == source,
                stored_start::StoredOutcome::Length(length) =>
                    result == crate::ReturnCode::Ok && final(state).mode == Mode::CopyBlock
                    && final(state).length == length && length <= 65535
                    && final(state).error_message == old(state).error_message
                    && final(state).bit_reader.word() == 0 && final(state).bit_reader.count() == 0
                    && bits::input_bits(final(state).bit_reader.source()) == source.skip(32),
            }
        },
{
    let ghost source = bits::buffered_bits(state.bit_reader.word(), state.bit_reader.count())
        + bits::input_bits(crate::reader_input::bytes(len, start@, permission@));
    unsafe { state.supply_input(ptr, len, start, permission); }
    let action = state.advance_stored(Mode::Stored);
    proof { assert(source.skip(0) =~= source); }
    match action {
        stored_dispatch::StoredAction::NeedHeader =>
            state.publish_dispatch(Mode::Stored, crate::ReturnCode::Ok),
        stored_dispatch::StoredAction::InvalidLength => {
            let code = state.bad("invalid stored block lengths\0");
            state.publish_dispatch(Mode::Bad, code)
        }
        stored_dispatch::StoredAction::Advance(next) =>
            state.publish_dispatch(next, crate::ReturnCode::Ok),
        _ => { assert(false); crate::ReturnCode::Ok }
    }
}

#[verifier::spinoff_prover]
fn resume_state_output<'a>(state: &mut State<'a>, output: Writer<'a>) -> (previous: Writer<'a>)
    requires
        old(state).mode == Mode::CopyBlock,
        old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0,
        old(state).writer.valid(), output.valid(),
        old(state).writer.filled_spec() == old(state).writer.capacity_spec(),
    ensures
        previous == old(state).writer, previous.valid(),
        old(state).length > 0 && old(state).bit_reader.remaining() > 0
            && output.filled_spec() < output.capacity_spec()
                ==> final(state).length < old(state).length,
        final(state).same_non_stored_control_context(old(state)),
        final(state).error_message == old(state).error_message,
        final(state).flags.0 == old(state).flags.0,
        final(state).len_table == old(state).len_table, final(state).dist_table == old(state).dist_table,
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.count() == 0,
        final(state).bit_reader.original_input() == old(state).bit_reader.original_input(),
        final(state).writer.valid(),
        final(state).writer.pointer_spec() == output.pointer_spec(),
        final(state).writer.capacity_spec() == output.capacity_spec(),
        final(state).writer.released() == output.released(),
        {
            let copied = vstd::math::min(old(state).length as int,
                vstd::math::min(old(state).bit_reader.remaining() as int,
                    output.capacity_spec() as int - output.filled_spec()));
            &&& final(state).length == old(state).length as int - copied
            &&& final(state).bit_reader.consumed() == old(state).bit_reader.consumed() + copied
            &&& final(state).bit_reader.remaining() == old(state).bit_reader.remaining() as int - copied
            &&& final(state).bit_reader.source() == old(state).bit_reader.source().skip(copied)
            &&& final(state).writer.filled_spec() == output.filled_spec() as int + copied
            &&& final(state).writer.bytes() == output.bytes() + old(state).bit_reader.source().take(copied)
            &&& final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
                == output.contents().skip(final(state).writer.filled_spec() as int)
            &&& final(state).mode == if final(state).length == 0 { Mode::Type } else { Mode::CopyBlock }
            &&& final(state).length > 0 ==> final(state).bit_reader.remaining() == 0
                || final(state).writer.filled_spec() == final(state).writer.capacity_spec()
        },
{
    let previous = state.replace_output(output);
    let next = match state.advance_stored(Mode::CopyBlock) {
        stored_dispatch::StoredAction::Advance(next) => next,
        stored_dispatch::StoredAction::Yield => Mode::CopyBlock,
        _ => { assert(false); Mode::Bad }
    };
    state.publish_dispatch(next, crate::ReturnCode::Ok);
    previous
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (stored-block headers and payloads).
// Models incomplete, invalid, or accepted LEN/NLEN input prefixes and the corresponding internal
// parser states.
spec fn header_prefix_state(
    state: &State<'_>, initial: &State<'_>, header: Seq<u8>, offered: nat, code: crate::ReturnCode,
) -> bool {
    &&& header.len() == 4 && offered <= 4
    &&& state.same_non_stored_control_context(initial)
    &&& state.flags.0 == initial.flags.0 && state.writer == initial.writer
    &&& state.len_table == initial.len_table && state.dist_table == initial.dist_table
    &&& state.bit_reader.cache_valid() && state.bit_reader.clean_cache()
    &&& state.bit_reader.remaining() == 0 && state.bit_reader.source() == Seq::<u8>::empty()
    &&& match crate::stored_start_specs::outcome(bits::input_bits(header.take(offered as int)), 0) {
        stored_start::StoredOutcome::NeedInput =>
            offered < 4 && code == crate::ReturnCode::Ok && state.mode == Mode::Stored
            && state.length == initial.length && state.error_message == initial.error_message
            && state.bit_reader.count() == 8 * offered
            && bits::buffered_bits(state.bit_reader.word(), state.bit_reader.count())
                == bits::input_bits(header.take(offered as int)),
        stored_start::StoredOutcome::InvalidLength =>
            offered == 4 && code == crate::ReturnCode::DataError && state.mode == Mode::Bad
            && state.length == initial.length && state.error_message == Some("invalid stored block lengths\0")
            && state.bit_reader.count() == 32
            && bits::buffered_bits(state.bit_reader.word(), state.bit_reader.count())
                == bits::input_bits(header),
        stored_start::StoredOutcome::Length(length) =>
            offered == 4 && code == crate::ReturnCode::Ok && state.mode == Mode::CopyBlock
            && state.length == length && state.error_message == initial.error_message
            && state.bit_reader.count() == 0 && state.bit_reader.word() == 0,
    }
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (stored-block headers and payloads).
// Internal scheduling measure: counts nonempty input offers. The RFC does not define call
// schedules.
spec fn positive_offers(offers: Seq<u8>) -> nat
    decreases offers.len(),
{
    if offers.len() == 0 { 0 }
    else { positive_offers(offers.drop_last()) + if offers.last() > 0 { 1nat } else { 0nat } }
}

#[verifier::spinoff_prover]
fn resume_header_schedule<'a>(
    state: &mut State<'a>, ptr: *const u8, start: Ghost<nat>,
    permission: Tracked<&'a PointsToSlice<u8>>, offers: &[u8],
) -> (result: (usize, crate::ReturnCode))
    requires
        old(state).mode == Mode::Stored,
        matches!(old(state).flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
        old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0, old(state).bit_reader.remaining() == 0,
        old(state).writer.valid(),
        permission@.matches_range(ptr as *mut u8, start@, 4), permission@.initialized(start@, 4),
    ensures
        header_prefix_state(final(state), old(state), permission@.values(start@, 4), result.0 as nat, result.1),
        offers.len() >= 4 && (forall|i: int| 0 <= i < offers.len() ==> #[trigger] offers@[i] > 0)
            ==> result.0 == 4,
        positive_offers(offers@) >= 4 ==> result.0 == 4,
{
    let ghost initial = *state;
    let ghost header = permission@.values(start@, 4);
    let tracked lender = permission.get();
    let mut offered = 0usize;
    let mut index = 0usize;
    let mut code = crate::ReturnCode::Ok;
    proof {
        state.bit_reader.input_frame();
        assert(state.bit_reader.source() =~= Seq::<u8>::empty());
        assert(bits::input_bits(header.take(0)) =~= Seq::<bool>::empty());
        assert(bits::buffered_bits(state.bit_reader.word(), 0) =~= Seq::<bool>::empty());
    }
    while index < offers.len() && offered < 4
        invariant
            initial == *old(state), header == lender.values(start@, 4),
            lender.matches_range(ptr as *mut u8, start@, 4), lender.initialized(start@, 4),
            matches!(state.flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
            state.writer.valid(), index <= offers.len(),
            header_prefix_state(state, &initial, header, offered as nat, code),
            (forall|i: int| 0 <= i < offers.len() ==> #[trigger] offers@[i] > 0) ==> offered >= index,
            positive_offers(offers@.take(index as int)) <= offered,
        decreases offers.len() - index,
    {
        let amount = core::cmp::min(offers[index] as usize, 4 - offered);
        let ghost before_offered = offered;
        let ghost position = (start@ + offered) as nat;
        vstd::layout::layout_for_type_is_valid::<u8>();
        proof {
            vstd::arithmetic::div_mod::lemma_small_mod(
                ptr.addr() as nat + offered as nat, usize::MAX as nat + 1);
        }
        let next = ptr.wrapping_add(offered);
        proof {
            assert(crate::reader_input::readable(next, amount, position, Some(lender)));
            let chunk = crate::reader_input::bytes(amount, position, Some(lender));
            assert(chunk =~= header.subrange(offered as int, offered as int + amount));
            assert(header.take(offered as int) + chunk =~= header.take(offered as int + amount));
            crate::encoder_symbol_proofs::input_bits_concat(header.take(offered as int), chunk);
            assert(bits::input_bits(header.take(offered as int + amount)).skip(0)
                =~= bits::input_bits(header.take(offered as int + amount)));
        }
        code = resume_state_header(state, next, amount, Ghost(position), Tracked(Some(lender)));
        offered += amount;
        index += 1;
        proof {
            state.bit_reader.input_frame();
            assert(offers@.take(index as int).drop_last() =~= offers@.take(index as int - 1));
            assert(offers@.take(index as int).last() == offers@[index as int - 1]);
            if offered == 4 {
                assert(header.take(offered as int) =~= header);
                assert(bits::input_bits(header).skip(32) =~= Seq::<bool>::empty());
                if matches!(state.mode, Mode::CopyBlock) {
                    assert(bits::input_bits(state.bit_reader.source()).len()
                        == 8 * state.bit_reader.source().len());
                }
            }
            assert(state.bit_reader.source() =~= Seq::<u8>::empty());
            if forall|i: int| 0 <= i < offers.len() ==> #[trigger] offers@[i] > 0 {
                assert(offers@[index as int - 1] > 0);
                assert(offered > before_offered);
            }
        }
    }
    proof {
        if offered < 4 { assert(offers@.take(index as int) =~= offers@); }
    }
    (offered, code)
}

#[verifier::spinoff_prover]
fn resume_payload_schedule<'a>(
    state: &mut State<'a>, ptr: *const u8, start: Ghost<nat>,
    permission: Tracked<&'a PointsToSlice<u8>>, offers: &[u8],
) -> (offered: usize)
    requires
        old(state).mode == Mode::CopyBlock, old(state).length <= 65535,
        old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0, old(state).bit_reader.remaining() == 0,
        old(state).writer.valid(),
        old(state).writer.filled_spec() + old(state).length <= old(state).writer.capacity_spec(),
        permission@.matches_range(ptr as *mut u8, start@, old(state).length as nat),
        permission@.initialized(start@, old(state).length as nat),
    ensures
        offered <= old(state).length, final(state).length == old(state).length - offered,
        positive_offers(offers@) >= old(state).length ==> offered == old(state).length,
        final(state).same_non_stored_control_context(old(state)),
        final(state).error_message == old(state).error_message,
        final(state).flags.0 == old(state).flags.0,
        final(state).len_table == old(state).len_table, final(state).dist_table == old(state).dist_table,
        final(state).mode == if final(state).length == 0 { Mode::Type } else { Mode::CopyBlock },
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.count() == 0, final(state).bit_reader.remaining() == 0,
        final(state).writer.valid(),
        final(state).writer.pointer_spec() == old(state).writer.pointer_spec(),
        final(state).writer.capacity_spec() == old(state).writer.capacity_spec(),
        final(state).writer.released() == old(state).writer.released(),
        final(state).writer.filled_spec() == old(state).writer.filled_spec() + offered,
        final(state).writer.bytes() == old(state).writer.bytes() + permission@.values(start@, offered as nat),
        final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
            == old(state).writer.contents().skip(final(state).writer.filled_spec() as int),
{
    let ghost initial = *state;
    let length = state.length;
    let ghost payload = permission@.values(start@, length as nat);
    let tracked lender = permission.get();
    let mut offered = 0usize;
    let mut index = 0usize;
    proof {
        state.bit_reader.input_frame();
        state.writer.storage_len();
        assert(state.bit_reader.source() =~= Seq::<u8>::empty());
    }
    let next = match state.advance_stored(Mode::CopyBlock) {
        stored_dispatch::StoredAction::Advance(next) => next,
        stored_dispatch::StoredAction::Yield => Mode::CopyBlock,
        _ => { assert(false); Mode::Bad }
    };
    state.publish_dispatch(next, crate::ReturnCode::Ok);
    proof {
        assert(initial.writer.bytes() + payload.take(0) =~= initial.writer.bytes());
        assert(initial.writer.bytes() + initial.bit_reader.source().take(0) =~= initial.writer.bytes());
    }
    while index < offers.len() && offered < length
        invariant
            initial == *old(state), length == initial.length, length <= 65535,
            payload == lender.values(start@, length as nat),
            lender.matches_range(ptr as *mut u8, start@, length as nat),
            lender.initialized(start@, length as nat),
            offered <= length, index <= offers.len(),
            positive_offers(offers@.take(index as int)) <= offered,
            state.same_non_stored_control_context(&initial),
            state.error_message == initial.error_message, state.flags.0 == initial.flags.0,
            state.len_table == initial.len_table, state.dist_table == initial.dist_table,
            state.length == length - offered,
            state.mode == if offered == length { Mode::Type } else { Mode::CopyBlock },
            state.bit_reader.cache_valid(), state.bit_reader.clean_cache(),
            state.bit_reader.count() == 0, state.bit_reader.remaining() == 0,
            state.writer.valid(),
            state.writer.pointer_spec() == initial.writer.pointer_spec(),
            state.writer.capacity_spec() == initial.writer.capacity_spec(),
            state.writer.released() == initial.writer.released(),
            state.writer.filled_spec() == initial.writer.filled_spec() + offered,
            state.writer.bytes() == initial.writer.bytes() + payload.take(offered as int),
            initial.writer.filled_spec() + length <= initial.writer.capacity_spec(),
            initial.writer.contents().len() == initial.writer.capacity_spec(),
            state.writer.contents().skip(state.writer.filled_spec() as int)
                == initial.writer.contents().skip(state.writer.filled_spec() as int),
        decreases offers.len() - index,
    {
        let amount = core::cmp::min(offers[index] as usize, length - offered);
        proof { state.writer.storage_len(); }
        let ghost before_writer = state.writer;
        let ghost position = (start@ + offered) as nat;
        let ghost chunk = crate::reader_input::bytes(amount, position, Some(lender));
        vstd::layout::layout_for_type_is_valid::<u8>();
        proof {
            vstd::arithmetic::div_mod::lemma_small_mod(
                ptr.addr() as nat + offered as nat, usize::MAX as nat + 1);
        }
        let next = ptr.wrapping_add(offered);
        proof {
            assert(crate::reader_input::readable(next, amount, position, Some(lender)));
            assert(chunk =~= payload.subrange(offered as int, offered as int + amount));
            assert(payload.take(offered as int) + chunk =~= payload.take(offered as int + amount));
        }
        unsafe { state.supply_input(next, amount, Ghost(position), Tracked(Some(lender))); }
        let next = match state.advance_stored(Mode::CopyBlock) {
            stored_dispatch::StoredAction::Advance(next) => next,
            stored_dispatch::StoredAction::Yield => Mode::CopyBlock,
            _ => { assert(false); Mode::Bad }
        };
        state.publish_dispatch(next, crate::ReturnCode::Ok);
        proof {
            assert(chunk.take(amount as int) =~= chunk);
            assert(state.writer.bytes() =~= initial.writer.bytes() + payload.take(offered as int + amount));
            assert(state.writer.contents().skip(state.writer.filled_spec() as int)
                =~= before_writer.contents().skip(before_writer.filled_spec() as int).skip(amount as int));
            assert(initial.writer.contents().skip(state.writer.filled_spec() as int)
                =~= initial.writer.contents().skip(before_writer.filled_spec() as int).skip(amount as int));
        }
        offered += amount;
        index += 1;
        proof {
            assert(offers@.take(index as int).drop_last() =~= offers@.take(index as int - 1));
            assert(offers@.take(index as int).last() == offers@[index as int - 1]);
        }
    }
    proof {
        if offered < length { assert(offers@.take(index as int) =~= offers@); }
        assert(payload.take(offered as int) =~= lender.values(start@, offered as nat));
    }
    offered
}

#[verifier::spinoff_prover]
fn decode_body_schedule<'a>(
    state: &mut State<'a>, ptr: *const u8, start: Ghost<nat>,
    permission: Tracked<&'a PointsToSlice<u8>>, payload: Ghost<Seq<u8>>,
    header_offers: &[u8], payload_offers: &[u8],
) -> (copied: usize)
    requires
        old(state).mode == Mode::Stored,
        matches!(old(state).flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
        old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0, old(state).bit_reader.remaining() == 0,
        old(state).writer.valid(),
        old(state).writer.filled_spec() + payload@.len() <= old(state).writer.capacity_spec(),
        permission@.matches_range(ptr as *mut u8, start@, payload@.len() + 4),
        permission@.initialized(start@, payload@.len() + 4),
        crate::stored_block_specs::body(permission@.values(start@, payload@.len() + 4), payload@),
        positive_offers(header_offers@) >= 4,
    ensures
        copied <= payload@.len(), final(state).length == payload@.len() - copied,
        positive_offers(payload_offers@) >= payload@.len() ==> copied == payload@.len(),
        final(state).same_non_stored_control_context(old(state)),
        final(state).error_message == old(state).error_message,
        final(state).flags.0 == old(state).flags.0,
        final(state).len_table == old(state).len_table, final(state).dist_table == old(state).dist_table,
        final(state).mode == if copied == payload@.len() { Mode::Type } else { Mode::CopyBlock },
        final(state).bit_reader.cache_valid(), final(state).bit_reader.clean_cache(),
        final(state).bit_reader.count() == 0, final(state).bit_reader.remaining() == 0,
        final(state).writer.valid(),
        final(state).writer.pointer_spec() == old(state).writer.pointer_spec(),
        final(state).writer.capacity_spec() == old(state).writer.capacity_spec(),
        final(state).writer.released() == old(state).writer.released(),
        final(state).writer.filled_spec() == old(state).writer.filled_spec() + copied,
        final(state).writer.bytes() == old(state).writer.bytes() + payload@.take(copied as int),
        final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
            == old(state).writer.contents().skip(final(state).writer.filled_spec() as int),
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
            == stored_start::StoredOutcome::Length(payload@.len() as usize));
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
    let copied = resume_payload_schedule(
        state, next, Ghost((start@ + 4) as nat), Tracked(lender), payload_offers);
    proof {
        assert(lender.values((start@ + 4) as nat, copied as nat) =~= payload@.take(copied as int));
    }
    copied
}

#[verifier::spinoff_prover]
fn decode_scheduled_frame<'a>(
    state: &mut State<'a>, ptr: *const u8, start: Ghost<nat>,
    permission: Tracked<&'a PointsToSlice<u8>>, frame: Ghost<StoredFrame>,
    header_offers: &[u8], payload_offers: &[u8],
) -> (result: (bool, usize))
    requires
        old(state).mode == Mode::TypeDo, old(state).flags.0 & 1 == 0,
        matches!(old(state).flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
        old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0, old(state).bit_reader.remaining() == 0,
        old(state).writer.valid(),
        old(state).writer.filled_spec() + frame@.payload.len() <= old(state).writer.capacity_spec(),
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
        final(state).writer.pointer_spec() == old(state).writer.pointer_spec(),
        final(state).writer.capacity_spec() == old(state).writer.capacity_spec(),
        final(state).writer.released() == old(state).writer.released(),
        final(state).writer.filled_spec() == old(state).writer.filled_spec() + frame@.payload.len(),
        final(state).writer.bytes() == old(state).writer.bytes() + frame@.payload,
        final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
            == old(state).writer.contents().skip(final(state).writer.filled_spec() as int),
{
    let tracked lender = permission.get();
    let ghost initial = *state;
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
        assert(bits::input_bits(state.bit_reader.source()) =~= header + suffix);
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
        assert(lender.values((start@ + 1) as nat, frame@.body.len()) =~= frame@.body);
    }
    let copied = decode_body_schedule(
        state, body_ptr, Ghost((start@ + 1) as nat), Tracked(lender),
        Ghost(frame@.payload), header_offers, payload_offers);
    proof {
        assert(frame@.payload.take(copied as int) =~= frame@.payload);
        assert(state.same_non_stored_control_context(&initial));
    }
    (last, 5 + copied)
}

#[verifier::spinoff_prover]
fn decode_scheduled_stream<'a>(
    state: &mut State<'a>, ptr: *const u8, start: Ghost<nat>,
    permission: Tracked<&'a PointsToSlice<u8>>, frames: Ghost<Seq<StoredFrame>>,
    header_offers: &[u8], payload_offers: &[u8],
) -> (result: (crate::ReturnCode, usize))
    requires
        old(state).mode == Mode::TypeDo, old(state).flags.0 & 1 == 0, old(state).wrap == 0,
        matches!(old(state).flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
        old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0, old(state).bit_reader.remaining() == 0,
        old(state).writer.valid(),
        old(state).writer.filled_spec() + history::payloads(frames@).len() <= old(state).writer.capacity_spec(),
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
        final(state).writer.pointer_spec() == old(state).writer.pointer_spec(),
        final(state).writer.capacity_spec() == old(state).writer.capacity_spec(),
        final(state).writer.released() == old(state).writer.released(),
        final(state).writer.filled_spec() == old(state).writer.filled_spec() + history::payloads(frames@).len(),
        final(state).writer.bytes() == old(state).writer.bytes() + history::payloads(frames@),
        final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
            == old(state).writer.contents().skip(final(state).writer.filled_spec() as int),
{
    let tracked lender = permission.get();
    let ghost initial = *state;
    let ghost wire = wire_bytes(frames@);
    let ghost todo = frames@;
    let ghost decoded = Seq::<u8>::empty();
    let mut used = 0usize;
    let mut last = false;
    proof {
        state.writer.storage_len();
        assert(wire.skip(0) =~= wire);
        assert(initial.writer.bytes() + decoded =~= initial.writer.bytes());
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
            state.writer.contents().len() == state.writer.capacity_spec(),
            state.writer.bytes().len() == state.writer.filled_spec(),
            state.writer.filled_spec() + history::payloads(todo).len() <= state.writer.capacity_spec(),
            state.writer.pointer_spec() == initial.writer.pointer_spec(),
            state.writer.capacity_spec() == initial.writer.capacity_spec(),
            state.writer.released() == initial.writer.released(),
            state.writer.bytes() == initial.writer.bytes() + decoded,
            initial.writer.bytes().len() == initial.writer.filled_spec(),
            initial.writer.contents().len() == initial.writer.capacity_spec(),
            state.writer.contents().skip(state.writer.filled_spec() as int)
                == initial.writer.contents().skip(state.writer.filled_spec() as int),
        decreases todo.len(),
    {
        let ghost current = todo[0];
        let ghost rest = todo.skip(1);
        let ghost before = *state;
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
        let result = decode_scheduled_frame(
            state, next, Ghost((start@ + used) as nat), Tracked(lender),
            Ghost(current), header_offers, payload_offers);
        last = result.0;
        let ghost before_used = used;
        used += result.1;
        proof {
            state.writer.storage_len();
            let flag = state.flags.0;
            let previous_flag = before.flags.0;
            let initial_flag = initial.flags.0;
            assert(flag & !1u8 == initial_flag & !1u8
                && (last ==> flag == initial_flag | 1) && (!last ==> flag & 1 == 0))
                by (bit_vector)
                requires previous_flag & !1u8 == initial_flag & !1u8,
                    flag == if last { previous_flag | 1 } else { previous_flag & !1u8 };
            assert(wire.skip(used as int) =~= wire.skip(before_used as int).skip(result.1 as int));
            assert(wire_bytes(todo).skip(result.1 as int) =~= wire_bytes(rest));
            assert(wire.skip(used as int) =~= wire_bytes(rest));
            assert(state.writer.contents().skip(state.writer.filled_spec() as int)
                =~= before.writer.contents().skip(before.writer.filled_spec() as int)
                    .skip(current.payload.len() as int));
            assert(initial.writer.contents().skip(state.writer.filled_spec() as int)
                =~= initial.writer.contents().skip(before.writer.filled_spec() as int)
                    .skip(current.payload.len() as int));
            decoded = decoded + current.payload;
            todo = rest;
            assert(state.writer.bytes() =~= initial.writer.bytes() + decoded);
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
    (code, used)
}

fn decode_scheduled_history<'a>(
    state: &mut State<'a>, ptr: *const u8, len: usize, start: Ghost<nat>,
    permission: Tracked<&'a PointsToSlice<u8>>, frames: Ghost<Seq<StoredFrame>>,
    accepted: Ghost<Seq<u8>>, header_offers: &[u8], payload_offers: &[u8],
) -> (result: (crate::ReturnCode, usize))
    requires
        old(state).mode == Mode::TypeDo, old(state).flags.0 & 1 == 0, old(state).wrap == 0,
        matches!(old(state).flush, crate::InflateFlush::NoFlush | crate::InflateFlush::Finish),
        old(state).bit_reader.cache_valid(), old(state).bit_reader.clean_cache(),
        old(state).bit_reader.count() == 0, old(state).bit_reader.remaining() == 0,
        old(state).writer.valid(),
        old(state).writer.filled_spec() + accepted@.len() <= old(state).writer.capacity_spec(),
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
        final(state).writer.pointer_spec() == old(state).writer.pointer_spec(),
        final(state).writer.capacity_spec() == old(state).writer.capacity_spec(),
        final(state).writer.released() == old(state).writer.released(),
        final(state).writer.filled_spec() == old(state).writer.filled_spec() + accepted@.len(),
        final(state).writer.bytes() == old(state).writer.bytes() + accepted@,
        final(state).writer.contents().skip(final(state).writer.filled_spec() as int)
            == old(state).writer.contents().skip(final(state).writer.filled_spec() as int),
{
    proof {
        stream_encoding(frames@);
        assert(accepted@ =~= history::payloads(frames@));
        assert(bits::input_bits(permission@.values(start@, len as nat)) =~= history::wire_bits(frames@));
        bits_injective(permission@.values(start@, len as nat), wire_bytes(frames@));
    }
    decode_scheduled_stream(state, ptr, start, permission, frames, header_offers, payload_offers)
}

}
