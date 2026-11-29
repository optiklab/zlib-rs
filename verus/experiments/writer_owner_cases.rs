use crate::writer_owned::Writer;
use core::mem::MaybeUninit;
use vstd::prelude::*;
use vstd::raw_ptr::*;
use vstd::raw_slice::*;
use vstd::std_specs::maybe_uninit::MaybeUninitAdditionalSpecFns;

verus! {

fn repeated_handoff_and_release(capacity: usize, count: usize) -> bool
    requires 1 <= capacity <= isize::MAX,
{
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
    let ghost last_writer;
    {
        let mut writer = unsafe { Writer::new_uninit(ptr, capacity, Tracked(&mut permission)) };
        writer.push(17);
        let ghost original = writer;
        let mut i = 0;
        while i < count
            invariant i <= count, writer == original, writer.valid(),
            decreases count - i,
        {
            let working = writer.take();
            writer.restore(working);
            i += 1;
        }
        assert!(writer.capacity() == capacity && writer.filled() == &[17u8]);
        proof {
            writer.release_frame();
            last_writer = writer;
        }
    }
    assert(has_resolved(last_writer));
    assert(permission.values(0, 1) == seq![17u8]);
    proof { permission.leak_contents(); }
    deallocate(ptr, capacity, 1, Tracked(permission.into_raw()), Tracked(dealloc));
    true
}

fn handoff_and_release(capacity: usize, first: &[u8], second: &[u8]) -> bool
    requires 1 <= capacity <= isize::MAX,
{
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
    let ghost initial = permission.view().contents;
    let ghost last_writer;
    let copied_first;
    let copied_second;
    {
        let mut writer = unsafe { Writer::new_uninit(ptr, capacity, Tracked(&mut permission)) };
        writer.push(17);
        let ghost seeded = writer.contents();
        proof { writer.storage_len(); }
        assert(seeded.skip(1) == initial.skip(1));
        let mut working = writer.take();
        assert(working.contents() == seeded);
        assert!(writer.capacity() == 0 && writer.remaining() == 0);
        assert!(working.capacity() == capacity && working.filled() == &[17u8]);
        let result = working.copy_stored(first, first.len());
        copied_first = result.0;
        let ghost middle = working.contents();
        assert(middle.skip(1 + copied_first as int) == seeded.skip(1 + copied_first as int));
        proof {
            working.storage_len();
            vstd::seq_lib::lemma_seq_skip_of_skip(seeded, 1, copied_first as int);
            vstd::seq_lib::lemma_seq_skip_of_skip(initial, 1, copied_first as int);
            assert(seeded.skip(1).skip(copied_first as int)
                == initial.skip(1).skip(copied_first as int));
            assert(middle.skip(1 + copied_first as int) == initial.skip(1 + copied_first as int));
        }
        writer.restore(working);
        assert!(writer.len() == 1 + copied_first);
        assert!(writer.remaining() == capacity - 1 - copied_first);
        let mut working = writer.take();
        assert!(working.len() == 1 + copied_first);
        let result = working.copy_stored(second, second.len());
        copied_second = result.0;
        writer.restore(working);
        assert!(writer.len() == 1 + copied_first + copied_second);
        assert(writer.bytes() == seq![17u8] + first@.take(copied_first as int)
            + second@.take(copied_second as int));
        proof {
            vstd::seq_lib::lemma_seq_skip_of_skip(middle, 1 + copied_first as int, copied_second as int);
            vstd::seq_lib::lemma_seq_skip_of_skip(initial, 1 + copied_first as int, copied_second as int);
            assert(writer.contents().skip(writer.filled_spec() as int)
                == initial.skip(writer.filled_spec() as int));
        }
        assert!(writer.next_out().addr() == ptr.addr() + 1 + copied_first + copied_second);
        proof {
            writer.release_frame();
            last_writer = writer;
        }
    }
    assert(has_resolved(last_writer));
    assert(permission.values(0, 1 + copied_first as nat + copied_second as nat)
        == seq![17u8] + first@.take(copied_first as int) + second@.take(copied_second as int));
    assert(permission.view().contents.skip(1 + copied_first as int + copied_second as int)
        == initial.skip(1 + copied_first as int + copied_second as int));
    proof { permission.leak_contents(); }
    deallocate(ptr, capacity, 1, Tracked(permission.into_raw()), Tracked(dealloc));
    true
}

fn raw_copy_and_release<const N: usize>(
    initial: &[MaybeUninit<u8>], source: usize, destination: usize, length: usize,
    same_buffer: bool,
) -> bool
    requires N > 0, 1 <= initial.len() <= isize::MAX,
        source <= initial.len(), length <= initial.len() - source,
        destination <= initial.len(), length <= initial.len() - destination,
        same_buffer ==> source + length <= destination || destination + length <= source,
        forall|step: nat| step * N < length ==>
            #[trigger] crate::writer_owned::chunk_fits(initial@.len(), source as nat, step, N as nat),
{
    let capacity = initial.len();
    vstd::layout::layout_for_type_is_valid::<u8>();
    proof {
        vstd::arithmetic::div_mod::lemma_mod_is_zero(1, vstd::layout::align_of::<u8>());
    }
    let (input, Tracked(input_raw), Tracked(input_dealloc)) = allocate(capacity, 1);
    if input.addr() == 0 || input.addr() > usize::MAX - capacity {
        deallocate(input, capacity, 1, Tracked(input_raw), Tracked(input_dealloc));
        return false;
    }
    let (output, Tracked(output_raw), Tracked(output_dealloc)) = allocate(capacity, 1);
    if output.addr() == 0 || output.addr() > usize::MAX - capacity {
        deallocate(output, capacity, 1, Tracked(output_raw), Tracked(output_dealloc));
        deallocate(input, capacity, 1, Tracked(input_raw), Tracked(input_dealloc));
        return false;
    }
    let tracked mut input_permission = from_raw(input_raw, input, capacity);
    let tracked mut output_permission = from_raw(output_raw, output, capacity);
    {
        let bytes = slice_uninit_mut(
            input as *mut MaybeUninit<u8>, capacity, Ghost(0), Tracked(&mut input_permission));
        bytes.copy_from_slice(initial);
    }
    {
        let bytes = slice_uninit_mut(
            output as *mut MaybeUninit<u8>, capacity, Ghost(0), Tracked(&mut output_permission));
        bytes.copy_from_slice(initial);
    }
    proof {
        broadcast use vstd::layout::group_layout_axioms;
        vstd::arithmetic::div_mod::lemma_small_mod(
            input.addr() as nat + source as nat, usize::MAX as nat + 1);
        vstd::arithmetic::div_mod::lemma_small_mod(
            output.addr() as nat + source as nat, usize::MAX as nat + 1);
        vstd::arithmetic::div_mod::lemma_small_mod(
            output.addr() as nat + destination as nat, usize::MAX as nat + 1);
    }
    let dst = output.wrapping_add(destination) as *mut MaybeUninit<u8>;
    if same_buffer {
        let src = output.wrapping_add(source) as *const MaybeUninit<u8>;
        unsafe {
            crate::writer_owned::copy_chunk_unchecked::<N>(
                src, dst, length, Ghost(source as nat), Ghost(destination as nat),
                Tracked(None), Tracked(&mut output_permission));
        }
    } else {
        let src = input.wrapping_add(source) as *const MaybeUninit<u8>;
        unsafe {
            crate::writer_owned::copy_chunk_unchecked::<N>(
                src, dst, length, Ghost(source as nat), Ghost(destination as nat),
                Tracked(Some(&input_permission)), Tracked(&mut output_permission));
        }
    }
    assert forall|i: int| 0 <= i < capacity implies
        #[trigger] output_permission@.contents[i] ==
            if destination <= i < destination + length {
                initial@[source + i - destination].mem_contents()
            } else { initial@[i].mem_contents() } by {}
    assert forall|i: int| 0 <= i < capacity implies
        #[trigger] input_permission@.contents[i] == initial@[i].mem_contents() by {}
    proof {
        input_permission.leak_contents();
        output_permission.leak_contents();
    }
    deallocate(input, capacity, 1, Tracked(input_permission.into_raw()), Tracked(input_dealloc));
    deallocate(output, capacity, 1, Tracked(output_permission.into_raw()), Tracked(output_dealloc));
    true
}

fn store_prefix_and_release<const N: usize>(
    chunk: [MaybeUninit<u8>; N], capacity: usize, start: usize, count: usize,
) -> bool
    requires 1 <= capacity <= isize::MAX,
        start <= capacity, count <= capacity - start, count <= N,
{
    vstd::layout::layout_for_type_is_valid::<u8>();
    proof {
        vstd::arithmetic::div_mod::lemma_mod_is_zero(1, vstd::layout::align_of::<u8>());
    }
    let (ptr, Tracked(raw), Tracked(dealloc)) = allocate(capacity, 1);
    if ptr.addr() == 0 || ptr.addr() > usize::MAX - capacity {
        deallocate(ptr, capacity, 1, Tracked(raw), Tracked(dealloc));
        return false;
    }
    let mut permission = Tracked(from_raw(raw, ptr, capacity));
    {
        let storage = slice_uninit_mut(
            ptr as *mut MaybeUninit<u8>, capacity, Ghost(0),
            Tracked(permission.borrow_mut()));
        crate::match_fill::fill_region(storage, MaybeUninit::new(0xa5));
    }
    let ghost before = permission@.view().contents;
    let ghost source = chunk@;
    proof {
        broadcast use vstd::layout::group_layout_axioms;
        vstd::arithmetic::div_mod::lemma_small_mod(
            ptr.addr() as nat + start as nat, usize::MAX as nat + 1);
    }
    let out = ptr.wrapping_add(start) as *mut MaybeUninit<u8>;
    unsafe {
        crate::writer_owned::store_chunk_prefix(
            out, chunk, count, Ghost(start as nat), Tracked(permission.borrow_mut()));
    }
    assert(permission@.view().contents.take(start as int) =~= before.take(start as int));
    assert(permission@.view().contents.skip(start as int + count as int)
        =~= before.skip(start as int + count as int));
    assert forall|i: int| 0 <= i < count implies
        #[trigger] permission@.view().contents[start + i] == source[i].mem_contents() by {}
    proof {
        if permission@.initialized(start as nat, count as nat) {
            assert forall|i: int| 0 <= i < count implies
                #[trigger] source[i].mem_contents().is_init() by {
                assert(permission@.view().contents[start + i].is_init());
            }
        }
        if forall|i: int| 0 <= i < count ==> #[trigger] source[i].mem_contents().is_init() {
            assert forall|i: int| start <= i < start + count implies
                #[trigger] permission@.view().contents[i].is_init() by {
                assert(source[i - start].mem_contents().is_init());
            }
        }
    }
    assert(permission@.initialized(start as nat, count as nat)
        <==> (forall|i: int| 0 <= i < count ==> #[trigger] source[i].mem_contents().is_init()));
    if N <= capacity - start {
        let loaded = unsafe {
            crate::writer_owned::load_chunk::<N>(
                out, Ghost(start as nat), Tracked(permission.borrow()))
        };
        assert forall|i: int| 0 <= i < N implies
            #[trigger] loaded@[i].mem_contents() ==
                if i < count { source[i].mem_contents() } else { before[start + i] } by {}
    }
    proof { permission.borrow_mut().leak_contents(); }
    deallocate(ptr, capacity, 1, Tracked(permission.get().into_raw()), Tracked(dealloc));
    true
}

fn copy_and_release(capacity: usize, input: &[u8], left: usize) -> bool
    requires
        1 <= capacity <= isize::MAX,
{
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
    let copied;
    let ghost last_writer;
    {
        let mut writer = unsafe { Writer::new_uninit(ptr, capacity, Tracked(&mut permission)) };
        assert!(writer.next_out() as *mut u8 == ptr);
        writer.push(17);
        let result = writer.copy_stored(input, left);
        copied = result.0;
        assert!(writer.len() == 1 + copied);
        assert!(writer.remaining() == capacity - 1 - copied);
        let cursor = writer.next_out();
        assert!(cursor.addr() == ptr.addr() + 1 + copied);
        assert(cursor@.provenance == ptr@.provenance);
        let bytes = writer.filled();
        assert!(bytes[0] == 17);
        let mut i = 0;
        while i < copied
            invariant
                i <= copied,
                copied <= input.len(),
                bytes@ == seq![17u8] + input@.take(copied as int),
            decreases copied - i,
        {
            assert!(bytes[i + 1] == input[i]);
            i += 1;
        }
        proof {
            writer.release_frame();
            last_writer = writer;
        }
    }
    assert(has_resolved(last_writer));
    assert(permission.initialized(0, (1 + copied) as nat));
    assert(permission.values(0, (1 + copied) as nat) == seq![17u8] + input@.take(copied as int));
    proof {
        permission.leak_contents();
    }
    let tracked raw = permission.into_raw();
    deallocate(ptr, capacity, 1, Tracked(raw), Tracked(dealloc));
    true
}

fn copy_in_two_chunks(capacity: usize, input: &[u8], left: usize, split: usize) -> bool
    requires
        1 <= capacity <= isize::MAX,
        split <= input.len(),
{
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
    let first;
    let ghost first_writer;
    {
        let mut writer = unsafe { Writer::new_uninit(ptr, capacity, Tracked(&mut permission)) };
        first = writer.copy_stored(&input[..split], left);
        proof {
            assert(writer.bytes() =~= input@.take(first.0 as int));
            writer.release_frame();
            first_writer = writer;
        }
    }
    assert(has_resolved(first_writer));
    let total;
    let ghost second_writer;
    {
        let mut writer = unsafe {
            Writer::new_uninit_raw(ptr, first.0, capacity, Tracked(&mut permission))
        };
        let second = writer.copy_stored(&input[first.0..], first.1);
        total = first.0 + second.0;
        proof {
            assert(writer.bytes() =~= input@.take(total as int));
            writer.release_frame();
            second_writer = writer;
        }
        let expected = core::cmp::min(left, core::cmp::min(capacity, input.len()));
        assert!(total == expected);
        assert!(second.1 == left - total);
        let bytes = writer.filled();
        let mut i = 0;
        while i < total
            invariant
                i <= total,
                total <= input.len(),
                bytes@ == input@.take(total as int),
            decreases total - i,
        {
            assert!(bytes[i] == input[i]);
            i += 1;
        }
    }
    assert(has_resolved(second_writer));
    assert(permission.values(0, total as nat) == input@.take(total as int));
    proof {
        permission.leak_contents();
    }
    let tracked raw = permission.into_raw();
    deallocate(ptr, capacity, 1, Tracked(raw), Tracked(dealloc));
    true
}

fn match_and_release<const N: usize>(
    capacity: usize, input: &[u8], distance: usize, length: usize, padded: bool, dispatch: u8,
) -> bool
    requires
        0 < N <= 64,
        1 <= capacity <= isize::MAX,
        0 < distance <= input.len() <= capacity,
        length <= capacity - input.len(),
{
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
    let ghost initial_contents = permission.view().contents;
    let ghost last_writer;
    {
        let mut writer = unsafe { Writer::new_uninit(ptr, capacity, Tracked(&mut permission)) };
        writer.copy_stored(input, input.len());
        proof {
            writer.storage_len();
            assert forall|i: int| input.len() + length <= i < capacity implies
                #[trigger] writer.contents()[i] == initial_contents[i] by {
                assert(writer.contents().skip(input.len() as int)[i - input.len()]
                    == initial_contents.skip(input.len() as int)[i - input.len()]);
            }
            assert(writer.contents().skip((input.len() + length) as int)
                =~= initial_contents.skip((input.len() + length) as int));
        }
        if dispatch == 1 {
            writer.copy_match(distance, length);
        } else if dispatch == 2 {
            writer.copy_match_with_features::<{ crate::cpu_features::CpuFeatures::AVX2 }>(
                distance, length);
        } else if padded {
            writer.copy_match_help::<N>(distance, length);
        } else {
            writer.copy_match_back(distance, length);
        }
        proof {
            assert(writer.bytes() == input@
                + crate::match_copy_specs::repeated(input@, distance as nat, length as nat));
            assert(writer.contents().skip((input.len() + length) as int)
                == initial_contents.skip((input.len() + length) as int));
            writer.release_frame();
            last_writer = writer;
        }
        let bytes = writer.filled();
        let mut i = 0;
        while i < length
            invariant
                i <= length, 0 < distance <= input.len(),
                bytes@ == input@
                    + crate::match_copy_specs::repeated(input@, distance as nat, length as nat),
            decreases length - i,
        {
            assert!(bytes[input.len() + i] == input[input.len() - distance + i % distance]);
            i += 1;
        }
    }
    assert(has_resolved(last_writer));
    assert(permission.values(0, (input.len() + length) as nat) == input@
        + crate::match_copy_specs::repeated(input@, distance as nat, length as nat));
    assert(permission.view().contents.skip((input.len() + length) as int)
        == initial_contents.skip((input.len() + length) as int));
    proof {
        permission.leak_contents();
    }
    let tracked raw = permission.into_raw();
    deallocate(ptr, capacity, 1, Tracked(raw), Tracked(dealloc));
    true
}

} // verus!
pub fn main() {
    for capacity in [1, 2, 4, 8, 64] {
        for count in [0, 1, 2, 17] {
            assert!(repeated_handoff_and_release(capacity, count));
        }
        assert!(handoff_and_release(capacity, &[23, 42], &[99, 101, 103]));
        assert!(handoff_and_release(capacity, &[], &[99]));
        assert!(handoff_and_release(capacity, &[23], &[]));
    }
    fn exercise_raw_copy<const N: usize>() {
        let mut initial: Vec<_> = (0..5 * N + 3)
            .map(|index| MaybeUninit::new((index % 127) as u8))
            .collect();
        initial[1] = MaybeUninit::uninit();
        for length in [0, 1, N - 1, N, N + 1, 2 * N] {
            for same_buffer in [false, true] {
                assert!(raw_copy_and_release::<N>(&initial, 1, 1 + length, length, same_buffer));
                assert!(raw_copy_and_release::<N>(&initial, 1 + length, 1, length, same_buffer));
            }
        }
        assert!(raw_copy_and_release::<N>(&initial, 1, 2, 2 * N, false));
    }
    exercise_raw_copy::<8>();
    exercise_raw_copy::<16>();
    exercise_raw_copy::<32>();
    exercise_raw_copy::<64>();
    let mut chunk = [MaybeUninit::new(23u8); 8];
    chunk[3] = MaybeUninit::uninit();
    for start in 0..=10 {
        for count in 0..=core::cmp::min(8, 10 - start) {
            assert!(store_prefix_and_release(chunk, 10, start, count));
        }
    }
    assert!(store_prefix_and_release([], 3, 1, 0));
    let input = [23u8, 42, 99];
    assert!(copy_and_release(8, &input, 5));
    assert!(copy_and_release(2, &input, 3));
    assert!(copy_and_release(1, &input, 3));
    assert!(copy_and_release(8, &input, 0));
    assert!(copy_and_release(8, &[], 3));
    for capacity in [1, 2, 8] {
        for split in 0..=input.len() {
            assert!(copy_in_two_chunks(capacity, &input, 5, split));
            assert!(copy_in_two_chunks(capacity, &input, 1, split));
            assert!(copy_in_two_chunks(capacity, &input, 0, split));
        }
    }
    assert!(copy_in_two_chunks(1, &[], 3, 0));
    for distance in 1..=input.len() {
        for length in [0, 1, 2, 3, 7, 17] {
            for dispatch in 0..=2 {
                assert!(match_and_release::<8>(
                    input.len() + length, &input, distance, length, false, dispatch));
                assert!(match_and_release::<8>(
                    input.len() + length + 4, &input, distance, length, false, dispatch));
            }
        }
    }
    fn exercise_padded_match<const N: usize>() {
        let input: Vec<u8> = (0..2 * N + 1).map(|i| (i % 127) as u8).collect();
        for distance in [1, 2, N, input.len()] {
            for length in [0, 1, N - 1, N, N + 1, 2 * N] {
                for padding in [0, N, N + 1] {
                    for dispatch in 0..=2 {
                        assert!(match_and_release::<N>(
                            input.len() + length + padding, &input, distance, length, true, dispatch));
                    }
                }
            }
        }
    }
    exercise_padded_match::<8>();
    exercise_padded_match::<16>();
    exercise_padded_match::<32>();
    exercise_padded_match::<64>();
}
