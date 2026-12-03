use super::*;
use vstd::raw_ptr::{PointsTo, ptr_mut_write, ptr_mut_read, ptr_mut_ref};

verus! {

#[cfg(target_arch = "x86")]
pub(super) fn construct_and_reclaim_rejected_zlib_header(
    state_ptr: *mut u8, slot: Tracked<vstd::raw_ptr::PointsToRaw>,
    allocation_start: *mut u8, total_allocation_size: usize,
    ptr: *const u8, len: usize, input: Tracked<PointsToSlice<u8>>,
    output_ptr: *mut u8, capacity: usize, output: Tracked<PointsToSlice<u8>>,
    window_ptr: *mut u8, window: Tracked<PointsToSlice<u8>>,
    header: Ghost<(u8, u8)>, error: Ghost<&'static str>,
    retry: bool, crc_fold: Crc32Fold, allocator: crate::allocate::Allocator<'_>,
) -> (result: (Tracked<PointsToSlice<u8>>, Tracked<PointsToSlice<u8>>, Tracked<PointsToSlice<u8>>,
    (crate::ReturnCode, core::ffi::c_ulong, core::ffi::c_ulong,
        crate::c_api::z_checksum, u32, i32, *mut u8, u32, *mut u8),
    Tracked<vstd::raw_ptr::PointsToRaw>, (*mut u8, usize), Option<&'static str>))
    requires
        state_ptr.addr() != 0,
        slot@.is_range(state_ptr.addr() as int, vstd::layout::size_of::<State<'static>>() as int),
        slot@.provenance() == state_ptr@.provenance,
        state_ptr.addr() as nat % vstd::layout::align_of::<State<'static>>() == 0,
        ptr.addr() != 0, output_ptr.addr() != 0, 2 <= len <= u32::MAX,
        input@.matches_range(ptr as *mut u8, 0, len as nat), input@.initialized(0, len as nat),
        input@.values(0, len as nat).take(2) == seq![header@.0, header@.1],
        crate::zlib_header_specs::decode(header@.0 as u64 | (header@.1 as u64) << 8, 15, true)
            == Err(error@),
        capacity <= u32::MAX,
        output@.matches_range(output_ptr, 0, capacity as nat), output@.len() == capacity,
        window@.matches_range(window_ptr, 0, 32832), window@.len() == 32832,
    ensures
        result.0@ == input@,
        result.1@.matches_range(output_ptr, 0, capacity as nat), result.1@.len() == capacity,
        result.1@.view().contents == output@.view().contents,
        result.2@.matches_range(window_ptr, 0, 32832), result.2@.len() == 32832,
        result.2@.initialized(0, 32832),
        result.2@.values(32768, 64) == Seq::new(64, |_: int| 0u8),
        result.3.0 == crate::ReturnCode::DataError,
        result.3.1 == 2, result.3.2 == 0, result.3.3 == 1, result.3.4 == capacity,
        result.3.5 == 16 - crate::zlib_header_specs::consumed(
            header@.0 as u64 | (header@.1 as u64) << 8, true),
        result.3.6.addr() == ptr.addr() + 2, result.3.6@.provenance == ptr@.provenance,
        result.3.7 == len - 2,
        result.3.8 == output_ptr,
        result.4@.is_range(state_ptr.addr() as int, vstd::layout::size_of::<State<'static>>() as int),
        result.4@.provenance() == state_ptr@.provenance,
        result.5 == (allocation_start, total_allocation_size),
        result.6 == Some(if retry { "repeated call with bad state\0" } else { error@ }),
{
    let tracked input_owner = input.get();
    let tracked mut output_owner = output.get();
    let tracked mut window_owner = window.get();
    let ghost released_output;
    let ghost released_window;
    let metadata;
    let recovered_allocation;
    let message;
    let tracked recovered_slot;
    {
        let initial_output = Writer::new(&mut []);
        let writer = unsafe { Writer::new_uninit(output_ptr, capacity, Tracked(&mut output_owner)) };
        vstd::layout::layout_for_type_is_valid::<State>();
        let tracked mut state_owner = slot.get().into_typed::<State>(state_ptr.addr());
        let typed_ptr = state_ptr as *mut State;
        let mut initial_state = State::new_with_crc(&[], initial_output, crc_fold);
        initial_state.allocation_start = allocation_start;
        initial_state.total_allocation_size = total_allocation_size;
        initial_state.window = unsafe {
            Window::from_raw_parts(window_ptr, 32832,
                Tracked(crate::weak_slice::StoragePermission::Borrowed(&mut window_owner)))
        };
        ptr_mut_write(typed_ptr, Tracked(&mut state_owner), initial_state);
        {
            let state = ptr_mut_ref(typed_ptr, Tracked(&mut state_owner));
            state.window.initialize_storage();
            proof { state.window.history_frame(); }
            assert(state.window.contents().skip(32768)
                =~= Seq::new(64, |_: int| vstd::raw_ptr::MemContents::Init(0u8)));
            let configured = state.configure_reset_window(15);
            assert(configured.is_ok());
            let mut total_in = 0;
            let mut total_out = 0;
            let mut msg = core::ptr::null_mut();
            let mut adler = 0;
            let reset = state.reset_keep_fields(&mut total_in, &mut total_out, &mut msg, &mut adler);
            assert(reset == crate::ReturnCode::Ok);
            assert(((4u8 & 252u8) | 4u8) & 1u8 == 0u8) by (bit_vector);
            let mut view = stream::InflateStreamView {
                next_in: ptr as *mut u8, avail_in: len as u32, total_in,
                next_out: output_ptr, avail_out: capacity as u32, total_out,
                msg, state, alloc: allocator, data_type: 0, adler, reserved: 0,
            };
            proof {
                view.state.bit_reader.input_frame();
                assert(view.state.bit_reader.source() =~= Seq::<u8>::empty());
                assert(bits::buffered_bits(view.state.bit_reader.word(), 0) =~= Seq::<bool>::empty());
                assert(seq![0x78u8, 0x01u8].take(0) =~= Seq::<u8>::empty());
                assert(bits::input_bits(Seq::<u8>::empty()) =~= Seq::<bool>::empty());
                assert(5u8 & 1u8 == 1u8) by (bit_vector);
                assert(zlib_header_phase(view, 0));
            }
            let (previous, code) = reject_zlib_header(&mut view, ptr, len, Ghost(0nat),
                Tracked(Some(&input_owner)), writer, header, error);
            let code = if retry {
                let retry_output = view.state.replace_output(previous);
                vstd::layout::layout_for_type_is_valid::<u8>();
                proof {
                    vstd::arithmetic::div_mod::lemma_small_mod(ptr.addr() as nat + 2, usize::MAX as nat + 1);
                    vstd::arithmetic::div_mod::lemma_small_mod(0, core::ffi::c_ulong::MAX as nat + 1);
                }
                let retry_ptr = ptr.wrapping_add(2);
                view.next_in = retry_ptr as *mut u8;
                view.avail_in = (len - 2) as u32;
                let (_retired, code) = retry_bad_zlib_stream(&mut view, retry_ptr, len - 2,
                    Ghost(2nat), Tracked(Some(&input_owner)), retry_output, crate::InflateFlush::Finish);
                let ghost cached = view.state.bit_reader.count();
                assert((cached as i32 | 0i32) == cached as i32) by (bit_vector);
                code
            } else { code };
            metadata = (code, view.total_in, view.total_out, view.adler,
                view.avail_out, view.data_type, view.next_in, view.avail_in, view.next_out);
        }
        let state = ptr_mut_read(typed_ptr, Tracked(&mut state_owner));
        recovered_allocation = (state.allocation_start, state.total_allocation_size);
        message = state.error_message;
        proof {
            recovered_slot = state_owner.into_raw();
            state.writer.storage_len();
            state.writer.release_frame();
            state.window.initialized_storage_frame();
            state.window.release_frame();
            released_output = state.writer;
            released_window = state.window;
        }
    }
    proof {
        assert(has_resolved(released_output));
        assert(has_resolved(released_window));
        assert(output_owner.view().contents == released_output.contents());
        assert(window_owner.view().contents == released_window.contents());
        assert forall|i: int| 0 <= i < 32832 implies
            #[trigger] window_owner.view().contents[i].is_init() by {
            assert(released_window.contents()[i].is_init());
        }
        assert forall|i: int| 0 <= i < 64 implies
            #[trigger] window_owner.values(32768, 64)[i] == 0u8 by {
            assert(released_window.contents().skip(32768)[i]
                == vstd::raw_ptr::MemContents::Init(0u8));
            assert(window_owner.view().contents[32768 + i]
                == vstd::raw_ptr::MemContents::Init(0u8));
        }
        assert(window_owner.values(32768, 64) =~= Seq::new(64, |_: int| 0u8));
    }
    (Tracked(input_owner), Tracked(output_owner), Tracked(window_owner), metadata,
        Tracked(recovered_slot), recovered_allocation, message)
}

#[cfg(target_arch = "x86")]
pub(super) fn construct_and_reclaim_zlib_headers_in_slot(
    state_ptr: *mut u8, slot: Tracked<vstd::raw_ptr::PointsToRaw>,
    allocation_start: *mut u8, total_allocation_size: usize,
    ptr: *const u8, len: usize, input: Tracked<PointsToSlice<u8>>,
    output_ptr: *mut u8, capacity: usize, output: Tracked<PointsToSlice<u8>>,
    window_ptr: *mut u8, window: Tracked<PointsToSlice<u8>>,
    offers: &[u32], frame: Ghost<StoredFrame>, checksum: Ghost<u32>, tail: Ghost<Seq<u8>>,
    crc_fold: Crc32Fold, allocator: crate::allocate::Allocator<'_>,
) -> (result: (Tracked<PointsToSlice<u8>>, Tracked<PointsToSlice<u8>>, Tracked<PointsToSlice<u8>>,
    (crate::ReturnCode, core::ffi::c_ulong, core::ffi::c_ulong,
        crate::c_api::z_checksum, u32, i32, *mut u8, u32, *mut u8),
    Tracked<vstd::raw_ptr::PointsToRaw>, (*mut u8, usize)))
    requires
        state_ptr.addr() != 0,
        slot@.is_range(state_ptr.addr() as int, vstd::layout::size_of::<State<'static>>() as int),
        slot@.provenance() == state_ptr@.provenance,
        state_ptr.addr() as nat % vstd::layout::align_of::<State<'static>>() == 0,
        crate::stored_block_specs::body(frame@.body, frame@.payload), frame@.last,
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
        result.4@.is_range(state_ptr.addr() as int, vstd::layout::size_of::<State<'static>>() as int),
        result.4@.provenance() == state_ptr@.provenance,
        result.5 == (allocation_start, total_allocation_size),
{
    let tracked input_owner = input.get();
    let tracked mut output_owner = output.get();
    let tracked mut window_owner = window.get();
    let ghost released_output;
    let ghost released_window;
    let recovery_metadata;
    let recovered_allocation;
    let tracked recovered_slot;
    {
        let initial_output = Writer::new(&mut []);
        let header_outputs = empty_header_writers(offers.len() + 2);
        let writer = unsafe { Writer::new_uninit(output_ptr, capacity, Tracked(&mut output_owner)) };
        let mut payload_outputs = Vec::new();
        payload_outputs.push(writer);
        let payload_offers = [0u32];
        vstd::layout::layout_for_type_is_valid::<State>();
        let tracked state_owner = slot.get().into_typed::<State>(state_ptr.addr());
        let (state, header_retired, header_unused, payload_retired, payload_unused, metadata, returned_slot)
            = construct_zlib_header_io_schedule_in_slot(
                state_ptr as *mut State, Tracked(state_owner),
                allocation_start, total_allocation_size,
                ptr, len, Tracked(&input_owner), window_ptr, Tracked(&mut window_owner),
                initial_output, offers, header_outputs, &payload_offers, payload_outputs,
                frame, checksum, tail, crc_fold, allocator);
        recovered_allocation = (state.allocation_start, state.total_allocation_size);
        proof {
            recovered_slot = returned_slot.get().into_raw();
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
    (Tracked(input_owner), Tracked(output_owner), Tracked(window_owner), recovery_metadata,
        Tracked(recovered_slot), recovered_allocation)
}

#[cfg(target_arch = "x86")]
#[verifier::spinoff_prover]
fn construct_zlib_header_io_schedule_in_slot<'storage>(
    state_ptr: *mut State<'storage>, slot: Tracked<PointsTo<State<'storage>>>,
    allocation_start: *mut u8, total_allocation_size: usize,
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
        crate::c_api::z_checksum, u32, i32, *mut u8, u32, *mut u8),
    Tracked<PointsTo<State<'storage>>>))
    requires
        slot@.ptr() == state_ptr, slot@.is_uninit(),
        crate::stored_block_specs::body(frame@.body, frame@.payload), frame@.last,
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
        result.6@.ptr() == state_ptr, result.6@.is_uninit(),
        result.0.allocation_start == allocation_start,
        result.0.total_allocation_size == total_allocation_size,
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
    let tracked mut state_owner = slot.get();
    let capacity = initial_output.capacity();
    let output_ptr = initial_output.next_out() as *mut u8;
    let mut initial_state = State::new_with_crc(&[], initial_output, crc_fold);
    initial_state.allocation_start = allocation_start;
    initial_state.total_allocation_size = total_allocation_size;
    initial_state.window = unsafe {
        Window::from_raw_parts(window_ptr, 32832,
            Tracked(crate::weak_slice::StoragePermission::Borrowed(window.get())))
    };
    ptr_mut_write(state_ptr, Tracked(&mut state_owner), initial_state);
    let (header_retired, header_unused, payload_retired, payload_unused, metadata);
    {
        let state = ptr_mut_ref(state_ptr, Tracked(&mut state_owner));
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
        let mut view = stream::InflateStreamView {
            next_in: ptr as *mut u8, avail_in: 0, total_in,
            next_out: output_ptr, avail_out: capacity as u32, total_out,
            msg: message, state, alloc: allocator,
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
        metadata = (completed_code, view.total_in, view.total_out, view.adler,
            view.avail_out, view.data_type, view.next_in, view.avail_in, view.next_out);
    }
    let state = ptr_mut_read(state_ptr, Tracked(&mut state_owner));
    (state, header_retired, header_unused, payload_retired, payload_unused, metadata,
        Tracked(state_owner))
}

}
