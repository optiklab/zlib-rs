use crate::huffman_specs;
use vstd::prelude::*;

verus! {

// DEFLATE, RFC 1951 section 3.2.2: internal histogram count totals nonzero code lengths through the given length.
pub(crate) open spec fn count(counts: Seq<u16>, end: nat) -> nat
    recommends end < counts.len(),
    decreases end,
{
    if end == 0 { 0 }
    else { count(counts, (end - 1) as nat) + counts[end as int] as nat }
}

// DEFLATE, RFC 1951 sections 3.2.1 and 3.2.2: internal histogram weight counts occupied prefix-code slots at the maximum depth.
pub(crate) open spec fn weight(counts: Seq<u16>, end: nat, maximum: nat) -> int
    recommends end <= maximum, end < counts.len(),
    decreases end,
{
    if end == 0 { 0 }
    else {
        weight(counts, (end - 1) as nat, maximum)
            + counts[end as int] * huffman_specs::capacity((maximum - end) as nat)
    }
}

}
