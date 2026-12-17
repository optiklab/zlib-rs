mod parts;
#[cfg(verus_keep_ghost)]
pub use parts::StoragePermission;
pub(crate) use parts::WeakSliceMut;
#[cfg(verus_keep_ghost)]
pub(crate) use parts::{empty_permission, SlicePermission};

impl<'a, T> WeakSliceMut<'a, T> {
    #[cfg(test)]
    pub(crate) fn as_slice(&self) -> &'a [T] {
        unsafe { core::slice::from_raw_parts(self.ptr, self.len) }
    }

    pub(crate) fn as_mut_slice(&mut self) -> &mut [T] {
        unsafe { core::slice::from_raw_parts_mut(self.ptr, self.len) }
    }
}
