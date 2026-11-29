use core::mem::MaybeUninit;

#[test]
fn send_preserves_exact_pending_prefix_bits_and_storage_frame() {
    for count in 0..=64u8 {
        for width in 0..=64u8 {
            for (prefix, field) in [
                (0, 0),
                (u64::MAX, u64::MAX),
                (0x0123_4567_89ab_cdef, 0xfedc_ba98_7654_3210),
                (0xa55a_a55a_a55a_a55a, 0x5aa5_5aa5_5aa5_5aa5),
            ] {
                for out in [0, 3] {
                    let before = prefix & u64::MAX.checked_shr(64 - count as u32).unwrap_or(0);
                    let value = field & u64::MAX.checked_shr(64 - width as u32).unwrap_or(0);
                    let expected = before as u128 | (value as u128) << count;
                    let total = count + width;
                    let emitted = if total >= 64 { 8 } else { 0 };
                    let mut storage = [MaybeUninit::new(0xcd); 16];
                    storage[out].write(0x5a);
                    let mut pending = 1;
                    let mut word = before;
                    let mut bits = count;
                    super::send_pending(
                        &mut storage[..out + 1 + emitted],
                        out,
                        &mut pending,
                        &mut word,
                        &mut bits,
                        value,
                        width,
                    );
                    assert_eq!(pending, 1 + emitted);
                    assert_eq!(bits, total - 8 * emitted as u8);
                    assert_eq!(
                        word,
                        if emitted == 0 {
                            expected as u64
                        } else {
                            (expected >> 64) as u64
                        }
                    );
                    // Every cell was initialized before the call.
                    let bytes = storage.map(|byte| unsafe { byte.assume_init() });
                    assert_eq!(bytes[out], 0x5a);
                    assert_eq!(
                        &bytes[out + 1..out + 1 + emitted],
                        &expected.to_le_bytes()[..emitted]
                    );
                    assert!(bytes[..out].iter().all(|&byte| byte == 0xcd));
                    assert!(bytes[out + 1 + emitted..].iter().all(|&byte| byte == 0xcd));
                }
            }
        }
    }
}

#[test]
fn insufficient_capacity_preserves_prepare_before_write_order() {
    for count in [0, 1, 63, 64] {
        let before = u64::MAX.checked_shr(64 - count as u32).unwrap_or(0);
        let width = if count == 64 { 1 } else { 64 - count };
        let mut storage = [MaybeUninit::new(0xcd); 8];
        let mut pending = 1;
        let mut word = before;
        let mut bits = count;
        let rejected = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            super::send_pending(
                &mut storage,
                0,
                &mut pending,
                &mut word,
                &mut bits,
                1,
                width,
            );
        }));
        assert!(rejected.is_err());
        assert_eq!((pending, bits), (1, count));
        assert_eq!(
            word,
            if count == 64 {
                before
            } else {
                before | (1 << count)
            }
        );
        // Every cell was initialized before the call.
        assert!(storage
            .iter()
            .all(|byte| unsafe { byte.assume_init() } == 0xcd));
    }
}
