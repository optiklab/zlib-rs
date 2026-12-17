use super::{BitWriter, Pending};
use core::mem::MaybeUninit;

#[test]
fn bit_overflow_matches_wide_field_packing() {
    for count in 0..=64u8 {
        for width in 64 - count..=64 {
            for (prefix, field) in [
                (0, 0),
                (u64::MAX, u64::MAX),
                (0x0123_4567_89ab_cdef, 0xfedc_ba98_7654_3210),
                (0xa55a_a55a_a55a_a55a, 0x5aa5_5aa5_5aa5_5aa5),
            ] {
                let before = prefix & u64::MAX.checked_shr(64 - count as u32).unwrap_or(0);
                let value = field & u64::MAX.checked_shr(64 - width as u32).unwrap_or(0);
                let expected = before as u128 + (value as u128) * (1u128 << count);
                let total = count + width;
                let emitted = (total as usize).div_ceil(8);
                let mut storage = [MaybeUninit::new(0xcd); 24];
                {
                    let pending =
                        unsafe { Pending::from_raw_parts(storage.as_mut_ptr(), storage.len()) };
                    let mut writer = BitWriter::from_pending(pending);
                    writer.pending.extend(&[0x5a]);
                    writer.bit_buffer = before;
                    writer.bits_valid = count;
                    writer.bits_used = 3;
                    #[cfg(feature = "ZLIB_DEBUG")]
                    {
                        writer.bits_sent = 13;
                        writer.compressed_len = 9;
                    }

                    writer.send_bits(value, width);

                    assert_eq!(writer.bit_buffer, (expected >> 64) as u64);
                    assert_eq!(writer.bits_valid, total - 64);
                    assert_eq!(writer.bits_used, 3);
                    assert_eq!(writer.pending.pending()[0], 0x5a);
                    assert_eq!(&writer.pending.pending()[1..], &expected.to_le_bytes()[..8]);
                    #[cfg(feature = "ZLIB_DEBUG")]
                    {
                        assert_eq!(writer.bits_sent, 13 + width as usize);
                        assert_eq!(writer.compressed_len, 9);
                    }

                    writer.flush_bits();
                    writer.emit_align();
                    assert_eq!(
                        &writer.pending.pending()[1..],
                        &expected.to_le_bytes()[..emitted]
                    );
                    assert_eq!(writer.bit_buffer, 0);
                    assert_eq!(writer.bits_valid, 0);
                }
                assert!(storage[emitted + 1..]
                    .iter()
                    .all(|byte| unsafe { byte.assume_init() } == 0xcd));
            }
        }
    }
}

#[test]
fn bit_overflow_capacity_failure_keeps_existing_mutation_order() {
    for count in [0, 1, 63, 64] {
        let before = u64::MAX.checked_shr(64 - count as u32).unwrap_or(0);
        let width = if count == 64 { 1 } else { 64 - count };
        let mut storage = [MaybeUninit::new(0xcd); 1];
        let pending = unsafe { Pending::from_raw_parts(storage.as_mut_ptr(), storage.len()) };
        let mut writer = BitWriter::from_pending(pending);
        writer.pending.extend(&[0x5a]);
        writer.bit_buffer = before;
        writer.bits_valid = count;
        writer.bits_used = 3;
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            writer.send_bits(1, width);
        }));
        assert!(result.is_err());
        assert_eq!(writer.pending.pending(), &[0x5a]);
        assert_eq!(
            writer.bit_buffer,
            if count == 64 {
                before
            } else {
                before | (1 << count)
            }
        );
        assert_eq!(writer.bits_valid, count);
        assert_eq!(writer.bits_used, 3);
    }
}
