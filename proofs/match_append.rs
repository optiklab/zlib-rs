use crate::{payload_match::CopyPlan, payload_match_specs as planner};
use vstd::prelude::*;

verus! {

pub(crate) proof fn planned_entry(
    distance: usize, length: usize, current: usize, capacity: usize,
    have: usize, next: usize, size: usize, count: usize, slack: usize, extent: usize,
)
    requires 0 < distance, current <= capacity, slack <= usize::MAX - capacity,
        planner::selection(distance, length, current, (capacity - current) as usize,
            have, next, size, CopyPlan::Output { count }),
        extent as nat == planner::smaller(current as nat + count as nat + slack as nat, capacity as nat),
    ensures 0 < distance <= current <= extent <= capacity,
        count <= capacity - current, count <= extent - current, count <= length,
        current as int + count + slack <= usize::MAX,
        length > 0 ==> count > 0,
{
}

}
