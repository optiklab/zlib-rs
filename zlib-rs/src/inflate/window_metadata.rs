#![forbid(unsafe_code)]

#[cfg(verus_keep_ghost)]
use crate::{
    payload_match_specs as planner, window_metadata_proofs, window_metadata_specs as model,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result.0 == 0, result.1 == 0,
        forall|size: usize| planner::window_valid(result.0, result.1, size),
))]
pub(crate) fn initial() -> (usize, usize) {
    (0, 0)
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(
    ensures *final(have) == 0, *final(next) == 0,
        forall|size: usize| planner::window_valid(*final(have), *final(next), size),
))]
pub(crate) fn clear(have: &mut usize, next: &mut usize) {
    let (empty_have, empty_next) = initial();
    *have = empty_have;
    *next = empty_next;
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires 0 < size, next <= size, length < size,
    ensures model::partition(size, next, length, result),
        result <= length, result <= size - next,
))]
pub(crate) fn split_count(size: usize, next: usize, length: usize) -> usize {
    core::cmp::min(size - next, length)
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(
    ensures *final(next) == 0, *final(have) == size,
        planner::window_valid(*final(have), *final(next), size),
))]
pub(crate) fn replace(have: &mut usize, next: &mut usize, size: usize) {
    *next = 0;
    *have = size;
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires model::finish_entry(*old(have), *old(next), size, first, second),
    ensures model::partial(*old(have), *old(next), size, first as nat + second as nat,
            *final(have), *final(next)),
        planner::window_valid(*final(have), *final(next), size), *final(next) < size,
))]
pub(crate) fn finish(have: &mut usize, next: &mut usize, size: usize, first: usize, second: usize) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost old_have = *have;
        let ghost old_next = *next;
    }
    if second != 0 {
        *next = second;
        *have = size;
    } else {
        *next += first;
        if *next == size {
            *next = 0;
        }
        if *have < size {
            *have += first;
        }
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        window_metadata_proofs::partial_state(old_have, old_next, size, first, second, *have, *next);
    }
}
