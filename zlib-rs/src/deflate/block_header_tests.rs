use super::{BitWriter, BlockType, Pending};
use core::mem::MaybeUninit;

#[test]
fn stored_direct_headers_match_wire_and_original_patching() {
    for count in 0..=64u8 {
        for last in [false, true] {
            for length in [0u16, 1, 255, 256, u16::MAX] {
                for pattern in [0, u64::MAX, 0x0123_4567_89ab_cdef] {
                    let before = pattern & u64::MAX.checked_shr(64 - count as u32).unwrap_or(0);
                    let run = |new: bool| {
                        let mut storage = [MaybeUninit::new(0xcd); 32];
                        let pending = unsafe {
                            Pending::from_raw_parts(storage.as_mut_ptr().add(1), storage.len() - 2)
                        };
                        let mut writer = BitWriter::from_pending(pending);
                        writer.pending.extend(&[0x12, 0x34, 0x5a]);
                        writer.pending.advance(2);
                        writer.bit_buffer = before;
                        writer.bits_valid = count;
                        writer.bits_used = 7;
                        #[cfg(feature = "ZLIB_DEBUG")]
                        {
                            writer.compressed_len = 13;
                            writer.bits_sent = 24 + count as usize;
                        }
                        if new {
                            writer.emit_stored_direct_header(length, last);
                        } else {
                            writer.emit_stored_frame(&[0xa5], 0..0, last);
                            writer.pending.rewind(4);
                            let (first, second) = super::stored_block::lengths(length);
                            writer.pending.extend(&first);
                            writer.pending.extend(&second);
                        }
                        let prefix = (before as u128) | ((last as u128) << count);
                        let header_bytes = (count as usize + 3).div_ceil(8);
                        let mut expected = vec![0x5a];
                        expected.extend_from_slice(&prefix.to_le_bytes()[..header_bytes]);
                        expected.extend_from_slice(&length.to_le_bytes());
                        expected.extend_from_slice(&(!length).to_le_bytes());
                        assert_eq!(writer.pending.pending(), expected);
                        assert_eq!((writer.bit_buffer, writer.bits_valid), (0, 0));
                        #[cfg(feature = "ZLIB_DEBUG")]
                        let counters = (writer.compressed_len, writer.bits_sent);
                        #[cfg(not(feature = "ZLIB_DEBUG"))]
                        let counters = ();
                        let used = writer.bits_used;
                        let all = storage.map(|byte| unsafe { byte.assume_init() });
                        assert_eq!(&all[..4], &[0xcd, 0x12, 0x34, 0x5a]);
                        assert!(all[4 + header_bytes + 4..].iter().all(|byte| *byte == 0xcd));
                        (all, used, counters)
                    };
                    assert_eq!(
                        run(true),
                        run(false),
                        "count={count} last={last} length={length}"
                    );
                }
            }
        }
    }
}

#[test]
fn stored_frames_preserve_original_alignment_and_failure_boundaries() {
    for count in 0..=64u8 {
        let header = (count as usize + 3).div_ceil(8);
        for last in [false, true] {
            for length in [0, 1, 7, 257] {
                let bytes: Vec<u8> = (0..length).map(|i| (i * 17 + 3) as u8).collect();
                let mut window = vec![0xa5];
                window.extend_from_slice(&bytes);
                window.push(0x5a);
                for capacity in [0, header - 1, header, header + 3, header + 4 + length] {
                    for prefix in [0, u64::MAX, 0x0123_4567_89ab_cdef] {
                        let before = prefix & u64::MAX.checked_shr(64 - count as u32).unwrap_or(0);
                        let run = |new: bool| {
                            let mut allocation = vec![MaybeUninit::new(0xcd); capacity + 4];
                            let pending = unsafe {
                                Pending::from_raw_parts(
                                    allocation.as_mut_ptr().add(1),
                                    capacity + 2,
                                )
                            };
                            let mut writer = BitWriter::from_pending(pending);
                            writer.pending.extend(&[0x5a, 0x3c]);
                            writer.bit_buffer = before;
                            writer.bits_valid = count;
                            writer.bits_used = 7;
                            #[cfg(feature = "ZLIB_DEBUG")]
                            {
                                writer.compressed_len = 13;
                                writer.bits_sent = 16 + count as usize;
                            }
                            let result =
                                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                    if new {
                                        writer.emit_stored_frame(&window, 1..1 + bytes.len(), last);
                                    } else {
                                        writer.emit_tree(BlockType::StoredBlock, last);
                                        writer.emit_align();
                                        writer.cmpr_bits_align();
                                        writer.pending.emit_stored_block(
                                            &bytes,
                                            #[cfg(feature = "ZLIB_DEBUG")]
                                            &mut writer.compressed_len,
                                            #[cfg(feature = "ZLIB_DEBUG")]
                                            &mut writer.bits_sent,
                                        );
                                    }
                                }));
                            let metadata = (
                                writer.pending.pending,
                                writer.bit_buffer,
                                writer.bits_valid,
                                writer.bits_used,
                            );
                            let actual = writer.pending.pending().to_vec();
                            #[cfg(feature = "ZLIB_DEBUG")]
                            let counters = (writer.compressed_len, writer.bits_sent);
                            #[cfg(not(feature = "ZLIB_DEBUG"))]
                            let counters = ();
                            let all: Vec<u8> = allocation
                                .iter()
                                .map(|b| unsafe { b.assume_init() })
                                .collect();
                            (result.is_ok(), metadata, actual, counters, all)
                        };
                        assert_eq!(
                            run(true),
                            run(false),
                            "count={count} last={last} length={length} capacity={capacity}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn block_headers_match_rfc_wire_tags_at_every_register_boundary() {
    for count in 0..=64u8 {
        for prefix in [0, u64::MAX, 0x0123_4567_89ab_cdef] {
            for (kind, last, tag) in [
                (BlockType::StoredBlock, false, 0u128),
                (BlockType::StoredBlock, true, 1),
                (BlockType::StaticTrees, false, 2),
                (BlockType::StaticTrees, true, 3),
                (BlockType::DynamicTrees, false, 4),
                (BlockType::DynamicTrees, true, 5),
            ] {
                let before = prefix & u64::MAX.checked_shr(64 - count as u32).unwrap_or(0);
                let expected = before as u128 + tag * (1u128 << count);
                let emitted = ((count as usize) + 3).div_ceil(8);
                let mut storage = [MaybeUninit::new(0xcd); 16];
                {
                    let pending =
                        unsafe { Pending::from_raw_parts(storage.as_mut_ptr(), storage.len()) };
                    let mut writer = BitWriter::from_pending(pending);
                    writer.pending.extend(&[0x5a]);
                    writer.bit_buffer = before;
                    writer.bits_valid = count;

                    writer.emit_tree(kind, last);
                    writer.emit_align();

                    assert_eq!(writer.pending.pending()[0], 0x5a);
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
