#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

/// Initial Adler-32 hash value.
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(crate) const ADLER32_INITIAL_VALUE: usize = 1;

/// Initial CRC-32 hash value.
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(crate) const CRC32_INITIAL_VALUE: u32 = 0;
