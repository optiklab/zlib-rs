#[cfg(verus_keep_ghost)]
use crate::encoder_match_specs as model;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::match_tables::{DIST_CODE, LENGTH_CODE};

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires offset < 256,
    ensures model::length_cell(offset as int, result as nat),
))]
pub(super) const fn length(offset: usize) -> u8 {
    LENGTH_CODE[offset]
}

#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires dist < 32768,
    ensures model::distance_value(dist as int + 1, result as nat),
))]
pub(super) const fn distance(dist: usize) -> u8 {
    #[cfg(verus_keep_ghost)]
    proof! {
        assert((dist >> 7) == dist / 128) by (bit_vector);
    }
    let index = if dist < 256 { dist } else { 256 + (dist >> 7) };
    DIST_CODE[index]
}
