use super::{braid_stream, braid_table, byte::crc32_naive_inner, word::W};

#[cfg(verus_keep_ghost)]
use super::word_stream::LITTLE_ENDIAN;
#[cfg(verus_keep_ghost)]
use crate::{crc_generator_proofs, crc_specs, crc_word_stream_specs};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires N >= 1,
        forall|row: int, column: int| 0 <= row < W && 0 <= column < 256 ==>
            table@[row]@[column] == crc_specs::shift_bits(column as u32,
                (8 * (W as int * N as int - row)) as nat),
    ensures result == crc_specs::checksum_update(start,
        (prefix@ + crc_word_stream_specs::words_bytes(words@, W as nat, LITTLE_ENDIAN)) + suffix@),
))]
pub(super) fn update<const N: usize>(
    start: u32,
    prefix: &[u8],
    words: &[usize],
    suffix: &[u8],
    table: &[[u32; 256]; W],
) -> u32 {
    let crc = !start;
    let crc = crc32_naive_inner(prefix, crc);
    let crc = braid_stream::update::<N>(words, crc, table);
    let crc = crc32_naive_inner(suffix, crc);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(prefix@.subrange(0, prefix@.len() as int) =~= prefix@);
        let middle = crc_word_stream_specs::words_bytes(words@, W as nat, LITTLE_ENDIAN);
        crc_generator_proofs::raw_concat(!start, prefix@, middle);
        crc_generator_proofs::raw_concat(!start, prefix@ + middle, suffix@);
    }
    !crc
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == crc_specs::checksum_update(start,
        (prefix@ + crc_word_stream_specs::words_bytes(words@, W as nat, LITTLE_ENDIAN)) + suffix@),
))]
pub(super) fn update_default(start: u32, prefix: &[u8], words: &[usize], suffix: &[u8]) -> u32 {
    update::<{ braid_table::N }>(start, prefix, words, suffix, braid_table::get())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn fragment_boundaries_and_seeds_match_crc32fast() {
        const N: usize = braid_table::N;
        let prefix: Vec<u8> = (0..W + 1).map(|index| (index + 17) as u8).collect();
        let suffix: Vec<u8> = (0..W + 1).map(|index| (255 - index) as u8).collect();
        let words: Vec<usize> = (0..2 * N + 1)
            .map(|index| usize::MAX / (index + 1))
            .collect();
        for count in [0, 1, N - 1, N, N + 1, 2 * N, 2 * N + 1] {
            let words = &words[..count];
            let middle: Vec<u8> = words.iter().flat_map(|word| word.to_ne_bytes()).collect();
            for first in 0..=prefix.len() {
                for last in 0..=suffix.len() {
                    for seed in [0u32, 0x1234_5678, u32::MAX] {
                        let mut reference = crc32fast::Hasher::new_with_initial(seed);
                        reference.update(&prefix[..first]);
                        reference.update(&middle);
                        reference.update(&suffix[..last]);
                        assert_eq!(
                            update_default(seed, &prefix[..first], words, &suffix[..last]),
                            reference.finalize(),
                            "prefix={first}, words={count}, suffix={last}, seed={seed}",
                        );
                    }
                }
            }
        }
    }
}
