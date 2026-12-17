use vstd::prelude::*;

verus! {

// gzip RFC 1952 section 8 (non-normative): CRC optimization helper discarding consumed low-order bytes from a word.
pub open spec fn residual(value: u64, consumed: nat) -> u64 {
    if consumed < 8 { value >> ((8 * consumed) as u32) } else { 0 }
}

}
