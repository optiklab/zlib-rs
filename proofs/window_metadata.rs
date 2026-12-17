use crate::{payload_match_specs as planner, window_metadata_specs as model};
use vstd::arithmetic::div_mod::{lemma_mod_add_multiples_vanish, lemma_small_mod};
use vstd::prelude::*;

verus! {

pub(crate) proof fn empty_history(storage: Seq<u8>, have: usize, next: usize, size: usize)
    requires have == 0, next == 0, size <= storage.len(),
    ensures planner::window_valid(have, next, size),
        planner::window_history(storage.take(size as int), have, next) == Seq::<u8>::empty(),
{
    assert(planner::window_history(storage.take(size as int), have, next) =~= Seq::<u8>::empty());
}

pub(crate) proof fn split_entry(
    have: usize, next: usize, size: usize, length: usize, first: usize,
)
    requires planner::window_valid(have, next, size),
        model::partition(size, next, length, first),
    ensures first <= length,
        model::finish_entry(have, next, size, first, (length - first) as usize),
{
}

pub(crate) proof fn partial_state(
    old_have: usize, old_next: usize, size: usize, first: usize, second: usize,
    have: usize, next: usize,
)
    requires model::finish_entry(old_have, old_next, size, first, second),
        if second > 0 {
            next == second && have == size
        } else {
            next as int == if old_next as int + first == size { 0 } else { old_next as int + first }
                && have as int == if old_have < size { old_have as int + first } else { old_have as int }
        },
    ensures model::partial(old_have, old_next, size, first as nat + second as nat, have, next),
        planner::window_valid(have, next, size), next < size,
{
    if second > 0 {
        lemma_small_mod(second as nat, size as nat);
        lemma_mod_add_multiples_vanish(second as int, size as int);
    } else if old_next as int + first < size {
        lemma_small_mod((old_next as int + first) as nat, size as nat);
    } else {
        lemma_small_mod(0, size as nat);
        lemma_mod_add_multiples_vanish(0, size as int);
    }
}

pub(crate) proof fn retained_bytes(
    old_have: usize, old_next: usize, size: usize, length: nat, have: usize, next: usize,
)
    requires model::partial(old_have, old_next, size, length, have, next),
    ensures old_have <= have <= size,
        if length <= size - old_have {
            have as int - old_have == length
        } else {
            have == size
        },
{
}

pub(crate) proof fn cursor_advance(
    old_have: usize, old_next: usize, size: usize, length: nat, have: usize, next: usize,
)
    requires model::partial(old_have, old_next, size, length, have, next),
    ensures next as int == if length < size - old_next {
        old_next as int + length
    } else {
        length - (size - old_next)
    },
{
    if length < size - old_next {
        lemma_small_mod(old_next as nat + length, size as nat);
    } else {
        let wrapped = (old_next as int + length - size) as nat;
        lemma_small_mod(wrapped, size as nat);
        lemma_mod_add_multiples_vanish(wrapped as int, size as int);
    }
}

}
