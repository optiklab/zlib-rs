use core::ffi::{c_uint, c_void};
use vstd::prelude::*;

verus! {
unsafe extern "C" fn known_c(opaque: *mut c_void, items: c_uint, size: c_uint)
    -> (result: *mut c_void)
    requires items == 1, size == 1,
    ensures result == opaque,
{
    opaque
}

pub fn run(opaque: *mut c_void) -> (result: *mut c_void)
    ensures result == opaque,
{
    unsafe { known_c(opaque, 1, 1) }
}
}
