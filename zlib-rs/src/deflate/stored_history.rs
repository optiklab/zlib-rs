use super::State;
#[cfg(verus_keep_ghost)]
use vstd::{prelude::*, raw_slice::PointsToSlice};

#[cfg(verus_keep_ghost)]
verus! {
impl<'a> State<'a> {
    // RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (cross-block history and stored
    // bytes).
    // Internal condition for moving the retained window before a stored-input refill.
    pub(super) open spec fn stored_refill_slide(&self, available: u32) -> bool {
        available > self.window_size as int - self.strstart
            && self.block_start >= self.w_size
    }

    #[verifier::prophetic]
    // RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (cross-block history and stored
    // bytes).
    // Internal frame condition: preserves state outside window/history bookkeeping.
    pub(super) open spec fn same_non_history_state(&self, before: &Self) -> bool {
        Self {
            window: before.window, matches: before.matches, strstart: before.strstart,
            insert: before.insert, block_start: before.block_start, ..*self
        } == *before
    }

    // RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (cross-block history and stored
    // bytes).
    // Internal start offset for retained bytes after a direct stored copy or window slide.
    pub(super) open spec fn retained_start(&self, used: u32) -> int {
        if used >= self.w_size { 0 }
        else if self.window_size - self.strstart <= used { self.strstart - self.w_size }
        else { self.strstart as int }
    }
}
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl<'a> State<'a> {
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires
            old(self).window.valid(), old(self).window.storage_initialized(),
            512 <= old(self).w_size <= 32768,
            old(self).window_size == 2 * old(self).w_size,
            old(self).window.capacity_spec() == old(self).window_size,
            0 <= old(self).block_start <= old(self).strstart <= old(self).window_size,
            old(self).insert <= old(self).w_size,
            old(self).insert <= old(self).strstart,
        ensures
            final(self).same_non_history_state(old(self)),
            final(self).window.valid(), final(self).window.storage_initialized(),
            final(self).window.pointer_spec() == old(self).window.pointer_spec(),
            final(self).window.capacity_spec() == old(self).window.capacity_spec(),
            final(self).window.owns_storage() == old(self).window.owns_storage(),
            final(self).window.released() == old(self).window.released(),
            final(self).strstart == old(self).strstart as int
                - if old(self).stored_refill_slide(available) { old(self).w_size as int } else { 0int },
            final(self).block_start == old(self).block_start
                - if old(self).stored_refill_slide(available) { old(self).w_size as int } else { 0int },
            final(self).insert == if old(self).stored_refill_slide(available) {
                vstd::math::min(old(self).insert as int, final(self).strstart as int)
            } else { old(self).insert as int },
            final(self).matches == if old(self).stored_refill_slide(available) && old(self).matches < 2 {
                old(self).matches + 1
            } else { old(self).matches as int },
            0 <= final(self).block_start <= final(self).strstart <= final(self).window_size,
            final(self).insert <= final(self).w_size,
            final(self).insert <= final(self).strstart,
            result as int == vstd::math::min(
                available as int, final(self).window_size as int - final(self).strstart),
            final(self).window.values().subrange(final(self).block_start as int, final(self).strstart as int)
                == old(self).window.values().subrange(old(self).block_start as int, old(self).strstart as int),
            forall|i: int| 0 <= i < old(self).window.capacity_spec() ==>
                #[trigger] final(self).window.values()[i] ==
                    if old(self).stored_refill_slide(available) && i < final(self).strstart {
                        old(self).window.values()[old(self).w_size + i]
                    } else { old(self).window.values()[i] },
    ))]
    pub(super) fn prepare_stored_refill(&mut self, available: u32) -> usize {
        #[cfg(verus_keep_ghost)]
        proof_decl! { let ghost before = *self; }
        #[cfg(verus_keep_ghost)]
        proof! { self.window.storage_values(); }
        let mut have = self.window_size - self.strstart;
        if available as usize > have && self.block_start >= self.w_size as isize {
            self.block_start -= self.w_size as isize;
            self.strstart -= self.w_size;
            self.slide_stored_bytes();
            have += self.w_size;
            self.insert = Ord::min(self.insert, self.strstart);
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            self.window.storage_values();
            assert(self.window.values().subrange(self.block_start as int, self.strstart as int)
                =~= before.window.values().subrange(before.block_start as int, before.strstart as int));
        }
        Ord::min(have, available as usize)
    }

    /// # Safety
    ///
    /// The last `min(used, w_size)` bytes preceding `next` must remain readable
    /// and initialized, disjoint from the Window. State must have a fully
    /// initialized two-half Window and bounded start/insert indices.
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires used > 0,
            old(self).window.valid(), old(self).window.storage_initialized(),
            512 <= old(self).w_size <= 32768,
            old(self).window_size == 2 * old(self).w_size,
            old(self).window.capacity_spec() == old(self).window_size,
            old(self).strstart <= old(self).window_size,
            old(self).insert <= old(self).w_size,
            old(self).insert <= old(self).strstart,
            vstd::math::min(used as int, old(self).w_size as int) <= position@,
            input@.matches_range(next, position@, 0),
            input@.initialized(
                (position@ - vstd::math::min(used as int, old(self).w_size as int)) as nat,
                vstd::math::min(used as int, old(self).w_size as int) as nat),
            input@.ptr().addr() + input@.len() <= old(self).window.pointer_spec().addr()
                || old(self).window.pointer_spec().addr() + old(self).window.capacity_spec()
                    <= input@.ptr().addr(),
        ensures final(self).same_non_history_state(old(self)),
            final(self).window.valid(), final(self).window.storage_initialized(),
            final(self).window.pointer_spec() == old(self).window.pointer_spec(),
            final(self).window.capacity_spec() == old(self).window.capacity_spec(),
            final(self).window.owns_storage() == old(self).window.owns_storage(),
            final(self).window.released() == old(self).window.released(),
            final(self).strstart == old(self).retained_start(used)
                + vstd::math::min(used as int, old(self).w_size as int),
            final(self).strstart <= final(self).window_size,
            final(self).insert <= final(self).w_size,
            final(self).insert <= final(self).strstart,
            final(self).insert == if used >= old(self).w_size { old(self).w_size as int }
                else { vstd::math::min(old(self).w_size as int,
                    vstd::math::min(old(self).insert as int, old(self).retained_start(used)) + used) },
            final(self).block_start == final(self).strstart as int,
            final(self).matches == if used >= old(self).w_size { 2int }
                else if old(self).window_size - old(self).strstart <= used && old(self).matches < 2 {
                    old(self).matches + 1
                } else { old(self).matches as int },
            final(self).window.values().subrange(
                old(self).retained_start(used), final(self).strstart as int)
                == input@.values(
                    (position@ - vstd::math::min(used as int, old(self).w_size as int)) as nat,
                    vstd::math::min(used as int, old(self).w_size as int) as nat),
            forall|i: int| 0 <= i < old(self).window.capacity_spec() ==>
                #[trigger] final(self).window.values()[i] ==
                    if old(self).retained_start(used) <= i < final(self).strstart {
                        input@.values(
                            (position@ - vstd::math::min(used as int, old(self).w_size as int)) as nat,
                            vstd::math::min(used as int, old(self).w_size as int) as nat)[i - old(self).retained_start(used)]
                    } else if used < old(self).w_size
                        && old(self).window_size - old(self).strstart <= used
                        && i < old(self).retained_start(used) {
                        old(self).window.values()[old(self).w_size + i]
                    } else { old(self).window.values()[i] },
    ))]
    pub(super) unsafe fn retain_stored_input(
        &mut self,
        next: *mut u8,
        used: u32,
        #[cfg(verus_keep_ghost)] position: Ghost<nat>,
        #[cfg(verus_keep_ghost)] input: Tracked<&PointsToSlice<u8>>,
    ) {
        #[cfg(verus_keep_ghost)]
        proof_decl! { let ghost initial = *self; }
        #[cfg(verus_keep_ghost)]
        proof! { self.window.storage_values(); }
        if used as usize >= self.w_size {
            self.matches = 2;
            unsafe {
                self.window.copy_input_tail(
                    next,
                    self.w_size,
                    0,
                    #[cfg(verus_keep_ghost)]
                    position,
                    #[cfg(verus_keep_ghost)]
                    input,
                )
            };
            self.strstart = self.w_size;
            self.insert = self.strstart;
        } else {
            if self.window_size - self.strstart <= used as usize {
                self.strstart -= self.w_size;
                self.slide_stored_bytes();
                self.insert = core::cmp::min(self.insert, self.strstart);
            }
            #[cfg(verus_keep_ghost)]
            proof! { self.window.storage_values(); }
            unsafe {
                self.window.copy_input_tail(
                    next,
                    used as usize,
                    self.strstart,
                    #[cfg(verus_keep_ghost)]
                    position,
                    #[cfg(verus_keep_ghost)]
                    input,
                )
            };
            self.strstart += used as usize;
            self.insert += core::cmp::min(used as usize, self.w_size - self.insert);
        }
        self.block_start = self.strstart as isize;
        #[cfg(verus_keep_ghost)]
        proof! {
            self.window.storage_values();
            let base = initial.retained_start(used);
            let count = vstd::math::min(used as int, initial.w_size as int);
            assert forall|i: int| 0 <= i < initial.window.capacity_spec() implies
                #[trigger] self.window.values()[i] ==
                    if base <= i < self.strstart {
                        input@.values((position@ - count) as nat, count as nat)[i - base]
                    } else if used < initial.w_size
                        && initial.window_size - initial.strstart <= used && i < base {
                        initial.window.values()[initial.w_size + i]
                    } else { initial.window.values()[i] } by {
                if base <= i < self.strstart {
                    assert(self.window.values()[i] ==
                        self.window.values().subrange(base, self.strstart as int)[i - base]);
                } else {
                    assert(self.window.contents()[i] == vstd::raw_ptr::MemContents::Init(
                        if used < initial.w_size && initial.window_size - initial.strstart <= used && i < base {
                            initial.window.values()[initial.w_size + i]
                        } else { initial.window.values()[i] }));
                }
            }
        }
    }
}
