use super::tables::build_crc32_table;

#[cfg(verus_keep_ghost)]
use crate::{crc_proofs, crc_specs, crc_word_proofs, crc_word_seed_proofs, crc_word_specs};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(super) const W: usize = if cfg!(target_pointer_width = "64") {
    8
} else {
    4
};

const _: () = assert!(W == core::mem::size_of::<usize>());

#[cfg_attr(verus_keep_ghost, verus_spec(
    ensures forall|row: int, col: int| 0 <= row < W && 0 <= col < 256 ==>
        CRC32_WORD_TABLE@[row]@[col]
            == crc_specs::shift_bits(col as u32, (8 * (W as int - row)) as nat),
))]
static CRC32_WORD_TABLE: [[u32; 256]; W] = build_crc32_table::<256, W, 1>();

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == word ^ ((crc ^ lane) as usize),
        crc_specs::raw_update(0, crc_word_specs::little_endian(result as u64, W as nat))
            == crc_specs::raw_update(crc ^ lane,
                crc_word_specs::little_endian(word as u64, W as nat)),
))]
pub(super) fn mix_word(word: usize, crc: u32, lane: u32) -> usize {
    let seed = crc ^ lane;
    let value = word ^ seed as usize;
    #[cfg(verus_keep_ghost)]
    proof! {
        crc_proofs::xor_commutes(crc, lane);
        assert((word ^ seed as usize) as u64 == word as u64 ^ seed as u64)
            by (bit_vector);
        crc_word_seed_proofs::word_seed_injection(word as u64, seed, W as nat);
    }
    value
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == crc_specs::raw_update(crc ^ lane,
        crc_word_specs::little_endian(word as u64, W as nat)),
))]
pub(super) fn update_word(word: usize, crc: u32, lane: u32) -> u32 {
    let value = mix_word(word, crc, lane);
    let bytes = super::word_bytes::little_endian(value);
    crc32_word(&bytes)
}

#[inline]
#[cfg_attr(verus_keep_ghost, verifier::loop_isolation(false))]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == crc_specs::raw_update(0, bytes@),
))]
pub(super) fn crc32_word(bytes: &[u8; W]) -> u32 {
    // Borrowing the table avoids copying it into the reduction.
    let table = &CRC32_WORD_TABLE;
    let mut crc = 0u32;
    let mut index = 0;
    #[cfg(verus_keep_ghost)]
    proof! {
        crc_proofs::shift_zero(8 * W as nat);
        assert(bytes@.take(0) == Seq::<u8>::empty());
    }
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant index <= W,
            crc == crc_specs::shift_bits(
                crc_specs::raw_update(0, bytes@.take(index as int)),
                (8 * (W as int - index as int)) as nat),
        decreases W - index,
    ))]
    while index < W {
        #[cfg(verus_keep_ghost)]
        proof! {
            crc_word_proofs::weighted_prefix_step(bytes@, index as int);
            crc_proofs::xor_commutes(crc, table[index as int][bytes[index as int] as int]);
        }
        crc ^= table[index][usize::from(bytes[index])];
        index += 1;
    }
    #[cfg(verus_keep_ghost)]
    proof! { assert(bytes@.take(W as int) == bytes@); }
    crc
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn byte_positions_match_crc32fast() {
        for position in 0..W {
            for byte in [0, 1, 0x80, 0xff] {
                let mut bytes = [0; W];
                bytes[position] = byte;
                let mut reference = crc32fast::Hasher::new_with_initial(u32::MAX);
                reference.update(&bytes);
                assert_eq!(crc32_word(&bytes), !reference.finalize());
            }
        }
    }

    #[test]
    fn seeded_words_match_crc32fast() {
        for bytes in [[0; W], [0xff; W], core::array::from_fn(|i| i as u8)] {
            for start in [0, 1, 0x1234_5678, u32::MAX] {
                for lane in [0, 0x8000_0000, u32::MAX] {
                    let mut reference = crc32fast::Hasher::new_with_initial(!(start ^ lane));
                    reference.update(&bytes);
                    assert_eq!(
                        update_word(usize::from_le_bytes(bytes), start, lane),
                        !reference.finalize()
                    );
                }
            }
        }
    }
}
