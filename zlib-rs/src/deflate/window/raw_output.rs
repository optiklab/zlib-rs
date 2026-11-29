use super::Window;
#[cfg(not(verus_keep_ghost))]
use crate::deflate::{output_cursor, raw_input};
#[cfg(verus_keep_ghost)]
use crate::{output_cursor, raw_input};
#[cfg(verus_keep_ghost)]
use vstd::{prelude::*, raw_slice::PointsToSlice};

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl<'a> Window<'a> {
    /// # Safety
    ///
    /// The Window range must be initialized. `next` must address writable bytes
    /// disjoint from the Window, and `available` must cover the range length.
    /// The output pointer must be nonnull even for an empty range.
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires
            self.valid(),
            range.start <= range.end <= self.capacity_spec(),
            range.end - range.start <= *old(available),
            forall|i: int| range.start <= i < range.end ==>
                #[trigger] self.contents()[i].is_init(),
            output@.matches_range(*old(next), destination_start@, (range.end - range.start) as nat),
            range.start == range.end
                || self.pointer_spec().addr() + self.capacity_spec() <= (*old(next)).addr()
                || (*old(next)).addr() + range.end - range.start <= self.pointer_spec().addr(),
        ensures
            *final(available) + range.end - range.start == *old(available),
            (*final(next))@.provenance == (*old(next))@.provenance,
            (*final(next)).addr() == ((*old(next)).addr() as int + range.end - range.start)
                % (usize::MAX as int + 1),
            *final(total) == (*old(total) as int + range.end - range.start)
                % (core::ffi::c_ulong::MAX as int + 1),
            mut_ref_future(output@).ptr() == output@.ptr(),
            mut_ref_future(output@).len() == output@.len(),
            mut_ref_future(output@).initialized(destination_start@, (range.end - range.start) as nat),
            forall|i: int| 0 <= i < output@.len() ==>
                #[trigger] mut_ref_future(output@).view().contents[i] ==
                    if destination_start@ <= i < destination_start@ + range.end - range.start {
                        self.contents()[range.start + i - destination_start@]
                    } else { output@.view().contents[i] },
    ))]
    pub(crate) unsafe fn copy_to_raw_output(
        &self,
        range: core::ops::Range<usize>,
        next: &mut *mut u8,
        total: &mut core::ffi::c_ulong,
        available: &mut core::ffi::c_uint,
        #[cfg(verus_keep_ghost)] destination_start: Ghost<nat>,
        #[cfg(verus_keep_ghost)] output: Tracked<&mut PointsToSlice<u8>>,
    ) {
        let (start, end) = (range.start, range.end);
        assert!(start <= end);
        assert!(end <= self.buf.len());
        let source = self.buf.as_ptr().wrapping_add(start);
        #[cfg(verus_keep_ghost)]
        proof! {
            vstd::arithmetic::div_mod::lemma_small_mod(
                self.pointer_spec().addr() as nat + start as nat, usize::MAX as nat + 1);
            assert forall|i: int| start <= i < end implies
                #[trigger] self.permission@.current().view().contents[i].is_init() by {
                assert(self.contents()[i].is_init());
            }
            assert(self.permission@.current().initialized(start as nat, (end - start) as nat));
        }
        unsafe {
            raw_input::copy(
                source,
                *next,
                end - start,
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Ghost(start as nat)),
                #[cfg(verus_keep_ghost)]
                destination_start,
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Tracked(self.permission.borrow().borrow())),
                #[cfg(verus_keep_ghost)]
                output,
            )
        };
        output_cursor::advance(next, total, available, end - start);
    }
}
