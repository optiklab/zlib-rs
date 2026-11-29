use super::Window;
#[cfg(not(verus_keep_ghost))]
use crate::deflate::raw_input;
#[cfg(verus_keep_ghost)]
use crate::raw_input;
#[cfg(verus_keep_ghost)]
use vstd::{prelude::*, raw_slice::PointsToSlice};

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl<'a> Window<'a> {
    /// # Safety
    ///
    /// `src` must point to `range.end - range.start` initialized, readable bytes
    /// that do not overlap the destination. It must be nonnull even for an empty range.
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires
            old(self).valid(),
            range.start <= range.end <= old(self).capacity_spec(),
            input@.matches_range(src as *mut u8, source_start@, (range.end - range.start) as nat),
            input@.initialized(source_start@, (range.end - range.start) as nat),
            src.addr() + range.end - range.start <= old(self).pointer_spec().addr() + range.start
                || old(self).pointer_spec().addr() + range.end <= src.addr(),
        ensures
            final(self).valid(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).owns_storage() == old(self).owns_storage(),
            final(self).released() == old(self).released(),
            old(self).storage_initialized() ==> final(self).storage_initialized(),
            forall|i: int| 0 <= i < old(self).capacity_spec() ==>
                #[trigger] final(self).contents()[i] ==
                    if range.start <= i < range.end {
                        input@.view().contents[source_start@ + i - range.start]
                    } else { old(self).contents()[i] },
            forall|i: int| range.start <= i < range.end ==>
                #[trigger] final(self).contents()[i].is_init(),
            final(self).values().subrange(range.start as int, range.end as int)
                == input@.values(source_start@, (range.end - range.start) as nat),
    ))]
    pub unsafe fn copy_and_initialize(
        &mut self,
        range: core::ops::Range<usize>,
        src: *const u8,
        #[cfg(verus_keep_ghost)] source_start: Ghost<nat>,
        #[cfg(verus_keep_ghost)] input: Tracked<&PointsToSlice<u8>>,
    ) {
        let (start, end) = (range.start, range.end);
        assert!(start <= end);
        assert!(end <= self.buf.len());
        let dst = self.buf.as_mut_ptr().wrapping_add(start);
        #[cfg(verus_keep_ghost)]
        proof! {
            vstd::arithmetic::div_mod::lemma_small_mod(
                self.pointer_spec().addr() as nat + start as nat, usize::MAX as nat + 1);
        }
        unsafe {
            raw_input::copy(
                src,
                dst,
                end - start,
                #[cfg(verus_keep_ghost)]
                source_start,
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Ghost(start as nat)),
                #[cfg(verus_keep_ghost)]
                input,
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Tracked(self.permission.borrow_mut().borrow_mut())),
            )
        };
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(self.values().subrange(start as int, end as int)
                =~= input@.values(source_start@, (end - start) as nat));
        }
    }
}
