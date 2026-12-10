use crate::payload_match_specs as planner;
use vstd::prelude::*;

verus! {

// 5dbef501d08c31190bedf07dae5d3d3a29149831, Window::extend:
// retain the newest size bytes and advance the circular write position.
// DEFLATE RFC 1951 section 3.2.3: Implementation circular-window helper limiting the first copy to the physical buffer end.
pub(crate) open spec fn partition(size: usize, next: usize, length: usize, first: usize) -> bool {
    0 < size && next <= size && length < size
        && first as nat == planner::smaller((size - next) as nat, length as nat)
}

// DEFLATE RFC 1951 section 3.2.3: Require consistent implementation window metadata and copy segments at the wrap boundary.
pub(crate) open spec fn finish_entry(
    have: usize, next: usize, size: usize, first: usize, second: usize,
) -> bool {
    planner::window_valid(have, next, size) && 0 < size
        && first as int + second < size && first <= size - next
        && (second > 0 ==> first == size - next)
}

// DEFLATE RFC 1951 section 3.2.3: Model implementation window occupancy and circular position after an append shorter than the window.
pub(crate) open spec fn partial(
    old_have: usize, old_next: usize, size: usize, length: nat,
    have: usize, next: usize,
) -> bool {
    planner::window_valid(old_have, old_next, size) && 0 < size && length < size
        && have as nat == planner::smaller(size as nat, old_have as nat + length)
        && next as int == (old_next as int + length) % (size as int)
}

}
