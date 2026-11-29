use super::{BitWriter, Pending};
use core::mem::MaybeUninit;

#[test]
fn owned_bit_writer_survives_return_flush_align_and_recovery() {
    fn allocated() -> BitWriter<'static> {
        let storage = vec![MaybeUninit::<u8>::uninit(); 32].into_boxed_slice();
        let ptr = Box::into_raw(storage).cast::<MaybeUninit<u8>>();
        let mut pending = unsafe { Pending::from_raw_parts(ptr, 32) };
        pending.extend(&[0x10, 0x20, 0x30]);
        pending.advance(1);
        BitWriter::from_pending(pending)
    }
    fn resumed(mut writer: BitWriter<'static>, value: u64, count: u8) -> BitWriter<'static> {
        writer.send_bits(0x0123_4567_89ab_cdef, 64);
        writer.send_bits(value, count);
        writer.flush_bits();
        writer
    }
    for count in 0..=64u8 {
        let value = 0xfedc_ba98_7654_3210 & u64::MAX.checked_shr(64 - count as u32).unwrap_or(0);
        let mut writer = resumed(allocated(), value, count);
        writer.emit_align();
        let mut expected = vec![0x20, 0x30];
        expected.extend(0x0123_4567_89ab_cdefu64.to_le_bytes());
        expected.extend_from_slice(&value.to_le_bytes()[..(count as usize).div_ceil(8)]);
        assert_eq!(writer.pending.pending(), expected);
        assert_eq!((writer.bit_buffer, writer.bits_valid), (0, 0));
        #[cfg(feature = "ZLIB_DEBUG")]
        {
            assert_eq!(writer.bits_sent, (64 + count as usize).next_multiple_of(8));
            assert_eq!(writer.compressed_len, 0);
        }
        let pending = writer.into_pending();
        assert_eq!(pending.pending(), expected);
        let (ptr, capacity) = pending.into_owned_raw_parts();
        unsafe {
            drop(Box::from_raw(core::ptr::slice_from_raw_parts_mut(
                ptr, capacity,
            )));
        }
    }
}

#[test]
fn bit_flush_preserves_partial_bits_and_pending_prefix() {
    for count in 0..=64u8 {
        for value in [0, u64::MAX, 0x0123_4567_89ab_cdef, 0xa55a_a55a_a55a_a55a] {
            let word = value & u64::MAX.checked_shr(64 - count as u32).unwrap_or(0);
            let mut storage = [MaybeUninit::new(0xcd); 32];
            let emitted = (count / 8) as usize;
            {
                let pending =
                    unsafe { Pending::from_raw_parts(storage.as_mut_ptr(), storage.len()) };
                let mut writer = BitWriter::from_pending(pending);
                writer.pending.extend(&[0xa5, 0x5a]);
                writer.pending.advance(1);
                writer.bit_buffer = word;
                writer.bits_valid = count;
                writer.bits_used = 3;

                writer.flush_bits();

                assert_eq!(writer.pending.pending()[0], 0x5a);
                assert_eq!(
                    &writer.pending.pending()[1..],
                    &word.to_le_bytes()[..emitted]
                );
                let residual = word.checked_shr((8 * emitted) as u32).unwrap_or(0);
                assert_eq!(writer.bit_buffer, residual);
                assert_eq!(writer.bits_valid, count % 8);
                assert_eq!(writer.bits_used, 3);

                writer.flush_bits();
                assert_eq!(writer.pending.pending().len(), emitted + 1);
                assert_eq!(writer.bit_buffer, residual);
                assert_eq!(writer.bits_valid, count % 8);

                writer.send_bits(1, 1);
                writer.emit_align();
                assert_eq!(
                    writer.pending.pending()[emitted + 1],
                    (residual | (1 << (count % 8))) as u8
                );
                assert_eq!(writer.pending.pending().len(), emitted + 2);
                assert_eq!(writer.bit_buffer, 0);
                assert_eq!(writer.bits_valid, 0);
            }
            assert!(storage[emitted + 3..]
                .iter()
                .all(|byte| unsafe { byte.assume_init() } == 0xcd));
        }
    }
}

#[test]
fn bit_alignment_pads_and_resets_for_reuse() {
    for count in 0..=64u8 {
        for value in [0, u64::MAX, 0x0123_4567_89ab_cdef, 0xa55a_a55a_a55a_a55a] {
            let word = value & u64::MAX.checked_shr(64 - count as u32).unwrap_or(0);
            let mut storage = [MaybeUninit::new(0xcd); 32];
            let emitted = (count as usize).div_ceil(8);
            {
                let pending =
                    unsafe { Pending::from_raw_parts(storage.as_mut_ptr(), storage.len()) };
                let mut writer = BitWriter::from_pending(pending);
                writer.pending.extend(&[0x5a]);
                writer.bit_buffer = word;
                writer.bits_valid = count;

                writer.emit_align();

                assert_eq!(writer.pending.pending()[0], 0x5a);
                assert_eq!(
                    &writer.pending.pending()[1..],
                    &word.to_le_bytes()[..emitted]
                );
                assert_eq!(writer.bits_used, if count % 8 == 0 { 8 } else { count % 8 });
                assert_eq!(writer.bit_buffer, 0);
                assert_eq!(writer.bits_valid, 0);

                writer.send_bits(5, 3);
                writer.emit_align();
                assert_eq!(writer.pending.pending()[emitted + 1], 5);
                assert_eq!(writer.pending.pending().len(), emitted + 2);
                assert_eq!(writer.bits_used, 3);
                assert_eq!(writer.bit_buffer, 0);
                assert_eq!(writer.bits_valid, 0);
            }
            assert!(storage[emitted + 2..]
                .iter()
                .all(|byte| unsafe { byte.assume_init() } == 0xcd));
        }
    }
}

#[test]
fn bit_flush_capacity_failure_preserves_register_state() {
    for align in [false, true] {
        let mut storage = [MaybeUninit::new(0xcd); 1];
        let pending = unsafe { Pending::from_raw_parts(storage.as_mut_ptr(), storage.len()) };
        let mut writer = BitWriter::from_pending(pending);
        writer.pending.extend(&[0x5a]);
        writer.bit_buffer = 0x1ff;
        writer.bits_valid = 9;
        writer.bits_used = 3;
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if align {
                writer.emit_align();
            } else {
                writer.flush_bits();
            }
        }));
        assert!(result.is_err());
        assert_eq!(writer.pending.pending(), &[0x5a]);
        assert_eq!(writer.bit_buffer, 0x1ff);
        assert_eq!(writer.bits_valid, 9);
        assert_eq!(writer.bits_used, 3);
    }
}
