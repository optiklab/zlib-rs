use crate::{
    bit_writer_owned::BitWriter, encoder_window_owned::Window, pending_owned::Pending, hash_chain, hash_head,
    hash_value, static_tree_desc::StaticTreeDesc, symbol_buffer_owned::SymBuf, tree_desc::TreeDesc,
    tree_parameters::{BL_CODES, D_CODES, HEAP_SIZE, MIN_LOOKAHEAD, STD_MAX_MATCH, STD_MIN_MATCH},
};
use vstd::{prelude::*, raw_slice::PointsToSlice};
use crate::{hash_batch, hash_input, hash_insert, hash_roll_batch};
#[cfg(target_arch = "x86")]
use crate::hash_slide;

#[cfg(target_arch = "x86")]
#[path = "../../zlib-rs/src/deflate/slide_hash.rs"]
mod slide_hash;

#[path = "../../zlib-rs/src/deflate/hash_calc.rs"]
mod hash_calc;

#[path = "../../zlib-rs/src/deflate/level_config.rs"]
mod level_config;

#[path = "../../zlib-rs/src/deflate/allocation_layout.rs"]
mod allocation_layout;

#[path = "../../zlib-rs/src/deflate/allocation_partition.rs"]
mod allocation_partition;

#[path = "../../zlib-rs/src/deflate/state.rs"]
mod state;

verus! {

// Only the unchanged value is modeled; no checksum or SIMD operation is specified.
#[verifier::external_type_specification]
#[verifier::external_body]
pub(crate) struct ExCrc32Fold(crate::crc32::Crc32Fold);

fn direct_header_to_output(
    state: &mut state::State<'_>, length: u16, last: bool,
    next: &mut *mut u8, total: &mut core::ffi::c_ulong,
    available: &mut core::ffi::c_uint, start: Ghost<nat>,
    permission: Tracked<&mut PointsToSlice<u8>>,
) -> (copied: usize)
    requires old(state).bit_writer.valid(),
        old(state).bit_writer.bits_valid == 0,
        old(state).bit_writer.pending.pending_spec() == 0,
        old(state).bit_writer.pending.out_spec() as int + 5
            <= old(state).bit_writer.pending.capacity_spec(),
        5 <= *old(available), *old(total) <= core::ffi::c_ulong::MAX - 5,
        start@ <= permission@.len(),
        permission@.matches_range(*old(next), start@, *old(available) as nat),
    ensures copied == 5,
        final(state).same_non_writer_state(old(state)),
        final(state).bit_writer.valid(), final(state).bit_writer.bits_valid == 0,
        final(state).bit_writer.pending.pending_spec() == 0,
        *final(total) == *old(total) + 5,
        *final(available) == *old(available) - 5,
        (*final(next)).addr() == ((*old(next)).addr() as int + 5) % (usize::MAX as int + 1),
        (*final(next))@.provenance == (*old(next))@.provenance,
        mut_ref_future(permission@).ptr() == permission@.ptr(),
        mut_ref_future(permission@).len() == permission@.len(),
        mut_ref_future(permission@).initialized(start@, 5),
        exists|wire: Seq<u8>| #[trigger] crate::stored_block_specs::direct_header(
                wire, Seq::<bool>::empty(), last, length as nat)
            && wire.len() == 5
            && crate::bit_specs::input_bits(mut_ref_future(permission@).values(start@, 5))
                == crate::bit_specs::input_bits(wire),
        forall|i: int| 0 <= i < permission@.len() && !(start@ <= i < start@ + 5) ==>
            #[trigger] mut_ref_future(permission@).view().contents[i]
                == permission@.view().contents[i],
{
    proof {
        state.bit_writer.pending.release_frame();
        assert(state.bit_writer.pending.bytes() =~= Seq::<u8>::empty());
        assert(crate::bit_specs::buffered_bits(
            state.bit_writer.bit_buffer, state.bit_writer.bits_valid) =~= Seq::<bool>::empty());
    }
    state.emit_stored_direct_header(length, last);
    let ghost wire = choose|wire: Seq<u8>|
        #[trigger] crate::stored_block_specs::direct_header(
            wire, Seq::<bool>::empty(), last, length as nat)
            && state.bit_writer.pending.bytes() == Seq::<u8>::empty() + wire;
    proof {
        state.bit_writer.pending.release_frame();
        assert(wire.len() == 5);
        assert(state.bit_writer.stream_bits() =~= crate::bit_specs::input_bits(wire));
    }
    let copied = unsafe { state.flush_to_raw_output(next, total, available, start, permission) };
    proof {
        state.bit_writer.pending.release_frame();
        assert(state.bit_writer.pending.bytes() =~= Seq::<u8>::empty());
        assert(state.bit_writer.stream_bits() =~= Seq::<bool>::empty());
    }
    copied
}

}
