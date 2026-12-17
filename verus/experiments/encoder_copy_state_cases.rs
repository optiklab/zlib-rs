use super::{
    allocation_layout, allocation_partition, state, ReclaimedEncoderCopy,
    ReclaimedEncoderRoundtrip, State,
};
use crate::weak_slice::StoragePermission;
use vstd::{prelude::*, raw_ptr::*, raw_slice::PointsToSlice};

verus! {

pub(super) struct LiveEncoderCopy {
    ptr: *mut State<'static>,
    slot: Tracked<PointsTo<State<'static>>>,
    padding: Tracked<PointsToRaw>,
    frame: Ghost<allocation_partition::PartitionPermission<State<'static>>>,
}

impl LiveEncoderCopy {
    // RFC mapping: DEFLATE (RFC 1951), section 3.2 (block processing). No RFC state-cloning or
    // allocation-layout requirement.
    // Internal owner invariant: initialized encoder state and its owned buffers match the
    // allocation partition and release padding.
    pub(super) closed spec fn valid(&self) -> bool {
        self.slot@.ptr() == self.ptr && self.slot@.is_init() && {
            let value = self.slot@.value();
            &&& value.window.valid() && value.window.owns_storage()
            &&& value.window.storage_initialized()
            &&& value.prev.valid() && value.prev.owns_storage()
            &&& value.head.valid() && value.head.owns_storage()
            &&& value.bit_writer.pending.valid() && value.bit_writer.pending.owns_storage()
            &&& value.sym_buf.valid() && value.sym_buf.owns_storage()
            &&& self.frame@.state.ptr() == self.ptr
            &&& self.frame@.window.ptr() == value.window.pointer_spec()
            &&& self.frame@.window.len() == value.window.capacity_spec()
            &&& self.frame@.prev.ptr() == value.prev.pointer_spec()
            &&& self.frame@.prev.len() == value.prev.capacity_spec()
            &&& self.frame@.head.ptr() == value.head.pointer_spec() as *mut u16
            &&& self.frame@.head.len() == state::HASH_SIZE
            &&& self.frame@.pending.ptr() == value.bit_writer.pending.pointer_spec()
            &&& self.frame@.pending.len() == value.bit_writer.pending.capacity_spec()
            &&& self.frame@.symbols.ptr() == value.sym_buf.pointer_spec()
            &&& self.frame@.symbols.len() == value.sym_buf.capacity_spec()
            &&& self.frame@.padding == self.padding@
            &&& self.frame@.covers(value.allocation_start.as_ptr(), value.total_allocation_size)
        }
    }

    // RFC mapping: DEFLATE (RFC 1951), section 3.2 (block processing). No RFC state-cloning or
    // allocation-layout requirement.
    // Internal model of the initialized encoder state stored in the owned slot.
    pub(super) closed spec fn value(&self) -> State<'static> {
        self.slot@.value()
    }

    // RFC mapping: DEFLATE (RFC 1951), section 3.2 (block processing). No RFC state-cloning or
    // allocation-layout requirement.
    // Internal model of the owned encoder-state address.
    pub(super) closed spec fn pointer(&self) -> *mut State<'static> {
        self.ptr
    }
}

#[verifier::spinoff_prover]
pub(super) fn retain_copy(
    source: &State<'static>,
    allocation: core::ptr::NonNull<u8>, layout: &allocation_layout::DeflateAllocOffsets,
    arena: Tracked<PointsToRaw>,
) -> (result: LiveEncoderCopy)
    requires
        allocation.as_ptr().addr() != 0,
        allocation.as_ptr().addr() + layout.total_size <= usize::MAX,
        arena@.is_range(allocation.as_ptr().addr() as int, layout.total_size as int),
        arena@.provenance() == allocation.as_ptr()@.provenance,
        layout.state_pos == 0,
        vstd::layout::size_of::<State<'static>>() <= layout.window_pos,
        layout.window_pos + 2 * source.w_size <= layout.prev_pos,
        layout.prev_pos + 2 * source.w_size <= layout.head_pos,
        layout.head_pos + 2 * state::HASH_SIZE <= layout.pending_pos,
        layout.pending_pos + 4 * source.lit_bufsize <= layout.sym_buf_pos,
        layout.sym_buf_pos + 3 * source.lit_bufsize + 63 <= layout.total_size <= isize::MAX,
        layout.window_pos % 64 == 0, layout.prev_pos % 64 == 0,
        layout.head_pos % 64 == 0, layout.pending_pos % 64 == 0,
        layout.sym_buf_pos % 64 == 0,
        64nat % vstd::layout::align_of::<State<'static>>() == 0,
        1 <= source.w_size <= 32768, 128 <= source.lit_bufsize <= 32768,
        source.window.valid(), source.window.storage_initialized(),
        source.window.capacity_spec() == 2 * source.w_size,
        source.prev.valid(), source.prev.capacity_spec() == source.w_size,
        source.head.valid(),
        source.bit_writer.pending.valid(),
        source.bit_writer.pending.capacity_spec() == 4 * source.lit_bufsize,
        source.sym_buf.valid(), source.sym_buf.capacity_spec() == 3 * source.lit_bufsize,
        source.window.pointer_spec().addr() + 2 * source.w_size <= allocation.as_ptr().addr()
            || allocation.as_ptr().addr() + layout.total_size <= source.window.pointer_spec().addr(),
        source.prev.pointer_spec().addr() + 2 * source.w_size <= allocation.as_ptr().addr()
            || allocation.as_ptr().addr() + layout.total_size <= source.prev.pointer_spec().addr(),
        source.head.pointer_spec().addr() + 2 * state::HASH_SIZE <= allocation.as_ptr().addr()
            || allocation.as_ptr().addr() + layout.total_size <= source.head.pointer_spec().addr(),
    ensures
        result.valid(),
        result.value().allocation_start == allocation,
        result.value().total_allocation_size == layout.total_size,
        result.value().window.capacity_spec() == 2 * source.w_size,
        result.value().bit_writer.pending.capacity_spec() == 4 * source.lit_bufsize,
        allocation.as_ptr().addr() <= result.value().window.pointer_spec().addr(),
        result.value().window.pointer_spec().addr() + result.value().window.capacity_spec()
            <= allocation.as_ptr().addr() + layout.total_size,
        result.value().window.contents() == source.window.contents(),
        result.value().prev.contents() == source.prev.contents(),
        result.value().head.contents() == source.head.contents(),
        result.value().bit_writer.pending.contents() == source.bit_writer.pending.contents(),
        result.value().sym_buf.contents() == source.sym_buf.contents(),
        result.value().bit_writer.bit_buffer == source.bit_writer.bit_buffer,
        result.value().bit_writer.bits_valid == source.bit_writer.bits_valid,
        result.value().bit_writer.bits_used == source.bit_writer.bits_used,
        result.value().gzhead.is_none(),
        (State {
            window: source.window, prev: source.prev, head: source.head,
            sym_buf: source.sym_buf, bit_writer: source.bit_writer,
            allocation_start: source.allocation_start,
            total_allocation_size: source.total_allocation_size,
            gzhead: source.gzhead, ..result.value()
        }) == *source,
{
    let parts = unsafe {
        allocation_partition::partition::<State<'static>>(
            allocation.as_ptr(), layout, source.w_size, source.lit_bufsize, arena)
    };
    let tracked mut owners = parts.permission.get();
    let ghost frame = owners;
    let window = unsafe { source.window.clone_to(
        parts.window, Tracked(StoragePermission::Owned(owners.window))) };
    let prev = unsafe { source.prev.clone_to(
        parts.prev, Tracked(StoragePermission::Owned(owners.prev))) };
    let head = unsafe { source.head.clone_to(
        parts.head, Tracked(StoragePermission::Owned(owners.head))) };
    let pending = unsafe { source.bit_writer.pending.clone_to(
        parts.pending, Tracked(StoragePermission::Owned(owners.pending))) };
    let sym_buf = unsafe { source.sym_buf.clone_to(
        parts.symbols, Tracked(StoragePermission::Owned(owners.symbols))) };
    let copied = source.clone_with_storage(state::StateStorage {
        window, prev, head, pending, sym_buf,
        allocation_start: allocation, total_allocation_size: layout.total_size,
    });
    unsafe { allocation_partition::write_state(parts.state, copied, Tracked(&mut owners.state)); }
    LiveEncoderCopy {
        ptr: parts.state, slot: Tracked(owners.state),
        padding: Tracked(owners.padding), frame: Ghost(frame),
    }
}

#[verifier::spinoff_prover]
pub(super) fn reset_copy(
    copy: &mut LiveEncoderCopy,
    alloc: crate::allocate::Allocator<'_>,
    initial_crc: &crate::crc32::Crc32Fold,
) -> (code: crate::ReturnCode)
    requires
        old(copy).valid(),
        old(copy).value().level == 0, old(copy).value().wrap == 0,
        512 <= old(copy).value().w_size <= 32768,
        old(copy).value().window.capacity_spec() == 2 * old(copy).value().w_size,
        old(copy).value().bit_writer.pending.capacity_spec() > 5,
    ensures
        code == crate::ReturnCode::Ok,
        final(copy).valid(), final(copy).pointer() == old(copy).pointer(),
        final(copy).value().allocation_start == old(copy).value().allocation_start,
        final(copy).value().total_allocation_size == old(copy).value().total_allocation_size,
        final(copy).value().level == old(copy).value().level,
        final(copy).value().wrap == old(copy).value().wrap,
        final(copy).value().w_size == old(copy).value().w_size,
        final(copy).value().window.pointer_spec() == old(copy).value().window.pointer_spec(),
        final(copy).value().window.capacity_spec() == old(copy).value().window.capacity_spec(),
        final(copy).value().bit_writer.pending.capacity_spec()
            == old(copy).value().bit_writer.pending.capacity_spec(),
        final(copy).value().raw_stored_stream_valid(),
        final(copy).value().status == state::Status::Init,
        final(copy).value().strstart == 0, final(copy).value().block_start == 0,
        final(copy).value().bit_writer.pending.pending_spec() == 0,
        final(copy).value().block_initialized(),
        final(copy).value().window.contents() == old(copy).value().window.contents(),
        final(copy).value().prev.contents() == old(copy).value().prev.contents(),
{
    let state = ptr_mut_ref(copy.ptr, Tracked(copy.slot.borrow_mut()));
    let mut stream = super::stream::DeflateStreamView {
        next_in: core::ptr::null_mut(), avail_in: 0, total_in: 0,
        next_out: core::ptr::null_mut(), avail_out: 0, total_out: 0,
        msg: core::ptr::null(), state, alloc,
        data_type: 2, adler: 1, reserved: 0,
    };
    let code = stream.reset_keep_with_crc(initial_crc);
    if matches!(code, crate::ReturnCode::Ok) {
        stream.state.initialize_match_state();
    }
    code
}

#[verifier::spinoff_prover]
pub(super) fn reset_finish_roundtrip(
    mut copy: LiveEncoderCopy,
    input_ptr: *mut u8, input_len: u32, input: Tracked<&PointsToSlice<u8>>,
    wire_ptr: *mut u8, wire_capacity: u32, wire: Tracked<PointsToSlice<u8>>,
    output_ptr: *mut u8, output_capacity: usize, output: Tracked<PointsToSlice<u8>>,
    alloc: crate::allocate::Allocator<'_>,
    encoder_crc: crate::crc32::Crc32Fold, decoder_crc: crate::crc32::Crc32Fold,
) -> (result: ReclaimedEncoderRoundtrip)
    requires
        copy.valid(), copy.value().level == 0, copy.value().wrap == 0,
        512 <= copy.value().w_size <= 32768,
        copy.value().window.capacity_spec() == 2 * copy.value().w_size,
        copy.value().bit_writer.pending.capacity_spec() > 5,
        input_len <= 65535, input_len as int + 5 <= wire_capacity,
        input@.matches_range(input_ptr, 0, input_len as nat),
        input@.initialized(0, input_len as nat),
        wire@.matches_range(wire_ptr, 0, wire_capacity as nat),
        copy.value().window.pointer_spec().addr() + copy.value().window.capacity_spec() <= wire_ptr.addr()
            || wire_ptr.addr() + wire_capacity <= copy.value().window.pointer_spec().addr(),
        input_ptr.addr() + input_len <= wire_ptr.addr()
            || wire_ptr.addr() + wire_capacity <= input_ptr.addr(),
        input@.ptr().addr() + input@.len() <= copy.value().window.pointer_spec().addr()
            || copy.value().window.pointer_spec().addr() + copy.value().window.capacity_spec()
                <= input@.ptr().addr(),
        input_len as int + 5 <= output_capacity <= u32::MAX,
        output@.matches_range(output_ptr, 0, output_capacity as nat),
        output@.len() == output_capacity,
    ensures
        result.arena@.is_range(copy.value().allocation_start.as_ptr().addr() as int,
            copy.value().total_allocation_size as int),
        result.arena@.provenance() == copy.value().allocation_start.as_ptr()@.provenance,
        result.code == crate::ReturnCode::StreamEnd,
        result.written == input_len,
        result.decoder_total_in == input_len as int + 5,
        result.decoder_total_out == input_len,
        result.wire@.ptr() == wire@.ptr(), result.wire@.len() == wire@.len(),
        result.wire@.initialized(0, input_len as nat + 5),
        result.wire@.view().contents.skip(input_len as int + 5)
            == wire@.view().contents.skip(input_len as int + 5),
        result.output@.matches_range(output_ptr, 0, output_capacity as nat),
        result.output@.len() == output_capacity,
        result.output@.initialized(0, input_len as nat),
        result.output@.values(0, input_len as nat) == input@.values(0, input_len as nat),
        result.output@.view().contents.skip(input_len as int)
            == output@.view().contents.skip(input_len as int),
{
    let _ = reset_copy(&mut copy, alloc, &encoder_crc);
    let result;
    {
        let state = ptr_mut_ref(copy.ptr, Tracked(copy.slot.borrow_mut()));
        let mut stream = super::stream::DeflateStreamView {
            next_in: input_ptr, avail_in: input_len, total_in: 0,
            next_out: wire_ptr, avail_out: wire_capacity, total_out: 0,
            msg: core::ptr::null(), state, alloc,
            data_type: 2, adler: 1, reserved: 0,
        };
        result = super::stored_decoder_state_cases::bounded_finish_roundtrip(
            &mut stream, input, wire, output_ptr, output_capacity, output, decoder_crc);
    }
    let retired = retire_copy(copy);
    ReclaimedEncoderRoundtrip {
        arena: retired.arena, wire: result.0, output: result.1, written: result.2,
        decoder_total_in: result.3, decoder_total_out: result.4, code: result.5,
    }
}

#[verifier::spinoff_prover]
pub(super) fn reset_then_retire(
    mut copy: LiveEncoderCopy, repetitions: usize,
    alloc: crate::allocate::Allocator<'_>,
    initial_crc: &crate::crc32::Crc32Fold,
) -> (result: ReclaimedEncoderCopy)
    requires
        copy.valid(),
        copy.value().level == 0, copy.value().wrap == 0,
        512 <= copy.value().w_size <= 32768,
        copy.value().window.capacity_spec() == 2 * copy.value().w_size,
        copy.value().bit_writer.pending.capacity_spec() > 5,
    ensures
        result.arena@.is_range(copy.value().allocation_start.as_ptr().addr() as int,
            copy.value().total_allocation_size as int),
        result.arena@.provenance() == copy.value().allocation_start.as_ptr()@.provenance,
        result.observed@.window.contents() == copy.value().window.contents(),
        result.observed@.prev.contents() == copy.value().prev.contents(),
        repetitions == 0 ==> result.observed@ == copy.value(),
        repetitions > 0 ==> {
            &&& result.observed@.raw_stored_stream_valid()
            &&& result.observed@.status == state::Status::Init
            &&& result.observed@.strstart == 0 && result.observed@.block_start == 0
            &&& result.observed@.bit_writer.pending.pending_spec() == 0
            &&& result.observed@.block_initialized()
        },
{
    let ghost initial = copy.value();
    let mut index = 0;
    while index < repetitions
        invariant
            index <= repetitions, copy.valid(),
            copy.value().level == 0, copy.value().wrap == 0,
            512 <= copy.value().w_size <= 32768,
            copy.value().window.capacity_spec() == 2 * copy.value().w_size,
            copy.value().bit_writer.pending.capacity_spec() > 5,
            copy.value().allocation_start == initial.allocation_start,
            copy.value().total_allocation_size == initial.total_allocation_size,
            copy.value().window.contents() == initial.window.contents(),
            copy.value().prev.contents() == initial.prev.contents(),
            index == 0 ==> copy.value() == initial,
            index > 0 ==> {
                &&& copy.value().raw_stored_stream_valid()
                &&& copy.value().status == state::Status::Init
                &&& copy.value().strstart == 0 && copy.value().block_start == 0
                &&& copy.value().bit_writer.pending.pending_spec() == 0
                &&& copy.value().block_initialized()
            },
        decreases repetitions - index,
    {
        let _ = reset_copy(&mut copy, alloc, initial_crc);
        index += 1;
    }
    retire_copy(copy)
}

#[verifier::spinoff_prover]
pub(super) fn retire_copy(copy: LiveEncoderCopy) -> (result: ReclaimedEncoderCopy)
    requires copy.valid(),
    ensures
        result.observed@ == copy.value(),
        result.arena@.is_range(copy.value().allocation_start.as_ptr().addr() as int,
            copy.value().total_allocation_size as int),
        result.arena@.provenance() == copy.value().allocation_start.as_ptr()@.provenance,
{
    let tracked mut slot = copy.slot.get();
    let copied = ptr_mut_read(copy.ptr, Tracked(&mut slot));
    let ghost observed = copied;
    let original_base = copied.allocation_start;
    let original_size = copied.total_allocation_size;
    let mut returned_window = Tracked(None);
    let mut returned_prev = Tracked(None);
    let mut returned_head = Tracked(None);
    let mut returned_pending = Tracked(None);
    let mut returned_symbols = Tracked(None);
    let _ = copied.window.into_owned_raw_parts(&mut returned_window);
    let _ = copied.prev.into_owned_raw_parts(&mut returned_prev);
    let _ = copied.head.into_owned_raw_parts(&mut returned_head);
    let _ = copied.bit_writer.pending.into_owned_raw_parts(&mut returned_pending);
    let _ = copied.sym_buf.into_owned_raw_parts(&mut returned_symbols);
    let tracked mut owners = allocation_partition::PartitionPermission {
        state: slot,
        window: match returned_window.get() {
            Some(permission) => permission, None => proof_from_false(),
        },
        prev: match returned_prev.get() {
            Some(permission) => permission, None => proof_from_false(),
        },
        head: match returned_head.get() {
            Some(permission) => permission, None => proof_from_false(),
        },
        pending: match returned_pending.get() {
            Some(permission) => permission, None => proof_from_false(),
        },
        symbols: match returned_symbols.get() {
            Some(permission) => permission, None => proof_from_false(),
        },
        padding: copy.padding.get(),
    };
    proof {
        owners.window.leak_contents();
        owners.prev.leak_contents();
        owners.head.leak_contents();
        owners.pending.leak_contents();
        owners.symbols.leak_contents();
    }
    ReclaimedEncoderCopy {
        arena: Tracked(owners.reclaim(original_base.as_ptr(), original_size)),
        observed: Ghost(observed),
    }
}

}
