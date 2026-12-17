use crate::crc32::Crc32Fold;

mod owned;
pub use owned::Window;

impl<'a> Window<'a> {
    /// The size of the underlying buffer. For inflate, use `size` instead. This function is used
    /// in `inflateBack` which does not consider the padding.
    pub fn buffer_size(&self) -> usize {
        assert!(self.buf.len().is_power_of_two());
        self.buf.len()
    }

    #[cfg(test)]
    fn extend_adler32(&mut self, slice: &[u8], checksum: &mut u32) {
        self.extend(slice, 0, true, checksum, &mut Crc32Fold::new());
    }

    pub(crate) fn extend(
        &mut self,
        slice: &[u8],
        flags: i32,
        update_checksum: bool,
        checksum: &mut u32,
        crc_fold: &mut Crc32Fold,
    ) {
        let len = slice.len();

        if !update_checksum {
            self.append_without_checksum(slice);
            return;
        }
        if flags == 0 {
            self.append_with_adler(slice, checksum);
            return;
        }
        let wsize = self.size();

        if len >= wsize {
            // We have to split the checksum over non-copied and copied bytes
            let pos = len.saturating_sub(self.size());
            let (non_window_slice, window_slice) = slice.split_at(pos);

            crc_fold.fold(non_window_slice, 0);
            crc_fold.fold_copy(&mut self.buf.as_mut_slice()[..wsize], window_slice);

            super::window_metadata::replace(&mut self.have, &mut self.next, wsize);
        } else {
            let dist = super::window_metadata::split_count(wsize, self.next, slice.len());

            // the end part goes onto the end of the window. The start part wraps around and is
            // written to the start of the window.
            let (end_part, start_part) = slice.split_at(dist);

            let dst = &mut self.buf.as_mut_slice()[self.next..][..end_part.len()];
            crc_fold.fold_copy(dst, end_part);

            if !start_part.is_empty() {
                let dst = &mut self.buf.as_mut_slice()[..start_part.len()];

                crc_fold.fold_copy(dst, start_part);
            }
            super::window_metadata::finish(
                &mut self.have,
                &mut self.next,
                wsize,
                dist,
                start_part.len(),
            );
        }
    }

    #[cfg(test)]
    pub fn new_in(alloc: &crate::inflate::Allocator<'a>, window_bits: usize) -> Option<Self> {
        let len = (1 << window_bits) + Self::padding();
        let ptr = alloc.allocate_zeroed_buffer(len)?;

        Some(unsafe { Self::from_raw_parts(ptr.as_ptr(), len) })
    }
}

#[cfg(all(test, feature = "rust-allocator"))]
mod test {
    use super::*;

    fn alloc_window(window_bits_log2: usize) -> Window<'static> {
        Window::new_in(&crate::allocate::RUST, window_bits_log2).unwrap()
    }

    #[test]
    fn configured_size_survives_history_clone_and_reset() {
        let mut storage = [0u8; 1024 + 64];
        let mut copied = [0u8; 1024 + 64];
        let mut window = unsafe { Window::from_raw_parts(storage.as_mut_ptr(), storage.len()) };
        window.set_size(256);
        let input: Vec<u8> = (0..600).map(|i| (i * 13 + 7) as u8).collect();
        window.append_without_checksum(&input);

        let mut copy = unsafe { window.clone_to(copied.as_mut_ptr(), copied.len()) };
        assert_eq!(copy.size(), 256);
        let mut output = [core::mem::MaybeUninit::uninit(); 256];
        assert_eq!(copy.copy_history(&mut output), 256);
        for (cell, expected) in output.iter().zip(&input[input.len() - 256..]) {
            assert_eq!(unsafe { cell.assume_init() }, *expected);
        }
        copy.clear();
        assert_eq!((copy.size(), copy.have(), copy.next()), (256, 0, 0));
        let _ = copy.into_raw_parts();
        let _ = window.into_raw_parts();
        assert!(storage[256..].iter().all(|byte| *byte == 0));
        assert!(copied[256..].iter().all(|byte| *byte == 0));
    }

    #[test]
    fn unpadded_back_window_uses_the_entire_buffer() {
        let mut storage = [0u8; 512];
        let window =
            unsafe { Window::from_unpadded_raw_parts(storage.as_mut_ptr(), storage.len()) };
        assert_eq!(window.size(), 512);
        assert_eq!(window.buffer_size(), 512);
        let _ = window.into_raw_parts();
    }

    #[test]
    fn owned_window_survives_return_append_clone_and_recovery() {
        use core::mem::MaybeUninit;

        fn allocate(bits: usize) -> Window<'static> {
            let capacity = (1usize << bits) + 64;
            let storage = vec![MaybeUninit::<u8>::uninit(); capacity].into_boxed_slice();
            let mut window =
                unsafe { Window::from_raw_parts(Box::into_raw(storage) as *mut u8, capacity) };
            window.initialize_storage();
            window
        }

        fn rebind<'a>(window: Window<'a>, _scope: &'a [u8]) -> Window<'static> {
            // The allocation stays live until recover, beyond this input borrow.
            unsafe { window.rebind_owned() }
        }

        fn resume(window: &mut Window<'static>, input: &[u8]) {
            let mut working = window.take();
            assert!(window.is_empty() && window.as_slice().is_empty());
            working.append_without_checksum(input);
            let shape = (
                working.as_ptr(),
                working.size(),
                working.have(),
                working.next(),
            );
            let working = rebind(working, input);
            assert_eq!(
                (
                    working.as_ptr(),
                    working.size(),
                    working.have(),
                    working.next()
                ),
                shape
            );
            *window = working;
        }

        fn recover(window: Window<'static>) -> Box<[MaybeUninit<u8>]> {
            let (ptr, len) = window.into_raw_parts();
            unsafe {
                Box::from_raw(core::ptr::slice_from_raw_parts_mut(
                    ptr.cast::<MaybeUninit<u8>>(),
                    len,
                ))
            }
        }

        for bits in 8..=15 {
            let size = 1usize << bits;
            let mut window = allocate(bits);
            let mut expected = Vec::new();
            for (step, count) in [0, 1, size - 1, 3, size + 17, 0, 2 * size + 1]
                .into_iter()
                .enumerate()
            {
                let input: Vec<u8> = (0..count).map(|i| (i * 13 + step * 29) as u8).collect();
                resume(&mut window, &input);
                expected.extend_from_slice(&input);
                if expected.len() > size {
                    expected.drain(..expected.len() - size);
                }
                let mut history = vec![MaybeUninit::new(0xa5u8); size + 1];
                assert_eq!(window.copy_history(&mut history), expected.len());
                for (cell, &byte) in history.iter().zip(&expected) {
                    assert_eq!(unsafe { cell.assume_init() }, byte);
                }
                for cell in &history[expected.len()..] {
                    assert_eq!(unsafe { cell.assume_init() }, 0xa5);
                }
            }
            let storage = vec![MaybeUninit::<u8>::uninit(); size + 64].into_boxed_slice();
            let copy = unsafe { window.clone_to(Box::into_raw(storage) as *mut u8, size + 64) };
            let original = recover(window);
            assert!(original[size..]
                .iter()
                .all(|cell| unsafe { cell.assume_init() } == 0));
            drop(original);
            let mut history = vec![MaybeUninit::uninit(); size];
            assert_eq!(copy.copy_history(&mut history), expected.len());
            for (cell, &byte) in history.iter().zip(&expected) {
                assert_eq!(unsafe { cell.assume_init() }, byte);
            }
            let copy = recover(copy);
            assert!(copy[size..]
                .iter()
                .all(|cell| unsafe { cell.assume_init() } == 0));
        }
    }

    #[test]
    fn copy_history_preserves_order_and_destination_tail() {
        use core::mem::MaybeUninit;

        for have in 0..=4 {
            for next in 0..=have {
                if have < 4 && next != have {
                    continue;
                }
                let mut storage = [MaybeUninit::<u8>::uninit(); 68];
                for (i, cell) in storage[..have].iter_mut().enumerate() {
                    cell.write(10 + i as u8);
                }
                let mut window =
                    unsafe { Window::from_raw_parts(storage.as_mut_ptr().cast(), storage.len()) };
                window.have = have;
                window.next = next;
                let mut destination = [MaybeUninit::new(0xa5); 6];
                for cell in &mut destination[..have] {
                    *cell = MaybeUninit::uninit();
                }
                assert_eq!(window.copy_history(&mut destination), have);
                for (i, cell) in destination[..have].iter().enumerate() {
                    let index = if have == 4 { (next + i) % 4 } else { i };
                    assert_eq!(unsafe { cell.assume_init() }, 10 + index as u8);
                }
                for cell in &destination[have..] {
                    assert_eq!(unsafe { cell.assume_init() }, 0xa5);
                }
                assert_eq!((window.have(), window.next()), (have, next));
                let _ = window.into_raw_parts();
            }
        }
        let mut destination = [MaybeUninit::new(91)];
        assert_eq!(Window::empty().copy_history(&mut destination), 0);
        assert_eq!(unsafe { destination[0].assume_init() }, 91);
    }

    #[test]
    fn take_preserves_storage_history_and_padding() {
        for size in [0, 1, 4, 8] {
            let mut storage = [37u8; 74];
            let ptr = storage[1..].as_mut_ptr();
            let mut window = unsafe { Window::from_raw_parts(ptr, size + 64) };
            window.append_without_checksum(&[1, 2, 3, 4]);
            window.append_without_checksum(&[5, 6]);
            let prefix = window.as_slice().to_vec();
            let metadata = (window.have(), window.next());
            for _ in 0..17 {
                let working = window.take();
                assert!(window.is_empty() && window.as_slice().is_empty());
                assert_eq!((window.have(), window.next()), (0, 0));
                assert_eq!(working.as_ptr(), ptr as *const u8);
                assert_eq!((working.have(), working.next()), metadata);
                assert_eq!(working.as_slice(), prefix);
                window = working;
            }
            assert_eq!(window.take().into_raw_parts(), (ptr, size + 64));
            assert_eq!(window.take().into_raw_parts().1, 0);
            assert_eq!(window.into_raw_parts().1, 0);
            assert_eq!(storage[0], 37);
            assert!(storage[size + 1..].iter().all(|&byte| byte == 37));
        }
    }

    #[test]
    fn empty_owner_preserves_empty_history_and_clone_destination() {
        let mut window = Window::empty();
        window.initialize_storage();
        window.append_without_checksum(&[7, 8, 9]);
        assert!(window.is_empty() && window.as_slice().is_empty());
        assert_eq!((window.have(), window.next()), (0, 0));
        let mut destination = [23u8, 42];
        let ptr = destination.as_mut_ptr();
        let cloned = unsafe { window.clone_to(ptr, 0) };
        assert_eq!(cloned.into_raw_parts(), (ptr, 0));
        window.clear();
        assert_eq!(window.into_raw_parts().1, 0);
        assert_eq!(destination, [23, 42]);
    }

    #[test]
    fn clone_preserves_wrapped_metadata_padding_and_independence() {
        let mut storage = [37u8; 68];
        let mut destination = [91u8; 70];
        let mut window = unsafe { Window::from_raw_parts(storage.as_mut_ptr(), storage.len()) };
        window.append_without_checksum(&[1, 2, 3, 4]);
        window.append_without_checksum(&[5, 6]);
        let cloned = unsafe { window.clone_to(destination[1..].as_mut_ptr(), 68) };
        assert_eq!((cloned.have(), cloned.next()), (4, 2));
        assert_eq!(cloned.as_slice(), &[5, 6, 3, 4]);
        let _ = cloned.into_raw_parts();
        window.append_without_checksum(&[7]);
        assert_eq!(window.as_slice(), &[5, 6, 7, 4]);
        let _ = window.into_raw_parts();
        assert_eq!(&destination[1..5], &[5, 6, 3, 4]);
        assert_eq!(&destination[5..69], &[37; 64]);
        assert_eq!((destination[0], destination[69]), (91, 91));
    }

    #[test]
    fn clone_copies_initialized_prefix_with_uninitialized_padding() {
        let mut storage = [core::mem::MaybeUninit::<u8>::uninit(); 67];
        let mut destination = [core::mem::MaybeUninit::<u8>::uninit(); 67];
        for (cell, byte) in storage.iter_mut().zip([23, 42, 99]) {
            cell.write(byte);
        }
        let mut window = unsafe { Window::from_raw_parts(storage.as_mut_ptr().cast(), 67) };
        unsafe {
            window.set_have(3);
        }
        let cloned = unsafe { window.clone_to(destination.as_mut_ptr().cast(), 67) };
        assert_eq!(cloned.as_slice(), &[23, 42, 99]);
        assert_eq!((cloned.have(), cloned.next()), (3, 0));
        let _ = cloned.into_raw_parts();
        let _ = window.into_raw_parts();
    }

    #[test]
    fn reset_discards_wrapped_history_without_clearing_storage() {
        for update_checksum in [false, true] {
            let mut window = alloc_window(2);
            let mut checksum = 1;
            let mut crc = Crc32Fold::new();
            window.extend(&[1, 2, 3, 4], 0, update_checksum, &mut checksum, &mut crc);
            window.extend(&[5, 6], 0, update_checksum, &mut checksum, &mut crc);
            assert_eq!((window.have(), window.next()), (4, 2));
            let storage = window.buf.as_slice().to_vec();
            window.clear();
            assert_eq!((window.have(), window.next()), (0, 0));
            assert!(window.as_slice().is_empty());
            assert_eq!(window.buf.as_slice(), storage);
            window.extend(&[7], 0, update_checksum, &mut checksum, &mut crc);
            assert_eq!((window.have(), window.next()), (1, 1));
            assert_eq!(window.as_slice(), &[7]);
            assert_eq!(&window.buf.as_slice()[1..], &storage[1..]);
            let (ptr, len) = window.into_raw_parts();
            unsafe { crate::allocate::RUST.deallocate(ptr, len) };
        }
    }

    #[test]
    fn metadata_tracks_empty_partial_wrapped_and_replaced_history() {
        for update_checksum in [false, true] {
            let mut window = alloc_window(2);
            let mut checksum = 1;
            let mut crc = Crc32Fold::new();
            for (input, have, next, expected) in [
                (&[][..], 0, 0, &[][..]),
                (&[1, 2][..], 2, 2, &[1, 2][..]),
                (&[3][..], 3, 3, &[1, 2, 3][..]),
                (&[4][..], 4, 0, &[1, 2, 3, 4][..]),
                (&[][..], 4, 0, &[1, 2, 3, 4][..]),
                (&[5, 6, 7][..], 4, 3, &[5, 6, 7, 4][..]),
                (&[8, 9][..], 4, 1, &[9, 6, 7, 8][..]),
                (&[10, 11, 12, 13, 14][..], 4, 0, &[11, 12, 13, 14][..]),
            ] {
                window.extend(input, 0, update_checksum, &mut checksum, &mut crc);
                assert_eq!((window.have(), window.next()), (have, next));
                assert_eq!(window.as_slice(), expected);
            }
            assert_eq!(checksum, if update_checksum { 37_617_770 } else { 1 });
            let (ptr, len) = window.into_raw_parts();
            unsafe { crate::allocate::RUST.deallocate(ptr, len) };
        }
    }

    #[test]
    #[should_panic]
    fn prefix_borrow_rejects_out_of_range_metadata() {
        let mut storage = [0u8; 3];
        // SAFETY: this live initialized storage covers the constructor's range.
        let mut window = unsafe { Window::from_raw_parts(storage.as_mut_ptr(), storage.len()) };
        window.have = storage.len() + 1;
        let _ = window.as_slice();
    }

    #[test]
    fn window_init() {
        let window = alloc_window(2);
        assert_eq!(window.size(), 4);
        assert_eq!(window.have(), 0);
        assert!(!window.is_empty());
        let start = window.as_ptr();
        let size = window.size();
        let buffer_size = window.buf.len();
        let (ptr, len) = window.into_raw_parts();
        assert_eq!(ptr.cast_const(), start);
        assert!(len >= size); // >= because the impl is allowed to add padding to the internal buffer
        unsafe { crate::allocate::RUST.deallocate(ptr, buffer_size) }
    }

    #[test]
    fn extend_in_bounds() {
        let mut checksum = 0;

        let mut window = alloc_window(4);

        window.extend_adler32(&[1; 5], &mut checksum);
        assert_eq!(window.have, 5);
        assert_eq!(window.next, 5);

        let slice = &window.buf.as_slice()[..window.size()];
        assert_eq!(&[1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], slice);

        window.extend_adler32(&[2; 7], &mut checksum);
        assert_eq!(window.have, 12);
        assert_eq!(window.next, 12);

        let slice = &window.buf.as_slice()[..window.size()];
        assert_eq!(&[1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 0, 0, 0, 0], slice);

        assert_eq!(checksum, 6946835);

        unsafe {
            crate::allocate::RUST.deallocate(
                window.buf.as_mut_slice().as_mut_ptr(),
                window.buf.as_slice().len(),
            )
        }
    }

    #[test]
    fn extend_crosses_bounds() {
        let mut checksum = 0;

        let mut window = alloc_window(2);

        window.extend_adler32(&[1; 3], &mut checksum);
        assert_eq!(window.have, 3);
        assert_eq!(window.next, 3);

        let slice = &window.buf.as_slice()[..window.size()];
        assert_eq!(&[1, 1, 1, 0], slice);

        window.extend_adler32(&[2; 3], &mut checksum);
        assert_eq!(window.have, 4);
        assert_eq!(window.next, 2);

        let slice = &window.buf.as_slice()[..window.size()];
        assert_eq!(&[2, 2, 1, 2], slice);

        assert_eq!(checksum, 1769481);

        unsafe {
            crate::allocate::RUST.deallocate(
                window.buf.as_mut_slice().as_mut_ptr(),
                window.buf.as_slice().len(),
            )
        }
    }

    #[test]
    fn extend_out_of_bounds() {
        let mut checksum = 0;

        let mut window = alloc_window(3);

        // adds 9 numbers, that won't fit into a window of size 8
        window.extend_adler32(&[1, 2, 3, 4, 5, 6, 7, 8, 9], &mut checksum);
        assert_eq!(window.have, 8);
        assert_eq!(window.next, 0);

        let slice = &window.as_slice()[..window.size()];
        assert_eq!(&[2, 3, 4, 5, 6, 7, 8, 9], slice);

        assert_eq!(checksum, 10813485);

        unsafe {
            crate::allocate::RUST
                .deallocate(window.buf.as_mut_slice().as_mut_ptr(), window.buf.len())
        }
    }
}
