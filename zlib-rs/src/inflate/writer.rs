use core::fmt;
#[cfg(test)]
use core::mem::MaybeUninit;
use core::ops::Range;

#[cfg(test)]
use crate::weak_slice::WeakSliceMut;

mod owned;
#[cfg(test)]
use owned::copy_chunk_unchecked;
pub use owned::Writer;

impl<'a> Writer<'a> {
    /// Appends data to the buffer
    #[cfg(test)]
    #[inline(always)]
    pub fn extend(&mut self, buf: &[u8]) {
        // using simd here (on x86_64) was not fruitful
        super::output_append::append(
            self.buf.as_mut_slice(),
            &mut self.filled,
            slice_to_uninit(buf),
        );
    }

    /// Variant of `extend_from_window` used with `inflateBack`. It does not attempt a chunked
    /// copy, because there is no padding at the end and the window and output buffer alias.
    /// So a standard `memmove` will have to do.
    #[inline(always)]
    pub fn extend_from_window_back(&mut self, window: &super::window::Window, range: Range<usize>) {
        let len = range.end - range.start;

        unsafe {
            core::ptr::copy(
                window.as_ptr().add(range.start),
                self.buf.as_mut_ptr().add(self.filled).cast(),
                len,
            );
        }

        self.filled += len;
    }
}

impl fmt::Debug for Writer<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Writer")
            .field("ptr", &self.buf.as_ptr())
            .field("filled", &self.filled)
            .field("capacity", &self.capacity())
            .finish()
    }
}

#[cfg(test)]
fn slice_to_uninit(slice: &[u8]) -> &[MaybeUninit<u8>] {
    unsafe { &*(slice as *const [u8] as *const [MaybeUninit<u8>]) }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn handoff_restores_prefix_cursor_capacity_and_unused_bytes() {
        for capacity in [0, 1, 2, 8, 64] {
            let mut output = vec![0xa5; capacity + 2];
            let base = output[1..].as_mut_ptr();
            let mut writer = Writer::new(&mut output[1..1 + capacity]);
            let mut expected = Vec::new();
            for input in [&[17, 23][..], &[], &[42, 99, 101]] {
                let mut working = writer.take();
                assert_eq!(
                    (writer.capacity(), writer.len(), writer.remaining()),
                    (0, 0, 0)
                );
                assert_eq!(working.capacity(), capacity);
                assert_eq!(working.filled(), expected);
                let available = capacity - expected.len();
                let copied = available.min(input.len());
                assert_eq!(
                    working.copy_stored(input, input.len()),
                    (copied, input.len() - copied)
                );
                expected.extend_from_slice(&input[..copied]);
                writer.restore(working);
                assert_eq!(writer.filled(), expected);
                assert_eq!(writer.remaining(), capacity - expected.len());
                assert_eq!(
                    writer.next_out().cast::<u8>(),
                    base.wrapping_add(expected.len())
                );
            }
            assert_eq!(output[0], 0xa5);
            assert_eq!(&output[1..1 + expected.len()], expected);
            assert!(output[1 + expected.len()..]
                .iter()
                .all(|&byte| byte == 0xa5));
        }
    }

    #[test]
    fn chunk_copy_preserves_unproduced_output_at_every_chunk_boundary() {
        fn check<const N: usize>() {
            let source: Vec<u8> = (0..3 * N + 1).map(|i| (i % 127) as u8).collect();
            for length in [0, 1, N - 1, N, N + 1, 2 * N - 1, 2 * N] {
                let mut output = vec![0xa5; source.len() + 2];
                unsafe {
                    super::copy_chunk_unchecked::<N>(
                        source.as_ptr().cast(),
                        output.as_mut_ptr().add(1).cast(),
                        length,
                    );
                }
                assert_eq!(&output[1..1 + length], &source[..length]);
                assert_eq!(output[0], 0xa5);
                assert!(
                    output[1 + length..].iter().all(|&byte| byte == 0xa5),
                    "chunk width {N}, logical length {length}"
                );
            }
        }
        check::<8>();
        check::<16>();
        check::<32>();
        check::<64>();
    }

    #[test]
    fn chunk_copy_accepts_shared_input_with_uninitialized_padding() {
        fn check<const N: usize>() {
            let mut source = [MaybeUninit::uninit(); N];
            source[..3].copy_from_slice(&[
                MaybeUninit::new(17),
                MaybeUninit::new(23),
                MaybeUninit::new(42),
            ]);
            // Only the prefix is initialized; the remaining read padding stays uninitialized.
            let prefix = unsafe { core::slice::from_raw_parts(source.as_ptr().cast::<u8>(), 3) };
            let mut output = [0xa5; 6];
            unsafe {
                super::copy_chunk_unchecked::<N>(
                    source.as_ptr(),
                    output.as_mut_ptr().add(1).cast(),
                    3,
                );
            }
            assert_eq!(&output[1..4], prefix);
            assert_eq!(output, [0xa5, 17, 23, 42, 0xa5, 0xa5]);
        }
        check::<8>();
        check::<16>();
        check::<32>();
        check::<64>();
    }

    #[test]
    fn stored_decoder_copy_settles_reader_writer_and_block_length() {
        let input: Vec<u8> = (0..17).map(|index| (index * 37 + 3) as u8).collect();
        for length in [0usize, 1, 7, 65_535] {
            for available in [0, 1, 8, 17] {
                for capacity in [0, 1, 7, 19] {
                    for prefix in [0, capacity / 2, capacity] {
                        let mut output = vec![0xa5; capacity + 2];
                        let copied = length.min(available).min(capacity - prefix);
                        {
                            let mut reader =
                                crate::inflate::bitreader::BitReader::new(&input[..available]);
                            let mut writer = Writer::new(&mut output[1..1 + capacity]);
                            writer.extend(&vec![0x5a; prefix]);
                            let mut left = length;
                            let complete = crate::inflate::stored_decode::copy_block(
                                &mut reader,
                                &mut writer,
                                &mut left,
                            );
                            assert_eq!(complete, copied == length);
                            assert_eq!(left, length - copied);
                            assert_eq!(reader.as_slice(), &input[copied..available]);
                            assert_eq!(reader.bits_in_buffer(), 0);
                            assert_eq!(writer.filled().len(), prefix + copied);
                            assert!(writer.filled()[..prefix].iter().all(|byte| *byte == 0x5a));
                            assert_eq!(&writer.filled()[prefix..], &input[..copied]);
                        }
                        assert_eq!(output[0], 0xa5);
                        assert!(output[1 + prefix + copied..]
                            .iter()
                            .all(|byte| *byte == 0xa5));
                    }
                }
            }
        }
    }

    #[test]
    fn stored_copy_matches_original_budgets_bytes_and_frames() {
        let input: Vec<u8> = (0..80).map(|index| (index * 37) as u8).collect();
        for left in [0, 1, 7, 31, 65_535] {
            for available in [0, 1, 8, 39, 80] {
                for capacity in [0, 1, 7, 16, 79, 80] {
                    for prefix in [0, capacity / 2, capacity] {
                        let mut actual = vec![0xa5; capacity];
                        let mut expected = actual.clone();
                        let mut writer = Writer::new(&mut actual);
                        let mut original = Writer::new(&mut expected);
                        writer.extend(&input[..prefix]);
                        original.extend(&input[..prefix]);
                        let (copy, remaining) = writer.copy_stored(&input[..available], left);
                        let old_copy = left.min(original.remaining()).min(available);
                        assert_eq!(copy, old_copy);
                        original.extend(&input[..old_copy]);
                        assert_eq!(remaining, left - old_copy);
                        assert_eq!(writer.filled(), original.filled());
                        assert_eq!(writer.remaining(), original.remaining());
                        assert_eq!(actual, expected);
                    }
                }
            }
        }
        assert!(input
            .iter()
            .enumerate()
            .all(|(index, byte)| *byte == (index * 37) as u8));
    }

    #[test]
    fn stored_copy_resumes_with_uninitialized_output_and_leaves_next_block() {
        let input: Vec<u8> = (0..68).map(|index| (index * 53) as u8).collect();
        for input_chunk in [1, 2, 7, 64, 68] {
            for output_chunk in [1, 3, 8, 64] {
                let mut left = 64;
                let mut consumed = 0;
                let mut collected = Vec::new();
                while left != 0 {
                    let mut storage = [MaybeUninit::uninit(); 66];
                    storage[65] = MaybeUninit::new(0xa5);
                    // SAFETY: this live allocation covers the exposed output capacity.
                    let mut writer =
                        unsafe { Writer::new_uninit(storage.as_mut_ptr().cast(), output_chunk) };
                    let available = input_chunk.min(input.len() - consumed);
                    let (copy, remaining) =
                        writer.copy_stored(&input[consumed..consumed + available], left);
                    assert_ne!(copy, 0);
                    consumed += copy;
                    left = remaining;
                    collected.extend_from_slice(writer.filled());
                    assert_eq!(collected, input[..consumed]);
                    assert_eq!(left + consumed, 64);
                    // SAFETY: this initialized guard is outside the writer's capacity.
                    assert_eq!(unsafe { storage[65].assume_init() }, 0xa5);
                }
                assert_eq!(collected, input[..64]);
                assert_eq!(&input[consumed..], &input[64..]);
            }
        }
    }

    #[test]
    fn literal_push_preserves_prefix_and_unused_output() {
        let mut output = [0xa5; 4];
        {
            let mut writer = Writer::new(&mut output);
            writer.push(0);
            writer.push(0xff);
            assert_eq!(writer.filled(), &[0, 0xff]);
        }
        assert_eq!(output, [0, 0xff, 0xa5, 0xa5]);
    }

    #[test]
    fn raw_writer_resumes_initialized_prefix_and_preserves_tail() {
        let mut output = [17, 0xa5, 0xa5, 0xa5, 0xa5];
        {
            // SAFETY: exclusive initialized storage covers the full range.
            let mut writer =
                unsafe { Writer::new_uninit_raw(output.as_mut_ptr(), 1, output.len()) };
            assert_eq!(writer.copy_stored(&[23, 42, 99], 2), (2, 0));
            assert_eq!(writer.filled(), &[17, 23, 42]);
            assert_eq!(writer.remaining(), 2);
            assert_eq!(writer.copy_stored(&[], 3), (0, 3));
        }
        assert_eq!(output, [17, 23, 42, 0xa5, 0xa5]);
    }

    #[test]
    fn back_matches_preserve_prefix_and_unused_output() {
        let history = b"XYZ";
        for distance in 1..=history.len() {
            for length in [0, 1, 2, 3, 7, 17] {
                for spare in [0, 4] {
                    let mut output = vec![0xa5; history.len() + length + spare];
                    let mut expected = history.to_vec();
                    for _ in 0..length {
                        expected.push(expected[expected.len() - distance]);
                    }
                    {
                        let mut writer = Writer::new(&mut output);
                        assert_eq!(
                            writer.copy_stored(history, history.len()),
                            (history.len(), 0)
                        );
                        writer.copy_match_back(distance, length);
                        assert_eq!(writer.filled(), expected);
                        assert_eq!(writer.remaining(), spare);
                    }
                    assert_eq!(&output[..expected.len()], expected);
                    assert!(output[expected.len()..].iter().all(|byte| *byte == 0xa5));
                }
            }
        }
    }

    #[test]
    fn window_fallback_copies_exact_ranges_and_preserves_frames() {
        let mut history = [0xa5; 72];
        history[..8].copy_from_slice(b"ABCDEFGH");
        let original = history;
        {
            let mut window = unsafe {
                super::super::window::Window::from_raw_parts(history.as_mut_ptr(), history.len())
            };
            unsafe { window.set_have(8) };
            for start in 0..=8 {
                for end in start..=8 {
                    for prefix in [0, 2] {
                        for spare in [0, 3] {
                            let capacity = prefix + end - start + spare;
                            let mut output = vec![0xa5; capacity + 1];
                            {
                                let mut writer = Writer::new(&mut output[..capacity]);
                                writer.copy_stored(&[17, 23][..prefix], prefix);
                                writer.extend_from_window_help::<8>(&window, start..end);
                                assert_eq!(writer.len(), prefix + end - start);
                                assert_eq!(writer.remaining(), spare);
                                assert_eq!(&writer.filled()[prefix..], &original[start..end]);
                            }
                            assert_eq!(&output[..prefix], &[17, 23][..prefix]);
                            assert!(output[prefix + end - start..].iter().all(|&b| b == 0xa5));
                        }
                    }
                }
            }
        }
        assert_eq!(history, original);
    }

    #[test]
    #[should_panic]
    fn window_fallback_rejects_insufficient_output() {
        let mut history = [1; 68];
        let mut window = unsafe {
            super::super::window::Window::from_raw_parts(history.as_mut_ptr(), history.len())
        };
        unsafe { window.set_have(4) };
        let mut output = [0; 1];
        let mut writer = Writer::new(&mut output);
        writer.extend_from_window_help::<8>(&window, 0..2);
    }

    #[test]
    fn borrowed_copies_preserve_source_and_storage_frames() {
        let mut history = [0; 68];
        history[..4].copy_from_slice(b"XYZW");
        {
            // SAFETY: initialized stack storage outlives this non-owning window.
            let mut window = unsafe {
                super::super::window::Window::from_raw_parts(history.as_mut_ptr(), history.len())
            };
            // SAFETY: the four logical window bytes are initialized.
            unsafe { window.set_have(4) };
            for from_window in [false, true] {
                let mut output = [0xa5; 8];
                {
                    let mut writer = Writer::new(&mut output);
                    writer.push(b'!');
                    if from_window {
                        writer.extend_from_window_help::<8>(&window, 1..3);
                        writer.extend_from_window_help::<8>(&window, 2..2);
                    } else {
                        writer.extend(b"YZ");
                        writer.extend(b"");
                    }
                    assert_eq!(writer.filled(), b"!YZ");
                }
                assert_eq!(&output[3..], &[0xa5; 5]);
                assert_eq!(window.as_slice(), b"XYZW");
            }
            let mut chunk_output = [0xa5; 16];
            {
                let mut writer = Writer::new(&mut chunk_output);
                writer.push(b'!');
                writer.extend_from_window_help::<8>(&window, 1..3);
                writer.extend_from_window_help::<8>(&window, 2..2);
                assert_eq!(writer.filled(), b"!YZ");
            }
            assert_eq!(&chunk_output[9..], &[0xa5; 7]);
        }
        assert_eq!(&history[..4], b"XYZW");
    }

    #[test]
    fn window_owner_preserves_shared_prefix_and_uninitialized_padding() {
        fn check<const N: usize>() {
            let size = 2 * N + 1;
            let source: Vec<u8> = (0..size).map(|i| (i % 127) as u8).collect();
            let mut storage = vec![MaybeUninit::uninit(); size + 64];
            for (slot, &byte) in storage.iter_mut().zip(&source) {
                slot.write(byte);
            }
            // Only the logical prefix is initialized; the raw owner never reads padding as u8.
            let mut window = unsafe {
                super::super::window::Window::from_raw_parts(
                    storage.as_mut_ptr().cast(),
                    storage.len(),
                )
            };
            unsafe { window.set_have(size) };
            let shared = window.as_slice();
            for start in [0, 1, size] {
                for length in [0, 1, N - 1, N, N + 1] {
                    let end = core::cmp::min(size, start + length);
                    for spare in [0, N - 1, N, N + 1] {
                        let produced = 1 + end - start;
                        let mut output = vec![0xa5; produced + spare];
                        {
                            let mut writer = Writer::new(&mut output);
                            writer.push(17);
                            writer.extend_from_window_help::<N>(&window, start..end);
                            assert_eq!(writer.len(), produced);
                            assert_eq!(writer.filled()[0], 17);
                            assert_eq!(&writer.filled()[1..], &shared[start..end]);
                        }
                        assert!(output[produced..].iter().all(|&byte| byte == 0xa5));
                        assert_eq!(shared, &source);
                    }
                }
            }
        }
        check::<8>();
        check::<16>();
        check::<32>();
        check::<64>();
    }

    #[test]
    fn match_owner_preserves_frame_at_padded_dispatch_boundaries() {
        fn check<const N: usize>() {
            let input: Vec<u8> = (0..2 * N + 1).map(|i| (i % 127) as u8).collect();
            for distance in [1, 2, N, input.len()] {
                for length in [0, 1, N - 1, N, N + 1, 2 * N] {
                    for padding in [0, N, N + 1] {
                        let end = input.len() + length;
                        let mut output = vec![0xa5; end + padding];
                        {
                            let mut writer = Writer::new(&mut output);
                            writer.copy_stored(&input, input.len());
                            writer.copy_match_help::<N>(distance, length);
                            assert_eq!(&writer.filled()[..input.len()], &input);
                            for i in 0..length {
                                assert_eq!(
                                    writer.filled()[input.len() + i],
                                    input[input.len() - distance + i % distance],
                                    "width {N}, distance {distance}, length {length}, padding {padding}"
                                );
                            }
                            assert_eq!(writer.len(), end);
                        }
                        assert!(output[end..].iter().all(|&byte| byte == 0xa5));
                    }
                }
            }
        }
        check::<8>();
        check::<16>();
        check::<32>();
        check::<64>();
    }

    #[test]
    fn nonoverlap_fallback_preserves_source_and_storage_frames() {
        for (start, length, expected) in [
            (0, 3, &b"XYZXYZ"[..]),
            (0, 2, &b"XYZXY"[..]),
            (1, 2, &b"XYZYZ"[..]),
            (2, 1, &b"XYZZ"[..]),
            (0, 0, &b"XYZ"[..]),
        ] {
            let mut output = [0xa5; 8];
            {
                let mut writer = Writer::new(&mut output);
                writer.extend(b"XYZ");
                writer.copy_match_help::<8>(3 - start, length);
                assert_eq!(writer.filled(), expected);
            }
            assert!(output[expected.len()..].iter().all(|byte| *byte == 0xa5));
        }
    }

    #[test]
    fn scalar_matches_preserve_rfc_overlap_and_storage_frames() {
        for (back, distance, length, expected) in [
            (false, 2, 5, &b"XYXYXYX"[..]),
            (true, 2, 5, &b"XYXYXYX"[..]),
            (true, 2, 1, &b"XYX"[..]),
            (true, 2, 0, &b"XY"[..]),
            (false, 1, 5, &b"XYYYYYY"[..]),
            (true, 1, 5, &b"XYYYYYY"[..]),
            (true, 1, 0, &b"XY"[..]),
            (true, 1, 1, &b"XYY"[..]),
            (true, 1, 10, &b"XYYYYYYYYYYY"[..]),
        ] {
            let mut output = [0xa5; 12];
            {
                let mut writer = Writer::new(&mut output);
                writer.push(b'X');
                writer.push(b'Y');
                if back {
                    writer.copy_match_back(distance, length);
                } else {
                    writer.copy_match(distance, length);
                }
                assert_eq!(writer.filled(), expected);
            }
            assert!(output[expected.len()..].iter().all(|byte| *byte == 0xa5));
        }
    }

    const N: usize = 128;
    const M: usize = 64;

    fn test_array() -> [MaybeUninit<u8>; N] {
        core::array::from_fn(|i| MaybeUninit::new(if i < M { i as u8 } else { 0xAAu8 }))
    }

    fn test_copy_match(offset_from_end: usize, length: usize) {
        let mut buf = test_array();
        let mut writer = Writer {
            buf: unsafe { WeakSliceMut::from_raw_parts_mut(buf.as_mut_ptr(), buf.len()) },
            filled: M,
        };
        writer.copy_match(offset_from_end, length);
        assert_eq!(writer.filled, M + length);

        let mut naive = test_array();
        for i in 0..length {
            naive[M + i] = naive[M - offset_from_end + i];
        }

        let buf = unsafe { core::mem::transmute::<[MaybeUninit<u8>; 128], [u8; N]>(buf) };
        let naive = unsafe { core::mem::transmute::<[MaybeUninit<u8>; 128], [u8; N]>(naive) };
        assert_eq!(
            buf[M..][..length],
            naive[M..][..length],
            "{offset_from_end} {length}"
        );
    }

    #[test]
    fn copy_chunk_unchecked() {
        let offset_from_end = 17;
        let length = 17;

        macro_rules! helper {
            ($func:expr) => {
                let mut buf = test_array();
                let mut writer = Writer {
                    buf: unsafe { WeakSliceMut::from_raw_parts_mut(buf.as_mut_ptr(), buf.len()) },
                    filled: M,
                };

                $func(&mut writer, offset_from_end, length);
            };
        }

        #[cfg(target_arch = "x86_64")]
        if crate::cpu_features::is_enabled_avx512() {
            helper!(Writer::copy_match_help::<64>);
        }

        #[cfg(target_arch = "x86_64")]
        if crate::cpu_features::is_enabled_avx2_and_bmi2() {
            helper!(Writer::copy_match_help::<32>);
        }

        #[cfg(target_arch = "x86_64")]
        if crate::cpu_features::is_enabled_sse() {
            helper!(Writer::copy_match_help::<16>);
        }

        #[cfg(target_arch = "aarch64")]
        if crate::cpu_features::is_enabled_neon() {
            helper!(Writer::copy_match_help::<16>);
        }

        #[cfg(all(target_arch = "loongarch64", feature = "lsx"))]
        if crate::cpu_features::is_enabled_lsx() {
            helper!(Writer::copy_match_help::<16>);
        }

        #[cfg(all(target_arch = "powerpc64", feature = "altivec"))]
        if crate::cpu_features::is_enabled_altivec() {
            helper!(Writer::copy_match_help::<16>);
        }

        #[cfg(target_arch = "wasm32")]
        if crate::cpu_features::is_enabled_simd128() {
            helper!(Writer::copy_match_help::<16>);
        }

        helper!(Writer::copy_match_help::<8>);
    }

    #[test]
    #[cfg_attr(miri, ignore = "slow")]
    fn copy_match() {
        for offset_from_end in 1..=64 {
            for length in 0..=64 {
                test_copy_match(offset_from_end, length)
            }
        }
    }

    #[test]
    fn copy_match_insufficient_space_for_simd() {
        let mut buf = [1, 2, 3, 0xAA, 0xAA].map(MaybeUninit::new);
        let mut writer = Writer {
            buf: unsafe { WeakSliceMut::from_raw_parts_mut(buf.as_mut_ptr(), buf.len()) },
            filled: 3,
        };

        writer.copy_match(3, 2);

        assert_eq!(buf.map(|e| unsafe { e.assume_init() }), [1, 2, 3, 1, 2]);
    }
}
