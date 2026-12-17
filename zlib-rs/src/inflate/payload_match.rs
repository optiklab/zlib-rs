#![forbid(unsafe_code)]

#[cfg(verus_keep_ghost)]
use crate::{payload_match_proofs, payload_match_specs as model};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_verify)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CopyPlan {
    NeedOutput,
    InvalidDistance,
    Window { start: usize, count: usize },
    Output { count: usize },
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires model::window_valid(have, next, size),
    ensures model::selection(offset, length, written, remaining, have, next, size, result),
        match result {
            CopyPlan::Window { start, count } => start < have
                && start as int + count <= have && count <= length && count <= remaining
                && count as int <= offset as int - written && (length > 0 ==> count > 0),
            CopyPlan::Output { count } => offset <= written && count <= length
                && count <= remaining && (length > 0 ==> count > 0),
            _ => true,
        },
))]
pub(crate) fn plan_copy(
    offset: usize,
    length: usize,
    written: usize,
    remaining: usize,
    have: usize,
    next: usize,
    size: usize,
) -> CopyPlan {
    if remaining == 0 {
        return CopyPlan::NeedOutput;
    }
    if offset > written {
        let mut copy = offset - written;
        if copy > have {
            return CopyPlan::InvalidDistance;
        }
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost needed = copy;
        }
        let start = if copy > next {
            copy -= next;
            size - copy
        } else {
            next - copy
        };
        #[cfg(verus_keep_ghost)]
        proof! {
            payload_match_proofs::window_start(have, next, size, needed, start, copy);
        }
        copy = core::cmp::min(copy, length);
        copy = core::cmp::min(copy, remaining);
        CopyPlan::Window { start, count: copy }
    } else {
        CopyPlan::Output {
            count: core::cmp::min(length, remaining),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn match_plan_preserves_exhaustion_priority_and_window_boundaries() {
        assert_eq!(plan_copy(9, 3, 0, 0, 0, 0, 0), CopyPlan::NeedOutput);
        assert_eq!(plan_copy(9, 3, 0, 1, 0, 0, 0), CopyPlan::InvalidDistance);
        assert_eq!(
            plan_copy(5, 10, 0, 10, 8, 2, 8),
            CopyPlan::Window { start: 5, count: 3 }
        );
        assert_eq!(
            plan_copy(5, 7, 3, 10, 8, 2, 8),
            CopyPlan::Window { start: 0, count: 2 }
        );
        assert_eq!(
            plan_copy(5, 5, 5, 2, 8, 2, 8),
            CopyPlan::Output { count: 2 }
        );
        assert_eq!(
            plan_copy(3, 7, 0, 2, 4, 4, 8),
            CopyPlan::Window { start: 1, count: 2 }
        );
    }
}
