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
use state::State;

#[path = "stored_output_schedule_cases.rs"]
mod stored_output_schedule_cases;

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

spec fn header_input_bytes(count: nat) -> nat {
    (4int - count / 8) as nat
}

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

spec fn frame_header_remaining(consumed: nat) -> nat {
    if consumed < 5 { (5 - consumed) as nat } else { 0 }
}

spec fn frame_call_output(consumed: nat, offered: nat, capacity: nat) -> nat {
    let header = frame_header_remaining(consumed);
    if offered < header { 0 } else { vstd::math::min(offered - header, capacity as int) as nat }
}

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
