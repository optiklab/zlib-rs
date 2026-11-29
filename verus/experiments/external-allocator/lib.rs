#![feature(proc_macro_hygiene)]
#![feature(cfg_eval)]

#[path = "..\\..\\..\\zlib-rs\\src\\inflate\\allocation_layout.rs"]
mod allocation_layout;
#[path = "..\\..\\..\\zlib-rs\\src\\inflate\\allocation_partition.rs"]
mod allocation_partition;

mod cases;
pub mod contracts;

fn main() {
    cases::run_native();
}
