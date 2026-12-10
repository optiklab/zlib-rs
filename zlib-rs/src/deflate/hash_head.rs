#[cfg(verus_keep_ghost)]
use crate::weak_slice::StoragePermission;
use core::marker::PhantomData;
#[cfg(not(verus_keep_ghost))]
use core::slice::{from_raw_parts as slice_ref, from_raw_parts_mut as slice_mut};
#[cfg(verus_keep_ghost)]
use vstd::{prelude::*, raw_ptr::MemContents, raw_slice::*};

#[cfg_attr(verus_keep_ghost, verus_verify)]
#[cfg_attr(not(verus_keep_ghost), derive(Debug), repr(transparent))]
pub(crate) struct HashHead<'a, const N: usize> {
    ptr: *mut [u16; N],
    _marker: PhantomData<&'a mut [u16; N]>,
    #[cfg(verus_keep_ghost)]
    permission: Tracked<StoragePermission<'a, u16>>,
}

#[cfg(verus_keep_ghost)]
verus! {
impl<'a, const N: usize> HashHead<'a, N> {
    // RFC mapping: DEFLATE (RFC 1951), section 4 (non-normative hash-chain search guidance).
    // Internal ownership and initialization invariant for the hash-head array. Its size and
    // alignment are not RFC requirements.
    pub closed spec fn valid(&self) -> bool {
        256 <= N <= 65536 && N % 64 == 0
            && self.permission@.current().well_formed()
            && self.permission@.current().matches_range(self.ptr as *mut u16, 0, N as nat)
            && self.permission@.current().len() == N
            && self.permission@.current().initialized(0, N as nat)
    }
    // RFC mapping: DEFLATE (RFC 1951), section 4 (non-normative hash-chain search guidance).
    // Internal model of the hash-head array address.
    pub closed spec fn pointer_spec(&self) -> *mut [u16; N] { self.ptr }
    // RFC mapping: DEFLATE (RFC 1951), section 4 (non-normative hash-chain search guidance).
    // Internal permission view of hash-head memory cells.
    pub closed spec fn contents(&self) -> Seq<MemContents<u16>> {
        self.permission@.current().view().contents
    }
    // RFC mapping: DEFLATE (RFC 1951), section 4 (non-normative hash-chain search guidance).
    // Internal sequence of initialized hash-head values.
    pub closed spec fn values(&self) -> Seq<u16> {
        self.permission@.current().values(0, N as nat)
    }
    // RFC mapping: DEFLATE (RFC 1951), section 4 (non-normative hash-chain search guidance).
    // Internal distinction between owned and borrowed hash-head storage.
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
        ensures self.values().len() == N, self.contents().len() == N,
            256 <= N <= 65536, N % 64 == 0,
            forall|i: int| 0 <= i < N ==>
                #[trigger] self.contents()[i] == MemContents::Init(self.values()[i]),
    {}
    pub proof fn release_frame(&self)
        requires self.valid(),
        ensures has_resolved(*self) && self.released().is_some()
                ==> self.released().unwrap().contents == self.contents(),
            has_resolved(*self) && self.released().is_some()
                ==> self.released().unwrap().ptr == self.pointer_spec() as *mut u16,
    {
        self.permission@.release_frame();
        assert(has_resolved(*self) ==> has_resolved(self.permission@));
    }
}
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl<'a, const N: usize> HashHead<'a, N> {
    /// # Safety
    ///
    /// `ptr` must own a disjoint writable allocation for `N` aligned `u16` cells.
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(),
            permission@.current().matches_range(ptr as *mut u16, 0, N as nat),
            permission@.current().len() == N,
            self.pointer_spec().addr() + 2 * N <= ptr.addr()
                || ptr.addr() + 2 * N <= self.pointer_spec().addr(),
        ensures result.valid(), result.pointer_spec() == ptr,
            result.contents() == self.contents(), result.values() == self.values(),
            result.owns_storage() == permission@.owned(),
            result.released() == permission@.released(),
    ))]
    pub(crate) unsafe fn clone_to<'b>(
        &self,
        ptr: *mut [u16; N],
        #[cfg(verus_keep_ghost)] mut permission: Tracked<StoragePermission<'b, u16>>,
    ) -> HashHead<'b, N> {
        #[cfg(verus_keep_ghost)]
        proof! { broadcast use vstd::layout::group_layout_axioms; }
        unsafe {
            super::allocation_copy::copy_initialized_region(
                self.as_ptr() as *const u16,
                ptr as *mut u16,
                N,
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Tracked(self.permission.borrow().borrow())),
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Tracked(permission.borrow_mut().borrow_mut())),
            );
            HashHead::from_ptr(
                ptr,
                #[cfg(verus_keep_ghost)]
                permission,
            )
        }
    }

    /// # Safety
    ///
    /// `ptr` must exclusively own an initialized array for `'a`.
    /// `N` must be a multiple of 64 in `256..=65536`.
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires 256 <= N <= 65536, N % 64 == 0,
            permission@.current().matches_range(ptr as *mut u16, 0, N as nat),
            permission@.current().len() == N, permission@.current().initialized(0, N as nat),
        ensures result.valid(), result.pointer_spec() == ptr,
            result.contents() == permission@.current().view().contents,
            result.values() == permission@.current().values(0, N as nat),
            result.owns_storage() == permission@.owned(),
            result.released() == permission@.released(),
            result.released().is_none() == result.owns_storage(),
    ))]
    pub(crate) unsafe fn from_ptr(
        ptr: *mut [u16; N],
        #[cfg(verus_keep_ghost)] permission: Tracked<StoragePermission<'a, u16>>,
    ) -> Self {
        Self {
            ptr,
            _marker: PhantomData,
            #[cfg(verus_keep_ghost)]
            permission,
        }
    }

    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(), self.owns_storage(), old(output)@.is_none(),
        ensures result.0 == self.pointer_spec() as *mut u16, result.1 == N,
            final(output)@.is_some(),
            final(output)@.unwrap().matches_range(result.0, 0, N as nat),
            final(output)@.unwrap().len() == N,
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
        (self.ptr as *mut u16, N)
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == self.pointer_spec() as *const [u16; N],
    ))]
    pub(crate) fn as_ptr(&self) -> *const [u16; N] {
        self.ptr
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(),
        ensures result@ == self.values(), result.len() == N,
    ))]
    pub(crate) fn as_slice(&self) -> &[u16] {
        unsafe {
            slice_ref(
                self.ptr as *const u16,
                N,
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
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).released() == old(self).released(),
            final(self).owns_storage() == old(self).owns_storage(),
            result@ == old(self).values(), result.len() == N,
            forall|i: int| 0 <= i < N ==>
                #[trigger] final(self).contents()[i] == MemContents::Init(final(result)@[i]),
    ))]
    pub(crate) fn as_mut_slice(&mut self) -> &mut [u16] {
        unsafe {
            slice_mut(
                self.ptr as *mut u16,
                N,
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Ghost(0)),
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Tracked(self.permission.borrow_mut().borrow_mut())),
            )
        }
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(),
        ensures final(self).valid(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).released() == old(self).released(),
            final(self).owns_storage() == old(self).owns_storage(),
            forall|i: int| 0 <= i < N ==> #[trigger] final(self).contents()[i] == MemContents::Init(0u16),
            forall|i: int| 0 <= i < N ==> #[trigger] final(self).values()[i] == 0,
    ))]
    pub(crate) fn clear(&mut self) {
        {
            let table = self.as_mut_slice();
            let mut i = 0;
            #[cfg_attr(verus_keep_ghost, verus_spec(
                invariant table.len() == N, i <= N,
                    forall|j: int| 0 <= j < i ==> #[trigger] table@[j] == 0,
                decreases N - i,
            ))]
            while i < N {
                table[i] = 0;
                i += 1;
            }
        }
        #[cfg(verus_keep_ghost)]
        proof! { self.storage_values(); }
    }
}

#[cfg(test)]
mod tests {
    use super::HashHead;

    #[test]
    fn hash_head_clearing_preserves_storage_neighbors() {
        fn check<const N: usize>() {
            let mut storage: Vec<u16> = (0..N + 2).map(|i| (i * 131) as u16).collect();
            let original = storage.clone();
            {
                let mut head =
                    unsafe { HashHead::<N>::from_ptr(storage.as_mut_ptr().add(1).cast()) };
                assert_eq!(head.as_slice(), &original[1..N + 1]);
                head.as_mut_slice()[0] = 37;
                head.as_mut_slice()[N - 1] = 42;
                head.clear();
                assert!(head.as_slice().iter().all(|&value| value == 0));
                head.as_mut_slice()[N / 2] = u16::MAX;
                head.clear();
                assert!(head.as_slice().iter().all(|&value| value == 0));
            }
            assert_eq!(storage[0], original[0]);
            assert_eq!(storage[N + 1], original[N + 1]);
            assert!(storage[1..N + 1].iter().all(|&value| value == 0));
        }
        check::<256>();
        check::<65536>();
    }
}
