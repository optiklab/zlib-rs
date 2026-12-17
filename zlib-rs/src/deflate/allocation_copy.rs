use core::mem::MaybeUninit;
#[cfg(not(verus_keep_ghost))]
use core::slice::{from_raw_parts as slice_ref, from_raw_parts_mut as slice_uninit_mut};
#[cfg(verus_keep_ghost)]
use vstd::{prelude::*, raw_ptr::MemContents, raw_slice::*};

/// # Safety
///
/// The source must contain `len` initialized cells, and the destination must
/// exclusively own `len` writable cells. Both ranges must be aligned and disjoint.
/// Both pointers must be non-null even when `len` is zero.
#[inline(always)]
#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires source_permission@.matches_range(source as *mut T, 0, len as nat),
        source_permission@.initialized(0, len as nat),
        destination_permission@.matches_range(destination, 0, len as nat),
        source.addr() + len * vstd::layout::size_of::<T>() <= destination.addr()
            || destination.addr() + len * vstd::layout::size_of::<T>() <= source.addr(),
    ensures mut_ref_future(destination_permission@).ptr() == destination_permission@.ptr(),
        mut_ref_future(destination_permission@).len() == destination_permission@.len(),
        mut_ref_future(destination_permission@).initialized(0, len as nat),
        mut_ref_future(destination_permission@).values(0, len as nat)
            == source_permission@.values(0, len as nat),
        forall|i: int| 0 <= i < destination_permission@.len() ==>
            #[trigger] mut_ref_future(destination_permission@).view().contents[i]
                == if i < len { source_permission@.view().contents[i] }
                    else { destination_permission@.view().contents[i] },
))]
pub(super) unsafe fn copy_initialized_region<T: Copy>(
    source: *const T,
    destination: *mut T,
    len: usize,
    #[cfg(verus_keep_ghost)] source_permission: Tracked<&PointsToSlice<T>>,
    #[cfg(verus_keep_ghost)] destination_permission: Tracked<&mut PointsToSlice<T>>,
) {
    let source_cells = unsafe {
        slice_ref(
            source,
            len,
            #[cfg(verus_keep_ghost)]
            verus_exec_expr!(Ghost(0)),
            #[cfg(verus_keep_ghost)]
            source_permission,
        )
    };
    let destination_cells = unsafe {
        slice_uninit_mut(
            destination as *mut MaybeUninit<T>,
            len,
            #[cfg(verus_keep_ghost)]
            verus_exec_expr!(Ghost(0)),
            #[cfg(verus_keep_ghost)]
            destination_permission,
        )
    };
    let mut index = 0;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant source_cells.len() == len, destination_cells.len() == len,
            index <= len,
            forall|i: int| 0 <= i < index ==>
                #[trigger] destination_cells@[i].mem_contents() == MemContents::Init(source_cells@[i]),
        decreases len - index,
    ))]
    while index < len {
        destination_cells[index] = MaybeUninit::new(source_cells[index]);
        index += 1;
    }
}
