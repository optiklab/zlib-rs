// Several implementations of CRC-32:
// * A naive byte-granularity approach
// * A word-sized approach that processes a usize word at a time
// * A "braid" implementation that processes a block of N words
//   at a time, based on the algorithm in section 4.11 from
//   https://github.com/zlib-ng/zlib-ng/blob/develop/doc/crc-doc.1.0.pdf.

#[cfg(test)]
use super::byte::crc32_naive_inner;
pub(crate) use super::byte::get_crc_table;
use super::word::W;
#[cfg(test)]
use super::word_stream::crc32_words_inner;

// The logic assumes that W >= sizeof(u32).
// In Rust, this is generally true.
const _: () = assert!(W >= core::mem::size_of::<u32>());

pub(super) fn crc32_braid(start: u32, data: &[u8]) -> u32 {
    // Get a word-aligned sub-slice of the input data
    // SAFETY: it is safe to transmute a slice of u8 into a usize.
    let (prefix, words, suffix) = unsafe { data.align_to::<usize>() };
    super::braid_fragments::update_default(start, prefix, words, suffix)
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::crc32::braid_step::step as braid_core;
    use crate::crc32::tables::build_crc32_table;

    struct Crc32BraidTable<const N: usize>;

    impl<const N: usize> Crc32BraidTable<N> {
        const TABLE: [[u32; 256]; W] = build_crc32_table::<256, W, N>();
    }

    fn crc32_braid<const N: usize>(start: u32, data: &[u8]) -> u32 {
        // SAFETY: every usize bit pattern is valid; align_to supplies alignment.
        let (prefix, words, suffix) = unsafe { data.align_to::<usize>() };
        crate::crc32::braid_fragments::update::<N>(
            start,
            prefix,
            words,
            suffix,
            &Crc32BraidTable::<N>::TABLE,
        )
    }

    fn crc32_naive(data: &[u8], start: u32) -> u32 {
        let crc = !start;
        let crc = crc32_naive_inner(data, crc);
        !crc
    }

    fn crc32_words(data: &[u8], start: u32) -> u32 {
        // Get a word-aligned sub-slice of the input data
        let (prefix, words, suffix) = unsafe { data.align_to::<usize>() };
        let crc = !start;
        let crc = crc32_naive_inner(prefix, crc);
        let crc = crc32_words_inner(words, crc, &[]);
        let crc = crc32_naive_inner(suffix, crc);
        !crc
    }

    #[test]
    fn braid_row_matches_crc32fast() {
        use crate::crc32::braid_table::{get, N};

        let words: [usize; N] = core::array::from_fn(|lane| usize::MAX / (lane + 1));
        let initial: [u32; N] =
            core::array::from_fn(|lane| 0x1234_5678u32.rotate_left((lane * 7) as u32));
        for row in 0..W {
            let mut buffer = words;
            let mut crcs = initial;
            braid_core(&mut crcs, &mut buffer, row, get());
            for lane in 0..N {
                let mut bytes = [0; W * N];
                bytes[0] = words[lane] as u8;
                let mut reference = crc32fast::Hasher::new_with_initial(u32::MAX);
                reference.update(&bytes[..W * N - row]);
                assert_eq!(crcs[lane], initial[lane] ^ !reference.finalize());
                assert_eq!(buffer[lane], words[lane] >> 8);
            }
        }
    }

    #[test]
    fn braid_block_matches_crc32fast() {
        use crate::crc32::braid_table::{get, N};

        let words: [usize; N + 2] = core::array::from_fn(|index| usize::MAX / (index + 1));
        for seed in [0u32, 0x1234_5678, u32::MAX] {
            let initial: [u32; N] =
                core::array::from_fn(|lane| seed.rotate_left((lane * 7) as u32));
            let mut crcs = initial;
            crate::crc32::braid_block::update(&mut crcs, &words, 1, get());
            for lane in 0..N {
                let mut reference = crc32fast::Hasher::new_with_initial(!initial[lane]);
                reference.update(&words[lane + 1].to_ne_bytes());
                reference.update(&[0; W * (N - 1)]);
                assert_eq!(crcs[lane], !reference.finalize());
            }
        }
    }

    #[test]
    fn typed_word_blocks_match_crc32fast() {
        fn check<const N: usize>() {
            let words: Vec<usize> = (0..5 * N + 2)
                .map(|index| usize::MAX / (index + 1))
                .collect();
            for length in 0..=words.len() {
                let input = &words[..length];
                let bytes: Vec<u8> = input.iter().flat_map(|word| word.to_ne_bytes()).collect();
                for seed in [0u32, 0x1234_5678, u32::MAX] {
                    let mut reference = crc32fast::Hasher::new_with_initial(!seed);
                    reference.update(&bytes);
                    assert_eq!(
                        crate::crc32::braid_stream::update::<N>(
                            input,
                            seed,
                            &Crc32BraidTable::<N>::TABLE,
                        ),
                        !reference.finalize(),
                        "lanes={N}, words={length}, seed={seed}",
                    );
                }
            }
        }
        check::<1>();
        check::<4>();
        check::<5>();
        check::<6>();
    }

    #[test]
    fn empty_is_identity() {
        assert_eq!(crc32_naive(&[], 32), 32);
    }

    #[test]
    fn words_endianness() {
        let v = [0, 0, 0, 0, 0, 16, 0, 1];
        let start = 1534327806;

        let mut h = crc32fast::Hasher::new_with_initial(start);
        h.update(&v[..]);
        assert_eq!(crc32_words(&v[..], start), h.finalize());
    }

    #[test]
    fn crc32_naive_inner_endianness_and_alignment() {
        assert_eq!(crc32_naive_inner(&[0, 1], 0), 1996959894);

        let v: Vec<_> = (0..1024).map(|i| i as u8).collect();
        let start = 0;

        // test alignment
        for i in 0..8 {
            let mut h = crc32fast::Hasher::new_with_initial(start);
            h.update(&v[i..]);
            assert_eq!(crc32_braid::<5>(start, &v[i..]), h.finalize());
        }
    }

    quickcheck::quickcheck! {
        fn naive_is_crc32fast(v: Vec<u8>, start: u32) -> bool {
            let mut h = crc32fast::Hasher::new_with_initial(start);
            h.update(&v[..]);
            crc32_naive(&v[..], start) == h.finalize()
        }

        fn words_is_crc32fast(v: Vec<u8>, start: u32) -> bool {
            let mut h = crc32fast::Hasher::new_with_initial(start);
            h.update(&v[..]);
            crc32_words(&v[..], start) == h.finalize()
        }

        #[cfg_attr(miri, ignore)]
        fn braid_4_is_crc32fast(v: Vec<u8>, start: u32) -> bool {
            let mut h = crc32fast::Hasher::new_with_initial(start);
            h.update(&v[..]);
            crc32_braid::<4>(start, &v[..]) == h.finalize()
        }

        #[cfg_attr(miri, ignore)]
        fn braid_5_is_crc32fast(v: Vec<u8>, start: u32) -> bool {
            let mut h = crc32fast::Hasher::new_with_initial(start);
            h.update(&v[..]);
            crc32_braid::<5>(start, &v[..]) == h.finalize()
        }

        #[cfg_attr(miri, ignore)]
        fn braid_6_is_crc32fast(v: Vec<u8>, start: u32) -> bool {
            let mut h = crc32fast::Hasher::new_with_initial(start);
            h.update(&v[..]);
            crc32_braid::<6>(start, &v[..]) == h.finalize()
        }
    }
}
