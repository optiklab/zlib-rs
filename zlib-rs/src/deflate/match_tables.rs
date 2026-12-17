#![forbid(unsafe_code)]

use super::tree_parameters::{DIST_CODE_LEN, D_CODES, LENGTH_CODES, STD_MAX_MATCH, STD_MIN_MATCH};
#[cfg(verus_keep_ghost)]
use crate::{encoder_match_proofs as facts, encoder_match_specs as model, huffman_specs as h};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_spec(
    ensures forall|index: int| 0 <= index < 512 ==>
        model::distance_cell(index, #[trigger] DIST_CODE@[index] as nat),
))]
pub(super) const DIST_CODE: [u8; DIST_CODE_LEN] = distance();

#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures forall|index: int| 0 <= index < 512 ==>
        model::distance_cell(index, #[trigger] result@[index] as nat),
))]
pub(super) const fn distance() -> [u8; DIST_CODE_LEN] {
    #[rustfmt::skip]
let table = [
     0,  1,  2,  3,  4,  4,  5,  5,  6,  6,  6,  6,  7,  7,  7,  7,  8,  8,  8,  8,
     8,  8,  8,  8,  9,  9,  9,  9,  9,  9,  9,  9, 10, 10, 10, 10, 10, 10, 10, 10,
    10, 10, 10, 10, 10, 10, 10, 10, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11,
    11, 11, 11, 11, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12,
    12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 13, 13, 13, 13,
    13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13,
    13, 13, 13, 13, 13, 13, 13, 13, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14,
    14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14,
    14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14,
    14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 15, 15, 15, 15, 15, 15, 15, 15,
    15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15,
    15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15,
    15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15,  0,  0, 16, 17,
    18, 18, 19, 19, 20, 20, 20, 20, 21, 21, 21, 21, 22, 22, 22, 22, 22, 22, 22, 22,
    23, 23, 23, 23, 23, 23, 23, 23, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24,
    24, 24, 24, 24, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25,
    26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26,
    26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 27, 27, 27, 27, 27, 27, 27, 27,
    27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27,
    27, 27, 27, 27, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28,
    28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28,
    28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28,
    28, 28, 28, 28, 28, 28, 28, 28, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29,
    29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29,
    29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29,
    29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29
];
    #[cfg(verus_keep_ghost)]
    proof! {
        facts::capacities();
        assert forall|index: int| 0 <= index < 512 implies
            model::distance_cell(index, #[trigger] table@[index] as nat) by {
        }
    }
    table
}

#[cfg_attr(verus_keep_ghost, verus_spec(
    ensures forall|index: int| 0 <= index < 256 ==>
        model::length_cell(index, #[trigger] LENGTH_CODE@[index] as nat),
))]
pub(super) const LENGTH_CODE: [u8; STD_MAX_MATCH - STD_MIN_MATCH + 1] = length();

#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures forall|index: int| 0 <= index < 256 ==>
        model::length_cell(index, #[trigger] result@[index] as nat),
))]
pub(super) const fn length() -> [u8; STD_MAX_MATCH - STD_MIN_MATCH + 1] {
    #[rustfmt::skip]
let table = [
     0,  1,  2,  3,  4,  5,  6,  7,  8,  8,  9,  9, 10, 10, 11, 11, 12, 12, 12, 12,
    13, 13, 13, 13, 14, 14, 14, 14, 15, 15, 15, 15, 16, 16, 16, 16, 16, 16, 16, 16,
    17, 17, 17, 17, 17, 17, 17, 17, 18, 18, 18, 18, 18, 18, 18, 18, 19, 19, 19, 19,
    19, 19, 19, 19, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20,
    21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 22, 22, 22, 22,
    22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 23, 23, 23, 23, 23, 23, 23, 23,
    23, 23, 23, 23, 23, 23, 23, 23, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24,
    24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24,
    25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25,
    25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 26, 26, 26, 26, 26, 26, 26, 26,
    26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26,
    26, 26, 26, 26, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27,
    27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 28
];
    #[cfg(verus_keep_ghost)]
    proof! {
        facts::capacities();
        assert forall|index: int| 0 <= index < 256 implies
            model::length_cell(index, #[trigger] table@[index] as nat) by {
        }
    }
    table
}

#[cfg_attr(verus_keep_ghost, verus_spec(
    ensures forall|code: int| 0 <= code < 29 ==>
        #[trigger] BASE_LENGTH@[code] as int
            == if code == 28 { 0int } else { h::length_base((code + 257) as nat) - 3 },
))]
pub(super) const BASE_LENGTH: [u8; LENGTH_CODES] = length_base();

#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures forall|code: int| 0 <= code < 29 ==>
        #[trigger] result@[code] as int
            == if code == 28 { 0int } else { h::length_base((code + 257) as nat) - 3 },
))]
pub(super) const fn length_base() -> [u8; LENGTH_CODES] {
    let table = [
        0, 1, 2, 3, 4, 5, 6, 7, 8, 10, 12, 14, 16, 20, 24, 28, 32, 40, 48, 56, 64, 80, 96, 112,
        128, 160, 192, 224, 0,
    ];
    #[cfg(verus_keep_ghost)]
    proof! {
        facts::capacities();
        assert forall|code: int| 0 <= code < 29 implies
            #[trigger] table@[code] as int
                == if code == 28 { 0int } else { h::length_base((code + 257) as nat) - 3 } by {
        }
    }
    table
}

#[cfg_attr(verus_keep_ghost, verus_spec(
    ensures forall|code: int| 0 <= code < 30 ==>
        #[trigger] BASE_DIST@[code] as int == h::distance_base(code as nat) - 1,
))]
pub(super) const BASE_DIST: [u16; D_CODES] = distance_base();

#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures forall|code: int| 0 <= code < 30 ==>
        #[trigger] result@[code] as int == h::distance_base(code as nat) - 1,
))]
pub(super) const fn distance_base() -> [u16; D_CODES] {
    #[rustfmt::skip]
let table = [
    0,     1,     2,     3,     4,     6,     8,    12,    16,    24,
   32,    48,    64,    96,   128,   192,   256,   384,   512,   768,
 1024,  1536,  2048,  3072,  4096,  6144,  8192, 12288, 16384, 24576
];
    #[cfg(verus_keep_ghost)]
    proof! {
        facts::capacities();
        assert forall|code: int| 0 <= code < 30 implies
            #[trigger] table@[code] as int == h::distance_base(code as nat) - 1 by {
            if code < 4 {
            } else if code % 2 == 0 {
                assert(h::distance_base(code as nat)
                    == 1 + h::capacity(h::distance_extra(code as nat) + 1));
            } else {
                assert(code % 2 == 1);
                assert(h::distance_base(code as nat)
                    == 1 + h::capacity(h::distance_extra(code as nat) + 1)
                        + h::capacity(h::distance_extra(code as nat)));
            }
        }
    }
    table
}
