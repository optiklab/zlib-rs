use super::Pending;
use core::mem::MaybeUninit;

fn storage(pending: &Pending<'_>) -> Vec<u8> {
    pending
        .buf
        .as_slice()
        .iter()
        .map(|byte| unsafe { byte.assume_init() })
        .collect()
}

#[test]
fn pending_segments_survive_drain_append_rewind_and_reset() {
    let first: [u8; 16] = core::array::from_fn(|index| 0x10 + index as u8);
    let second: [u8; 16] = core::array::from_fn(|index| 0x80 + index as u8);
    for capacity in 0..=16 {
        for initial in 0..=capacity {
            for consumed in 0..=initial {
                let append_start = if consumed == initial { 0 } else { initial };
                for added in 0..=capacity - append_start {
                    let length = initial - consumed + added;
                    for removed in [0, length / 2, length] {
                        let mut allocation = [MaybeUninit::new(0xa5); 16];
                        let mut pending =
                            unsafe { Pending::from_raw_parts(allocation.as_mut_ptr(), capacity) };
                        pending.extend(&first[..initial]);
                        pending.advance(consumed);
                        pending.extend(&second[..added]);
                        let mut expected = first[consumed..initial].to_vec();
                        expected.extend_from_slice(&second[..added]);
                        assert_eq!(pending.pending(), expected);
                        pending.rewind(removed);
                        expected.truncate(length - removed);
                        assert_eq!(pending.pending(), expected);

                        let mut expected_storage = vec![0xa5; capacity];
                        expected_storage[..initial].copy_from_slice(&first[..initial]);
                        expected_storage[append_start..append_start + added]
                            .copy_from_slice(&second[..added]);
                        assert_eq!(storage(&pending), expected_storage);
                        if expected.is_empty() {
                            assert_eq!(pending.remaining(), capacity);
                        } else {
                            let start = if consumed == initial { 0 } else { consumed };
                            assert_eq!(pending.remaining(), capacity - start - expected.len());
                        }

                        pending.reset_keep();
                        assert_eq!(storage(&pending), expected_storage);
                        pending.extend(&first[..capacity]);
                        assert_eq!(pending.pending(), &first[..capacity]);
                    }
                }
            }
        }
    }
}

#[test]
fn rejected_pending_operations_preserve_metadata_and_storage() {
    let mut allocation = [MaybeUninit::new(0xa5); 8];
    let mut pending = unsafe { Pending::from_raw_parts(allocation.as_mut_ptr(), allocation.len()) };
    pending.extend(b"abcde");
    pending.advance(4);
    let before = storage(&pending);
    let metadata = (pending.out, pending.pending);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        pending.extend(b"1234");
    }));
    assert!(result.is_err());
    assert_eq!((pending.out, pending.pending), metadata);
    assert_eq!(storage(&pending), before);
    assert_eq!(pending.pending(), b"e");

    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        pending.rewind(2);
    }));
    assert!(result.is_err());
    assert_eq!((pending.out, pending.pending), metadata);
    assert_eq!(storage(&pending), before);
}
