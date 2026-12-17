#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

/// number of length codes, not counting the special END_BLOCK code
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(crate) const LENGTH_CODES: usize = 29;

/// number of literal bytes 0..255
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(super) const LITERALS: usize = 256;

/// number of Literal or Length codes, including the END_BLOCK code
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(crate) const L_CODES: usize = LITERALS + 1 + LENGTH_CODES;

/// number of distance codes
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(crate) const D_CODES: usize = 30;

/// number of codes used to transfer the bit lengths
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(super) const BL_CODES: usize = 19;

/// maximum heap size
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(super) const HEAP_SIZE: usize = 2 * L_CODES + 1;

/// Bit length codes must not exceed MAX_BL_BITS bits
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(super) const MAX_BL_BITS: usize = 7;

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(crate) const DIST_CODE_LEN: usize = 512;

/// The minimum match length mandated by the deflate standard
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(crate) const STD_MIN_MATCH: usize = 3;
/// The maximum match length mandated by the deflate standard
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(crate) const STD_MAX_MATCH: usize = 258;

/// The minimum wanted match length, affects deflate_quick, deflate_fast, deflate_medium and deflate_slow
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(crate) const WANT_MIN_MATCH: usize = 4;

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(crate) const MIN_LOOKAHEAD: usize = STD_MAX_MATCH + STD_MIN_MATCH + 1;
