use super::Pending;
use core::mem::MaybeUninit;

#[test]
fn pending_copy_initializes_only_output_prefix_without_draining() {
    for length in [0, 1, 7, 8, 64, 65, 257] {
        let input: Vec<u8> = (0..length).map(|i| (i * 37 + 3) as u8).collect();
        for consumed in [0, length / 2, length] {
            let mut storage = vec![MaybeUninit::uninit(); length + 1];
            let mut pending =
                unsafe { Pending::from_raw_parts(storage.as_mut_ptr(), storage.len()) };
            pending.extend(&input);
            pending.advance(consumed);
            for capacity in [0, 1, 2, 7, 8, 16, 63, 64, 65, 256, 257, 512] {
                let expected = capacity.min(length - consumed);
                let mut output = vec![MaybeUninit::uninit(); capacity + 2];
                output[0].write(0x5a);
                for byte in &mut output[expected + 1..] {
                    byte.write(0xa5);
                }
                let copied = pending.copy_into(&mut output[1..capacity + 1]);
                assert_eq!(copied, expected);
                for (i, byte) in output[1..copied + 1].iter().enumerate() {
                    assert_eq!(unsafe { byte.assume_init() }, input[consumed + i]);
                }
                assert_eq!(unsafe { output[0].assume_init() }, 0x5a);
                for byte in &output[copied + 1..] {
                    assert_eq!(unsafe { byte.assume_init() }, 0xa5);
                }
                assert_eq!(pending.pending(), &input[consumed..]);
            }
        }
    }
}

#[test]
fn pending_output_accounting_preserves_drain_and_overflow_order() {
    let input = [3u8, 5, 7, 11, 13, 17, 19, 23];
    for amount in [0, 1, 7, 8] {
        for initial in [0, core::ffi::c_ulong::MAX - amount as core::ffi::c_ulong] {
            let mut storage = [MaybeUninit::uninit(); 8];
            let mut pending =
                unsafe { Pending::from_raw_parts(storage.as_mut_ptr(), storage.len()) };
            pending.extend(&input);
            let mut output = [MaybeUninit::new(0xa5u8); 18];
            for byte in &mut output[1..amount + 1] {
                *byte = MaybeUninit::uninit();
            }
            let start = output[1..17].as_mut_ptr().cast::<u8>();
            let mut next = start;
            let mut total = initial;
            let mut available = 16;
            unsafe {
                pending.flush_to_raw_output(&mut next, &mut total, &mut available, amount);
            }
            assert_eq!(next, start.wrapping_add(amount));
            assert_eq!(total, initial + amount as core::ffi::c_ulong);
            assert_eq!(available, 16 - amount as core::ffi::c_uint);
            assert_eq!(pending.pending(), &input[amount..]);
            for (index, byte) in output[1..amount + 1].iter().enumerate() {
                assert_eq!(unsafe { byte.assume_init() }, input[index]);
            }
            assert_eq!(unsafe { output[0].assume_init() }, 0xa5);
            for byte in &output[amount + 1..] {
                assert_eq!(unsafe { byte.assume_init() }, 0xa5);
            }
        }
    }

    let mut storage = [MaybeUninit::uninit(); 8];
    let mut pending = unsafe { Pending::from_raw_parts(storage.as_mut_ptr(), storage.len()) };
    pending.extend(&input);
    let mut output = [MaybeUninit::<u8>::uninit(); 1];
    let start = output.as_mut_ptr().cast::<u8>();
    let mut next = start;
    let mut total = core::ffi::c_ulong::MAX;
    let mut available = 1;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
        pending.flush_to_raw_output(&mut next, &mut total, &mut available, 1);
    }));
    assert_eq!(next, start.wrapping_add(1));
    assert_eq!(unsafe { output[0].assume_init() }, input[0]);
    if cfg!(debug_assertions) {
        assert!(result.is_err());
        assert_eq!(total, core::ffi::c_ulong::MAX);
        assert_eq!(available, 1);
        assert_eq!(pending.pending(), &input);
    } else {
        assert!(result.is_ok());
        assert_eq!(total, 0);
        assert_eq!(available, 0);
        assert_eq!(pending.pending(), &input[1..]);
    }
}

#[test]
fn bit_writer_output_flush_preserves_cache_and_zero_output() {
    use crate::deflate::bit_writer::BitWriter;

    let input = [3u8, 5, 7, 11];
    for consumed in [0, 1, 4] {
        for count in 0..=64u8 {
            let word = if count == 64 {
                0xfedc_ba98_7654_3210
            } else {
                0xfedc_ba98_7654_3210 & ((1u64 << count) - 1)
            };
            let mut expected = input[consumed..].to_vec();
            expected.extend_from_slice(&word.to_le_bytes()[..count as usize / 8]);
            for offered in [0, 1, 7, 8, 12, 16] {
                let amount = expected.len().min(offered);
                for initial in [0, core::ffi::c_ulong::MAX - amount as core::ffi::c_ulong] {
                    let mut storage = [MaybeUninit::uninit(); 32];
                    let mut pending =
                        unsafe { Pending::from_raw_parts(storage.as_mut_ptr(), storage.len()) };
                    pending.extend(&input);
                    pending.advance(consumed);
                    let mut writer = BitWriter::from_pending(pending);
                    writer.bit_buffer = word;
                    writer.bits_valid = count;
                    writer.bits_used = 3;
                    let mut output = [MaybeUninit::new(0xa5u8); 18];
                    for byte in &mut output[1..amount + 1] {
                        *byte = MaybeUninit::uninit();
                    }
                    let start = if offered == 0 {
                        core::ptr::null_mut()
                    } else {
                        output[1..17].as_mut_ptr().cast::<u8>()
                    };
                    let mut next = start;
                    let mut total = initial;
                    let mut available = offered as core::ffi::c_uint;
                    let copied = unsafe {
                        writer.flush_to_raw_output(&mut next, &mut total, &mut available)
                    };
                    assert_eq!(copied, amount);
                    assert_eq!(next, start.wrapping_add(amount));
                    assert_eq!(total, initial + amount as core::ffi::c_ulong);
                    assert_eq!(available as usize, offered - amount);
                    assert_eq!(writer.pending.pending(), &expected[amount..]);
                    assert_eq!(writer.bits_valid, count % 8);
                    assert_eq!(writer.bits_used, 3);
                    assert_eq!(
                        writer.bit_buffer,
                        word.checked_shr((count / 8 * 8) as u32).unwrap_or(0)
                    );
                    for (index, byte) in output[1..amount + 1].iter().enumerate() {
                        assert_eq!(unsafe { byte.assume_init() }, expected[index]);
                    }
                    assert_eq!(unsafe { output[0].assume_init() }, 0xa5);
                    for byte in &output[amount + 1..] {
                        assert_eq!(unsafe { byte.assume_init() }, 0xa5);
                    }
                }
            }
        }
    }

    let mut storage = [MaybeUninit::uninit(); 8];
    let pending = unsafe { Pending::from_raw_parts(storage.as_mut_ptr(), storage.len()) };
    let mut writer = BitWriter::from_pending(pending);
    writer.bit_buffer = 0x1234;
    writer.bits_valid = 16;
    let mut output = [MaybeUninit::<u8>::uninit(); 1];
    let start = output.as_mut_ptr().cast::<u8>();
    let mut next = start;
    let mut total = core::ffi::c_ulong::MAX;
    let mut available = 1;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
        writer.flush_to_raw_output(&mut next, &mut total, &mut available);
    }));
    assert_eq!(next, start.wrapping_add(1));
    assert_eq!(unsafe { output[0].assume_init() }, 0x34);
    assert_eq!(writer.bit_buffer, 0);
    assert_eq!(writer.bits_valid, 0);
    if cfg!(debug_assertions) {
        assert!(result.is_err());
        assert_eq!(total, core::ffi::c_ulong::MAX);
        assert_eq!(available, 1);
        assert_eq!(writer.pending.pending(), &[0x34, 0x12]);
    } else {
        assert!(result.is_ok());
        assert_eq!(total, 0);
        assert_eq!(available, 0);
        assert_eq!(writer.pending.pending(), &[0x12]);
    }
}

#[test]
fn bit_writer_output_schedules_preserve_prefix_and_remaining_stream() {
    use crate::deflate::bit_writer::BitWriter;

    for length in [0, 1, 4, 65, 257] {
        let input: Vec<u8> = (0..length).map(|i| (i * 37 + 3) as u8).collect();
        for consumed in [0, length / 2, length] {
            for count in [0, 1, 7, 8, 15, 16, 63, 64u8] {
                let word = if count == 64 {
                    0xfedc_ba98_7654_3210
                } else {
                    0xfedc_ba98_7654_3210 & ((1u64 << count) - 1)
                };
                let mut expected = input[consumed..].to_vec();
                expected.extend_from_slice(&word.to_le_bytes()[..count as usize / 8]);
                let singles: Vec<usize> = (0..expected.len() + 3).flat_map(|_| [0, 1]).collect();
                let mut delayed = vec![0; 4097];
                delayed.push(usize::MAX);
                for offers in [
                    vec![],
                    vec![0, 0, 0],
                    vec![0, 1, 0, 2, 0],
                    vec![0, 1, 0, 7, 0, usize::MAX, 0, usize::MAX],
                    singles,
                    delayed,
                ] {
                    let expected_written = offers
                        .iter()
                        .fold(0, |n, &offer| n + offer.min(expected.len() - n));
                    let supplied: u128 = offers.iter().map(|&offer| offer as u128).sum();
                    assert_eq!(
                        expected_written,
                        supplied.min(expected.len() as u128) as usize
                    );
                    let capacity = length + 16;
                    let mut output = vec![MaybeUninit::new(0xa5u8); capacity + 2];
                    for byte in &mut output[1..expected_written + 1] {
                        *byte = MaybeUninit::uninit();
                    }
                    let written = {
                        let mut storage = vec![MaybeUninit::uninit(); capacity];
                        let mut pending =
                            unsafe { Pending::from_raw_parts(storage.as_mut_ptr(), storage.len()) };
                        pending.extend(&input);
                        pending.advance(consumed);
                        let mut writer = BitWriter::from_pending(pending);
                        writer.bit_buffer = word;
                        writer.bits_valid = count;
                        let start = output[1..].as_mut_ptr().cast::<u8>();
                        let mut next = start;
                        let initial_total =
                            core::ffi::c_ulong::MAX - expected.len() as core::ffi::c_ulong;
                        let mut total = initial_total;
                        let mut written = 0;
                        for &request in &offers {
                            let offered = request.min(capacity - written);
                            let mut available = offered as core::ffi::c_uint;
                            let copied = unsafe {
                                writer.flush_to_raw_output(&mut next, &mut total, &mut available)
                            };
                            assert_eq!(copied, offered.min(expected.len() - written));
                            written += copied;
                            assert_eq!(next, start.wrapping_add(written));
                            assert_eq!(total, initial_total + written as core::ffi::c_ulong);
                            assert_eq!(available as usize, offered - copied);
                            assert_eq!(writer.pending.pending(), &expected[written..]);
                            assert_eq!(writer.bits_valid, count % 8);
                            assert_eq!(
                                writer.bit_buffer,
                                word.checked_shr((count / 8 * 8) as u32).unwrap_or(0)
                            );
                        }
                        written
                    };
                    assert_eq!(written, expected_written);
                    for (i, byte) in output[1..written + 1].iter().enumerate() {
                        assert_eq!(unsafe { byte.assume_init() }, expected[i]);
                    }
                    assert_eq!(unsafe { output[0].assume_init() }, 0xa5);
                    for byte in &output[written + 1..] {
                        assert_eq!(unsafe { byte.assume_init() }, 0xa5);
                    }
                }
            }
        }
    }
}

#[test]
fn owned_pending_survives_return_partial_drain_clone_and_recovery() {
    fn allocated(capacity: usize) -> Pending<'static> {
        let storage = vec![MaybeUninit::<u8>::uninit(); capacity].into_boxed_slice();
        let ptr = Box::into_raw(storage).cast::<MaybeUninit<u8>>();
        unsafe { Pending::from_raw_parts(ptr, capacity) }
    }

    fn reclaim(pending: Pending<'static>) {
        let (ptr, capacity) = pending.into_owned_raw_parts();
        unsafe {
            drop(Box::from_raw(core::ptr::slice_from_raw_parts_mut(
                ptr, capacity,
            )));
        }
    }

    for capacity in [0, 1, 16, 257, 131072] {
        let bytes: Vec<u8> = (0..capacity).map(|i| (i * 37 + 3) as u8).collect();
        let mut pending = allocated(capacity);
        assert!(pending.pending().is_empty());
        let initial = capacity / 2;
        pending.extend(&bytes[..initial]);
        let consumed = initial / 2;
        pending.advance(consumed);
        pending.extend(&bytes[initial..]);
        let removed = pending.pending.min(3);
        pending.rewind(removed);
        let expected = &bytes[consumed..capacity - removed];
        assert_eq!(pending.pending(), expected);
        let storage = vec![MaybeUninit::<u8>::uninit(); capacity].into_boxed_slice();
        let ptr = Box::into_raw(storage).cast::<u8>();
        let mut copy = unsafe { pending.clone_to(ptr) };
        reclaim(pending);
        assert_eq!(copy.pending(), expected);
        copy.advance(expected.len());
        assert!(copy.pending().is_empty());
        assert_eq!(copy.remaining(), capacity);
        copy.extend(&bytes);
        assert_eq!(copy.pending(), bytes);
        copy.reset_keep();
        assert!(copy.pending().is_empty());
        assert_eq!(copy.remaining(), capacity);
        reclaim(copy);
    }
}

#[test]
fn pending_bit_serializers_match_independent_bit_sequence() {
    fn clean(word: u64, count: u8) -> u64 {
        if count == 64 {
            word
        } else {
            word & ((1u64 << count) - 1)
        }
    }
    fn bits(word: u64, count: u8) -> Vec<bool> {
        (0..count).map(|i| (word >> i) & 1 != 0).collect()
    }
    fn word(bits: &[bool]) -> u64 {
        bits.iter()
            .enumerate()
            .fold(0, |value, (i, &bit)| value | ((bit as u64) << i))
    }
    fn bytes(bits: &[bool]) -> Vec<u8> {
        bits.chunks(8).map(|chunk| word(chunk) as u8).collect()
    }
    for initial_count in 0..=64 {
        for len in 0..=64 {
            for consumed in [0, 1, 3] {
                let mut allocation = [MaybeUninit::new(0xa5); 21];
                let mut pending =
                    unsafe { Pending::from_raw_parts(allocation.as_mut_ptr().add(1), 19) };
                pending.extend(&[0x5a, 0x3c, 0xe7]);
                pending.advance(consumed);
                let initial_word = clean(0xfedc_ba98_7654_3210, initial_count);
                let value = clean(0x0123_4567_89ab_cdef, len);
                let mut all_bits = bits(initial_word, initial_count);
                all_bits.extend(bits(value, len));
                let emitted = if all_bits.len() >= 64 { 64 } else { 0 };
                let mut cached = initial_word;
                let mut count = initial_count;
                pending.send_bits(&mut cached, &mut count, value, len);
                let mut expected = [0x5a, 0x3c, 0xe7][consumed..].to_vec();
                expected.extend(bytes(&all_bits[..emitted]));
                assert_eq!(pending.pending(), expected);
                assert_eq!(count as usize, all_bits.len() - emitted);
                assert_eq!(cached, word(&all_bits[emitted..]));

                pending.flush_bits(&mut cached, &mut count);
                let flushed = all_bits.len() / 8 * 8;
                expected.extend(bytes(&all_bits[emitted..flushed]));
                assert_eq!(pending.pending(), expected);
                assert_eq!(count as usize, all_bits.len() - flushed);
                assert_eq!(cached, word(&all_bits[flushed..]));

                let mut used = 0;
                pending.align_bits(&mut cached, &mut count, &mut used);
                expected.extend(bytes(&all_bits[flushed..]));
                assert_eq!(pending.pending(), expected);
                assert_eq!((cached, count), (0, 0));
                assert_eq!(
                    used as usize,
                    if all_bits.len() % 8 == 0 {
                        8
                    } else {
                        all_bits.len() % 8
                    }
                );
                let start = if consumed == 3 { 0 } else { consumed };
                let mut expected_storage = [0xa5u8; 21];
                expected_storage[1..4].copy_from_slice(&[0x5a, 0x3c, 0xe7]);
                expected_storage[1 + start..1 + start + expected.len()].copy_from_slice(&expected);
                for (actual, expected) in allocation.iter().zip(expected_storage) {
                    assert_eq!(unsafe { actual.assume_init() }, expected);
                }
            }
        }
    }
}

#[test]
fn owned_stored_frame_matches_wire_bytes_and_storage_guards() {
    let input: Vec<u8> = (0..65536).map(|i| (i * 37 + 11) as u8).collect();
    for initial_count in 0..=64 {
        let initial_word = if initial_count == 64 {
            0xfedc_ba98_7654_3210
        } else {
            0xfedc_ba98_7654_3210 & ((1u64 << initial_count) - 1)
        };
        for last in [false, true] {
            let mut framing: Vec<bool> = (0..initial_count)
                .map(|i| (initial_word >> i) & 1 != 0)
                .collect();
            framing.extend([last, false, false]);
            let framing: Vec<u8> = framing
                .chunks(8)
                .map(|chunk| {
                    chunk
                        .iter()
                        .enumerate()
                        .fold(0, |byte, (i, &bit)| byte | ((bit as u8) << i))
                })
                .collect();
            for length in [0u16, 1, 257, 65535] {
                for consumed in [0, 1, 3] {
                    let capacity = 3 + framing.len() + 4 + length as usize;
                    let mut allocation = vec![MaybeUninit::new(0xa5); capacity + 2];
                    let mut pending = unsafe {
                        Pending::from_raw_parts(allocation.as_mut_ptr().add(1), capacity)
                    };
                    pending.extend(&[0x5a, 0x3c, 0xe7]);
                    pending.advance(consumed);
                    let (mut word, mut count, mut used) = (initial_word, initial_count, 0);
                    #[cfg(feature = "ZLIB_DEBUG")]
                    let (mut compressed, mut sent) = (0, 0);
                    pending.emit_stored_frame(
                        &mut word,
                        &mut count,
                        &mut used,
                        &input,
                        1..1 + length as usize,
                        last,
                        #[cfg(feature = "ZLIB_DEBUG")]
                        &mut compressed,
                        #[cfg(feature = "ZLIB_DEBUG")]
                        &mut sent,
                    );
                    let mut expected = [0x5a, 0x3c, 0xe7][consumed..].to_vec();
                    expected.extend_from_slice(&framing);
                    expected.extend_from_slice(&length.to_le_bytes());
                    expected.extend_from_slice(&(!length).to_le_bytes());
                    expected.extend_from_slice(&input[1..1 + length as usize]);
                    assert_eq!(pending.pending(), expected);
                    assert_eq!((word, count, used), (0, 0, (initial_count + 2) % 8 + 1));
                    let out = if consumed == 3 { 0 } else { consumed };
                    let mut expected_storage = vec![0xa5; capacity + 2];
                    expected_storage[1..4].copy_from_slice(&[0x5a, 0x3c, 0xe7]);
                    expected_storage[1 + out..1 + out + expected.len()].copy_from_slice(&expected);
                    for (actual, expected) in allocation.iter().zip(expected_storage) {
                        assert_eq!(unsafe { actual.assume_init() }, expected);
                    }
                }
            }
        }
    }
}

#[test]
fn owned_fixed_frame_matches_rfc_code_bits_and_storage_guards() {
    let records = [0, 0, 0, 0, 0, 143, 0, 0, 144, 0, 0, 255, 1, 0, 0];
    for initial_count in 0..=64 {
        let initial_word = if initial_count == 64 {
            0xfedc_ba98_7654_3210
        } else {
            0xfedc_ba98_7654_3210 & ((1u64 << initial_count) - 1)
        };
        for last in [false, true] {
            let mut wire: Vec<bool> = (0..initial_count)
                .map(|i| (initial_word >> i) & 1 != 0)
                .collect();
            wire.extend([last, true, false]);
            for (code, width) in [
                (0x30, 8),
                (0xbf, 8),
                (0x190, 9),
                (0x1ff, 9),
                (1, 7),
                (0, 5),
                (0, 7),
            ] {
                wire.extend((0..width).rev().map(|bit| (code >> bit) & 1 != 0));
            }
            let as_word = |bits: &[bool]| {
                bits.iter()
                    .enumerate()
                    .fold(0u64, |value, (i, &bit)| value | ((bit as u64) << i))
            };
            for consumed in [0, 1, 3] {
                let mut allocation = [MaybeUninit::new(0xa5); 37];
                let mut pending =
                    unsafe { Pending::from_raw_parts(allocation.as_mut_ptr().add(1), 35) };
                pending.extend(&[0x5a, 0x3c, 0xe7]);
                pending.advance(consumed);
                let (mut word, mut count) = (initial_word, initial_count);
                #[cfg(feature = "ZLIB_DEBUG")]
                let mut sent = 0;
                pending.emit_fixed_frame(
                    &mut word,
                    &mut count,
                    &records,
                    last,
                    #[cfg(feature = "ZLIB_DEBUG")]
                    &mut sent,
                );
                let emitted = wire.len() / 64 * 64;
                let mut expected = [0x5a, 0x3c, 0xe7][consumed..].to_vec();
                expected.extend(wire[..emitted].chunks(8).map(|bits| as_word(bits) as u8));
                assert_eq!(pending.pending(), expected);
                assert_eq!(count as usize, wire.len() - emitted);
                assert_eq!(word, as_word(&wire[emitted..]));
                let out = if consumed == 3 { 0 } else { consumed };
                let mut expected_storage = [0xa5; 37];
                expected_storage[1..4].copy_from_slice(&[0x5a, 0x3c, 0xe7]);
                expected_storage[1 + out..1 + out + expected.len()].copy_from_slice(&expected);
                for (actual, expected) in allocation.iter().zip(expected_storage) {
                    assert_eq!(unsafe { actual.assume_init() }, expected);
                }
            }
        }
    }
}

#[test]
fn stored_lengths_cover_all_sixteen_bit_values() {
    for length in 0..=u16::MAX {
        let (first, second) = super::super::stored_block::lengths(length);
        assert_eq!(first, length.to_le_bytes());
        assert_eq!(second, (!length).to_le_bytes());
    }
}

#[test]
fn stored_body_matches_original_extends_and_partial_failure_order() {
    for length in [0, 1, 255, 256, 257, 8191, 8192, 32768, 65535] {
        let bytes: Vec<u8> = (0..length).map(|index| (index * 17 + 3) as u8).collect();
        for capacity in [0, 1, 2, 3, 4, length + 3, length + 4] {
            for consumed in [0, 1] {
                let run = |new: bool| {
                    let mut allocation = vec![MaybeUninit::new(0xa5); capacity + 4];
                    let mut pending = unsafe {
                        Pending::from_raw_parts(allocation.as_mut_ptr().add(1), capacity + 2)
                    };
                    pending.extend(&[0x5a, 0x3c]);
                    pending.advance(consumed);
                    #[cfg(feature = "ZLIB_DEBUG")]
                    let (mut compressed, mut sent) = (16usize, 24usize);
                    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        if new {
                            pending.emit_stored_block(
                                &bytes,
                                #[cfg(feature = "ZLIB_DEBUG")]
                                &mut compressed,
                                #[cfg(feature = "ZLIB_DEBUG")]
                                &mut sent,
                            );
                        } else {
                            let stored_len = bytes.len() as u16;
                            pending.extend(&stored_len.to_le_bytes());
                            pending.extend(&(!stored_len).to_le_bytes());
                            #[cfg(feature = "ZLIB_DEBUG")]
                            {
                                compressed += 32;
                                sent += 32;
                            }
                            if stored_len > 0 {
                                pending.extend(&bytes);
                                #[cfg(feature = "ZLIB_DEBUG")]
                                {
                                    compressed += (stored_len << 3) as usize;
                                    sent += (stored_len << 3) as usize;
                                }
                            }
                        }
                    }));
                    let metadata = (pending.out, pending.pending);
                    let actual = pending.pending().to_vec();
                    let all: Vec<u8> = allocation
                        .iter()
                        .map(|b| unsafe { b.assume_init() })
                        .collect();
                    #[cfg(feature = "ZLIB_DEBUG")]
                    let counters = (compressed, sent);
                    #[cfg(not(feature = "ZLIB_DEBUG"))]
                    let counters = ();
                    (result.is_ok(), metadata, actual, all, counters)
                };
                assert_eq!(
                    run(true),
                    run(false),
                    "length={length} capacity={capacity} consumed={consumed}"
                );
            }
        }
    }
}

fn storage(pending: &Pending<'_>) -> Vec<u8> {
    pending
        .buf
        .as_slice()
        .iter()
        .map(|byte| unsafe { byte.assume_init() })
        .collect()
}

#[test]
fn pending_append_initializes_uninitialized_storage_and_keeps_guards() {
    let source: [u8; 258] = core::array::from_fn(|index| (index * 17 + 3) as u8);
    for length in [0, 1, 7, 8, 15, 16, 31, 32, 63, 64, 255, 256, 258] {
        let mut allocation = [MaybeUninit::<u8>::uninit(); 260];
        allocation[0].write(0xa5);
        allocation[length + 1].write(0x5a);
        {
            let mut pending =
                unsafe { Pending::from_raw_parts(allocation.as_mut_ptr().add(1), length) };
            let middle = length / 2;
            pending.extend(&source[..middle]);
            pending.extend(&source[middle..length]);
            assert_eq!(pending.pending(), &source[..length]);
            assert_eq!(pending.remaining(), 0);
        }
        assert_eq!(unsafe { allocation[0].assume_init() }, 0xa5);
        assert_eq!(unsafe { allocation[length + 1].assume_init() }, 0x5a);
    }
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
