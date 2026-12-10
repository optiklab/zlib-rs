use vstd::prelude::*;

verus! {

// DEFLATE RFC 1951 sections 3.1.1 and 3.2.3: Read BFINAL and BTYPE when three bits exist, without rejecting reserved BTYPE.
pub(crate) open spec fn outcome(source: Seq<bool>) -> Option<(bool, u8)> {
    if source.len() < 3 {
        None
    } else {
        Some((source[0], ((if source[1] { 1int } else { 0int })
            + (if source[2] { 2int } else { 0int })) as u8))
    }
}

}
