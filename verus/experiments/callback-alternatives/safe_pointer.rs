use vstd::prelude::*;

verus! {
pub fn run(callback: fn(u32) -> u32) -> u32 {
    callback(1)
}
}
