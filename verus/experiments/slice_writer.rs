//! Experimental consumer of the local vstd slice extension, not a production proof root.
use crate::{literal_output_specs, stored_copy};
use core::mem::MaybeUninit;
use vstd::prelude::*;
use vstd::raw_ptr::*;
use vstd::raw_slice::*;
use vstd::std_specs::maybe_uninit::MaybeUninitAdditionalSpecFns;

verus! {

pub fn copy_stored(
    ptr: *mut u8,
    capacity: usize,
    input: &[u8],
    left: usize,
    Tracked(perm): Tracked<&mut PointsToSlice<u8>>,
) -> (result: (usize, usize))
    requires
        old(perm).matches_range(ptr, 0, capacity as nat),
        old(perm).len() == capacity,
    ensures
        result.0 <= capacity,
        result.0 <= input.len(),
        result.0 <= left,
        result.0 == if left <= capacity && left <= input.len() { left }
            else if capacity <= input.len() { capacity } else { input.len() },
        result.1 == left - result.0,
        final(perm).ptr() == old(perm).ptr(),
        final(perm).len() == old(perm).len(),
        final(perm).initialized(0, result.0 as nat),
        final(perm).values(0, result.0 as nat) == input@.take(result.0 as int),
        forall|i: int| result.0 <= i < capacity ==>
            #[trigger] final(perm)@.contents[i] == old(perm)@.contents[i],
{
    let ghost before = perm@;
    let mut filled = 0;
    let result;
    {
        let buffer = slice_uninit_mut(
            ptr as *mut MaybeUninit<u8>, capacity, Ghost(0), Tracked(&mut *perm));
        let ghost initial = buffer@;
        result = stored_copy::transfer(buffer, &mut filled, input, left);
        assert(literal_output_specs::initialized(buffer@, filled as nat));
        assert forall|i: int| 0 <= i < filled implies
            #[trigger] buffer@[i].mem_contents() == MemContents::Init(input@[i]) by {
            assert(literal_output_specs::prefix(buffer@, filled as nat)[i] == input@[i]);
        }
        assert forall|i: int| filled <= i < capacity implies
            #[trigger] buffer@[i].mem_contents() == before.contents[i] by {
            assert(buffer@.skip(filled as int)[i - filled] == initial.skip(filled as int)[i - filled]);
        }
    }
    assert(perm.values(0, result.0 as nat) =~= input@.take(result.0 as int));
    result
}

fn smoke(capacity: usize, input: &[u8], left: usize) -> bool
    requires 0 < capacity <= isize::MAX,
{
    vstd::layout::layout_for_type_is_valid::<u8>();
    proof { vstd::arithmetic::div_mod::lemma_mod_is_zero(1, vstd::layout::align_of::<u8>()); }
    let (ptr, Tracked(raw), Tracked(dealloc)) = allocate(capacity, 1);
    // The existing allocator contract does not expose nonnull or a nonwrapping endpoint.
    if ptr.addr() == 0 || ptr.addr() > usize::MAX - capacity {
        deallocate(ptr, capacity, 1, Tracked(raw), Tracked(dealloc));
        return false;
    }
    let tracked mut perm = from_raw(raw, ptr, capacity);
    let (copied, remaining) = copy_stored(ptr, capacity, input, left, Tracked(&mut perm));
    {
        let bytes = slice_ref(ptr, copied, Ghost(0), Tracked(&perm));
        let expected = core::cmp::min(left, core::cmp::min(capacity, input.len()));
        assert!(bytes.len() == expected);
        assert!(remaining == left - expected);
        let mut i = 0;
        while i < copied
            invariant
                i <= copied, copied <= input.len(), bytes.len() == copied,
                bytes@ == input@.take(copied as int),
            decreases copied - i,
        {
            assert!(bytes[i] == input[i]);
            i += 1;
        }
    }
    proof { perm.leak_contents(); }
    let tracked raw = perm.into_raw();
    deallocate(ptr, capacity, 1, Tracked(raw), Tracked(dealloc));
    true
}

}

// Native-only driver: a rejected allocator result is a failing test, not a skipped case.
pub fn main() {
    let input = [17u8, 23, 42];
    assert!(smoke(8, &input, 5));
    assert!(smoke(2, &input, 3));
    assert!(smoke(8, &input, 1));
    assert!(smoke(8, &input, 0));
    assert!(smoke(8, &[], 3));
}
