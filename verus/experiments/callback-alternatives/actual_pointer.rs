use core::ffi::{c_uint, c_void};
use vstd::prelude::*;

verus! {
pub fn run(
    callback: unsafe extern "C" fn(*mut c_void, c_uint, c_uint) -> *mut c_void,
    opaque: *mut c_void,
) -> *mut c_void {
    unsafe { callback(opaque, 1, 1) }
}
}
