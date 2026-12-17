use crate::{match_copy_specs as model, payload_match::CopyPlan, payload_match_specs as planner};
use core::mem::MaybeUninit;
use vstd::arithmetic::div_mod::lemma_small_mod;
use vstd::prelude::*;
use vstd::std_specs::slice::copy_within_result;

verus! {

pub(crate) proof fn planned_nonoverlap_bounds(
    distance: usize, length: usize, current: usize, capacity: usize,
    have: usize, next: usize, size: usize, count: usize,
)
    requires 0 < distance, current <= capacity, count <= distance,
        planner::selection(distance, length, current, (capacity - current) as usize,
            have, next, size, CopyPlan::Output { count }),
    ensures 0 < distance <= current,
        count <= capacity - current, count <= length,
        current - distance + count <= current,
        length > 0 ==> count > 0,
{
}

// RFC 1951 section 3.2.3: memmove matches the backreference only before overlap.
pub(crate) proof fn from_memmove(
    before: Seq<MaybeUninit<u8>>, after: Seq<MaybeUninit<u8>>,
    start: nat, current: nat, length: nat,
)
    requires start < current <= before.len(),
        length <= current - start, current + length <= before.len(),
        after == copy_within_result(before, start as int, (start + length) as int, current as int),
    ensures model::copy(before, after, current, (current - start) as nat, length),
{
    assert forall|i: int| 0 <= i < after.len() implies #[trigger] after[i] ==
        if current <= i < current + length {
            before[current - (current - start) + (i - current) % (current - start)]
        } else { before[i] } by {
        if current <= i < current + length {
            lemma_small_mod((i - current) as nat, (current - start) as nat);
        }
    }
}

}
