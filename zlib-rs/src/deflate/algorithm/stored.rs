use crate::{
    deflate::{flush_pending, read_buf_window, BlockState, DeflateStream},
    DeflateFlush,
};

pub fn deflate_stored(stream: &mut DeflateStream, flush: DeflateFlush) -> BlockState {
    if stream.state.wrap == 0
        && stream.state.level == 0
        && matches!(flush, DeflateFlush::NoFlush | DeflateFlush::Finish)
    {
        // SAFETY: the raw stored profile uses valid disjoint input, output and State storage.
        return unsafe { stream.deflate_stored_raw(flush == DeflateFlush::Finish) };
    }
    // Smallest worthy block size when not flushing or finishing. By default
    // this is 32K. This can be as small as 507 bytes for memLevel == 1. For
    // large input and output buffers, the stored block size will be larger.
    let min_block = Ord::min(
        stream.state.bit_writer.pending.capacity() - 5,
        stream.state.w_size,
    );

    // Copy as many min_block or larger stored blocks directly to next_out as
    // possible. If flushing, copy the remaining available input to next_out as
    // stored blocks, if there is enough space.

    let mut last = false;
    let mut used = stream.avail_in;
    if stream.state.wrap != 1 && stream.state.wrap != 2 {
        // SAFETY: available input, queued Window bytes and output are valid and disjoint.
        last = unsafe {
            stream.emit_stored_direct_with_history(
                min_block,
                flush == DeflateFlush::NoFlush,
                flush == DeflateFlush::Finish,
            )
        };
    } else {
        while let Some((mut len, left, is_last)) = stream.state.plan_stored_direct(
            stream.avail_in,
            stream.avail_out,
            min_block,
            flush == DeflateFlush::NoFlush,
            flush == DeflateFlush::Finish,
        ) {
            last = is_last;
            // SAFETY: selection reserves output for the whole header.
            unsafe { stream.emit_stored_header(len as u16, last) };
            stream.state.bit_writer.cmpr_bits_add(len << 3);
            stream.state.bit_writer.sent_bits_add(len << 3);
            if left > 0 {
                // SAFETY: `len` is effectively `min(stream.avail_in, stream.avail_out)`, so any reads
                // of `len` won't go out of bounds on `next_out`. `left` is calculated from indices of
                // the window, so `left` reads of the window won't go out of bounds.
                let left = Ord::min(left, len);
                unsafe { stream.copy_stored_window(left) };
                len -= left;
            }

            // Copy uncompressed bytes directly from next_in to next_out, updating the check value.
            if len > 0 {
                read_buf_direct_copy(stream, len);
            }
            if last {
                break;
            }
        }
    }

    // Update the sliding window with the last s->w_size bytes of the copied
    // data, or append all of the copied data to the existing window if less
    // than s->w_size bytes were copied. Also update the number of bytes to
    // insert in the hash tables, in the event that deflateParams() switches to
    // a non-zero compression level.
    used -= stream.avail_in; /* number of input bytes directly copied */

    if used > 0 && (stream.state.wrap == 1 || stream.state.wrap == 2) {
        // The raw path retains its history inside emit_stored_direct_with_history.
        // SAFETY: direct copying consumed `used` input bytes, so their suffix
        // remains readable and disjoint from the State's Window.
        unsafe { stream.state.retain_stored_input(stream.next_in, used) };
    }

    // If the last block was written to next_out, then done.
    if last {
        stream.state.bit_writer.bits_used = 8;
        return BlockState::FinishDone;
    }

    // If flushing and all input has been consumed, then done.
    if flush != DeflateFlush::NoFlush
        && flush != DeflateFlush::Finish
        && stream.avail_in == 0
        && stream.state.strstart as isize == stream.state.block_start
    {
        return BlockState::BlockDone;
    }

    // Fill the window with remaining input, then use pending storage if there
    // is enough input for a worthy block or a complete flushed block.
    if stream.state.wrap != 1 && stream.state.wrap != 2 {
        // SAFETY: input, output and the initialized Window are valid and disjoint.
        last = unsafe {
            stream.emit_stored_buffered_input(
                flush == DeflateFlush::NoFlush,
                flush == DeflateFlush::Finish,
            )
        };
    } else {
        let have = stream.state.prepare_stored_refill(stream.avail_in);
        if have > 0 {
            read_buf_window(stream, stream.state.strstart, have);

            let state = &mut stream.state;
            state.strstart += have;
            state.insert += Ord::min(have, state.w_size - state.insert);
        }
        let state = &mut stream.state;
        if let Some((len, is_last)) = state.plan_stored_buffered(
            stream.avail_in,
            flush == DeflateFlush::NoFlush,
            flush == DeflateFlush::Finish,
        ) {
            last = is_last;

            state.emit_stored_buffered(len, last);
            flush_pending(stream);
        }
    }

    // We've done all we can with the available input and output.
    if last {
        stream.state.bit_writer.bits_used = 8;
        BlockState::FinishStarted
    } else {
        BlockState::NeedMore
    }
}

fn read_buf_direct_copy(stream: &mut DeflateStream, size: usize) -> usize {
    if stream.state.wrap != 1 && stream.state.wrap != 2 {
        // SAFETY: the stored-block selection bounds both disjoint buffers.
        return unsafe { stream.copy_stored_input(size) };
    }
    let len = Ord::min(stream.avail_in as usize, size);
    let output = stream.next_out;

    if len == 0 {
        return 0;
    }

    stream.avail_in -= len as u32;

    // SAFETY: len is effectively bounded by next_in and next_out (via size derived in the calling
    // function), so copies are in-bounds.
    if stream.state.wrap == 2 {
        // we likely cannot fuse the crc32 and the copy here because the input can be changed by
        // a concurrent thread. Therefore it cannot be converted into a slice!
        unsafe { crate::deflate::raw_input::copy(stream.next_in, output, len) }

        let data = unsafe { core::slice::from_raw_parts(output, len) };
        stream.state.crc_fold.fold(data, 0);
    } else {
        // we cannot fuse the adler and the copy in our case, because adler32 takes a slice.
        // Another process is allowed to concurrently modify stream.next_in, so we cannot turn it
        // into a rust slice (violates its safety requirements)
        unsafe { crate::deflate::raw_input::copy(stream.next_in, output, len) }

        let data = unsafe { core::slice::from_raw_parts(output, len) };
        stream.adler = crate::adler32::adler32(stream.adler as u32, data) as _;
    }

    crate::deflate::window_read::advance(&mut stream.next_in, &mut stream.total_in, len);

    crate::deflate::output_cursor::advance(
        &mut stream.next_out,
        &mut stream.total_out,
        &mut stream.avail_out,
        len,
    );

    len
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stored_stream_controller_preserves_empty_finish_and_error_ordering() {
        use crate::ReturnCode;
        for drain_capacity in [4, 8] {
            let mut stream = DeflateStream::new(crate::deflate::DeflateConfig {
                level: 0,
                window_bits: -15,
                ..Default::default()
            });
            let mut output = [0xa5; 16];
            stream.next_out = output[2..].as_mut_ptr();
            stream.avail_out = 8;
            assert_eq!(
                crate::deflate::deflate(&mut stream, DeflateFlush::NoFlush),
                ReturnCode::Ok
            );
            assert_eq!(
                crate::deflate::deflate(&mut stream, DeflateFlush::NoFlush),
                ReturnCode::BufError
            );
            assert_eq!(
                unsafe { core::ffi::CStr::from_ptr(stream.msg) }.to_bytes(),
                b"buffer error"
            );
            assert_eq!(stream.total_out, 0);

            stream.avail_out = 1;
            assert_eq!(
                crate::deflate::deflate(&mut stream, DeflateFlush::Finish),
                ReturnCode::Ok
            );
            assert_eq!(stream.state.bit_writer.pending.pending().len(), 4);
            stream.avail_out = 1;
            assert_eq!(
                crate::deflate::deflate(&mut stream, DeflateFlush::NoFlush),
                ReturnCode::StreamError
            );
            assert_eq!(
                unsafe { core::ffi::CStr::from_ptr(stream.msg) }.to_bytes(),
                b"stream error"
            );
            stream.avail_out = 0;
            assert_eq!(
                crate::deflate::deflate(&mut stream, DeflateFlush::Finish),
                ReturnCode::BufError
            );
            assert_eq!(stream.total_out, 1);
            assert_eq!(stream.state.bit_writer.pending.pending().len(), 4);

            stream.avail_out = drain_capacity;
            assert_eq!(
                crate::deflate::deflate(&mut stream, DeflateFlush::Finish),
                if drain_capacity == 4 {
                    ReturnCode::Ok
                } else {
                    ReturnCode::StreamEnd
                }
            );
            assert!(stream.state.bit_writer.pending.pending().is_empty());
            stream.avail_out = 8;
            for _ in 0..2 {
                assert_eq!(
                    crate::deflate::deflate(&mut stream, DeflateFlush::Finish),
                    ReturnCode::StreamEnd
                );
                assert_eq!(stream.total_out, 5);
            }
            assert_eq!(&output[2..7], &[1, 0, 0, 255, 255]);
            assert!(output[..2]
                .iter()
                .chain(&output[7..])
                .all(|byte| *byte == 0xa5));
            let _ = crate::deflate::end(unsafe { stream.as_partially_init().as_maybe_uninit() });
        }
    }

    #[test]
    fn stored_stream_controller_drains_pending_before_rejecting_finished_input() {
        use crate::ReturnCode;
        let mut stream = DeflateStream::new(crate::deflate::DeflateConfig {
            level: 0,
            window_bits: -15,
            ..Default::default()
        });
        let mut output = [0xa5; 16];
        stream.next_out = output[2..].as_mut_ptr();
        stream.avail_out = 1;
        assert_eq!(
            crate::deflate::deflate(&mut stream, DeflateFlush::Finish),
            ReturnCode::Ok
        );
        let mut extra_input = [17];
        stream.next_in = extra_input.as_mut_ptr();
        stream.avail_in = 1;
        stream.avail_out = 1;
        assert_eq!(
            crate::deflate::deflate(&mut stream, DeflateFlush::Finish),
            ReturnCode::Ok
        );
        assert_eq!(stream.total_out, 2);
        assert_eq!(stream.avail_in, 1);
        stream.avail_out = 8;
        assert_eq!(
            crate::deflate::deflate(&mut stream, DeflateFlush::Finish),
            ReturnCode::BufError
        );
        assert_eq!(
            unsafe { core::ffi::CStr::from_ptr(stream.msg) }.to_bytes(),
            b"buffer error"
        );
        assert_eq!(stream.total_out, 5);
        assert_eq!(stream.total_in, 0);
        assert_eq!(stream.avail_in, 1);
        assert_eq!(stream.next_in, extra_input.as_mut_ptr());
        assert_eq!(&output[2..7], &[1, 0, 0, 255, 255]);
        assert!(output[..2]
            .iter()
            .chain(&output[7..])
            .all(|byte| *byte == 0xa5));
        let _ = crate::deflate::end(unsafe { stream.as_partially_init().as_maybe_uninit() });
    }

    #[test]
    fn stored_stream_raw_driver_roundtrips_fragmented_supply() {
        for length in [0, 7, 131071] {
            for (input_chunk, output_chunk) in [(1usize, 1usize), (257, 7), (65536, 65540)] {
                let mut stream = DeflateStream::new(crate::deflate::DeflateConfig {
                    level: 0,
                    window_bits: -15,
                    ..Default::default()
                });
                let mut input: Vec<u8> = (0..length).map(|i| (i * 37 + 3) as u8).collect();
                let mut output = vec![0xa5; output_chunk + 2];
                let mut encoded = Vec::new();
                let mut offered = 0;
                let mut finished = false;
                for _ in 0..length * 4 + 128 {
                    if stream.avail_in == 0 && offered < length {
                        let count = input_chunk.min(length - offered);
                        stream.next_in = input[offered..].as_mut_ptr();
                        stream.avail_in = count as _;
                        offered += count;
                    }
                    let flush = if offered == length {
                        DeflateFlush::Finish
                    } else {
                        DeflateFlush::NoFlush
                    };
                    output.fill(0xa5);
                    stream.next_out = output[1..].as_mut_ptr();
                    stream.avail_out = output_chunk as _;
                    let result = crate::deflate::deflate(&mut stream, flush);
                    let written = output_chunk - stream.avail_out as usize;
                    encoded.extend_from_slice(&output[1..1 + written]);
                    assert_eq!(output[0], 0xa5);
                    assert!(output[written + 1..].iter().all(|byte| *byte == 0xa5));
                    if result == crate::ReturnCode::StreamEnd {
                        finished = true;
                        break;
                    }
                    assert_eq!(result, crate::ReturnCode::Ok);
                }
                assert!(finished);
                assert_eq!(stream.avail_in, 0);
                assert_eq!(stream.total_in as usize, input.len());
                assert_eq!(stream.total_out as usize, encoded.len());
                let _ =
                    crate::deflate::end(unsafe { stream.as_partially_init().as_maybe_uninit() });
                let mut restored = vec![0xa5; input.len() + 1];
                let (decoded, result) = crate::inflate::decompress_slice(
                    &mut restored,
                    &encoded,
                    crate::inflate::InflateConfig { window_bits: -15 },
                );
                assert_eq!(result, crate::ReturnCode::Ok);
                assert_eq!(decoded, input);
            }
        }
    }

    #[test]
    fn stored_stream_buffered_wire_splits_between_output_and_pending() {
        for start in [3, 32771, 65533] {
            for left in [0, 3] {
                for input_length in [0, 7, 32768, 65536] {
                    for capacity in [0, 1, 4, 5, 11, 4096] {
                        for finish in [false, true] {
                            let mut stream = DeflateStream::new(crate::deflate::DeflateConfig {
                                level: 0,
                                window_bits: -15,
                                ..Default::default()
                            });
                            stream.state.window.filled_mut()[start - 3..start]
                                .copy_from_slice(&[4, 9, 16]);
                            let queued = stream.state.window.filled()[start - left..start].to_vec();
                            stream.state.strstart = start;
                            stream.state.block_start = (start - left) as isize;
                            stream.state.insert = start.min(stream.state.w_size);
                            let mut input: Vec<u8> =
                                (0..input_length).map(|i| (i * 37 + 3) as u8).collect();
                            let mut output = vec![0xa5; capacity + 2];
                            stream.next_in = input.as_mut_ptr();
                            stream.avail_in = input_length as _;
                            stream.next_out = output[1..].as_mut_ptr();
                            stream.avail_out = capacity as _;

                            let last =
                                unsafe { stream.emit_stored_buffered_input(!finish, finish) };

                            let consumed = input_length - stream.avail_in as usize;
                            let written = capacity - stream.avail_out as usize;
                            let accepted = [queued.as_slice(), &input[..consumed]].concat();
                            let wire = [
                                &output[1..1 + written],
                                stream.state.bit_writer.pending.pending(),
                            ]
                            .concat();
                            let emitted = if wire.is_empty() {
                                assert!(!last);
                                0
                            } else {
                                assert!(wire.len() >= 5);
                                assert_eq!(wire[0], u8::from(last));
                                let length = u16::from_le_bytes([wire[1], wire[2]]);
                                assert_eq!(length, !u16::from_le_bytes([wire[3], wire[4]]));
                                assert_eq!(wire.len(), length as usize + 5);
                                assert_eq!(&wire[5..], &accepted[..length as usize]);
                                length as usize
                            };
                            assert_eq!(
                                &stream.state.window.filled()
                                    [stream.state.block_start as usize..stream.state.strstart],
                                &accepted[emitted..]
                            );
                            if last {
                                assert!(finish);
                                assert_eq!(stream.avail_in, 0);
                                assert_eq!(
                                    stream.state.block_start,
                                    stream.state.strstart as isize
                                );
                            }
                            if !stream.state.bit_writer.pending.pending().is_empty() {
                                assert_eq!(stream.avail_out, 0);
                            }
                            assert_eq!(stream.total_in as usize, consumed);
                            assert_eq!(stream.total_out as usize, written);
                            assert_eq!(stream.next_in, input.as_mut_ptr().wrapping_add(consumed));
                            assert_eq!(
                                stream.next_out,
                                output[1..].as_mut_ptr().wrapping_add(written)
                            );
                            assert_eq!(stream.state.bit_writer.bits_valid, 0);
                            assert_eq!(output[0], 0xa5);
                            assert!(output[written + 1..].iter().all(|byte| *byte == 0xa5));
                            let _ = crate::deflate::end(unsafe {
                                stream.as_partially_init().as_maybe_uninit()
                            });
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn stored_stream_direct_history_preserves_wire_and_consumed_suffix() {
        for start in [3, 32771, 65533] {
            for input_length in [0usize, 7, 32768, 65535, 131071] {
                for enough_output in [false, true] {
                    let mut stream = DeflateStream::new(crate::deflate::DeflateConfig {
                        level: 0,
                        window_bits: -15,
                        ..Default::default()
                    });
                    for (i, byte) in stream.state.window.filled_mut().iter_mut().enumerate() {
                        *byte = (i * 13 + 19) as u8;
                    }
                    let window = stream.state.window.filled().to_vec();
                    stream.state.strstart = start;
                    stream.state.block_start = (start - 3) as isize;
                    stream.state.insert = start.min(stream.state.w_size);
                    let mut input: Vec<u8> =
                        (0..input_length).map(|i| (i * 37 + 3) as u8).collect();
                    let payload_length = input_length + 3;
                    let capacity = if enough_output {
                        payload_length + 5 * payload_length.div_ceil(65535)
                    } else {
                        4
                    };
                    let mut output = vec![0xa5; capacity + 2];
                    stream.next_in = input.as_mut_ptr();
                    stream.avail_in = input_length as _;
                    stream.next_out = output[1..].as_mut_ptr();
                    stream.avail_out = capacity as _;

                    let last =
                        unsafe { stream.emit_stored_direct_with_history(32768, false, true) };

                    assert_eq!(last, enough_output);
                    let consumed = input_length - stream.avail_in as usize;
                    let written = capacity - stream.avail_out as usize;
                    let mut payload = Vec::new();
                    let mut cursor = 1;
                    while cursor < written + 1 {
                        let length =
                            u16::from_le_bytes([output[cursor + 1], output[cursor + 2]]) as usize;
                        let end = cursor + 5 + length;
                        assert!(end <= written + 1);
                        assert_eq!(output[cursor], u8::from(last && end == written + 1));
                        payload.extend_from_slice(&output[cursor + 5..end]);
                        cursor = end;
                    }
                    assert_eq!(cursor, written + 1);
                    if enough_output {
                        assert_eq!(payload, [&window[start - 3..start], &input].concat());
                        assert_eq!(stream.state.block_start, stream.state.strstart as isize);
                        assert_eq!(stream.avail_in, 0);
                    } else {
                        assert!(payload.is_empty());
                        assert_eq!(stream.state.block_start, (start - 3) as isize);
                    }
                    let accepted = [&window[..start], &input[..consumed]].concat();
                    let retained = stream.state.w_size.min(accepted.len());
                    assert_eq!(
                        &stream.state.window.filled()
                            [stream.state.strstart - retained..stream.state.strstart],
                        &accepted[accepted.len() - retained..]
                    );
                    if consumed == 0 {
                        assert_eq!(stream.state.window.filled(), window);
                    }
                    assert!(stream.state.insert <= stream.state.strstart);
                    assert!(stream.state.insert <= stream.state.w_size);
                    assert_eq!(stream.total_in as usize, consumed);
                    assert_eq!(stream.total_out as usize, written);
                    assert_eq!(output[0], 0xa5);
                    assert!(output[written + 1..].iter().all(|byte| *byte == 0xa5));
                    let _ = crate::deflate::end(unsafe {
                        stream.as_partially_init().as_maybe_uninit()
                    });
                }
            }
        }
    }

    #[test]
    fn stored_stream_direct_batch_stops_at_supply_and_final_boundaries() {
        for input_length in [0, 7, 65535, 131071] {
            for left in [0, 3] {
                for capacity in [0, 4, 5, 12, 65540, 131100] {
                    for finish in [false, true] {
                        let mut stream = DeflateStream::new(crate::deflate::DeflateConfig {
                            level: 0,
                            window_bits: -15,
                            ..Default::default()
                        });
                        let mut input: Vec<u8> =
                            (0..input_length).map(|i| (i * 37 + 3) as u8).collect();
                        let mut output = vec![0xa5; capacity + 2];
                        let history = [4, 9, 16];
                        stream.state.window.filled_mut()[10..13].copy_from_slice(&history);
                        stream.state.block_start = 10;
                        stream.state.strstart = 10 + left;
                        stream.next_in = input.as_mut_ptr();
                        stream.avail_in = input_length as _;
                        stream.total_in =
                            core::ffi::c_ulong::MAX - input_length as core::ffi::c_ulong;
                        stream.next_out = output[1..].as_mut_ptr();
                        stream.avail_out = capacity as _;
                        stream.total_out = core::ffi::c_ulong::MAX - capacity as core::ffi::c_ulong;
                        stream.adler = 101;
                        let window = stream.state.window.filled().to_vec();
                        let initial_total_in = stream.total_in;
                        let initial_total_out = stream.total_out;

                        let final_block =
                            unsafe { stream.emit_stored_direct_batch(32768, !finish, finish) };

                        let consumed = input_length - stream.avail_in as usize;
                        let written = capacity - stream.avail_out as usize;
                        let mut cursor = 1;
                        let mut payload = Vec::new();
                        let mut saw_final = false;
                        while cursor < written + 1 {
                            assert!(!saw_final);
                            assert!(output[cursor] <= 1);
                            saw_final = output[cursor] == 1;
                            let length =
                                u16::from_le_bytes([output[cursor + 1], output[cursor + 2]]);
                            let complement =
                                u16::from_le_bytes([output[cursor + 3], output[cursor + 4]]);
                            assert_eq!(length, !complement);
                            let end = cursor + 5 + length as usize;
                            assert!(end <= written + 1);
                            payload.extend_from_slice(&output[cursor + 5..end]);
                            cursor = end;
                        }
                        assert_eq!(cursor, written + 1);
                        assert_eq!(final_block, saw_final);
                        if final_block {
                            assert!(finish);
                            assert_eq!(consumed, input_length);
                            assert_eq!(stream.state.block_start, stream.state.strstart as isize);
                        } else {
                            assert!(stream
                                .state
                                .plan_stored_direct(
                                    stream.avail_in,
                                    stream.avail_out,
                                    32768,
                                    !finish,
                                    finish,
                                )
                                .is_none());
                        }
                        let from_window = stream.state.block_start as usize - 10;
                        assert_eq!(
                            payload,
                            [&history[..from_window], &input[..consumed]].concat()
                        );
                        assert_eq!(stream.state.window.filled(), window);
                        assert_eq!(
                            stream.total_in,
                            initial_total_in + consumed as core::ffi::c_ulong
                        );
                        assert_eq!(
                            stream.total_out,
                            initial_total_out + written as core::ffi::c_ulong
                        );
                        assert_eq!(stream.next_in, input.as_mut_ptr().wrapping_add(consumed));
                        assert_eq!(
                            stream.next_out,
                            output[1..].as_mut_ptr().wrapping_add(written)
                        );
                        assert!(stream.state.bit_writer.pending.pending().is_empty());
                        assert_eq!(stream.state.bit_writer.bits_valid, 0);
                        assert_eq!(stream.adler, 101);
                        assert_eq!(output[0], 0xa5);
                        assert!(output[written + 1..].iter().all(|byte| *byte == 0xa5));
                        let _ = crate::deflate::end(unsafe {
                            stream.as_partially_init().as_maybe_uninit()
                        });
                    }
                }
            }
        }
    }

    #[test]
    fn stored_stream_direct_block_matches_header_and_mixed_payload() {
        for left in [0, 3] {
            for length in [0, 1, 3, 7, 65535] {
                for last in [false, true] {
                    let mut stream = DeflateStream::new(crate::deflate::DeflateConfig {
                        level: 0,
                        window_bits: -15,
                        ..Default::default()
                    });
                    let mut input: Vec<u8> = (0..length).map(|i| (i * 37 + 3) as u8).collect();
                    let mut output = vec![0xa5; length + 7];
                    let history = [4, 9, 16];
                    stream.state.window.filled_mut()[10..13].copy_from_slice(&history);
                    stream.state.block_start = 10;
                    stream.state.strstart = 10 + left;
                    stream.next_in = input.as_mut_ptr();
                    stream.avail_in = length as _;
                    stream.total_in = core::ffi::c_ulong::MAX;
                    stream.next_out = output[1..].as_mut_ptr();
                    stream.avail_out = (length + 5) as _;
                    stream.total_out = core::ffi::c_ulong::MAX - (length + 5) as core::ffi::c_ulong;
                    stream.adler = 101;
                    let window = stream.state.window.filled().to_vec();
                    let from_window = left.min(length);
                    let consumed = length - from_window;

                    assert_eq!(
                        unsafe { stream.emit_stored_direct(length, left, last) },
                        consumed
                    );
                    assert_eq!(output[0], 0xa5);
                    assert_eq!(output[length + 6], 0xa5);
                    assert_eq!(output[1], u8::from(last));
                    assert_eq!(&output[2..4], &(length as u16).to_le_bytes());
                    assert_eq!(&output[4..6], &(!(length as u16)).to_le_bytes());
                    assert_eq!(&output[6..6 + from_window], &history[..from_window]);
                    assert_eq!(&output[6 + from_window..6 + length], &input[..consumed]);
                    assert_eq!(stream.state.window.filled(), window);
                    assert_eq!(stream.state.block_start, (10 + from_window) as isize);
                    assert_eq!(stream.avail_in as usize, length - consumed);
                    assert_eq!(stream.next_in, input.as_mut_ptr().wrapping_add(consumed));
                    assert_eq!(
                        stream.total_in,
                        core::ffi::c_ulong::MAX.wrapping_add(consumed as _)
                    );
                    assert_eq!(stream.avail_out, 0);
                    assert_eq!(stream.next_out, output[6 + length..].as_mut_ptr());
                    assert_eq!(stream.total_out, core::ffi::c_ulong::MAX);
                    assert!(stream.state.bit_writer.pending.pending().is_empty());
                    assert_eq!(stream.state.bit_writer.bits_valid, 0);
                    assert_eq!(stream.adler, 101);
                    let _ = crate::deflate::end(unsafe {
                        stream.as_partially_init().as_maybe_uninit()
                    });
                }
            }
        }
    }

    #[test]
    fn stored_stream_buffering_preserves_queued_bytes_across_sliding_boundaries() {
        let w = 32768;
        for (block, start, available) in [
            (w, w + 3, w - 3),
            (w, w + 3, w - 2),
            (w - 1, w + 3, w + 7),
            (w, w, w + 1),
            (w + 9, 2 * w, 1),
            (0, 0, 0),
        ] {
            for matches in [0, 1, 2, u8::MAX] {
                let mut stream = DeflateStream::new(crate::deflate::DeflateConfig {
                    level: 0,
                    window_bits: -15,
                    ..Default::default()
                });
                assert_eq!(stream.state.w_size, w);
                for (i, byte) in stream.state.window.filled_mut().iter_mut().enumerate() {
                    *byte = (i * 37 + i / 251) as u8;
                }
                let mut expected = stream.state.window.filled().to_vec();
                let mut queued = expected[block..start].to_vec();
                let mut input: Vec<u8> = (0..available).map(|i| (i * 19 + 7) as u8).collect();
                stream.state.block_start = block as isize;
                stream.state.strstart = start;
                stream.state.insert = start.min(w);
                stream.state.matches = matches;
                stream.next_in = input.as_mut_ptr();
                stream.avail_in = available as _;
                stream.total_in = core::ffi::c_ulong::MAX;
                stream.total_out = 123;
                stream.adler = 456;

                let slide = available > 2 * w - start && block >= w;
                let prepared = if slide { start - w } else { start };
                let copied = available.min(2 * w - prepared);
                if slide {
                    expected.copy_within(w..start, 0);
                }
                expected[prepared..prepared + copied].copy_from_slice(&input[..copied]);
                queued.extend_from_slice(&input[..copied]);
                assert_eq!(unsafe { stream.buffer_stored_input() }, copied);
                assert_eq!(stream.state.window.filled(), expected);
                assert_eq!(stream.state.strstart, prepared + copied);
                assert_eq!(
                    stream.state.block_start,
                    (if slide { block - w } else { block }) as isize
                );
                assert_eq!(
                    &stream.state.window.filled()
                        [stream.state.block_start as usize..stream.state.strstart],
                    queued
                );
                assert_eq!(
                    stream.state.matches,
                    if slide && matches < 2 {
                        matches + 1
                    } else {
                        matches
                    }
                );
                assert_eq!(
                    stream.state.insert,
                    (start.min(w).min(prepared) + copied).min(w)
                );
                assert_eq!(stream.avail_in as usize, available - copied);
                assert_eq!(stream.next_in, input.as_mut_ptr().wrapping_add(copied));
                assert_eq!(
                    stream.total_in,
                    core::ffi::c_ulong::MAX.wrapping_add(copied as _)
                );
                assert_eq!(stream.total_out, 123);
                assert_eq!(stream.adler, 456);
                let _ =
                    crate::deflate::end(unsafe { stream.as_partially_init().as_maybe_uninit() });
            }
        }
    }

    #[test]
    fn stored_stream_refill_and_window_output_preserve_guards() {
        for count in [1, 3, 7, 32] {
            let mut input: Vec<u8> = (0..count + 2).map(|i| (i * 37 + 3) as u8).collect();
            let mut output = vec![0x5a; count + 3];
            let mut stream = DeflateStream::new(crate::deflate::DeflateConfig {
                level: 0,
                window_bits: -15,
                ..Default::default()
            });
            stream.state.window.filled_mut().fill(0xa5);
            stream.state.strstart = 12;
            stream.state.block_start = 12;
            stream.state.insert = stream.state.w_size - 3;
            stream.next_in = input[1..].as_mut_ptr();
            stream.avail_in = (count + 1) as _;
            stream.total_in = core::ffi::c_ulong::MAX;
            stream.next_out = output[1..].as_mut_ptr();
            stream.avail_out = (count + 1) as _;
            stream.total_out = core::ffi::c_ulong::MAX;
            stream.adler = 123;

            unsafe { stream.refill_stored_input(count) };
            assert_eq!(stream.avail_in, 1);
            assert_eq!(stream.total_in, (count - 1) as _);
            assert_eq!(stream.next_in, input[1 + count..].as_mut_ptr());
            assert_eq!(stream.state.strstart, 12 + count);
            assert_eq!(stream.state.block_start, 12);
            assert_eq!(stream.state.insert, stream.state.w_size - 3 + count.min(3));
            let window = stream.state.window.filled();
            assert!(window[..12].iter().all(|&byte| byte == 0xa5));
            assert_eq!(&window[12..12 + count], &input[1..1 + count]);
            assert!(window[12 + count..].iter().all(|&byte| byte == 0xa5));
            assert!(output.iter().all(|&byte| byte == 0x5a));
            assert_eq!(stream.total_out, core::ffi::c_ulong::MAX);

            unsafe { stream.copy_stored_window(count) };
            assert_eq!(stream.avail_out, 1);
            assert_eq!(stream.total_out, (count - 1) as _);
            assert_eq!(stream.next_out, output[1 + count..].as_mut_ptr());
            assert_eq!(stream.state.block_start, (12 + count) as isize);
            assert_eq!(&output[1..1 + count], &input[1..1 + count]);
            assert_eq!(output[0], 0x5a);
            assert!(output[1 + count..].iter().all(|&byte| byte == 0x5a));
            assert_eq!(stream.total_in, (count - 1) as _);
            assert_eq!(stream.adler, 123);
            assert!(stream.state.bit_writer.pending.pending().is_empty());
            let _ = crate::deflate::end(unsafe { stream.as_partially_init().as_maybe_uninit() });
        }
    }

    #[test]
    fn direct_stored_copy_wraps_counters_and_preserves_output_guards() {
        for length in [0, 1, 7, 32] {
            for requested in [0, 1, 7, usize::MAX] {
                for initial_total in [0, core::ffi::c_ulong::MAX - 3, core::ffi::c_ulong::MAX] {
                    let mut input: Vec<u8> = (0..length).map(|i| (i * 37 + 3) as u8).collect();
                    let mut output = vec![0xa5; length + 2];
                    let mut stream = DeflateStream::new(crate::deflate::DeflateConfig {
                        level: 0,
                        window_bits: -15,
                        ..Default::default()
                    });
                    let source = input.as_mut_ptr();
                    let destination = output[1..].as_mut_ptr();
                    stream.next_in = source;
                    stream.avail_in = length as _;
                    stream.total_in = initial_total;
                    stream.next_out = destination;
                    stream.avail_out = length as _;
                    stream.total_out = initial_total;
                    let copied = read_buf_direct_copy(&mut stream, requested);
                    let expected = length.min(requested);
                    assert_eq!(copied, expected);
                    assert_eq!(stream.next_in, source.wrapping_add(expected));
                    assert_eq!(stream.next_out, destination.wrapping_add(expected));
                    assert_eq!(stream.avail_in as usize, length - expected);
                    assert_eq!(stream.avail_out as usize, length - expected);
                    let expected_total = (initial_total as u128 + expected as u128)
                        % (core::ffi::c_ulong::MAX as u128 + 1);
                    assert_eq!(stream.total_in as u128, expected_total);
                    assert_eq!(stream.total_out as u128, expected_total);
                    assert_eq!(&output[1..expected + 1], &input[..expected]);
                    assert_eq!(output[0], 0xa5);
                    assert!(output[expected + 1..].iter().all(|&byte| byte == 0xa5));
                    let _ = crate::deflate::end(unsafe {
                        stream.as_partially_init().as_maybe_uninit()
                    });
                }
            }
        }
    }
}
