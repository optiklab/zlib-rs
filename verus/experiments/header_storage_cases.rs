use crate::header_storage;
use vstd::prelude::*;
use vstd::raw_ptr::*;
use vstd::raw_slice::*;

verus! {

fn two_chunks(capacity: usize, first: &[u8], second: &[u8])
    requires capacity <= 8,
{
    vstd::layout::layout_for_type_is_valid::<u8>();
    proof {
        vstd::arithmetic::div_mod::lemma_mod_is_zero(1, vstd::layout::align_of::<u8>());
    }
    let (ptr, Tracked(raw), Tracked(dealloc)) = allocate(12, 1);
    if ptr.addr() == 0 || ptr.addr() > usize::MAX - 12 {
        deallocate(ptr, 12, 1, Tracked(raw), Tracked(dealloc));
        return;
    }
    let tracked mut permission = from_raw(raw, ptr, 12);
    let out = ptr.wrapping_add(2);
    proof {
        vstd::arithmetic::div_mod::lemma_small_mod(
            ptr.addr() as nat + 2, usize::MAX as nat + 1);
    }
    let mut filled = 0;
    let first_count = unsafe {
        header_storage::append(out, capacity, &mut filled, first,
            Ghost(2), Tracked(&mut permission))
    };
    let ghost after_first = permission.view().contents;
    let free = capacity - filled;
    let second_count = unsafe {
        header_storage::append(out, free, &mut filled, second,
            Ghost(2), Tracked(&mut permission))
    };
    assert!(filled <= capacity && filled == first_count + second_count);
    assert(filled == if (first@ + second@).len() < capacity {
        (first@ + second@).len() as int
    } else { capacity as int });
    assert forall|i: int| 0 <= i < filled implies
        #[trigger] permission.view().contents[2 + i] == MemContents::Init((first@ + second@)[i]) by {
        if i < first_count {
            assert(after_first[2 + i] == MemContents::Init(first@[i]));
        } else {
            assert(first_count == first.len());
        }
    }
    assert forall|i: int| 0 <= i < 12 && (i < 2 || 2 + filled <= i) implies
        #[trigger] permission.view().contents[i] == MemContents::<u8>::Uninit by {}
    proof {
        assert(permission.initialized(2, filled as nat));
    }
    let bytes = slice_ref(out as *const u8, filled, Ghost(2), Tracked(&permission));
    let mut index = 0;
    while index < filled
        invariant index <= filled <= capacity <= 8,
            bytes.len() == filled,
            bytes@ == (first@ + second@).take(filled as int),
            filled <= first.len() + second.len(),
        decreases filled - index,
    {
        if index < first.len() {
            assert!(bytes[index] == first[index]);
        } else {
            assert!(bytes[index] == second[index - first.len()]);
        }
        index += 1;
    }
    proof { permission.leak_contents(); }
    deallocate(ptr, 12, 1, Tracked(permission.into_raw()), Tracked(dealloc));
}

pub fn main() {
    two_chunks(0, &[1u8], &[2u8, 0]);
    two_chunks(1, &[1u8, 2], &[3u8, 0]);
    two_chunks(7, &[1u8, 2], &[3u8, 4, 5, 6, 7, 0]);
    two_chunks(8, &[], &[1u8, 2, 0]);
}

}
