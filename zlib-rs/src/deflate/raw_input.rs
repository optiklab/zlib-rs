#[cfg(not(verus_keep_ghost))]
use core::ptr::copy_nonoverlapping as copy_nonoverlapping_bytes;
#[cfg(verus_keep_ghost)]
use vstd::{
    prelude::*,
    raw_slice::{copy_nonoverlapping_bytes, PointsToSlice},
};

/// # Safety
/// Both pointers must be nonnull and valid for `len` nonoverlapping bytes.
/// The source bytes must be initialized and readable, and the destination writable.
#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires
        input@.matches_range(source as *mut u8, source_start@, len as nat),
        input@.initialized(source_start@, len as nat),
        output@.matches_range(destination, destination_start@, len as nat),
        source.addr() + len <= destination.addr()
            || destination.addr() + len <= source.addr(),
    ensures
        mut_ref_future(output@).ptr() == output@.ptr(),
        mut_ref_future(output@).len() == output@.len(),
        forall|i: int|
            0 <= i < output@.len() ==>
                #[trigger] mut_ref_future(output@).view().contents[i] ==
                    if destination_start@ <= i < destination_start@ + len {
                        input@.view().contents[source_start@ + i - destination_start@]
                    } else {
                        output@.view().contents[i]
                    },
))]
pub(super) unsafe fn copy(
    source: *const u8,
    destination: *mut u8,
    len: usize,
    #[cfg(verus_keep_ghost)] source_start: Ghost<nat>,
    #[cfg(verus_keep_ghost)] destination_start: Ghost<nat>,
    #[cfg(verus_keep_ghost)] input: Tracked<&PointsToSlice<u8>>,
    #[cfg(verus_keep_ghost)] output: Tracked<&mut PointsToSlice<u8>>,
) {
    // Keep external input raw; checksum callers may borrow only the copied destination.
    unsafe {
        copy_nonoverlapping_bytes(
            source,
            destination,
            len,
            #[cfg(verus_keep_ghost)]
            source_start,
            #[cfg(verus_keep_ghost)]
            destination_start,
            #[cfg(verus_keep_ghost)]
            input,
            #[cfg(verus_keep_ghost)]
            output,
        )
    }
}
