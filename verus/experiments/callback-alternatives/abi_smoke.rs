use core::ffi::{c_uint, c_void};

unsafe extern "C" fn known_c(opaque: *mut c_void, items: c_uint, size: c_uint) -> *mut c_void {
    assert_eq!((items, size), (1, 1));
    opaque
}

fn main() {
    let mut byte = 73u8;
    let opaque = (&mut byte as *mut u8).cast::<c_void>();
    let item = known_c;
    assert_eq!(unsafe { item(opaque, 1, 1) }, opaque);
    let callback: unsafe extern "C" fn(*mut c_void, c_uint, c_uint) -> *mut c_void = known_c;
    let closure = || unsafe { callback(opaque, 1, 1) };
    assert_eq!(closure(), opaque);
    assert_eq!(byte, 73);
}
