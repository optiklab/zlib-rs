use crate::{
    literal_output_specs as output, output_copy_specs as model, payload_match_proofs,
    payload_match_specs as planner,
};
use core::mem::MaybeUninit;
use vstd::prelude::*;
use vstd::std_specs::maybe_uninit::MaybeUninitAdditionalSpecFns;

verus! {

pub(crate) proof fn storage_frame(
    before: Seq<MaybeUninit<u8>>, after: Seq<MaybeUninit<u8>>,
    current: nat, source: Seq<MaybeUninit<u8>>,
)
    requires model::copy(before, after, current, source),
    ensures after.len() == before.len(),
        after.take(current as int) == before.take(current as int),
        after.skip((current + source.len()) as int) == before.skip((current + source.len()) as int),
{
    assert(after.take(current as int) =~= before.take(current as int));
    assert(after.skip((current + source.len()) as int) =~= before.skip((current + source.len()) as int));
}

pub(crate) proof fn output_bytes(
    before: Seq<MaybeUninit<u8>>, after: Seq<MaybeUninit<u8>>,
    current: nat, source: Seq<MaybeUninit<u8>>,
)
    requires model::copy(before, after, current, source),
    ensures output::prefix(after, current + source.len())
        == output::prefix(before, current) + output::prefix(source, source.len()),
        output::initialized(before, current) && output::initialized(source, source.len())
            ==> output::initialized(after, current + source.len()),
{
    assert(output::prefix(after, current + source.len())
        =~= output::prefix(before, current) + output::prefix(source, source.len()));
    if output::initialized(before, current) && output::initialized(source, source.len()) {
        assert forall|i: int| 0 <= i < current + source.len() implies
            #[trigger] after[i].as_option().is_some() by {
            if i < current {
                assert(after[i] == before[i]);
            } else {
                assert(after[i] == source[i - current]);
            }
        }
    }
}

pub(crate) proof fn window_bytes(
    before: Seq<MaybeUninit<u8>>, after: Seq<MaybeUninit<u8>>,
    current: nat, source: Seq<MaybeUninit<u8>>,
    window: Seq<u8>, have: usize, next: usize, needed: usize, start: usize, count: usize,
)
    requires model::copy(before, after, current, source),
        output::initialized(before, current), output::initialized(source, source.len()),
        window.len() <= usize::MAX,
        planner::window_valid(have, next, window.len() as usize),
        0 < needed <= have,
        start as int == planner::window_origin(next, window.len() as usize, needed as nat),
        count <= needed, start as int + count <= window.len(),
        source.len() == count,
        output::prefix(source, source.len()) == window.subrange(start as int, start as int + count),
    ensures output::initialized(after, current + count as nat),
        output::prefix(after, current + count as nat) == output::prefix(before, current)
            + planner::window_history(window, have, next)
                .subrange(have as int - needed, have as int - needed + count),
{
    output_bytes(before, after, current, source);
    payload_match_proofs::window_source(window, have, next, needed, start, count);
    assert(window.len() > 0);
    assert(planner::window_history(window, have, next).len() == have);
    assert forall|i: int| 0 <= i < count implies
        #[trigger] window.subrange(start as int, start as int + count)[i]
            == planner::window_history(window, have, next)
                .subrange(have as int - needed, have as int - needed + count)[i] by {
        assert(window[start as int + i]
            == planner::window_history(window, have, next)[have as int - needed + i]);
    }
    assert(window.subrange(start as int, start as int + count)
        =~= planner::window_history(window, have, next)
            .subrange(have as int - needed, have as int - needed + count));
}

}
