use crate::{
    payload_match_specs as planner, window_copy_specs as model, window_metadata_specs as metadata,
};
use vstd::arithmetic::div_mod::{lemma_mod_add_multiples_vanish, lemma_small_mod};
use vstd::prelude::*;

verus! {

pub(crate) proof fn storage_frame(before: Seq<u8>, after: Seq<u8>, start: nat, source: Seq<u8>)
    requires model::copy(before, after, start, source),
    ensures after.len() == before.len(),
        after.take(start as int) == before.take(start as int),
        after.subrange(start as int, (start + source.len()) as int) == source,
        after.skip((start + source.len()) as int) == before.skip((start + source.len()) as int),
{
    assert(after.take(start as int) =~= before.take(start as int));
    assert(after.subrange(start as int, (start + source.len()) as int) =~= source);
    assert(after.skip((start + source.len()) as int) =~= before.skip((start + source.len()) as int));
}

// RFC 1951 section 3.2.3 history: after replacement, the old bytes are irrelevant.
pub(crate) proof fn full_history(
    before: Seq<u8>, after: Seq<u8>, have: usize, next: usize, size: usize, input: Seq<u8>,
)
    requires size <= before.len(), planner::window_valid(have, next, size), size <= input.len(),
        model::copy(before, after, 0, input.skip(input.len() as int - size)),
    ensures planner::window_history(after.take(size as int), size, 0)
        == (planner::window_history(before.take(size as int), have, next) + input)
            .skip(have as int + input.len() as int - size),
{
    let tail = input.skip(input.len() as int - size);
    assert(tail.len() == size);
    assert(after.take(size as int) =~= tail);
    let old_history = planner::window_history(before.take(size as int), have, next);
    assert(old_history.len() == have);
    assert((old_history + input).skip(have as int + input.len() as int - size) =~= tail);
    if size > 0 {
        assert forall|i: int| 0 <= i < size implies
            #[trigger] planner::window_history(after.take(size as int), size, 0)[i] == tail[i] by {
            lemma_small_mod(i as nat, size as nat);
        }
    }
    assert(planner::window_history(after.take(size as int), size, 0) =~= tail);
}

pub(crate) proof fn history_position(
    size: usize, old_next: usize, length: nat, have: usize, next: usize, index: nat,
)
    requires 0 < size, old_next <= size, length < size, length <= have <= size, index < have,
        next as int == (old_next as int + length) % (size as int),
    ensures (next as int + size - have + index) % (size as int)
        == (old_next as int + size - (have as int - length) + index) % (size as int),
{
    if old_next as int + length < size {
        lemma_small_mod(old_next as nat + length, size as nat);
    } else {
        let wrapped = (old_next as int + length - size) as nat;
        lemma_small_mod(wrapped, size as nat);
        lemma_mod_add_multiples_vanish(wrapped as int, size as int);
        lemma_mod_add_multiples_vanish(next as int + size - have + index, size as int);
    }
}

pub(crate) proof fn partial_history(
    before: Seq<u8>, middle: Seq<u8>, after: Seq<u8>,
    old_have: usize, old_next: usize, size: usize, input: Seq<u8>, first: usize,
    have: usize, next: usize,
)
    requires size <= before.len(),
        metadata::partial(old_have, old_next, size, input.len(), have, next),
        metadata::partition(size, old_next, input.len() as usize, first),
        model::copy(before, middle, old_next as nat, input.take(first as int)),
        model::copy(middle, after, 0, input.skip(first as int)),
    ensures planner::window_history(after.take(size as int), have, next)
        == (planner::window_history(before.take(size as int), old_have, old_next) + input)
            .skip(old_have as int + input.len() as int - have),
{
    assert(input.len() < size);
    assert(first <= input.len());
    assert(input.len() <= have <= size);
    let retained = (have as int - input.len()) as nat;
    let second = input.len() - first;
    assert(retained <= old_have);
    assert(retained + input.len() <= size);
    assert(second > 0 ==> first == size - old_next && second < old_next);
    let old_history = planner::window_history(before.take(size as int), old_have, old_next);
    let new_history = planner::window_history(after.take(size as int), have, next);
    let expected = (old_history + input).skip(old_have as int - retained);
    assert(old_history.len() == old_have);
    assert(new_history.len() == have);
    assert(expected.len() == have);
    assert forall|i: int| 0 <= i < have implies #[trigger] new_history[i] == expected[i] by {
        history_position(size, old_next, input.len(), have, next, i as nat);
        let slot = (old_next as int + size - retained + i) % (size as int);
        if i < retained {
            let raw = old_next as int + size - retained + i;
            if raw < size {
                lemma_small_mod(raw as nat, size as nat);
            } else {
                lemma_small_mod((raw - size) as nat, size as nat);
                lemma_mod_add_multiples_vanish(raw - size, size as int);
            }
            assert(0 <= slot < size);
            assert(slot >= second && !(old_next <= slot < old_next as int + first));
            assert(after[slot] == middle[slot]);
            assert(middle[slot] == before[slot]);
            assert(expected[i] == old_history[old_have as int - retained + i]);
        } else {
            let j = i - retained;
            lemma_mod_add_multiples_vanish(old_next as int + j, size as int);
            if j < first {
                lemma_small_mod((old_next as int + j) as nat, size as nat);
                assert(slot >= second);
                assert(after[slot] == middle[slot]);
                assert(middle[slot] == input[j]);
            } else {
                assert(first == size - old_next);
                let wrapped = old_next as int + j - size;
                lemma_small_mod(wrapped as nat, size as nat);
                lemma_mod_add_multiples_vanish(wrapped, size as int);
                assert(slot == j - first);
                assert(after[slot] == input[j]);
            }
            assert(expected[i] == input[j]);
        }
    }
    assert(new_history =~= expected);
}

}
