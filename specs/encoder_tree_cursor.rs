use crate::{encoder_tree_run_specs as runs, tree_run::Run};
use vstd::prelude::*;

verus! {

// Encoder grouping policy; RFC meaning remains the independent token expansion.
pub(crate) open spec fn limit(values: Seq<u16>, start: int) -> nat {
    if values[start] == 0 { 138 }
    else if start > 0 && values[start - 1] == values[start] { 6 }
    else { 7 }
}

pub(crate) open spec fn boundary(values: Seq<u16>, start: int, end: int) -> bool {
    0 <= start < end <= values.len() && end - start <= limit(values, start)
        && (forall|node: int| start <= node < end ==> #[trigger] values[node] == values[start])
        && (end == values.len() || end - start == limit(values, start) || values[end] != values[start])
}

pub(crate) open spec fn step(values: Seq<u16>, start: int, end: int, run: Run) -> bool {
    boundary(values, start, end) && runs::valid(run)
        && runs::tokens(run) == runs::group(values.take(start), values[start], (end - start) as nat)
}

pub(crate) open spec fn trace(values: Seq<u16>, start: int, finish: int, ends: Seq<int>) -> bool
    decreases ends.len(),
{
    if ends.len() == 0 { start == finish }
    else { boundary(values, start, ends[0]) && trace(values, ends[0], finish, ends.drop_first()) }
}

pub(crate) open spec fn complete(values: Seq<u16>, start: int, ends: Seq<int>) -> bool {
    trace(values, start, values.len() as int, ends)
}

pub(crate) open spec fn tokens(values: Seq<u16>, start: int, ends: Seq<int>) -> Seq<(nat, nat)>
    decreases ends.len(),
{
    if ends.len() == 0 { Seq::empty() }
    else {
        runs::group(values.take(start), values[start], (ends[0] - start) as nat)
            + tokens(values, ends[0], ends.drop_first())
    }
}

pub(crate) open spec fn scanned(
    values: Seq<u16>, before: Seq<crate::Value>, after: Seq<crate::Value>, ends: Seq<int>,
) -> bool {
    complete(values, 0, ends) && runs::scanned(values, before, after, tokens(values, 0, ends))
}

pub(crate) open spec fn complete_pair(
    left: Seq<u16>, right: Seq<u16>, schedules: (Seq<int>, Seq<int>),
) -> bool {
    complete(left, 0, schedules.0) && complete(right, 0, schedules.1)
}

pub(crate) open spec fn pair_tokens(
    left: Seq<u16>, right: Seq<u16>, schedules: (Seq<int>, Seq<int>),
) -> Seq<(nat, nat)> {
    tokens(left, 0, schedules.0) + tokens(right, 0, schedules.1)
}

pub(crate) open spec fn scanned_pair(
    left: Seq<u16>, right: Seq<u16>, before: Seq<crate::Value>, after: Seq<crate::Value>,
    schedules: (Seq<int>, Seq<int>),
) -> bool {
    complete_pair(left, right, schedules)
        && runs::scanned(left + right, before, after, pair_tokens(left, right, schedules))
}

pub(crate) open spec fn ready_schedules(
    left: Seq<u16>, right: Seq<u16>, codes: Seq<crate::Value>,
) -> bool {
    (exists|schedules: (Seq<int>, Seq<int>)| #[trigger] complete_pair(left, right, schedules))
        && forall|schedules: (Seq<int>, Seq<int>)| #[trigger] complete_pair(left, right, schedules) ==>
            runs::coded_tokens_ready(codes, pair_tokens(left, right, schedules))
}

}
