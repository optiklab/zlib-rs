use super::{sym_buf::SymBuf, symbol_buffer, symbol_tally, Value};

#[test]
fn state_block_initialization_resets_matches_and_uninitialized_symbol_storage() {
    use core::mem::MaybeUninit;

    for capacity in [1, 2, 128, 32768] {
        let mut storage = vec![MaybeUninit::<u8>::uninit(); capacity * 3 + 2];
        storage[0].write(0xA5);
        storage[capacity * 3 + 1].write(0x5A);
        let mut literal = [Value::new(u16::MAX, 91); 300];
        let mut distance = [Value::new(u16::MAX, 92); 35];
        let mut codes = [Value::new(u16::MAX, 93); 23];
        let (mut optimal, mut fixed) = (usize::MAX, usize::MAX);
        let mut matches = u8::MAX;
        {
            let mut buffer =
                unsafe { SymBuf::from_raw_parts(storage.as_mut_ptr().add(1).cast(), capacity) };
            assert!(buffer.is_empty());
            assert!(buffer.as_bytes().is_empty());
            buffer.initialize_state_block(
                &mut literal,
                &mut distance,
                &mut codes,
                &mut optimal,
                &mut fixed,
                &mut matches,
            );
            assert_eq!((optimal, fixed, matches), (0, 0, 0));
            buffer.push_lit(37);
            assert_eq!(buffer.as_bytes(), &[0, 0, 37]);
            matches = 2;
            buffer.initialize_state_block(
                &mut literal,
                &mut distance,
                &mut codes,
                &mut optimal,
                &mut fixed,
                &mut matches,
            );
            assert!(buffer.is_empty());
            assert!(buffer.as_bytes().is_empty());
            assert_eq!(matches, 0);
        }
        assert_eq!(literal[256].a, 1);
        assert_eq!(literal[299], Value::new(u16::MAX, 91));
        assert_eq!(distance[34], Value::new(u16::MAX, 92));
        assert_eq!(codes[22], Value::new(u16::MAX, 93));
        for byte in &storage[1..capacity * 3 + 1] {
            assert_eq!(unsafe { byte.assume_init() }, 0);
        }
        assert_eq!(unsafe { storage[0].assume_init() }, 0xA5);
        assert_eq!(unsafe { storage[capacity * 3 + 1].assume_init() }, 0x5A);
    }
}

#[test]
fn owned_literal_tally_preserves_storage_and_flush_boundary() {
    use core::mem::MaybeUninit;

    for capacity in [1, 2, 128, 32768] {
        let mut storage = vec![MaybeUninit::<u8>::uninit(); capacity * 3 + 2];
        storage[0].write(0xA5);
        storage[capacity * 3 + 1].write(0x5A);
        let mut literal = [Value::new(0, 91); 300];
        let mut distance = [Value::new(0, 92); 35];
        let mut codes = [Value::new(0, 93); 23];
        let (mut optimal, mut fixed) = (0, 0);
        {
            let mut buffer =
                unsafe { SymBuf::from_raw_parts(storage.as_mut_ptr().add(1).cast(), capacity) };
            buffer.clear();
            assert!(buffer.as_bytes().is_empty());
            buffer.initialize_block(
                &mut literal,
                &mut distance,
                &mut codes,
                &mut optimal,
                &mut fixed,
            );
            for index in 0..capacity - 1 {
                let byte = (index * 37) as u8;
                assert_eq!(buffer.tally_lit(&mut literal, byte), index == capacity - 2);
                assert_eq!(buffer.as_bytes().len(), (index + 1) * 3);
                assert_eq!(&buffer.as_bytes()[index * 3..], &[0, 0, byte]);
            }
            assert!(buffer
                .iter()
                .enumerate()
                .all(|(i, record)| record == (0, (i * 37) as u8)));
        }
        assert_eq!(
            literal[..286]
                .iter()
                .map(|value| value.a as usize)
                .sum::<usize>(),
            capacity
        );
        assert_eq!(literal[256].a, 1);
        assert!(literal.iter().all(|value| value.b == 91));
        assert_eq!(literal[299], Value::new(0, 91));
        for byte in &storage[(capacity - 1) * 3 + 1..capacity * 3 + 1] {
            assert_eq!(unsafe { byte.assume_init() }, 0);
        }
        assert_eq!(unsafe { storage[0].assume_init() }, 0xA5);
        assert_eq!(unsafe { storage[capacity * 3 + 1].assume_init() }, 0x5A);
    }
}

#[test]
fn owned_match_tally_preserves_storage_histograms_and_saturation() {
    use core::mem::MaybeUninit;

    for dist in [1, 255, 256, 257, 32768 - super::MIN_LOOKAHEAD] {
        for len in [0, 1, 254, 255] {
            for initial_matches in [0u8, 254, 255] {
                let mut storage = [MaybeUninit::<u8>::uninit(); 11];
                storage[0].write(0xA5);
                storage[10].write(0x5A);
                let mut literal = [Value::new(0, 91); 300];
                let mut distance = [Value::new(0, 92); 35];
                let mut codes = [Value::new(0, 93); 23];
                let (mut optimal, mut fixed) = (0, 0);
                let mut matches = initial_matches;
                {
                    let mut buffer =
                        unsafe { SymBuf::from_raw_parts(storage.as_mut_ptr().add(1).cast(), 3) };
                    buffer.initialize_block(
                        &mut literal,
                        &mut distance,
                        &mut codes,
                        &mut optimal,
                        &mut fixed,
                    );
                    assert!(!buffer.tally_match(
                        &mut literal,
                        &mut distance,
                        &mut matches,
                        32768,
                        dist,
                        len
                    ));
                    assert!(buffer.tally_lit(&mut literal, 37));
                    assert_eq!(
                        buffer.as_bytes(),
                        &[(dist % 256) as u8, (dist / 256) as u8, len as u8, 0, 0, 37]
                    );
                    assert_eq!(
                        buffer.iter().collect::<Vec<_>>(),
                        [(dist as u16, len as u8), (0, 37)]
                    );
                }
                assert_eq!(matches, initial_matches.saturating_add(1));
                assert_eq!(literal[256].a, 1);
                assert_eq!(literal[37].a, 1);
                assert_eq!(
                    literal[257..286]
                        .iter()
                        .map(|value| value.a as usize)
                        .sum::<usize>(),
                    1
                );
                assert_eq!(
                    distance[..30]
                        .iter()
                        .map(|value| value.a as usize)
                        .sum::<usize>(),
                    1
                );
                assert!(literal.iter().all(|value| value.b == 91));
                assert!(distance.iter().all(|value| value.b == 92));
                assert_eq!(literal[299], Value::new(0, 91));
                assert_eq!(distance[34], Value::new(0, 92));
                for byte in &storage[7..10] {
                    assert_eq!(unsafe { byte.assume_init() }, 0);
                }
                assert_eq!(unsafe { storage[0].assume_init() }, 0xA5);
                assert_eq!(unsafe { storage[10].assume_init() }, 0x5A);
            }
        }
    }
}

#[test]
fn owned_symbol_clone_preserves_partial_initialization_and_independence() {
    use core::mem::MaybeUninit;

    for initialize in [false, true] {
        let mut source = [MaybeUninit::<u8>::uninit(); 11];
        let mut destination = [MaybeUninit::<u8>::uninit(); 11];
        source[0].write(0xA5);
        source[1].write(37);
        source[10].write(0x5A);
        destination[0].write(0xC3);
        destination[10].write(0x3C);
        let mut literal = [Value::new(0, 0); 286];
        let mut distance = [Value::new(0, 0); 30];
        let mut codes = [Value::new(0, 0); 19];
        let (mut optimal, mut fixed) = (0, 0);
        {
            let mut buffer =
                unsafe { SymBuf::from_raw_parts(source.as_mut_ptr().add(1).cast(), 3) };
            if initialize {
                buffer.initialize_block(
                    &mut literal,
                    &mut distance,
                    &mut codes,
                    &mut optimal,
                    &mut fixed,
                );
                assert!(!buffer.tally_lit(&mut literal, 37));
            }
            let copy = unsafe { buffer.clone_to(destination.as_mut_ptr().add(1).cast()) };
            assert_eq!(copy.as_bytes(), buffer.as_bytes());
            if initialize {
                assert_eq!(copy.as_bytes(), &[0, 0, 37]);
            } else {
                assert!(copy.is_empty());
            }
        }
        assert_eq!(
            unsafe { destination[1].assume_init() },
            if initialize { 0 } else { 37 }
        );
        if initialize {
            assert_eq!(unsafe { destination[3].assume_init() }, 37);
        }
        {
            let mut copy =
                unsafe { SymBuf::from_raw_parts(destination.as_mut_ptr().add(1).cast(), 3) };
            copy.clear();
            assert!(copy.is_empty());
        }
        assert_eq!(
            unsafe { source[1].assume_init() },
            if initialize { 0 } else { 37 }
        );
        if initialize {
            assert_eq!(unsafe { source[3].assume_init() }, 37);
        }
        for byte in &destination[1..10] {
            assert_eq!(unsafe { byte.assume_init() }, 0);
        }
        assert_eq!(unsafe { source[0].assume_init() }, 0xA5);
        assert_eq!(unsafe { source[10].assume_init() }, 0x5A);
        assert_eq!(unsafe { destination[0].assume_init() }, 0xC3);
        assert_eq!(unsafe { destination[10].assume_init() }, 0x3C);
    }
}

#[test]
fn owned_huffman_batch_respects_window_and_symbol_capacity() {
    use core::mem::MaybeUninit;

    for budget in [1, 2, 255, 512, 513, 32767] {
        for available in [1, 2, 255, 512] {
            let mut input: Vec<u8> = (0..512).map(|i| (i * 37) as u8).collect();
            let original = input.clone();
            let capacity = (budget + 1) * 3;
            let mut storage = vec![MaybeUninit::<u8>::uninit(); capacity + 2];
            storage[0].write(0xA5);
            storage[capacity + 1].write(0x5A);
            let mut literal = [Value::new(0, 91); 286];
            let mut distance = [Value::new(0, 92); 30];
            let mut codes = [Value::new(0, 93); 19];
            let (mut optimal, mut fixed) = (0, 0);
            let (mut start, mut remaining) = (0, available);
            {
                let window =
                    unsafe { super::window::Window::from_raw_parts(input.as_mut_ptr(), 8) };
                let mut buffer = unsafe {
                    SymBuf::from_raw_parts(storage.as_mut_ptr().add(1).cast(), budget + 1)
                };
                buffer.initialize_block(
                    &mut literal,
                    &mut distance,
                    &mut codes,
                    &mut optimal,
                    &mut fixed,
                );
                let flush =
                    buffer.huff_batch(window.filled(), &mut literal, &mut remaining, &mut start);
                assert_eq!(start, available.min(budget));
                assert_eq!(remaining, available - start);
                assert_eq!(flush, budget <= available);
                assert_eq!(
                    buffer.iter().collect::<Vec<_>>(),
                    original[..start]
                        .iter()
                        .map(|&byte| (0, byte))
                        .collect::<Vec<_>>()
                );
                assert_eq!(window.filled(), original);
            }
            assert_eq!(input, original);
            assert_eq!(
                literal.iter().map(|v| v.a as usize).sum::<usize>(),
                start + 1
            );
            assert_eq!(literal[256].a, 1);
            assert!(literal.iter().all(|v| v.b == 91));
            for byte in &storage[3 * start + 1..capacity + 1] {
                assert_eq!(unsafe { byte.assume_init() }, 0);
            }
            assert_eq!(unsafe { storage[0].assume_init() }, 0xA5);
            assert_eq!(unsafe { storage[capacity + 1].assume_init() }, 0x5A);
        }
    }
}

#[test]
fn owned_rle_batch_preserves_consumed_input_and_storage_tail() {
    use core::mem::MaybeUninit;

    for repeated in [false, true] {
        for budget in [1, 2, 5, 513] {
            for (available, initial_matches) in [1, 2, 261, 262, 512]
                .into_iter()
                .flat_map(|available| [0u8, 1, 254, 255].map(|matches| (available, matches)))
            {
                let mut input: Vec<u8> = (0..512)
                    .map(|i| if repeated { 37 } else { (i * 37) as u8 })
                    .collect();
                let original = input.clone();
                let capacity = (budget + 1) * 3;
                let mut storage = vec![MaybeUninit::<u8>::uninit(); capacity + 2];
                storage[0].write(0xA5);
                storage[capacity + 1].write(0x5A);
                let mut literal = [Value::new(0, 0); 286];
                let mut distance = [Value::new(0, 0); 30];
                let mut codes = [Value::new(0, 0); 19];
                let (mut optimal, mut fixed) = (0, 0);
                let (mut start, mut remaining, mut prior, mut matches) =
                    (0, available, 0, initial_matches);
                let filled;
                {
                    let window =
                        unsafe { super::window::Window::from_raw_parts(input.as_mut_ptr(), 8) };
                    let mut buffer = unsafe {
                        SymBuf::from_raw_parts(storage.as_mut_ptr().add(1).cast(), budget + 1)
                    };
                    buffer.initialize_block(
                        &mut literal,
                        &mut distance,
                        &mut codes,
                        &mut optimal,
                        &mut fixed,
                    );
                    let flush = buffer.rle_batch(
                        window.filled(),
                        512,
                        32768,
                        &mut literal,
                        &mut distance,
                        &mut matches,
                        &mut remaining,
                        &mut start,
                        &mut prior,
                    );
                    filled = buffer.as_bytes().len();
                    assert!(start > 0 && start <= available && prior < 3);
                    assert_eq!(remaining, available - start);
                    assert_eq!(flush, filled == capacity - 3);
                    assert!(flush || remaining < 262);
                    let mut decoded = Vec::new();
                    let mut emitted_matches = 0u8;
                    for (dist, byte) in buffer.iter() {
                        if dist == 0 {
                            decoded.push(byte);
                        } else {
                            emitted_matches = emitted_matches.saturating_add(1);
                            for _ in 0..usize::from(byte) + 3 {
                                decoded.push(decoded[decoded.len() - usize::from(dist)]);
                            }
                        }
                    }
                    assert_eq!(decoded, original[..start]);
                    assert_eq!(matches, initial_matches.saturating_add(emitted_matches));
                    assert_eq!(window.filled(), original);
                }
                assert_eq!(input, original);
                assert_eq!(
                    literal.iter().map(|v| v.a as usize).sum::<usize>(),
                    filled / 3 + 1
                );
                assert_eq!(literal[256].a, 1);
                assert!(distance.iter().map(|v| v.a as usize).sum::<usize>() <= filled / 3);
                for byte in &storage[filled + 1..capacity + 1] {
                    assert_eq!(unsafe { byte.assume_init() }, 0);
                }
                assert_eq!(unsafe { storage[0].assume_init() }, 0xA5);
                assert_eq!(unsafe { storage[capacity + 1].assume_init() }, 0x5A);
            }
        }
    }
}

#[test]
fn huff_producers_match_literal_tally_across_input_and_block_boundaries() {
    for start in [0, 1, 17] {
        for size in [1, 2, 255, 256, 257, 777] {
            for (capacity, batched) in [
                (2, false),
                (2, true),
                (5, false),
                (5, true),
                (32, false),
                (32, true),
            ] {
                let mut window = vec![0xee; start + size];
                for index in 0..size {
                    window[start + index] = (index * 37) as u8;
                }
                let mut actual_bytes = vec![0xa5; capacity * 3 + 4];
                let mut expected_bytes = actual_bytes.clone();
                let mut literal = [Value::new(0, 91); 300];
                let mut expected_literal = literal;
                let mut distance = [Value::new(0, 92); 30];
                let mut codes = [Value::new(0, 93); 19];
                let (mut optimal, mut fixed) = (0, 0);
                let (mut cursor, mut remaining) = (start, size);
                let (mut expected_cursor, mut expected_remaining) = (cursor, remaining);
                {
                    // SAFETY: disjoint allocations each enclose the live capacity * 3 bytes.
                    let (mut actual, mut expected) = unsafe {
                        (
                            SymBuf::from_raw_parts(actual_bytes.as_mut_ptr().add(2), capacity),
                            SymBuf::from_raw_parts(expected_bytes.as_mut_ptr().add(2), capacity),
                        )
                    };
                    actual.initialize_block(
                        &mut literal,
                        &mut distance,
                        &mut codes,
                        &mut optimal,
                        &mut fixed,
                    );
                    expected.initialize_block(
                        &mut expected_literal,
                        &mut distance,
                        &mut codes,
                        &mut optimal,
                        &mut fixed,
                    );
                    while remaining > 0 {
                        let expected_flush = loop {
                            let byte = window[expected_cursor];
                            let flush = expected.tally_lit(&mut expected_literal, byte);
                            expected_remaining -= 1;
                            expected_cursor += 1;
                            if !batched || flush || expected_remaining == 0 {
                                break flush;
                            }
                        };
                        let flush = if batched {
                            actual.huff_batch(&window, &mut literal, &mut remaining, &mut cursor)
                        } else {
                            actual.huff_step(&window, &mut literal, &mut remaining, &mut cursor)
                        };
                        assert_eq!(flush, expected_flush);
                        assert_eq!((cursor, remaining), (expected_cursor, expected_remaining));
                        assert_eq!(actual.as_bytes(), expected.as_bytes());
                        assert!(actual.iter().all(|(distance, _)| distance == 0));
                        assert!(literal
                            .iter()
                            .zip(&expected_literal)
                            .all(|(a, b)| (a.a, a.b) == (b.a, b.b)));
                        if flush {
                            actual.initialize_block(
                                &mut literal,
                                &mut distance,
                                &mut codes,
                                &mut optimal,
                                &mut fixed,
                            );
                            expected.initialize_block(
                                &mut expected_literal,
                                &mut distance,
                                &mut codes,
                                &mut optimal,
                                &mut fixed,
                            );
                        }
                    }
                }
                assert_eq!(actual_bytes, expected_bytes);
                assert_eq!(&actual_bytes[..2], &[0xa5; 2]);
                assert_eq!(&actual_bytes[capacity * 3 + 2..], &[0xa5; 2]);
            }
        }
    }
}

#[test]
fn rle_batch_matches_stepwise_fill_and_flush_boundaries() {
    for start in [0, 1, 17] {
        for size in [1, 2, 3, 257, 258, 259, 261, 262, 263, 520, 777] {
            for capacity in [2, 5, 32] {
                for alternating in [false, true] {
                    let mut window = vec![0x51; start + size + 258];
                    for index in 0..size {
                        window[start + index] = if alternating {
                            (index % 2) as u8
                        } else {
                            (index / 263) as u8
                        };
                    }
                    let mut actual_bytes = vec![0xa5; capacity * 3 + 4];
                    let mut expected_bytes = actual_bytes.clone();
                    let mut literal = [Value::new(0, 91); 600];
                    let mut distance = [Value::new(0, 92); 64];
                    let mut bit_lengths = [Value::new(0, 93); 40];
                    let mut expected_literal = literal;
                    let mut expected_distance = distance;
                    let mut expected_bit_lengths = bit_lengths;
                    let (mut optimal, mut fixed) = (0, 0);
                    let (mut expected_optimal, mut expected_fixed) = (0, 0);
                    let (mut cursor, mut remaining, mut prior, mut matches) = (start, size, 2, 254);
                    let (mut expected_cursor, mut expected_remaining) = (cursor, remaining);
                    let (mut expected_prior, mut expected_matches) = (prior, matches);
                    {
                        // SAFETY: the two disjoint live allocations each enclose capacity * 3 bytes.
                        let (mut actual, mut expected) = unsafe {
                            (
                                SymBuf::from_raw_parts(actual_bytes.as_mut_ptr().add(2), capacity),
                                SymBuf::from_raw_parts(
                                    expected_bytes.as_mut_ptr().add(2),
                                    capacity,
                                ),
                            )
                        };
                        actual.initialize_block(
                            &mut literal,
                            &mut distance,
                            &mut bit_lengths,
                            &mut optimal,
                            &mut fixed,
                        );
                        expected.initialize_block(
                            &mut expected_literal,
                            &mut expected_distance,
                            &mut expected_bit_lengths,
                            &mut expected_optimal,
                            &mut expected_fixed,
                        );
                        while remaining > 0 {
                            let expected_flush = loop {
                                let flush = expected.rle_step(
                                    &window,
                                    window.len(),
                                    32768,
                                    &mut expected_literal,
                                    &mut expected_distance,
                                    &mut expected_matches,
                                    &mut expected_remaining,
                                    &mut expected_cursor,
                                    &mut expected_prior,
                                );
                                if flush || expected_remaining < super::MIN_LOOKAHEAD {
                                    break flush;
                                }
                            };
                            let flush = actual.rle_batch(
                                &window,
                                window.len(),
                                32768,
                                &mut literal,
                                &mut distance,
                                &mut matches,
                                &mut remaining,
                                &mut cursor,
                                &mut prior,
                            );
                            assert_eq!(flush, expected_flush);
                            assert_eq!(
                                (cursor, remaining, prior, matches),
                                (
                                    expected_cursor,
                                    expected_remaining,
                                    expected_prior,
                                    expected_matches
                                )
                            );
                            assert_eq!(actual.as_bytes(), expected.as_bytes());
                            assert!(literal
                                .iter()
                                .zip(&expected_literal)
                                .all(|(a, b)| (a.a, a.b) == (b.a, b.b)));
                            assert!(distance.iter().zip(&expected_distance).all(|(a, b)| (
                                a.a, a.b
                            ) == (
                                b.a, b.b
                            )));
                            if flush {
                                actual.initialize_block(
                                    &mut literal,
                                    &mut distance,
                                    &mut bit_lengths,
                                    &mut optimal,
                                    &mut fixed,
                                );
                                expected.initialize_block(
                                    &mut expected_literal,
                                    &mut expected_distance,
                                    &mut expected_bit_lengths,
                                    &mut expected_optimal,
                                    &mut expected_fixed,
                                );
                            }
                        }
                    }
                    assert_eq!(actual_bytes, expected_bytes);
                    assert_eq!(&actual_bytes[..2], &[0xa5; 2]);
                    assert_eq!(&actual_bytes[capacity * 3 + 2..], &[0xa5; 2]);
                }
            }
        }
    }
}

#[test]
fn rle_step_preserves_input_history_across_block_resets() {
    for start in [0, 1, 17] {
        for size in [1, 2, 3, 4, 257, 258, 259, 775] {
            for capacity in [2, 5, 32] {
                for initial_prior in [0, 2] {
                    for alternating in [false, true] {
                        let input: Vec<_> = (0..size)
                            .map(|index| {
                                if index == size - 1 || (alternating && index % 2 == 1) {
                                    0x52
                                } else {
                                    0x51
                                }
                            })
                            .collect();
                        let mut window = vec![0x80; start + size + 258];
                        window[start..start + size].copy_from_slice(&input);
                        let mut decoded = Vec::new();
                        if start > 0 {
                            window[start - 1] = 0x51;
                            decoded.push(0x51);
                        }
                        let origin = decoded.len();
                        let mut allocation = vec![0xa5; capacity * 3 + 4];
                        let mut literal = [Value::new(0, 91); 600];
                        let mut distance = [Value::new(0, 92); 64];
                        let mut bit_lengths = [Value::new(0, 93); 40];
                        let (mut optimal, mut fixed) = (0, 0);
                        let (mut cursor, mut remaining, mut prior) = (start, size, initial_prior);
                        let mut matches = 254u8;
                        {
                            // SAFETY: the live region has capacity * 3 exclusive bytes between guards.
                            let mut buffer = unsafe {
                                SymBuf::from_raw_parts(allocation.as_mut_ptr().add(2), capacity)
                            };
                            buffer.initialize_block(
                                &mut literal,
                                &mut distance,
                                &mut bit_lengths,
                                &mut optimal,
                                &mut fixed,
                            );
                            while remaining > 0 {
                                let length = if remaining >= 3
                                    && cursor > 0
                                    && window[cursor - 1] == window[cursor]
                                    && window[cursor] == window[cursor + 1]
                                {
                                    window[cursor..cursor + remaining.min(258)]
                                        .iter()
                                        .take_while(|&&byte| byte == window[cursor - 1])
                                        .count()
                                } else {
                                    prior
                                };
                                let record = if length >= 3 {
                                    (1, (length - 3) as u8)
                                } else {
                                    (0, window[cursor])
                                };
                                let count = if length >= 3 { length } else { 1 };
                                let expected_matches = if length >= 3 {
                                    matches.saturating_add(1)
                                } else {
                                    matches
                                };
                                let before = (cursor, remaining);
                                let flush = buffer.rle_step(
                                    &window,
                                    window.len(),
                                    32768,
                                    &mut literal,
                                    &mut distance,
                                    &mut matches,
                                    &mut remaining,
                                    &mut cursor,
                                    &mut prior,
                                );
                                assert_eq!(buffer.iter().last(), Some(record));
                                assert_eq!(
                                    (cursor, remaining),
                                    (before.0 + count, before.1 - count)
                                );
                                assert_eq!(prior, if length >= 3 { 0 } else { length });
                                assert_eq!(matches, expected_matches);
                                assert_eq!(flush, buffer.should_flush_block());
                                let records = buffer.iter().collect::<Vec<_>>();
                                assert_eq!(
                                    literal[..286]
                                        .iter()
                                        .map(|value| value.a as usize)
                                        .sum::<usize>(),
                                    records.len() + 1
                                );
                                assert_eq!(
                                    distance[..30]
                                        .iter()
                                        .map(|value| value.a as usize)
                                        .sum::<usize>(),
                                    records.iter().filter(|record| record.0 != 0).count()
                                );
                                if record.0 == 0 {
                                    decoded.push(record.1);
                                } else {
                                    for _ in 0..record.1 as usize + 3 {
                                        decoded.push(decoded[decoded.len() - record.0 as usize]);
                                    }
                                }
                                assert_eq!(&decoded[origin..], &input[..cursor - start]);
                                if flush {
                                    buffer.initialize_block(
                                        &mut literal,
                                        &mut distance,
                                        &mut bit_lengths,
                                        &mut optimal,
                                        &mut fixed,
                                    );
                                }
                            }
                        }
                        assert_eq!(&decoded[origin..], &input);
                        assert_eq!(&allocation[..2], &[0xa5; 2]);
                        assert_eq!(&allocation[capacity * 3 + 2..], &[0xa5; 2]);
                    }
                }
            }
        }
    }
}

#[test]
fn record_iterator_preserves_chunks_size_count_and_exhaustion() {
    for length in 0usize..=257 {
        let bytes: Vec<_> = (0..length).map(|index| (index * 73 + 165) as u8).collect();
        let mut reference = bytes.chunks_exact(3).map(symbol_buffer::record);
        let mut actual = symbol_buffer::iter(&bytes);
        for _ in 0..length / 3 + 2 {
            assert_eq!(actual.size_hint(), reference.size_hint());
            assert_eq!(actual.next(), reference.next());
        }
        for consumed in 0..length / 3 + 2 {
            let mut iterator = symbol_buffer::iter(&bytes);
            for _ in 0..consumed {
                let _ = iterator.next();
            }
            assert_eq!(iterator.count(), (length / 3).saturating_sub(consumed));
        }
    }
    assert_eq!(
        symbol_buffer::iter(&[0, 0, 0, 255, 255, 255, 0, 128, 255, 1, 0, 0]).collect::<Vec<_>>(),
        [(0, 0), (65535, 255), (32768, 255), (1, 0)]
    );
}

#[test]
fn match_append_rejection_preserves_bytes_and_metadata() {
    for (length, initial) in [(0, 0), (1, 0), (2, 0), (5, 3), (6, 6), (6, 9)] {
        let mut bytes = vec![0xa5; length];
        let before = bytes.clone();
        let mut filled = initial;
        let rejected = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            symbol_buffer::matched(&mut bytes, &mut filled, 0x1234, 255);
        }));
        assert!(rejected.is_err());
        assert_eq!(filled, initial);
        assert_eq!(bytes, before);
    }
}

#[test]
fn literal_tally_tracks_records_and_preserves_the_reserved_slot() {
    for capacity in [2, 3, 8, 32768] {
        let mut allocation = vec![0xa5; capacity * 3 + 4];
        let mut literal = [Value::new(17, 91); 600];
        let mut distance = [Value::new(23, 92); 64];
        let mut bit_lengths = [Value::new(29, 93); 40];
        let mut optimal = usize::MAX;
        let mut fixed = usize::MAX;
        {
            // SAFETY: the live region has capacity * 3 exclusive bytes between the guards.
            let mut buffer =
                unsafe { SymBuf::from_raw_parts(allocation.as_mut_ptr().add(2), capacity) };
            buffer.initialize_block(
                &mut literal,
                &mut distance,
                &mut bit_lengths,
                &mut optimal,
                &mut fixed,
            );
            assert!(buffer.is_empty());
            assert_eq!((optimal, fixed), (0, 0));
            assert_eq!(literal[256].a, 1);
            assert!(distance[..30].iter().all(|value| value.a == 0));
            assert!(bit_lengths[..19].iter().all(|value| value.a == 0));
            for index in 0..capacity - 1 {
                assert_eq!(
                    buffer.tally_lit(&mut literal, index as u8),
                    index == capacity - 2
                );
            }
            assert!(buffer.should_flush_block());
            let mut histogram = [0u16; 286];
            histogram[256] = 1;
            let records = buffer.iter().collect::<Vec<_>>();
            assert_eq!(records.len(), capacity - 1);
            for (index, &(distance, byte)) in records.iter().enumerate() {
                assert_eq!((distance, byte), (0, index as u8));
                histogram[byte as usize] += 1;
            }
            for (node, count) in histogram.into_iter().enumerate() {
                assert_eq!(literal[node].a, count);
            }
        }
        assert!(literal.iter().all(|value| value.b == 91));
        assert!(literal[286..].iter().all(|value| value.a == 17));
        assert!(distance.iter().all(|value| value.b == 92));
        assert!(distance[30..].iter().all(|value| value.a == 23));
        assert!(bit_lengths.iter().all(|value| value.b == 93));
        assert!(bit_lengths[19..].iter().all(|value| value.a == 29));
        assert_eq!(&allocation[..2], &[0xa5; 2]);
        assert_eq!(&allocation[capacity * 3 - 1..capacity * 3 + 2], &[0; 3]);
        assert_eq!(&allocation[capacity * 3 + 2..], &[0xa5; 2]);
    }
}

#[test]
fn literal_histogram_ignores_match_length_bytes_and_survives_reinitialization() {
    let mut allocation = [0xa5; 28];
    let mut literal = [Value::new(17, 91); 600];
    let mut distance = [Value::new(23, 92); 64];
    let mut bit_lengths = [Value::new(29, 93); 40];
    let (mut optimal, mut fixed) = (usize::MAX, usize::MAX);
    {
        // SAFETY: the live 24-byte region is exclusively accessed through buffer.
        let mut buffer = unsafe { SymBuf::from_raw_parts(allocation.as_mut_ptr().add(2), 8) };
        for byte in [0, 7, 255] {
            buffer.initialize_block(
                &mut literal,
                &mut distance,
                &mut bit_lengths,
                &mut optimal,
                &mut fixed,
            );
            assert!(!buffer.tally_lit(&mut literal, byte));
            buffer.push_dist(1, byte);
            let length_symbol = super::trees_tbl::LENGTH_CODE[byte as usize] as usize + 257;
            assert!(!buffer.finish_match(&mut literal, &mut distance, byte as usize, 0));
            assert!(!buffer.tally_lit(&mut literal, 9));
            assert!(!buffer.tally_lit(&mut literal, byte));
            assert_eq!(
                buffer.iter().collect::<Vec<_>>(),
                vec![(0, byte), (1, byte), (0, 9), (0, byte)]
            );
            for (index, value) in literal[..256].iter().enumerate() {
                assert_eq!(
                    value.a,
                    if index == byte as usize {
                        2
                    } else if index == 9 {
                        1
                    } else {
                        0
                    }
                );
            }
            assert_eq!((literal[256].a, literal[length_symbol].a), (1, 1));
            assert_eq!(distance[0].a, 1);
            assert!(distance[1..30].iter().all(|value| value.a == 0));
            assert_eq!((optimal, fixed), (0, 0));
            optimal = 71;
            fixed = 64;
        }
    }
    assert_eq!(&allocation[..2], &[0xa5; 2]);
    assert_eq!(&allocation[14..26], &[0; 12]);
    assert_eq!(&allocation[26..], &[0xa5; 2]);
}

#[test]
fn match_tally_tracks_mixed_records_and_the_reserved_slot() {
    for capacity in [2, 3, 8, 32768] {
        for (mixed, composed) in [(false, false), (true, false), (false, true), (true, true)] {
            let mut allocation = vec![0xa5; capacity * 3 + 4];
            let mut literal = [Value::new(17, 91); 600];
            let mut distance = [Value::new(23, 92); 64];
            let mut bit_lengths = [Value::new(29, 93); 40];
            let (mut optimal, mut fixed) = (usize::MAX, usize::MAX);
            let mut expected_literal = [0u16; 286];
            let mut expected_distance = [0u16; 30];
            let mut matches = 0u8;
            let mut expected_matches = 0usize;
            expected_literal[256] = 1;
            {
                // SAFETY: the live region has capacity * 3 exclusive bytes between the guards.
                let mut buffer =
                    unsafe { SymBuf::from_raw_parts(allocation.as_mut_ptr().add(2), capacity) };
                buffer.initialize_block(
                    &mut literal,
                    &mut distance,
                    &mut bit_lengths,
                    &mut optimal,
                    &mut fixed,
                );
                for index in 0..capacity - 1 {
                    let flush = if mixed && index % 3 == 1 {
                        expected_literal[255] += 1;
                        buffer.tally_lit(&mut literal, 255)
                    } else {
                        let maximum = if composed { 32506 } else { 32768 };
                        let (dist, len, length_symbol, distance_symbol) =
                            [(1, 0, 257, 0), (maximum, 255, 285, 29), (256, 254, 284, 15)]
                                [index % 3];
                        expected_literal[length_symbol] += 1;
                        expected_distance[distance_symbol] += 1;
                        if composed {
                            expected_matches += 1;
                            buffer.tally_match(
                                &mut literal,
                                &mut distance,
                                &mut matches,
                                32768,
                                dist,
                                len,
                            )
                        } else {
                            buffer.push_dist(dist as u16, len as u8);
                            buffer.finish_match(&mut literal, &mut distance, len, dist - 1)
                        }
                    };
                    assert_eq!(flush, index == capacity - 2);
                }
                assert_eq!(matches, expected_matches.min(255) as u8);
                assert!(buffer.should_flush_block());
                assert_eq!(buffer.iter().count(), capacity - 1);
            }
            for (node, count) in expected_literal.into_iter().enumerate() {
                assert_eq!(literal[node].a, count);
            }
            for (node, count) in expected_distance.into_iter().enumerate() {
                assert_eq!(distance[node].a, count);
            }
            assert!(literal.iter().all(|value| value.b == 91));
            assert!(distance.iter().all(|value| value.b == 92));
            assert!(literal[286..].iter().all(|value| value.a == 17));
            assert!(distance[30..].iter().all(|value| value.a == 23));
            assert_eq!((optimal, fixed), (0, 0));
            assert_eq!(&allocation[..2], &[0xa5; 2]);
            assert_eq!(&allocation[capacity * 3 - 1..capacity * 3 + 2], &[0; 3]);
            assert_eq!(&allocation[capacity * 3 + 2..], &[0xa5; 2]);
        }
    }
}

#[test]
fn match_transition_preserves_failure_order_and_wide_input_checks() {
    for (capacity, dist, len) in [
        (0, 1, 7),
        (1, 1, 7),
        (2, 1, 7),
        (6, 0, 7),
        (6, 32507, 7),
        (6, 65537, 7),
        (6, 1, 256),
        (6, 1, 65536),
    ] {
        let mut bytes = vec![0; capacity];
        let mut filled = 0;
        let mut literal = [Value::new(0, 91); 286];
        literal[256].a = 1;
        let mut distance = [Value::new(0, 92); 30];
        let mut matches = 254;
        let rejected = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            symbol_tally::matched(
                &mut bytes,
                &mut filled,
                &mut literal,
                &mut distance,
                &mut matches,
                32768,
                (dist, len),
            );
        }));
        assert!(
            rejected.is_err(),
            "capacity={capacity}, distance={dist}, length={len}"
        );
        if capacity >= 3 {
            assert_eq!((filled, matches), (3, 255));
            assert_eq!(&bytes[..3], &[dist as u8, (dist >> 8) as u8, len as u8]);
            assert!(bytes[3..].iter().all(|&byte| byte == 0));
        } else {
            assert_eq!((filled, matches), (0, 254));
            assert!(bytes.iter().all(|&byte| byte == 0));
        }
        for (index, value) in literal.iter().enumerate() {
            assert_eq!((value.a, value.b), (u16::from(index == 256), 91));
        }
        assert!(distance.iter().all(|value| (value.a, value.b) == (0, 92)));
    }
}

#[test]
fn native_record_iteration_matches_original_little_endian_decoding() {
    for high in 0..=255u8 {
        let mut allocation = [0xa5; 257 * 3 + 4];
        let records = {
            // SAFETY: the live 771-byte region is exclusively accessed through buffer.
            let mut buffer = unsafe { SymBuf::from_raw_parts(allocation.as_mut_ptr().add(2), 257) };
            buffer.clear();
            for low in 0..=255u8 {
                buffer.push_dist(u16::from_le_bytes([low, high]), low ^ high);
            }
            assert!(buffer.should_flush_block());
            buffer.iter().collect::<Vec<_>>()
        };
        let original = allocation[2..770]
            .chunks_exact(3)
            .map(|chunk| (u16::from_le_bytes([chunk[0], chunk[1]]), chunk[2]))
            .collect::<Vec<_>>();
        assert_eq!(records, original);
        for (low, record) in records.into_iter().enumerate() {
            assert_eq!(
                record,
                (u16::from_le_bytes([low as u8, high]), low as u8 ^ high)
            );
        }
        assert_eq!(&allocation[..2], &[0xa5; 2]);
        assert_eq!(&allocation[770..773], &[0; 3]);
        assert_eq!(&allocation[773..], &[0xa5; 2]);
    }
}

#[test]
fn reset_clears_storage_and_discards_previous_metadata() {
    for length in 0..=17 {
        let mut bytes = vec![0xa5; length];
        let mut filled = usize::MAX;
        symbol_buffer::reset(&mut bytes, &mut filled);
        assert_eq!(filled, 0);
        assert!(bytes.iter().all(|&byte| byte == 0));
    }
}

#[test]
fn literal_append_preserves_existing_record_tail_and_guards() {
    for byte in 0..=255 {
        let mut allocation = [0xa5; 16];
        let mut filled = 0;
        let bytes = &mut allocation[2..14];
        symbol_buffer::reset(bytes, &mut filled);
        bytes[..3].copy_from_slice(&[0x34, 0x12, 7]);
        filled = 3;
        symbol_buffer::literal(bytes, &mut filled, byte);
        assert_eq!(filled, 6);
        assert_eq!(&bytes[..6], &[0x34, 0x12, 7, 0, 0, byte]);
        assert_eq!(&bytes[6..], &[0; 6]);
        assert_eq!(&allocation[..2], &[0xa5; 2]);
        assert_eq!(&allocation[14..], &[0xa5; 2]);
    }
}

#[test]
fn native_symbol_buffer_clears_reuses_and_reaches_flush_boundary() {
    let mut allocation = [0xa5; 28];
    {
        // SAFETY: the 24-byte region is live and exclusively accessed through buffer.
        let mut buffer = unsafe { SymBuf::from_raw_parts(allocation.as_mut_ptr().add(2), 8) };
        buffer.clear();
        buffer.push_dist(0x1234, 7);
        buffer.push_lit(255);
        assert_eq!(
            buffer.iter().collect::<Vec<_>>(),
            vec![(0x1234, 7), (0, 255)]
        );
        buffer.clear();
        assert!(buffer.is_empty());
        buffer.push_lit(0);
        assert_eq!(buffer.iter().collect::<Vec<_>>(), vec![(0, 0)]);
        assert!(!buffer.should_flush_block());
        for byte in 1..=6 {
            buffer.push_lit(byte);
        }
        assert!(buffer.should_flush_block());
        assert_eq!(
            buffer.iter().collect::<Vec<_>>(),
            (0..=6).map(|byte| (0, byte)).collect::<Vec<_>>()
        );
    }
    assert_eq!(&allocation[..2], &[0xa5; 2]);
    assert_eq!(&allocation[23..26], &[0; 3]);
    assert_eq!(&allocation[26..], &[0xa5; 2]);
}
