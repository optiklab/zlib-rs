use super::{tree_frequencies, tree_header, tree_scan, BitWriter, Pending, Value};
use core::mem::MaybeUninit;

#[test]
fn header_trimming_preserves_tree_and_accounts_for_fields() {
    for (symbol, expected_last, expected_cost) in [
        (None, 2, 23),
        (Some(18), 2, 23),
        (Some(0), 3, 26),
        (Some(8), 4, 29),
        (Some(1), 17, 68),
        (Some(15), 18, 71),
    ] {
        let mut tree = [Value::new(17, 0); 39];
        if let Some(symbol) = symbol {
            tree[symbol].b = 7;
        }
        let original = tree;
        for before in [0, usize::MAX - 71] {
            let mut optimal = before;
            let last = tree_header::finish(&tree, &mut optimal);
            assert_eq!(last, expected_last);
            assert_eq!(optimal - before, expected_cost);
            assert_eq!(tree, original);
        }
    }
}

fn check_wire(lengths: &[u16]) {
    let mut tree: Vec<_> = lengths.iter().map(|&value| Value::new(0, value)).collect();
    tree.push(Value::new(0, 0));
    let mut frequencies = [Value::new(0, 0); 19];
    tree_scan::scan(&mut frequencies, &mut tree, lengths.len() - 1);
    // Distinct fixed-width wire codes isolate run serialization from tree construction.
    let codes: [_; 19] = core::array::from_fn(|symbol| Value::new(symbol as u16, 5));
    let mut storage = [MaybeUninit::new(0u8); 1024];
    // SAFETY: storage outlives the writer and is not accessed while borrowed.
    let pending = unsafe { Pending::from_raw_parts(storage.as_mut_ptr(), storage.len()) };
    let mut writer = BitWriter::from_pending(pending);
    writer.send_tree(&tree, &codes, lengths.len() - 1);
    let bit_length = writer.pending.pending().len() * 8 + writer.bits_valid as usize;
    writer.emit_align();
    let bytes = writer.pending.pending();
    let mut cursor = 0;
    let mut read = |width: usize| {
        assert!(cursor + width <= bit_length);
        let value = (0..width)
            .map(|bit| (((bytes[(cursor + bit) / 8] >> ((cursor + bit) % 8)) & 1) as u16) << bit)
            .sum::<u16>();
        cursor += width;
        value
    };
    let mut decoded = Vec::new();
    let mut histogram = [0u16; 19];
    while decoded.len() < lengths.len() {
        let symbol = read(5) as usize;
        assert!(symbol < 19);
        histogram[symbol] += 1;
        match symbol {
            0..=15 => decoded.push(symbol as u16),
            16 => {
                let value = *decoded.last().expect("repeat requires a previous length");
                decoded.resize(decoded.len() + 3 + read(2) as usize, value);
            }
            17 => decoded.resize(decoded.len() + 3 + read(3) as usize, 0),
            18 => decoded.resize(decoded.len() + 11 + read(7) as usize, 0),
            _ => unreachable!(),
        }
    }
    assert_eq!(decoded, lengths);
    assert_eq!(cursor, bit_length);
    for (symbol, frequency) in frequencies.iter().enumerate() {
        assert_eq!(frequency.a, histogram[symbol]);
    }
}

#[test]
fn scanner_histograms_match_serialized_runs() {
    for length in 1..=286 {
        for value in 0..=15 {
            check_wire(&vec![value; length]);
        }
        let mixed: Vec<_> = (0..length)
            .map(|node| ((node / 7 + node / 139) % 16) as u16)
            .collect();
        check_wire(&mixed);
    }
}

fn check(lengths: &[u16], expected: [u16; 19]) {
    let mut tree = vec![Value::new(23, 77); lengths.len() + 3];
    for (node, &length) in lengths.iter().enumerate() {
        tree[node].b = length;
    }
    let original = tree.clone();
    let mut frequencies = vec![Value::new(61, 99); 39];
    for value in &mut frequencies[..19] {
        value.a = 0;
    }
    tree_scan::scan(&mut frequencies, &mut tree, lengths.len() - 1);
    for (node, value) in frequencies.iter().enumerate() {
        assert_eq!(value.a, if node < 19 { expected[node] } else { 61 });
        assert_eq!(value.b, 99);
    }
    for (node, value) in tree.iter().enumerate() {
        assert_eq!(value.a, original[node].a);
        assert_eq!(
            value.b,
            if node == lengths.len() {
                u16::MAX
            } else {
                original[node].b
            }
        );
    }
}

#[test]
fn repeat_boundaries_have_expected_symbol_frequencies_and_frames() {
    for length in 1..=286 {
        let mut expected = [0; 19];
        expected[18] = (length / 138) as u16;
        match length % 138 {
            tail @ 0..=2 => expected[0] = tail as u16,
            3..=10 => expected[17] = 1,
            _ => expected[18] += 1,
        }
        check(&vec![0; length], expected);
    }
    for (length, literal, repeats) in [
        (1, 1, 0),
        (2, 2, 0),
        (3, 3, 0),
        (4, 1, 1),
        (7, 1, 1),
        (8, 2, 1),
        (9, 3, 1),
        (10, 1, 2),
        (13, 1, 2),
        (14, 2, 2),
    ] {
        let mut expected = [0; 19];
        expected[5] = literal;
        expected[16] = repeats;
        check(&vec![5; length], expected);
    }
}

#[test]
fn both_alphabets_reach_the_exact_316_symbol_budget() {
    let mut literal = vec![Value::new(23, 77); 287];
    let mut distance = vec![Value::new(31, 77); 31];
    for (node, value) in literal[..286].iter_mut().enumerate() {
        value.b = 5 + (node % 2) as u16;
    }
    for (node, value) in distance[..30].iter_mut().enumerate() {
        value.b = 5 + (node % 2) as u16;
    }
    let mut frequencies = vec![Value::new(61, 99); 39];
    tree_frequencies::reset(&mut frequencies, 19);
    tree_scan::both(&mut frequencies, &mut literal, &mut distance, 285, 29);
    assert_eq!(literal[286].b, u16::MAX);
    assert_eq!(distance[30].b, u16::MAX);
    assert!(literal.iter().all(|node| node.a == 23));
    assert!(distance.iter().all(|node| node.a == 31));
    for (node, value) in frequencies.iter().enumerate() {
        assert_eq!(
            value.a,
            if node == 5 || node == 6 {
                158
            } else if node < 19 {
                0
            } else {
                61
            }
        );
        assert_eq!(value.b, 99);
    }
    assert_eq!(
        frequencies[..19]
            .iter()
            .map(|value| value.a as u32)
            .sum::<u32>(),
        316
    );
}

fn compare_header_state(
    count: u32,
    capacity: usize,
    actual_send: impl FnOnce(&mut BitWriter<'_>),
    reference_send: impl FnOnce(&mut BitWriter<'_>),
) {
    use std::panic::{catch_unwind, AssertUnwindSafe};

    let mut actual_storage = vec![MaybeUninit::new(0xcd); capacity + 3];
    let mut reference_storage = actual_storage.clone();
    {
        // SAFETY: both buffers outlive their exclusive writers.
        let mut actual = BitWriter::from_pending(unsafe {
            Pending::from_raw_parts(actual_storage.as_mut_ptr(), actual_storage.len())
        });
        let mut reference = BitWriter::from_pending(unsafe {
            Pending::from_raw_parts(reference_storage.as_mut_ptr(), reference_storage.len())
        });
        for writer in [&mut actual, &mut reference] {
            writer.pending.extend(&[1, 2, 3, 0x5a]);
            writer.pending.advance(3);
            writer.bit_buffer =
                0xa55a_a55a_a55a_a55au64 & u64::MAX.checked_shr(64 - count).unwrap_or(0);
            writer.bits_valid = count as u8;
            writer.bits_used = 3;
            #[cfg(feature = "ZLIB_DEBUG")]
            {
                writer.bits_sent = 13;
                writer.compressed_len = 9;
            }
        }
        let result = catch_unwind(AssertUnwindSafe(|| actual_send(&mut actual)));
        let expected = catch_unwind(AssertUnwindSafe(|| reference_send(&mut reference)));
        assert_eq!(result.is_ok(), expected.is_ok());
        assert_eq!(actual.bit_buffer, reference.bit_buffer);
        assert_eq!(actual.bits_valid, reference.bits_valid);
        assert_eq!(actual.bits_used, reference.bits_used);
        assert_eq!(actual.pending.pending(), reference.pending.pending());
        #[cfg(feature = "ZLIB_DEBUG")]
        {
            assert_eq!(actual.bits_sent, reference.bits_sent);
            assert_eq!(actual.compressed_len, reference.compressed_len);
        }
    }
    for (actual, reference) in actual_storage.iter().zip(&reference_storage) {
        // SAFETY: both complete buffers were initialized before either writer ran.
        assert_eq!(unsafe { actual.assume_init() }, unsafe {
            reference.assume_init()
        });
    }
}

#[test]
fn header_tokens_preserve_field_order_and_capacity_failure_state() {
    for width in [1u16, 5, 7] {
        let codes: [_; 19] = core::array::from_fn(|symbol| {
            Value::new((symbol as u16 + 1) & ((1 << width) - 1), width)
        });
        for symbol in 0..19 {
            let extra_width = match symbol {
                16 => 2,
                17 => 3,
                18 => 7,
                _ => 0,
            };
            let extras = if extra_width == 0 {
                vec![0]
            } else {
                vec![0, (1 << extra_width) - 1]
            };
            for extra in extras {
                for count in [0, 1, 56, 60, 62, 63, 64] {
                    for capacity in [1, 8, 9, 17] {
                        compare_header_state(
                            count,
                            capacity,
                            |actual| actual.send_header_token(&codes, symbol, extra),
                            |reference| {
                                reference.send_code(symbol, &codes);
                                if extra_width != 0 {
                                    reference.send_bits(extra as u64, extra_width);
                                }
                            },
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn header_trees_preserve_scheduled_order_and_partial_failure_state() {
    let lengths = [
        vec![0; 286],
        vec![7; 286],
        (0..286).map(|node| (node % 16) as u16).collect(),
    ];
    for lengths in lengths {
        let mut tree: Vec<_> = lengths
            .iter()
            .map(|&length| Value::new(0, length))
            .collect();
        tree.push(Value::new(0, u16::MAX));
        for width in [1u16, 5, 7] {
            let codes: [_; 19] = core::array::from_fn(|symbol| {
                Value::new((symbol as u16 + 1) & ((1 << width) - 1), width)
            });
            for count in [0, 1, 56, 63, 64] {
                for capacity in [1, 8, 9, 17, 33, 65, 521] {
                    compare_header_state(
                        count,
                        capacity,
                        |actual| actual.send_tree(&tree, &codes, lengths.len() - 1),
                        |reference| {
                            let mut previous = -1;
                            let mut cursor = 0;
                            while cursor < lengths.len() {
                                let run = super::tree_cursor::next(
                                    &tree,
                                    lengths.len() - 1,
                                    &mut cursor,
                                    &mut previous,
                                );
                                reference.pending.emit_header_run(
                                    &mut reference.bit_buffer,
                                    &mut reference.bits_valid,
                                    &codes,
                                    run,
                                    #[cfg(feature = "ZLIB_DEBUG")]
                                    &mut reference.bits_sent,
                                );
                            }
                        },
                    );
                }
            }
        }
    }
}

#[test]
fn complete_dynamic_stream_preserves_tree_boundaries_and_partial_failure_state() {
    use super::{tree_sequence, StaticTreeDesc, TreeDesc};

    for case in 0..3 {
        let mut literal = TreeDesc::<573>::EMPTY;
        let mut distance = TreeDesc::<61>::EMPTY;
        let mut codes = TreeDesc::<39>::EMPTY;
        literal.stat_desc = &StaticTreeDesc::L;
        distance.stat_desc = &StaticTreeDesc::D;
        codes.stat_desc = &StaticTreeDesc::BL;
        literal.dyn_tree[256].a = 1;
        match case {
            0 => {
                literal.dyn_tree[65].a = 1;
                distance.dyn_tree[0].a = 1;
            }
            1 => {
                literal.dyn_tree[285].a = 1;
                distance.dyn_tree[29].a = 1;
            }
            _ => {
                for node in &mut literal.dyn_tree[..286] {
                    node.a = 1;
                }
                for node in &mut distance.dyn_tree[..30] {
                    node.a = 1;
                }
            }
        }
        let (mut optimal, mut fixed) = (0, 0);
        let blcodes = tree_sequence::build(
            &mut literal,
            &mut distance,
            &mut codes,
            &mut optimal,
            &mut fixed,
        ) + 1;
        let lcodes = literal.max_code + 1;
        let dcodes = distance.max_code + 1;
        let payload = match case {
            0 => [0, 0, 65].repeat(64),
            1 => [0, 128, 255].repeat(64),
            _ => [0, 0, 65, 1, 0, 0, 0, 128, 255].repeat(16),
        };
        for count in [0, 1, 50, 56, 60, 63, 64] {
            for capacity in [1, 8, 9, 17, 25, 65, 521] {
                compare_header_state(
                    count,
                    capacity,
                    |actual| {
                        actual.emit_header(
                            &literal.dyn_tree,
                            &distance.dyn_tree,
                            &codes.dyn_tree,
                            lcodes,
                            dcodes,
                            blcodes,
                        );
                    },
                    |reference| {
                        reference.emit_header_prefix(&codes.dyn_tree, lcodes, dcodes, blcodes);
                        reference.send_tree(&literal.dyn_tree, &codes.dyn_tree, lcodes - 1);
                        reference.send_tree(&distance.dyn_tree, &codes.dyn_tree, dcodes - 1);
                    },
                );
                for bytes in [&[][..], payload.as_slice()] {
                    compare_header_state(
                        count,
                        capacity,
                        |actual| {
                            actual.emit_dynamic_stream(
                                bytes,
                                &literal.dyn_tree,
                                &distance.dyn_tree,
                                &codes.dyn_tree,
                                lcodes,
                                dcodes,
                                blcodes,
                            );
                        },
                        |reference| {
                            reference.emit_header(
                                &literal.dyn_tree,
                                &distance.dyn_tree,
                                &codes.dyn_tree,
                                lcodes,
                                dcodes,
                                blcodes,
                            );
                            reference.emit_dynamic_records(
                                bytes,
                                &literal.dyn_tree,
                                &distance.dyn_tree,
                            );
                        },
                    );
                    for last in [false, true] {
                        compare_header_state(
                            count,
                            capacity,
                            |actual| {
                                actual.emit_dynamic_frame(
                                    bytes,
                                    &literal.dyn_tree,
                                    &distance.dyn_tree,
                                    &codes.dyn_tree,
                                    lcodes,
                                    dcodes,
                                    blcodes,
                                    last,
                                );
                            },
                            |reference| {
                                reference.emit_tree(super::BlockType::DynamicTrees, last);
                                reference.emit_dynamic_stream(
                                    bytes,
                                    &literal.dyn_tree,
                                    &distance.dyn_tree,
                                    &codes.dyn_tree,
                                    lcodes,
                                    dcodes,
                                    blcodes,
                                );
                            },
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn header_prefix_preserves_fields_and_partial_failure_state() {
    for blcodes in [4, 5, 19] {
        let mut tree = [Value::new(0, 0); 19];
        for (rank, &symbol) in super::StaticTreeDesc::BL_ORDER[..blcodes]
            .iter()
            .enumerate()
        {
            tree[symbol as usize] = Value::new(0, (rank % 8) as u16);
        }

        for (lcodes, dcodes) in [(257, 1), (286, 30)] {
            for count in [0, 1, 50, 56, 59, 60, 63, 64] {
                for capacity in [1, 8, 9, 17, 25] {
                    compare_header_state(
                        count,
                        capacity,
                        |actual| actual.emit_header_prefix(&tree, lcodes, dcodes, blcodes),
                        |reference| {
                            reference.send_bits((lcodes - 257) as u64, 5);
                            reference.send_bits((dcodes - 1) as u64, 5);
                            reference.send_bits((blcodes - 4) as u64, 4);
                            for &symbol in &super::StaticTreeDesc::BL_ORDER[..blcodes] {
                                reference.send_bits(tree[symbol as usize].len() as u64, 3);
                            }
                        },
                    );
                }
            }
        }
    }
}

#[test]
fn dynamic_frame_preserves_count_assertion_timing() {
    let literal = [Value::new(0, 0); 573];
    let distance = [Value::new(0, 0); 61];
    let codes = [Value::new(0, 0); 39];
    for (lcodes, dcodes, blcodes) in [
        (256, 1, 4),
        (287, 1, 4),
        (257, 0, 4),
        (257, 31, 4),
        (257, 1, 3),
        (257, 1, 20),
    ] {
        for last in [false, true] {
            for count in [0, 61, 64] {
                for capacity in [1, 9, 65] {
                    compare_header_state(
                        count,
                        capacity,
                        |actual| {
                            actual.emit_dynamic_frame(
                                &[],
                                &literal,
                                &distance,
                                &codes,
                                lcodes,
                                dcodes,
                                blcodes,
                                last,
                            )
                        },
                        |reference| {
                            reference.emit_tree(super::BlockType::DynamicTrees, last);
                            assert!(
                                lcodes >= 257 && dcodes >= 1 && blcodes >= 4,
                                "not enough codes"
                            );
                            assert!(
                                lcodes <= 286 && dcodes <= 30 && blcodes <= 19,
                                "too many codes"
                            );
                        },
                    );
                }
            }
        }
    }
}

#[test]
fn header_runs_preserve_token_order_and_partial_failure_state() {
    use super::tree_run::Run;

    let mut runs = Vec::new();
    for value in [0, 7, 15] {
        for count in 1..=3 {
            runs.push(Run::Literals { value, count });
        }
    }
    for first in [false, true] {
        for extra in [0, 3] {
            runs.push(Run::Previous {
                value: 7,
                first,
                extra,
            });
        }
    }
    runs.extend([
        Run::ZeroShort { extra: 0 },
        Run::ZeroShort { extra: 7 },
        Run::ZeroLong { extra: 0 },
        Run::ZeroLong { extra: 127 },
    ]);
    for width in [1u16, 5, 7] {
        let codes: [_; 19] = core::array::from_fn(|symbol| {
            Value::new((symbol as u16 + 1) & ((1 << width) - 1), width)
        });
        for &run in &runs {
            for count in [0, 1, 49, 56, 60, 62, 63, 64] {
                for capacity in [1, 8, 9, 17] {
                    compare_header_state(
                        count,
                        capacity,
                        |actual| {
                            actual.pending.emit_header_run(
                                &mut actual.bit_buffer,
                                &mut actual.bits_valid,
                                &codes,
                                run,
                                #[cfg(feature = "ZLIB_DEBUG")]
                                &mut actual.bits_sent,
                            );
                        },
                        |reference| match run {
                            Run::Literals { value, count } => {
                                for _ in 0..count {
                                    reference.send_code(value as usize, &codes);
                                }
                            }
                            Run::Previous {
                                value,
                                first,
                                extra,
                            } => {
                                if first {
                                    reference.send_code(value as usize, &codes);
                                }
                                assert!(extra < 4, " 3_6?");
                                reference.send_code(16, &codes);
                                reference.send_bits(extra as u64, 2);
                            }
                            Run::ZeroShort { extra } => {
                                reference.send_code(17, &codes);
                                reference.send_bits(extra as u64, 3);
                            }
                            Run::ZeroLong { extra } => {
                                reference.send_code(18, &codes);
                                reference.send_bits(extra as u64, 7);
                            }
                        },
                    );
                }
            }
        }
    }
}
