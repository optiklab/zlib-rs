#![allow(non_camel_case_types)]

#[path = "../zlib-rs/src/c_api/header.rs"]
mod header;
#[path = "../zlib-rs/src/c_api/types.rs"]
mod types;

pub use header::gz_header;
pub use types::{
    alloc_func, free_func, in_func, out_func, uInt, uLong, uLongf, voidp, voidpc, voidpf, Bytef,
};
pub(crate) use types::{z_checksum, z_size};
pub use types::Z_UNKNOWN;
