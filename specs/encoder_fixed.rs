use crate::{fixed_tree_specs as fixed, Value};
use vstd::prelude::*;

verus! {

// RFC 1951 sections 3.1.1 and 3.2.6: canonical fixed codes in low-first storage.
// DEFLATE, RFC 1951 sections 3.1.1 and 3.2.6: stores a fixed literal/length code reversed for low-bit-first output.
pub(crate) open spec fn literal(symbol: int) -> Value
    recommends 0 <= symbol < 288,
{
    let length = fixed::literal_length(symbol);
    Value {
        a: fixed::reverse_nine((fixed::literal_code(symbol) as u32) << ((9 - length) as u32)) as u16,
        b: length,
    }
}

}
