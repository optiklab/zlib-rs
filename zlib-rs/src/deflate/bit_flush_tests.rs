use super::{BitWriter, Pending};
use core::mem::MaybeUninit;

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
