#[cfg(not(verus_keep_ghost))]
use super::super::{match_fill, window_append, window_metadata};
use crate::weak_slice::WeakSliceMut;
#[cfg(verus_keep_ghost)]
use crate::{
    match_fill, payload_match_specs as planner, weak_slice::StoragePermission, window_append,
    window_metadata,
};
use core::mem::MaybeUninit;
#[cfg(not(verus_keep_ghost))]
use core::slice::{
    from_raw_parts as slice_ref, from_raw_parts as slice_uninit_ref,
    from_raw_parts_mut as slice_mut, from_raw_parts_mut as slice_uninit_mut,
};
#[cfg(verus_keep_ghost)]
use vstd::{
    prelude::*, raw_ptr::MemContents, raw_slice::*,
    std_specs::maybe_uninit::MaybeUninitAdditionalSpecFns,
};

#[cfg_attr(verus_keep_ghost, verus_verify)]
#[cfg_attr(not(verus_keep_ghost), derive(Debug))]
pub struct Window<'a> {
    pub(super) buf: WeakSliceMut<'a, u8>,
    size: usize,
    pub(super) have: usize,
    pub(super) next: usize,
    #[cfg(verus_keep_ghost)]
    permission: Tracked<StoragePermission<'a, u8>>,
}

#[cfg(verus_keep_ghost)]
verus! {
impl<'a> Window<'a> {
    pub(crate) fn borrow_storage(&self) -> (result: Tracked<&PointsToSlice<u8>>)
        requires self.valid(),
        ensures result@.matches_range(self.pointer_spec(), 0, self.capacity_spec() as nat),
            result@.len() == self.capacity_spec(),
            result@.view().contents == self.contents(),
            result@.initialized(0, self.have_spec() as nat),
            result@.values(0, self.have_spec() as nat) == self.prefix_bytes(),
    {
        Tracked(self.permission.borrow().borrow())
    }

    // RFC mapping: DEFLATE (RFC 1951), sections 2 and 3.2.3 (history for backward copies).
    // Internal ownership and initialized-prefix invariant. The RFC does not prescribe pointer
    // permissions.
    pub closed spec fn valid(&self) -> bool {
        self.permission@.current().well_formed()
            && self.permission@.current().matches_range(self.buf.pointer(), 0, self.buf.length() as nat)
            && self.permission@.current().len() == self.buf.length()
            && self.permission@.current().initialized(0, self.have as nat)
    }

    // RFC mapping: DEFLATE (RFC 1951), sections 2 and 3.2.3 (history for backward copies).
    // Internal allocated byte count, including implementation padding beyond the history ring.
    pub closed spec fn capacity_spec(&self) -> usize { self.buf.length() }
    // RFC mapping: DEFLATE (RFC 1951), sections 2 and 3.2.3 (history for backward copies).
    // Internal count of available history bytes.
    pub closed spec fn have_spec(&self) -> usize { self.have }
    // RFC mapping: DEFLATE (RFC 1951), sections 2 and 3.2.3 (history for backward copies).
    // Internal ring offset for the next history write.
    pub closed spec fn next_spec(&self) -> usize { self.next }
    // RFC mapping: DEFLATE (RFC 1951), sections 2 and 3.2.3 (history for backward copies).
    // Internal model of the history storage address.
    pub closed spec fn pointer_spec(&self) -> *mut u8 { self.buf.pointer() }
    // RFC mapping: DEFLATE (RFC 1951), sections 2 and 3.2.3 (history for backward copies).
    // Internal distinction between owned and borrowed history storage.
    pub closed spec fn owns_storage(&self) -> bool { self.permission@.owned() }
    // RFC mapping: DEFLATE (RFC 1951), sections 2 and 3.2.3 (history for backward copies).
    // Configured history-ring size, independent of allocated capacity and implementation padding.
    pub closed spec fn size_spec(&self) -> usize {
        self.size
    }
    // RFC mapping: DEFLATE (RFC 1951), sections 2 and 3.2.3 (history for backward copies).
    // Internal permission view of all history-buffer memory cells.
    pub closed spec fn contents(&self) -> Seq<MemContents<u8>> {
        self.permission@.current().view().contents
    }
    // RFC mapping: DEFLATE (RFC 1951), sections 2 and 3.2.3 (history for backward copies).
    // Internal initialized physical prefix of the history buffer, not necessarily logical history
    // order.
    pub closed spec fn prefix_bytes(&self) -> Seq<u8> {
        self.permission@.current().values(0, self.have as nat)
    }
    // RFC mapping: DEFLATE (RFC 1951), sections 2 and 3.2.3 (history for backward copies).
    // Internal condition that the requested physical prefix is initialized.
    pub closed spec fn prefix_initialized(&self, len: nat) -> bool {
        self.permission@.current().initialized(0, len)
    }
    // RFC mapping: DEFLATE (RFC 1951), sections 2 and 3.2.3 (history for backward copies).
    // Internal condition that all history storage is initialized.
    pub closed spec fn storage_initialized(&self) -> bool {
        self.permission@.current().initialized(0, self.buf.length() as nat)
    }
    // RFC mapping: DEFLATE (RFC 1951), sections 2 and 3.2.3 (history for backward copies).
    // Internal ring-metadata and padding invariant supporting backward-copy history.
    pub closed spec fn ring_valid(&self) -> bool {
        (self.buf.length() == 0 || self.buf.length() >= 64)
            && (self.buf.length() == 0 ==> self.size == 0)
            && (self.buf.length() != 0 ==> self.size as nat + 64 <= self.buf.length())
            && planner::window_valid(self.have, self.next, self.size_spec())
    }
    // RFC mapping: DEFLATE (RFC 1951), sections 2 and 3.2.3 (history for backward copies).
    // Models retained output bytes in logical history order for backward copies across block
    // boundaries.
    pub closed spec fn history(&self) -> Seq<u8> {
        planner::window_history(
            self.permission@.current().values(0, self.size_spec() as nat), self.have, self.next)
    }

    pub proof fn history_frame(&self)
        requires self.valid(), self.ring_valid(), self.storage_initialized(),
        ensures self.capacity_spec() == 0 || self.capacity_spec() >= 64,
            self.size_spec() <= self.capacity_spec(),
            self.capacity_spec() != 0 ==> self.size_spec() as nat + 64 <= self.capacity_spec(),
            self.contents().len() == self.capacity_spec(),
            self.next_spec() <= self.have_spec() <= self.size_spec(),
            self.history().len() == self.have_spec(),
    {
    }

    pub proof fn initialized_storage_frame(&self)
        requires self.valid(), self.storage_initialized(),
        ensures self.contents().len() == self.capacity_spec(),
            forall|i: int| 0 <= i < self.capacity_spec() ==> #[trigger] self.contents()[i].is_init(),
    {
    }

    pub proof fn initialized_prefix(&self, len: nat)
        requires self.valid(),
            len <= self.have_spec()
                || self.storage_initialized() && len <= self.capacity_spec()
                || len <= self.capacity_spec()
                    && forall|i: int| 0 <= i < len ==> #[trigger] self.contents()[i].is_init(),
        ensures self.prefix_initialized(len),
    {
        assert forall|i: int| 0 <= i < len implies
            #[trigger] self.permission@.current().view().contents[i].is_init() by {
            assert(self.contents()[i] == self.permission@.current().view().contents[i]);
        }
    }

    #[verifier::prophetic]
    // RFC mapping: DEFLATE (RFC 1951), sections 2 and 3.2.3 (history for backward copies).
    // Internal permission returned for borrowed storage on release, or no borrowed permission for
    // owned storage.
    pub closed spec fn released(&self) -> Option<SliceData<u8>> {
        self.permission@.released()
    }

    pub proof fn release_frame(&self)
        requires self.valid(),
        ensures has_resolved(*self) && self.released().is_some()
                ==> self.released().unwrap().contents == self.contents(),
            has_resolved(*self) && self.released().is_some()
                ==> self.released().unwrap().ptr == self.pointer_spec(),
            has_resolved(*self) && self.released().is_some()
                ==> self.released().unwrap().contents.len() == self.capacity_spec(),
    {
        self.permission@.release_frame();
        assert(has_resolved(*self) ==> has_resolved(self.permission@));
    }
}
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl<'a> Window<'a> {
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result.valid(), result.capacity_spec() == 0, result.size_spec() == 0,
            result.have_spec() == 0, result.next_spec() == 0, result.ring_valid(),
            result.storage_initialized(), result.contents() == Seq::<MemContents<u8>>::empty(),
            result.prefix_bytes() == Seq::<u8>::empty(), result.history() == Seq::<u8>::empty(),
            result.pointer_spec().addr() != 0,
            result.owns_storage(), result.released().is_none(),
    ))]
    pub fn empty() -> Self {
        let (have, next) = window_metadata::initial();
        let buf = WeakSliceMut::<u8>::empty();
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let tracked permission = crate::weak_slice::empty_permission(buf.pointer());
        }
        Self {
            buf,
            size: 0,
            have,
            next,
            #[cfg(verus_keep_ghost)]
            permission: verus_exec_expr!(Tracked(StoragePermission::Owned(permission))),
        }
    }

    /// # Safety
    ///
    /// The storage must be exclusively owned, not borrowed, and remain live
    /// for `'b`. This transfers the existing storage without copying it.
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(), self.owns_storage(),
        ensures result.valid(), result.owns_storage(), result.released().is_none(),
            result.pointer_spec() == self.pointer_spec(),
            result.capacity_spec() == self.capacity_spec(), result.size_spec() == self.size_spec(),
            result.have_spec() == self.have_spec(), result.next_spec() == self.next_spec(),
            result.contents() == self.contents(), result.prefix_bytes() == self.prefix_bytes(),
            result.history() == self.history(),
            result.ring_valid() == self.ring_valid(),
            result.storage_initialized() == self.storage_initialized(),
    ))]
    pub unsafe fn rebind_owned<'b>(self) -> Window<'b> {
        let (ptr, len) = self.buf.into_raw_parts();
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let tracked permission = self.permission.get().into_owned();
        }
        Window {
            buf: unsafe { WeakSliceMut::from_raw_parts_mut(ptr, len) },
            size: self.size,
            have: self.have,
            next: self.next,
            #[cfg(verus_keep_ghost)]
            permission: verus_exec_expr!(Tracked(StoragePermission::Owned(permission))),
        }
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).valid(),
        ensures result == *old(self), result.valid(),
            final(self).valid(), final(self).capacity_spec() == 0, final(self).size_spec() == 0,
            final(self).have_spec() == 0, final(self).next_spec() == 0,
            final(self).ring_valid(), final(self).storage_initialized(),
            final(self).contents() == Seq::<MemContents<u8>>::empty(),
            final(self).history() == Seq::<u8>::empty(),
            final(self).owns_storage(), final(self).released().is_none(),
    ))]
    pub fn take(&mut self) -> Self {
        let mut window = Self::empty();
        core::mem::swap(self, &mut window);
        window
    }

    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(), old(output)@.is_none(),
        ensures result.0 == self.pointer_spec(), result.1 == self.capacity_spec(),
            self.released().is_some() ==> self.released().unwrap().contents == self.contents()
                && self.released().unwrap().ptr == result.0
                && self.released().unwrap().contents.len() == result.1,
            final(output)@.is_some() == self.owns_storage(),
            final(output)@.is_some() ==>
                final(output)@.unwrap().matches_range(result.0, 0, result.1 as nat)
                && final(output)@.unwrap().len() == result.1
                && final(output)@.unwrap().view().contents == self.contents(),
    ))]
    pub fn into_raw_parts(
        self,
        #[cfg(verus_keep_ghost)] output: &mut Tracked<Option<PointsToSlice<u8>>>,
    ) -> (*mut u8, usize) {
        #[cfg(verus_keep_ghost)]
        proof! {
            self.release_frame();
            *output = Tracked(self.permission.get().recover());
        }
        self.buf.into_raw_parts()
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == self.pointer_spec() as *const u8,
    ))]
    pub fn as_ptr(&self) -> *const u8 {
        self.buf.as_ptr()
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == old(self).pointer_spec(), *final(self) == *old(self),
    ))]
    pub fn as_mut_ptr(&mut self) -> *mut u8 {
        self.buf.as_mut_ptr()
    }

    /// # Safety
    ///
    /// The caller must exclusively own the live range for `'a`, with bytes
    /// initialized before any operation that reads them.
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires permission@.current().matches_range(ptr, 0, len as nat),
            permission@.current().len() == len,
        ensures result.valid(), result.have_spec() == 0, result.next_spec() == 0,
            result.capacity_spec() == len, result.pointer_spec() == ptr,
            result.size_spec() == if len >= 64 { (len - 64) as usize } else { 0 },
            len == 0 || len >= 64 ==> result.ring_valid(),
            result.storage_initialized() == permission@.current().initialized(0, len as nat),
            result.contents() == permission@.current().view().contents,
            result.history() == Seq::<u8>::empty(),
            result.owns_storage() == permission@.owned(),
            result.released() == permission@.released(),
            result.released().is_none() == result.owns_storage(),
    ))]
    pub unsafe fn from_raw_parts(
        ptr: *mut u8,
        len: usize,
        #[cfg(verus_keep_ghost)] permission: Tracked<StoragePermission<'a, u8>>,
    ) -> Self {
        let (have, next) = window_metadata::initial();
        Self {
            buf: unsafe { WeakSliceMut::from_raw_parts_mut(ptr, len) },
            size: len.saturating_sub(64),
            have,
            next,
            #[cfg(verus_keep_ghost)]
            permission,
        }
    }

    /// Construct caller-owned inflateBack storage without SIMD padding.
    ///
    /// # Safety
    ///
    /// The caller must exclusively own the live range for `'a`, with bytes
    /// initialized before any operation that reads them.
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires permission@.current().matches_range(ptr, 0, len as nat),
            permission@.current().len() == len,
        ensures result.valid(), result.have_spec() == 0, result.next_spec() == 0,
            result.capacity_spec() == len, result.size_spec() == len,
            result.pointer_spec() == ptr,
            result.storage_initialized() == permission@.current().initialized(0, len as nat),
            result.contents() == permission@.current().view().contents,
            result.history() == Seq::<u8>::empty(),
            result.owns_storage() == permission@.owned(),
            result.released() == permission@.released(),
    ))]
    pub unsafe fn from_unpadded_raw_parts(
        ptr: *mut u8,
        len: usize,
        #[cfg(verus_keep_ghost)] permission: Tracked<StoragePermission<'a, u8>>,
    ) -> Self {
        let mut window = unsafe {
            Self::from_raw_parts(
                ptr,
                len,
                #[cfg(verus_keep_ghost)]
                permission,
            )
        };
        window.size = len;
        window
    }

    /// # Safety
    ///
    /// `ptr` must exclusively own `len` writable bytes for `'a`, disjoint
    /// from this Window's storage, and `len` must equal its capacity.
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(), len == self.capacity_spec(),
            permission@.current().matches_range(ptr, 0, len as nat),
            permission@.current().len() == len,
        ensures result.valid(), result.pointer_spec() == ptr,
            result.capacity_spec() == self.capacity_spec(),
            result.size_spec() == self.size_spec(),
            result.have_spec() == self.have_spec(), result.next_spec() == self.next_spec(),
            result.contents() == self.contents(), result.prefix_bytes() == self.prefix_bytes(),
            result.storage_initialized() == self.storage_initialized(),
            result.ring_valid() == self.ring_valid(), result.history() == self.history(),
            result.owns_storage() == permission@.owned(),
            result.released() == permission@.released(),
            result.released().is_none() == result.owns_storage(),
    ))]
    pub unsafe fn clone_to(
        &self,
        ptr: *mut u8,
        len: usize,
        #[cfg(verus_keep_ghost)] mut permission: Tracked<StoragePermission<'a, u8>>,
    ) -> Self {
        debug_assert_eq!(self.buf.len(), len);
        {
            let source = unsafe {
                slice_uninit_ref(
                    self.buf.as_ptr() as *const MaybeUninit<u8>,
                    len,
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Ghost(0)),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Tracked(self.permission.borrow().borrow())),
                )
            };
            let destination = unsafe {
                slice_uninit_mut(
                    ptr as *mut MaybeUninit<u8>,
                    len,
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Ghost(0)),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Tracked(permission.borrow_mut().borrow_mut())),
                )
            };
            destination.copy_from_slice(source);
        }
        Self {
            buf: unsafe { WeakSliceMut::from_raw_parts_mut(ptr, len) },
            size: self.size,
            have: self.have,
            next: self.next,
            #[cfg(verus_keep_ghost)]
            permission,
        }
    }

    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(), old(self).have_spec() == 0,
        ensures final(self).valid(), final(self).storage_initialized(),
            final(self).have_spec() == old(self).have_spec(),
            final(self).next_spec() == old(self).next_spec(),
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).size_spec() == old(self).size_spec(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).released() == old(self).released(),
            final(self).owns_storage() == old(self).owns_storage(),
            old(self).ring_valid() ==> final(self).ring_valid(),
            old(self).ring_valid() ==> final(self).history() == Seq::<u8>::empty(),
            forall|i: int| 0 <= i < final(self).capacity_spec() ==>
                #[trigger] final(self).contents()[i] == MemContents::Init(0u8),
    ))]
    pub(crate) fn initialize_storage(&mut self) {
        let storage = unsafe {
            slice_uninit_mut(
                self.buf.as_mut_ptr() as *mut MaybeUninit<u8>,
                self.buf.len(),
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Ghost(0)),
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Tracked(self.permission.borrow_mut().borrow_mut())),
            )
        };
        match_fill::fill_region(storage, MaybeUninit::new(0));
        #[cfg(verus_keep_ghost)]
        proof! {
            assert forall|i: int| 0 <= i < storage.len() implies
                #[trigger] storage@[i].mem_contents() == MemContents::Init(0u8) by {}
        }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result <==> self.capacity_spec() == 0,
    ))]
    pub fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.capacity_spec() == 0 || self.capacity_spec() >= 64,
        ensures result == self.size_spec(),
    ))]
    pub fn size(&self) -> usize {
        self.size
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(), size as nat + 64 <= old(self).capacity_spec(),
            old(self).have_spec() == 0, old(self).next_spec() == 0,
        ensures final(self).valid(), final(self).ring_valid(), final(self).size_spec() == size,
            final(self).have_spec() == 0, final(self).next_spec() == 0,
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).contents() == old(self).contents(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).owns_storage() == old(self).owns_storage(),
            final(self).released() == old(self).released(),
            final(self).storage_initialized() == old(self).storage_initialized(),
    ))]
    pub(crate) fn set_size(&mut self, size: usize) {
        assert!(size <= self.buf.len().saturating_sub(64));
        self.size = size;
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == self.have_spec(),
    ))]
    pub fn have(&self) -> usize {
        self.have
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == self.next_spec(),
    ))]
    pub fn next(&self) -> usize {
        self.next
    }

    /// # Safety
    ///
    /// The first `have` bytes must be within the owned range and initialized.
    /// This does not establish circular-history metadata validity.
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(), old(self).prefix_initialized(have as nat),
        ensures final(self).valid(), final(self).have_spec() == have,
            final(self).next_spec() == old(self).next_spec(),
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).size_spec() == old(self).size_spec(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).contents() == old(self).contents(),
            final(self).storage_initialized() == old(self).storage_initialized(),
            final(self).released() == old(self).released(),
            final(self).owns_storage() == old(self).owns_storage(),
    ))]
    pub unsafe fn set_have(&mut self, have: usize) {
        self.have = have;
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(),
        ensures final(self).valid(), final(self).have_spec() == 0, final(self).next_spec() == 0,
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).size_spec() == old(self).size_spec(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).contents() == old(self).contents(),
            final(self).storage_initialized() == old(self).storage_initialized(),
            final(self).released() == old(self).released(),
            final(self).owns_storage() == old(self).owns_storage(),
            old(self).ring_valid() ==> final(self).ring_valid(),
            final(self).history() == Seq::<u8>::empty(),
    ))]
    pub fn clear(&mut self) {
        window_metadata::clear(&mut self.have, &mut self.next);
    }

    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(),
        ensures result@ == self.prefix_bytes(), result.len() == self.have_spec(),
    ))]
    pub fn as_slice(&self) -> &[u8] {
        assert!(self.have <= self.buf.len());
        unsafe {
            slice_ref(
                self.buf.as_ptr(),
                self.have,
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Ghost(0)),
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Tracked(self.permission.borrow().borrow())),
            )
        }
    }

    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(), self.ring_valid(), old(destination).len() >= self.have_spec(),
        ensures result == self.have_spec(),
            final(destination).len() == old(destination).len(),
            final(destination)@.skip(result as int) == old(destination)@.skip(result as int),
            forall|i: int| 0 <= i < result ==>
                #[trigger] final(destination)@[i].mem_contents() == MemContents::Init(self.history()[i]),
    ))]
    pub(crate) fn copy_history(&self, destination: &mut [MaybeUninit<u8>]) -> usize {
        let source = unsafe {
            slice_uninit_ref(
                self.buf.as_ptr() as *const MaybeUninit<u8>,
                self.have,
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Ghost(0)),
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Tracked(self.permission.borrow().borrow())),
            )
        };
        let tail = self.have - self.next;
        destination[..tail].copy_from_slice(&source[self.next..]);
        destination[tail..self.have].copy_from_slice(&source[..self.next]);
        #[cfg(verus_keep_ghost)]
        proof! {
            let size = self.size_spec() as int;
            let values = self.permission@.current().values(0, size as nat);
            assert forall|i: int| 0 <= i < self.have implies
                #[trigger] destination@[i].mem_contents() == MemContents::Init(self.history()[i]) by {
                let index = if i < tail { self.next as int + i } else { i - tail };
                assert(0 <= index < self.have <= size);
                if i < tail {
                    assert(self.have == size);
                    vstd::arithmetic::div_mod::lemma_small_mod(index as nat, size as nat);
                } else {
                    vstd::arithmetic::div_mod::lemma_small_mod(index as nat, size as nat);
                    vstd::arithmetic::div_mod::lemma_mod_add_multiples_vanish(index, size);
                }
                assert((self.next as int + size - self.have + i) % size == index);
                assert(source@[index].mem_contents() == self.contents()[index]);
                assert(self.permission@.current().view().contents[index].is_init());
                assert(values[index] == self.contents()[index].value());
                assert(self.contents()[index] == MemContents::Init(values[index]));
                assert(destination@[i].mem_contents() == source@[index].mem_contents());
            }
        }
        self.have
    }

    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(), old(self).ring_valid(), old(self).storage_initialized(),
        ensures final(self).valid(), final(self).ring_valid(), final(self).storage_initialized(),
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).size_spec() == old(self).size_spec(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).released() == old(self).released(),
            final(self).owns_storage() == old(self).owns_storage(),
            final(self).have_spec() == if input.len() >= old(self).size_spec() - old(self).have_spec() {
                old(self).size_spec()
            } else { (old(self).have_spec() + input.len()) as usize },
            final(self).next_spec() as int == if input.len() >= old(self).size_spec() { 0 }
                else { (old(self).next_spec() as int + input.len()) % old(self).size_spec() as int },
            final(self).history() == (old(self).history() + input@)
                .skip(old(self).have_spec() as int + input.len() as int - final(self).have_spec()),
            final(self).contents().skip(final(self).size_spec() as int)
                == old(self).contents().skip(old(self).size_spec() as int),
    ))]
    pub(crate) fn append_without_checksum(&mut self, input: &[u8]) {
        let size = self.size();
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost before_contents = self.contents();
            let ghost before_values = self.permission@.current().values(0, self.buf.length() as nat);
            let ghost after_values;
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(before_values.take(size as int)
                =~= self.permission@.current().values(0, size as nat));
        }
        {
            let buffer = unsafe {
                slice_mut(
                    self.buf.as_mut_ptr(),
                    self.buf.len(),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Ghost(0)),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Tracked(self.permission.borrow_mut().borrow_mut())),
                )
            };
            window_append::append(buffer, &mut self.have, &mut self.next, size, input);
            #[cfg(verus_keep_ghost)]
            proof! { after_values = buffer@; }
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(self.permission@.current().values(0, size as nat) =~= after_values.take(size as int));
            assert forall|i: int| size <= i < self.buf.length() implies
                #[trigger] self.contents()[i] == before_contents[i] by {
                assert(after_values.skip(size as int)[i - size]
                    == before_values.skip(size as int)[i - size]);
                assert(before_contents[i].is_init());
            }
            assert(self.contents().skip(size as int) =~= before_contents.skip(size as int));
        }
    }

    #[cfg(any(not(verus_keep_ghost), target_arch = "x86"))]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(), old(self).ring_valid(), old(self).storage_initialized(),
        ensures final(self).valid(), final(self).ring_valid(), final(self).storage_initialized(),
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).size_spec() == old(self).size_spec(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).released() == old(self).released(),
            final(self).owns_storage() == old(self).owns_storage(),
            final(self).have_spec() == if input.len() >= old(self).size_spec() - old(self).have_spec() {
                old(self).size_spec()
            } else { (old(self).have_spec() + input.len()) as usize },
            final(self).next_spec() as int == if input.len() >= old(self).size_spec() { 0 }
                else { (old(self).next_spec() as int + input.len()) % old(self).size_spec() as int },
            final(self).history() == (old(self).history() + input@)
                .skip(old(self).have_spec() as int + input.len() as int - final(self).have_spec()),
            final(self).contents().skip(final(self).size_spec() as int)
                == old(self).contents().skip(old(self).size_spec() as int),
            *final(checksum) as int == crate::specs::scalar_update(*old(checksum), input@),
    ))]
    pub(crate) fn append_with_adler(&mut self, input: &[u8], checksum: &mut u32) {
        let size = self.size();
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost before_contents = self.contents();
            let ghost before_values = self.permission@.current().values(0, self.buf.length() as nat);
            let ghost after_values;
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(before_values.take(size as int)
                =~= self.permission@.current().values(0, size as nat));
        }
        {
            let buffer = unsafe {
                slice_mut(
                    self.buf.as_mut_ptr(),
                    self.buf.len(),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Ghost(0)),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Tracked(self.permission.borrow_mut().borrow_mut())),
                )
            };
            window_append::append_adler(
                buffer,
                &mut self.have,
                &mut self.next,
                size,
                input,
                checksum,
            );
            #[cfg(verus_keep_ghost)]
            proof! { after_values = buffer@; }
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(self.permission@.current().values(0, size as nat) =~= after_values.take(size as int));
            assert forall|i: int| size <= i < self.buf.length() implies
                #[trigger] self.contents()[i] == before_contents[i] by {
                assert(after_values.skip(size as int)[i - size]
                    == before_values.skip(size as int)[i - size]);
                assert(before_contents[i].is_init());
            }
            assert(self.contents().skip(size as int) =~= before_contents.skip(size as int));
        }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == 64,
    ))]
    pub fn padding() -> usize {
        64
    }
}
