#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg(test)]
const MAX_COMPARE_SIZE: usize = 256;

#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires src0.len() >= 256, src1.len() >= 256,
    ensures result <= 256,
        crate::encoder_match_prefix_specs::longest(src0@.take(256), src1@.take(256), result as nat),
))]
pub(crate) fn compare256_slice(src0: &[u8], src1: &[u8]) -> usize {
    #[cfg(target_arch = "x86")]
    {
        super::match_prefix::compare(&src0[..256], &src1[..256])
    }
    #[cfg(not(target_arch = "x86"))]
    {
        let src0 = first_chunk::<_, 256>(src0).unwrap();
        let src1 = first_chunk::<_, 256>(src1).unwrap();

        compare256(src0, src1)
    }
}

/// On aarch64, we compare 64 bytes to start, whereas on other targets, it's
/// 16 (WASM, LoongArch, x86_64 with AVX512) or 32 (x86_64 with AVX2), which
/// makes the optimization here redundant or not worth it.
#[cfg(not(target_arch = "aarch64"))]
pub(crate) use compare256_slice as compare256_quick_slice;

/// `compare256_slice` optimized for `deflate_quick`, which finds many short matches.
#[cfg(target_arch = "aarch64")]
#[inline]
pub fn compare256_quick_slice(src0: &[u8], src1: &[u8]) -> usize {
    let src0 = first_chunk::<_, 256>(src0).unwrap();
    let src1 = first_chunk::<_, 256>(src1).unwrap();

    // `neon::compare256` only returns after comparing 64 bytes, so check the first 16 here.
    let a = u128::from_ne_bytes(*first_chunk(src0).unwrap());
    let b = u128::from_ne_bytes(*first_chunk(src1).unwrap());

    let diff = a ^ b;
    if diff != 0 {
        return (diff.trailing_zeros() / 8) as usize;
    }

    compare256(src0, src1)
}

#[cfg(not(target_arch = "x86"))]
fn compare256(src0: &[u8; 256], src1: &[u8; 256]) -> usize {
    #[cfg(feature = "avx512")]
    #[cfg(target_arch = "x86_64")]
    if cfg!(target_feature = "avx512vl") && cfg!(target_feature = "avx512bw") {
        return unsafe { avx512::compare256(src0, src1) };
    }

    #[cfg(target_arch = "x86_64")]
    if crate::cpu_features::is_enabled_avx2_and_bmi2() {
        return unsafe { avx2::compare256(src0, src1) };
    }

    #[cfg(target_arch = "aarch64")]
    if crate::cpu_features::is_enabled_neon() {
        return unsafe { neon::compare256(src0, src1) };
    }

    #[cfg(all(target_arch = "loongarch64", feature = "lsx"))]
    if crate::cpu_features::is_enabled_lsx() {
        return unsafe { lsx::compare256(src0, src1) };
    }

    #[cfg(all(target_arch = "powerpc64", feature = "altivec"))]
    if crate::cpu_features::is_enabled_power9_vector() {
        return unsafe { power9::compare256(src0, src1) };
    }

    #[cfg(target_arch = "wasm32")]
    if crate::cpu_features::is_enabled_simd128() {
        return wasm32::compare256(src0, src1);
    }

    rust::compare256(src0, src1)
}

#[cfg(test)]
pub fn compare256_rle_slice(byte: u8, src: &[u8]) -> usize {
    rust::compare256_rle(byte, src)
}

#[inline]
#[cfg(not(target_arch = "x86"))]
pub const fn first_chunk<T, const N: usize>(slice: &[T]) -> Option<&[T; N]> {
    if slice.len() < N {
        None
    } else {
        // SAFETY: We explicitly check for the correct number of elements,
        //   and do not let the reference outlive the slice.
        Some(unsafe { &*(slice.as_ptr() as *const [T; N]) })
    }
}

mod rust {

    #[cfg(any(test, not(target_arch = "x86")))]
    pub fn compare256(src0: &[u8; 256], src1: &[u8; 256]) -> usize {
        crate::deflate::match_prefix::compare(src0, src1)
    }

    // run-length encoding
    #[cfg(test)]
    pub fn compare256_rle(byte: u8, src: &[u8]) -> usize {
        assert!(src.len() >= 256, "too short {}", src.len());

        crate::deflate::match_prefix::rle(byte, &src[..256])
    }

    #[test]
    fn test_compare256_slice_prefix_and_suffix() {
        let left = [b'a'; 258];
        let mut right = left;
        right[257] = b'b';
        assert_eq!(super::compare256_slice(&left[1..], &right[1..]), 256);
        for (index, expected) in [(256, 255), (2, 1), (1, 0)] {
            right[index] = b'b';
            assert_eq!(super::compare256_slice(&left[1..], &right[1..]), expected);
        }
    }

    #[test]
    fn test_compare256_slice_rejects_short_inputs() {
        for length in [0, 255] {
            assert!(std::panic::catch_unwind(|| {
                super::compare256_slice(&[0; 256][..length], &[0; 256])
            })
            .is_err());
            assert!(std::panic::catch_unwind(|| {
                super::compare256_slice(&[0; 256], &[0; 256][..length])
            })
            .is_err());
        }
    }

    #[test]
    fn test_zero_word_prefix() {
        assert_eq!(crate::deflate::match_prefix::zero_bytes(0), 8);
        for bit in 0..64 {
            assert_eq!(
                crate::deflate::match_prefix::zero_bytes(1u64 << bit),
                bit / 8
            );
            assert_eq!(
                crate::deflate::match_prefix::zero_bytes(u64::MAX << bit),
                bit / 8
            );
        }
    }

    #[test]
    fn test_xor_word_matching_prefix() {
        for left in [0u64, u64::MAX, 0x0123_4567_89ab_cdef, 0x8080_0101_ff00_55aa] {
            for bit in 0..=64 {
                let difference = if bit == 64 { 0 } else { u64::MAX << bit };
                let right = left ^ difference;
                let expected = left
                    .to_le_bytes()
                    .iter()
                    .zip(right.to_le_bytes().iter())
                    .take_while(|(a, b)| a == b)
                    .count();
                assert_eq!(
                    crate::deflate::match_prefix::zero_bytes(left ^ right),
                    expected
                );
                assert_eq!(
                    crate::deflate::match_prefix::zero_bytes(right ^ left),
                    expected
                );
            }
        }
    }

    #[test]
    fn test_xor_word_reconstructs_overlapping_history() {
        let position = 32;
        for distance in [1, 2, 7, 8, 32] {
            for mismatch in 0..=8 {
                let mut input: Vec<u8> = (0..position + 8)
                    .map(|index| (index % distance) as u8)
                    .collect();
                if mismatch < 8 {
                    input[position + mismatch] ^= 0x80;
                }
                let left = u64::from_le_bytes(input[position..position + 8].try_into().unwrap());
                let right = u64::from_le_bytes(
                    input[position - distance..position - distance + 8]
                        .try_into()
                        .unwrap(),
                );
                let count = crate::deflate::match_prefix::zero_bytes(left ^ right);
                assert_eq!(count, mismatch);
                let mut decoded = input[..position].to_vec();
                for _ in 0..count {
                    decoded.push(decoded[decoded.len() - distance]);
                }
                assert_eq!(decoded, input[..position + count]);
            }
        }
    }

    #[test]
    fn test_compare256() {
        let str1 = [b'a'; super::MAX_COMPARE_SIZE];
        let mut str2 = [b'a'; super::MAX_COMPARE_SIZE];

        assert_eq!(compare256(&str1, &str2), super::MAX_COMPARE_SIZE);
        for i in 0..str1.len() {
            str2[i] = 0;

            let match_len = compare256(&str1, &str2);
            assert_eq!(match_len, i);
            assert_eq!(super::compare256_quick_slice(&str1, &str2), i);
            assert_eq!(compare256(&str2, &str1), i);

            str2[i] = b'a';
        }
    }

    #[test]
    fn test_compare256_reconstructs_overlapping_history() {
        let position = 512;
        for distance in [1, 2, 7, 32, 256, 512] {
            for mismatch in [0, 1, 7, 255, 256] {
                let mut input: Vec<u8> = (0..position + 256)
                    .map(|index| (index % distance) as u8)
                    .collect();
                if mismatch < 256 {
                    input[position + mismatch] ^= 0x80;
                }
                let left: &[u8; 256] = input[position..position + 256].try_into().unwrap();
                let right: &[u8; 256] = input[position - distance..position - distance + 256]
                    .try_into()
                    .unwrap();
                let count = compare256(left, right);
                assert_eq!(count, mismatch);
                let mut decoded = input[..position].to_vec();
                for _ in 0..count {
                    decoded.push(decoded[decoded.len() - distance]);
                }
                assert_eq!(decoded, input[..position + count]);
            }
        }
    }

    #[test]
    fn test_word8_matches_standard_little_endian() {
        for value in [0u64, u64::MAX, 0x0123_4567_89ab_cdef, 0x8080_0101_ff00_55aa] {
            for shift in 0..64 {
                let bytes = value.rotate_left(shift).to_le_bytes();
                assert_eq!(
                    crate::deflate::match_prefix::word8(&bytes),
                    u64::from_le_bytes(bytes)
                );
            }
        }
    }

    #[test]
    fn test_owned_window_word8_offsets() {
        for window_bits in 8..=15 {
            let capacity = 2 * (1usize << window_bits);
            let mut bytes: Vec<u8> = (0..capacity)
                .map(|index| (index.wrapping_mul(73) ^ (index >> 8)) as u8)
                .collect();
            let window = unsafe {
                crate::deflate::window::Window::from_raw_parts(bytes.as_mut_ptr(), window_bits)
            };
            for offset in [0, 1, 7, 8, 255, capacity - 8] {
                let expected = u64::from_le_bytes(bytes[offset..offset + 8].try_into().unwrap());
                assert_eq!(unsafe { window.read_word8(offset) }, expected);
                for mismatch in 0..=8 {
                    let mut scan: [u8; 8] = bytes[offset..offset + 8].try_into().unwrap();
                    if mismatch < 8 {
                        scan[mismatch] ^= 1;
                    }
                    let expected = if mismatch == 8 { None } else { Some(mismatch) };
                    assert_eq!(
                        unsafe { window.match_prefix8(u64::from_le_bytes(scan), offset) },
                        expected
                    );
                }
            }
            for (offset, len) in [
                (0, 0),
                (capacity, 0),
                (0, capacity),
                (1, 256),
                (capacity - 256, 256),
            ] {
                assert_eq!(
                    unsafe { window.read_range(offset, len) },
                    &bytes[offset..offset + len]
                );
            }
        }
    }

    #[test]
    fn test_match_chain_limits_and_exhaustion() {
        let prev = [3, 2, 1, 0];
        for (mut current, mut chain, expected_current, expected_chain, continues) in [
            (u16::MAX, 2, 0, 1, false),
            (6, 0, 1, u16::MAX, true),
            (u16::MAX, 1, u16::MAX, 0, false),
        ] {
            assert_eq!(
                crate::deflate::match_prefix::next_chain(&prev, 3, &mut current, &mut chain, 0,),
                continues
            );
            assert_eq!((current, chain), (expected_current, expected_chain));
        }
    }

    #[test]
    fn test_owned_prefix_chain_search() {
        let mut bytes = [0; 512];
        bytes[3] = 1;
        let window =
            unsafe { crate::deflate::window::Window::from_raw_parts(bytes.as_mut_ptr(), 8) };
        let mut prev = [0; 256];
        prev[0] = 500;
        prev[2] = 1;
        prev[3] = 2;
        prev[17] = 500;
        for (mut chain, expected, expected_current, expected_chain) in
            [(4, Some(2), 1, 2), (3, Some(2), 1, 1), (2, None, 2, 0)]
        {
            let mut current = 3;
            assert_eq!(
                unsafe { window.find_prefix(&prev, 253, 1, 0, &mut current, &mut chain, 0) },
                expected
            );
            assert_eq!((current, chain), (expected_current, expected_chain));
        }
        let mut cyclic = prev;
        cyclic[3] = 3;
        let mut current = 3;
        let mut chain = 0;
        assert_eq!(
            unsafe { window.find_prefix(&cyclic, 253, 1, 0, &mut current, &mut chain, 0) },
            None
        );
        assert_eq!((current, chain), (3, 0));
        for (initial, match_offset, limit) in [(4, 0, 0), (4, 0, 4), (4, 0, 5), (5, 1, 1)] {
            let mut current = initial;
            let mut chain = 7;
            assert_eq!(
                unsafe {
                    window.find_prefix(&prev, 253, 1, match_offset, &mut current, &mut chain, limit)
                },
                Some(0)
            );
            assert_eq!((current, chain), (initial, 7));
        }
    }

    #[test]
    fn test_owned_probe_chain_search() {
        let mut bytes = [0; 512];
        bytes[3] = 1;
        let window =
            unsafe { crate::deflate::window::Window::from_raw_parts(bytes.as_mut_ptr(), 8) };
        let mut prev = [0; 256];
        prev[0] = 500;
        prev[2] = 1;
        prev[3] = 2;
        prev[17] = 500;
        for (mut chain, expected_current, expected_chain) in [(3, 1, 0), (4, 0, 1)] {
            let mut current = 3;
            assert!(!unsafe { window.find_probe(&prev, 253, 251, 0, &mut current, &mut chain, 0) });
            assert_eq!((current, chain), (expected_current, expected_chain));
        }
        let mut current = 3;
        let mut chain = 0;
        let mut cyclic = prev;
        cyclic[3] = 3;
        assert!(!unsafe { window.find_probe(&cyclic, 253, 251, 0, &mut current, &mut chain, 0) });
        assert_eq!((current, chain), (3, 0));

        for (initial, match_offset, limit) in [(4, 0, 0), (4, 0, 4), (4, 0, 5), (5, 1, 1)] {
            let mut current = initial;
            let mut chain = 7;
            assert!(unsafe {
                window.find_probe(
                    &prev,
                    253,
                    251,
                    match_offset,
                    &mut current,
                    &mut chain,
                    limit,
                )
            });
            assert_eq!((current, chain), (initial, 7));
        }
    }

    #[cfg(target_arch = "x86")]
    #[test]
    fn test_owned_match_length() {
        for distance in [1, 7, 254] {
            for mismatch in [2, 7, 8, 255, 257, 258] {
                let mut bytes = [0; 512];
                let scan = 254;
                let candidate = scan - distance;
                if mismatch < 258 {
                    bytes[scan + mismatch] = 1;
                }
                let window = unsafe {
                    crate::deflate::window::Window::from_raw_parts(bytes.as_mut_ptr(), 8)
                };
                assert_eq!(unsafe { window.match_length(scan, candidate) }, mismatch);
                assert_eq!(unsafe { window.match_length(scan, scan) }, 258);
            }
        }
    }

    #[test]
    fn test_owned_window_end_probe() {
        for start_mismatch in [false, true] {
            for end_mismatch in [false, true] {
                let mut bytes = [0; 512];
                if start_mismatch {
                    bytes[0] = 1;
                }
                if end_mismatch {
                    bytes[251] = 1;
                }
                let window = unsafe {
                    crate::deflate::window::Window::from_raw_parts(bytes.as_mut_ptr(), 8)
                };
                assert_eq!(
                    unsafe { window.probe_matches(253, 0, 251) },
                    !start_mismatch && !end_mismatch
                );
                assert!(unsafe { window.probe_matches(253, 253, 251) });
            }
        }
    }

    #[test]
    #[should_panic(expected = "too short 255")]
    fn test_compare256_rle_rejects_short_input() {
        compare256_rle(0, &[0; 255]);
    }

    #[test]
    fn test_compare256_rle_reconstructs_distance_one_history() {
        let position = 16;
        for byte in [0, 1, 128, 255] {
            for mismatch in [0, 1, 7, 8, 31, 255, 256] {
                let mut input = vec![byte; position + 256];
                for (index, value) in input[..position - 1].iter_mut().enumerate() {
                    *value = index as u8;
                }
                if mismatch < 256 {
                    input[position + mismatch] ^= 0x80;
                }
                let count = compare256_rle(byte, &input[position..]);
                assert_eq!(count, mismatch);
                let mut decoded = input[..position].to_vec();
                for _ in 0..count {
                    decoded.push(decoded[decoded.len() - 1]);
                }
                assert_eq!(decoded, input[..position + count]);
            }
        }
    }

    #[test]
    fn test_rle_finish_reconstructs_checked_prefix_and_clipped_tail() {
        let position = 16;
        for byte in [0, 0x55, 0xff] {
            for mismatch in 0..=256 {
                let mut input = vec![byte; position + 258];
                if mismatch < 256 {
                    input[position + 2 + mismatch] ^= 0x80;
                }
                let tail = compare256_rle(byte, &input[position + 2..]);
                let prefix = input[position..].iter().take_while(|&&b| b == byte).count();
                for lookahead in [0, 1, 2, 3, 7, 8, 257, 258, 259, usize::MAX] {
                    let length = crate::deflate::match_prefix::rle_finish(tail, lookahead);
                    assert_eq!(
                        crate::deflate::match_prefix::rle_probe(
                            &input[position - 1..],
                            lookahead,
                            2,
                        ),
                        length
                    );
                    assert_eq!(length, prefix.min(lookahead));
                    let mut decoded = input[..position].to_vec();
                    for _ in 0..length {
                        decoded.push(decoded[decoded.len() - 1]);
                    }
                    assert_eq!(decoded, input[..position + length]);
                }
            }
        }
    }

    #[test]
    fn test_rle_probe_reconstructs_short_input_with_padding() {
        let position = 16;
        for byte in [0u8, 0x55, 0xff] {
            for lookahead in 0..=260 {
                let mut input = vec![byte; position + lookahead];
                for (index, value) in input[..position - 1].iter_mut().enumerate() {
                    *value = index as u8;
                }
                for padding in [byte, byte ^ 0x80] {
                    let mut scan = [padding; 259];
                    let readable = lookahead.min(258);
                    scan[..=readable].copy_from_slice(&input[position - 1..position + readable]);
                    let length = crate::deflate::match_prefix::rle_probe(&scan, lookahead, 2);
                    let mut window = vec![padding; position + 258 + 7];
                    window[..position + readable].copy_from_slice(&input[..position + readable]);
                    assert_eq!(
                        crate::deflate::match_prefix::rle_window_probe(
                            &window, position, lookahead, 2,
                        ),
                        length
                    );
                    if length >= 3 {
                        assert_eq!(length, readable);
                        let mut decoded = input[..position].to_vec();
                        for _ in 0..length {
                            decoded.push(decoded[decoded.len() - 1]);
                        }
                        assert_eq!(decoded, input[..position + length]);
                    } else if lookahead >= 3 {
                        panic!("available repeated input must produce a match");
                    }
                }
            }
        }
    }

    #[test]
    fn test_rle_probe_reconstructs_after_window_slide() {
        let wsize = 512;
        let position = 16;
        for lookahead in 0..=261 {
            for spare in 0..=2 {
                let start = 2 * wsize - lookahead - spare;
                let mut input = vec![0x55; position + lookahead];
                for (index, byte) in input[..position - 1].iter_mut().enumerate() {
                    *byte = index as u8;
                }
                let mut window = vec![0x80; 2 * wsize + 7];
                window[start - 1..start + lookahead].copy_from_slice(&input[position - 1..]);
                let before = window.clone();
                let mut cursor = start;
                let mut match_start = (start - 1) as u16;
                let mut prev_length = 258;
                let mut block_start = 0;
                let mut insert = usize::MAX;
                let mut more = crate::deflate::window_slide::space(2 * wsize, lookahead, cursor);
                assert_eq!(more, spare);
                if crate::deflate::window_slide::needed(cursor, wsize) {
                    crate::deflate::window_slide::shift(
                        &mut window,
                        wsize,
                        &mut match_start,
                        &mut prev_length,
                        &mut cursor,
                        &mut block_start,
                        &mut insert,
                    );
                    assert_eq!(&window[..wsize], &before[wsize..2 * wsize]);
                    assert_eq!(&window[wsize..], &before[wsize..]);
                    crate::deflate::window_slide::reclaim(&mut more, wsize);
                } else {
                    assert_eq!(window, before);
                    assert_eq!(cursor, start);
                }
                assert!(!crate::deflate::window_slide::needed(cursor, wsize));
                assert!(cursor + crate::deflate::MIN_LOOKAHEAD <= 2 * wsize);
                assert_eq!(more + lookahead + cursor, 2 * wsize);
                assert!(more >= 2);
                let length =
                    crate::deflate::match_prefix::rle_window_probe(&window, cursor, lookahead, 2);
                if lookahead >= 3 {
                    assert_eq!(length, lookahead.min(258));
                    let mut decoded = input[..position].to_vec();
                    for _ in 0..length {
                        decoded.push(decoded[decoded.len() - 1]);
                    }
                    assert_eq!(decoded, input[..position + length]);
                } else {
                    assert!(length < 3);
                }
            }
        }
    }

    #[test]
    fn test_window_read_preserves_capacity_and_progress() {
        for lookahead in [0, 1, 2, 258, 261] {
            for free in [0, 1, 2, 261, 512, 32768] {
                for supplied in [0, 1, 2, 261, 32768, u32::MAX] {
                    let start = 17;
                    let size = start + lookahead + free;
                    let mut available = supplied;
                    let count = crate::deflate::window_read::take(&mut available, free);
                    assert_eq!(count, (supplied as usize).min(free));
                    assert_eq!(available as usize + count, supplied as usize);
                    let mut after = lookahead;
                    crate::deflate::window_read::extend(&mut after, count);
                    assert_eq!(start + after + (free - count), size);
                    if supplied > 0 && free > 0 {
                        assert!(available < supplied);
                        assert!(after > lookahead);
                    } else {
                        assert_eq!(available, supplied);
                        assert_eq!(after, lookahead);
                    }
                }
            }
        }
        let mut available = u32::MAX;
        let count = crate::deflate::window_read::take(&mut available, usize::MAX);
        assert_eq!(count, u32::MAX as usize);
        assert_eq!(available, 0);
        let mut lookahead = usize::MAX - count;
        crate::deflate::window_read::extend(&mut lookahead, count);
        assert_eq!(lookahead, usize::MAX);
    }

    #[test]
    fn test_rle_consumption_preserves_remaining_input() {
        for start in [0, 1, 17] {
            for size in [1, 2, 3, 257, 258, 259, 261, 512] {
                let mut input = vec![0x51; size];
                input[size - 1] = 0x52;
                let mut window = vec![0x80; start + size + 258];
                window[start..start + size].copy_from_slice(&input);
                let mut cursor = start;
                let mut remaining = size;
                let mut decoded = Vec::new();
                let mut prior = 0;
                while remaining > 0 {
                    let length = crate::deflate::rle_token::discover(
                        &window,
                        window.len(),
                        cursor,
                        remaining,
                        prior,
                    );
                    assert_eq!(
                        length >= 3,
                        cursor > 0
                            && remaining >= 3
                            && window[cursor - 1..cursor + 3]
                                .windows(2)
                                .all(|pair| pair[0] == pair[1])
                    );
                    let count = if length >= 3 {
                        let (distance, offset) = crate::deflate::rle_token::matched(length);
                        for _ in 0..offset + 3 {
                            decoded.push(decoded[decoded.len() - distance]);
                        }
                        length
                    } else {
                        decoded.push(crate::deflate::rle_token::literal(&window, cursor));
                        1
                    };
                    crate::deflate::window_cursor::consume(&mut remaining, &mut cursor, count);
                    prior = if length >= 3 { 0 } else { length };
                    assert_eq!(decoded, input[..cursor - start]);
                    assert_eq!(
                        &window[cursor..cursor + remaining],
                        &input[cursor - start..]
                    );
                    assert_eq!(window[cursor - 1], input[cursor - start - 1]);
                }
                assert_eq!(decoded, input);
            }
        }
        let mut start = usize::MAX - 258;
        let mut remaining = 258;
        crate::deflate::window_cursor::consume(&mut remaining, &mut start, 258);
        assert_eq!((remaining, start), (0, usize::MAX));
        crate::deflate::window_cursor::consume(&mut remaining, &mut start, 0);
        assert_eq!((remaining, start), (0, usize::MAX));
    }

    #[test]
    fn test_slide_then_consume_preserves_full_input() {
        for wsize in [512, 32768] {
            for size in [0, 1, 258, 259, wsize - 1] {
                let position = 17;
                let mut input = vec![0x51; position + size];
                if size > 0 {
                    input[position + size - 1] = 0x52;
                }
                let mut window = vec![0x80; 2 * wsize];
                let mut cursor = wsize + 1;
                window[cursor - 1..cursor + size].copy_from_slice(&input[position - 1..]);
                let mut match_start = wsize as u16;
                let mut prev_length = 258;
                let mut block_start = 0;
                let mut insert = 0;
                crate::deflate::window_slide::shift(
                    &mut window,
                    wsize,
                    &mut match_start,
                    &mut prev_length,
                    &mut cursor,
                    &mut block_start,
                    &mut insert,
                );
                let mut remaining = size;
                let mut decoded = input[..position].to_vec();
                let mut prior = 0;
                assert_eq!(
                    &window[cursor - 1..cursor + remaining],
                    &input[position - 1..]
                );
                while remaining > 0 {
                    let length = crate::deflate::rle_token::discover(
                        &window,
                        window.len(),
                        cursor,
                        remaining,
                        prior,
                    );
                    let count = if length >= 3 {
                        let (distance, offset) = crate::deflate::rle_token::matched(length);
                        for _ in 0..offset + 3 {
                            decoded.push(decoded[decoded.len() - distance]);
                        }
                        length
                    } else {
                        decoded.push(crate::deflate::rle_token::literal(&window, cursor));
                        1
                    };
                    crate::deflate::window_cursor::consume(&mut remaining, &mut cursor, count);
                    prior = if length >= 3 { 0 } else { length };
                    assert_eq!(decoded, input[..decoded.len()]);
                    assert_eq!(
                        &window[cursor - 1..cursor + remaining],
                        &input[decoded.len() - 1..]
                    );
                }
                assert_eq!(decoded, input);
            }
        }
    }

    #[test]
    fn test_window_shift_metadata_and_wrapped_block_origin() {
        for wsize in [512, 32768] {
            for start in [wsize + 1, 2 * wsize] {
                for match_pos in [0, wsize as u16 - 1, wsize as u16, u16::MAX] {
                    for block in [isize::MIN, isize::MIN + 511, -1, 0, 512, isize::MAX] {
                        for pending in [0, usize::MAX] {
                            let mut window = vec![0; 2 * wsize];
                            let mut cursor = start;
                            let mut match_start = match_pos;
                            let mut prev_length = 258;
                            let mut block_start = block;
                            let mut insert = pending;
                            crate::deflate::window_slide::shift(
                                &mut window,
                                wsize,
                                &mut match_start,
                                &mut prev_length,
                                &mut cursor,
                                &mut block_start,
                                &mut insert,
                            );
                            assert_eq!(cursor, start - wsize);
                            assert_eq!(match_start, match_pos.saturating_sub(wsize as u16));
                            assert_eq!(
                                prev_length,
                                if match_pos >= wsize as u16 { 258 } else { 0 }
                            );
                            assert_eq!(block_start, block.wrapping_sub_unsigned(wsize));
                            assert_eq!(insert, pending.min(cursor));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn test_rle_probe_preserves_failed_prefix() {
        for mismatch in 0..3 {
            let mut scan = [b'a'; 259];
            scan[mismatch] = b'b';
            for prior in [0, 1, 2, usize::MAX] {
                for lookahead in [0, 1, 258, usize::MAX] {
                    assert_eq!(
                        crate::deflate::match_prefix::rle_probe(&scan, lookahead, prior),
                        prior
                    );
                }
            }
        }
    }

    #[test]
    fn test_compare256_rle() {
        for byte in 0..=u8::MAX {
            let mut string = [byte; super::MAX_COMPARE_SIZE];
            assert_eq!(super::compare256_rle_slice(byte, &string), 256);
            for i in 0..string.len() {
                string[i] ^= 0x80;
                assert_eq!(compare256_rle(byte, &string), i);
                string[i] = byte;
            }
            let mut longer = [byte; 257];
            longer[256] ^= 0x80;
            assert_eq!(compare256_rle(byte, &longer), 256);
        }
    }
}

#[cfg(target_arch = "aarch64")]
mod neon {
    use core::arch::aarch64::{
        uint8x16x4_t, vceqq_u8, vget_lane_u64, vld4q_u8, vreinterpret_u64_u8, vreinterpretq_u16_u8,
        vrev16q_u8, vshrn_n_u16, vsriq_n_u8,
    };

    /// # Safety
    ///
    /// Behavior is undefined if the `neon` target feature is not enabled
    #[target_feature(enable = "neon")]
    pub unsafe fn compare256(src0: &[u8; 256], src1: &[u8; 256]) -> usize {
        type Chunk = uint8x16x4_t;
        let src0 = src0.chunks_exact(core::mem::size_of::<Chunk>());
        let src1 = src1.chunks_exact(core::mem::size_of::<Chunk>());

        let mut len = 0;

        for (a, b) in src0.zip(src1) {
            unsafe {
                // Load 4 vectors *deinterleaved* from the two slices
                // e.g. the first vector contains the 0, 4, 8, ... bytes of the input, the
                // second vector contains the 1, 5, 9, ... bytes of the input, etc.
                let a: Chunk = vld4q_u8(a.as_ptr());
                let b: Chunk = vld4q_u8(b.as_ptr());

                // Compare each vector element-wise, each resulting vector will contain
                // 0xFF for equal bytes, and 0x00 for unequal bytes.
                let cmp0 = vceqq_u8(a.0, b.0);
                let cmp1 = vceqq_u8(a.1, b.1);
                let cmp2 = vceqq_u8(a.2, b.2);
                let cmp3 = vceqq_u8(a.3, b.3);

                // Pack bits from the 4 vectors into a single vector to convert to a 64-bit integer.

                // shift the second vector right by one, insert the top bit from the first vector
                // The top two bits each element of the result are from the first and second vector
                let first_two_bits = vsriq_n_u8::<1>(cmp1, cmp0);

                // shift the fourth vector right by one, insert the top bit from the third vector
                // The top two bits each element of the result are from the third and fourth vector
                let last_two_bits = vsriq_n_u8::<1>(cmp3, cmp2);

                // shift last_two_bits (the top two bits of which are from the third and fourth
                // vector) right by 2, insert the top two bits from first_two_bits (the top two
                // bits of which are from the first and second vector).
                // The top four bits of each element of the result are from the
                // first, second, third, and fourth vector
                let first_four_bits = vsriq_n_u8::<2>(last_two_bits, first_two_bits);

                // duplicate the top 4 bits into the bottom 4 bits of each element.
                let bitmask_vector = vsriq_n_u8::<4>(first_four_bits, first_four_bits);

                // Reinterpret as 16-bit integers, and shift right by 4 bits narrowing:
                // shifting right by 4 bits means the top 4 bits of each 16 bit element contains the
                // low 4 bits of the 0th 8-bit element and the high 4 bits of the 1nth 8-bit
                // element. Narrowing takes the top 8 bits of each (16-bit) element.
                let bitmask_vector = if cfg!(target_endian = "big") {
                    // We interpret this as u16 below; on BE swap the bytes around.
                    vrev16q_u8(bitmask_vector)
                } else {
                    bitmask_vector
                };

                let result_vector = vshrn_n_u16::<4>(vreinterpretq_u16_u8(bitmask_vector));

                // Convert the vector to a 64-bit integer, where each bit represents whether
                // the corresponding byte in the original vectors was equal.
                let bitmask = vget_lane_u64::<0>(vreinterpret_u64_u8(result_vector));

                // We reinterpreted the vector as a 64-bit integer, so endianness matters.
                // We want things to be in little-endian (where the least significant bit is in the
                // first byte), but in big-endian, the first vector element will be the most
                // significant byte, so we need to convert to little-endian.
                let bitmask = bitmask.to_le();
                if bitmask != u64::MAX {
                    // Find the first byte that is not equal, which is the first bit that is not set
                    let match_byte = bitmask.trailing_ones();
                    return len + match_byte as usize;
                }

                len += core::mem::size_of::<Chunk>();
            }
        }

        256
    }

    #[test]
    fn test_compare256() {
        if crate::cpu_features::is_enabled_neon() {
            let str1 = [b'a'; super::MAX_COMPARE_SIZE];
            let mut str2 = [b'a'; super::MAX_COMPARE_SIZE];

            for i in 0..str1.len() {
                str2[i] = 0;

                let match_len = unsafe { compare256(&str1, &str2) };
                assert_eq!(match_len, i);

                str2[i] = b'a';
            }
        }
    }
}

#[cfg(target_arch = "x86_64")]
mod avx2 {
    use core::arch::x86_64::{
        __m256i, _mm256_cmpeq_epi8, _mm256_loadu_si256, _mm256_movemask_epi8,
    };

    /// # Safety
    ///
    /// Behavior is undefined if the `avx` target feature is not enabled
    #[target_feature(enable = "avx2")]
    #[target_feature(enable = "bmi2")]
    #[target_feature(enable = "bmi1")]
    pub unsafe fn compare256(src0: &[u8; 256], src1: &[u8; 256]) -> usize {
        let src0 = src0.chunks_exact(32);
        let src1 = src1.chunks_exact(32);

        let mut len = 0;

        unsafe {
            for (chunk0, chunk1) in src0.zip(src1) {
                let ymm_src0 = _mm256_loadu_si256(chunk0.as_ptr() as *const __m256i);
                let ymm_src1 = _mm256_loadu_si256(chunk1.as_ptr() as *const __m256i);

                // element-wise compare of the 8-bit elements
                let ymm_cmp = _mm256_cmpeq_epi8(ymm_src0, ymm_src1);

                // turn an 32 * 8-bit vector into a 32-bit integer.
                // a bit in the output is one if the corresponding element is non-zero.
                let mask = _mm256_movemask_epi8(ymm_cmp) as u32;

                if mask != 0xFFFFFFFF {
                    let match_byte = mask.trailing_ones();
                    return len + match_byte as usize;
                }

                len += 32;
            }
        }

        256
    }

    #[test]
    fn test_compare256() {
        if crate::cpu_features::is_enabled_avx2_and_bmi2() {
            let str1 = [b'a'; super::MAX_COMPARE_SIZE];
            let mut str2 = [b'a'; super::MAX_COMPARE_SIZE];

            for i in 0..str1.len() {
                str2[i] = 0;

                let match_len = unsafe { compare256(&str1, &str2) };
                assert_eq!(match_len, i);

                str2[i] = b'a';
            }
        }
    }
}

#[cfg(feature = "avx512")]
#[cfg(target_arch = "x86_64")]
mod avx512 {
    use core::arch::x86_64::{
        _mm512_cmpeq_epu8_mask, _mm512_loadu_si512, _mm_cmpeq_epu8_mask, _mm_loadu_si128,
    };

    /// # Safety
    ///
    /// Behavior is undefined if the `avx` target feature is not enabled
    #[target_feature(enable = "avx512vl")]
    #[target_feature(enable = "avx512bw")]
    pub unsafe fn compare256(src0: &[u8; 256], src1: &[u8; 256]) -> usize {
        // First do a 16byte round before increasing to 64bytes, this reduces the
        // penalty for the short matches, and those are usually the most common ones.
        // This requires us to overlap on the last round, giving a small penalty
        // on matches of 192+ bytes (Still faster than AVX2 though).

        unsafe {
            // 16 bytes
            let xmm_src0_0 = _mm_loadu_si128(src0.as_ptr().cast());
            let xmm_src1_0 = _mm_loadu_si128(src1.as_ptr().cast());
            let mask_0 = u32::from(_mm_cmpeq_epu8_mask(xmm_src0_0, xmm_src1_0)); // zero-extended to use __builtin_ctz
            if mask_0 != 0x0000FFFF {
                // There is potential for using __builtin_ctzg/__builtin_ctzs/_tzcnt_u16/__tzcnt_u16 here
                let match_byte = mask_0.trailing_ones();
                return match_byte as usize;
            }

            // 64 bytes
            let zmm_src0_1 = _mm512_loadu_si512(src0[16..].as_ptr().cast());
            let zmm_src1_1 = _mm512_loadu_si512(src1[16..].as_ptr().cast());
            let mask_1 = _mm512_cmpeq_epu8_mask(zmm_src0_1, zmm_src1_1);
            if mask_1 != 0xFFFFFFFFFFFFFFFF {
                let match_byte = mask_1.trailing_ones();
                return 16 + match_byte as usize;
            }

            // 64 bytes
            let zmm_src0_2 = _mm512_loadu_si512(src0[80..].as_ptr().cast());
            let zmm_src1_2 = _mm512_loadu_si512(src1[80..].as_ptr().cast());
            let mask_2 = _mm512_cmpeq_epu8_mask(zmm_src0_2, zmm_src1_2);
            if mask_2 != 0xFFFFFFFFFFFFFFFF {
                let match_byte = mask_2.trailing_ones();
                return 80 + match_byte as usize;
            }

            // 64 bytes
            let zmm_src0_3 = _mm512_loadu_si512(src0[144..].as_ptr().cast());
            let zmm_src1_3 = _mm512_loadu_si512(src1[144..].as_ptr().cast());
            let mask_3 = _mm512_cmpeq_epu8_mask(zmm_src0_3, zmm_src1_3);
            if mask_3 != 0xFFFFFFFFFFFFFFFF {
                let match_byte = mask_3.trailing_ones();
                return 144 + match_byte as usize;
            }

            // 64 bytes (overlaps the previous 16 bytes for fast tail processing)
            let zmm_src0_4 = _mm512_loadu_si512(src0[192..].as_ptr().cast());
            let zmm_src1_4 = _mm512_loadu_si512(src1[192..].as_ptr().cast());
            let mask_4 = _mm512_cmpeq_epu8_mask(zmm_src0_4, zmm_src1_4);
            if mask_4 != 0xFFFFFFFFFFFFFFFF {
                let match_byte = mask_4.trailing_ones();
                return 192 + match_byte as usize;
            }
        }

        256
    }

    #[test]
    fn test_compare256() {
        if cfg!(target_feature = "avx512vl") && cfg!(target_feature = "avx512bw") {
            let str1 = [b'a'; super::MAX_COMPARE_SIZE];
            let mut str2 = [b'a'; super::MAX_COMPARE_SIZE];

            for i in 0..str1.len() {
                str2[i] = 0;

                let match_len = unsafe { compare256(&str1, &str2) };
                assert_eq!(match_len, i);

                str2[i] = b'a';
            }
        }
    }
}

#[cfg(all(target_arch = "loongarch64", feature = "lsx"))]
mod lsx {
    use core::arch::loongarch64::{lsx_vld, lsx_vmskltz_b, lsx_vpickve2gr_w, lsx_vseq_b};

    #[target_feature(enable = "lsx")]
    pub fn compare256(src0: &[u8; 256], src1: &[u8; 256]) -> usize {
        let src0 = src0.chunks_exact(16);
        let src1 = src1.chunks_exact(16);

        let mut len = 0;

        unsafe {
            for (chunk0, chunk1) in src0.zip(src1) {
                let a = lsx_vld::<0>(chunk0.as_ptr() as *const i8);
                let b = lsx_vld::<0>(chunk1.as_ptr() as *const i8);

                // element-wise compare of the 8-bit elements
                // 0xff if equal, otherwise 0
                let v = lsx_vseq_b(a, b);

                // bootleg movemask implementation
                let mask = lsx_vpickve2gr_w::<0>(lsx_vmskltz_b(v));

                if mask != 0xFFFF {
                    let match_byte = mask.trailing_ones();
                    return len + match_byte as usize;
                }

                len += 16;
            }
        }

        256
    }

    #[test]
    fn test_compare256() {
        if crate::cpu_features::is_enabled_lsx() {
            let str1 = [b'a'; super::MAX_COMPARE_SIZE];
            let mut str2 = [b'a'; super::MAX_COMPARE_SIZE];

            for i in 0..str1.len() {
                str2[i] = 0;

                let match_len = unsafe { compare256(&str1, &str2) };
                assert_eq!(match_len, i);

                str2[i] = b'a';
            }
        }
    }
}

#[cfg(all(target_arch = "powerpc64", feature = "altivec"))]
mod power9 {
    use core::arch::powerpc64::{vec_cmpne, vec_cntlz_lsbb, vec_xl, vector_unsigned_char};
    use core::mem::transmute;

    #[target_feature(enable = "power9-vector")]
    pub fn compare256(src0: &[u8; 256], src1: &[u8; 256]) -> usize {
        let src0 = src0.chunks_exact(16);
        let src1 = src1.chunks_exact(16);

        let mut len = 0;

        unsafe {
            for (chunk0, chunk1) in src0.zip(src1) {
                // AltiVec requires aligned loads and will silently round down
                // the address, so use the unaligned VSX loads.
                let a = vec_xl(0, chunk0.as_ptr());
                let b = vec_xl(0, chunk1.as_ptr());

                // Every byte in vc will either be all ones or all zeroes
                // Ones if the elements are not equal, zero if they are equal
                let vc = vec_cmpne(a, b);

                // ...therefore the number of consecutive bytes where the LSB
                // is zero is the length of the match
                let match_len = vec_cntlz_lsbb(transmute::<_, vector_unsigned_char>(vc)) as usize;

                if match_len != 16 {
                    return len + match_len;
                }

                len += 16;
            }
        }

        256
    }

    #[test]
    fn test_compare256() {
        if crate::cpu_features::is_enabled_power9_vector() {
            let str1 = [b'a'; super::MAX_COMPARE_SIZE];
            let mut str2 = [b'a'; super::MAX_COMPARE_SIZE];

            for i in 0..str1.len() {
                str2[i] = 0;

                let match_len = unsafe { compare256(&str1, &str2) };
                assert_eq!(match_len, i);

                str2[i] = b'a';
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod wasm32 {
    use core::arch::wasm32::{u8x16_bitmask, u8x16_eq, v128, v128_load};

    #[target_feature(enable = "simd128")]
    pub fn compare256(src0: &[u8; 256], src1: &[u8; 256]) -> usize {
        let src0 = src0.chunks_exact(16);
        let src1 = src1.chunks_exact(16);

        let mut len = 0;

        for (chunk0, chunk1) in src0.zip(src1) {
            // SAFETY: these are valid pointers to slice data.
            let v128_src0 = unsafe { v128_load(chunk0.as_ptr() as *const v128) };
            let v128_src1 = unsafe { v128_load(chunk1.as_ptr() as *const v128) };

            let v128_cmp = u8x16_eq(v128_src0, v128_src1);
            let mask = u8x16_bitmask(v128_cmp);

            if mask != 0xFFFF {
                let match_byte = mask.trailing_ones();
                return len + match_byte as usize;
            }

            len += 16;
        }

        256
    }

    #[test]
    fn test_compare256() {
        if crate::cpu_features::is_enabled_simd128() {
            let str1 = [b'a'; super::MAX_COMPARE_SIZE];
            let mut str2 = [b'a'; super::MAX_COMPARE_SIZE];

            for i in 0..str1.len() {
                str2[i] = 0;

                let match_len = unsafe { compare256(&str1, &str2) };
                assert_eq!(match_len, i);

                str2[i] = b'a';
            }
        }
    }
}
