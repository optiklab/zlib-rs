use crate::huffman_specs as h;
use vstd::prelude::*;

verus! {

// RFC 1951 section 3.2.5: length/distance bases and extra-bit intervals.
// DEFLATE, RFC 1951 section 3.2.5: maps length-minus-three offsets to code intervals, with length 258 assigned only code 285.
pub(crate) open spec fn length_cell(offset: int, code: nat) -> bool {
    0 <= offset < 256 && code < 29
        && (code == 28 <==> offset == 255)
        && h::length_base(code + 257) <= offset + 3
            < h::length_base(code + 257) + h::capacity(h::length_extra(code + 257))
}

// DEFLATE, RFC 1951 section 3.2.5: relates a backward distance to its base and extra-bit interval.
pub(crate) open spec fn distance_value(value: int, code: nat) -> bool {
    1 <= value <= 32768 && code < 30
        && h::distance_base(code) <= value
            < h::distance_base(code) + h::capacity(h::distance_extra(code))
}

// DEFLATE, RFC 1951 section 3.2.5: selects a length code index from the internal length-minus-three offset.
pub(crate) open spec fn length_code(offset: int) -> nat
    recommends 0 <= offset < 256,
{
    choose|code: nat| length_cell(offset, code)
}

// DEFLATE, RFC 1951 section 3.2.5: selects the distance code for a backward distance from one through 32768.
pub(crate) open spec fn distance_code(value: int) -> nat
    recommends 1 <= value <= 32768,
{
    choose|code: nat| distance_value(value, code)
}

// The upper half of the native table indexes groups of 128 distances.
// DEFLATE, RFC 1951 section 3.2.5: internal lookup maps direct and grouped distance slots, with zero in unused slots 256 and 257.
pub(crate) open spec fn distance_cell(index: int, code: nat) -> bool {
    0 <= index < 512 && code < 30
        && if index < 256 {
            distance_value(index + 1, code)
        } else if index >= 258 {
            distance_value(128 * (index - 256) + 1, code)
                && distance_value(128 * (index - 255), code)
        } else {
            code == 0
        }
}

}
