use crate::encoder_tree_cursor_specs as model;
use crate::{encoder_tree_run_proofs as run_lemmas, encoder_tree_run_specs as runs};
use vstd::prelude::*;

verus! {

pub(crate) proof fn unique_boundary(values: Seq<u16>, start: int, left: int, right: int)
    requires model::boundary(values, start, left), model::boundary(values, start, right),
    ensures left == right,
{
    if left < right {
        assert(values[left] == values[start]);
    } else if right < left {
        assert(values[right] == values[start]);
    }
}

pub(crate) proof fn unique_schedule(values: Seq<u16>, start: int, left: Seq<int>, right: Seq<int>)
    requires model::complete(values, start, left), model::complete(values, start, right),
    ensures left == right, model::tokens(values, start, left) == model::tokens(values, start, right),
    decreases left.len() + right.len(),
{
    if left.len() > 0 && right.len() > 0 {
        unique_boundary(values, start, left[0], right[0]);
        unique_schedule(values, left[0], left.drop_first(), right.drop_first());
        assert forall|node: int| 0 <= node < left.len() implies #[trigger] left[node] == right[node] by {
            if node > 0 {
                assert(left[node] == left.drop_first()[node - 1]);
                assert(right[node] == right.drop_first()[node - 1]);
            }
        }
        assert(left =~= right);
    } else {
        assert(left =~= right);
    }
}

pub(crate) proof fn append_boundary(values: Seq<u16>, start: int, finish: int, ends: Seq<int>, end: int)
    requires model::trace(values, start, finish, ends), model::boundary(values, finish, end),
    ensures model::trace(values, start, end, ends.push(end)),
    decreases ends.len(),
{
    if ends.len() > 0 {
        append_boundary(values, ends[0], finish, ends.drop_first(), end);
        assert(ends.push(end).drop_first() =~= ends.drop_first().push(end));
    } else {
        reveal_with_fuel(model::trace, 2);
    }
}

pub(crate) proof fn constructed_schedules_ready(
    left: Seq<u16>, right: Seq<u16>, codes: Seq<crate::Value>, reference: (Seq<int>, Seq<int>),
)
    requires model::complete_pair(left, right, reference),
        runs::coded_tokens_ready(codes, model::pair_tokens(left, right, reference)),
    ensures model::ready_schedules(left, right, codes),
{
    assert forall|schedules: (Seq<int>, Seq<int>)| #[trigger] model::complete_pair(left, right, schedules)
        implies runs::coded_tokens_ready(codes, model::pair_tokens(left, right, schedules)) by {
        unique_schedule(left, 0, reference.0, schedules.0);
        unique_schedule(right, 0, reference.1, schedules.1);
    }
}

pub(crate) proof fn schedule_roundtrip(values: Seq<u16>, start: int, ends: Seq<int>)
    requires 0 <= start <= values.len(), model::complete(values, start, ends),
        forall|node: int| 0 <= node < values.len() ==> #[trigger] values[node] <= 15,
    ensures runs::expand(values.take(start), model::tokens(values, start, ends)) == Some(values),
    decreases ends.len(),
{
    if ends.len() == 0 {
        assert(values.take(start) =~= values);
    } else {
        let end = ends[0];
        let group = runs::group(values.take(start), values[start], (end - start) as nat);
        run_lemmas::group_roundtrip(values.take(start), values[start], (end - start) as nat);
        assert(values.take(start) + Seq::new((end - start) as nat, |index: int| values[start])
            =~= values.take(end));
        schedule_roundtrip(values, end, ends.drop_first());
        run_lemmas::expand_concat(values.take(start), group, model::tokens(values, end, ends.drop_first()));
    }
}

pub(crate) proof fn canonical_pair(
    codes: Seq<crate::Value>, left: Seq<u16>, right: Seq<u16>, schedules: (Seq<int>, Seq<int>),
)
    requires model::complete_pair(left, right, schedules),
        crate::encoder_header_prefix_specs::canonical_codes(codes),
        runs::coded_tokens_ready(codes, model::pair_tokens(left, right, schedules)),
        forall|node: int| 0 <= node < left.len() ==> #[trigger] left[node] <= 15,
        forall|node: int| 0 <= node < right.len() ==> #[trigger] right[node] <= 15,
    ensures runs::expand(Seq::empty(), model::pair_tokens(left, right, schedules)) == Some(left + right),
        runs::coded_tokens_bits(codes, model::pair_tokens(left, right, schedules))
            == runs::canonical_tokens_bits(runs::lengths(codes, 19), model::pair_tokens(left, right, schedules)),
{
    run_lemmas::canonical_tokens(codes, model::pair_tokens(left, right, schedules));
    schedule_roundtrip(left, 0, schedules.0);
    schedule_roundtrip(right, 0, schedules.1);
    assert(left.take(0) =~= Seq::<u16>::empty());
    assert(right.take(0) =~= Seq::<u16>::empty());
    run_lemmas::expand_frame(left, model::tokens(right, 0, schedules.1), right);
    run_lemmas::expand_concat(Seq::empty(), model::tokens(left, 0, schedules.0), model::tokens(right, 0, schedules.1));
}

pub(crate) proof fn append_tokens(values: Seq<u16>, start: int, finish: int, ends: Seq<int>, end: int)
    requires model::trace(values, start, finish, ends), model::boundary(values, finish, end),
    ensures model::tokens(values, start, ends.push(end)) == model::tokens(values, start, ends)
        + runs::group(values.take(finish), values[finish], (end - finish) as nat),
    decreases ends.len(),
{
    if ends.len() > 0 {
        append_tokens(values, ends[0], finish, ends.drop_first(), end);
        assert(ends.push(end).drop_first() =~= ends.drop_first().push(end));
        let head = runs::group(values.take(start), values[start], (ends[0] - start) as nat);
        let rest = model::tokens(values, ends[0], ends.drop_first());
        let tail = runs::group(values.take(finish), values[finish], (end - finish) as nat);
        assert(head + (rest + tail) =~= (head + rest) + tail);
    } else {
        reveal_with_fuel(model::tokens, 2);
    }
}

}
