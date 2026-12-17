#[cfg(verus_keep_ghost)]
use crate::{encoder_tree_run_proofs as lemmas, encoder_tree_run_specs as model};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_verify)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Run {
    Literals { value: u16, count: u16 },
    Previous { value: u16, first: bool, extra: u16 },
    ZeroShort { extra: u16 },
    ZeroLong { extra: u16 },
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires value <= 15, 1 <= count,
        value == 0 ==> count <= 138,
        value != 0 ==> count <= if value as isize == previous { 6int } else { 7int },
    ensures model::valid(result),
        model::tokens(result) == model::group_with_previous(value as isize == previous, value, count as nat),
        1 <= model::tokens(result).len() <= count,
))]
pub(super) fn classify(value: u16, previous: isize, count: u16) -> Run {
    let first = value as isize != previous;
    let minimum = if value == 0 || !first { 3 } else { 4 };
    let result = if count < minimum {
        Run::Literals { value, count }
    } else if value != 0 {
        Run::Previous {
            value,
            first,
            extra: count - if first { 4 } else { 3 },
        }
    } else if count <= 10 {
        Run::ZeroShort { extra: count - 3 }
    } else {
        Run::ZeroLong { extra: count - 11 }
    };
    #[cfg(verus_keep_ghost)]
    proof! {
        let prefix = if first { Seq::empty() } else { seq![value] };
        lemmas::group_roundtrip(prefix, value, count as nat);
        assert(model::tokens(result) =~= model::group(prefix, value, count as nat));
    }
    result
}
