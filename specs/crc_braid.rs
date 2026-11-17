use vstd::prelude::*;

verus! {

pub open spec fn residual(value: u64, consumed: nat) -> u64 {
    if consumed < 8 { value >> ((8 * consumed) as u32) } else { 0 }
}

}
