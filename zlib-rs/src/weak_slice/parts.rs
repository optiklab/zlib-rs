use core::marker::PhantomData;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

/// A pointer and length without a persistent Rust slice borrow.
///
/// Materializing slices only for data access permits the backing allocation to
/// be deallocated without leaving a stored reference that violates stacked borrows.
#[cfg_attr(verus_keep_ghost, verus_verify)]
#[derive(Debug)]
pub(crate) struct WeakSliceMut<'a, T> {
    pub(super) ptr: *mut T,
    pub(super) len: usize,
    pub(super) _marker: PhantomData<&'a mut [T]>,
}

#[cfg(verus_keep_ghost)]
verus! {
#[verifier::reject_recursive_types(T)]
pub tracked enum StoragePermission<'a, T> {
    Borrowed(&'a mut vstd::raw_slice::PointsToSlice<T>),
    Owned(vstd::raw_slice::PointsToSlice<T>),
}

impl<'a, T> StoragePermission<'a, T> {
    // RFC mapping: zlib (RFC 1950), DEFLATE (RFC 1951), gzip (RFC 1952): no corresponding memory-
    // ownership requirement.
    // Internal storage abstraction: selects the current borrowed or owned slice permission, not a
    // format property.
    pub open spec fn current(&self) -> vstd::raw_slice::PointsToSlice<T> {
        match self {
            Self::Borrowed(permission) => **permission,
            Self::Owned(permission) => *permission,
        }
    }

    // RFC mapping: zlib (RFC 1950), DEFLATE (RFC 1951), gzip (RFC 1952): no corresponding memory-
    // ownership requirement.
    // Internal storage abstraction: identifies the owned permission case, not a format property.
    pub open spec fn owned(&self) -> bool {
        matches!(self, Self::Owned(_))
    }

    #[verifier::prophetic]
    // RFC mapping: zlib (RFC 1950), DEFLATE (RFC 1951), gzip (RFC 1952): no corresponding memory-
    // ownership requirement.
    // Internal storage abstraction: returns a borrowed future permission or None for owned storage.
    pub open spec fn released(&self) -> Option<vstd::raw_slice::SliceData<T>> {
        match self {
            Self::Borrowed(permission) => Some(mut_ref_future(*permission)@),
            Self::Owned(_) => None,
        }
    }

    pub(crate) proof fn borrow(tracked &self) -> (tracked result: &vstd::raw_slice::PointsToSlice<T>)
        ensures *result == self.current(),
    {
        match self {
            Self::Borrowed(permission) => &**permission,
            Self::Owned(permission) => permission,
        }
    }

    pub(crate) proof fn borrow_mut(tracked &mut self) -> (tracked result: &mut vstd::raw_slice::PointsToSlice<T>)
        ensures *result == old(self).current(),
            final(self).current() == mut_ref_future(result),
            final(self).owned() == old(self).owned(),
            final(self).released() == old(self).released(),
    {
        match self {
            Self::Borrowed(permission) => &mut **permission,
            Self::Owned(permission) => permission,
        }
    }

    pub(crate) proof fn into_owned(tracked self) -> (tracked result: vstd::raw_slice::PointsToSlice<T>)
        requires self.owned(),
        ensures result == self.current(),
    {
        match self {
            Self::Owned(permission) => permission,
            Self::Borrowed(_) => proof_from_false(),
        }
    }

    pub(crate) proof fn recover(tracked self) -> (tracked result: Option<vstd::raw_slice::PointsToSlice<T>>)
        ensures result.is_some() == self.owned(),
            result.is_some() ==> result.unwrap() == self.current(),
            !self.owned() ==> self.released().is_some()
                && self.released().unwrap() == self.current()@,
    {
        self.release_frame();
        match self {
            Self::Owned(permission) => Some(permission),
            Self::Borrowed(_) => None,
        }
    }

    pub(crate) proof fn release_frame(&self)
        ensures has_resolved(*self) && self.released().is_some()
            ==> self.released().unwrap() == self.current()@,
    {
        match self {
            Self::Borrowed(permission) => {
                assert(has_resolved(*self) ==> has_resolved(*permission));
            },
            Self::Owned(_) => {},
        }
    }
}

pub(crate) tracked enum SlicePermission<'a> {
    Borrowed(&'a mut vstd::raw_slice::PointsToSlice<u8>),
    Empty(vstd::raw_slice::PointsToSlice<u8>),
}

impl<'a> SlicePermission<'a> {
    // RFC mapping: zlib (RFC 1950), DEFLATE (RFC 1951), gzip (RFC 1952): no corresponding memory-
    // ownership requirement.
    // Internal output abstraction: selects the borrowed or empty slice permission, not a format
    // property.
    pub(crate) open spec fn current(&self) -> vstd::raw_slice::PointsToSlice<u8> {
        match self {
            Self::Borrowed(permission) => **permission,
            Self::Empty(permission) => *permission,
        }
    }

    // RFC mapping: zlib (RFC 1950), DEFLATE (RFC 1951), gzip (RFC 1952): no corresponding memory-
    // ownership requirement.
    // Internal output abstraction: identifies an active borrow, not a format property.
    pub(crate) open spec fn borrowed(&self) -> bool {
        match self {
            Self::Borrowed(_) => true,
            Self::Empty(_) => false,
        }
    }

    // RFC mapping: zlib (RFC 1950), DEFLATE (RFC 1951), gzip (RFC 1952): no corresponding memory-
    // ownership requirement.
    // Internal output invariant: permissions are well formed and nonborrowed output has zero
    // length.
    pub(crate) open spec fn valid(&self) -> bool {
        self.current().well_formed() && (!self.borrowed() ==> self.current().len() == 0)
    }

    #[verifier::prophetic]
    // RFC mapping: zlib (RFC 1950), DEFLATE (RFC 1951), gzip (RFC 1952): no corresponding memory-
    // ownership requirement.
    // Internal output abstraction: returns the future borrowed slice or the empty permission state.
    pub(crate) open spec fn released(&self) -> vstd::raw_slice::SliceData<u8> {
        match self {
            Self::Borrowed(permission) => mut_ref_future(*permission)@,
            Self::Empty(permission) => permission@,
        }
    }

    pub(crate) proof fn borrow(tracked &self) -> (tracked result: &vstd::raw_slice::PointsToSlice<u8>)
        ensures *result == self.current(),
    {
        match self {
            Self::Borrowed(permission) => &**permission,
            Self::Empty(permission) => permission,
        }
    }

    pub(crate) proof fn borrow_mut(tracked &mut self) -> (tracked result: &mut vstd::raw_slice::PointsToSlice<u8>)
        ensures *result == old(self).current(),
            final(self).current() == mut_ref_future(result),
            final(self).borrowed() == old(self).borrowed(),
            old(self).borrowed() || mut_ref_future(result)@ == old(self).current()@
                ==> final(self).released() == old(self).released(),
    {
        match self {
            Self::Borrowed(permission) => &mut **permission,
            Self::Empty(permission) => permission,
        }
    }

    pub(crate) proof fn release_frame(&self)
        ensures has_resolved(*self) ==> self.released() == self.current()@,
    {
        match self {
            Self::Borrowed(permission) => {
                assert(has_resolved(*self) ==> has_resolved(*permission));
            },
            Self::Empty(_) => {},
        }
    }

    pub(crate) proof fn release(tracked self)
        ensures self.released() == self.current()@,
    {
        self.release_frame();
        match self {
            Self::Borrowed(_) => {},
            Self::Empty(_) => {},
        }
    }
}

pub(crate) proof fn empty_permission(ptr: *mut u8) -> (tracked result: vstd::raw_slice::PointsToSlice<u8>)
    requires ptr.addr() != 0,
    ensures result.matches_range(ptr, 0, 0), result.len() == 0,
{
    broadcast use vstd::layout::group_layout_axioms, vstd::layout::align_of_u8;
    let tracked raw = vstd::raw_ptr::PointsToRaw::empty(ptr@.provenance);
    assert(Set::<int>::range(ptr.addr() as int, ptr.addr() as int) =~= Set::<int>::empty());
    vstd::raw_slice::from_raw(raw, ptr, 0)
}

impl<'a, T> WeakSliceMut<'a, T> {
    // RFC mapping: zlib (RFC 1950), DEFLATE (RFC 1951), gzip (RFC 1952): no corresponding memory-
    // ownership requirement.
    // Internal raw-slice address accessor, not a format property.
    pub(crate) open spec fn pointer(&self) -> *mut T { self.ptr }
    // RFC mapping: zlib (RFC 1950), DEFLATE (RFC 1951), gzip (RFC 1952): no corresponding memory-
    // ownership requirement.
    // Internal raw-slice element-count accessor, not a format property.
    pub(crate) open spec fn length(&self) -> usize { self.len }
}
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl<'a, T> WeakSliceMut<'a, T> {
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result.length() == 0, result.pointer().addr() != 0,
            result.pointer().addr() as nat % vstd::layout::align_of::<T>() == 0,
    ))]
    pub(crate) fn empty() -> Self {
        let buf = &mut [];
        Self {
            ptr: buf.as_mut_ptr(),
            len: buf.len(),
            _marker: PhantomData,
        }
    }

    /// # Safety
    ///
    /// The range must satisfy the slice requirements whenever it is materialized.
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result.pointer() == ptr, result.length() == len,
    ))]
    pub(crate) unsafe fn from_raw_parts_mut(ptr: *mut T, len: usize) -> Self {
        Self {
            ptr,
            len,
            _marker: PhantomData,
        }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result.0 == self.pointer(), result.1 == self.length(),
    ))]
    pub(crate) fn into_raw_parts(self) -> (*mut T, usize) {
        (self.ptr, self.len)
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == self.pointer() as *const T,
    ))]
    pub(crate) fn as_ptr(&self) -> *const T {
        self.ptr
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == old(self).pointer(), *final(self) == *old(self),
    ))]
    pub(crate) fn as_mut_ptr(&mut self) -> *mut T {
        self.ptr
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == self.length(),
    ))]
    pub(crate) fn len(&self) -> usize {
        self.len
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result <==> self.length() == 0,
    ))]
    pub(crate) fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
