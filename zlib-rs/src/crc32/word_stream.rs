use super::word::update_word;
#[cfg(any(test, verus_keep_ghost))]
use super::word::W;

#[cfg(verus_keep_ghost)]
use crate::{crc_proofs, crc_specs, crc_word_specs, crc_word_stream_proofs, crc_word_stream_specs};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg(verus_keep_ghost)]
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(super) const LITTLE_ENDIAN: bool = cfg!(target_endian = "little");

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures crc_word_specs::little_endian(result as u64, W as nat)
        == crc_word_stream_specs::native_bytes(word, W as nat, LITTLE_ENDIAN),
))]
pub(super) fn native_to_little(word: usize) -> usize {
    #[cfg(target_endian = "little")]
    {
        word
    }
    #[cfg(target_endian = "big")]
    {
        word.to_le()
    }
}

#[cfg_attr(verus_keep_ghost, verifier::loop_isolation(false))]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == crc_specs::raw_update(start,
            crc_word_stream_specs::words_bytes(words@, W as nat, LITTLE_ENDIAN))
        ^ crc_word_stream_specs::lane_terms(per_word_crcs@, words@.len(), W as nat, 0),
))]
pub(super) fn crc32_words_inner(words: &[usize], start: u32, per_word_crcs: &[u32]) -> u32 {
    let mut crc = start;
    let mut index = 0;
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(words@.take(0) == Seq::<usize>::empty());
        crc_proofs::bit_identities(start);
    }
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant index <= words.len(),
            crc == crc_specs::raw_update(start,
                    crc_word_stream_specs::words_bytes(words@.take(index as int),
                        W as nat, LITTLE_ENDIAN))
                ^ crc_word_stream_specs::lane_terms(per_word_crcs@, index as nat, W as nat, 0),
        decreases words.len() - index,
    ))]
    while index < words.len() {
        let lane = if index < per_word_crcs.len() {
            per_word_crcs[index]
        } else {
            0
        };
        let word = native_to_little(words[index]);
        #[cfg(verus_keep_ghost)]
        proof! {
            crc_word_stream_proofs::word_step(
                words@, per_word_crcs@, start, W as nat, LITTLE_ENDIAN, index as int);
        }
        crc = update_word(word, crc, lane);
        index += 1;
    }
    #[cfg(verus_keep_ghost)]
    proof! { assert(words@.take(words.len() as int) == words@); }
    crc
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn lane_boundaries_match_crc32fast() {
        let words = [usize::MAX, usize::MAX / 257, 0x89ab_cdef];
        let bytes: Vec<u8> = words.iter().flat_map(|word| word.to_ne_bytes()).collect();
        let raw = |seed: u32, input: &[u8]| {
            let mut reference = crc32fast::Hasher::new_with_initial(!seed);
            reference.update(input);
            !reference.finalize()
        };
        for start in [0, 0x1234_5678, u32::MAX] {
            assert_eq!(crc32_words_inner(&[], start, &[u32::MAX]), start);
            assert_eq!(crc32_words_inner(&words, start, &[]), raw(start, &bytes));
            for lane in [0, 0x8000_0000, u32::MAX] {
                let expected = raw(start ^ lane, &bytes);
                assert_eq!(crc32_words_inner(&words, start, &[lane]), expected);
                assert_eq!(
                    crc32_words_inner(&words, start, &[lane, 0, 0, 0xdead_beef]),
                    expected
                );
                let prefix = raw(start, &bytes[..2 * W]);
                assert_eq!(
                    crc32_words_inner(&words, start, &[0, 0, lane]),
                    raw(prefix ^ lane, &bytes[2 * W..])
                );
            }
        }
    }
}
