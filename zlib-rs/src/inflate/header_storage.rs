#[cfg(not(verus_keep_ghost))]
use super::stored_copy;
#[cfg(verus_keep_ghost)]
use crate::stored_copy;
use core::mem::MaybeUninit;
#[cfg(not(verus_keep_ghost))]
use core::slice::from_raw_parts_mut as slice_uninit_mut;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::maybe_uninit::MaybeUninitAdditionalSpecFns;
#[cfg(verus_keep_ghost)]
use vstd::{prelude::*, raw_ptr::MemContents, raw_slice::*};

/// # Safety
///
/// For nonempty input, `out` must be valid for an exclusive slice of
/// `input.len()` possibly uninitialized bytes, disjoint from `input`.
/// Empty input imposes no pointer requirements.
#[inline]
#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires input.len() == 0
        || permission@.matches_range(out, start@, input.len() as nat),
    ensures mut_ref_future(permission@).ptr() == permission@.ptr(),
        mut_ref_future(permission@).len() == permission@.len(),
        forall|i: int| 0 <= i < permission@.len() ==>
            #[trigger] mut_ref_future(permission@).view().contents[i] ==
                if start@ <= i < start@ + input.len() {
                    MemContents::Init(input@[i - start@])
                } else { permission@.view().contents[i] },
))]
pub(super) unsafe fn copy(
    out: *mut u8,
    input: &[u8],
    #[cfg(verus_keep_ghost)] start: Ghost<nat>,
    #[cfg(verus_keep_ghost)] permission: Tracked<&mut PointsToSlice<u8>>,
) {
    if input.is_empty() {
        return;
    }
    let buffer = unsafe {
        slice_uninit_mut(
            out as *mut MaybeUninit<u8>,
            input.len(),
            #[cfg(verus_keep_ghost)]
            start,
            #[cfg(verus_keep_ghost)]
            permission,
        )
    };
    let mut filled = 0;
    stored_copy::append(buffer, &mut filled, input, input.len());
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|i: int| 0 <= i < input.len() implies
            #[trigger] buffer@[i].mem_contents() == MemContents::Init(input@[i]) by {
            assert(buffer@[i].as_option() == Some(input@[i]));
        }
    }
}

/// # Safety
///
/// `out` must designate storage covering `filled + free` bytes. The written
/// span, starting at `filled`, must be exclusively writable and disjoint from
/// `input`. The rest of the storage is not borrowed or accessed.
#[inline]
#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires *old(filled) as int + free <= usize::MAX,
        permission@.matches_range(out, start@, *old(filled) as nat + free as nat),
    ensures result == if input.len() < free { input.len() } else { free },
        *final(filled) as int == *old(filled) as int + result,
        *final(filled) <= *old(filled) as int + free,
        mut_ref_future(permission@).ptr() == permission@.ptr(),
        mut_ref_future(permission@).len() == permission@.len(),
        forall|i: int| 0 <= i < permission@.len() ==>
            #[trigger] mut_ref_future(permission@).view().contents[i] ==
                if start@ + *old(filled) <= i < start@ + *final(filled) {
                    MemContents::Init(input@[i - start@ - *old(filled)])
                } else { permission@.view().contents[i] },
))]
pub(super) unsafe fn append(
    out: *mut u8,
    free: usize,
    filled: &mut usize,
    input: &[u8],
    #[cfg(verus_keep_ghost)] start: Ghost<nat>,
    #[cfg(verus_keep_ghost)] permission: Tracked<&mut PointsToSlice<u8>>,
) -> usize {
    let count = Ord::min(input.len(), free);
    if count != 0 {
        #[cfg(verus_keep_ghost)]
        vstd::layout::layout_for_type_is_valid::<u8>();
        #[cfg(verus_keep_ghost)]
        proof! {
            vstd::arithmetic::div_mod::lemma_small_mod(
                out.addr() as nat + *filled as nat, usize::MAX as nat + 1);
        }
        unsafe {
            copy(
                out.wrapping_add(*filled),
                &input[..count],
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Ghost(start@ + *filled as nat)),
                #[cfg(verus_keep_ghost)]
                permission,
            );
        }
    }
    *filled += count;
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_initializes_only_the_destination_span() {
        for count in 0..=7 {
            let source = [11u8, 22, 33, 44, 55, 66, 77];
            let mut destination = [MaybeUninit::uninit(); 9];
            destination[0] = MaybeUninit::new(0xa5);
            destination[count + 1] = MaybeUninit::new(0x5a);
            unsafe {
                copy(destination.as_mut_ptr().add(1).cast(), &source[..count]);
                assert_eq!(destination[0].assume_init(), 0xa5);
                for i in 0..count {
                    assert_eq!(destination[i + 1].assume_init(), source[i]);
                }
                assert_eq!(destination[count + 1].assume_init(), 0x5a);
            }
        }
        unsafe { copy(core::ptr::null_mut(), &[]) };
    }

    #[test]
    fn copy_does_not_borrow_the_unused_tail() {
        let mut storage = [0u8, 0, 0, 0, 11, 22, 33, 44];
        let out = storage.as_mut_ptr();
        unsafe { copy(out, &storage[4..]) };
        assert_eq!(storage, [11, 22, 33, 44, 11, 22, 33, 44]);
    }

    #[test]
    fn append_truncates_storage_without_truncating_the_input() {
        for capacity in 0..=7 {
            let mut storage = [MaybeUninit::<u8>::uninit(); 8];
            storage[capacity] = MaybeUninit::new(0xa5);
            let mut filled = 0;
            unsafe {
                let first = append(
                    storage.as_mut_ptr().cast(),
                    capacity,
                    &mut filled,
                    &[11, 22],
                );
                let second = append(
                    storage.as_mut_ptr().cast(),
                    capacity - filled,
                    &mut filled,
                    &[33, 44, 55, 66, 77, 0],
                );
                assert_eq!(filled, capacity);
                assert_eq!(first, capacity.min(2));
                assert_eq!(first + second, filled);
                for (i, expected) in [11, 22, 33, 44, 55, 66, 77]
                    .iter()
                    .take(capacity)
                    .enumerate()
                {
                    assert_eq!(storage[i].assume_init(), *expected);
                }
                assert_eq!(storage[capacity].assume_init(), 0xa5);
            }
        }
    }
}
