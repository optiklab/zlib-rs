use super::{tables::build_crc32_table, word::W};

#[cfg(verus_keep_ghost)]
use crate::crc_specs;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(super) const N: usize = 5;

#[cfg_attr(verus_keep_ghost, verus_spec(
    ensures forall|row: int, column: int| 0 <= row < W && 0 <= column < 256 ==>
        CRC32_BRAID_TABLE@[row]@[column] == crc_specs::shift_bits(column as u32,
            (8 * (W as int * N as int - row)) as nat),
))]
static CRC32_BRAID_TABLE: [[u32; 256]; W] = build_crc32_table::<256, W, N>();

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures forall|row: int, column: int| 0 <= row < W && 0 <= column < 256 ==>
        result@[row]@[column] == crc_specs::shift_bits(column as u32,
            (8 * (W as int * N as int - row)) as nat),
))]
pub(super) fn get() -> &'static [[u32; 256]; W] {
    &CRC32_BRAID_TABLE
}
