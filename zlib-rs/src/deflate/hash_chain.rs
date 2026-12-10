#[cfg(verus_keep_ghost)]
use crate::weak_slice::StoragePermission;
use crate::weak_slice::WeakSliceMut;
#[cfg(not(verus_keep_ghost))]
use core::slice::{from_raw_parts as slice_ref, from_raw_parts_mut as slice_mut};
#[cfg(verus_keep_ghost)]
use vstd::{prelude::*, raw_ptr::MemContents, raw_slice::*};

#[cfg_attr(verus_keep_ghost, verus_verify)]
#[cfg_attr(not(verus_keep_ghost), derive(Debug))]
#[cfg_attr(not(verus_keep_ghost), repr(transparent))]
pub(crate) struct HashChain<'a> {
    buf: WeakSliceMut<'a, u16>,
    #[cfg(verus_keep_ghost)]
    permission: Tracked<StoragePermission<'a, u16>>,
}

#[cfg(verus_keep_ghost)]
verus! {
impl<'a> HashChain<'a> {
    // RFC mapping: DEFLATE (RFC 1951), section 4 (non-normative hash-chain search guidance).
    // Internal ownership and initialization invariant for the hash-link array. Its alignment and
    // layout are not RFC requirements.
    pub closed spec fn valid(&self) -> bool {
        256 <= self.buf.length() <= 32768 && self.buf.length() % 64 == 0
            && self.permission@.current().well_formed()
            && self.permission@.current().matches_range(self.buf.pointer(), 0, self.buf.length() as nat)
            && self.permission@.current().len() == self.buf.length()
            && self.permission@.current().initialized(0, self.buf.length() as nat)
    }
    // RFC mapping: DEFLATE (RFC 1951), section 4 (non-normative hash-chain search guidance).
    // Internal model of the allocated number of hash-link entries.
    pub closed spec fn capacity_spec(&self) -> usize { self.buf.length() }
    // RFC mapping: DEFLATE (RFC 1951), section 4 (non-normative hash-chain search guidance).
    // Internal model of the hash-link storage address.
    pub closed spec fn pointer_spec(&self) -> *mut u16 { self.buf.pointer() }
    // RFC mapping: DEFLATE (RFC 1951), section 4 (non-normative hash-chain search guidance).
    // Internal permission view of initialized and uninitialized hash-link cells.
    pub closed spec fn contents(&self) -> Seq<MemContents<u16>> {
        self.permission@.current().view().contents
    }
    // RFC mapping: DEFLATE (RFC 1951), section 4 (non-normative hash-chain search guidance).
    // Internal sequence of initialized hash-link values.
    pub closed spec fn values(&self) -> Seq<u16> {
        self.permission@.current().values(0, self.buf.length() as nat)
    }
    // RFC mapping: DEFLATE (RFC 1951), section 4 (non-normative hash-chain search guidance).
    // Internal distinction between owned and borrowed hash-link storage.
    pub closed spec fn owns_storage(&self) -> bool { self.permission@.owned() }
    #[verifier::prophetic]
    // RFC mapping: DEFLATE (RFC 1951), section 4 (non-normative hash-chain search guidance).
    // Internal permission returned for borrowed storage on release, or no borrowed permission for
    // owned storage.
    pub closed spec fn released(&self) -> Option<SliceData<u16>> {
        self.permission@.released()
    }
    pub proof fn storage_values(&self)
        requires self.valid(),
        ensures self.values().len() == self.capacity_spec(),
            self.contents().len() == self.capacity_spec(),
            256 <= self.capacity_spec() <= 32768, self.capacity_spec() % 64 == 0,
            forall|i: int| 0 <= i < self.capacity_spec() ==>
                #[trigger] self.contents()[i] == MemContents::Init(self.values()[i]),
    {}
    pub proof fn release_frame(&self)
        requires self.valid(),
        ensures has_resolved(*self) && self.released().is_some()
                ==> self.released().unwrap().contents == self.contents(),
            has_resolved(*self) && self.released().is_some()
                ==> self.released().unwrap().ptr == self.pointer_spec(),
    {
        self.permission@.release_frame();
        assert(has_resolved(*self) ==> has_resolved(self.permission@));
    }
}
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl<'a> HashChain<'a> {
    /// # Safety
    ///
    /// `ptr` must own a disjoint writable allocation of this chain's capacity.
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(),
            permission@.current().matches_range(ptr, 0, self.capacity_spec() as nat),
            permission@.current().len() == self.capacity_spec(),
            self.pointer_spec().addr() + 2 * self.capacity_spec() <= ptr.addr()
                || ptr.addr() + 2 * self.capacity_spec() <= self.pointer_spec().addr(),
        ensures result.valid(), result.pointer_spec() == ptr,
            result.capacity_spec() == self.capacity_spec(),
            result.contents() == self.contents(), result.values() == self.values(),
            result.owns_storage() == permission@.owned(),
            result.released() == permission@.released(),
    ))]
    pub(crate) unsafe fn clone_to<'b>(
        &self,
        ptr: *mut u16,
        #[cfg(verus_keep_ghost)] mut permission: Tracked<StoragePermission<'b, u16>>,
    ) -> HashChain<'b> {
        #[cfg(verus_keep_ghost)]
        proof! { broadcast use vstd::layout::group_layout_axioms; }
        unsafe {
            super::allocation_copy::copy_initialized_region(
                self.as_ptr(),
                ptr,
                self.len(),
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Tracked(self.permission.borrow().borrow())),
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Tracked(permission.borrow_mut().borrow_mut())),
            );
            HashChain::from_raw_parts(
                ptr,
                self.len(),
                #[cfg(verus_keep_ghost)]
                permission,
            )
        }
    }

    /// # Safety
    ///
    /// `ptr` must exclusively own `len` initialized `u16` cells for `'a`.
    /// `len` must be a multiple of 64 in `256..=32768`.
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires 256 <= len <= 32768, len % 64 == 0,
            permission@.current().matches_range(ptr, 0, len as nat),
            permission@.current().len() == len, permission@.current().initialized(0, len as nat),
        ensures result.valid(), result.pointer_spec() == ptr, result.capacity_spec() == len,
            result.contents() == permission@.current().view().contents,
            result.values() == permission@.current().values(0, len as nat),
            result.owns_storage() == permission@.owned(),
            result.released() == permission@.released(),
            result.released().is_none() == result.owns_storage(),
    ))]
    pub(crate) unsafe fn from_raw_parts(
        ptr: *mut u16,
        len: usize,
        #[cfg(verus_keep_ghost)] permission: Tracked<StoragePermission<'a, u16>>,
    ) -> Self {
        Self {
            buf: unsafe { WeakSliceMut::from_raw_parts_mut(ptr, len) },
            #[cfg(verus_keep_ghost)]
            permission,
        }
    }

    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(), self.owns_storage(), old(output)@.is_none(),
        ensures result.0 == self.pointer_spec(), result.1 == self.capacity_spec(),
            final(output)@.is_some(),
            final(output)@.unwrap().matches_range(result.0, 0, result.1 as nat),
            final(output)@.unwrap().len() == result.1,
            final(output)@.unwrap().view().contents == self.contents(),
    ))]
    #[cfg_attr(
        not(any(test, verus_keep_ghost)),
        expect(dead_code, reason = "Awaiting native State ownership integration")
    )]
    pub(crate) fn into_owned_raw_parts(
        self,
        #[cfg(verus_keep_ghost)] output: &mut Tracked<Option<PointsToSlice<u16>>>,
    ) -> (*mut u16, usize) {
        #[cfg(verus_keep_ghost)]
        proof! { *output = Tracked(Some(self.permission.get().into_owned())); }
        self.buf.into_raw_parts()
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == self.capacity_spec(),
    ))]
    pub(crate) fn len(&self) -> usize {
        self.buf.len()
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == self.pointer_spec() as *const u16,
    ))]
    pub(crate) fn as_ptr(&self) -> *const u16 {
        self.buf.as_ptr()
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(),
        ensures result@ == self.values(), result.len() == self.capacity_spec(),
    ))]
    pub(crate) fn as_slice(&self) -> &[u16] {
        unsafe {
            slice_ref(
                self.buf.as_ptr(),
                self.buf.len(),
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Ghost(0)),
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Tracked(self.permission.borrow().borrow())),
            )
        }
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).valid(),
        ensures final(self).valid(),
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).released() == old(self).released(),
            final(self).owns_storage() == old(self).owns_storage(),
            result@ == old(self).values(), result.len() == old(self).capacity_spec(),
            forall|i: int| 0 <= i < old(self).capacity_spec() ==>
                #[trigger] final(self).contents()[i] == MemContents::Init(final(result)@[i]),
    ))]
    pub(crate) fn as_mut_slice(&mut self) -> &mut [u16] {
        unsafe {
            slice_mut(
                self.buf.as_mut_ptr(),
                self.buf.len(),
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Ghost(0)),
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Tracked(self.permission.borrow_mut().borrow_mut())),
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::HashChain;

    #[test]
    fn hash_chain_borrows_slide_without_changing_neighboring_storage() {
        for bits in 8..=15 {
            let len = 1usize << bits;
            for wsize in [0, 256, 32768, u16::MAX] {
                let mut storage: Vec<u16> = (0..len + 2).map(|i| (i * 131) as u16).collect();
                let original = storage.clone();
                {
                    let mut chain =
                        unsafe { HashChain::from_raw_parts(storage.as_mut_ptr().add(1), len) };
                    assert_eq!(chain.as_slice(), &original[1..len + 1]);
                    crate::deflate::hash_slide::generic_slide_hash_chain::<32>(
                        chain.as_mut_slice(),
                        wsize,
                    );
                    for (i, &value) in chain.as_slice().iter().enumerate() {
                        assert_eq!(
                            i32::from(value),
                            (i32::from(original[i + 1]) - i32::from(wsize)).max(0)
                        );
                    }
                    chain.as_mut_slice()[0] = 17;
                    chain.as_mut_slice()[len - 1] = 42;
                }
                assert_eq!(storage[0], original[0]);
                assert_eq!(storage[len + 1], original[len + 1]);
                assert_eq!(storage[1], 17);
                assert_eq!(storage[len], 42);
            }
        }
    }
}
