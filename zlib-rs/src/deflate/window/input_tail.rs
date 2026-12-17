use super::Window;
#[cfg(not(verus_keep_ghost))]
use crate::deflate::input_tail;
#[cfg(verus_keep_ghost)]
use crate::input_tail;
#[cfg(verus_keep_ghost)]
use vstd::{prelude::*, raw_slice::PointsToSlice};

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl<'a> Window<'a> {
    /// # Safety
    ///
    /// The `count` bytes immediately before `next` must remain initialized and
    /// readable, disjoint from the destination range. `offset + count` must fit
    /// the Window. The source pointer must be nonnull even for an empty copy.
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires
            old(self).valid(), offset + count <= old(self).capacity_spec(),
            count <= position@,
            input@.matches_range(next, position@, 0),
            input@.initialized((position@ - count) as nat, count as nat),
            next.addr() <= old(self).pointer_spec().addr() + offset
                || old(self).pointer_spec().addr() + offset + count <= next.addr() - count,
        ensures
            final(self).valid(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).owns_storage() == old(self).owns_storage(),
            final(self).released() == old(self).released(),
            old(self).storage_initialized() ==> final(self).storage_initialized(),
            forall|i: int| 0 <= i < old(self).capacity_spec() ==>
                #[trigger] final(self).contents()[i] ==
                    if offset <= i < offset + count {
                        input@.view().contents[position@ - count + i - offset]
                    } else { old(self).contents()[i] },
            forall|i: int| offset <= i < offset + count ==>
                #[trigger] final(self).contents()[i].is_init(),
            final(self).values().subrange(offset as int, offset + count)
                == input@.values((position@ - count) as nat, count as nat),
    ))]
    pub(crate) unsafe fn copy_input_tail(
        &mut self,
        next: *mut u8,
        count: usize,
        offset: usize,
        #[cfg(verus_keep_ghost)] position: Ghost<nat>,
        #[cfg(verus_keep_ghost)] input: Tracked<&PointsToSlice<u8>>,
    ) {
        let source = input_tail::start(next, count);
        #[cfg(verus_keep_ghost)]
        proof! {
            vstd::arithmetic::div_mod::lemma_small_mod(
                (next.addr() as int - count) as nat, usize::MAX as nat + 1);
        }
        unsafe {
            self.copy_and_initialize(
                offset..offset + count,
                source,
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Ghost((position@ - count) as nat)),
                #[cfg(verus_keep_ghost)]
                input,
            )
        };
    }
}
