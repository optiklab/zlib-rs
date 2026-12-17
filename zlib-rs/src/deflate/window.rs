mod owned;
pub use owned::Window;

#[cfg(test)]
mod tests {
    use super::Window;

    #[test]
    fn raw_copy_preserves_window_guards_and_empty_ranges() {
        for bits in [8, 15] {
            let capacity = 2usize << bits;
            for range in [0..0, 0..1, 1..7, capacity - 1..capacity, capacity..capacity] {
                let source: Vec<u8> = (0..range.len()).map(|i| (i * 37 + 3) as u8).collect();
                let mut storage = vec![0xa5; capacity];
                let mut expected = storage.clone();
                expected[range.clone()].copy_from_slice(&source);
                let mut window = unsafe { Window::from_raw_parts(storage.as_mut_ptr(), bits) };
                unsafe { window.copy_and_initialize(range, source.as_ptr()) };
                assert_eq!(window.filled(), expected);
            }
        }
    }

    #[test]
    fn raw_copy_can_initialize_only_a_window_subrange() {
        use core::mem::MaybeUninit;

        let mut storage = vec![MaybeUninit::<u8>::uninit(); 512];
        let source = [17, 23, 42];
        {
            let mut window = unsafe { Window::from_raw_parts(storage.as_mut_ptr() as *mut u8, 8) };
            unsafe { window.copy_and_initialize(7..10, source.as_ptr()) };
        }
        for (byte, expected) in storage[7..10].iter().zip(source) {
            assert_eq!(unsafe { byte.assume_init() }, expected);
        }
    }

    #[test]
    fn raw_output_reads_only_initialized_bytes_and_wraps_totals() {
        use core::mem::MaybeUninit;

        for range in [0..0, 7..10, 512..512] {
            let mut storage = vec![MaybeUninit::<u8>::uninit(); 512];
            let bytes: Vec<u8> = (0..range.len()).map(|i| (17 + i * 19) as u8).collect();
            for (cell, byte) in storage[range.clone()].iter_mut().zip(&bytes) {
                cell.write(*byte);
            }
            let mut output = vec![0xa5; range.len() + 2];
            let mut next = output.as_mut_ptr().wrapping_add(1);
            let start = next;
            let mut available = range.len() as core::ffi::c_uint;
            let mut total = core::ffi::c_ulong::MAX - 1;
            {
                let window = unsafe { Window::from_raw_parts(storage.as_mut_ptr() as *mut u8, 8) };
                unsafe {
                    window.copy_to_raw_output(range.clone(), &mut next, &mut total, &mut available)
                };
            }
            assert_eq!(output[0], 0xa5);
            assert_eq!(&output[1..output.len() - 1], bytes);
            assert_eq!(output[output.len() - 1], 0xa5);
            assert_eq!(available, 0);
            assert_eq!(next, start.wrapping_add(range.len()));
            assert_eq!(
                total as u128,
                (core::ffi::c_ulong::MAX as u128 - 1 + range.len() as u128)
                    % (core::ffi::c_ulong::MAX as u128 + 1)
            );
            for (cell, expected) in storage[range].iter().zip(bytes) {
                assert_eq!(unsafe { cell.assume_init() }, expected);
            }
        }
    }

    #[test]
    fn input_tail_copies_the_consumed_suffix_and_preserves_guards() {
        let mut source = [3u8, 17, 29, 43, 61, 79, 101];
        let original = source;
        for (position, count, offset) in [(0, 0, 512), (5, 3, 9), (7, 7, 0), (7, 1, 511)] {
            let mut storage = vec![0xa5; 512];
            let mut expected = storage.clone();
            expected[offset..offset + count].copy_from_slice(&source[position - count..position]);
            let next = source.as_mut_ptr().wrapping_add(position);
            let mut window = unsafe { Window::from_raw_parts(storage.as_mut_ptr(), 8) };
            unsafe { window.copy_input_tail(next, count, offset) };
            assert_eq!(window.filled(), expected);
            assert_eq!(source, original);
        }
    }

    #[test]
    fn owned_storage_survives_return_resume_and_consuming_recovery() {
        fn create(bits: usize) -> Window<'static> {
            let bytes = vec![0xA5u8; 2usize << bits].into_boxed_slice();
            unsafe { Window::from_raw_parts(Box::into_raw(bytes) as *mut u8, bits) }
        }

        fn resume(window: &mut Window<'_>, index: usize, value: u8) {
            window.filled_mut()[index] = value;
        }

        fn recover(window: Window<'_>) -> Box<[u8]> {
            let (ptr, capacity) = window.into_owned_raw_parts();
            unsafe { Box::from_raw(core::ptr::slice_from_raw_parts_mut(ptr, capacity)) }
        }

        for bits in 8..=15 {
            let capacity = 2usize << bits;
            let mut window = create(bits);
            let mut expected = vec![0xA5; capacity];
            assert_eq!(window.capacity(), capacity);
            assert_eq!(window.filled(), expected);
            for (index, value) in [(0, 17), (capacity / 2, 73), (capacity - 1, 42), (0, 91)] {
                resume(&mut window, index, value);
                expected[index] = value;
                assert_eq!(window.filled(), expected);
            }
            assert_eq!(&*recover(window), expected);
        }
    }

    #[test]
    fn sliding_preserves_storage_tail_and_metadata_at_boundaries() {
        for bits in 9..=15 {
            let capacity = 2 * (1usize << bits);
            for wsize in [512, capacity / 2] {
                for original_match in [wsize - 1, wsize, 2 * wsize - 1] {
                    for original_start in [wsize + 1, 2 * wsize] {
                        for original_block in [isize::MIN, 0, isize::MAX] {
                            let mut storage: Vec<_> = (0..capacity)
                                .map(|i| (i / wsize * 37 + i % 251) as u8)
                                .collect();
                            let before = storage.clone();
                            let mut window =
                                unsafe { Window::from_raw_parts(storage.as_mut_ptr(), bits) };
                            let mut match_start = original_match as u16;
                            let mut prev_length = 258;
                            let mut start = original_start;
                            let mut block_start = original_block;
                            let mut insert = original_start + 1;
                            window.shift(
                                wsize,
                                &mut match_start,
                                &mut prev_length,
                                &mut start,
                                &mut block_start,
                                &mut insert,
                            );
                            assert_eq!(&window.filled()[..wsize], &before[wsize..2 * wsize]);
                            assert_eq!(&window.filled()[wsize..], &before[wsize..]);
                            assert_eq!(start, original_start - wsize);
                            assert_eq!(insert, start);
                            assert_eq!(match_start as usize, original_match.saturating_sub(wsize));
                            assert_eq!(prev_length, if original_match >= wsize { 258 } else { 0 });
                            assert_eq!(block_start, original_block.wrapping_sub(wsize as isize));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn storage_borrows_preserve_window_capacity_and_surrounding_bytes() {
        for bits in 8..=15 {
            let capacity = 2 * (1usize << bits);
            let mut storage = vec![0xA5; capacity + 2];
            let ptr = storage[1..].as_mut_ptr();
            {
                let mut window = unsafe { Window::from_raw_parts(ptr, bits) };
                assert_eq!(window.capacity(), capacity);
                assert_eq!(window.as_ptr(), ptr.cast_const());
                assert_eq!(window.filled(), vec![0xA5; capacity]);
                let bytes = window.filled_mut();
                bytes[0] = 17;
                bytes[capacity - 1] = 42;
                let bytes = window.filled();
                assert_eq!(bytes[0], 17);
                assert_eq!(bytes[capacity - 1], 42);
                assert!(bytes[1..capacity - 1].iter().all(|&byte| byte == 0xA5));
            }
            assert_eq!(storage[0], 0xA5);
            assert_eq!(storage[capacity + 1], 0xA5);
            assert_eq!(storage[1], 17);
            assert_eq!(storage[capacity], 42);
        }
    }
}
