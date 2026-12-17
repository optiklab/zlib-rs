use crate::window_owned::Window;
use crate::writer_owned::Writer;
use crate::weak_slice::StoragePermission;
use crate::{
    bit_specs as frame_bits, encoder_dynamic_stream_specs as dynamic_model,
    encoder_header_stream_specs as header, encoder_history_specs as token_history,
    encoder_match_word_specs as words, encoder_payload_specs as payload,
    encoder_symbol_specs as frame_records, encoder_tree_cursor_specs as cursor,
    encoder_tree_run_specs as runs, encoder_tree_specs as tree, payload_history_specs as decoded,
};
use core::mem::MaybeUninit;
use vstd::prelude::*;
use vstd::raw_ptr::*;
use vstd::raw_slice::*;
use vstd::std_specs::maybe_uninit::MaybeUninitAdditionalSpecFns;

verus! {

struct PersistentEncoderWindow {
    window: crate::encoder_window_owned::Window<'static>,
    release: Tracked<Dealloc>,
}

impl PersistentEncoderWindow {
    // RFC mapping: DEFLATE (RFC 1951), sections 3.1.1, 3.2.3, and 3.2.5 (packed output, history,
    // and symbols).
    // Internal encoder-window owner invariant: initialized storage matches its deallocation
    // authority.
    closed spec fn valid(&self) -> bool {
        self.window.valid() && self.window.owns_storage() && self.window.storage_initialized()
            && self.release@.addr() == self.window.pointer_spec().addr()
            && self.release@.size() == self.window.capacity_spec()
            && self.release@.align() == 1
            && self.release@.provenance() == self.window.pointer_spec()@.provenance
    }
}

fn persistent_window_allocate(input: &[u8], bits: usize) -> (result: Option<PersistentEncoderWindow>)
    requires 8 <= bits <= 15, input.len() as int == 2 * (1usize << bits) as int,
    ensures result.is_some() ==> result.unwrap().valid()
        && result.unwrap().window.capacity_spec() == input.len()
        && result.unwrap().window.values() == input@,
{
    let half = 1usize << bits;
    assert(256usize <= half <= 32768usize) by (bit_vector)
        requires 8 <= bits <= 15, half == 1usize << bits;
    let capacity = half * 2;
    vstd::layout::layout_for_type_is_valid::<u8>();
    proof {
        broadcast use vstd::layout::group_layout_axioms, vstd::layout::align_of_u8;
        assert(vstd::layout::align_of::<u8>() == 1);
    }
    let (ptr, Tracked(raw), Tracked(release)) = allocate(capacity, 1);
    if ptr.addr() == 0 || ptr.addr() > usize::MAX - capacity {
        deallocate(ptr, capacity, 1, Tracked(raw), Tracked(release));
        return None;
    }
    let tracked mut permission = from_raw(raw, ptr, capacity);
    {
        let bytes = slice_uninit_mut(
            ptr as *mut MaybeUninit<u8>, capacity, Ghost(0), Tracked(&mut permission));
        let mut filled = 0;
        let remaining = crate::stored_copy::append(bytes, &mut filled, input, capacity);
        assert!(remaining == 0 && filled == capacity);
        assert forall|i: int| 0 <= i < capacity implies
            #[trigger] bytes@[i].mem_contents() == MemContents::Init(input@[i]) by {}
    }
    assert forall|i: int| 0 <= i < capacity implies
        #[trigger] permission.view().contents[i] == MemContents::Init(input@[i]) by {}
    let window = unsafe {
        crate::encoder_window_owned::Window::from_raw_parts(
            ptr, bits, Tracked(StoragePermission::Owned(permission)))
    };
    proof { window.storage_values(); }
    assert(window.values() =~= input@) by {
        assert forall|i: int| 0 <= i < capacity implies window.values()[i] == input@[i] by {
            assert(window.contents()[i] == MemContents::Init(input@[i]));
        }
    }
    Some(PersistentEncoderWindow { window, release: Tracked(release) })
}

fn persistent_window_write(state: &mut PersistentEncoderWindow, index: usize, value: u8)
    requires old(state).valid(), index < old(state).window.capacity_spec(),
    ensures final(state).valid(),
        final(state).window.capacity_spec() == old(state).window.capacity_spec(),
        final(state).window.values() == old(state).window.values().update(index as int, value),
{
    proof { state.window.storage_values(); }
    let ghost before = state.window.values();
    {
        let bytes = state.window.filled_mut();
        bytes[index] = value;
        assert(bytes@ == before.update(index as int, value));
    }
    proof {
        state.window.storage_values();
        assert(state.window.values() =~= before.update(index as int, value)) by {
            assert forall|i: int| 0 <= i < before.len() implies
                state.window.values()[i] == before.update(index as int, value)[i] by {
                assert(state.window.contents()[i]
                    == MemContents::Init(before.update(index as int, value)[i]));
            }
        }
    }
}

fn persistent_window_free(state: PersistentEncoderWindow)
    requires state.valid(),
{
    let ghost expected = state.window.contents();
    let mut recovered = Tracked(None);
    let (ptr, capacity) = state.window.into_owned_raw_parts(&mut recovered);
    let tracked mut permission = match recovered.get() {
        Some(permission) => permission,
        None => proof_from_false(),
    };
    assert(permission.view().contents == expected);
    proof { permission.leak_contents(); }
    deallocate(ptr, capacity, 1, Tracked(permission.into_raw()), state.release);
}

#[verifier::opaque]
// RFC mapping: DEFLATE (RFC 1951), sections 3.1.1, 3.2.3, and 3.2.5 (packed output, history, and
// symbols).
// Internal model of a sequence of indexed writes to window storage, not a format rule.
spec fn window_writes(bytes: Seq<u8>, writes: Seq<(usize, u8)>, count: nat) -> Seq<u8>
    decreases count,
{
    if count == 0 { bytes } else {
        window_writes(bytes, writes, (count - 1) as nat).update(
            writes[count - 1].0 as int, writes[count - 1].1)
    }
}

fn persistent_window_across_calls(input: &[u8], bits: usize, writes: &[(usize, u8)]) -> bool
    requires 8 <= bits <= 15, input.len() as int == 2 * (1usize << bits) as int,
        forall|i: int| 0 <= i < writes.len() ==> #[trigger] writes@[i].0 < input.len(),
{
    let mut state = match persistent_window_allocate(input, bits) {
        Some(state) => state,
        None => return false,
    };
    assert(state.window.values() == window_writes(input@, writes@, 0)) by {
        reveal(window_writes);
    }
    let mut i = 0;
    while i < writes.len()
        invariant i <= writes.len(), state.valid(),
            state.window.capacity_spec() == input.len(),
            state.window.values() == window_writes(input@, writes@, i as nat),
            forall|j: int| 0 <= j < writes.len() ==> #[trigger] writes@[j].0 < input.len(),
        decreases writes.len() - i,
    {
        persistent_window_write(&mut state, writes[i].0, writes[i].1);
        assert(state.window.values() == window_writes(input@, writes@, (i + 1) as nat)) by {
            reveal(window_writes);
        }
        i += 1;
    }
    persistent_window_free(state);
    true
}

struct PersistentHashTables {
    head: crate::hash_head::HashHead<'static, 65536>,
    prev: crate::hash_chain::HashChain<'static>,
    head_release: Tracked<Dealloc>,
    prev_release: Tracked<Dealloc>,
}

fn pending_borrowed_roundtrip(input: &[u8], consumed: usize, removed: usize) -> bool
    requires input.len() <= 131071, consumed <= input.len(), removed <= input.len() - consumed,
{
    let capacity = input.len() + 1;
    vstd::layout::layout_for_type_is_valid::<u8>();
    proof {
        broadcast use vstd::layout::group_layout_axioms, vstd::layout::align_of_u8;
        assert(vstd::layout::align_of::<u8>() == 1);
    }
    let (ptr, Tracked(raw), Tracked(release)) = allocate(capacity, 1);
    if ptr.addr() == 0 || ptr.addr() > usize::MAX - capacity {
        deallocate(ptr, capacity, 1, Tracked(raw), Tracked(release));
        return false;
    }
    let tracked mut permission = from_raw(raw, ptr, capacity);
    let ghost last_owner;
    {
        let mut buffer = unsafe {
            crate::pending_owned::Pending::from_raw_parts(
                ptr as *mut MaybeUninit<u8>, capacity, Tracked(StoragePermission::Borrowed(&mut permission)))
        };
        buffer.extend(input);
        buffer.advance(consumed);
        buffer.rewind(removed);
        let retained = buffer.pending();
        assert(retained@ == input@.skip(consumed as int).take((input.len() - consumed - removed) as int));
        buffer.reset_keep();
        assert!(buffer.pending().is_empty() && buffer.remaining() == capacity);
        proof {
            buffer.release_frame();
            last_owner = buffer;
        }
    }
    assert(has_resolved(last_owner));
    assert forall|i: int| 0 <= i < input.len() implies
        #[trigger] permission.view().contents[i] == MemContents::Init(input@[i]) by {}
    assert(permission.view().contents[input.len() as int] == MemContents::Uninit);
    proof { permission.leak_contents(); }
    deallocate(ptr, capacity, 1, Tracked(permission.into_raw()), Tracked(release));
    true
}

struct PersistentPending {
    buffer: crate::pending_owned::Pending<'static>,
    release: Tracked<Dealloc>,
}

impl PersistentPending {
    // RFC mapping: DEFLATE (RFC 1951), sections 3.1.1, 3.2.3, and 3.2.5 (packed output, history,
    // and symbols).
    // Internal pending-buffer owner invariant: storage and capacity match its deallocation
    // authority.
    closed spec fn valid(&self) -> bool {
        self.buffer.valid() && self.buffer.owns_storage()
            && 1 <= self.buffer.capacity_spec() <= 131072
            && self.release@.addr() == self.buffer.pointer_spec().addr()
            && self.release@.size() == self.buffer.capacity_spec()
            && self.release@.align() == 1
            && self.release@.provenance() == self.buffer.pointer_spec()@.provenance
    }
}

fn persistent_pending_allocate(capacity: usize) -> (result: Option<PersistentPending>)
    requires 1 <= capacity <= 131072,
    ensures result.is_some() ==> result.unwrap().valid()
        && result.unwrap().buffer.capacity_spec() == capacity
        && result.unwrap().buffer.pending_spec() == 0
        && result.unwrap().buffer.out_spec() == 0
        && result.unwrap().buffer.bytes() == Seq::<u8>::empty(),
{
    vstd::layout::layout_for_type_is_valid::<u8>();
    proof {
        broadcast use vstd::layout::group_layout_axioms, vstd::layout::align_of_u8;
        assert(vstd::layout::align_of::<u8>() == 1);
    }
    let (ptr, Tracked(raw), Tracked(release)) = allocate(capacity, 1);
    if ptr.addr() == 0 || ptr.addr() > usize::MAX - capacity {
        deallocate(ptr, capacity, 1, Tracked(raw), Tracked(release));
        return None;
    }
    let tracked permission = from_raw(raw, ptr, capacity);
    let buffer = unsafe {
        crate::pending_owned::Pending::from_raw_parts(
            ptr as *mut MaybeUninit<u8>, capacity, Tracked(StoragePermission::Owned(permission)))
    };
    Some(PersistentPending { buffer, release: Tracked(release) })
}

fn persistent_pending_free(state: PersistentPending)
    requires state.valid(),
{
    let ghost expected = state.buffer.contents();
    let mut recovered = Tracked(None);
    let (ptr, capacity) = state.buffer.into_owned_raw_parts(&mut recovered);
    let tracked mut permission = match recovered.get() {
        Some(permission) => permission,
        None => proof_from_false(),
    };
    assert(permission.view().contents == expected);
    proof { permission.leak_contents(); }
    deallocate(ptr as *mut u8, capacity, 1, Tracked(permission.into_raw()), state.release);
}

fn pending_output_handoff(input: &[u8], consumed: usize, output: &mut [MaybeUninit<u8>]) -> bool
    requires input.len() <= 131071, consumed <= input.len(),
{
    let mut state = match persistent_pending_allocate(input.len() + 1) {
        Some(state) => state,
        None => return false,
    };
    state.buffer.extend(input);
    state.buffer.advance(consumed);
    let ghost expected = input@.skip(consumed as int);
    let ghost before_output = output@;
    let ghost before_storage = state.buffer.contents();
    let copied = state.buffer.copy_into(output);
    assert(copied as nat == if expected.len() < output.len() { expected.len() } else { output.len() as nat });
    assert(state.buffer.bytes() == expected && state.buffer.contents() == before_storage);
    let mut next = output.as_mut_ptr() as *mut u8;
    let ghost start = next;
    let mut total: core::ffi::c_ulong = 0;
    let mut available = copied as core::ffi::c_uint;
    state.buffer.advance_output(&mut next, &mut total, &mut available, copied);
    assert(total == copied && available == 0);
    assert(next.addr() == (start.addr() as int + copied) % (usize::MAX as int + 1));
    assert(next@.provenance == start@.provenance);
    assert(state.valid());
    assert(state.buffer.bytes() == expected.skip(copied as int));
    persistent_pending_free(state);
    assert(crate::pending_specs::initialized_contents(output@, 0, expected.take(copied as int)));
    assert forall|i: int| copied <= i < output.len() implies
        #[trigger] output@[i].mem_contents() == before_output[i].mem_contents() by {}
    if copied > 0 {
        let first = unsafe { output[0].assume_init() };
        assert!(first == input[consumed]);
    }
    true
}

fn pending_raw_output_handoff(
    input: &[u8], consumed: usize, initial: &[MaybeUninit<u8>], start: usize, amount: usize,
) -> bool
    requires input.len() <= 131071, consumed <= input.len(),
        1 <= initial.len() <= 131072, start <= initial.len(),
        amount <= initial.len() - start, amount <= input.len() - consumed,
{
    let mut state = match persistent_pending_allocate(input.len() + 1) {
        Some(state) => state,
        None => return false,
    };
    state.buffer.extend(input);
    state.buffer.advance(consumed);
    let capacity = initial.len();
    vstd::layout::layout_for_type_is_valid::<u8>();
    proof {
        broadcast use vstd::layout::group_layout_axioms, vstd::layout::align_of_u8;
        assert(vstd::layout::align_of::<u8>() == 1);
    }
    let (ptr, Tracked(raw), Tracked(release)) = allocate(capacity, 1);
    if ptr.addr() == 0 || ptr.addr() > usize::MAX - capacity {
        deallocate(ptr, capacity, 1, Tracked(raw), Tracked(release));
        persistent_pending_free(state);
        return false;
    }
    let tracked mut permission = from_raw(raw, ptr, capacity);
    {
        let output = slice_uninit_mut(
            ptr as *mut MaybeUninit<u8>, capacity, Ghost(0), Tracked(&mut permission));
        output.copy_from_slice(initial);
    }
    proof {
        broadcast use vstd::layout::group_layout_axioms;
        vstd::arithmetic::div_mod::lemma_small_mod(
            ptr.addr() as nat + start as nat, usize::MAX as nat + 1);
    }
    let output_start = ptr.wrapping_add(start);
    let mut next = output_start;
    let mut available = amount as core::ffi::c_uint;
    let mut total = core::ffi::c_ulong::MAX - amount as core::ffi::c_ulong;
    unsafe {
        state.buffer.flush_to_raw_output(
            &mut next, &mut total, &mut available, amount,
            Ghost(start as nat), Tracked(&mut permission));
    }
    assert(total == core::ffi::c_ulong::MAX && available == 0);
    assert(state.valid());
    assert(state.buffer.bytes() == input@.skip(consumed as int).skip(amount as int));
    persistent_pending_free(state);
    assert forall|i: int| 0 <= i < capacity && !(start <= i < start + amount) implies
        #[trigger] permission.view().contents[i] == initial@[i].mem_contents() by {}
    {
        let bytes = slice_ref(output_start, amount, Ghost(start as nat), Tracked(&permission));
        assert(bytes@ == input@.skip(consumed as int).take(amount as int));
    }
    proof { permission.leak_contents(); }
    deallocate(ptr, capacity, 1, Tracked(permission.into_raw()), Tracked(release));
    true
}

fn persistent_pending_clone(state: &PersistentPending) -> (result: Option<PersistentPending>)
    requires state.valid(),
    ensures result.is_some() ==> result.unwrap().valid()
        && result.unwrap().buffer.capacity_spec() == state.buffer.capacity_spec()
        && result.unwrap().buffer.pending_spec() == state.buffer.pending_spec()
        && result.unwrap().buffer.out_spec() == state.buffer.out_spec()
        && result.unwrap().buffer.contents() == state.buffer.contents()
        && result.unwrap().buffer.bytes() == state.buffer.bytes(),
{
    let capacity = state.buffer.capacity();
    vstd::layout::layout_for_type_is_valid::<u8>();
    proof {
        broadcast use vstd::layout::group_layout_axioms, vstd::layout::align_of_u8;
        assert(vstd::layout::align_of::<u8>() == 1);
    }
    let (ptr, Tracked(raw), Tracked(release)) = allocate(capacity, 1);
    if ptr.addr() == 0 || ptr.addr() > usize::MAX - capacity {
        deallocate(ptr, capacity, 1, Tracked(raw), Tracked(release));
        return None;
    }
    let tracked permission = from_raw(raw, ptr, capacity);
    let buffer = unsafe {
        state.buffer.clone_to(ptr, Tracked(StoragePermission::Owned(permission)))
    };
    Some(PersistentPending { buffer, release: Tracked(release) })
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.1.1, 3.2.3, and 3.2.5 (packed output, history, and
// symbols).
// Internal pending-buffer model for draining, appending, and rewinding bytes within capacity.
spec fn pending_step(
    before: (int, Seq<u8>), capacity: int, input: Seq<u8>, drain: nat, rewind: nat,
) -> (int, Seq<u8>) {
    let consumed = vstd::math::min(drain as int, before.1.len() as int);
    let out = if consumed == before.1.len() { 0int } else { before.0 + consumed };
    let retained = before.1.skip(consumed);
    let accepted = vstd::math::min(input.len() as int, capacity - out - retained.len());
    let appended = retained + input.take(accepted);
    let removed = vstd::math::min(rewind as int, appended.len() as int);
    (if removed == appended.len() { 0 } else { out }, appended.take(appended.len() - removed))
}

#[verifier::opaque]
// RFC mapping: DEFLATE (RFC 1951), sections 3.1.1, 3.2.3, and 3.2.5 (packed output, history, and
// symbols).
// Internal composition of pending-buffer steps over an input/drain/rewind schedule.
spec fn pending_schedule(
    inputs: Seq<&[u8]>, drains: Seq<usize>, rewinds: Seq<usize>, count: nat, capacity: int,
) -> (int, Seq<u8>)
    decreases count,
{
    if count == 0 { (0, Seq::empty()) } else {
        pending_step(pending_schedule(inputs, drains, rewinds, (count - 1) as nat, capacity),
            capacity, inputs[count - 1]@, drains[count - 1] as nat, rewinds[count - 1] as nat)
    }
}

fn persistent_pending_across_calls(
    capacity: usize, inputs: &[&[u8]], drains: &[usize], rewinds: &[usize],
) -> bool
    requires 1 <= capacity <= 131072,
        inputs.len() == drains.len(), inputs.len() == rewinds.len(),
{
    let mut state = match persistent_pending_allocate(capacity) {
        Some(state) => state,
        None => return false,
    };
    assert((state.buffer.out_spec() as int, state.buffer.bytes())
        == pending_schedule(inputs@, drains@, rewinds@, 0, capacity as int)) by {
        reveal(pending_schedule);
    }
    let mut i = 0;
    while i < inputs.len()
        invariant i <= inputs.len(), inputs.len() == drains.len(), inputs.len() == rewinds.len(),
            state.valid(), state.buffer.capacity_spec() == capacity,
            (state.buffer.out_spec() as int, state.buffer.bytes())
                == pending_schedule(inputs@, drains@, rewinds@, i as nat, capacity as int),
        decreases inputs.len() - i,
    {
        let consumed = core::cmp::min(drains[i], state.buffer.pending().len());
        state.buffer.advance(consumed);
        let accepted = core::cmp::min(inputs[i].len(), state.buffer.remaining());
        state.buffer.extend(&inputs[i][..accepted]);
        let removed = core::cmp::min(rewinds[i], state.buffer.pending().len());
        state.buffer.rewind(removed);
        assert((state.buffer.out_spec() as int, state.buffer.bytes())
            == pending_schedule(inputs@, drains@, rewinds@, (i + 1) as nat, capacity as int)) by {
            reveal(pending_schedule);
        }
        i += 1;
    }
    if let Some(copy) = persistent_pending_clone(&state) {
        persistent_pending_free(state);
        let bytes = copy.buffer.pending();
        assert(bytes@ == pending_schedule(inputs@, drains@, rewinds@, inputs.len() as nat, capacity as int).1);
        persistent_pending_free(copy);
    } else {
        persistent_pending_free(state);
    }
    true
}

fn persistent_pending_bit_schedule(
    input: &[u8], consumed: usize, initial_word: u64, initial_count: u8, fields: &[(u64, u8)],
) -> bool
    requires input.len() <= 1024, consumed <= input.len(), fields.len() <= 8192,
        initial_count <= 64,
        crate::bit_specs::cached_suffix(initial_word, initial_count, Seq::<bool>::empty()),
        forall|i: int| 0 <= i < fields.len() ==> #[trigger] fields@[i].1 <= 64
            && crate::bit_specs::cached_suffix(fields@[i].0, fields@[i].1, Seq::<bool>::empty()),
{
    let capacity = input.len() + 8 * fields.len() + 16;
    let mut state = match persistent_pending_allocate(capacity) {
        Some(state) => state,
        None => return false,
    };
    state.buffer.extend(input);
    state.buffer.advance(consumed);
    let ghost prefix = crate::bit_specs::input_bits(input@.skip(consumed as int))
        + crate::bit_specs::buffered_bits(initial_word, initial_count);
    let mut word = initial_word;
    let mut count = initial_count;
    let mut i = 0;
    while i < fields.len()
        invariant i <= fields.len(), input.len() <= 1024, fields.len() <= 8192,
            state.valid(), state.buffer.capacity_spec() == capacity,
            capacity == input.len() + 8 * fields.len() + 16,
            state.buffer.out_spec() <= consumed <= input.len(),
            state.buffer.out_spec() as int + state.buffer.pending_spec() <= input.len() + 8 * i,
            count <= 64,
            crate::bit_specs::cached_suffix(word, count, Seq::<bool>::empty()),
            forall|j: int| 0 <= j < fields.len() ==> #[trigger] fields@[j].1 <= 64
                && crate::bit_specs::cached_suffix(fields@[j].0, fields@[j].1, Seq::<bool>::empty()),
            crate::bit_specs::input_bits(state.buffer.bytes()) + crate::bit_specs::buffered_bits(word, count)
                == prefix + crate::encoder_symbol_specs::field_bits(fields@.take(i as int)),
        decreases fields.len() - i,
    {
        let ghost before_fields = crate::encoder_symbol_specs::field_bits(fields@.take(i as int));
        state.buffer.send_bits(&mut word, &mut count, fields[i].0, fields[i].1);
        assert(fields@.take(i as int + 1).drop_last() =~= fields@.take(i as int));
        assert(fields@.take(i as int + 1).last() == fields@[i as int]);
        assert((prefix + before_fields) + crate::bit_specs::buffered_bits(fields@[i as int].0, fields@[i as int].1)
            =~= prefix + (before_fields + crate::bit_specs::buffered_bits(fields@[i as int].0, fields@[i as int].1)));
        i += 1;
    }
    assert(fields@.take(i as int) =~= fields@);
    state.buffer.flush_bits(&mut word, &mut count);
    let mut used = 0;
    state.buffer.align_bits(&mut word, &mut count, &mut used);
    let bytes = state.buffer.pending();
    assert(crate::bit_specs::input_bits(bytes@) == crate::bit_specs::octet_padded(
        prefix + crate::encoder_symbol_specs::field_bits(fields@)));
    assert!(word == 0 && count == 0 && 1 <= used && used <= 8);
    if let Some(copy) = persistent_pending_clone(&state) {
        persistent_pending_free(state);
        let copied = copy.buffer.pending();
        assert(crate::bit_specs::input_bits(copied@) == crate::bit_specs::octet_padded(
            prefix + crate::encoder_symbol_specs::field_bits(fields@)));
        persistent_pending_free(copy);
    } else {
        persistent_pending_free(state);
    }
    true
}

struct PersistentBitWriter {
    writer: crate::bit_writer_owned::BitWriter<'static>,
    release: Tracked<Dealloc>,
}

impl PersistentBitWriter {
    // RFC mapping: DEFLATE (RFC 1951), sections 3.1.1, 3.2.3, and 3.2.5 (packed output, history,
    // and symbols).
    // Internal bit-writer owner invariant: pending storage matches its deallocation authority.
    closed spec fn valid(&self) -> bool {
        self.writer.valid() && self.writer.pending.owns_storage()
            && 1 <= self.writer.pending.capacity_spec() <= 131072
            && self.release@.addr() == self.writer.pending.pointer_spec().addr()
            && self.release@.size() == self.writer.pending.capacity_spec()
            && self.release@.align() == 1
            && self.release@.provenance() == self.writer.pending.pointer_spec()@.provenance
    }
}

fn persistent_bit_writer_allocate(
    input: &[u8], consumed: usize, capacity: usize,
) -> (result: Option<PersistentBitWriter>)
    requires 1 <= capacity <= 131072, input.len() <= capacity, consumed <= input.len(),
    ensures result.is_some() ==> result.unwrap().valid()
        && result.unwrap().writer.pending.capacity_spec() == capacity
        && result.unwrap().writer.pending.out_spec() <= consumed
        && result.unwrap().writer.pending.out_spec() as int
            + result.unwrap().writer.pending.pending_spec() <= input.len()
        && result.unwrap().writer.bit_buffer == 0 && result.unwrap().writer.bits_valid == 0
        && result.unwrap().writer.pending.bytes() == input@.skip(consumed as int)
        && result.unwrap().writer.stream_bits() == crate::bit_specs::input_bits(input@.skip(consumed as int)),
{
    let mut state = match persistent_pending_allocate(capacity) {
        Some(state) => state,
        None => return None,
    };
    state.buffer.extend(input);
    state.buffer.advance(consumed);
    let writer = crate::bit_writer_owned::BitWriter::from_pending(state.buffer);
    Some(PersistentBitWriter { writer, release: state.release })
}

fn persistent_bit_writer_free(state: PersistentBitWriter)
    requires state.valid(),
{
    let buffer = state.writer.into_pending();
    persistent_pending_free(PersistentPending { buffer, release: state.release });
}

fn bit_writer_raw_output_handoff(
    input: &[u8], consumed: usize, value: u64, count: u8,
    initial: &[MaybeUninit<u8>], start: usize, offered: usize,
) -> bool
    requires input.len() <= 1024, consumed <= input.len(), count <= 64,
        crate::bit_specs::cached_suffix(value, count, Seq::<bool>::empty()),
        1 <= initial.len() <= 131072, start <= initial.len(),
        offered <= initial.len() - start,
{
    let mut state = match persistent_bit_writer_allocate(input, consumed, input.len() + 16) {
        Some(state) => state,
        None => return false,
    };
    state.writer.bit_buffer = value;
    state.writer.bits_valid = count;
    proof { state.writer.pending.release_frame(); }
    assert(state.writer.pending.pending_spec() == input.len() - consumed);
    let ghost before = state.writer.stream_bits();
    let capacity = initial.len();
    vstd::layout::layout_for_type_is_valid::<u8>();
    proof {
        broadcast use vstd::layout::group_layout_axioms, vstd::layout::align_of_u8;
        assert(vstd::layout::align_of::<u8>() == 1);
    }
    let (ptr, Tracked(raw), Tracked(release)) = allocate(capacity, 1);
    if ptr.addr() == 0 || ptr.addr() > usize::MAX - capacity {
        deallocate(ptr, capacity, 1, Tracked(raw), Tracked(release));
        persistent_bit_writer_free(state);
        return false;
    }
    let tracked mut permission = from_raw(raw, ptr, capacity);
    {
        let output = slice_uninit_mut(
            ptr as *mut MaybeUninit<u8>, capacity, Ghost(0), Tracked(&mut permission));
        output.copy_from_slice(initial);
    }
    proof {
        broadcast use vstd::layout::group_layout_axioms;
        vstd::arithmetic::div_mod::lemma_small_mod(
            ptr.addr() as nat + start as nat, usize::MAX as nat + 1);
    }
    let output_start = ptr.wrapping_add(start);
    let mut next = if offered == 0 { core::ptr::null_mut() } else { output_start };
    let amount = core::cmp::min(input.len() - consumed + count as usize / 8, offered);
    let mut available = offered as core::ffi::c_uint;
    let mut total = core::ffi::c_ulong::MAX - amount as core::ffi::c_ulong;
    let copied = unsafe {
        state.writer.flush_to_raw_output(
            &mut next, &mut total, &mut available, Ghost(start as nat), Tracked(&mut permission))
    };
    assert(copied == amount && total == core::ffi::c_ulong::MAX);
    assert(available == offered - amount);
    assert(state.valid() && state.writer.bits_valid < 8);
    let ghost remaining = state.writer.stream_bits();
    if copied == 0 {
        assert(remaining == before);
    }
    persistent_bit_writer_free(state);
    assert forall|i: int| 0 <= i < capacity && !(start <= i < start + amount) implies
        #[trigger] permission.view().contents[i] == initial@[i].mem_contents() by {}
    if copied > 0 {
        let bytes = slice_ref(output_start, copied, Ghost(start as nat), Tracked(&permission));
        assert(crate::bit_specs::input_bits(bytes@) + remaining == before);
    }
    proof { permission.leak_contents(); }
    deallocate(ptr, capacity, 1, Tracked(permission.into_raw()), Tracked(release));
    true
}

fn persistent_bit_writer_across_calls(input: &[u8], consumed: usize, fields: &[(u64, u8)]) -> bool
    requires input.len() <= 1024, consumed <= input.len(), fields.len() <= 4096,
        forall|i: int| 0 <= i < fields.len() ==> #[trigger] fields@[i].1 <= 64
            && crate::bit_specs::cached_suffix(fields@[i].0, fields@[i].1, Seq::<bool>::empty()),
{
    let capacity = input.len() + 16 * fields.len() + 16;
    let mut state = match persistent_bit_writer_allocate(input, consumed, capacity) {
        Some(state) => state,
        None => return false,
    };
    let ghost prefix = crate::bit_specs::input_bits(input@.skip(consumed as int));
    let mut i = 0;
    while i < fields.len()
        invariant i <= fields.len(), input.len() <= 1024, fields.len() <= 4096,
            state.valid(), state.writer.pending.capacity_spec() == capacity,
            capacity == input.len() + 16 * fields.len() + 16,
            state.writer.pending.out_spec() as int + state.writer.pending.pending_spec()
                <= input.len() + 16 * i,
            forall|j: int| 0 <= j < fields.len() ==> #[trigger] fields@[j].1 <= 64
                && crate::bit_specs::cached_suffix(fields@[j].0, fields@[j].1, Seq::<bool>::empty()),
            state.writer.stream_bits() == prefix + crate::encoder_symbol_specs::field_bits(fields@.take(i as int)),
        decreases fields.len() - i,
    {
        let ghost before_fields = crate::encoder_symbol_specs::field_bits(fields@.take(i as int));
        state.writer.send_bits(fields[i].0, fields[i].1);
        state.writer.flush_bits();
        assert(fields@.take(i as int + 1).drop_last() =~= fields@.take(i as int));
        assert(fields@.take(i as int + 1).last() == fields@[i as int]);
        assert((prefix + before_fields) + crate::bit_specs::buffered_bits(fields@[i as int].0, fields@[i as int].1)
            =~= prefix + (before_fields + crate::bit_specs::buffered_bits(fields@[i as int].0, fields@[i as int].1)));
        i += 1;
    }
    assert(fields@.take(i as int) =~= fields@);
    state.writer.emit_align();
    let bytes = state.writer.pending.pending();
    assert(crate::bit_specs::input_bits(bytes@) == crate::bit_specs::octet_padded(
        prefix + crate::encoder_symbol_specs::field_bits(fields@)));
    persistent_bit_writer_free(state);
    true
}

fn input_accounting_after_copy(
    next: *mut u8, available: u32, total: core::ffi::c_ulong, requested: usize,
)
{
    let mut next_after = next;
    let mut available_after = available;
    let mut total_after = total;
    let consumed = crate::window_read::take(&mut available_after, requested);
    crate::window_read::advance(&mut next_after, &mut total_after, consumed);
    assert(consumed == if requested < available { requested } else { available as usize });
    assert(available_after + consumed == available);
    assert(next_after@.provenance == next@.provenance);
    assert(next_after.addr() == (next.addr() as int + consumed) % (usize::MAX as int + 1));
    assert(total_after == (total as int + consumed) % (core::ffi::c_ulong::MAX as int + 1));
    if available == 0 || requested == 0 {
        proof {
            vstd::arithmetic::div_mod::lemma_small_mod(
                next.addr() as nat, usize::MAX as nat + 1);
            vstd::arithmetic::div_mod::lemma_small_mod(
                total as nat, core::ffi::c_ulong::MAX as nat + 1);
        }
        assert(next_after == next);
        assert(total_after == total);
        assert(available_after == available);
    } else {
        assert(available_after < available);
    }
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.1.1, 3.2.3, and 3.2.5 (packed output, history, and
// symbols).
// Internal scheduling measure: sums output offers. The RFC does not prescribe buffer sizes or call
// schedules.
spec fn output_offer_total(offers: Seq<usize>) -> nat
    decreases offers.len(),
{
    if offers.len() == 0 { 0 }
    else { output_offer_total(offers.drop_last()) + offers.last() as nat }
}

fn bit_writer_output_across_calls(
    input: &[u8], consumed: usize, value: u64, count: u8,
    initial: &[MaybeUninit<u8>], offers: &[usize],
) -> bool
    requires input.len() <= 1024, consumed <= input.len(), count <= 64,
        crate::bit_specs::cached_suffix(value, count, Seq::<bool>::empty()),
        input.len() + 16 <= initial.len() <= 131072,
{
    let source_capacity = input.len() + 16;
    let mut state = match persistent_bit_writer_allocate(input, consumed, source_capacity) {
        Some(state) => state,
        None => return false,
    };
    state.writer.bit_buffer = value;
    state.writer.bits_valid = count;
    proof { state.writer.pending.release_frame(); }
    let ghost original = state.writer.stream_bits();
    let queued = input.len() - consumed + count as usize / 8;
    let capacity = initial.len();
    vstd::layout::layout_for_type_is_valid::<u8>();
    proof {
        broadcast use vstd::layout::group_layout_axioms, vstd::layout::align_of_u8;
        assert(vstd::layout::align_of::<u8>() == 1);
    }
    let (ptr, Tracked(raw), Tracked(release)) = allocate(capacity, 1);
    if ptr.addr() == 0 || ptr.addr() > usize::MAX - capacity {
        deallocate(ptr, capacity, 1, Tracked(raw), Tracked(release));
        persistent_bit_writer_free(state);
        return false;
    }
    let tracked mut permission = from_raw(raw, ptr, capacity);
    {
        let output = slice_uninit_mut(
            ptr as *mut MaybeUninit<u8>, capacity, Ghost(0), Tracked(&mut permission));
        output.copy_from_slice(initial);
    }
    let mut next = ptr;
    let mut written = 0usize;
    let mut total = core::ffi::c_ulong::MAX - queued as core::ffi::c_ulong;
    let mut i = 0usize;
    let ghost mut supplied: nat = 0;
    while i < offers.len()
        invariant i <= offers.len(),
            supplied == output_offer_total(offers@.take(i as int)),
            written == if supplied < queued { supplied } else { queued as nat },
            state.valid(), state.writer.pending.capacity_spec() == source_capacity,
            state.writer.pending.out_spec() as int + state.writer.pending.pending_spec()
                + state.writer.bits_valid as int / 8 <= source_capacity,
            state.writer.pending.pending_spec() as int + state.writer.bits_valid as int / 8
                == queued - written,
            written <= queued <= source_capacity <= capacity <= 131072,
            initial.len() == capacity,
            ptr.addr() > 0, ptr.addr() <= usize::MAX - capacity,
            permission.ptr() == ptr, permission.len() == capacity,
            permission.matches_range(next, written as nat, (capacity - written) as nat),
            permission.initialized(0, written as nat),
            total as int == core::ffi::c_ulong::MAX as int - queued + written,
            crate::bit_specs::input_bits(permission.values(0, written as nat))
                + state.writer.stream_bits() == original,
            forall|j: int| written <= j < capacity ==>
                #[trigger] permission.view().contents[j] == initial@[j].mem_contents(),
        decreases offers.len() - i,
    {
        let offered = core::cmp::min(offers[i], capacity - written);
        let mut available = offered as core::ffi::c_uint;
        let ghost before_cells = permission.view().contents;
        let ghost prefix = permission.values(0, written as nat);
        let ghost before_stream = state.writer.stream_bits();
        let copied = unsafe {
            state.writer.flush_to_raw_output(
                &mut next, &mut total, &mut available,
                Ghost(written as nat), Tracked(&mut permission))
        };
        assert(available == offered - copied);
        let next_written = written + copied;
        proof {
            assert(offers@.take(i as int + 1).drop_last() =~= offers@.take(i as int));
            assert(offers@.take(i as int + 1).last() == offers[i as int]);
            supplied = supplied + offers[i as int] as nat;
            assert(next_written == if supplied < queued { supplied } else { queued as nat });
            assert forall|j: int| 0 <= j < next_written implies
                #[trigger] permission.view().contents[j].is_init() by {
                if j < written {
                    assert(permission.view().contents[j] == before_cells[j]);
                }
            }
            let chunk = permission.values(written as nat, copied as nat);
            assert(permission.values(0, next_written as nat) =~= prefix + chunk);
            if copied == 0 {
                assert(chunk =~= Seq::<u8>::empty());
            }
            assert(crate::bit_specs::input_bits(chunk)
                + state.writer.stream_bits() == before_stream);
            crate::encoder_symbol_proofs::input_bits_concat(prefix, chunk);
            assert((crate::bit_specs::input_bits(prefix) + crate::bit_specs::input_bits(chunk))
                + state.writer.stream_bits()
                =~= crate::bit_specs::input_bits(prefix)
                    + (crate::bit_specs::input_bits(chunk) + state.writer.stream_bits()));
            broadcast use vstd::layout::group_layout_axioms;
            vstd::arithmetic::div_mod::lemma_small_mod(
                ptr.addr() as nat + next_written as nat, usize::MAX as nat + 1);
        }
        written = next_written;
        i += 1;
    }
    proof {
        assert(offers@.take(i as int) =~= offers@);
        assert(written == if output_offer_total(offers@) < queued {
            output_offer_total(offers@)
        } else { queued as nat });
        if output_offer_total(offers@) >= queued {
            assert(state.writer.pending.pending_spec() == 0);
            assert(state.writer.bits_valid < 8);
            assert(total == core::ffi::c_ulong::MAX);
        }
    }
    let ghost remaining = state.writer.stream_bits();
    persistent_bit_writer_free(state);
    {
        let output = slice_ref(ptr, written, Ghost(0), Tracked(&permission));
        assert(crate::bit_specs::input_bits(output@) + remaining == original);
    }
    proof { permission.leak_contents(); }
    deallocate(ptr, capacity, 1, Tracked(permission.into_raw()), Tracked(release));
    true
}

fn borrowed_bit_writer_release(input: &[u8], value: u64, len: u8) -> bool
    requires input.len() <= 1024, len <= 64,
        crate::bit_specs::cached_suffix(value, len, Seq::<bool>::empty()),
{
    let capacity = input.len() + 16;
    vstd::layout::layout_for_type_is_valid::<u8>();
    proof {
        broadcast use vstd::layout::group_layout_axioms, vstd::layout::align_of_u8;
        assert(vstd::layout::align_of::<u8>() == 1);
    }
    let (ptr, Tracked(raw), Tracked(release)) = allocate(capacity, 1);
    if ptr.addr() == 0 || ptr.addr() > usize::MAX - capacity {
        deallocate(ptr, capacity, 1, Tracked(raw), Tracked(release));
        return false;
    }
    let tracked mut permission = from_raw(raw, ptr, capacity);
    let ghost last_owner;
    let ghost expected_bytes;
    let written;
    {
        let mut buffer = unsafe {
            crate::pending_owned::Pending::from_raw_parts(
                ptr as *mut MaybeUninit<u8>, capacity, Tracked(StoragePermission::Borrowed(&mut permission)))
        };
        buffer.extend(input);
        let mut writer = crate::bit_writer_owned::BitWriter::from_pending(buffer);
        writer.send_bits(value, len);
        writer.flush_bits();
        writer.emit_align();
        let pending = writer.into_pending();
        written = pending.pending().len();
        proof {
            pending.release_frame();
            expected_bytes = pending.bytes();
            last_owner = pending;
        }
    }
    assert(has_resolved(last_owner));
    assert forall|i: int| 0 <= i < written implies
        #[trigger] permission.view().contents[i] == MemContents::Init(expected_bytes[i]) by {
        assert(last_owner.contents()[last_owner.out_spec() as int + i]
            == MemContents::Init(last_owner.bytes()[i]));
    }
    let bytes = slice_ref(ptr, written, Ghost(0), Tracked(&permission));
    assert(bytes@ =~= expected_bytes);
    assert(crate::bit_specs::input_bits(bytes@) == crate::bit_specs::octet_padded(
        crate::bit_specs::input_bits(input@) + crate::bit_specs::buffered_bits(value, len)));
    proof { permission.leak_contents(); }
    deallocate(ptr, capacity, 1, Tracked(permission.into_raw()), Tracked(release));
    true
}

fn owned_bit_writer_code_schedule(
    prefix: &[u8], consumed: usize, value: u64, len: u8,
    literal: u8, length_offset: u8, distance: u16, last: bool,
) -> bool
    requires prefix.len() <= 1024, consumed <= prefix.len(), len <= 64,
        frame_bits::cached_suffix(value, len, Seq::<bool>::empty()), 1 <= distance <= 32768,
{
    let mut state = match persistent_bit_writer_allocate(prefix, consumed, prefix.len() + 128) {
        Some(state) => state,
        None => return false,
    };
    let tree = &crate::static_tables::STATIC_LTREE;
    proof {
        crate::encoder_match_word_proofs::fixed_literal_ready(literal as int);
        crate::encoder_match_word_proofs::fixed_literal_ready(256);
        assert(crate::encoder_fixed_specs::literal(256) == crate::Value { a: 0, b: 7 }) by (compute);
    }
    let ghost initial = frame_bits::input_bits(prefix@.skip(consumed as int));
    state.writer.send_bits(value, len);
    state.writer.align();
    assert(state.writer.stream_bits() == initial + frame_bits::buffered_bits(value, len)
        + crate::block_header_specs::bits(crate::block_header::BlockType::StaticTrees, false)
        + frame_bits::buffered_bits(0, 7));
    state.writer.emit_tree(crate::block_header::BlockType::StaticTrees, last);
    let width = state.writer.emit_lit(tree, literal);
    assert(width == crate::encoder_fixed_specs::literal(literal as int).b);
    let ghost before_match = state.writer.stream_bits();
    let match_width = state.writer.emit_dist_static(length_offset, distance);
    let ghost encoded = choose|encoded: u64|
        #[trigger] words::fixed_match_fields(length_offset, distance, encoded, match_width as nat)
        && state.writer.stream_bits() == before_match + frame_bits::buffered_bits(encoded, match_width as u8);
    let ghost expected = before_match + frame_bits::buffered_bits(encoded, match_width as u8)
        + frame_bits::buffered_bits(0, 7);
    state.writer.emit_end_block_and_align(tree, last);
    let bytes = state.writer.pending.pending();
    assert(frame_bits::input_bits(bytes@) + frame_bits::buffered_bits(state.writer.bit_buffer, state.writer.bits_valid)
        == if last { frame_bits::octet_padded(expected) } else { expected });
    persistent_bit_writer_free(state);
    true
}

fn owned_stored_frame_from_window(
    input: &[u8], window_bits: usize, range: core::ops::Range<usize>,
    prefix: &[u8], consumed: usize, value: u64, len: u8, last: bool,
) -> bool
    requires 8 <= window_bits <= 15,
        input.len() as int == 2 * (1usize << window_bits) as int, input.len() <= 65536,
        range.start <= range.end <= input.len(), range.end - range.start <= 65535,
        prefix.len() <= 16, consumed <= prefix.len(), len <= 64,
        crate::bit_specs::cached_suffix(value, len, Seq::<bool>::empty()),
{
    let window = match persistent_window_allocate(input, window_bits) {
        Some(window) => window,
        None => return false,
    };
    let mut state = match persistent_bit_writer_allocate(prefix, consumed, input.len() + 64) {
        Some(state) => state,
        None => {
            persistent_window_free(window);
            return false;
        },
    };
    state.writer.send_bits(value, len);
    let ghost before_bytes = state.writer.pending.bytes();
    let ghost incoming = crate::bit_specs::buffered_bits(state.writer.bit_buffer, state.writer.bits_valid);
    let ghost source = input@.subrange(range.start as int, range.end as int);
    state.writer.emit_stored_frame(window.window.filled(), range, last);
    assert(state.valid());
    persistent_window_free(window);
    let bytes = state.writer.pending.pending();
    assert(exists|emitted: Seq<u8>, body: Seq<u8>| crate::stored_block_specs::body(body, source)
        && bytes@ == before_bytes + emitted
        && crate::bit_specs::input_bits(emitted)
            == crate::bit_specs::octet_padded(incoming
                + crate::block_header_specs::bits(crate::block_header::BlockType::StoredBlock, last))
                + crate::bit_specs::input_bits(body)
        && crate::stored_start_specs::outcome(crate::bit_specs::input_bits(body), 0)
            == crate::stored_start::StoredOutcome::Length(source.len() as usize));
    persistent_bit_writer_free(state);
    true
}

struct PersistentSymbols {
    buffer: crate::symbol_buffer_owned::SymBuf<'static>,
    release: Tracked<Dealloc>,
}

impl PersistentSymbols {
    // RFC mapping: DEFLATE (RFC 1951), sections 3.1.1, 3.2.3, and 3.2.5 (packed output, history,
    // and symbols).
    // Internal symbol-buffer owner invariant: initialized storage matches its deallocation
    // authority.
    closed spec fn valid(&self) -> bool {
        self.buffer.valid() && self.buffer.owns_storage() && self.buffer.storage_initialized()
            && self.release@.addr() == self.buffer.pointer_spec().addr()
            && self.release@.size() == self.buffer.capacity_spec()
            && self.release@.align() == 1
            && self.release@.provenance() == self.buffer.pointer_spec()@.provenance
    }
}

fn persistent_symbols_allocate(lit_bufsize: usize) -> (result: Option<PersistentSymbols>)
    requires 1 <= lit_bufsize <= 32768,
    ensures result.is_some() ==> result.unwrap().valid()
        && result.unwrap().buffer.capacity_spec() == lit_bufsize * 3
        && result.unwrap().buffer.filled_spec() == 0,
{
    let capacity = lit_bufsize * 3;
    vstd::layout::layout_for_type_is_valid::<u8>();
    proof {
        broadcast use vstd::layout::group_layout_axioms, vstd::layout::align_of_u8;
        assert(vstd::layout::align_of::<u8>() == 1);
    }
    let (ptr, Tracked(raw), Tracked(release)) = allocate(capacity, 1);
    if ptr.addr() == 0 || ptr.addr() > usize::MAX - capacity {
        deallocate(ptr, capacity, 1, Tracked(raw), Tracked(release));
        return None;
    }
    let tracked permission = from_raw(raw, ptr, capacity);
    let mut buffer = unsafe {
        crate::symbol_buffer_owned::SymBuf::from_raw_parts(
            ptr, lit_bufsize, Tracked(StoragePermission::Owned(permission)))
    };
    buffer.clear();
    Some(PersistentSymbols { buffer, release: Tracked(release) })
}

fn persistent_symbols_clone(state: &PersistentSymbols, capacity: usize) -> (result: Option<PersistentSymbols>)
    requires state.valid(), capacity == state.buffer.capacity_spec(),
    ensures result.is_some() ==> result.unwrap().valid()
        && result.unwrap().buffer.capacity_spec() == state.buffer.capacity_spec()
        && result.unwrap().buffer.filled_spec() == state.buffer.filled_spec()
        && result.unwrap().buffer.contents() == state.buffer.contents()
        && result.unwrap().buffer.records() == state.buffer.records()
        && result.unwrap().buffer.bytes() == state.buffer.bytes(),
{
    proof { state.buffer.storage_shape(); }
    vstd::layout::layout_for_type_is_valid::<u8>();
    proof {
        broadcast use vstd::layout::group_layout_axioms, vstd::layout::align_of_u8;
        assert(vstd::layout::align_of::<u8>() == 1);
    }
    let (ptr, Tracked(raw), Tracked(release)) = allocate(capacity, 1);
    if ptr.addr() == 0 || ptr.addr() > usize::MAX - capacity {
        deallocate(ptr, capacity, 1, Tracked(raw), Tracked(release));
        return None;
    }
    let tracked permission = from_raw(raw, ptr, capacity);
    let buffer = unsafe {
        state.buffer.clone_to(ptr, Tracked(StoragePermission::Owned(permission)))
    };
    Some(PersistentSymbols { buffer, release: Tracked(release) })
}

fn persistent_symbols_free(state: PersistentSymbols)
    requires state.valid(),
{
    let ghost expected = state.buffer.contents();
    let mut recovered = Tracked(None);
    let (ptr, capacity) = state.buffer.into_owned_raw_parts(&mut recovered);
    let tracked mut permission = match recovered.get() {
        Some(permission) => permission,
        None => proof_from_false(),
    };
    assert(permission.view().contents == expected);
    proof { permission.leak_contents(); }
    deallocate(ptr, capacity, 1, Tracked(permission.into_raw()), state.release);
}

fn persistent_symbols_across_calls(input: &[u8]) -> bool
    requires input.len() <= 32767,
{
    use crate::{encoder_heap_initial_specs as frequency, encoder_history_specs as tokens,
        encoder_symbol_specs as storage};
    let mut state = match persistent_symbols_allocate(input.len() + 1) {
        Some(state) => state,
        None => return false,
    };
    let mut literal = [crate::Value::new(0, 0); 286];
    let mut distance = [crate::Value::new(0, 0); 30];
    let mut codes = [crate::Value::new(0, 0); 19];
    let (mut optimal, mut fixed) = (0usize, 0usize);
    state.buffer.initialize_block(
        &mut literal[..], &mut distance[..], &mut codes[..], &mut optimal, &mut fixed);
    let mut i = 0;
    while i < input.len()
        invariant input.len() <= 32767, i <= input.len(), state.valid(),
            state.buffer.capacity_spec() == (input.len() + 1) * 3,
            state.buffer.filled_spec() == i * 3,
            state.buffer.records() == Seq::new(i as nat, |j: int| (0u16, input@[j])),
            storage::zero_tail(state.buffer.values(), state.buffer.filled_spec() as nat),
            storage::valid_records(state.buffer.records()),
            tokens::prefix(input@, 0, state.buffer.records(), i as nat),
            literal[256].a == 1,
            frequency::frequency_sum(literal@, 286) == i + 1,
            storage::literal_histogram(literal@, state.buffer.records()),
            storage::length_histogram(literal@, state.buffer.records()),
            storage::distance_histogram(distance@, state.buffer.records()),
        decreases input.len() - i,
    {
        assert(state.buffer.filled_spec() / 3 == i) by (nonlinear_arith)
            requires state.buffer.filled_spec() == i * 3;
        let ghost before_tree = literal@;
        let tree = &mut literal[..];
        assert(tree@ =~= before_tree);
        let flush = state.buffer.tally_lit(tree, input[i]);
        assert!(flush == (i + 1 == input.len()));
        i += 1;
        assert(state.buffer.records() =~= Seq::new(i as nat, |j: int| (0u16, input@[j])));
    }
    if let Some(copy) = persistent_symbols_clone(&state, (input.len() + 1) * 3) {
        persistent_symbols_free(state);
        let bytes = copy.buffer.as_bytes();
        assert!(bytes.len() == input.len() * 3);
        assert(copy.buffer.records() == Seq::new(input.len() as nat, |j: int| (0u16, input@[j])));
        persistent_symbols_free(copy);
    } else {
        persistent_symbols_free(state);
    }
    true
}

fn owned_fixed_frame_from_symbols(input: &[u8], last: bool) -> bool
    requires input.len() <= 4096,
{
    use crate::{bit_specs as bits, encoder_symbol_specs as storage,
        encoder_history_specs as tokens, fixed_tree_specs as fixed, payload_history_specs as decoded};
    let mut symbols = match persistent_symbols_allocate(input.len() + 1) {
        Some(symbols) => symbols,
        None => return false,
    };
    let mut state = match persistent_bit_writer_allocate(&[], 0, 16 * input.len() + 32) {
        Some(state) => state,
        None => {
            persistent_symbols_free(symbols);
            return false;
        },
    };
    let mut literal = [crate::Value::new(0, 0); 286];
    let mut distance = [crate::Value::new(0, 0); 30];
    let mut codes = [crate::Value::new(0, 0); 19];
    let (mut optimal, mut fixed_cost) = (0usize, 0usize);
    symbols.buffer.initialize_block(
        &mut literal[..], &mut distance[..], &mut codes[..], &mut optimal, &mut fixed_cost);
    assert(tokens::prefix(input@, 0, symbols.buffer.records(), 0));
    let (mut remaining, mut start) = (input.len(), 0usize);
    if remaining != 0 {
        assert(crate::encoder_match_prefix_specs::window_input(input@, input@, 0, 0, remaining as nat));
        let full = symbols.buffer.huff_batch(input, &mut literal[..], &mut remaining, &mut start);
        assert(start == input.len());
        assert(full);
    }
    assert(remaining == 0);
    assert(tokens::prefix(input@, 0, symbols.buffer.records(), input.len() as nat));
    proof {
        symbols.buffer.storage_shape();
        crate::encoder_symbol_proofs::fixed_record_sum_bounds(symbols.buffer.records());
    }
    let ghost records = symbols.buffer.records();
    assert(records.len() == input.len());
    let source = symbols.buffer.as_bytes();
    assert(state.writer.pending.bytes() =~= Seq::<u8>::empty());
    state.writer.emit_fixed_frame(source, last);
    assert(state.valid());
    let ghost (emitted, fields) = choose|emitted: Seq<u8>, fields: Seq<(u64, u8)>|
        #[trigger] storage::fixed_record_fields(records, fields)
        && (forall|original: Seq<u8>, origin: nat, position: nat|
            #[trigger] tokens::prefix(original, origin, records, position) ==>
                decoded::payload(fixed::literal_lengths(), fixed::distance_lengths(),
                    storage::field_bits(fields) + bits::buffered_bits(crate::encoder_fixed_specs::literal(256).a as u64, 7),
                    original.take(origin as int), original.take(position as int)))
        && state.writer.pending.bytes() == Seq::<u8>::empty() + emitted
        && #[trigger] bits::input_bits(emitted) + bits::buffered_bits(state.writer.bit_buffer, state.writer.bits_valid)
            == bits::buffered_bits(0, 0)
                + crate::block_header_specs::bits(crate::block_header::BlockType::StaticTrees, last)
                + storage::field_bits(fields) + bits::buffered_bits(crate::encoder_fixed_specs::literal(256).a as u64, 7);
    assert(input@.take(0) =~= Seq::<u8>::empty());
    assert(input@.take(input.len() as int) =~= input@);
    assert(decoded::payload(fixed::literal_lengths(), fixed::distance_lengths(),
        storage::field_bits(fields) + bits::buffered_bits(crate::encoder_fixed_specs::literal(256).a as u64, 7),
        Seq::<u8>::empty(), input@));
    persistent_symbols_free(symbols);
    let bytes = state.writer.pending.pending();
    assert(bits::input_bits(bytes@) + bits::buffered_bits(state.writer.bit_buffer, state.writer.bits_valid)
        == crate::block_header_specs::bits(crate::block_header::BlockType::StaticTrees, last)
            + storage::field_bits(fields) + bits::buffered_bits(crate::encoder_fixed_specs::literal(256).a as u64, 7));
    assert(decoded::payload(fixed::literal_lengths(), fixed::distance_lengths(),
        storage::field_bits(fields) + bits::buffered_bits(crate::encoder_fixed_specs::literal(256).a as u64, 7),
        Seq::<u8>::empty(), input@));
    persistent_bit_writer_free(state);
    true
}

#[verifier::spinoff_prover]
fn owned_dynamic_frame_from_symbols(
    symbols: PersistentSymbols, input: &[u8], literal: &[crate::Value], distance: &[crate::Value],
    codes: &[crate::Value], lcodes: usize, dcodes: usize, blcodes: usize,
    capacity: usize, last: bool,
) -> bool
    requires symbols.valid(), 1 <= capacity <= 131072,
        header::ready(literal@, distance@, codes@, lcodes as nat, dcodes as nat, blcodes as nat),
        payload::table_ready(literal@, lcodes as nat), payload::table_ready(distance@, dcodes as nat),
        payload::records_domain(lcodes as nat, dcodes as nat, symbols.buffer.records()),
        frame_records::dynamic_records_ready(literal@, distance@, symbols.buffer.records()),
        words::node_ready(literal@[256]),
        token_history::prefix(input@, 0, symbols.buffer.records(), input.len() as nat),
        exists|schedules: (Seq<int>, Seq<int>)| #[trigger] cursor::complete_pair(
            runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat), schedules)
            && runs::coded_tokens_ready(codes@, cursor::pair_tokens(
                runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat), schedules))
            && 8 * ((3 + dynamic_model::cost(literal@, distance@, codes@, blcodes as nat,
                runs::lengths(literal@, lcodes as nat), runs::lengths(distance@, dcodes as nat),
                schedules, symbols.buffer.records())) / 64) <= capacity,
{
    hide(header::ready);
    hide(header::wire_bits);
    hide(payload::table_ready);
    hide(payload::records_domain);
    hide(payload::fields);
    hide(payload::codeword);
    hide(frame_records::dynamic_records_ready);
    hide(frame_records::field_bits);
    hide(frame_records::records);
    hide(token_history::prefix);
    hide(decoded::payload);
    hide(dynamic_model::cost);
    hide(cursor::complete);
    hide(cursor::tokens);
    hide(cursor::pair_tokens);
    hide(runs::coded_tokens_ready);
    hide(runs::lengths);
    hide(tree::lengths);
    hide(frame_bits::input_bits);
    hide(frame_bits::buffered_bits);
    let mut state = match persistent_bit_writer_allocate(&[], 0, capacity) {
        Some(state) => state,
        None => {
            persistent_symbols_free(symbols);
            return false;
        },
    };
    proof { symbols.buffer.storage_shape(); }
    let ghost tokens = symbols.buffer.records();
    let ghost left = runs::lengths(literal@, lcodes as nat);
    let ghost right = runs::lengths(distance@, dcodes as nat);
    let source = symbols.buffer.as_bytes();
    assert(state.writer.pending.bytes() =~= Seq::<u8>::empty());
    state.writer.emit_dynamic_frame(source, literal, distance, codes, lcodes, dcodes, blcodes, last);
    assert(state.valid());
    let ghost (schedules, emitted, fields) =
        choose|schedules: (Seq<int>, Seq<int>), emitted: Seq<u8>, fields: Seq<(u64, u8)>|
            #[trigger] cursor::complete_pair(left, right, schedules)
            && #[trigger] payload::fields(tree::lengths(literal@, lcodes as nat),
                tree::lengths(distance@, dcodes as nat), tokens, fields)
            && (forall|original: Seq<u8>, origin: nat, position: nat|
                #[trigger] token_history::prefix(original, origin, tokens, position) ==>
                    decoded::payload(tree::lengths(literal@, lcodes as nat), tree::lengths(distance@, dcodes as nat),
                        frame_records::field_bits(fields) + payload::codeword(tree::lengths(literal@, lcodes as nat), 256),
                        original.take(origin as int), original.take(position as int)))
            && state.writer.pending.bytes() == Seq::<u8>::empty() + emitted
            && #[trigger] frame_bits::input_bits(emitted) + frame_bits::buffered_bits(state.writer.bit_buffer, state.writer.bits_valid)
                == frame_bits::buffered_bits(0, 0)
                    + crate::block_header_specs::bits(crate::block_header::BlockType::DynamicTrees, last)
                    + header::wire_bits(codes@, lcodes as nat, dcodes as nat, blcodes as nat, left, right, schedules)
                    + frame_records::field_bits(fields) + payload::codeword(tree::lengths(literal@, lcodes as nat), 256);
    assert(input@.take(0) =~= Seq::<u8>::empty());
    assert(input@.take(input.len() as int) =~= input@);
    assert(decoded::payload(tree::lengths(literal@, lcodes as nat), tree::lengths(distance@, dcodes as nat),
        frame_records::field_bits(fields) + payload::codeword(tree::lengths(literal@, lcodes as nat), 256),
        Seq::<u8>::empty(), input@));
    persistent_symbols_free(symbols);
    let bytes = state.writer.pending.pending();
    reveal(frame_bits::buffered_bits);
    assert(frame_bits::input_bits(bytes@) + frame_bits::buffered_bits(state.writer.bit_buffer, state.writer.bits_valid)
        == crate::block_header_specs::bits(crate::block_header::BlockType::DynamicTrees, last)
            + header::wire_bits(codes@, lcodes as nat, dcodes as nat, blcodes as nat, left, right, schedules)
            + frame_records::field_bits(fields) + payload::codeword(tree::lengths(literal@, lcodes as nat), 256));
    persistent_bit_writer_free(state);
    true
}

struct PersistentDecoderWindow {
    window: Window<'static>,
    release: Tracked<Dealloc>,
}

impl PersistentDecoderWindow {
    // RFC mapping: DEFLATE (RFC 1951), sections 3.1.1, 3.2.3, and 3.2.5 (packed output, history,
    // and symbols).
    // Internal decoder-window owner invariant: history ring and padding match the owned allocation
    // and release authority.
    closed spec fn valid(&self) -> bool {
        self.window.valid() && self.window.owns_storage()
            && self.window.ring_valid() && self.window.storage_initialized()
            && 256 <= self.window.size_spec() <= 32768
            && self.window.capacity_spec() == self.window.size_spec() + 64
            && self.window.have_spec() <= self.window.size_spec()
            && self.window.history().len() == self.window.have_spec()
            && self.release@.addr() == self.window.pointer_spec().addr()
            && self.release@.size() == self.window.capacity_spec()
            && self.release@.align() == 1
            && self.release@.provenance() == self.window.pointer_spec()@.provenance
    }
}

fn persistent_decoder_allocate(bits: usize) -> (result: Option<PersistentDecoderWindow>)
    requires 8 <= bits <= 15,
    ensures result.is_some() ==> result.unwrap().valid()
        && result.unwrap().window.size_spec() == 1usize << bits
        && result.unwrap().window.history() == Seq::<u8>::empty()
        && forall|i: int| 0 <= i < result.unwrap().window.capacity_spec() ==>
            #[trigger] result.unwrap().window.contents()[i] == MemContents::Init(0u8),
{
    let size = 1usize << bits;
    assert(256usize <= size <= 32768usize) by (bit_vector)
        requires 8 <= bits <= 15, size == 1usize << bits;
    let capacity = size + 64;
    vstd::layout::layout_for_type_is_valid::<u8>();
    proof {
        broadcast use vstd::layout::group_layout_axioms, vstd::layout::align_of_u8;
        assert(vstd::layout::align_of::<u8>() == 1);
    }
    let (ptr, Tracked(raw), Tracked(release)) = allocate(capacity, 1);
    if ptr.addr() == 0 || ptr.addr() > usize::MAX - capacity {
        deallocate(ptr, capacity, 1, Tracked(raw), Tracked(release));
        return None;
    }
    let tracked permission = from_raw(raw, ptr, capacity);
    let mut window = unsafe {
        Window::from_raw_parts(ptr, capacity, Tracked(StoragePermission::Owned(permission)))
    };
    window.initialize_storage();
    Some(PersistentDecoderWindow { window, release: Tracked(release) })
}

fn persistent_decoder_append(state: &mut PersistentDecoderWindow, input: &[u8])
    requires old(state).valid(),
    ensures final(state).valid(),
        final(state).window.size_spec() == old(state).window.size_spec(),
        final(state).window.history() == (old(state).window.history() + input@).skip(
            vstd::math::max(0, old(state).window.history().len() + input.len()
                - old(state).window.size_spec())),
        final(state).window.contents().skip(final(state).window.size_spec() as int)
            == old(state).window.contents().skip(old(state).window.size_spec() as int),
{
    let mut working = state.window.take();
    assert!(state.window.is_empty() && state.window.as_slice().is_empty());
    working.append_without_checksum(input);
    state.window = working;
}

fn persistent_decoder_free(state: PersistentDecoderWindow)
    requires state.valid(),
{
    let ghost expected = state.window.contents();
    let mut recovered = Tracked(None);
    let (ptr, capacity) = state.window.into_raw_parts(&mut recovered);
    let tracked mut permission = match recovered.get() {
        Some(permission) => permission,
        None => proof_from_false(),
    };
    assert(permission.view().contents == expected);
    proof { permission.leak_contents(); }
    deallocate(ptr, capacity, 1, Tracked(permission.into_raw()), state.release);
}

fn persistent_decoder_clone(state: &PersistentDecoderWindow) -> (result: Option<PersistentDecoderWindow>)
    requires state.valid(),
    ensures result.is_some() ==> result.unwrap().valid()
        && result.unwrap().window.size_spec() == state.window.size_spec()
        && result.unwrap().window.history() == state.window.history()
        && result.unwrap().window.contents() == state.window.contents(),
{
    let capacity = state.window.size() + 64;
    vstd::layout::layout_for_type_is_valid::<u8>();
    proof {
        broadcast use vstd::layout::group_layout_axioms, vstd::layout::align_of_u8;
        assert(vstd::layout::align_of::<u8>() == 1);
    }
    let (ptr, Tracked(raw), Tracked(release)) = allocate(capacity, 1);
    if ptr.addr() == 0 || ptr.addr() > usize::MAX - capacity {
        deallocate(ptr, capacity, 1, Tracked(raw), Tracked(release));
        return None;
    }
    let tracked permission = from_raw(raw, ptr, capacity);
    let window = unsafe {
        state.window.clone_to(ptr, capacity, Tracked(StoragePermission::Owned(permission)))
    };
    Some(PersistentDecoderWindow { window, release: Tracked(release) })
}

#[verifier::opaque]
// RFC mapping: DEFLATE (RFC 1951), sections 3.1.1, 3.2.3, and 3.2.5 (packed output, history, and
// symbols).
// Models the retained suffix of decoded chunks up to the configured history size for backward
// copies.
spec fn decoder_history(chunks: Seq<&[u8]>, count: nat, size: nat) -> Seq<u8>
    decreases count,
{
    if count == 0 { Seq::empty() } else {
        let appended = decoder_history(chunks, (count - 1) as nat, size) + chunks[count - 1]@;
        appended.skip(vstd::math::max(0, appended.len() - size))
    }
}

fn persistent_decoder_across_calls(bits: usize, chunks: &[&[u8]]) -> bool
    requires 8 <= bits <= 15,
{
    let mut state = match persistent_decoder_allocate(bits) {
        Some(state) => state,
        None => return false,
    };
    let ghost size = state.window.size_spec();
    let ghost padding = state.window.contents().skip(size as int);
    assert(state.window.history() == decoder_history(chunks@, 0, size as nat)) by {
        reveal(decoder_history);
    }
    let mut i = 0;
    while i < chunks.len()
        invariant i <= chunks.len(), state.valid(), state.window.size_spec() == size,
            state.window.history() == decoder_history(chunks@, i as nat, size as nat),
            state.window.contents().skip(size as int) == padding,
        decreases chunks.len() - i,
    {
        persistent_decoder_append(&mut state, chunks[i]);
        assert(state.window.history() == decoder_history(chunks@, (i + 1) as nat, size as nat)) by {
            reveal(decoder_history);
        }
        i += 1;
    }
    if let Some(copy) = persistent_decoder_clone(&state) {
        assert(copy.window.history() == decoder_history(chunks@, chunks.len() as nat, size as nat));
        persistent_decoder_free(state);
        persistent_decoder_free(copy);
    } else {
        persistent_decoder_free(state);
    }
    true
}

impl PersistentHashTables {
    // RFC mapping: DEFLATE (RFC 1951), sections 3.1.1, 3.2.3, and 3.2.5 (packed output, history,
    // and symbols).
    // Internal hash-table owner invariant: head/link storage matches release authority. Section 4
    // describes hash search only as non-normative guidance.
    closed spec fn valid(&self) -> bool {
        self.head.valid() && self.prev.valid()
            && self.head.owns_storage() && self.prev.owns_storage()
            && self.head_release@.addr() == self.head.pointer_spec().addr()
            && self.head_release@.size() == 131072
            && self.head_release@.align() == vstd::layout::align_of::<u16>()
            && self.head_release@.provenance() == self.head.pointer_spec()@.provenance
            && self.prev_release@.addr() == self.prev.pointer_spec().addr()
            && self.prev_release@.size() == 2 * self.prev.capacity_spec()
            && self.prev_release@.align() == vstd::layout::align_of::<u16>()
            && self.prev_release@.provenance() == self.prev.pointer_spec()@.provenance
    }
}

fn persistent_tables_allocate(capacity: usize) -> (result: Option<PersistentHashTables>)
    requires 256 <= capacity <= 32768, capacity % 64 == 0,
    ensures result.is_some() ==> result.unwrap().valid()
        && result.unwrap().prev.capacity_spec() == capacity
        && result.unwrap().head.values() == Seq::new(65536, |_: int| 0u16)
        && result.unwrap().prev.values() == Seq::new(capacity as nat, |_: int| 0u16),
{
    let byte_count = capacity * 2;
    let alignment = core::mem::align_of::<u16>();
    vstd::layout::layout_for_type_is_valid::<u16>();
    proof {
        broadcast use vstd::layout::group_layout_axioms;
        assert(vstd::layout::size_of::<u16>() == 2);
        if alignment > 2 {
            vstd::arithmetic::div_mod::lemma_small_mod(2, alignment as nat);
        }
        assert(0 < alignment <= 2);
        vstd::arithmetic::div_mod::lemma_mod_bound(isize::MAX as int, alignment as int);
        vstd::arithmetic::div_mod::lemma_mul_mod_noop_right(65536, 2, alignment as int);
        vstd::arithmetic::div_mod::lemma_mul_mod_noop_right(capacity as int, 2, alignment as int);
    }
    let (head_ptr, Tracked(head_raw), Tracked(head_release)) = allocate(131072, alignment);
    let (prev_ptr, Tracked(prev_raw), Tracked(prev_release)) = allocate(byte_count, alignment);
    if head_ptr.addr() == 0 || head_ptr.addr() > usize::MAX - 131072
        || prev_ptr.addr() == 0 || prev_ptr.addr() > usize::MAX - byte_count {
        deallocate(head_ptr, 131072, alignment, Tracked(head_raw), Tracked(head_release));
        deallocate(prev_ptr, byte_count, alignment, Tracked(prev_raw), Tracked(prev_release));
        return None;
    }
    let typed_head = head_ptr as *mut u16;
    let typed_prev = prev_ptr as *mut u16;
    let tracked mut head_permission = from_raw(head_raw, typed_head, 65536);
    let tracked mut prev_permission = from_raw(prev_raw, typed_prev, capacity);
    {
        let cells = slice_uninit_mut(
            typed_head as *mut MaybeUninit<u16>, 65536, Ghost(0), Tracked(&mut head_permission));
        let mut i = 0;
        while i < 65536
            invariant cells.len() == 65536, i <= 65536,
                forall|j: int| 0 <= j < i ==>
                    #[trigger] cells@[j].mem_contents() == MemContents::Init(0u16),
            decreases 65536 - i,
        {
            cells[i] = MaybeUninit::new(0u16);
            i += 1;
        }
    }
    {
        let cells = slice_uninit_mut(
            typed_prev as *mut MaybeUninit<u16>, capacity, Ghost(0), Tracked(&mut prev_permission));
        let mut i = 0;
        while i < capacity
            invariant cells.len() == capacity, i <= capacity,
                forall|j: int| 0 <= j < i ==>
                    #[trigger] cells@[j].mem_contents() == MemContents::Init(0u16),
            decreases capacity - i,
        {
            cells[i] = MaybeUninit::new(0u16);
            i += 1;
        }
    }
    assert forall|i: int| 0 <= i < 65536 implies
        #[trigger] head_permission.view().contents[i] == MemContents::Init(0u16) by {}
    assert forall|i: int| 0 <= i < capacity implies
        #[trigger] prev_permission.view().contents[i] == MemContents::Init(0u16) by {}
    let head = unsafe {
        crate::hash_head::HashHead::<65536>::from_ptr(
            typed_head as *mut [u16; 65536], Tracked(StoragePermission::Owned(head_permission)))
    };
    let prev = unsafe {
        crate::hash_chain::HashChain::from_raw_parts(
            typed_prev, capacity, Tracked(StoragePermission::Owned(prev_permission)))
    };
    proof { head.storage_values(); prev.storage_values(); }
    assert(head.values() =~= Seq::new(65536, |_: int| 0u16)) by {
        assert forall|i: int| 0 <= i < 65536 implies head.values()[i] == 0 by {
            assert(head.contents()[i] == MemContents::Init(0u16));
        }
    }
    assert(prev.values() =~= Seq::new(capacity as nat, |_: int| 0u16)) by {
        assert forall|i: int| 0 <= i < capacity implies prev.values()[i] == 0 by {
            assert(prev.contents()[i] == MemContents::Init(0u16));
        }
    }
    Some(PersistentHashTables {
        head, prev, head_release: Tracked(head_release), prev_release: Tracked(prev_release),
    })
}

fn persistent_tables_free(state: PersistentHashTables)
    requires state.valid(),
{
    proof { state.prev.storage_values(); }
    let ghost expected_head = state.head.contents();
    let ghost expected_prev = state.prev.contents();
    let mut recovered_head = Tracked(None);
    let mut recovered_prev = Tracked(None);
    let (head_ptr, head_capacity) = state.head.into_owned_raw_parts(&mut recovered_head);
    let (prev_ptr, prev_capacity) = state.prev.into_owned_raw_parts(&mut recovered_prev);
    let tracked mut head_permission = match recovered_head.get() {
        Some(permission) => permission,
        None => proof_from_false(),
    };
    let tracked mut prev_permission = match recovered_prev.get() {
        Some(permission) => permission,
        None => proof_from_false(),
    };
    assert(head_permission.view().contents == expected_head);
    assert(prev_permission.view().contents == expected_prev);
    proof {
        broadcast use vstd::layout::group_layout_axioms;
        head_permission.leak_contents();
        prev_permission.leak_contents();
    }
    let alignment = core::mem::align_of::<u16>();
    deallocate(head_ptr as *mut u8, head_capacity * 2, alignment,
        Tracked(head_permission.into_raw()), state.head_release);
    deallocate(prev_ptr as *mut u8, prev_capacity * 2, alignment,
        Tracked(prev_permission.into_raw()), state.prev_release);
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.1.1, 3.2.3, and 3.2.5 (packed output, history, and
// symbols).
// Internal choice between standard and rolling hash-batch models, related to the non-normative
// search guidance in section 4.
spec fn table_batch(
    bytes: Seq<u8>, position: int, mask: usize, heads: Seq<u16>, links: Seq<u16>,
    history: u32, count: nat, rolling: bool,
) -> (Seq<u16>, Seq<u16>, u32) {
    if rolling {
        crate::hash_roll_batch::prefix(bytes, position, mask, heads, links, history, count)
    } else {
        let tables = crate::hash_batch::prefix(bytes, position, mask, heads, links, count);
        (tables.0, tables.1, history)
    }
}

fn persistent_tables_batch(
    state: &mut PersistentHashTables, window: &crate::encoder_window_owned::Window<'_>,
    history: &mut u32, position: usize, count: usize, rolling: bool,
)
    requires old(state).valid(), window.valid(), window.storage_initialized(),
        window.capacity_spec() <= 65536,
        position as int + count + 3 <= window.capacity_spec(),
    ensures final(state).valid(),
        final(state).prev.capacity_spec() == old(state).prev.capacity_spec(),
        (final(state).head.values(), final(state).prev.values(), *final(history))
            == table_batch(window.values(), position as int,
                (old(state).prev.capacity_spec() - 1) as usize,
                old(state).head.values(), old(state).prev.values(), *old(history), count as nat, rolling),
        crate::hash_batch::past(old(state).head.values(), position as int)
            && crate::hash_batch::past(old(state).prev.values(), position as int)
            ==> crate::hash_batch::past(final(state).head.values(), position as int + count)
                && crate::hash_batch::past(final(state).prev.values(), position as int + count),
{
    proof { state.prev.storage_values(); }
    let mask = state.prev.len() - 1;
    if rolling {
        crate::hash_roll_batch::insert(window, &mut state.head, &mut state.prev,
            history, position, count, mask);
    } else {
        let processed = crate::hash_batch::standard(
            window, &mut state.head, &mut state.prev, position, count, mask);
        assert!(processed == count);
    }
}

#[verifier::opaque]
// RFC mapping: DEFLATE (RFC 1951), sections 3.1.1, 3.2.3, and 3.2.5 (packed output, history, and
// symbols).
// Internal scheduling measure: accumulates hash-insertion requests up to a limit. Hash batching is
// not an RFC requirement.
spec fn requested_hashes(requests: Seq<usize>, count: nat, limit: nat) -> nat
    decreases count,
{
    if count == 0 { 0 } else {
        vstd::math::min(limit as int,
            requested_hashes(requests, (count - 1) as nat, limit) + requests[count - 1]) as nat
    }
}

fn persistent_tables_across_calls(
    input: &[u8], bits: usize, requests: &[usize], initial: u32, rolling: bool,
) -> (result: Option<usize>)
    requires 8 <= bits <= 15, input.len() as int == 2 * (1usize << bits) as int,
    ensures result.is_some() ==> result.unwrap()
        == requested_hashes(requests@, requests.len() as nat, (input.len() - 3) as nat),
{
    let capacity = 1usize << bits;
    assert(256usize <= capacity <= 32768usize && capacity % 64usize == 0) by (bit_vector)
        requires 8 <= bits <= 15, capacity == 1usize << bits;
    let window = match persistent_window_allocate(input, bits) {
        Some(window) => window,
        None => return None,
    };
    let mut tables = match persistent_tables_allocate(capacity) {
        Some(tables) => tables,
        None => { persistent_window_free(window); return None; },
    };
    let ghost heads = tables.head.values();
    let ghost links = tables.prev.values();
    let mask = capacity - 1;
    let mut history = initial;
    let mut position = 0usize;
    let mut i = 0;
    assert((tables.head.values(), tables.prev.values(), history)
        == table_batch(input@, 0, mask, heads, links, initial, 0, rolling)) by {
        reveal(crate::hash_batch::prefix);
        reveal(crate::hash_roll_batch::prefix);
    }
    assert(crate::hash_batch::past(tables.head.values(), 0)
        && crate::hash_batch::past(tables.prev.values(), 0)) by {
        reveal(crate::hash_batch::past);
    }
    assert(position == requested_hashes(requests@, 0, (input.len() - 3) as nat)) by {
        reveal(requested_hashes);
    }
    while i < requests.len()
        invariant i <= requests.len(), window.valid(), tables.valid(),
            window.window.values() == input@, window.window.capacity_spec() == input.len(),
            input.len() <= 65536, position + 3 <= input.len(),
            tables.prev.capacity_spec() == capacity, mask == capacity - 1,
            position == requested_hashes(requests@, i as nat, (input.len() - 3) as nat),
            (tables.head.values(), tables.prev.values(), history)
                == table_batch(input@, 0, mask, heads, links, initial, position as nat, rolling),
            crate::hash_batch::past(tables.head.values(), position as int),
            crate::hash_batch::past(tables.prev.values(), position as int),
        decreases requests.len() - i,
    {
        let count = core::cmp::min(requests[i], input.len() - position - 3);
        persistent_tables_batch(&mut tables, &window.window, &mut history, position, count, rolling);
        proof {
            if rolling {
                crate::hash_roll_batch::prefix_split(
                    input@, 0, mask, heads, links, initial, position as nat, count as nat);
            } else {
                crate::hash_batch::prefix_split(
                    input@, 0, mask, heads, links, position as nat, count as nat);
            }
            reveal(requested_hashes);
        }
        position += count;
        i += 1;
    }
    persistent_tables_free(tables);
    persistent_window_free(window);
    Some(position)
}

fn hash_batch_allocate_release(
    input: &[u8], bits: usize, left: usize, right: usize, initial: u32, rolling: bool,
) -> bool
    requires 8 <= bits <= 15, input.len() as int == 2 * (1usize << bits) as int,
        left as int + right + 3 <= input.len(),
{
    let prev_capacity = 1usize << bits;
    assert(256usize <= prev_capacity <= 32768usize && prev_capacity % 64usize == 0) by (bit_vector)
        requires 8 <= bits <= 15, prev_capacity == 1usize << bits;
    let capacity = prev_capacity * 2;
    let mask = prev_capacity - 1;
    vstd::layout::layout_for_type_is_valid::<u8>();
    vstd::layout::layout_for_type_is_valid::<u16>();
    let alignment = core::mem::align_of::<u16>();
    proof {
        broadcast use vstd::layout::group_layout_axioms;
        assert(vstd::layout::size_of::<u16>() == 2);
        if alignment > 2 {
            vstd::arithmetic::div_mod::lemma_small_mod(2, alignment as nat);
        }
        assert(0 < alignment <= 2);
        vstd::arithmetic::div_mod::lemma_mod_bound(isize::MAX as int, alignment as int);
        vstd::arithmetic::div_mod::lemma_mul_mod_noop_right(65536, 2, alignment as int);
        vstd::arithmetic::div_mod::lemma_mul_mod_noop_right(prev_capacity as int, 2, alignment as int);
        vstd::arithmetic::div_mod::lemma_mod_is_zero(1, vstd::layout::align_of::<u8>());
    }
    let (window_ptr, Tracked(window_raw), Tracked(window_dealloc)) = allocate(capacity, 1);
    let (head_ptr, Tracked(head_raw), Tracked(head_dealloc)) = allocate(131072, alignment);
    let (prev_ptr, Tracked(prev_raw), Tracked(prev_dealloc)) = allocate(capacity, alignment);
    if window_ptr.addr() == 0 || window_ptr.addr() > usize::MAX - capacity
        || head_ptr.addr() == 0 || head_ptr.addr() > usize::MAX - 131072
        || prev_ptr.addr() == 0 || prev_ptr.addr() > usize::MAX - capacity {
        deallocate(window_ptr, capacity, 1, Tracked(window_raw), Tracked(window_dealloc));
        deallocate(head_ptr, 131072, alignment, Tracked(head_raw), Tracked(head_dealloc));
        deallocate(prev_ptr, capacity, alignment, Tracked(prev_raw), Tracked(prev_dealloc));
        return false;
    }
    let typed_head = head_ptr as *mut u16;
    let typed_prev = prev_ptr as *mut u16;
    let tracked mut window_permission = from_raw(window_raw, window_ptr, capacity);
    let tracked mut head_permission = from_raw(head_raw, typed_head, 65536);
    let tracked mut prev_permission = from_raw(prev_raw, typed_prev, prev_capacity);
    {
        let bytes = slice_uninit_mut(
            window_ptr as *mut MaybeUninit<u8>, capacity, Ghost(0), Tracked(&mut window_permission));
        let mut filled = 0;
        let remaining = crate::stored_copy::append(bytes, &mut filled, input, capacity);
        assert!(remaining == 0 && filled == capacity);
        assert forall|i: int| 0 <= i < capacity implies
            #[trigger] bytes@[i].mem_contents() == MemContents::Init(input@[i]) by {}
    }
    {
        let cells = slice_uninit_mut(
            typed_head as *mut MaybeUninit<u16>, 65536, Ghost(0), Tracked(&mut head_permission));
        let mut i = 0;
        while i < 65536
            invariant cells.len() == 65536, i <= 65536,
                forall|j: int| 0 <= j < i ==>
                    #[trigger] cells@[j].mem_contents() == MemContents::Init(0u16),
            decreases 65536 - i,
        {
            cells[i] = MaybeUninit::new(0u16);
            i += 1;
        }
    }
    {
        let cells = slice_uninit_mut(
            typed_prev as *mut MaybeUninit<u16>, prev_capacity, Ghost(0), Tracked(&mut prev_permission));
        let mut i = 0;
        while i < prev_capacity
            invariant cells.len() == prev_capacity, i <= prev_capacity,
                forall|j: int| 0 <= j < i ==>
                    #[trigger] cells@[j].mem_contents() == MemContents::Init(0u16),
            decreases prev_capacity - i,
        {
            cells[i] = MaybeUninit::new(0u16);
            i += 1;
        }
    }
    assert forall|i: int| 0 <= i < capacity implies
        #[trigger] window_permission.view().contents[i] == MemContents::Init(input@[i]) by {}
    assert forall|i: int| 0 <= i < 65536 implies
        #[trigger] head_permission.view().contents[i] == MemContents::Init(0u16) by {}
    assert forall|i: int| 0 <= i < prev_capacity implies
        #[trigger] prev_permission.view().contents[i] == MemContents::Init(0u16) by {}
    let ghost heads = Seq::new(65536, |_: int| 0u16);
    let ghost links = Seq::new(prev_capacity as nat, |_: int| 0u16);
    let ghost expected = if rolling {
        crate::hash_roll_batch::prefix(input@, 0, mask, heads, links, initial, (left + right) as nat)
    } else {
        let tables = crate::hash_batch::prefix(input@, 0, mask, heads, links, (left + right) as nat);
        (tables.0, tables.1, initial)
    };
    let ghost last_window;
    let ghost last_head;
    let ghost last_prev;
    {
        let window = unsafe {
            crate::encoder_window_owned::Window::from_raw_parts(
                window_ptr, bits, Tracked(StoragePermission::Borrowed(&mut window_permission)))
        };
        let mut head = unsafe {
            crate::hash_head::HashHead::<65536>::from_ptr(
                typed_head as *mut [u16; 65536],
                Tracked(StoragePermission::Borrowed(&mut head_permission)))
        };
        let mut prev = unsafe {
            crate::hash_chain::HashChain::from_raw_parts(
                typed_prev, prev_capacity, Tracked(StoragePermission::Borrowed(&mut prev_permission)))
        };
        proof { window.storage_values(); head.storage_values(); prev.storage_values(); }
        assert(window.values() =~= input@) by {
            assert forall|i: int| 0 <= i < capacity implies window.values()[i] == input@[i] by {
                assert(window.contents()[i] == MemContents::Init(input@[i]));
            }
        }
        assert(head.values() =~= heads) by {
            assert forall|i: int| 0 <= i < 65536 implies head.values()[i] == 0 by {
                assert(head.contents()[i] == MemContents::Init(0u16));
            }
        }
        assert(prev.values() =~= links) by {
            assert forall|i: int| 0 <= i < prev_capacity implies prev.values()[i] == 0 by {
                assert(prev.contents()[i] == MemContents::Init(0u16));
            }
        }
        let mut history = initial;
        assert(crate::hash_batch::past(head.values(), 0)
            && crate::hash_batch::past(prev.values(), 0)) by {
            reveal(crate::hash_batch::past);
        }
        if rolling {
            hash_rolling_batch_split(&window, &mut head, &mut prev, &mut history, 0, left, right, mask);
        } else {
            hash_standard_batch_split(&window, &mut head, &mut prev, 0, left, right, mask);
        }
        assert((head.values(), prev.values(), history) == expected);
        assert(crate::hash_batch::past(head.values(), left as int + right)
            && crate::hash_batch::past(prev.values(), left as int + right));
        proof {
            head.storage_values();
            prev.storage_values();
            reveal(crate::hash_batch::past);
            assert forall|i: int| 0 <= i < 65536 implies
                #[trigger] head.values()[i] == 0
                    || (head.values()[i] as int) < left as int + right by {}
            assert forall|i: int| 0 <= i < prev_capacity implies
                #[trigger] prev.values()[i] == 0
                    || (prev.values()[i] as int) < left as int + right by {}
            window.release_frame();
            head.release_frame();
            prev.release_frame();
            last_window = window;
            last_head = head;
            last_prev = prev;
        }
    }
    assert(has_resolved(last_window) && has_resolved(last_head) && has_resolved(last_prev));
    assert forall|i: int| 0 <= i < capacity implies
        #[trigger] window_permission.view().contents[i] == MemContents::Init(input@[i]) by {}
    assert forall|i: int| 0 <= i < 65536 implies
        #[trigger] head_permission.view().contents[i] == MemContents::Init(expected.0[i]) by {}
    assert forall|i: int| 0 <= i < prev_capacity implies
        #[trigger] prev_permission.view().contents[i] == MemContents::Init(expected.1[i]) by {}
    proof {
        window_permission.leak_contents();
        head_permission.leak_contents();
        prev_permission.leak_contents();
    }
    deallocate(window_ptr, capacity, 1, Tracked(window_permission.into_raw()), Tracked(window_dealloc));
    deallocate(head_ptr, 131072, alignment, Tracked(head_permission.into_raw()), Tracked(head_dealloc));
    deallocate(prev_ptr, capacity, alignment, Tracked(prev_permission.into_raw()), Tracked(prev_dealloc));
    true
}

fn hash_rolling_batch_split(
    window: &crate::encoder_window_owned::Window<'_>,
    head: &mut crate::hash_head::HashHead<'_, 65536>,
    prev: &mut crate::hash_chain::HashChain<'_>,
    history: &mut u32,
    position: usize,
    left: usize,
    right: usize,
    mask: usize,
)
    requires window.valid(), window.storage_initialized(),
        window.capacity_spec() <= 65536,
        position as int + left + right + crate::tree_parameters::STD_MIN_MATCH - 1
            <= window.capacity_spec(),
        old(head).valid(), old(prev).valid(), mask < old(prev).capacity_spec(),
    ensures final(head).valid(), final(prev).valid(),
        final(head).pointer_spec() == old(head).pointer_spec(),
        final(prev).pointer_spec() == old(prev).pointer_spec(),
        final(prev).capacity_spec() == old(prev).capacity_spec(),
        final(head).released() == old(head).released(),
        final(prev).released() == old(prev).released(),
        (final(head).values(), final(prev).values(), *final(history))
            == crate::hash_roll_batch::prefix(
                window.values(), position as int, mask,
                old(head).values(), old(prev).values(), *old(history), (left + right) as nat),
        crate::hash_batch::past(old(head).values(), position as int)
            && crate::hash_batch::past(old(prev).values(), position as int)
            ==> crate::hash_batch::past(final(head).values(), position as int + left + right)
                && crate::hash_batch::past(final(prev).values(), position as int + left + right),
{
    let ghost heads = head.values();
    let ghost links = prev.values();
    let ghost original_history = *history;
    crate::hash_roll_batch::insert(window, head, prev, history, position, left, mask);
    crate::hash_roll_batch::insert(window, head, prev, history, position + left, right, mask);
    proof {
        crate::hash_roll_batch::prefix_split(
            window.values(), position as int, mask,
            heads, links, original_history, left as nat, right as nat);
    }
}

fn hash_standard_batch_split(
    window: &crate::encoder_window_owned::Window<'_>,
    head: &mut crate::hash_head::HashHead<'_, 65536>,
    prev: &mut crate::hash_chain::HashChain<'_>,
    position: usize,
    left: usize,
    right: usize,
    mask: usize,
)
    requires window.valid(), window.storage_initialized(),
        window.capacity_spec() <= 65536,
        position as int + left + right + 3 <= window.capacity_spec(),
        old(head).valid(), old(prev).valid(), mask < old(prev).capacity_spec(),
    ensures final(head).valid(), final(prev).valid(),
        final(head).pointer_spec() == old(head).pointer_spec(),
        final(prev).pointer_spec() == old(prev).pointer_spec(),
        final(prev).capacity_spec() == old(prev).capacity_spec(),
        final(head).released() == old(head).released(),
        final(prev).released() == old(prev).released(),
        (final(head).values(), final(prev).values()) == crate::hash_batch::prefix(
            window.values(), position as int, mask,
            old(head).values(), old(prev).values(), (left + right) as nat),
        crate::hash_batch::past(old(head).values(), position as int)
            && crate::hash_batch::past(old(prev).values(), position as int)
            ==> crate::hash_batch::past(final(head).values(), position as int + left + right)
                && crate::hash_batch::past(final(prev).values(), position as int + left + right),
{
    let ghost heads = head.values();
    let ghost links = prev.values();
    let first = crate::hash_batch::standard(window, head, prev, position, left, mask);
    assert!(first == left);
    let second = crate::hash_batch::standard(window, head, prev, position + left, right, mask);
    assert!(second == right);
    proof {
        crate::hash_batch::prefix_split(
            window.values(), position as int, mask, heads, links, left as nat, right as nat);
    }
}

fn hash_value_insert(
    head: &mut crate::hash_head::HashHead<'_, 65536>,
    prev: &mut crate::hash_chain::HashChain<'_>,
    history: u32,
    value: u32,
    position: usize,
    rolling: bool,
) -> u16
    requires old(head).valid(), old(prev).valid(),
    ensures final(head).valid(), final(prev).valid(),
        final(head).pointer_spec() == old(head).pointer_spec(),
        final(prev).pointer_spec() == old(prev).pointer_spec(),
        final(prev).capacity_spec() == old(prev).capacity_spec(),
        final(head).released() == old(head).released(),
        final(prev).released() == old(prev).released(),
{
    proof { head.storage_values(); prev.storage_values(); }
    let ghost original_heads = head.values();
    let ghost original_links = prev.values();
    let hash = if rolling {
        crate::hash_value::rolling_index(history, value)
    } else {
        crate::hash_value::standard_index(value)
    };
    let mask = prev.len() - 1;
    let index = position & mask;
    let old_head = head.as_slice()[hash as usize];
    let prior_head = if rolling {
        let mut rolling_history = history;
        let prior = crate::hash_insert::insert_rolling(
            head, prev, &mut rolling_history, position, mask, value);
        assert!(rolling_history == hash);
        prior
    } else {
        crate::hash_insert::insert_standard(head, prev, position, mask, value)
    };
    assert!(prior_head == old_head);
    assert!(head.as_slice()[hash as usize] == position as u16);
    proof { head.storage_values(); prev.storage_values(); }
    assert forall|i: int| 0 <= i < 65536 implies #[trigger] head.values()[i] ==
        if i == hash { position as u16 } else { original_heads[i] } by {}
    assert forall|i: int| 0 <= i < prev.capacity_spec() implies #[trigger] prev.values()[i] ==
        if old_head != position as u16 && i == index { old_head } else { original_links[i] } by {}
    prior_head
}

fn hash_insert_twice<const N: usize>(
    head: &mut crate::hash_head::HashHead<'_, N>,
    prev: &mut crate::hash_chain::HashChain<'_>,
    hash: usize,
    index: usize,
    position: u16,
) -> u16
    requires old(head).valid(), old(prev).valid(),
        hash < N, index < old(prev).capacity_spec(),
    ensures final(head).valid(), final(prev).valid(),
        final(head).pointer_spec() == old(head).pointer_spec(),
        final(prev).pointer_spec() == old(prev).pointer_spec(),
        final(prev).capacity_spec() == old(prev).capacity_spec(),
        final(head).released() == old(head).released(),
        final(prev).released() == old(prev).released(),
{
    proof { head.storage_values(); prev.storage_values(); }
    let ghost original_heads = head.values();
    let ghost original_links = prev.values();
    let original_link = prev.as_slice()[index];
    let previous = crate::hash_insert::insert(head, prev, hash, index, position);
    assert!(head.as_slice()[hash] == position);
    assert!(prev.as_slice()[index] == if previous != position {
        previous
    } else { original_link });
    proof { head.storage_values(); prev.storage_values(); }
    let ghost inserted_heads = head.values();
    let ghost inserted_links = prev.values();
    let repeated = crate::hash_insert::insert(head, prev, hash, index, position);
    assert!(repeated == position);
    proof { head.storage_values(); prev.storage_values(); }
    assert(head.values() =~= inserted_heads);
    assert(prev.values() =~= inserted_links);
    assert forall|i: int| 0 <= i < N implies #[trigger] head.values()[i] ==
        if i == hash { position } else { original_heads[i] } by {}
    assert forall|i: int| 0 <= i < prev.capacity_spec() implies #[trigger] prev.values()[i] ==
        if previous != position && i == index { previous } else { original_links[i] } by {}
    previous
}

fn hash_head_clear_release<const N: usize>(input: &[u16], wsize: u16) -> bool
    requires input.len() == N, 256 <= N <= 65536, N % 64 == 0,
{
    let byte_count = N * 2;
    let alignment = core::mem::align_of::<u16>();
    vstd::layout::layout_for_type_is_valid::<u16>();
    proof {
        broadcast use vstd::layout::group_layout_axioms;
        assert(vstd::layout::size_of::<u16>() == 2);
        if alignment > 2 {
            vstd::arithmetic::div_mod::lemma_small_mod(2, alignment as nat);
        }
        assert(0 < alignment <= 2);
        vstd::arithmetic::div_mod::lemma_mod_bound(isize::MAX as int, alignment as int);
        vstd::arithmetic::div_mod::lemma_mul_mod_noop_right(N as int, 2, alignment as int);
        vstd::arithmetic::div_mod::lemma_mod_mod(N as int, 32, 2);
    }
    let (ptr, Tracked(raw), Tracked(dealloc)) = allocate(byte_count, alignment);
    if ptr.addr() == 0 || ptr.addr() > usize::MAX - byte_count {
        deallocate(ptr, byte_count, alignment, Tracked(raw), Tracked(dealloc));
        return false;
    }
    let typed = ptr as *mut u16;
    let tracked mut permission = from_raw(raw, typed, N);
    {
        let bytes = slice_uninit_mut(
            typed as *mut MaybeUninit<u16>, N, Ghost(0), Tracked(&mut permission));
        let mut i = 0;
        while i < N
            invariant bytes.len() == N, input.len() == N, i <= N,
                forall|j: int| 0 <= j < i ==>
                    #[trigger] bytes@[j].mem_contents() == MemContents::Init(input@[j]),
            decreases N - i,
        {
            bytes[i] = MaybeUninit::new(input[i]);
            i += 1;
        }
    }
    assert forall|i: int| 0 <= i < N implies
        #[trigger] permission.view().contents[i] == MemContents::Init(input@[i]) by {}
    let ghost last_owner;
    {
        let mut head = unsafe {
            crate::hash_head::HashHead::<N>::from_ptr(
                typed as *mut [u16; N], Tracked(StoragePermission::Borrowed(&mut permission)))
        };
        assert!(head.as_ptr() == typed as *const [u16; N]);
        proof { head.storage_values(); }
        assert(head.values() =~= input@) by {
            assert forall|i: int| 0 <= i < N implies head.values()[i] == input@[i] by {
                assert(head.contents()[i] == MemContents::Init(input@[i]));
            }
        }
        {
            let table = head.as_mut_slice();
            crate::hash_slide::generic_slide_hash_chain::<32>(table, wsize);
        }
        proof { head.storage_values(); }
        let table = head.as_slice();
        assert forall|i: int| 0 <= i < N implies
            #[trigger] table@[i] as int == if input@[i] >= wsize {
                input@[i] as int - wsize
            } else { 0 } by {
            assert(head.contents()[i] == MemContents::Init(table@[i]));
        }
        head.clear();
        proof {
            head.storage_values();
            head.release_frame();
            last_owner = head;
        }
    }
    assert(has_resolved(last_owner));
    assert forall|i: int| 0 <= i < N implies
        #[trigger] permission.view().contents[i] == MemContents::Init(0u16) by {}
    proof { permission.leak_contents(); }
    deallocate(ptr, byte_count, alignment, Tracked(permission.into_raw()), Tracked(dealloc));
    true
}

fn hash_chain_slide_release(input: &[u16], wsize: u16) -> bool
    requires 256 <= input.len() <= 32768, input.len() % 64 == 0,
{
    let capacity = input.len();
    let byte_count = capacity * 2;
    let alignment = core::mem::align_of::<u16>();
    vstd::layout::layout_for_type_is_valid::<u16>();
    proof {
        broadcast use vstd::layout::group_layout_axioms;
        assert(vstd::layout::size_of::<u16>() == 2);
        if alignment > 2 {
            vstd::arithmetic::div_mod::lemma_small_mod(2, alignment as nat);
        }
        assert(0 < alignment <= 2);
        vstd::arithmetic::div_mod::lemma_mod_bound(isize::MAX as int, alignment as int);
        vstd::arithmetic::div_mod::lemma_mul_mod_noop_right(capacity as int, 2, alignment as int);
        vstd::arithmetic::div_mod::lemma_mod_mod(capacity as int, 32, 2);
    }
    let (ptr, Tracked(raw), Tracked(dealloc)) = allocate(byte_count, alignment);
    if ptr.addr() == 0 || ptr.addr() > usize::MAX - byte_count {
        deallocate(ptr, byte_count, alignment, Tracked(raw), Tracked(dealloc));
        return false;
    }
    let typed = ptr as *mut u16;
    let tracked mut permission = from_raw(raw, typed, capacity);
    {
        let bytes = slice_uninit_mut(
            typed as *mut MaybeUninit<u16>, capacity, Ghost(0), Tracked(&mut permission));
        let mut i = 0;
        while i < capacity
            invariant bytes.len() == capacity, input.len() == capacity, i <= capacity,
                forall|j: int| 0 <= j < i ==>
                    #[trigger] bytes@[j].mem_contents() == MemContents::Init(input@[j]),
            decreases capacity - i,
        {
            bytes[i] = MaybeUninit::new(input[i]);
            i += 1;
        }
    }
    assert forall|i: int| 0 <= i < capacity implies
        #[trigger] permission.view().contents[i] == MemContents::Init(input@[i]) by {}
    let ghost last_owner;
    {
        let mut chain = unsafe {
            crate::hash_chain::HashChain::from_raw_parts(
                typed, capacity, Tracked(StoragePermission::Borrowed(&mut permission)))
        };
        assert!(chain.len() == capacity && chain.as_ptr() == typed as *const u16);
        proof { chain.storage_values(); }
        assert(chain.values() =~= input@) by {
            assert forall|i: int| 0 <= i < capacity implies chain.values()[i] == input@[i] by {
                assert(chain.contents()[i] == MemContents::Init(input@[i]));
            }
        }
        {
            let table = chain.as_mut_slice();
            crate::hash_slide::generic_slide_hash_chain::<32>(table, wsize);
        }
        proof { chain.storage_values(); }
        let table = chain.as_slice();
        assert forall|i: int| 0 <= i < capacity implies
            #[trigger] table@[i] as int == if input@[i] >= wsize {
                input@[i] as int - wsize
            } else { 0 } by {
            assert(chain.contents()[i] == MemContents::Init(table@[i]));
        }
        proof {
            chain.release_frame();
            last_owner = chain;
        }
    }
    assert(has_resolved(last_owner));
    assert forall|i: int| 0 <= i < capacity implies
        #[trigger] permission.view().contents[i].value() as int == if input@[i] >= wsize {
            input@[i] as int - wsize
        } else { 0 } by {}
    proof { permission.leak_contents(); }
    deallocate(ptr, byte_count, alignment, Tracked(permission.into_raw()), Tracked(dealloc));
    true
}

fn encoder_window_borrow_release(first: u8, last: u8) -> bool {
    assert(1usize << 8usize == 256usize) by (bit_vector);
    let capacity = 512usize;
    vstd::layout::layout_for_type_is_valid::<u8>();
    proof {
        vstd::arithmetic::div_mod::lemma_mod_is_zero(1, vstd::layout::align_of::<u8>());
    }
    let (ptr, Tracked(raw), Tracked(dealloc)) = allocate(capacity, 1);
    if ptr.addr() == 0 || ptr.addr() > usize::MAX - capacity {
        deallocate(ptr, capacity, 1, Tracked(raw), Tracked(dealloc));
        return false;
    }
    let tracked mut permission = from_raw(raw, ptr, capacity);
    {
        let bytes = slice_uninit_mut(
            ptr as *mut MaybeUninit<u8>, capacity, Ghost(0), Tracked(&mut permission));
        crate::match_fill::fill_region(bytes, MaybeUninit::new(0));
    }
    assert forall|i: int| 0 <= i < capacity implies
        #[trigger] permission.view().contents[i] == MemContents::Init(0u8) by {}
    let ghost last_owner;
    {
        let mut window = unsafe {
            crate::encoder_window_owned::Window::from_raw_parts(
                ptr, 8, Tracked(StoragePermission::Borrowed(&mut permission)))
        };
        assert!(window.capacity() == capacity && window.as_ptr() == ptr as *const u8);
        proof { window.storage_values(); }
        assert forall|i: int| 0 <= i < capacity implies #[trigger] window.values()[i] == 0 by {
            assert(window.contents()[i] == MemContents::Init(0u8));
        }
        {
            let bytes = window.filled_mut();
            assert forall|i: int| 0 <= i < capacity implies #[trigger] bytes@[i] == 0 by {}
            bytes[0] = first;
            bytes[capacity - 1] = last;
        }
        proof { window.storage_values(); }
        assert(window.contents()[0] == MemContents::Init(first));
        assert(window.contents()[capacity - 1] == MemContents::Init(last));
        let bytes = window.filled();
        assert!(bytes[0] == first && bytes[capacity - 1] == last);
        assert forall|i: int| 1 <= i < capacity - 1 implies #[trigger] bytes@[i] == 0 by {
            assert(window.contents()[i] == MemContents::Init(0u8));
        }
        assert!(crate::hash_input::standard_value(&window, 0) == first as u32);
        assert!(crate::hash_input::standard_value(&window, capacity - 4)
            == 16777216u32 * last as u32);
        assert!(crate::hash_input::rolling_value(&window, 0) == 0);
        assert!(crate::hash_input::rolling_value(&window, capacity - 3) == last as u32);
        proof {
            window.release_frame();
            last_owner = window;
        }
    }
    assert(has_resolved(last_owner));
    assert(permission.view().contents[0] == MemContents::Init(first));
    assert(permission.view().contents[capacity - 1] == MemContents::Init(last));
    assert forall|i: int| 1 <= i < capacity - 1 implies
        #[trigger] permission.view().contents[i] == MemContents::Init(0u8) by {}
    proof { permission.leak_contents(); }
    deallocate(ptr, capacity, 1, Tracked(permission.into_raw()), Tracked(dealloc));
    true
}

fn encoder_window_slide_release(initial: &[u8], bits: usize, mut start: usize) -> bool
    requires 9 <= bits <= 15, 1024 <= initial.len() <= 65536,
        initial.len() as int == 2 * (1usize << bits) as int,
        initial.len() / 2 < start <= initial.len(),
{
    let capacity = initial.len();
    let wsize = capacity / 2;
    let ghost old_start = start;
    vstd::layout::layout_for_type_is_valid::<u8>();
    proof {
        vstd::arithmetic::div_mod::lemma_mod_is_zero(1, vstd::layout::align_of::<u8>());
    }
    let (ptr, Tracked(raw), Tracked(dealloc)) = allocate(capacity, 1);
    if ptr.addr() == 0 || ptr.addr() > usize::MAX - capacity {
        deallocate(ptr, capacity, 1, Tracked(raw), Tracked(dealloc));
        return false;
    }
    let tracked mut permission = from_raw(raw, ptr, capacity);
    {
        let bytes = slice_uninit_mut(
            ptr as *mut MaybeUninit<u8>, capacity, Ghost(0), Tracked(&mut permission));
        let mut filled = 0;
        let left = crate::stored_copy::append(bytes, &mut filled, initial, capacity);
        assert!(left == 0 && filled == capacity);
        assert forall|i: int| 0 <= i < capacity implies
            #[trigger] bytes@[i].mem_contents() == MemContents::Init(initial@[i]) by {}
    }
    let ghost last_owner;
    {
        let mut window = unsafe {
            crate::encoder_window_owned::Window::from_raw_parts(
                ptr, bits, Tracked(StoragePermission::Borrowed(&mut permission)))
        };
        proof { window.storage_values(); }
        assert(window.values() =~= initial@) by {
            assert forall|i: int| 0 <= i < capacity implies window.values()[i] == initial@[i] by {
                assert(window.contents()[i] == MemContents::Init(initial@[i]));
            }
        }
        let mut match_start = 0u16;
        let mut prev_length = 258u16;
        let mut block_start = isize::MIN;
        let mut insert = start;
        assert(crate::encoder_match_prefix_specs::window_input(
            initial@, window.values(), start as nat, start as nat, (capacity - start) as nat));
        assert(crate::encoder_match_prefix_specs::rle_pending_window(
            initial@, window.values(), start as nat, start as nat, (capacity - start) as nat));
        window.shift(wsize, &mut match_start, &mut prev_length, &mut start, &mut block_start, &mut insert);
        assert!(match_start == 0 && prev_length == 0 && insert == start);
        assert(start == old_start - wsize);
        assert(block_start as int == isize::MIN as int - wsize + usize::MAX as int + 1);
        assert(crate::encoder_match_prefix_specs::window_input(
            initial@, window.values(), start as nat, old_start as nat, (capacity - old_start) as nat));
        assert(crate::encoder_match_prefix_specs::rle_source_window(
            initial@, window.values(), start as nat, old_start as nat, (capacity - old_start) as nat));
        proof { window.storage_values(); }
        let bytes = window.filled();
        assert forall|i: int| 0 <= i < capacity implies #[trigger] bytes@[i]
            == initial@[if i < wsize { i + wsize } else { i }] by {
            if i < wsize {
                assert(bytes@.take(wsize as int)[i] == initial@.subrange(wsize as int, capacity as int)[i]);
            } else {
                assert(bytes@.skip(wsize as int)[i - wsize] == initial@.skip(wsize as int)[i - wsize]);
            }
        }
        proof {
            assert forall|i: int| 0 <= i < capacity implies #[trigger] window.contents()[i]
                == MemContents::Init(initial@[if i < wsize { i + wsize } else { i }]) by {}
            window.release_frame();
            last_owner = window;
        }
    }
    assert(has_resolved(last_owner));
    assert forall|i: int| 0 <= i < capacity implies #[trigger] permission.view().contents[i]
        == MemContents::Init(initial@[if i < wsize { i + wsize } else { i }]) by {}
    proof { permission.leak_contents(); }
    deallocate(ptr, capacity, 1, Tracked(permission.into_raw()), Tracked(dealloc));
    true
}

fn symbol_initialize_release(lit_bufsize: usize) -> bool
    requires 1 <= lit_bufsize <= 32768,
{
    let capacity = lit_bufsize * 3;
    vstd::layout::layout_for_type_is_valid::<u8>();
    proof {
        vstd::arithmetic::div_mod::lemma_mod_is_zero(1, vstd::layout::align_of::<u8>());
    }
    let (ptr, Tracked(raw), Tracked(dealloc)) = allocate(capacity, 1);
    if ptr.addr() == 0 || ptr.addr() > usize::MAX - capacity {
        deallocate(ptr, capacity, 1, Tracked(raw), Tracked(dealloc));
        return false;
    }
    let tracked mut permission = from_raw(raw, ptr, capacity);
    let mut literal = [crate::Value::new(u16::MAX, 91); 300];
    let mut distance = [crate::Value::new(u16::MAX, 92); 35];
    let mut codes = [crate::Value::new(u16::MAX, 93); 23];
    let mut optimal = usize::MAX;
    let mut fixed = usize::MAX;
    let mut matches = u8::MAX;
    let ghost last_owner;
    {
        let mut buffer = unsafe {
            crate::symbol_buffer_owned::SymBuf::from_raw_parts(
                ptr, lit_bufsize, Tracked(StoragePermission::Borrowed(&mut permission)))
        };
        assert!(buffer.is_empty() && buffer.as_bytes().is_empty());
        buffer.initialize_state_block(
            &mut literal[..], &mut distance[..], &mut codes[..], &mut optimal, &mut fixed, &mut matches);
        assert!(buffer.is_empty() && buffer.as_bytes().is_empty() && optimal == 0 && fixed == 0 && matches == 0);
        assert!(literal[256].a == 1 && literal[0].a == 0 && literal[285].a == 0);
        assert!(literal[299].a == u16::MAX && literal[0].b == 91);
        assert!(distance[29].a == 0 && distance[34].a == u16::MAX && distance[0].b == 92);
        assert!(codes[18].a == 0 && codes[22].a == u16::MAX && codes[0].b == 93);
        proof { buffer.release_frame(); }
        let ghost first_contents = buffer.contents();
        matches = 2;
        buffer.initialize_state_block(
            &mut literal[..], &mut distance[..], &mut codes[..], &mut optimal, &mut fixed, &mut matches);
        assert!(matches == 0);
        proof {
            buffer.release_frame();
            assert(buffer.contents() =~= first_contents);
            last_owner = buffer;
        }
    }
    assert(has_resolved(last_owner));
    assert forall|i: int| 0 <= i < capacity implies
        #[trigger] permission.view().contents[i] == MemContents::Init(0u8) by {}
    proof { permission.leak_contents(); }
    deallocate(ptr, capacity, 1, Tracked(permission.into_raw()), Tracked(dealloc));
    true
}

fn symbol_literals_release(input: &[u8]) -> bool
    requires input.len() <= 32767,
{
    use crate::{encoder_heap_initial_specs as frequency, encoder_history_specs as tokens,
        encoder_symbol_specs as storage};
    let capacity = (input.len() + 1) * 3;
    vstd::layout::layout_for_type_is_valid::<u8>();
    proof {
        vstd::arithmetic::div_mod::lemma_mod_is_zero(1, vstd::layout::align_of::<u8>());
    }
    let (ptr, Tracked(raw), Tracked(dealloc)) = allocate(capacity, 1);
    if ptr.addr() == 0 || ptr.addr() > usize::MAX - capacity {
        deallocate(ptr, capacity, 1, Tracked(raw), Tracked(dealloc));
        return false;
    }
    let tracked mut permission = from_raw(raw, ptr, capacity);
    let mut literal = [crate::Value::new(0, 91); 286];
    let mut distance = [crate::Value::new(0, 92); 30];
    let mut codes = [crate::Value::new(0, 93); 19];
    let (mut optimal, mut fixed) = (0usize, 0usize);
    let ghost last_owner;
    {
        let mut buffer = unsafe {
            crate::symbol_buffer_owned::SymBuf::from_raw_parts(
                ptr, input.len() + 1, Tracked(StoragePermission::Borrowed(&mut permission)))
        };
        let ghost future = buffer.released();
        buffer.initialize_block(&mut literal[..], &mut distance[..], &mut codes[..], &mut optimal, &mut fixed);
        let mut index = 0usize;
        while index < input.len()
            invariant input.len() <= 32767, capacity == (input.len() + 1) * 3,
                index <= input.len(), buffer.valid(), buffer.storage_initialized(),
                buffer.capacity_spec() == capacity, buffer.pointer_spec() == ptr,
                buffer.released() == future, buffer.filled_spec() == 3 * index,
                buffer.records() == Seq::new(index as nat, |i: int| (0u16, input@[i])),
                storage::zero_tail(buffer.values(), buffer.filled_spec() as nat),
                storage::valid_records(buffer.records()),
                tokens::prefix(input@, 0, buffer.records(), index as nat),
                literal[256].a == 1,
                frequency::frequency_sum(literal@, 286) == index + 1,
                storage::literal_histogram(literal@, buffer.records()),
                storage::length_histogram(literal@, buffer.records()),
                storage::distance_histogram(distance@, buffer.records()),
            decreases input.len() - index,
        {
            assert(buffer.filled_spec() / 3 == index) by (nonlinear_arith)
                requires buffer.filled_spec() == 3 * index;
            let ghost before_tree = literal@;
            let tree = &mut literal[..];
            assert(tree@ =~= before_tree);
            let flush = buffer.tally_lit(tree, input[index]);
            assert!(flush == (index + 1 == input.len()));
            index += 1;
            assert(buffer.records() =~= Seq::new(index as nat, |i: int| (0u16, input@[i])));
        }
        proof { buffer.storage_shape(); }
        let bytes = buffer.as_bytes();
        assert!(bytes.len() == input.len() * 3);
        assert forall|i: int| 0 <= i < input.len() implies
            #[trigger] bytes@[3 * i] == 0 && bytes@[3 * i + 1] == 0
                && bytes@[3 * i + 2] == input@[i] by {
            assert(buffer.records()[i] == (0u16, input@[i]));
        }
        assert forall|i: int| input.len() * 3 <= i < capacity implies
            #[trigger] buffer.contents()[i] == MemContents::Init(0u8) by {}
        assert forall|i: int| 0 <= i < input.len() implies
            #[trigger] buffer.contents()[3 * i] == MemContents::Init(0u8)
                && buffer.contents()[3 * i + 1] == MemContents::Init(0u8)
                && buffer.contents()[3 * i + 2] == MemContents::Init(input@[i]) by {
            assert(bytes@[3 * i] == 0 && bytes@[3 * i + 1] == 0
                && bytes@[3 * i + 2] == input@[i]);
        }
        proof {
            buffer.release_frame();
            last_owner = buffer;
        }
    }
    assert(has_resolved(last_owner));
    assert forall|i: int| 0 <= i < input.len() implies
        #[trigger] permission.view().contents[3 * i] == MemContents::Init(0u8)
            && permission.view().contents[3 * i + 1] == MemContents::Init(0u8)
            && permission.view().contents[3 * i + 2] == MemContents::Init(input@[i]) by {}
    assert forall|i: int| input.len() * 3 <= i < capacity implies
        #[trigger] permission.view().contents[i] == MemContents::Init(0u8) by {}
    proof { permission.leak_contents(); }
    deallocate(ptr, capacity, 1, Tracked(permission.into_raw()), Tracked(dealloc));
    true
}

fn symbol_match_release(dist: usize, len: usize, byte: u8, previous_matches: u8) -> bool
    requires 1 <= dist <= 32768 - crate::tree_parameters::MIN_LOOKAHEAD, len < 256,
{
    use crate::{encoder_heap_initial_specs as frequency, encoder_symbol_specs as storage};
    let capacity = 9usize;
    vstd::layout::layout_for_type_is_valid::<u8>();
    proof {
        vstd::arithmetic::div_mod::lemma_mod_is_zero(1, vstd::layout::align_of::<u8>());
    }
    let (ptr, Tracked(raw), Tracked(dealloc)) = allocate(capacity, 1);
    if ptr.addr() == 0 || ptr.addr() > usize::MAX - capacity {
        deallocate(ptr, capacity, 1, Tracked(raw), Tracked(dealloc));
        return false;
    }
    let tracked mut permission = from_raw(raw, ptr, capacity);
    let mut literal = [crate::Value::new(0, 91); 300];
    let mut distance = [crate::Value::new(0, 92); 35];
    let mut codes = [crate::Value::new(0, 93); 23];
    let literal_tree = &mut literal[..];
    let distance_tree = &mut distance[..];
    let (mut optimal, mut fixed) = (0usize, 0usize);
    let mut matches = previous_matches;
    let ghost last_owner;
    {
        let mut buffer = unsafe {
            crate::symbol_buffer_owned::SymBuf::from_raw_parts(
                ptr, 3, Tracked(StoragePermission::Borrowed(&mut permission)))
        };
        buffer.initialize_block(literal_tree, distance_tree, &mut codes[..], &mut optimal, &mut fixed);
        proof { buffer.storage_shape(); }
        assert(buffer.values() =~= Seq::new(9, |i: int| 0u8));
        let flush = buffer.tally_match(literal_tree, distance_tree, &mut matches, 32768, dist, len);
        assert!(!flush);
        assert(matches as int == if previous_matches < 255 { previous_matches as int + 1 } else { 255 });
        assert(buffer.records() == seq![(dist as u16, len as u8)]);
        let flush = buffer.tally_lit(literal_tree, byte);
        assert!(flush);
        assert(buffer.records() == seq![(dist as u16, len as u8), (0u16, byte)]);
        assert(storage::valid_records(buffer.records()));
        assert(storage::literal_histogram(literal_tree@, buffer.records()));
        assert(storage::length_histogram(literal_tree@, buffer.records()));
        assert(storage::distance_histogram(distance_tree@, buffer.records()));
        assert(frequency::frequency_sum(literal_tree@, 286) == 3);
        assert(frequency::frequency_sum(distance_tree@, 30) == 1);
        proof { buffer.storage_shape(); }
        let bytes = buffer.as_bytes();
        assert!(bytes.len() == 6);
        assert!(bytes[0] == (dist % 256) as u8 && bytes[1] == (dist / 256) as u8);
        assert!(bytes[2] == len as u8 && bytes[3] == 0 && bytes[4] == 0 && bytes[5] == byte);
        assert(buffer.contents() =~= seq![
            MemContents::Init((dist % 256) as u8), MemContents::Init((dist / 256) as u8),
            MemContents::Init(len as u8), MemContents::Init(0u8), MemContents::Init(0u8),
            MemContents::Init(byte), MemContents::Init(0u8), MemContents::Init(0u8), MemContents::Init(0u8)]);
        proof {
            buffer.release_frame();
            last_owner = buffer;
        }
    }
    assert(has_resolved(last_owner));
    assert(permission.view().contents == seq![
        MemContents::Init((dist % 256) as u8), MemContents::Init((dist / 256) as u8),
        MemContents::Init(len as u8), MemContents::Init(0u8), MemContents::Init(0u8),
        MemContents::Init(byte), MemContents::Init(0u8), MemContents::Init(0u8), MemContents::Init(0u8)]);
    proof { permission.leak_contents(); }
    deallocate(ptr, capacity, 1, Tracked(permission.into_raw()), Tracked(dealloc));
    true
}

fn symbol_clone_release(byte: u8, initialize: bool) -> bool {
    let capacity = 9usize;
    vstd::layout::layout_for_type_is_valid::<u8>();
    proof {
        vstd::arithmetic::div_mod::lemma_mod_is_zero(1, vstd::layout::align_of::<u8>());
    }
    let (ptr, Tracked(raw), Tracked(dealloc)) = allocate(capacity, 1);
    if ptr.addr() == 0 || ptr.addr() > usize::MAX - capacity {
        deallocate(ptr, capacity, 1, Tracked(raw), Tracked(dealloc));
        return false;
    }
    let (copy_ptr, Tracked(copy_raw), Tracked(copy_dealloc)) = allocate(capacity, 1);
    if copy_ptr.addr() == 0 || copy_ptr.addr() > usize::MAX - capacity {
        deallocate(copy_ptr, capacity, 1, Tracked(copy_raw), Tracked(copy_dealloc));
        deallocate(ptr, capacity, 1, Tracked(raw), Tracked(dealloc));
        return false;
    }
    let tracked mut permission = from_raw(raw, ptr, capacity);
    let tracked mut copy_permission = from_raw(copy_raw, copy_ptr, capacity);
    {
        let bytes = slice_uninit_mut(
            ptr as *mut MaybeUninit<u8>, capacity, Ghost(0), Tracked(&mut permission));
        bytes[0] = MaybeUninit::new(byte);
    }
    let mut literal = [crate::Value::new(0, 0); 286];
    let mut distance = [crate::Value::new(0, 0); 30];
    let mut codes = [crate::Value::new(0, 0); 19];
    let (mut optimal, mut fixed) = (0usize, 0usize);
    let ghost source_contents;
    let ghost last_source;
    let ghost last_copy;
    {
        let mut buffer = unsafe {
            crate::symbol_buffer_owned::SymBuf::from_raw_parts(
                ptr, 3, Tracked(StoragePermission::Borrowed(&mut permission)))
        };
        if initialize {
            buffer.initialize_block(&mut literal[..], &mut distance[..], &mut codes[..], &mut optimal, &mut fixed);
            let flush = buffer.tally_lit(&mut literal[..], byte);
            assert!(!flush);
        }
        proof {
            buffer.storage_shape();
            source_contents = buffer.contents();
        }
        let mut copy = unsafe {
            buffer.clone_to(copy_ptr, Tracked(StoragePermission::Borrowed(&mut copy_permission)))
        };
        assert(copy.contents() == source_contents);
        let source_bytes = buffer.as_bytes();
        let copied_bytes = copy.as_bytes();
        assert(copied_bytes@ == source_bytes@);
        if initialize {
            assert!(copied_bytes.len() == 3 && copied_bytes[2] == byte);
        } else {
            assert!(copied_bytes.is_empty());
            assert(copy.contents()[0] == MemContents::Init(byte));
            assert forall|i: int| 1 <= i < capacity implies
                #[trigger] copy.contents()[i] == MemContents::Uninit by {}
        }
        copy.clear();
        assert!(copy.as_bytes().is_empty());
        assert(buffer.contents() == source_contents);
        let preserved_bytes = buffer.as_bytes();
        assert(preserved_bytes@ == source_bytes@);
        proof {
            buffer.release_frame();
            copy.release_frame();
            last_source = buffer;
            last_copy = copy;
        }
    }
    assert(has_resolved(last_source) && has_resolved(last_copy));
    assert(permission.view().contents == source_contents);
    assert forall|i: int| 0 <= i < capacity implies
        #[trigger] copy_permission.view().contents[i] == MemContents::Init(0u8) by {}
    proof {
        permission.leak_contents();
        copy_permission.leak_contents();
    }
    deallocate(ptr, capacity, 1, Tracked(permission.into_raw()), Tracked(dealloc));
    deallocate(copy_ptr, capacity, 1, Tracked(copy_permission.into_raw()), Tracked(copy_dealloc));
    true
}

fn owned_huffman_batch_release(input: &[u8], budget: usize, available: usize) -> bool
    requires input.len() == 512, 1 <= budget <= 32767, 1 <= available <= 512,
{
    use crate::{encoder_heap_initial_specs as frequency, encoder_history_specs as tokens,
        encoder_match_prefix_specs as window_model, encoder_symbol_specs as storage};
    let capacity = (budget + 1) * 3;
    vstd::layout::layout_for_type_is_valid::<u8>();
    proof {
        vstd::arithmetic::div_mod::lemma_mod_is_zero(1, vstd::layout::align_of::<u8>());
    }
    let (ptr, Tracked(raw), Tracked(dealloc)) = allocate(capacity, 1);
    if ptr.addr() == 0 || ptr.addr() > usize::MAX - capacity {
        deallocate(ptr, capacity, 1, Tracked(raw), Tracked(dealloc));
        return false;
    }
    let (window_ptr, Tracked(window_raw), Tracked(window_dealloc)) = allocate(512, 1);
    if window_ptr.addr() == 0 || window_ptr.addr() > usize::MAX - 512 {
        deallocate(window_ptr, 512, 1, Tracked(window_raw), Tracked(window_dealloc));
        deallocate(ptr, capacity, 1, Tracked(raw), Tracked(dealloc));
        return false;
    }
    let tracked mut permission = from_raw(raw, ptr, capacity);
    let tracked mut window_permission = from_raw(window_raw, window_ptr, 512);
    {
        let bytes = slice_uninit_mut(
            window_ptr as *mut MaybeUninit<u8>, 512, Ghost(0), Tracked(&mut window_permission));
        let mut filled = 0usize;
        let left = crate::stored_copy::append(bytes, &mut filled, input, 512);
        assert!(left == 0 && filled == 512);
        assert forall|i: int| 0 <= i < 512 implies
            #[trigger] bytes@[i].mem_contents() == MemContents::Init(input@[i]) by {}
    }
    assert forall|i: int| 0 <= i < 512 implies
        #[trigger] window_permission.view().contents[i] == MemContents::Init(input@[i]) by {}
    let mut literal = [crate::Value::new(0, 0); 286];
    let mut distance = [crate::Value::new(0, 0); 30];
    let mut codes = [crate::Value::new(0, 0); 19];
    let (mut optimal, mut fixed) = (0usize, 0usize);
    let mut remaining = available;
    let mut start = 0usize;
    let ghost last_buffer;
    let ghost last_window;
    let ghost final_contents;
    {
        assert(2 * (1usize << 8usize) == 512usize) by (bit_vector);
        let window = unsafe {
            crate::encoder_window_owned::Window::from_raw_parts(
                window_ptr, 8, Tracked(StoragePermission::Borrowed(&mut window_permission)))
        };
        proof { window.storage_values(); }
        let source = window.filled();
        assert forall|i: int| 0 <= i < 512 implies #[trigger] source@[i] == input@[i] by {
            assert(window.contents()[i] == MemContents::Init(input@[i]));
        }
        assert(source@ =~= input@);
        assert(window_model::window_input(input@, source@, 0, 0, available as nat));
        let mut buffer = unsafe {
            crate::symbol_buffer_owned::SymBuf::from_raw_parts(
                ptr, budget + 1, Tracked(StoragePermission::Borrowed(&mut permission)))
        };
        let tree = &mut literal[..];
        buffer.initialize_block(tree, &mut distance[..], &mut codes[..], &mut optimal, &mut fixed);
        assert(tokens::prefix(input@, 0, buffer.records(), 0));
        let flush = buffer.huff_batch(source, tree, &mut remaining, &mut start);
        assert!(start == if available < budget { available } else { budget });
        assert!(remaining == available - start && flush == (budget <= available));
        assert(tokens::prefix(input@, 0, buffer.records(), start as nat));
        assert(storage::valid_records(buffer.records()));
        assert(storage::literal_histogram(tree@, buffer.records()));
        assert(storage::length_histogram(tree@, buffer.records()));
        assert(storage::distance_histogram(distance@, buffer.records()));
        proof { buffer.storage_shape(); }
        assert(frequency::frequency_sum(tree@, 286) == start + 1) by (nonlinear_arith)
            requires frequency::frequency_sum(tree@, 286) == buffer.filled_spec() / 3 + 1,
                buffer.filled_spec() == 3 * start;
        let records = buffer.as_bytes();
        assert!(records.len() == 3 * start);
        assert forall|i: int| 3 * start <= i < capacity implies
            #[trigger] buffer.contents()[i] == MemContents::Init(0u8) by {}
        proof {
            final_contents = buffer.contents();
            buffer.release_frame();
            window.release_frame();
            last_buffer = buffer;
            last_window = window;
        }
    }
    assert(has_resolved(last_buffer) && has_resolved(last_window));
    assert(permission.view().contents == final_contents);
    assert forall|i: int| 0 <= i < 512 implies
        #[trigger] window_permission.view().contents[i] == MemContents::Init(input@[i]) by {}
    proof {
        permission.leak_contents();
        window_permission.leak_contents();
    }
    deallocate(ptr, capacity, 1, Tracked(permission.into_raw()), Tracked(dealloc));
    deallocate(window_ptr, 512, 1, Tracked(window_permission.into_raw()), Tracked(window_dealloc));
    true
}

fn owned_rle_batch_release(input: &[u8], budget: usize, available: usize, initial_matches: u8) -> bool
    requires input.len() == 512, 1 <= budget <= 32767, 1 <= available <= 512,
{
    use crate::{encoder_heap_initial_specs as frequency, encoder_history_specs as tokens,
        encoder_match_prefix_specs as window_model, encoder_symbol_specs as storage};
    let capacity = (budget + 1) * 3;
    vstd::layout::layout_for_type_is_valid::<u8>();
    proof {
        vstd::arithmetic::div_mod::lemma_mod_is_zero(1, vstd::layout::align_of::<u8>());
    }
    let (ptr, Tracked(raw), Tracked(dealloc)) = allocate(capacity, 1);
    if ptr.addr() == 0 || ptr.addr() > usize::MAX - capacity {
        deallocate(ptr, capacity, 1, Tracked(raw), Tracked(dealloc));
        return false;
    }
    let (window_ptr, Tracked(window_raw), Tracked(window_dealloc)) = allocate(512, 1);
    if window_ptr.addr() == 0 || window_ptr.addr() > usize::MAX - 512 {
        deallocate(window_ptr, 512, 1, Tracked(window_raw), Tracked(window_dealloc));
        deallocate(ptr, capacity, 1, Tracked(raw), Tracked(dealloc));
        return false;
    }
    let tracked mut permission = from_raw(raw, ptr, capacity);
    let tracked mut window_permission = from_raw(window_raw, window_ptr, 512);
    {
        let bytes = slice_uninit_mut(
            window_ptr as *mut MaybeUninit<u8>, 512, Ghost(0), Tracked(&mut window_permission));
        let mut filled = 0usize;
        let left = crate::stored_copy::append(bytes, &mut filled, input, 512);
        assert!(left == 0 && filled == 512);
        assert forall|i: int| 0 <= i < 512 implies
            #[trigger] bytes@[i].mem_contents() == MemContents::Init(input@[i]) by {}
    }
    assert forall|i: int| 0 <= i < 512 implies
        #[trigger] window_permission.view().contents[i] == MemContents::Init(input@[i]) by {}
    let mut literal = [crate::Value::new(0, 0); 286];
    let mut distance = [crate::Value::new(0, 0); 30];
    let mut codes = [crate::Value::new(0, 0); 19];
    let (mut optimal, mut fixed) = (0usize, 0usize);
    let mut remaining = available;
    let mut start = 0usize;
    let mut prior = 0usize;
    let mut matches = initial_matches;
    let ghost last_buffer;
    let ghost last_window;
    let ghost final_contents;
    {
        assert(2 * (1usize << 8usize) == 512usize) by (bit_vector);
        let window = unsafe {
            crate::encoder_window_owned::Window::from_raw_parts(
                window_ptr, 8, Tracked(StoragePermission::Borrowed(&mut window_permission)))
        };
        proof { window.storage_values(); }
        let source = window.filled();
        assert forall|i: int| 0 <= i < 512 implies #[trigger] source@[i] == input@[i] by {
            assert(window.contents()[i] == MemContents::Init(input@[i]));
        }
        assert(source@ =~= input@);
        assert(window_model::window_input(input@, source@, 0, 0, available as nat));
        let mut buffer = unsafe {
            crate::symbol_buffer_owned::SymBuf::from_raw_parts(
                ptr, budget + 1, Tracked(StoragePermission::Borrowed(&mut permission)))
        };
        let literal_tree = &mut literal[..];
        let distance_tree = &mut distance[..];
        buffer.initialize_block(literal_tree, distance_tree, &mut codes[..], &mut optimal, &mut fixed);
        assert(tokens::prefix(input@, 0, buffer.records(), 0));
        let flush = buffer.rle_batch(
            source, 512, 32768, literal_tree, distance_tree, &mut matches,
            &mut remaining, &mut start, &mut prior);
        assert!(0 < start && start <= available && remaining == available - start && prior < 3);
        assert(!flush ==> remaining < 262);
        assert(flush == (buffer.filled_spec() == 3 * budget));
        assert(tokens::prefix(input@, 0, buffer.records(), start as nat));
        assert(storage::valid_records(buffer.records()));
        assert(storage::literal_histogram(literal_tree@, buffer.records()));
        assert(storage::length_histogram(literal_tree@, buffer.records()));
        assert(storage::distance_histogram(distance_tree@, buffer.records()));
        proof { buffer.storage_shape(); }
        assert(frequency::frequency_sum(literal_tree@, 286) == buffer.filled_spec() / 3 + 1);
        assert(frequency::frequency_sum(distance_tree@, 30) <= buffer.filled_spec() / 3);
        assert(matches as int == if initial_matches as int
            + frequency::frequency_sum(distance_tree@, 30) < 255 {
            initial_matches as int + frequency::frequency_sum(distance_tree@, 30)
        } else { 255 });
        let records = buffer.as_bytes();
        assert!(records.len() > 0 && records.len() + 3 <= capacity);
        assert forall|i: int| records.len() <= i < capacity implies
            #[trigger] buffer.contents()[i] == MemContents::Init(0u8) by {}
        proof {
            final_contents = buffer.contents();
            buffer.release_frame();
            window.release_frame();
            last_buffer = buffer;
            last_window = window;
        }
    }
    assert(has_resolved(last_buffer) && has_resolved(last_window));
    assert(permission.view().contents == final_contents);
    assert forall|i: int| 0 <= i < 512 implies
        #[trigger] window_permission.view().contents[i] == MemContents::Init(input@[i]) by {}
    proof {
        permission.leak_contents();
        window_permission.leak_contents();
    }
    deallocate(ptr, capacity, 1, Tracked(permission.into_raw()), Tracked(dealloc));
    deallocate(window_ptr, 512, 1, Tracked(window_permission.into_raw()), Tracked(window_dealloc));
    true
}

fn install_scalar_dictionary(
    window: &mut Window<'_>, dictionary: &[u8], expected: u32, previous_flags: u8,
)
    requires old(window).valid(), old(window).ring_valid(), old(window).storage_initialized(),
{
    use crate::header_state::Mode;
    let ghost before = *window;
    let mut flags = previous_flags;
    let identifier = crate::generic::adler32_rust(1, dictionary);
    let rejected = crate::dictionary::install(
        window, &mut flags, 5, Mode::Head, expected, identifier, dictionary);
    assert!(matches!(rejected, crate::ReturnCode::StreamError));
    assert(window.contents() == before.contents() && window.history() == before.history());
    assert(window.have_spec() == before.have_spec() && window.next_spec() == before.next_spec());
    assert!(flags == previous_flags);
    let result = crate::dictionary::install(
        window, &mut flags, 5, Mode::Dict, expected, identifier, dictionary);
    if identifier == expected {
        assert!(matches!(result, crate::ReturnCode::Ok));
        assert(expected as int == crate::specs::scalar_update(1, dictionary@));
        assert!(flags == previous_flags | 2);
        assert(window.history() == (before.history() + dictionary@)
            .skip(before.have_spec() as int + dictionary.len() as int - window.have_spec()));
        assert(window.have_spec() == if dictionary.len() >= before.size_spec() - before.have_spec() {
            before.size_spec()
        } else { (before.have_spec() + dictionary.len()) as usize });
        assert(window.contents().skip(window.size_spec() as int)
            == before.contents().skip(before.size_spec() as int));
    } else {
        assert!(matches!(result, crate::ReturnCode::DataError));
        assert(expected as int != crate::specs::scalar_update(1, dictionary@));
        assert(window.contents() == before.contents() && window.history() == before.history());
        assert(window.have_spec() == before.have_spec() && window.next_spec() == before.next_spec());
        assert!(flags == previous_flags);
    }
}

fn empty_reader_input() {
    let mut ptr = core::ptr::null();
    let bytes = unsafe { crate::reader_input::borrow(ptr, 0, Ghost(0), Tracked(None)) };
    assert!(bytes.is_empty());
    let mut word = 0;
    let mut count = 0;
    crate::buffer::reset_bits(&mut word, &mut count);
    let result = unsafe {
        crate::reader_input::fill(&mut ptr, 0, &mut word, &mut count, 32, Ghost(0), Tracked(None))
    };
    proof {
        crate::reader_state_proofs::clean_cache_bound(word, count, 0);
        assert(word == 0) by (bit_vector) requires word < (1u64 << 0);
    }
    assert!(result == (0, false));
    assert!(ptr.addr() == 0);
    assert!(word == 0);
    assert!(count == 0);
}

fn primed_reader_owner() {
    let mut reader = crate::bitreader_owned::BitReader::empty();
    assert!(reader.prime_request(16, 0x1234));
    assert!(reader.prime_request(16, 0x5678));
    assert!(reader.bits_in_buffer() == 32);
    let before = reader;
    assert!(!reader.prime_request(1, 1));
    assert(reader == before);
    unsafe {
        reader.update_slice(core::ptr::null(), 0, Ghost(0), Tracked(None));
    }
    assert!(reader.fill_bits(32));
    assert!(!reader.fill_bits(40));
    assert!(reader.bits_in_buffer() == 32 && reader.bytes_remaining() == 0);
    let ghost before_word = reader.word();
    let (sync, count) = reader.start_sync_search();
    assert!(count == 4 && reader.bits_in_buffer() == 0);
    assert(sync@ == crate::bit_specs::sync_bytes(before_word, 32));
    reader.init_bits();
    assert!(reader.as_slice().is_empty());
}

fn reset_window_reader<H>(window: &Window<'_>, header: H, wrap: u8, previous_flags: u8)
    requires window.valid(),
{
    use crate::header_state::{Codes, Mode, Table};
    let len = window.have();
    let ptr = window.as_ptr();
    let Tracked(permission) = window.borrow_storage();
    let mut reader = crate::bitreader_owned::BitReader::empty();
    unsafe { reader.update_slice(ptr, len, Ghost(0), Tracked(Some(permission))); }
    reader.fill_bits(16);
    let ghost history = window.history();
    let ghost contents = window.contents();
    let mut total_in = 91;
    let mut total_out = 37;
    let mut total = 37;
    let mut message = ptr as *mut core::ffi::c_char;
    let mut adler = 42;
    let mut mode = Mode::Bad;
    let mut next = 19;
    let mut len_table = Table { codes: Codes::Len, bits: 9 };
    let mut dist_table = Table { codes: Codes::Dist, bits: 6 };
    let mut checksum = 71;
    let mut flags = previous_flags;
    let mut gzip_flags = 33;
    let mut dmax = 256;
    let mut head = Some(header);
    let mut back = 5;
    let result = crate::reset_state::keep(
        &mut total_in, &mut total_out, &mut total, &mut message, wrap, &mut adler,
        &mut mode, &mut next, &mut len_table, &mut dist_table, &mut checksum,
        &mut flags, &mut gzip_flags, &mut dmax, &mut head, &mut reader, &mut back);
    assert!(matches!(result, crate::ReturnCode::Ok));
    assert!(total_in == 0 && total_out == 0 && total == 0 && message.addr() == 0);
    assert!(adler == if wrap == 0 { 42 } else { (wrap & 1) as core::ffi::c_ulong });
    assert(mode == Mode::Head && len_table.codes == Codes::Fixed && dist_table.codes == Codes::Fixed);
    assert!(next == 0 && len_table.bits == 0 && dist_table.bits == 0);
    assert!(checksum == 1 && flags == (previous_flags & 252) | 4 && gzip_flags == -1 && dmax == 32768);
    assert!(head.is_none() && back == usize::MAX);
    assert!(reader.bytes_remaining() == 0 && reader.bits_in_buffer() == 0 && reader.hold() == 0);
    assert(window.history() == history && window.contents() == contents);
    assert!(reader.prime_request(16, 0x1234));
    assert!(reader.prime_request(16, 0x5678));
    let result = crate::reset_state::keep(
        &mut total_in, &mut total_out, &mut total, &mut message, wrap, &mut adler,
        &mut mode, &mut next, &mut len_table, &mut dist_table, &mut checksum,
        &mut flags, &mut gzip_flags, &mut dmax, &mut head, &mut reader, &mut back);
    assert!(matches!(result, crate::ReturnCode::Ok) && head.is_none());
    assert!(reader.bytes_remaining() == 0 && reader.bits_in_buffer() == 0);
    assert((((previous_flags & 252u8) | 4u8) & 252u8) | 4u8
        == (previous_flags & 252u8) | 4u8) by (bit_vector);
    assert!(flags == (previous_flags & 252) | 4);
    assert(window.history() == history && window.contents() == contents);
}

fn scan_window_with_reader(window: &Window<'_>, start: usize)
    requires window.valid(), start <= window.have_spec(),
{
    vstd::layout::layout_for_type_is_valid::<u8>();
    let expected = window.as_slice();
    let Tracked(permission) = window.borrow_storage();
    let len = window.have() - start;
    let ptr = window.as_ptr().wrapping_add(start);
    proof {
        vstd::arithmetic::div_mod::lemma_small_mod(
            window.pointer_spec().addr() as nat + start as nat, usize::MAX as nat + 1);
        assert(permission.initialized(start as nat, len as nat)) by {
            assert forall|i: int| start <= i < start as int + len implies
                #[trigger] permission.view().contents[i].is_init() by {}
        }
    }
    let mut reader = crate::bitreader_owned::BitReader::empty();
    unsafe { reader.update_slice(ptr, len, Ghost(start as nat), Tracked(Some(permission))); }
    assert(reader.source() =~= expected@.skip(start as int));
    let mut saved = reader;
    let ghost source = reader.source();
    let mut index = 0;
    while index < len
        invariant index <= len, start + len == expected.len(),
            source == expected@.skip(start as int), source.len() == len,
            reader.cache_valid(), reader.clean_cache(), reader.count() == 0,
            reader.consumed() == index,
            reader.remaining() == len - index,
            reader.source() == source.skip(index as int),
            saved.cache_valid(), saved.source() == source,
        decreases len - index,
    {
        assert!(reader.fill_bits(8));
        let value = reader.bits(8);
        proof {
            crate::bit_proofs::input_suffix(source, index as int);
            crate::bit_proofs::input_byte_step(source, index as int);
            crate::bit_proofs::buffered_value(source[index as int] as u64, 8);
            let byte = source[index as int];
            assert((byte as u64) & 255 == byte as u64) by (bit_vector);
            assert(reader.count() == 8);
            assert(crate::bit_specs::buffered_bits(reader.word(), reader.count())
                =~= crate::bit_specs::input_bits(source.skip(index as int)).take(8));
            assert(crate::bit_specs::buffered_bits(reader.word(), reader.count())
                =~= crate::bit_specs::buffered_bits(byte as u64, 8));
            assert((1u64 << 8u8) - 1 == 255) by (bit_vector);
            assert(crate::bit_specs::buffered_bits(reader.word(), reader.count()).take(8)
                =~= crate::bit_specs::buffered_bits(byte as u64, 8));
            assert(value as nat == crate::bit_specs::low_first_value(
                crate::bit_specs::buffered_bits(byte as u64, 8)));
            assert(crate::bit_specs::low_first_value(
                crate::bit_specs::buffered_bits(byte as u64, 8)) == byte as nat);
            assert(value == byte as u64);
        }
        assert!(value == expected[start + index] as u64);
        reader.drop_bits(8);
        index += 1;
    }
    assert!(reader.as_slice().is_empty());
    assert!(saved.as_slice() == &expected[start..]);
    saved.advance(usize::MAX);
    assert!(saved.as_slice().is_empty());
    assert!(saved.bits_in_buffer() == 0);
    reader.reset();
    assert!(reader.bits_in_buffer() == 0 && reader.bytes_remaining() == 0);
}

fn read_window_input(window: &Window<'_>, start: usize)
    requires window.valid(), start <= window.have_spec(),
{
    vstd::layout::layout_for_type_is_valid::<u8>();
    let Tracked(permission) = window.borrow_storage();
    let len = window.have() - start;
    let mut ptr = window.as_ptr().wrapping_add(start);
    proof {
        vstd::arithmetic::div_mod::lemma_small_mod(
            window.pointer_spec().addr() as nat + start as nat, usize::MAX as nat + 1);
        assert(ptr.addr() == window.pointer_spec().addr() as int + start);
        assert(permission.initialized(start as nat, len as nat)) by {
            assert forall|i: int| start <= i < start as int + len implies
                #[trigger] permission.view().contents[i].is_init() by {}
        }
    }
    let bytes = unsafe {
        crate::reader_input::borrow(ptr, len, Ghost(start as nat), Tracked(Some(permission)))
    };
    assert(bytes@ =~= window.prefix_bytes().skip(start as int));
    let mut word = 0;
    let mut count = 0;
    crate::buffer::reset_bits(&mut word, &mut count);
    let (consumed, complete) = unsafe {
        crate::reader_input::fill(&mut ptr, len, &mut word, &mut count, 32,
            Ghost(start as nat), Tracked(Some(permission)))
    };
    assert!(consumed == core::cmp::min(len, 4) && complete == (len >= 4));
    assert(crate::bit_specs::buffered_bits(word, count)
        == crate::bit_specs::input_bits(window.prefix_bytes().skip(start as int))
            .take(8 * consumed as int));
    let remaining = unsafe {
        crate::reader_input::borrow(ptr, len - consumed,
            Ghost(start as nat + consumed as nat), Tracked(Some(permission)))
    };
    assert(remaining@ =~= window.prefix_bytes().skip(start as int + consumed as int));
}

fn refill_window_reader(window: &Window<'_>, prefix_count: u8, prefix_value: u64)
    requires window.valid(), prefix_count < 8,
{
    let len = window.have();
    let ptr = window.as_ptr();
    let Tracked(permission) = window.borrow_storage();
    let mut reader = crate::bitreader_owned::BitReader::empty();
    reader.prime(prefix_count, prefix_value);
    unsafe { reader.update_slice(ptr, len, Ghost(0), Tracked(Some(permission))); }
    let ghost source = reader.source();
    let ghost prefix = crate::bit_specs::buffered_bits(prefix_value, prefix_count);
    let ghost mut consumed_bits: int = 0;
    while reader.bytes_remaining() >= 8
        invariant reader.cache_valid(), reader.count() <= 55,
            reader.original_input() == source, prefix.len() < 8,
            0 <= consumed_bits <= prefix.len() + 8 * source.len(),
            crate::bit_specs::buffered_bits(reader.word(), reader.count())
                + crate::bit_specs::input_bits(reader.source())
                == (prefix + crate::bit_specs::input_bits(source)).skip(consumed_bits),
        decreases reader.remaining(),
    {
        unsafe { reader.refill(); }
        let ghost stream = crate::bit_specs::buffered_bits(reader.word(), reader.count())
            + crate::bit_specs::input_bits(reader.source());
        reader.drop_bits(8);
        proof {
            assert((crate::bit_specs::buffered_bits(reader.word(), reader.count())
                + crate::bit_specs::input_bits(reader.source())) =~= stream.skip(8));
            assert(stream.skip(8) =~=
                (prefix + crate::bit_specs::input_bits(source)).skip(consumed_bits + 8));
            consumed_bits = consumed_bits + 8;
        }
    }
    assert!(reader.bytes_remaining() < 8);
    proof {
        reader.input_frame();
        crate::reader_state_proofs::rewind_correspondence(reader.word(), reader.count(),
            source, reader.consumed(), prefix, consumed_bits as nat);
    }
    let ghost unread = crate::bit_specs::buffered_bits(reader.word(), reader.count())
        + crate::bit_specs::input_bits(reader.source());
    reader.return_unused_bytes();
    assert!(reader.bits_in_buffer() < 8);
    assert(crate::bit_specs::buffered_bits(reader.word(), reader.count())
        + crate::bit_specs::input_bits(reader.source()) == unread);
    reader.return_unused_bytes();
    assert(crate::bit_specs::buffered_bits(reader.word(), reader.count())
        + crate::bit_specs::input_bits(reader.source()) == unread);
}

fn parse_window_stored_header(window: &Window<'_>)
    requires window.valid(),
{
    let len = window.have();
    let ptr = window.as_ptr();
    let Tracked(permission) = window.borrow_storage();
    let mut reader = crate::bitreader_owned::BitReader::empty();
    unsafe { reader.update_slice(ptr, len, Ghost(0), Tracked(Some(permission))); }
    let ghost input = reader.source();
    let ghost source = crate::bit_specs::input_bits(input);
    let header = reader.read_block_header();
    assert(header == crate::block_start_specs::outcome(source));
    if let Some((_, 0)) = header {
        assert!(reader.bits_in_buffer() == 8);
        reader.drop_bits(3);
        proof {
            assert(crate::bit_specs::buffered_bits(reader.word(), reader.count())
                + crate::bit_specs::input_bits(reader.source()) =~= source.skip(3));
        }
        let length = reader.read_stored_length();
        assert(length == crate::stored_start_specs::outcome(source.skip(3), 5));
        proof {
            assert(source.skip(3).skip(5) =~= source.skip(8));
        }
        match length {
            crate::stored_start::StoredOutcome::NeedInput => {
                assert!(reader.bytes_remaining() == 0 && reader.bits_in_buffer() < 32);
            },
            _ => {
                assert!(reader.bits_in_buffer() == 32);
                reader.drop_bits(32);
                proof {
                    assert(crate::bit_specs::buffered_bits(reader.word(), reader.count())
                        + crate::bit_specs::input_bits(reader.source()) =~= source.skip(40));
                    reader.input_frame();
                    crate::reader_state_proofs::rewind_correspondence(reader.word(), reader.count(),
                        input, reader.consumed(), Seq::empty(), 40);
                }
                reader.return_unused_bytes();
                assert!(reader.bits_in_buffer() == 0);
                proof { reader.input_frame(); }
                assert(reader.source() == input.skip(5));
                assert!(reader.bytes_remaining() == len - 5);
            },
        }
    }
}

fn parse_window_wrapper_words(window: &Window<'_>, total: usize, validate: bool)
    requires window.valid(),
{
    let len = window.have();
    let ptr = window.as_ptr();
    let Tracked(permission) = window.borrow_storage();
    let mut reader = crate::bitreader_owned::BitReader::empty();
    unsafe { reader.update_slice(ptr, len, Ghost(0), Tracked(Some(permission))); }
    let ghost input = reader.source();
    let ghost source = crate::bit_specs::input_bits(input);
    let mut length_reader = reader;
    let mut identifier = 0xa5a5a5a5;
    let complete = reader.read_zlib_identifier(&mut identifier);
    assert!(complete == (len >= 4));
    if complete {
        assert(Some(identifier) == crate::wrapper_word_specs::identifier(source));
        assert!(reader.bits_in_buffer() == 0 && reader.bytes_remaining() == len - 4);
        assert(reader.source() == input.skip(4));
    } else {
        assert!(identifier == 0xa5a5a5a5 && reader.bytes_remaining() == 0);
    }
    let length = length_reader.read_gzip_length(total, validate);
    assert(length == crate::wrapper_word_specs::length_outcome(source, total, validate));
    match length {
        crate::wrapper_word::LengthOutcome::Complete => {
            assert!(length_reader.bits_in_buffer() == 0);
            assert!(length_reader.bytes_remaining() == len - 4);
            assert(length_reader.source() == input.skip(4));
        },
        crate::wrapper_word::LengthOutcome::NeedInput => {
            assert!(length_reader.bytes_remaining() == 0);
        },
        crate::wrapper_word::LengthOutcome::InvalidLength => {
            assert!(validate && length_reader.bits_in_buffer() == 32);
            assert(crate::bit_specs::buffered_bits(length_reader.word(), length_reader.count())
                + crate::bit_specs::input_bits(length_reader.source()) == source);
        },
    }
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.1.1, 3.2.3, and 3.2.5 (packed output, history, and
// symbols).
// Internal scheduling measure: totals the requested input chunk sizes.
spec fn scheduled_bytes(chunks: Seq<usize>) -> nat
    decreases chunks.len(),
{
    if chunks.len() == 0 { 0 }
    else { chunks[0] as nat + scheduled_bytes(chunks.drop_first()) }
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.1.1, 3.2.3, and 3.2.5 (packed output, history, and
// symbols).
// Internal input model: takes the available prefix selected by the chunk schedule.
spec fn scheduled_prefix(input: Seq<u8>, chunks: Seq<usize>) -> Seq<u8> {
    let supplied = scheduled_bytes(chunks);
    input.take(if supplied < input.len() { supplied as int } else { input.len() as int })
}

proof fn positive_schedule_covers_input(chunks: Seq<usize>)
    requires forall|i: int| 0 <= i < chunks.len() ==> #[trigger] chunks[i] > 0,
    ensures scheduled_bytes(chunks) >= chunks.len(),
    decreases chunks.len(),
{
    if chunks.len() > 0 {
        let rest = chunks.drop_first();
        assert forall|i: int| 0 <= i < rest.len() implies #[trigger] rest[i] > 0 by {
            assert(rest[i] == chunks[i + 1]);
        }
        positive_schedule_covers_input(rest);
    }
}

fn read_chunked_window_identifier(window: &Window<'_>, chunks: &[usize]) -> (result: Option<u32>)
    requires window.valid(),
    ensures result == crate::wrapper_word_specs::identifier(
        crate::bit_specs::input_bits(scheduled_prefix(window.prefix_bytes(), chunks@))),
        scheduled_bytes(chunks@) >= window.have_spec() || scheduled_bytes(chunks@) >= 4 ==>
            result == crate::wrapper_word_specs::identifier(
                crate::bit_specs::input_bits(window.prefix_bytes())),
{
    let len = window.have();
    let ptr = window.as_ptr();
    let Tracked(permission) = window.borrow_storage();
    let ghost input = window.prefix_bytes();
    let ghost source = crate::bit_specs::input_bits(input);
    let mut reader = crate::bitreader_owned::BitReader::empty();
    let mut position = 0;
    let mut index = 0;
    let mut identifier = 0;
    let ghost mut offered: nat = 0;
    assert(chunks@.skip(0) =~= chunks@);
    while position < len && index < chunks.len()
        invariant window.valid(), index <= chunks.len(), position <= len, input.len() == len,
            offered + scheduled_bytes(chunks@.skip(index as int)) == scheduled_bytes(chunks@),
            position == if offered < len { offered } else { len as nat },
            input == window.prefix_bytes(), source == crate::bit_specs::input_bits(input),
            permission.initialized(0, len as nat),
            permission.values(0, len as nat) == input,
            permission.matches_range(ptr as *mut u8, 0, len as nat),
            reader.valid(), reader.clean_cache(), reader.count() < 32,
            reader.count() == 8 * position,
            crate::bit_specs::buffered_bits(reader.word(), reader.count()) == source.take(8 * position),
        decreases chunks.len() - index,
    {
        let budget = chunks[index];
        let take = core::cmp::min(budget, len - position);
        proof {
            let rest = chunks@.skip(index as int);
            assert(rest[0] == budget);
            assert(rest.drop_first() =~= chunks@.skip(index as int + 1));
            offered = offered + budget as nat;
        }
        index += 1;
        let next = ptr.wrapping_add(position);
        proof {
            vstd::arithmetic::div_mod::lemma_small_mod(
                ptr.addr() as nat + position as nat, usize::MAX as nat + 1);
            assert(permission.initialized(position as nat, take as nat)) by {
                assert forall|i: int| position <= i < position as int + take implies
                    #[trigger] permission.view().contents[i].is_init() by {}
            }
        }
        unsafe {
            reader.update_slice(next, take, Ghost(position as nat), Tracked(Some(permission)));
        }
        proof {
            assert(reader.source() =~= input.subrange(position as int, position as int + take));
            crate::bit_proofs::input_suffix(input, position as int);
            assert(crate::bit_specs::input_bits(reader.source())
                =~= source.subrange(8 * position, 8 * (position as int + take)));
            assert(crate::bit_specs::buffered_bits(reader.word(), reader.count())
                + crate::bit_specs::input_bits(reader.source())
                =~= source.take(8 * (position as int + take)));
        }
        let complete = reader.read_zlib_identifier(&mut identifier);
        position += take;
        if complete {
            proof {
                assert(source.take(8 * position).take(32) =~= source.take(32));
                let supplied = scheduled_prefix(input, chunks@);
                assert(supplied.len() >= position);
                assert(crate::bit_specs::input_bits(supplied)
                    =~= source.take(8 * supplied.len() as int));
                assert(crate::bit_specs::input_bits(supplied).take(32) =~= source.take(32));
            }
            assert!(position - reader.bytes_remaining() == 4);
            return Some(identifier);
        }
    }
    assert(chunks@.skip(chunks.len() as int) =~= Seq::<usize>::empty());
    assert(scheduled_prefix(input, chunks@).len() == position);
    None
}

fn read_chunked_window_length(window: &Window<'_>, chunks: &[usize], total: usize, validate: bool)
    -> (result: crate::wrapper_word::LengthOutcome)
    requires window.valid(),
    ensures result == crate::wrapper_word_specs::length_outcome(
        crate::bit_specs::input_bits(scheduled_prefix(window.prefix_bytes(), chunks@)), total, validate),
        scheduled_bytes(chunks@) >= window.have_spec() || scheduled_bytes(chunks@) >= 4 ==>
            result == crate::wrapper_word_specs::length_outcome(
                crate::bit_specs::input_bits(window.prefix_bytes()), total, validate),
{
    let len = window.have();
    let ptr = window.as_ptr();
    let Tracked(permission) = window.borrow_storage();
    let ghost input = window.prefix_bytes();
    let ghost source = crate::bit_specs::input_bits(input);
    let mut reader = crate::bitreader_owned::BitReader::empty();
    let mut position = 0;
    let mut index = 0;
    let ghost mut offered: nat = 0;
    assert(chunks@.skip(0) =~= chunks@);
    while position < len && index < chunks.len()
        invariant window.valid(), index <= chunks.len(), position <= len, input.len() == len,
            offered + scheduled_bytes(chunks@.skip(index as int)) == scheduled_bytes(chunks@),
            position == if offered < len { offered } else { len as nat },
            input == window.prefix_bytes(), source == crate::bit_specs::input_bits(input),
            permission.initialized(0, len as nat),
            permission.values(0, len as nat) == input,
            permission.matches_range(ptr as *mut u8, 0, len as nat),
            reader.valid(), reader.clean_cache(), reader.count() < 32,
            reader.count() == 8 * position,
            crate::bit_specs::buffered_bits(reader.word(), reader.count()) == source.take(8 * position),
        decreases chunks.len() - index,
    {
        let budget = chunks[index];
        let take = core::cmp::min(budget, len - position);
        proof {
            let rest = chunks@.skip(index as int);
            assert(rest[0] == budget);
            assert(rest.drop_first() =~= chunks@.skip(index as int + 1));
            offered = offered + budget as nat;
        }
        index += 1;
        let next = ptr.wrapping_add(position);
        proof {
            vstd::arithmetic::div_mod::lemma_small_mod(
                ptr.addr() as nat + position as nat, usize::MAX as nat + 1);
            assert(permission.initialized(position as nat, take as nat)) by {
                assert forall|i: int| position <= i < position as int + take implies
                    #[trigger] permission.view().contents[i].is_init() by {}
            }
        }
        unsafe {
            reader.update_slice(next, take, Ghost(position as nat), Tracked(Some(permission)));
        }
        proof {
            assert(reader.source() =~= input.subrange(position as int, position as int + take));
            crate::bit_proofs::input_suffix(input, position as int);
            assert(crate::bit_specs::input_bits(reader.source())
                =~= source.subrange(8 * position, 8 * (position as int + take)));
            assert(crate::bit_specs::buffered_bits(reader.word(), reader.count())
                + crate::bit_specs::input_bits(reader.source())
                =~= source.take(8 * (position as int + take)));
        }
        let outcome = reader.read_gzip_length(total, validate);
        position += take;
        if !matches!(outcome, crate::wrapper_word::LengthOutcome::NeedInput) {
            proof {
                assert(source.take(8 * position).take(32) =~= source.take(32));
                let supplied = scheduled_prefix(input, chunks@);
                assert(supplied.len() >= position);
                assert(crate::bit_specs::input_bits(supplied)
                    =~= source.take(8 * supplied.len() as int));
                assert(crate::bit_specs::input_bits(supplied).take(32) =~= source.take(32));
            }
            assert!(position - reader.bytes_remaining() == 4);
            return outcome;
        }
    }
    assert(chunks@.skip(chunks.len() as int) =~= Seq::<usize>::empty());
    assert(scheduled_prefix(input, chunks@).len() == position);
    crate::wrapper_word::LengthOutcome::NeedInput
}

fn parse_window_extra_fields(window: &Window<'_>, maximum: usize, strict: bool)
    requires window.valid(),
{
    let len = window.have();
    let ptr = window.as_ptr();
    let Tracked(permission) = window.borrow_storage();
    let mut reader = crate::bitreader_owned::BitReader::empty();
    unsafe { reader.update_slice(ptr, len, Ghost(0), Tracked(Some(permission))); }
    let ready = reader.need_bits(5);
    assert!(ready.is_ok() == (len > 0));
    let mut length = 227;
    let mut back = 10;
    let mut was = 99;
    let length_result = reader.read_payload_length_extra(5, &mut length, &mut back, &mut was);
    assert!(length_result.is_ok() == ready.is_ok());
    if length_result.is_err() {
        assert(length_result == Err(crate::ReturnCode::Ok));
        assert!(length == 227 && back == 10 && was == 99);
        return;
    }
    assert(crate::huffman_specs::length_base(284) == 227
        && crate::huffman_specs::length_extra(284) == 5) by (compute);
    assert!(3 <= length && length <= 258 && was == length && back == 15);
    let ghost before_word = reader.word();
    let ghost before_count = reader.count();
    let ghost before_source = reader.source();
    let mut offset = 24577;
    let mode = reader.read_payload_distance_extra(13, &mut offset, &mut back, maximum, strict);
    assert(mode.is_ok() == (before_count as int + 8 * before_source.len() >= 13));
    if let Ok(mode) = mode {
        assert(crate::huffman_specs::distance_base(29) == 24577
            && crate::huffman_specs::distance_extra(29) == 13) by (compute);
        assert!(1 <= offset && offset <= 32768 && back == 28);
        assert(mode == if strict && offset > maximum {
            crate::header_state::Mode::Bad
        } else { crate::header_state::Mode::Match });
        assert(crate::bit_specs::buffered_bits(reader.word(), reader.count())
            + crate::bit_specs::input_bits(reader.source())
            == (crate::bit_specs::buffered_bits(before_word, before_count)
                + crate::bit_specs::input_bits(before_source)).skip(13));
    } else {
        assert(mode == Err(crate::ReturnCode::Ok));
        assert!(offset == 24577 && back == 15 && reader.bytes_remaining() == 0);
    }
}

fn parse_window_zlib_header(window: &Window<'_>, configured: u8, allowed: bool, initial: u32)
    requires window.valid(),
{
    let len = window.have();
    let ptr = window.as_ptr();
    let Tracked(permission) = window.borrow_storage();
    let mut reader = crate::bitreader_owned::BitReader::empty();
    unsafe { reader.update_slice(ptr, len, Ghost(0), Tracked(Some(permission))); }
    let ghost source = reader.source();
    let ready = reader.need_bits(16);
    assert!(reader.bytes_remaining_including_buffer() == len);
    assert!(ready.is_ok() == (len >= 2));
    if ready.is_err() {
        assert!(reader.bytes_remaining() == 0);
        assert(reader.count() == 8 * len);
        return;
    }
    assert(reader.count() == 16);
    let ghost word = reader.word();
    proof {
        assert(reader.source() == source.skip(2));
        crate::bit_proofs::input_suffix(source, 2);
        assert(crate::bit_specs::buffered_bits(word, 16)
            =~= crate::bit_specs::input_bits(source).take(16));
        assert(crate::bit_specs::buffered_bits(word, 16)
            + crate::bit_specs::input_bits(reader.source()) =~= crate::bit_specs::input_bits(source));
    }
    let mut width = configured;
    let mut limit = 123;
    let mut flags = -1;
    let mut checksum = 456;
    let outcome = reader.start_zlib_header(
        &mut width, &mut limit, &mut flags, &mut checksum, (allowed, initial));
    assert!(reader.bytes_remaining() == len - 2);
    assert(reader.source() == source.skip(2));
    assert(reader.clean_cache() && reader.cache_valid());
    let remaining = reader.bytes_remaining_including_buffer();
    proof {
        match crate::zlib_header_specs::decode(word, configured, allowed) {
            Ok((length, dictionary)) => {
                assert(outcome == Ok(dictionary));
                assert(limit == 1usize << length && flags == 0 && checksum == initial);
                assert(remaining == len - 2);
                assert(reader.word() == 0 && reader.count() == 0);
            },
            Err(message) => {
                assert(outcome == Err(message));
                assert(limit == 123 && flags == -1 && checksum == 456);
                assert(reader.count() == 16 - crate::zlib_header_specs::consumed(word, allowed));
                assert(crate::bit_specs::buffered_bits(reader.word(), reader.count())
                    + crate::bit_specs::input_bits(reader.source())
                    == crate::bit_specs::input_bits(source).skip(
                        crate::zlib_header_specs::consumed(word, allowed) as int));
            },
        }
    }
}

fn parse_window_tables_and_literal(window: &Window<'_>)
    requires window.valid(),
{
    use crate::header_state::{Codes, HeaderAction, Mode, Table};
    use crate::header_tables::{HeaderResult, InstallOutcome};
    let len = window.have();
    let ptr = window.as_ptr();
    let Tracked(permission) = window.borrow_storage();
    let mut reader = crate::bitreader_owned::BitReader::empty();
    unsafe { reader.update_slice(ptr, len, Ghost(0), Tracked(Some(permission))); }
    let mut mode = Mode::Table;
    let mut saved = Mode::Head;
    let mut nlen = 0;
    let mut ndist = 0;
    let mut ncode = 0;
    let mut len_table = Table { codes: Codes::Fixed, bits: 0 };
    let mut dist_table = Table { codes: Codes::Fixed, bits: 0 };
    let mut next = 0;
    let mut lengths = [0u16; 320];
    let mut have = 0;
    let zero = crate::Code { op: 0, bits: 0, val: 0 };
    let mut table = [zero; 128];
    let mut literals = [zero; crate::ENOUGH_LENS];
    let mut distances = [zero; crate::ENOUGH_DISTS];
    let mut work = [0u16; 288];
    let result = reader.read_header_and_tables(
        &mut mode, &mut saved, &mut nlen, &mut ndist, &mut ncode,
        &mut len_table, &mut dist_table, &mut next, &mut lengths, &mut have,
        &mut table, &mut literals, &mut distances, &mut work);
    assert!(reader.bytes_remaining() <= len);
    assert(reader.clean_cache() && reader.cache_valid());
    match result {
        HeaderResult::Tables(InstallOutcome::Complete) => {
            assert(mode == Mode::Len_);
            let mut back = 0;
            let mut length = 0;
            let mut extra = 0;
            let payload = reader.read_payload_literal(
                &literals, len_table.bits, &mut back, &mut length, &mut extra);
            assert(payload.is_ok() || payload == Err(crate::ReturnCode::Ok));
            assert!(reader.bytes_remaining() <= len);
        },
        HeaderResult::Reading(HeaderAction::NeedInput) => {
            assert(saved == mode);
            reader.read_header_and_tables(
                &mut mode, &mut saved, &mut nlen, &mut ndist, &mut ncode,
                &mut len_table, &mut dist_table, &mut next, &mut lengths, &mut have,
                &mut table, &mut literals, &mut distances, &mut work);
            assert!(reader.bytes_remaining() <= len);
            assert(reader.cache_valid());
        },
        _ => { assert(mode == Mode::Bad); },
    }
}

fn read_window_bytes(window: &Window<'_>, out: &mut [u8], chunk: usize) -> (written: usize)
    requires window.valid(), chunk > 0,
    ensures written == if old(out).len() < window.have_spec() { old(out).len() as nat }
            else { window.have_spec() as nat },
        final(out)@ == window.prefix_bytes().take(written as int) + old(out)@.skip(written as int),
{
    let len = window.have();
    let ptr = window.as_ptr();
    let Tracked(permission) = window.borrow_storage();
    let mut reader = crate::bitreader_owned::BitReader::empty();
    unsafe { reader.update_slice(ptr, len, Ghost(0), Tracked(Some(permission))); }
    let ghost source = reader.source();
    let ghost before = out@;
    let mut written = 0;
    while written < out.len() && reader.bytes_remaining() > 0
        invariant chunk > 0, written <= out.len(), written <= len,
            out.len() == before.len(), source == window.prefix_bytes(), source.len() == len,
            out@ == source.take(written as int) + before.skip(written as int),
            reader.valid(), reader.clean_cache(), reader.count() == 0,
            reader.remaining() == len - written,
            reader.source() == source.skip(written as int),
        decreases len - written,
    {
        let end = written + core::cmp::min(chunk, out.len() - written);
        let count = reader.read_bytes(&mut out[written..end]);
        proof {
            assert(source.take(written as int) + source.skip(written as int).take(count as int)
                =~= source.take(written as int + count as int));
            assert(out@ =~= source.take(written as int + count as int)
                + before.skip(written as int + count as int));
        }
        written += count;
    }
    written
}

fn partition_initialize_reclaim<T>(value: T, input: &[u8]) -> (result: T)
    requires vstd::layout::size_of::<T>() <= crate::allocation_layout::MAX_STATE_SIZE,
        64nat % vstd::layout::align_of::<T>() == 0,
    ensures result == value,
{
    vstd::layout::layout_for_type_is_valid::<T>();
    let layout = crate::allocation_layout::for_state_size(core::mem::size_of::<T>());
    let (ptr, Tracked(raw), Tracked(dealloc)) = allocate(layout.total_size, 1);
    if ptr.addr() == 0 || ptr.addr() > usize::MAX - layout.total_size {
        deallocate(ptr, layout.total_size, 1, Tracked(raw), Tracked(dealloc));
        return value;
    }
    let parts = unsafe { crate::allocation_partition::partition::<T>(ptr, &layout, Tracked(raw)) };
    let tracked mut permission = parts.permission.get();
    ptr_mut_write(parts.state, Tracked(&mut permission.state), value);
    {
        let mut window = unsafe {
            Window::from_raw_parts(
                parts.window, 32832, Tracked(StoragePermission::Borrowed(&mut permission.window)))
        };
        window.initialize_storage();
        window.append_without_checksum(input);
        assert(window.storage_initialized());
        let returned = window.take().into_raw_parts(&mut Tracked(None));
        assert!(returned.0 == parts.window && returned.1 == 32832);
    }
    let result = ptr_mut_read(parts.state, Tracked(&mut permission.state));
    proof { permission.window.leak_contents(); }
    let tracked reclaimed = permission.reclaim(ptr, layout.total_size);
    deallocate(ptr, layout.total_size, 1, Tracked(reclaimed), Tracked(dealloc));
    result
}

fn empty_owners_and_release(input: &[u8]) {
    let returned;
    {
        let mut window = Window::empty();
        assert!(window.is_empty() && window.size() == 0);
        assert!(window.have() == 0 && window.next() == 0);
        window.initialize_storage();
        window.append_without_checksum(input);
        assert(window.history() == Seq::<u8>::empty());
        assert!(window.as_slice().len() == 0);
        window.clear();
        returned = window.take().into_raw_parts(&mut Tracked(None));
        assert!(window.as_slice().is_empty() && window.is_empty());
    }
    assert!(returned.1 == 0);
    assert!(returned.0.addr() != 0);
    let ghost before_release;
    {
        let mut writer = Writer::new(&mut []);
        let copied = writer.copy_stored(input, input.len());
        assert!(copied == (0, input.len()) && writer.remaining() == 0 && writer.filled().len() == 0);
        proof {
            writer.release_frame();
            before_release = writer;
        }
    }
    assert(has_resolved(before_release));
    assert(before_release.released().contents == Seq::<vstd::raw_ptr::MemContents<u8>>::empty());
}

fn clone_and_release(initial: &[MaybeUninit<u8>], have: usize) -> bool
    requires 1 <= initial.len() <= isize::MAX, have <= initial.len(),
        forall|i: int| 0 <= i < have ==> #[trigger] initial@[i].mem_contents().is_init(),
{
    let capacity = initial.len();
    vstd::layout::layout_for_type_is_valid::<u8>();
    proof {
        vstd::arithmetic::div_mod::lemma_mod_is_zero(1, vstd::layout::align_of::<u8>());
    }
    let (source, Tracked(source_raw), Tracked(source_dealloc)) = allocate(capacity, 1);
    if source.addr() == 0 || source.addr() > usize::MAX - capacity {
        deallocate(source, capacity, 1, Tracked(source_raw), Tracked(source_dealloc));
        return false;
    }
    let (destination, Tracked(destination_raw), Tracked(destination_dealloc)) = allocate(capacity, 1);
    if destination.addr() == 0 || destination.addr() > usize::MAX - capacity {
        deallocate(destination, capacity, 1, Tracked(destination_raw), Tracked(destination_dealloc));
        deallocate(source, capacity, 1, Tracked(source_raw), Tracked(source_dealloc));
        return false;
    }
    let tracked mut source_permission = from_raw(source_raw, source, capacity);
    let tracked mut destination_permission = from_raw(destination_raw, destination, capacity);
    {
        let bytes = slice_uninit_mut(
            source as *mut MaybeUninit<u8>, capacity, Ghost(0), Tracked(&mut source_permission));
        bytes.copy_from_slice(initial);
    }
    let returned_source;
    let returned_destination;
    {
        let mut original = unsafe {
            Window::from_raw_parts(
                source, capacity, Tracked(StoragePermission::Borrowed(&mut source_permission)))
        };
        proof {
            original.initialized_prefix(have as nat);
        }
        unsafe { original.set_have(have); }
        let cloned = unsafe {
            original.clone_to(
                destination, capacity, Tracked(StoragePermission::Borrowed(&mut destination_permission)))
        };
        assert(cloned.contents() == original.contents());
        assert(cloned.prefix_bytes() == original.prefix_bytes());
        assert!(cloned.have() == have && cloned.next() == original.next());
        assert!(cloned.as_slice() == original.as_slice());
        returned_destination = cloned.into_raw_parts(&mut Tracked(None));
        returned_source = original.into_raw_parts(&mut Tracked(None));
    }
    assert(source_permission.view().contents == destination_permission.view().contents);
    assert forall|i: int| 0 <= i < capacity implies
        #[trigger] destination_permission.view().contents[i] == initial@[i].mem_contents() by {}
    proof {
        source_permission.leak_contents();
        destination_permission.leak_contents();
    }
    let tracked source_raw = source_permission.into_raw();
    let tracked destination_raw = destination_permission.into_raw();
    deallocate(returned_destination.0, returned_destination.1, 1,
        Tracked(destination_raw), Tracked(destination_dealloc));
    deallocate(returned_source.0, returned_source.1, 1, Tracked(source_raw), Tracked(source_dealloc));
    true
}

fn append_clear_release(size: usize, first: &[u8], second: &[u8], count: usize) -> bool
    requires size <= isize::MAX - 64,
{
    let capacity = size + 64;
    vstd::layout::layout_for_type_is_valid::<u8>();
    proof {
        vstd::arithmetic::div_mod::lemma_mod_is_zero(1, vstd::layout::align_of::<u8>());
    }
    let (ptr, Tracked(raw), Tracked(dealloc)) = allocate(capacity, 1);
    if ptr.addr() == 0 || ptr.addr() > usize::MAX - capacity {
        deallocate(ptr, capacity, 1, Tracked(raw), Tracked(dealloc));
        return false;
    }
    let tracked mut permission = from_raw(raw, ptr, capacity);
    let ghost initial_contents;
    let returned;
    let ghost before_clear;
    {
        let mut window = unsafe {
            Window::from_raw_parts(ptr, capacity, Tracked(StoragePermission::Borrowed(&mut permission)))
        };
        window.initialize_storage();
        proof { initial_contents = window.contents(); }
        assert!(window.size() == size);
        assert!(window.as_ptr() == ptr as *const u8);
        assert!(window.as_mut_ptr() == ptr);
        window.append_without_checksum(first);
        let ghost first_have = window.have_spec();
        assert(window.history() =~= first@.skip(first.len() as int - first_have));
        window.append_without_checksum(second);
        assert(window.history() =~= (first@ + second@)
            .skip(first.len() as int + second.len() as int - window.have_spec()));
        empty_reader_input();
        primed_reader_owner();
        read_window_input(&window, window.have() / 2);
        scan_window_with_reader(&window, window.have() / 2);
        refill_window_reader(&window, 3, 5);
        parse_window_stored_header(&window);
        parse_window_wrapper_words(&window, first.len(), true);
        parse_window_wrapper_words(&window, second.len(), false);
        parse_window_extra_fields(&window, 32767, true);
        parse_window_extra_fields(&window, 0, false);
        let mut read_back = [0xa5u8; 11];
        read_window_bytes(&window, &mut read_back, 3);
        if size <= 32 {
            read_chunked_window_identifier(&window, &[1; 32]);
            read_chunked_window_identifier(&window, &[usize::MAX; 32]);
            read_chunked_window_identifier(&window, &[]);
            read_chunked_window_identifier(&window, &[0; 32]);
            read_chunked_window_identifier(&window, &[0, 1, 0, usize::MAX]);
            read_chunked_window_identifier(&window, &[0, 1, 0, 2]);
            read_chunked_window_length(&window, &[3; 32], first.len(), true);
            read_chunked_window_length(&window, &[usize::MAX; 32], second.len(), false);
            read_chunked_window_length(&window, &[], first.len(), true);
            read_chunked_window_length(&window, &[0; 32], first.len(), true);
            read_chunked_window_length(&window, &[0, 1, 0, usize::MAX], second.len(), false);
            read_chunked_window_length(&window, &[0, 1, 0, 2], second.len(), true);
            let mut dictionary = [MaybeUninit::<u8>::uninit(); 33];
            let ghost before_dictionary = dictionary@;
            let copied = window.copy_history(&mut dictionary);
            assert(copied <= 32);
            assert forall|i: int| 0 <= i < copied implies
                #[trigger] dictionary@[i].mem_contents() == MemContents::Init(
                    (first@ + second@)[first.len() as int + second.len() as int - copied + i]) by {}
            assert(dictionary@.skip(copied as int)[32 - copied]
                == before_dictionary.skip(copied as int)[32 - copied]);
            assert(dictionary@[32].mem_contents().is_uninit());
        }
        let ghost original = window;
        let mut i = 0;
        while i < count
            invariant i <= count, window == original, window.valid(),
            decreases count - i,
        {
            let working = window.take();
            assert!(window.is_empty() && window.as_slice().is_empty());
            window = working;
            i += 1;
        }
        let expected = core::cmp::min(size, first.len().saturating_add(second.len()));
        assert!(window.have() == expected);
        assert!(window.as_slice().len() == expected);
        proof { before_clear = window.contents(); }
        window.clear();
        assert!(window.as_slice().is_empty());
        assert!(window.next() == 0);
        assert(window.history() == Seq::<u8>::empty());
        assert(window.contents() == before_clear);
        assert(window.contents().skip(size as int) == initial_contents.skip(size as int));
        proof { window.initialized_prefix(capacity as nat); }
        unsafe { window.set_have(capacity); }
        assert!(window.as_slice().len() == capacity);
        assert!(window.next() == 0);
        assert(window.contents() == before_clear);
        proof { window.initialized_prefix(0); }
        unsafe { window.set_have(0); }
        assert!(window.as_slice().is_empty());
        returned = window.take().into_raw_parts(&mut Tracked(None));
        assert!(returned.0 == ptr && returned.1 == capacity);
        assert!(window.as_slice().is_empty() && window.is_empty());
    }
    assert(permission.view().contents == before_clear);
    assert(permission.view().contents.skip(size as int) == initial_contents.skip(size as int));
    proof { permission.leak_contents(); }
    let tracked raw = permission.into_raw();
    deallocate(returned.0, returned.1, 1, Tracked(raw), Tracked(dealloc));
    true
}

fn copy_window_range<const N: usize>(
    size: usize, input: &[u8], start: usize, end: usize, spare: usize, padded: bool, dispatch: u8,
) -> bool
    requires 0 < N <= 64, size <= isize::MAX - 64,
        start <= end <= size, end <= input.len(),
        end - start < isize::MAX,
        spare <= isize::MAX - 1 - (end - start),
{
    let window_capacity = size + 64;
    let output_capacity = 1 + (end - start) + spare;
    vstd::layout::layout_for_type_is_valid::<u8>();
    proof {
        vstd::arithmetic::div_mod::lemma_mod_is_zero(1, vstd::layout::align_of::<u8>());
    }
    let (window_ptr, Tracked(window_raw), Tracked(window_dealloc)) = allocate(window_capacity, 1);
    if window_ptr.addr() == 0 || window_ptr.addr() > usize::MAX - window_capacity {
        deallocate(window_ptr, window_capacity, 1, Tracked(window_raw), Tracked(window_dealloc));
        return false;
    }
    let (output_ptr, Tracked(output_raw), Tracked(output_dealloc)) = allocate(output_capacity, 1);
    if output_ptr.addr() == 0 || output_ptr.addr() > usize::MAX - output_capacity {
        deallocate(output_ptr, output_capacity, 1, Tracked(output_raw), Tracked(output_dealloc));
        deallocate(window_ptr, window_capacity, 1, Tracked(window_raw), Tracked(window_dealloc));
        return false;
    }
    let tracked mut window_permission = from_raw(window_raw, window_ptr, window_capacity);
    let tracked mut output_permission = from_raw(output_raw, output_ptr, output_capacity);
    let ghost initial_output = output_permission.view().contents;
    let ghost window_contents;
    let ghost copied_bytes;
    let ghost last_writer;
    {
        let mut window = unsafe {
            Window::from_raw_parts(
                window_ptr, window_capacity, Tracked(StoragePermission::Borrowed(&mut window_permission)))
        };
        window.initialize_storage();
        window.append_without_checksum(input);
        proof {
            window_contents = window.contents();
            copied_bytes = window.prefix_bytes().subrange(start as int, end as int);
        }
        let mut writer = unsafe {
            Writer::new_uninit(output_ptr, output_capacity, Tracked(&mut output_permission))
        };
        writer.push(17);
        proof {
            writer.storage_len();
            assert forall|i: int| 1 <= i < output_capacity implies
                #[trigger] writer.contents()[i] == initial_output[i] by {
                assert(writer.contents().skip(1)[i - 1] == initial_output.skip(1)[i - 1]);
            }
        }
        let ghost after_push = writer.contents();
        if dispatch == 1 {
            writer.extend_from_window(&window, start..end);
        } else if dispatch == 2 {
            writer.extend_from_window_with_features::<{ crate::cpu_features::CpuFeatures::AVX2 }>(
                &window, start..end);
        } else if padded {
            writer.extend_from_window_help::<N>(&window, start..end);
        } else {
            writer.extend_from_window_unpadded(&window, start..end);
        }
        proof {
            writer.storage_len();
            assert forall|i: int| 1 + end - start <= i < output_capacity implies
                #[trigger] writer.contents()[i] == initial_output[i] by {
                assert(writer.contents().skip((1 + end - start) as int)[i - (1 + end - start)]
                    == after_push.skip((1 + end - start) as int)[i - (1 + end - start)]);
            }
        }
        assert!(writer.len() == 1 + end - start);
        assert!(writer.remaining() == spare);
        assert(writer.bytes() == seq![17u8] + copied_bytes);
        assert(window.contents() == window_contents);
        let bytes = writer.filled();
        let source = window.as_slice();
        assert!(bytes[0] == 17);
        let mut i = 0;
        while i < end - start
            invariant i <= end - start, start <= end <= source.len(),
                bytes@ == seq![17u8] + source@.subrange(start as int, end as int),
            decreases end - start - i,
        {
            assert!(bytes[1 + i] == source[start + i]);
            i += 1;
        }
        proof {
            assert(writer.contents().skip((1 + end - start) as int)
                =~= initial_output.skip((1 + end - start) as int));
            writer.release_frame();
            last_writer = writer;
            window.release_frame();
        }
        let _ = window.into_raw_parts(&mut Tracked(None));
    }
    assert(has_resolved(last_writer));
    assert(window_permission.view().contents == window_contents);
    assert(output_permission.values(0, (1 + end - start) as nat) == seq![17u8] + copied_bytes);
    assert(output_permission.view().contents.skip((1 + end - start) as int)
        == initial_output.skip((1 + end - start) as int));
    proof {
        window_permission.leak_contents();
        output_permission.leak_contents();
    }
    deallocate(window_ptr, window_capacity, 1, Tracked(window_permission.into_raw()), Tracked(window_dealloc));
    deallocate(output_ptr, output_capacity, 1, Tracked(output_permission.into_raw()), Tracked(output_dealloc));
    true
}

}

pub fn main() {
    for capacity in [1, 2, 128, 32768] {
        assert!(symbol_initialize_release(capacity));
    }
    for bits in 9..=15 {
        let wsize = 1usize << bits;
        let initial: Vec<_> = (0..2 * wsize).map(|i| (i / wsize * 37 + i % 251) as u8).collect();
        for start in [wsize + 1, 2 * wsize] {
            assert!(encoder_window_slide_release(&initial, bits, start));
        }
    }
    for (first, last) in [(0, 0), (17, 42), (255, 0), (0, 255)] {
        assert!(encoder_window_borrow_release(first, last));
    }
    assert_eq!(partition_initialize_reclaim(37u8, &[1, 2, 3]), 37);
    assert_eq!(partition_initialize_reclaim(91u8, &[42; 33000]), 91);
    empty_owners_and_release(&[]);
    empty_owners_and_release(&[23, 42, 99]);
    for capacity in [1, 64, 65, 128] {
        let mut initial: Vec<_> = (0..capacity)
            .map(|i| MaybeUninit::new((i % 127) as u8)).collect();
        assert!(clone_and_release(&initial, capacity));
        initial[capacity - 1] = MaybeUninit::uninit();
        assert!(clone_and_release(&initial, capacity - 1));
        assert!(clone_and_release(&initial, 0));
    }
    let first = [1u8, 2, 3];
    let second = [4u8, 5, 6, 7, 8, 9];
    for size in [0, 1, 2, 4, 8, 16] {
        for split in 0..=first.len() {
            for count in [0, 1, 3, 17] {
                assert!(append_clear_release(size, &first[..split], &second, count));
                assert!(append_clear_release(size, &first[..split], &[], count));
            }
        }
        let have = core::cmp::min(size, second.len());
        for start in 0..=have {
            for end in start..=have {
                for spare in [0, 3] {
                    for dispatch in 0..=2 {
                        assert!(copy_window_range::<8>(
                            size, &second, start, end, spare, false, dispatch));
                    }
                }
                fn exercise_padded_window<const N: usize>() {
                    let size = 2 * N + 1;
                    let input: Vec<u8> = (0..size + 3).map(|i| (i % 127) as u8).collect();
                    for start in [0, 1, size] {
                        for length in [0, 1, N - 1, N, N + 1] {
                            let end = core::cmp::min(size, start + length);
                            for spare in [0, N - 1, N, N + 1] {
                                for dispatch in 0..=2 {
                                    assert!(copy_window_range::<N>(
                                        size, &input, start, end, spare, true, dispatch));
                                }
                            }
                        }
                    }
                }
                exercise_padded_window::<8>();
                exercise_padded_window::<16>();
                exercise_padded_window::<32>();
                exercise_padded_window::<64>();
            }
        }
    }
}
