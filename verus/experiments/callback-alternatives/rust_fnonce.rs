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

fn checked_wrapper(opaque: *mut c_void, items: c_uint, size: c_uint)
    -> (result: *mut c_void)
    requires items == 1, size == 1,
    ensures result == opaque,
{
    unsafe { known_c(opaque, items, size) }
}

fn invoke<F: FnOnce(*mut c_void, c_uint, c_uint) -> *mut c_void>(
    f: F, opaque: *mut c_void,
) -> (result: *mut c_void)
    requires call_requires(f, (opaque, 1u32, 1u32)),
        forall|output: *mut c_void| #[trigger]
            call_ensures(f, (opaque, 1u32, 1u32), output) ==> output == opaque,
    ensures result == opaque,
{
    f(opaque, 1, 1)
}

pub fn run(opaque: *mut c_void) -> (result: *mut c_void)
    ensures result == opaque,
{
    invoke(checked_wrapper, opaque)
}
}
