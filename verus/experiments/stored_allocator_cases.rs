use super::{partitioned_recycled_complete_calls, ReclaimedArenaStream};
use super::super::{history, Crc32Fold, State, StoredFrame};
use crate::{allocation_layout::InflateAllocOffsets, bit_specs as bits, InflateFlush, ReturnCode};
use vstd::{prelude::*, raw_slice::PointsToSlice};

#[path = "external-allocator/contracts.rs"]
mod contracts;
use contracts::{AllocatorId, Block, ReleaseAuthority};

verus! {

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
