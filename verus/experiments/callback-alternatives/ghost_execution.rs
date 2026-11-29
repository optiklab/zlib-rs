use vstd::prelude::*;

verus! {
pub fn run(Ghost(callback): Ghost<spec_fn(u32) -> u32>) -> u32 {
    callback(1)
}
}
