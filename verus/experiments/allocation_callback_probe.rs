use core::ffi::{c_uint, c_void};
use vstd::prelude::*;

// Exact callback shape from zlib-rs/src/c_api.rs; diagnostic-only, not an accepted proof.
verus! {
fn invoke_allocator(
    zalloc: unsafe extern "C" fn(*mut c_void, c_uint, c_uint) -> *mut c_void,
    opaque: *mut c_void,
    size: c_uint,
) -> *mut c_void {
    unsafe { zalloc(opaque, size, 1) }
}
}
