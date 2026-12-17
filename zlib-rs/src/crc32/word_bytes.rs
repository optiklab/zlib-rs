use super::word::W;

#[cfg(verus_keep_ghost)]
use crate::crc_word_specs;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, verifier::loop_isolation(false))]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result@ == crc_word_specs::little_endian(value as u64, W as nat),
))]
pub(super) fn little_endian(value: usize) -> [u8; W] {
    let wide = value as u64;
    let mut bytes = [0u8; W];
    let mut index = 0;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant index <= W,
            forall|i: int| 0 <= i < W ==> #[trigger] bytes@[i] == if i < index {
                crc_word_specs::little_endian(wide, W as nat)[i]
            } else { 0 },
        decreases W - index,
    ))]
    while index < W {
        let shift = (8 * index) as u32;
        bytes[index] = (wide >> shift) as u8;
        index += 1;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(bytes@ =~= crc_word_specs::little_endian(wide, W as nat));
    }
    bytes
}
