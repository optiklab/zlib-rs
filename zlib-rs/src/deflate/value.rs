#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_verify)]
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Value {
    pub(super) a: u16,
    pub(super) b: u16,
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl Value {
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result.a == a, result.b == b,
    ))]
    pub(crate) const fn new(a: u16, b: u16) -> Self {
        Self { a, b }
    }
}

impl Value {
    #[inline(always)]
    pub(crate) const fn freq(self) -> u16 {
        self.a
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result => ensures result == self.a,))]
    pub(crate) const fn code(self) -> u16 {
        self.a
    }

    #[cfg(test)]
    #[inline(always)]
    pub(crate) const fn dad(self) -> u16 {
        self.b
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result => ensures result == self.b,))]
    pub(crate) const fn len(self) -> u16 {
        self.b
    }
}
