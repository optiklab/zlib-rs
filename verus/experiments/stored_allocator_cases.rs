use super::{partitioned_recycled_complete_calls, ReclaimedArenaStream};
use super::super::{history, Crc32Fold, State, StoredFrame};
use crate::{allocation_layout::InflateAllocOffsets, bit_specs as bits, InflateFlush, ReturnCode};
use vstd::{prelude::*, raw_slice::PointsToSlice};

#[path = "external-allocator/contracts.rs"]
mod contracts;
use contracts::{AllocatorId, Block, ReleaseAuthority};
use super::super::super::State as EncoderState;

verus! {

struct AllocatedEncoderCopy {
    code: ReturnCode,
    observed: Ghost<Option<EncoderState<'static>>>,
}

#[verifier::spinoff_prover]
fn allocated_encoder_clone<
    R: ReleaseAuthority, A: FnOnce(usize) -> Option<Block<R>>, F: FnOnce(Block<R>),
>(
    allocate: A, free: F, owner: Ghost<AllocatorId>,
    source: &EncoderState<'static>,
    layout: &super::super::super::allocation_layout::DeflateAllocOffsets,
) -> (result: AllocatedEncoderCopy)
    requires
        contracts::allocation_contract(allocate, owner@, layout.total_size),
        contracts::release_contract(free, owner@),
        forall|allocation: Option<Block<R>>|
            #[trigger] call_ensures(allocate, (layout.total_size,), allocation)
                && allocation.is_some() ==> {
                &&& (source.window.pointer_spec().addr() + 2 * source.w_size <= allocation.unwrap().ptr.addr()
                    || allocation.unwrap().ptr.addr() + layout.total_size <= source.window.pointer_spec().addr())
                &&& (source.prev.pointer_spec().addr() + 2 * source.w_size <= allocation.unwrap().ptr.addr()
                    || allocation.unwrap().ptr.addr() + layout.total_size <= source.prev.pointer_spec().addr())
                &&& (source.head.pointer_spec().addr() + 2 * super::super::super::state::HASH_SIZE <= allocation.unwrap().ptr.addr()
                    || allocation.unwrap().ptr.addr() + layout.total_size <= source.head.pointer_spec().addr())
            },
        layout.state_pos == 0,
        vstd::layout::size_of::<EncoderState<'static>>() <= layout.window_pos,
        layout.window_pos + 2 * source.w_size <= layout.prev_pos,
        layout.prev_pos + 2 * source.w_size <= layout.head_pos,
        layout.head_pos + 2 * super::super::super::state::HASH_SIZE <= layout.pending_pos,
        layout.pending_pos + 4 * source.lit_bufsize <= layout.sym_buf_pos,
        layout.sym_buf_pos + 3 * source.lit_bufsize + 63 <= layout.total_size <= isize::MAX,
        layout.window_pos % 64 == 0, layout.prev_pos % 64 == 0,
        layout.head_pos % 64 == 0, layout.pending_pos % 64 == 0,
        layout.sym_buf_pos % 64 == 0,
        64nat % vstd::layout::align_of::<EncoderState<'static>>() == 0,
        1 <= source.w_size <= 32768, 128 <= source.lit_bufsize <= 32768,
        source.window.valid(), source.window.storage_initialized(),
        source.window.capacity_spec() == 2 * source.w_size,
        source.prev.valid(), source.prev.capacity_spec() == source.w_size,
        source.head.valid(),
        source.bit_writer.pending.valid(),
        source.bit_writer.pending.capacity_spec() == 4 * source.lit_bufsize,
        source.sym_buf.valid(), source.sym_buf.capacity_spec() == 3 * source.lit_bufsize,
    ensures
        matches!(result.code, ReturnCode::MemError | ReturnCode::Ok),
        (result.code == ReturnCode::Ok) == result.observed@.is_some(),
        result.observed@.is_some() ==> {
            let observed = result.observed@.unwrap();
            &&& observed.window.contents() == source.window.contents()
            &&& observed.prev.contents() == source.prev.contents()
            &&& observed.head.contents() == source.head.contents()
            &&& observed.bit_writer.pending.contents() == source.bit_writer.pending.contents()
            &&& observed.sym_buf.contents() == source.sym_buf.contents()
            &&& observed.bit_writer.bit_buffer == source.bit_writer.bit_buffer
            &&& observed.bit_writer.bits_valid == source.bit_writer.bits_valid
            &&& observed.bit_writer.bits_used == source.bit_writer.bits_used
            &&& observed.total_allocation_size == layout.total_size
            &&& observed.gzhead.is_none()
            &&& (EncoderState {
                window: source.window, prev: source.prev, head: source.head,
                sym_buf: source.sym_buf, bit_writer: source.bit_writer,
                allocation_start: source.allocation_start,
                total_allocation_size: source.total_allocation_size,
                gzhead: source.gzhead, ..observed
            }) == *source
        },
        (forall|allocation: Option<Block<R>>|
            #[trigger] call_ensures(allocate, (layout.total_size,), allocation)
                ==> allocation.is_some()) ==> result.code == ReturnCode::Ok,
        (forall|allocation: Option<Block<R>>|
            #[trigger] call_ensures(allocate, (layout.total_size,), allocation)
                ==> allocation.is_none()) ==> result.code == ReturnCode::MemError,
{
    match contracts::acquire(allocate, layout.total_size, owner) {
        None => AllocatedEncoderCopy { code: ReturnCode::MemError, observed: Ghost(None) },
        Some(block) => {
            let allocation = core::ptr::NonNull::new(block.ptr).unwrap();
            let copied = super::super::super::partitioned_clone_reclaim(
                source, allocation, layout, block.raw);
            let reclaimed = Block {
                ptr: block.ptr, base: block.base, size: block.size,
                raw: copied.arena, release: block.release,
            };
            contracts::release(free, reclaimed, owner);
            AllocatedEncoderCopy {
                code: ReturnCode::Ok, observed: Ghost(Some(copied.observed@)),
            }
        },
    }
}

#[cfg(target_arch = "x86")]
struct AllocatedLazyOutput {
    output: Tracked<PointsToSlice<u8>>,
    code: ReturnCode,
    written: usize,
    consumed: core::ffi::c_ulong,
}

#[cfg(target_arch = "x86")]
#[verifier::spinoff_prover]
fn allocated_lazy_input_to_output<
    R: ReleaseAuthority, A: FnOnce(usize) -> Option<Block<R>>, F: FnOnce(Block<R>),
>(
    allocate: A, free: F, owner: Ghost<AllocatorId>,
    layout: &super::super::super::allocation_layout::DeflateAllocOffsets,
    input_ptr: *mut u8, input_len: u32, input: Tracked<&PointsToSlice<u8>>,
    output_ptr: *mut u8, output_capacity: u32, output: Tracked<PointsToSlice<u8>>,
    encoder_crc: crate::crc32::Crc32Fold, level: i8,
) -> (result: AllocatedLazyOutput)
    requires
        contracts::allocation_contract(allocate, owner@, layout.total_size),
        contracts::release_contract(free, owner@),
        forall|allocation: Option<Block<R>>|
            #[trigger] call_ensures(allocate, (layout.total_size,), allocation)
                && allocation.is_some() && input_len > 0 ==>
                input_ptr.addr() + input_len <= allocation.unwrap().ptr.addr()
                    || allocation.unwrap().ptr.addr() + layout.total_size <= input_ptr.addr(),
        layout.state_pos == 0,
        vstd::layout::size_of::<EncoderState<'static>>() <= layout.window_pos,
        layout.window_pos + 65536 <= layout.prev_pos,
        layout.prev_pos + 65536 <= layout.head_pos,
        layout.head_pos + 2 * super::super::super::state::HASH_SIZE <= layout.pending_pos,
        layout.pending_pos + 65536 <= layout.sym_buf_pos,
        layout.sym_buf_pos + 49152 + 63 <= layout.total_size <= isize::MAX,
        layout.window_pos % 64 == 0, layout.prev_pos % 64 == 0,
        layout.head_pos % 64 == 0, layout.pending_pos % 64 == 0,
        layout.sym_buf_pos % 64 == 0,
        64nat % vstd::layout::align_of::<EncoderState<'static>>() == 0,
        4 <= level <= 9, input_len <= 16379,
        4 * (input_len as int + 1) + 16 <= output_capacity,
        input_len > 0 ==> input@.matches_range(input_ptr, 0, input_len as nat)
            && input@.initialized(0, input_len as nat),
        output@.matches_range(output_ptr, 0, output_capacity as nat),
    ensures matches!(result.code, ReturnCode::MemError | ReturnCode::StreamEnd),
        result.output@.ptr() == output@.ptr(), result.output@.len() == output@.len(),
        result.code == ReturnCode::MemError ==> result.output@ == output@
            && result.written == 0 && result.consumed == 0,
        result.code == ReturnCode::StreamEnd ==> {
            &&& result.consumed == input_len
            &&& 1 <= result.written <= output_capacity
            &&& result.written <= 4 * (input_len as int + 1) + 16
            &&& result.output@.initialized(0, result.written as nat)
            &&& (forall|i: int| result.written <= i < output@.len() ==>
                #[trigger] result.output@.view().contents[i] == output@.view().contents[i])
            &&& (exists|body: Seq<bool>, original: Seq<u8>|
                #[trigger] crate::payload_history_specs::payload(
                    crate::fixed_tree_specs::literal_lengths(), crate::fixed_tree_specs::distance_lengths(),
                    body, Seq::<u8>::empty(), original)
                && original == if input_len == 0 { Seq::<u8>::empty() }
                    else { input@.values(0, input_len as nat) }
                && bits::input_bits(result.output@.values(0, result.written as nat))
                    == bits::octet_padded(
                        crate::block_header_specs::bits(crate::block_header::BlockType::StaticTrees, true)
                            + body))
        },
        (forall|allocation: Option<Block<R>>|
            #[trigger] call_ensures(allocate, (layout.total_size,), allocation)
                ==> allocation.is_some()) ==> result.code == ReturnCode::StreamEnd,
        (forall|allocation: Option<Block<R>>|
            #[trigger] call_ensures(allocate, (layout.total_size,), allocation)
                ==> allocation.is_none()) ==> result.code == ReturnCode::MemError,
{
    match contracts::acquire(allocate, layout.total_size, owner) {
        None => AllocatedLazyOutput {
            output, code: ReturnCode::MemError, written: 0, consumed: 0,
        },
        Some(block) => {
            let allocation = core::ptr::NonNull::new(block.ptr).unwrap();
            let result = super::super::super::partitioned_lazy_input_to_output(
                allocation, layout, block.raw, input_ptr, input_len, input,
                output_ptr, output_capacity, output, encoder_crc, level);
            let reclaimed = Block {
                ptr: block.ptr, base: block.base, size: block.size,
                raw: result.arena, release: block.release,
            };
            contracts::release(free, reclaimed, owner);
            AllocatedLazyOutput {
                output: result.output, code: ReturnCode::StreamEnd,
                written: result.written, consumed: result.consumed,
            }
        },
    }
}

struct AllocatedStream {
    input: Tracked<PointsToSlice<u8>>,
    output: Tracked<PointsToSlice<u8>>,
    observed: Ghost<Seq<u8>>,
    code: ReturnCode,
    total_in: core::ffi::c_ulong,
    total_out: core::ffi::c_ulong,
    last_written: usize,
    high_water: usize,
}

struct AllocatedEncoderRoundtrip {
    wire: Tracked<PointsToSlice<u8>>,
    output: Tracked<PointsToSlice<u8>>,
    written: usize,
    decoder_total_in: core::ffi::c_ulong,
    decoder_total_out: core::ffi::c_ulong,
    code: ReturnCode,
}

#[verifier::spinoff_prover]
fn allocated_copy_roundtrip<
    R: ReleaseAuthority, A: FnOnce(usize) -> Option<Block<R>>, F: FnOnce(Block<R>),
>(
    allocate: A, free: F, owner: Ghost<AllocatorId>,
    source: &EncoderState<'static>,
    layout: &super::super::super::allocation_layout::DeflateAllocOffsets,
    input_ptr: *mut u8, input_len: u32, input: Tracked<&PointsToSlice<u8>>,
    wire_ptr: *mut u8, wire_capacity: u32, wire: Tracked<PointsToSlice<u8>>,
    output_ptr: *mut u8, output_capacity: usize, output: Tracked<PointsToSlice<u8>>,
    stream_alloc: crate::allocate::Allocator<'_>,
    encoder_crc: Crc32Fold, decoder_crc: Crc32Fold,
) -> (result: AllocatedEncoderRoundtrip)
    requires
        contracts::allocation_contract(allocate, owner@, layout.total_size),
        contracts::release_contract(free, owner@),
        forall|allocation: Option<Block<R>>|
            #[trigger] call_ensures(allocate, (layout.total_size,), allocation)
                && allocation.is_some() ==> {
                &&& (source.window.pointer_spec().addr() + 2 * source.w_size <= allocation.unwrap().ptr.addr()
                    || allocation.unwrap().ptr.addr() + layout.total_size <= source.window.pointer_spec().addr())
                &&& (source.prev.pointer_spec().addr() + 2 * source.w_size <= allocation.unwrap().ptr.addr()
                    || allocation.unwrap().ptr.addr() + layout.total_size <= source.prev.pointer_spec().addr())
                &&& (source.head.pointer_spec().addr() + 2 * super::super::super::state::HASH_SIZE <= allocation.unwrap().ptr.addr()
                    || allocation.unwrap().ptr.addr() + layout.total_size <= source.head.pointer_spec().addr())
                &&& (allocation.unwrap().ptr.addr() + layout.total_size <= wire_ptr.addr()
                    || wire_ptr.addr() + wire_capacity <= allocation.unwrap().ptr.addr())
                &&& (input@.ptr().addr() + input@.len() <= allocation.unwrap().ptr.addr()
                    || allocation.unwrap().ptr.addr() + layout.total_size <= input@.ptr().addr())
            },
        layout.state_pos == 0,
        vstd::layout::size_of::<EncoderState<'static>>() <= layout.window_pos,
        layout.window_pos + 2 * source.w_size <= layout.prev_pos,
        layout.prev_pos + 2 * source.w_size <= layout.head_pos,
        layout.head_pos + 2 * super::super::super::state::HASH_SIZE <= layout.pending_pos,
        layout.pending_pos + 4 * source.lit_bufsize <= layout.sym_buf_pos,
        layout.sym_buf_pos + 3 * source.lit_bufsize + 63 <= layout.total_size <= isize::MAX,
        layout.window_pos % 64 == 0, layout.prev_pos % 64 == 0,
        layout.head_pos % 64 == 0, layout.pending_pos % 64 == 0,
        layout.sym_buf_pos % 64 == 0,
        64nat % vstd::layout::align_of::<EncoderState<'static>>() == 0,
        source.level == 0, source.wrap == 0,
        512 <= source.w_size <= 32768, 128 <= source.lit_bufsize <= 32768,
        source.window.valid(), source.window.storage_initialized(),
        source.window.capacity_spec() == 2 * source.w_size,
        source.prev.valid(), source.prev.capacity_spec() == source.w_size,
        source.head.valid(),
        source.bit_writer.pending.valid(),
        source.bit_writer.pending.capacity_spec() == 4 * source.lit_bufsize,
        source.sym_buf.valid(), source.sym_buf.capacity_spec() == 3 * source.lit_bufsize,
        input_len <= 65535, input_len as int + 5 <= wire_capacity,
        input@.matches_range(input_ptr, 0, input_len as nat),
        input@.initialized(0, input_len as nat),
        wire@.matches_range(wire_ptr, 0, wire_capacity as nat),
        input_ptr.addr() + input_len <= wire_ptr.addr()
            || wire_ptr.addr() + wire_capacity <= input_ptr.addr(),
        input_len as int + 5 <= output_capacity <= u32::MAX,
        output@.matches_range(output_ptr, 0, output_capacity as nat),
        output@.len() == output_capacity,
    ensures
        matches!(result.code, ReturnCode::MemError | ReturnCode::StreamEnd),
        result.wire@.ptr() == wire@.ptr(), result.wire@.len() == wire@.len(),
        result.output@.matches_range(output_ptr, 0, output_capacity as nat),
        result.output@.len() == output_capacity,
        result.code == ReturnCode::MemError ==> {
            &&& result.wire@ == wire@
            &&& result.output@ == output@
            &&& result.written == 0
            &&& result.decoder_total_in == 0
            &&& result.decoder_total_out == 0
        },
        result.code == ReturnCode::StreamEnd ==> {
            &&& result.written == input_len
            &&& result.decoder_total_in == input_len as int + 5
            &&& result.decoder_total_out == input_len
            &&& result.wire@.initialized(0, input_len as nat + 5)
            &&& result.wire@.view().contents.skip(input_len as int + 5)
                == wire@.view().contents.skip(input_len as int + 5)
            &&& result.output@.initialized(0, input_len as nat)
            &&& result.output@.values(0, input_len as nat) == input@.values(0, input_len as nat)
            &&& result.output@.view().contents.skip(input_len as int)
                == output@.view().contents.skip(input_len as int)
        },
        (forall|allocation: Option<Block<R>>|
            #[trigger] call_ensures(allocate, (layout.total_size,), allocation)
                ==> allocation.is_some()) ==> result.code == ReturnCode::StreamEnd,
        (forall|allocation: Option<Block<R>>|
            #[trigger] call_ensures(allocate, (layout.total_size,), allocation)
                ==> allocation.is_none()) ==> result.code == ReturnCode::MemError,
{
    match contracts::acquire(allocate, layout.total_size, owner) {
        None => AllocatedEncoderRoundtrip {
            wire, output, written: 0, decoder_total_in: 0, decoder_total_out: 0,
            code: ReturnCode::MemError,
        },
        Some(block) => {
            let allocation = core::ptr::NonNull::new(block.ptr).unwrap();
            let copy = super::super::super::encoder_copy_state_cases::retain_copy(
                source, allocation, layout, block.raw);
            let result = super::super::super::encoder_copy_state_cases::reset_finish_roundtrip(
                copy, input_ptr, input_len, input, wire_ptr, wire_capacity, wire,
                output_ptr, output_capacity, output, stream_alloc, encoder_crc, decoder_crc);
            let reclaimed = Block {
                ptr: block.ptr, base: block.base, size: block.size,
                raw: result.arena, release: block.release,
            };
            contracts::release(free, reclaimed, owner);
            AllocatedEncoderRoundtrip {
                wire: result.wire, output: result.output, written: result.written,
                decoder_total_in: result.decoder_total_in,
                decoder_total_out: result.decoder_total_out, code: result.code,
            }
        },
    }
}

#[verifier::spinoff_prover]
fn allocated_bounded_encoder_roundtrip<
    R: ReleaseAuthority, A: FnOnce(usize) -> Option<Block<R>>, F: FnOnce(Block<R>),
>(
    allocate: A, free: F, owner: Ghost<AllocatorId>,
    layout: &super::super::super::allocation_layout::DeflateAllocOffsets,
    input_ptr: *mut u8, input_len: u32, input: Tracked<&PointsToSlice<u8>>,
    wire_ptr: *mut u8, wire_capacity: u32, wire: Tracked<PointsToSlice<u8>>,
    output_ptr: *mut u8, output_capacity: usize, output: Tracked<PointsToSlice<u8>>,
    stream_alloc: crate::allocate::Allocator<'_>,
    encoder_crc: crate::crc32::Crc32Fold, decoder_crc: crate::crc32::Crc32Fold,
) -> (result: AllocatedEncoderRoundtrip)
    requires
        contracts::allocation_contract(allocate, owner@, layout.total_size),
        contracts::release_contract(free, owner@),
        forall|allocation: Option<Block<R>>|
            #[trigger] call_ensures(allocate, (layout.total_size,), allocation)
                && allocation.is_some() ==> {
                &&& (allocation.unwrap().ptr.addr() + layout.total_size <= wire_ptr.addr()
                    || wire_ptr.addr() + wire_capacity <= allocation.unwrap().ptr.addr())
                &&& (input@.ptr().addr() + input@.len() <= allocation.unwrap().ptr.addr()
                    || allocation.unwrap().ptr.addr() + layout.total_size <= input@.ptr().addr())
            },
        layout.state_pos == 0,
        vstd::layout::size_of::<super::super::super::State<'static>>() <= layout.window_pos,
        layout.window_pos + 65536 <= layout.prev_pos,
        layout.prev_pos + 65536 <= layout.head_pos,
        layout.head_pos + 2 * super::super::super::state::HASH_SIZE <= layout.pending_pos,
        layout.pending_pos + 65536 <= layout.sym_buf_pos,
        layout.sym_buf_pos + 49152 + 63 <= layout.total_size <= isize::MAX,
        layout.window_pos % 64 == 0, layout.prev_pos % 64 == 0,
        layout.head_pos % 64 == 0, layout.pending_pos % 64 == 0,
        layout.sym_buf_pos % 64 == 0,
        64nat % vstd::layout::align_of::<super::super::super::State<'static>>() == 0,
        input_len <= 65535, input_len as int + 5 <= wire_capacity,
        input@.matches_range(input_ptr, 0, input_len as nat),
        input@.initialized(0, input_len as nat),
        wire@.matches_range(wire_ptr, 0, wire_capacity as nat),
        input_ptr.addr() + input_len <= wire_ptr.addr()
            || wire_ptr.addr() + wire_capacity <= input_ptr.addr(),
        input_len as int + 5 <= output_capacity <= u32::MAX,
        output@.matches_range(output_ptr, 0, output_capacity as nat),
        output@.len() == output_capacity,
    ensures
        matches!(result.code, ReturnCode::MemError | ReturnCode::StreamEnd),
        result.wire@.ptr() == wire@.ptr(), result.wire@.len() == wire@.len(),
        result.output@.matches_range(output_ptr, 0, output_capacity as nat),
        result.output@.len() == output_capacity,
        result.code == ReturnCode::MemError ==> {
            &&& result.wire@ == wire@
            &&& result.output@ == output@
            &&& result.written == 0
            &&& result.decoder_total_in == 0
            &&& result.decoder_total_out == 0
        },
        result.code == ReturnCode::StreamEnd ==> {
            &&& result.written == input_len
            &&& result.decoder_total_in == input_len as int + 5
            &&& result.decoder_total_out == input_len
            &&& result.wire@.initialized(0, input_len as nat + 5)
            &&& result.wire@.view().contents.skip(input_len as int + 5)
                == wire@.view().contents.skip(input_len as int + 5)
            &&& result.output@.initialized(0, input_len as nat)
            &&& result.output@.values(0, input_len as nat) == input@.values(0, input_len as nat)
            &&& result.output@.view().contents.skip(input_len as int)
                == output@.view().contents.skip(input_len as int)
        },
        (forall|allocation: Option<Block<R>>|
            #[trigger] call_ensures(allocate, (layout.total_size,), allocation)
                ==> allocation.is_some()) ==> result.code == ReturnCode::StreamEnd,
        (forall|allocation: Option<Block<R>>|
            #[trigger] call_ensures(allocate, (layout.total_size,), allocation)
                ==> allocation.is_none()) ==> result.code == ReturnCode::MemError,
{
    match contracts::acquire(allocate, layout.total_size, owner) {
        None => AllocatedEncoderRoundtrip {
            wire, output, written: 0, decoder_total_in: 0, decoder_total_out: 0,
            code: ReturnCode::MemError,
        },
        Some(block) => {
            let allocation = core::ptr::NonNull::new(block.ptr).unwrap();
            let result = super::super::super::partitioned_bounded_finish_roundtrip(
                allocation, layout, block.raw, input_ptr, input_len, input,
                wire_ptr, wire_capacity, wire, output_ptr, output_capacity, output,
                stream_alloc, encoder_crc, decoder_crc);
            let reclaimed = Block {
                ptr: block.ptr, base: block.base, size: block.size,
                raw: result.arena, release: block.release,
            };
            contracts::release(free, reclaimed, owner);
            AllocatedEncoderRoundtrip {
                wire: result.wire, output: result.output, written: result.written,
                decoder_total_in: result.decoder_total_in,
                decoder_total_out: result.decoder_total_out, code: result.code,
            }
        },
    }
}

#[verifier::spinoff_prover]
fn allocated_recycled_complete_calls<
    R: ReleaseAuthority, A: FnOnce(usize) -> Option<Block<R>>, F: FnOnce(Block<R>),
>(
    allocate: A, free: F, owner: Ghost<AllocatorId>, layout: &InflateAllocOffsets,
    ptr: *const u8, len: usize, start: Ghost<nat>, permission: Tracked<PointsToSlice<u8>>,
    output_ptr: *mut u8, capacity: usize, output_permission: Tracked<PointsToSlice<u8>>,
    frames: Ghost<Seq<StoredFrame>>, accepted: Ghost<Seq<u8>>, flush: InflateFlush,
    total_in: core::ffi::c_ulong, crc_fold: Crc32Fold,
) -> (result: AllocatedStream)
    requires
        contracts::allocation_contract(allocate, owner@, layout.total_size),
        contracts::release_contract(free, owner@),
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
        matches!(flush, InflateFlush::NoFlush | InflateFlush::Finish),
    ensures
        result.input@ == permission@,
        result.output@.matches_range(output_ptr, 0, capacity as nat),
        result.output@.len() == capacity,
        result.last_written <= result.high_water <= capacity,
        matches!(result.code, ReturnCode::MemError | ReturnCode::StreamEnd),
        result.code == ReturnCode::MemError ==> {
            &&& result.output@ == output_permission@
            &&& result.observed@ == Seq::<u8>::empty()
            &&& result.total_in == total_in
            &&& result.total_out == 0
            &&& result.last_written == 0
            &&& result.high_water == 0
        },
        result.code == ReturnCode::StreamEnd ==> {
            &&& result.observed@ == accepted@
            &&& result.last_written <= accepted@.len()
            &&& result.output@.initialized(0, result.last_written as nat)
            &&& result.output@.values(0, result.last_written as nat)
                == accepted@.skip(accepted@.len() as int - result.last_written as int)
            &&& result.output@.view().contents.skip(result.high_water as int)
                == output_permission@.view().contents.skip(result.high_water as int)
            &&& result.total_in as nat == (total_in as nat + len as nat) % (core::ffi::c_ulong::MAX as nat + 1)
            &&& result.total_out as nat ==
                (accepted@.len() % (usize::MAX as nat + 1)) % (core::ffi::c_ulong::MAX as nat + 1)
        },
        (forall|allocation: Option<Block<R>>|
            #[trigger] call_ensures(allocate, (layout.total_size,), allocation)
                ==> allocation.is_some()) ==> result.code == ReturnCode::StreamEnd,
        (forall|allocation: Option<Block<R>>|
            #[trigger] call_ensures(allocate, (layout.total_size,), allocation)
                ==> allocation.is_none()) ==> result.code == ReturnCode::MemError,
{
    match contracts::acquire(allocate, layout.total_size, owner) {
        None => AllocatedStream {
            input: permission, output: output_permission, observed: Ghost(Seq::empty()),
            code: ReturnCode::MemError, total_in, total_out: 0, last_written: 0, high_water: 0,
        },
        Some(block) => {
            let result: ReclaimedArenaStream = partitioned_recycled_complete_calls(
                block.ptr, layout, block.raw, ptr, len, start, permission,
                output_ptr, capacity, output_permission, frames, accepted, flush, total_in, crc_fold);
            let reclaimed = Block {
                ptr: block.ptr, base: block.base, size: block.size,
                raw: result.arena, release: block.release,
            };
            contracts::release(free, reclaimed, owner);
            AllocatedStream {
                input: result.input, output: result.output, observed: result.observed,
                code: result.code, total_in: result.total_in, total_out: result.total_out,
                last_written: result.last_written, high_water: result.high_water,
            }
        },
    }
}

}
