use crate::{encoder_tree_run_specs as runs, tree_run::Run};
use vstd::prelude::*;

verus! {

// Encoder grouping policy; RFC meaning remains the independent token expansion.
// DEFLATE, RFC 1951 section 3.2.7: internal grouping permits 138 zeros, six repeated lengths, or seven lengths with an initial literal.
pub(crate) open spec fn limit(values: Seq<u16>, start: int) -> nat {
    if values[start] == 0 { 138 }
    else if start > 0 && values[start - 1] == values[start] { 6 }
    else { 7 }
}

// DEFLATE, RFC 1951 section 3.2.7: internal run boundary stops at a changed length, the grouping limit, or sequence end.
pub(crate) open spec fn boundary(values: Seq<u16>, start: int, end: int) -> bool {
    0 <= start < end <= values.len() && end - start <= limit(values, start)
        && (forall|node: int| start <= node < end ==> #[trigger] values[node] == values[start])
        && (end == values.len() || end - start == limit(values, start) || values[end] != values[start])
}

// DEFLATE, RFC 1951 section 3.2.7: internal cursor step associates one bounded run with the encoder's chosen length tokens.
pub(crate) open spec fn step(values: Seq<u16>, start: int, end: int, run: Run) -> bool {
    boundary(values, start, end) && runs::valid(run)
        && runs::tokens(run) == runs::group(values.take(start), values[start], (end - start) as nat)
}

// DEFLATE, RFC 1951 section 3.2.7: internal schedule traces consecutive run boundaries from start to finish.
pub(crate) open spec fn trace(values: Seq<u16>, start: int, finish: int, ends: Seq<int>) -> bool
    decreases ends.len(),
{
    if ends.len() == 0 { start == finish }
    else { boundary(values, start, ends[0]) && trace(values, ends[0], finish, ends.drop_first()) }
}

// DEFLATE, RFC 1951 section 3.2.7: internal schedule covers the remaining code-length sequence.
pub(crate) open spec fn complete(values: Seq<u16>, start: int, ends: Seq<int>) -> bool {
    trace(values, start, values.len() as int, ends)
}

// DEFLATE, RFC 1951 section 3.2.7: internal schedule expands into the encoder's literal and repeat tokens.
pub(crate) open spec fn tokens(values: Seq<u16>, start: int, ends: Seq<int>) -> Seq<(nat, nat)>
    decreases ends.len(),
{
    if ends.len() == 0 { Seq::empty() }
    else {
        runs::group(values.take(start), values[start], (ends[0] - start) as nat)
            + tokens(values, ends[0], ends.drop_first())
    }
}

// DEFLATE, RFC 1951 section 3.2.7: internal complete scan preserves decoded lengths and adds token frequencies to the code-length tree.
pub(crate) open spec fn scanned(
    values: Seq<u16>, before: Seq<crate::Value>, after: Seq<crate::Value>, ends: Seq<int>,
) -> bool {
    complete(values, 0, ends) && runs::scanned(values, before, after, tokens(values, 0, ends))
}

// DEFLATE, RFC 1951 section 3.2.7: internal schedules separately cover literal/length and distance length sequences.
pub(crate) open spec fn complete_pair(
    left: Seq<u16>, right: Seq<u16>, schedules: (Seq<int>, Seq<int>),
) -> bool {
    complete(left, 0, schedules.0) && complete(right, 0, schedules.1)
}

// DEFLATE, RFC 1951 section 3.2.7: concatenates separately grouped literal/length tokens and distance tokens in wire order.
pub(crate) open spec fn pair_tokens(
    left: Seq<u16>, right: Seq<u16>, schedules: (Seq<int>, Seq<int>),
) -> Seq<(nat, nat)> {
    tokens(left, 0, schedules.0) + tokens(right, 0, schedules.1)
}

// DEFLATE, RFC 1951 section 3.2.7: internal paired scan accounts for token frequencies and reconstructs both code-length sequences.
pub(crate) open spec fn scanned_pair(
    left: Seq<u16>, right: Seq<u16>, before: Seq<crate::Value>, after: Seq<crate::Value>,
    schedules: (Seq<int>, Seq<int>),
) -> bool {
    complete_pair(left, right, schedules)
        && runs::scanned(left + right, before, after, pair_tokens(left, right, schedules))
}

// DEFLATE, RFC 1951 section 3.2.7: internal readiness requires a complete schedule and usable token codes for every complete schedule.
pub(crate) open spec fn ready_schedules(
    left: Seq<u16>, right: Seq<u16>, codes: Seq<crate::Value>,
) -> bool {
    (exists|schedules: (Seq<int>, Seq<int>)| #[trigger] complete_pair(left, right, schedules))
        && forall|schedules: (Seq<int>, Seq<int>)| #[trigger] complete_pair(left, right, schedules) ==>
            runs::coded_tokens_ready(codes, pair_tokens(left, right, schedules))
}

}
