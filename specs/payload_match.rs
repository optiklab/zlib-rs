use crate::payload_match::CopyPlan;
use vstd::prelude::*;

verus! {

// DEFLATE RFC 1951 section 3.2.3: Implementation circular-history invariant relating available bytes and the next write position.
pub(crate) open spec fn window_valid(have: usize, next: usize, size: usize) -> bool {
    next <= have <= size && (have < size ==> next == have)
}

// DEFLATE RFC 1951 section 3.2.3: Implementation copy-planning helper selecting the smaller bound.
pub(crate) open spec fn smaller(a: nat, b: nat) -> nat {
    if a < b { a } else { b }
}

// RFC 1951 section 3.2.3: distance counts back from the next output byte.
// DEFLATE RFC 1951 section 3.2.3: Map a backward history distance to an implementation circular-window index.
pub(crate) open spec fn window_origin(next: usize, size: usize, needed: nat) -> int
    recommends size > 0,
{
    (next as int + size - needed) % (size as int)
}

// 5dbef501d08c31190bedf07dae5d3d3a29149831, inflate.rs,
// State::{len_and_friends,dispatch}, Match: exhaustion precedes history errors.
// Window copies stop at the physical end or the transition into current output.
// DEFLATE RFC 1951 section 3.2.3: Model implementation match-copy planning, output limits, and error precedence for unavailable history.
pub(crate) open spec fn selection(
    offset: usize, length: usize, written: usize, remaining: usize,
    have: usize, next: usize, size: usize, plan: CopyPlan,
) -> bool {
    if remaining == 0 {
        plan == CopyPlan::NeedOutput
    } else if offset as int > written as int + have {
        plan == CopyPlan::InvalidDistance
    } else if offset > written {
        let needed = (offset - written) as nat;
        size > 0 && match plan {
            CopyPlan::Window { start, count } =>
                start as int == window_origin(next, size, needed)
                    && count as nat == smaller(smaller(length as nat, remaining as nat),
                        smaller(needed, (size as int - start) as nat)),
            _ => false,
        }
    } else {
        plan == CopyPlan::Output { count: smaller(length as nat, remaining as nat) as usize }
    }
}

// DEFLATE RFC 1951 section 3.2.3: Expose implementation circular-window bytes in chronological history order.
pub(crate) open spec fn window_history(bytes: Seq<u8>, have: usize, next: usize) -> Seq<u8> {
    if bytes.len() == 0 { Seq::empty() } else {
        Seq::new(have as nat, |i: int| bytes[(next as int + bytes.len() - have + i) % (bytes.len() as int)])
    }
}

}
