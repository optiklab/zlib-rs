#![forbid(unsafe_code)]

use super::header_state::Mode;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires copied <= *old(length),
    ensures *final(length) as int + copied == *old(length),
        *final(length) <= *old(length),
        copied > 0 ==> *final(length) < *old(length),
        result == if *final(length) == 0 { Mode::Len } else { Mode::Match },
))]
pub(crate) fn finish_copy(length: &mut usize, copied: usize) -> Mode {
    *length -= copied;
    if *length == 0 {
        Mode::Len
    } else {
        Mode::Match
    }
}
