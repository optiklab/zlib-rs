use super::{match_codes, match_tables, match_words, static_tables, Value};

#[test]
fn dynamic_record_words_preserve_supplied_literal_and_match_fields() {
    for (literal_width, distance_width) in [(1u16, 1u16), (7, 5), (15, 15)] {
        let literal_mask = (1u16 << literal_width) - 1;
        let distance_mask = (1u16 << distance_width) - 1;
        let literal: [Value; 286] = core::array::from_fn(|symbol| {
            Value::new((symbol as u16 + 1) & literal_mask, literal_width)
        });
        let distance: [Value; 30] = core::array::from_fn(|symbol| {
            Value::new((symbol as u16 + 1) & distance_mask, distance_width)
        });
        for byte in 0..=255 {
            for value in [0, 1, 2, 256, 257, 32767, 32768] {
                let expected = if value == 0 {
                    (literal[byte as usize].code() as u64, literal_width as usize)
                } else {
                    match_words::matched(&literal, &distance, byte, value)
                };
                let actual = match_words::dynamic_record(&literal, &distance, byte, value);
                assert_eq!(actual, expected);
                assert_eq!(actual.0 >> actual.1, 0);
            }
        }
    }
}

#[test]
fn dynamic_block_emission_preserves_exact_capacity_bits_and_debug_accounting() {
    use super::{BitWriter, Pending};
    use core::mem::MaybeUninit;

    for (literal_width, distance_width) in [(1u16, 1u16), (7, 5), (15, 15)] {
        let literal: [Value; 286] = core::array::from_fn(|symbol| {
            Value::new(
                (symbol as u16 + 1) & ((1u16 << literal_width) - 1),
                literal_width,
            )
        });
        let distance: [Value; 30] = core::array::from_fn(|symbol| {
            Value::new(
                (symbol as u16 + 1) & ((1u16 << distance_width) - 1),
                distance_width,
            )
        });
        for count in [0, 1, 63, 64] {
            for (byte, value) in [(0, 0), (255, 0), (0, 1), (254, 32768), (255, 32768)] {
                let (field, width) = if value == 0 {
                    (literal[byte as usize].code() as u64, literal_width as usize)
                } else {
                    match_words::matched(&literal, &distance, byte, value)
                };
                let before =
                    0xa55a_a55a_a55a_a55au64 & u64::MAX.checked_shr(64 - count as u32).unwrap_or(0);
                let expected = before as u128
                    | (field as u128) << count
                    | (literal[256].code() as u128) << (count as usize + width);
                let total = count as usize + width + literal_width as usize;
                let emitted = if total >= 64 { 8 } else { 0 };
                let mut storage = vec![MaybeUninit::new(0xcd); 1 + emitted];
                // SAFETY: storage is live and exclusively borrowed by writer.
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
                writer.emit_dynamic_records(
                    &[value as u8, (value >> 8) as u8, byte],
                    &literal,
                    &distance,
                );
                assert_eq!(writer.bits_valid as usize, total - 8 * emitted);
                assert_eq!(writer.bit_buffer, (expected >> (8 * emitted)) as u64);
                assert_eq!(writer.pending.pending()[0], 0x5a);
                assert_eq!(
                    &writer.pending.pending()[1..],
                    &expected.to_le_bytes()[..emitted]
                );
                assert_eq!(writer.bits_used, 3);
                #[cfg(feature = "ZLIB_DEBUG")]
                {
                    assert_eq!(writer.bits_sent, 13 + width + literal_width as usize);
                    assert_eq!(writer.compressed_len, 9);
                }
            }
        }
    }
}

#[test]
fn fixed_record_words_preserve_literal_and_match_encodings() {
    for byte in 0..=255 {
        for distance in [0, 1, 2, 256, 257, 32767, 32768] {
            let expected = if distance == 0 {
                let (canonical, width) = if byte <= 143 {
                    (byte as u16 + 48, 8)
                } else {
                    (byte as u16 + 256, 9)
                };
                ((canonical.reverse_bits() >> (16 - width)) as u64, width)
            } else {
                match_words::matched(
                    &static_tables::STATIC_LTREE,
                    &static_tables::STATIC_DTREE,
                    byte,
                    distance,
                )
            };
            let actual = match_words::fixed_record(byte, distance);
            assert_eq!(actual, expected);
            assert_eq!(actual.0 >> actual.1, 0);
        }
    }
}

#[test]
fn fixed_block_emission_preserves_bits_and_debug_accounting() {
    use super::{BitWriter, Pending};
    use core::mem::MaybeUninit;

    for count in [0, 1, 63, 64] {
        for (byte, distance) in [
            (0, 0),
            (143, 0),
            (144, 0),
            (255, 0),
            (0, 1),
            (254, 32768),
            (255, 32768),
        ] {
            let (field, width) = if distance == 0 {
                let node = static_tables::STATIC_LTREE[byte as usize];
                (node.code() as u64, node.len() as usize)
            } else {
                match_words::matched(
                    &static_tables::STATIC_LTREE,
                    &static_tables::STATIC_DTREE,
                    byte,
                    distance,
                )
            };
            let before =
                0xa55a_a55a_a55a_a55au64 & u64::MAX.checked_shr(64 - count as u32).unwrap_or(0);
            let expected = before as u128 | (field as u128) << count;
            let emitted = if count as usize + width + 7 >= 64 {
                8
            } else {
                0
            };
            let mut storage = [MaybeUninit::new(0xcd); 16];
            // SAFETY: storage is live and exclusively borrowed by writer.
            let pending = unsafe { Pending::from_raw_parts(storage.as_mut_ptr(), storage.len()) };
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
            writer.emit_fixed_records(&[distance as u8, (distance >> 8) as u8, byte]);
            assert_eq!(
                writer.bits_valid as usize,
                count as usize + width + 7 - 8 * emitted
            );
            assert_eq!(
                writer.bit_buffer,
                if emitted == 0 {
                    expected as u64
                } else {
                    (expected >> 64) as u64
                }
            );
            assert_eq!(writer.bits_used, 3);
            assert_eq!(writer.pending.pending()[0], 0x5a);
            assert_eq!(
                &writer.pending.pending()[1..],
                &expected.to_le_bytes()[..emitted]
            );
            #[cfg(feature = "ZLIB_DEBUG")]
            {
                assert_eq!(writer.bits_sent, 13 + width + 7);
                assert_eq!(writer.compressed_len, 9);
            }
        }
    }
}

#[test]
fn block_loops_match_recordwise_emission_including_capacity_failures_and_tails() {
    use super::{BitWriter, Pending};
    use core::mem::MaybeUninit;
    use std::panic::{catch_unwind, AssertUnwindSafe};

    let mut mixed = Vec::new();
    for index in 0..40u16 {
        let distance = if index % 2 == 0 { 0 } else { 32768 };
        mixed.extend_from_slice(&[distance as u8, (distance >> 8) as u8, index as u8 * 6]);
    }
    let mut trailing = mixed.clone();
    trailing.extend_from_slice(&[0xff, 0xff]);
    for bytes in [Vec::new(), vec![0, 0, 144], mixed, trailing] {
        for count in [0, 1, 7, 31, 63, 64] {
            for (capacity, dynamic, framing) in [1, 9, 65, 257].into_iter().flat_map(|capacity| {
                [
                    (capacity, false, None),
                    (capacity, true, None),
                    (capacity, false, Some(false)),
                    (capacity, false, Some(true)),
                ]
            }) {
                let mut actual_storage = vec![MaybeUninit::new(0xcd); capacity + 3];
                let mut reference_storage = actual_storage.clone();
                {
                    // SAFETY: both buffers remain live and exclusively owned by their writers.
                    let mut actual = BitWriter::from_pending(unsafe {
                        Pending::from_raw_parts(actual_storage.as_mut_ptr(), actual_storage.len())
                    });
                    let mut reference = BitWriter::from_pending(unsafe {
                        Pending::from_raw_parts(
                            reference_storage.as_mut_ptr(),
                            reference_storage.len(),
                        )
                    });
                    for writer in [&mut actual, &mut reference] {
                        writer.pending.extend(&[1, 2, 3, 0x5a]);
                        writer.pending.advance(3);
                        writer.bit_buffer = 0xa55a_a55a_a55a_a55au64
                            & u64::MAX.checked_shr(64 - count).unwrap_or(0);
                        writer.bits_valid = count as u8;
                        writer.bits_used = 3;
                        #[cfg(feature = "ZLIB_DEBUG")]
                        {
                            writer.bits_sent = 13;
                            writer.compressed_len = 9;
                        }
                    }
                    let result = catch_unwind(AssertUnwindSafe(|| {
                        if let Some(last) = framing {
                            actual.emit_fixed_frame(&bytes, last);
                        } else if dynamic {
                            actual.emit_dynamic_records(
                                &bytes,
                                &static_tables::STATIC_LTREE,
                                &static_tables::STATIC_DTREE,
                            );
                        } else {
                            actual.emit_fixed_records(&bytes);
                        }
                    }));
                    let expected = catch_unwind(AssertUnwindSafe(|| {
                        if let Some(last) = framing {
                            reference.emit_tree(super::BlockType::StaticTrees, last);
                        }
                        for record in bytes.chunks_exact(3) {
                            let distance = u16::from_le_bytes([record[0], record[1]]);
                            if distance == 0 {
                                reference.emit_lit(&static_tables::STATIC_LTREE, record[2]);
                            } else {
                                reference.emit_dist_static(record[2], distance);
                            }
                        }
                        reference.emit_end_block(&static_tables::STATIC_LTREE, false);
                    }));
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
        }
    }
}

#[test]
fn fixed_match_words_agree_with_general_packing_at_all_distances_and_lengths() {
    let literal = &static_tables::STATIC_LTREE;
    let distance = &static_tables::STATIC_DTREE;
    for offset in 0..=255 {
        for value in [1, 2, 256, 257, 32767, 32768] {
            assert_eq!(
                match_words::fixed_matched(offset, value),
                match_words::matched(literal, distance, offset, value),
                "length {} distance {value}",
                offset as usize + 3
            );
        }
    }
    for value in 1..=32768 {
        for offset in [0, 254, 255] {
            assert_eq!(
                match_words::fixed_matched(offset, value),
                match_words::matched(literal, distance, offset, value),
                "length {} distance {value}",
                offset as usize + 3
            );
        }
    }
}

#[test]
fn match_word_concatenates_both_fields_without_padding() {
    for (literal_width, distance_width) in [(1u16, 1u16), (7, 5), (15, 15)] {
        let literal_mask = (1u16 << literal_width) - 1;
        let distance_mask = (1u16 << distance_width) - 1;
        let literal: [Value; 286] = core::array::from_fn(|node| {
            Value::new((node as u16 + 1) & literal_mask, literal_width)
        });
        let distance: [Value; 30] = core::array::from_fn(|node| {
            Value::new((node as u16 + 1) & distance_mask, distance_width)
        });
        for (offset, value) in [
            (0, 1),
            (255, 1),
            (254, 32768),
            (255, 32768),
            (8, 5),
            (100, 257),
        ] {
            let (left, left_width) = match_words::length(&literal, offset);
            let (right, right_width) = match_words::distance(&distance, value);
            let (word, width) = match_words::matched(&literal, &distance, offset, value);
            assert_eq!(width, left_width + right_width);
            assert_eq!(word & ((1u64 << left_width) - 1), left);
            assert_eq!(word >> left_width, right);
            assert_eq!(word >> width, 0);
            assert!(width <= 48);
        }
    }
}

#[test]
fn all_match_lengths_select_the_rfc_interval_base_and_packed_fields() {
    // RFC 1951 section 3.2.5, upper endpoints for symbols 257..285.
    let upper = [
        3, 4, 5, 6, 7, 8, 9, 10, 12, 14, 16, 18, 22, 26, 30, 34, 42, 50, 58, 66, 82, 98, 114, 130,
        162, 194, 226, 257, 258,
    ];
    for length in 3..=258 {
        let expected = upper.iter().position(|&end| length <= end).unwrap();
        let actual = match_codes::length(length - 3) as usize;
        assert_eq!(actual, expected, "length {length}");
        let lower = if expected == 0 {
            3
        } else {
            upper[expected - 1] + 1
        };
        assert_eq!(
            match_tables::BASE_LENGTH[actual] as usize,
            if expected == 28 { 0 } else { lower - 3 }
        );
        let extra = (upper[expected] - lower + 1).next_power_of_two().ilog2() as usize;
        let symbol = expected + 257;
        let (fixed_width, canonical) = if symbol <= 279 {
            (7, symbol - 256)
        } else {
            (8, symbol - 280 + 192)
        };
        let prefix = (canonical as u16).reverse_bits() >> (16 - fixed_width);
        let fixed = static_tables::STATIC_LTREE_ENCODINGS[length - 3];
        assert_eq!(fixed.len() as usize, fixed_width + extra);
        assert_eq!(
            fixed.code() as u64,
            prefix as u64 | (((length - lower) as u64) << fixed_width),
            "fixed length {length}"
        );
        for width in [1u16, 7, 15] {
            let mask = (1u16 << width) - 1;
            let tree: [Value; 286] =
                core::array::from_fn(|node| Value::new((node as u16 + 1) & mask, width));
            let (word, bits) = match_words::length(&tree, (length - 3) as u8);
            assert_eq!(bits, width as usize + extra);
            assert_eq!(
                word,
                (((expected + 258) as u16 & mask) as u64) | (((length - lower) as u64) << width)
            );
            assert_eq!(word >> bits, 0);
        }
    }
}

#[test]
fn all_match_distances_select_the_rfc_interval_base_and_packed_fields() {
    // RFC 1951 section 3.2.5, upper endpoints for distance symbols 0..29.
    let upper = [
        1, 2, 3, 4, 6, 8, 12, 16, 24, 32, 48, 64, 96, 128, 192, 256, 384, 512, 768, 1024, 1536,
        2048, 3072, 4096, 6144, 8192, 12288, 16384, 24576, 32768,
    ];
    for distance in 1..=32768 {
        let expected = upper.iter().position(|&end| distance <= end).unwrap();
        let actual = match_codes::distance(distance - 1) as usize;
        assert_eq!(actual, expected, "distance {distance}");
        let lower = if expected == 0 {
            1
        } else {
            upper[expected - 1] + 1
        };
        assert_eq!(match_tables::BASE_DIST[actual] as usize, lower - 1);
        let extra = (upper[expected] - lower + 1).next_power_of_two().ilog2() as usize;
        for width in [1u16, 5, 7, 15] {
            let mask = (1u16 << width) - 1;
            let tree: [Value; 30] =
                core::array::from_fn(|node| Value::new((node as u16 + 1) & mask, width));
            let (word, bits) = match_words::distance(&tree, distance as u16);
            assert_eq!(bits, width as usize + extra);
            assert_eq!(
                word,
                (((expected + 1) as u16 & mask) as u64) | (((distance - lower) as u64) << width)
            );
            assert_eq!(word >> bits, 0);
        }
    }
}
