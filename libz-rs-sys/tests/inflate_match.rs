use libz_rs_sys::{
    inflate, inflateEnd, inflateInit2_, z_stream, zlibVersion, Z_NO_FLUSH, Z_OK, Z_STREAM_END,
    Z_TREES,
};

// RFC 1951 fixed block: literals 0..99, then (length, distance) pairs
// (258, 100), (154, 100), (100, 100), (258, 200), then EOB.
// Independently decoded with Python's zlib 1.3.1 to 870 bytes of i % 100.
const WRAPPED_MATCH: [u8; 112] = [
    0x63, 0x60, 0x64, 0x62, 0x66, 0x61, 0x65, 0x63, 0xe7, 0xe0, 0xe4, 0xe2, 0xe6, 0xe1, 0xe5, 0xe3,
    0x17, 0x10, 0x14, 0x12, 0x16, 0x11, 0x15, 0x13, 0x97, 0x90, 0x94, 0x92, 0x96, 0x91, 0x95, 0x93,
    0x57, 0x50, 0x54, 0x52, 0x56, 0x51, 0x55, 0x53, 0xd7, 0xd0, 0xd4, 0xd2, 0xd6, 0xd1, 0xd5, 0xd3,
    0x37, 0x30, 0x34, 0x32, 0x36, 0x31, 0x35, 0x33, 0xb7, 0xb0, 0xb4, 0xb2, 0xb6, 0xb1, 0xb5, 0xb3,
    0x77, 0x70, 0x74, 0x72, 0x76, 0x71, 0x75, 0x73, 0xf7, 0xf0, 0xf4, 0xf2, 0xf6, 0xf1, 0xf5, 0xf3,
    0x0f, 0x08, 0x0c, 0x0a, 0x0e, 0x09, 0x0d, 0x0b, 0x8f, 0x88, 0x8c, 0x8a, 0x8e, 0x89, 0x8d, 0x8b,
    0x4f, 0x48, 0x4c, 0x4a, 0x1e, 0xb5, 0x63, 0xf0, 0xda, 0x41, 0x0f, 0x3b, 0x46, 0xfd, 0x01, 0x00,
];

#[test]
fn stored_tree_boundary_resumes_with_exact_public_accounting() {
    for last in [false, true] {
        for payload in [&[][..], &[41, 42, 43][..]] {
            let length = payload.len();
            let mut input = vec![u8::from(last), length as u8, 0, !(length as u8), 0xff];
            input.extend_from_slice(payload);
            if !last {
                input.extend_from_slice(&[1, 0, 0, 0xff, 0xff]);
            }
            let end = input.len();
            input.extend_from_slice(&[0x55, 0xaa]);
            let mut output = [0xa5; 5];
            let mut stream = z_stream::default();
            unsafe {
                assert_eq!(
                    inflateInit2_(
                        &mut stream,
                        -15,
                        zlibVersion(),
                        core::mem::size_of::<z_stream>() as i32,
                    ),
                    Z_OK
                );
                stream.next_in = input.as_mut_ptr();
                stream.avail_in = input.len() as _;
                stream.next_out = output.as_mut_ptr().add(1);
                stream.avail_out = 3;
                assert_eq!(inflate(&mut stream, Z_TREES), Z_OK);
                assert_eq!((stream.total_in, stream.total_out), (5, 0));
                assert_eq!(stream.data_type, if last { 320 } else { 256 });
                assert_eq!(stream.next_in, input.as_mut_ptr().add(5));
                assert_eq!(stream.avail_in as usize, input.len() - 5);
                assert_eq!(output, [0xa5; 5]);

                assert_eq!(inflate(&mut stream, Z_NO_FLUSH), Z_STREAM_END);
                assert_eq!(stream.total_in as usize, end);
                assert_eq!(stream.total_out as usize, length);
                assert_eq!(stream.avail_in, 2);
                assert_eq!(stream.avail_out as usize, 3 - length);
                assert_eq!(stream.next_in, input.as_mut_ptr().add(end));
                assert_eq!(inflateEnd(&mut stream), Z_OK);
            }
            assert_eq!(&output[1..1 + length], payload);
            assert_eq!(output[0], 0xa5);
            assert!(output[1 + length..].iter().all(|byte| *byte == 0xa5));
        }
    }
}

#[test]
fn final_partial_match_preserves_unused_output() {
    // Fixed block: ABCDEFGHIJKL, then length 3 / distance 8, then EOB.
    // Trailing bytes permit fast-loop lookahead without becoming input consumption.
    const INPUT: [u8; 23] = [
        115, 116, 114, 118, 113, 117, 115, 247, 240, 244, 242, 246, 1, 210, 0, 0, 0, 0, 0, 0, 0, 0,
        0,
    ];
    for capacity in [16usize, 64, 512] {
        let mut input = INPUT;
        let mut output = vec![0xa5; capacity + 2];
        let mut stream = z_stream::default();
        unsafe {
            assert_eq!(
                inflateInit2_(
                    &mut stream,
                    -15,
                    zlibVersion(),
                    core::mem::size_of::<z_stream>() as i32,
                ),
                Z_OK
            );
            stream.next_in = input.as_mut_ptr();
            stream.avail_in = input.len() as _;
            stream.next_out = output.as_mut_ptr().add(1);
            stream.avail_out = capacity as _;
            assert_eq!(inflate(&mut stream, Z_NO_FLUSH), Z_STREAM_END);
            assert_eq!(stream.total_out, 15);
            assert_eq!(stream.total_in, 15);
            assert_eq!(stream.avail_in, 8);
            assert_eq!(stream.avail_out as usize, capacity - 15);
            assert_eq!(inflateEnd(&mut stream), Z_OK);
        }
        assert_eq!(&output[1..16], b"ABCDEFGHIJKLEFG");
        assert_eq!(output[0], 0xa5);
        assert!(output[16..].iter().all(|&byte| byte == 0xa5));
        assert_eq!(input, INPUT);
    }
}

#[test]
fn match_crosses_wrapped_history_into_current_output_and_resumes() {
    for chunks in [&[512usize, 100, 258][..], &[512, 100, 37, 221][..]] {
        let mut input = WRAPPED_MATCH;
        let mut output = [0xa5; 870];
        let mut stream = z_stream::default();
        unsafe {
            assert_eq!(
                inflateInit2_(
                    &mut stream,
                    -9,
                    zlibVersion(),
                    core::mem::size_of::<z_stream>() as i32,
                ),
                Z_OK
            );
            stream.next_in = input.as_mut_ptr();
            stream.avail_in = input.len() as _;
            let mut written = 0;
            for &capacity in chunks {
                stream.next_out = output[written..].as_mut_ptr();
                stream.avail_out = capacity as _;
                written += capacity;
                let expected = if written == output.len() {
                    Z_STREAM_END
                } else {
                    Z_OK
                };
                assert_eq!(inflate(&mut stream, Z_NO_FLUSH), expected);
                assert_eq!(stream.avail_out, 0);
                assert_eq!(stream.total_out as usize, written);
                for (i, &byte) in output[..written].iter().enumerate() {
                    assert_eq!(byte, (i % 100) as u8, "output byte {i}, chunks {chunks:?}");
                }
            }
            assert_eq!(stream.total_in as usize, input.len());
            assert_eq!(inflateEnd(&mut stream), Z_OK);
        }
    }
}

#[test]
fn stored_blocks_resume_after_fixed_eob_with_exact_public_accounting() {
    let expected: Vec<u8> = (0..78).map(|index| (index * 37) as u8).collect();
    // Empty fixed block, then an empty stored block sharing its final octet.
    let mut encoded = vec![0x02, 0x00, 0x00, 0x00, 0xff, 0xff];
    for (last, bytes) in [(false, &expected[..13]), (true, &expected[13..])] {
        encoded.push(u8::from(last));
        let length = bytes.len() as u16;
        encoded.extend_from_slice(&length.to_le_bytes());
        encoded.extend_from_slice(&(!length).to_le_bytes());
        encoded.extend_from_slice(bytes);
    }
    let end = encoded.len();
    encoded.extend_from_slice(&[0x5a, 0xa5, 0x3c, 0xc3]);
    for input_chunk in [1, 2, 3, 4, 5, 7, 16, encoded.len()] {
        for output_chunk in [1, 2, 3, 8, 64, 86] {
            let mut input = encoded.clone();
            let mut output = [0xa5; 86];
            let mut stream = z_stream::default();
            unsafe {
                assert_eq!(
                    inflateInit2_(
                        &mut stream,
                        -15,
                        zlibVersion(),
                        core::mem::size_of::<z_stream>() as i32,
                    ),
                    Z_OK
                );
                let mut offered = 0;
                let mut calls = 0;
                loop {
                    if stream.avail_in == 0 && offered < input.len() {
                        let available = input_chunk.min(input.len() - offered);
                        stream.next_in = input[offered..].as_mut_ptr();
                        stream.avail_in = available as _;
                        offered += available;
                    }
                    let written = stream.total_out as usize;
                    let consumed = stream.total_in as usize;
                    stream.next_out = output[written..].as_mut_ptr();
                    stream.avail_out = output_chunk.min(output.len() - written) as _;
                    let result = inflate(&mut stream, Z_NO_FLUSH);
                    let final_written = stream.total_out as usize;
                    let final_consumed = stream.total_in as usize;
                    assert!(final_written <= expected.len());
                    assert!(final_consumed <= end);
                    assert_eq!(&output[..final_written], &expected[..final_written]);
                    assert!(output[final_written..].iter().all(|byte| *byte == 0xa5));
                    assert_eq!(stream.avail_in as usize, offered - final_consumed);
                    if result == Z_STREAM_END {
                        assert_eq!(final_written, expected.len());
                        assert_eq!(final_consumed, end);
                        break;
                    }
                    assert_eq!(result, Z_OK);
                    assert!(final_consumed > consumed || final_written > written);
                    calls += 1;
                    assert!(calls <= input.len() + output.len());
                }
                assert_eq!(inflateEnd(&mut stream), Z_OK);
            }
            assert_eq!(input, encoded);
        }
    }
}
