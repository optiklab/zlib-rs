use libz_rs_sys::{
    inflate, inflateEnd, inflateInit2_, z_stream, zlibVersion, Z_BUF_ERROR, Z_DATA_ERROR,
    Z_NEED_DICT, Z_NO_FLUSH, Z_OK, Z_STREAM_END,
};

fn header(cmf: u8, flags: u8) -> [u8; 2] {
    let flags = flags & 0xe0;
    let value = u16::from_be_bytes([cmf, flags]);
    [cmf, flags | ((31 - value % 31) % 31) as u8]
}

#[test]
#[cfg(target_pointer_width = "32")]
#[ignore = "processes 4 GiB of decoded output using bounded buffers"]
fn output_counter_wraps_when_the_final_payload_reaches_the_trailer() {
    let mut stream = z_stream::default();
    let mut output = vec![0x5a; 65535];
    let mut block = vec![0; 65540];
    block[..5].copy_from_slice(&[0, 255, 255, 0, 0]);
    unsafe {
        assert_eq!(
            inflateInit2_(
                &mut stream,
                15,
                zlibVersion(),
                core::mem::size_of::<z_stream>() as i32,
            ),
            Z_OK
        );
        let prefix = header(0x78, 0);
        stream.next_in = prefix.as_ptr();
        stream.avail_in = prefix.len() as _;
        stream.next_out = output.as_mut_ptr();
        stream.avail_out = output.len() as _;
        assert_eq!(inflate(&mut stream, Z_NO_FLUSH), Z_OK);
        for index in 0..65537u64 {
            stream.next_in = block.as_ptr();
            stream.avail_in = block.len() as _;
            stream.next_out = output.as_mut_ptr();
            stream.avail_out = output.len() as _;
            assert_eq!(inflate(&mut stream, Z_NO_FLUSH), Z_OK);
            assert_eq!(stream.avail_in, 0);
            assert_eq!(stream.avail_out, 0);
            assert_eq!(stream.total_out as u64, (index + 1) * 65535);
        }
        assert_eq!(stream.total_out, u32::MAX);
        let checksum = ((((1u64 << 32) % 65521) << 16) | 1) as u32;
        let mut final_block = vec![1, 1, 0, 254, 255, 0];
        final_block.extend_from_slice(&checksum.to_be_bytes());
        final_block.push(0xa5);
        stream.next_in = final_block.as_ptr();
        stream.avail_in = final_block.len() as _;
        stream.next_out = output.as_mut_ptr();
        stream.avail_out = output.len() as _;
        assert_eq!(inflate(&mut stream, Z_NO_FLUSH), Z_STREAM_END);
        assert_eq!(stream.total_out, 0);
        assert_eq!(stream.adler, checksum);
        assert_eq!(stream.avail_in, 1);
        assert_eq!(
            stream.next_in,
            final_block[final_block.len() - 1..].as_ptr()
        );
        assert_eq!(stream.avail_out as usize, output.len() - 1);
        assert!(output.iter().all(|byte| *byte == 0));
        assert_eq!(inflateEnd(&mut stream), Z_OK);
    }
}

#[test]
fn zlib_headers_resume_with_window_defaults_and_all_compression_levels() {
    for cmf in [0x08, 0x78] {
        for level in [0, 0x40, 0x80, 0xc0] {
            let prefix = header(cmf, level);
            let encoded = [prefix[0], prefix[1], 0x03, 0x00, 0, 0, 0, 1, 0xa5];
            for window in [0, i32::from(cmf >> 4) + 8] {
                for chunk in [1, 2, 3, encoded.len()] {
                    let mut input = encoded;
                    let mut output = [0x5a];
                    let mut stream = z_stream::default();
                    unsafe {
                        assert_eq!(
                            inflateInit2_(
                                &mut stream,
                                window,
                                zlibVersion(),
                                core::mem::size_of::<z_stream>() as i32,
                            ),
                            Z_OK
                        );
                        stream.next_out = output.as_mut_ptr();
                        stream.avail_out = 1;
                        let mut offered = 0;
                        let mut calls = 0;
                        loop {
                            if stream.avail_in == 0 && offered < input.len() {
                                let available = chunk.min(input.len() - offered);
                                stream.next_in = input[offered..].as_mut_ptr();
                                stream.avail_in = available as _;
                                offered += available;
                            }
                            let code = inflate(&mut stream, Z_NO_FLUSH);
                            assert_eq!(
                                (stream.total_out, stream.avail_out, output),
                                (0, 1, [0x5a])
                            );
                            assert!(stream.total_in <= 8);
                            assert_eq!(
                                stream.avail_in as usize,
                                offered - stream.total_in as usize
                            );
                            if code == Z_STREAM_END {
                                break;
                            }
                            assert!(code == Z_OK || code == Z_BUF_ERROR);
                            calls += 1;
                            assert!(calls <= input.len() + 4);
                        }
                        assert_eq!(stream.total_in, 8);
                        assert_eq!(stream.next_in, input[8..].as_mut_ptr());
                        assert_eq!(input, encoded);
                        assert_eq!(inflateEnd(&mut stream), Z_OK);
                    }
                }
            }
        }
    }
}

#[test]
fn dictionary_headers_stop_after_the_big_endian_dictionary_identifier() {
    let prefix = header(0x78, 0x20);
    let encoded = [prefix[0], prefix[1], 0x12, 0x34, 0x56, 0x78, 0xa5, 0x5a];
    for chunk in [1, 2, 3, encoded.len()] {
        let mut input = encoded;
        let mut output = [0x5a];
        let mut stream = z_stream::default();
        unsafe {
            assert_eq!(
                inflateInit2_(
                    &mut stream,
                    15,
                    zlibVersion(),
                    core::mem::size_of::<z_stream>() as i32,
                ),
                Z_OK
            );
            stream.next_out = output.as_mut_ptr();
            stream.avail_out = 1;
            let mut offered = 0;
            let mut calls = 0;
            loop {
                if stream.avail_in == 0 && offered < input.len() {
                    let available = chunk.min(input.len() - offered);
                    stream.next_in = input[offered..].as_mut_ptr();
                    stream.avail_in = available as _;
                    offered += available;
                }
                let code = inflate(&mut stream, Z_NO_FLUSH);
                assert_eq!((stream.total_out, stream.avail_out, output), (0, 1, [0x5a]));
                if code == Z_NEED_DICT {
                    break;
                }
                assert!(code == Z_OK || code == Z_BUF_ERROR);
                calls += 1;
                assert!(calls <= input.len() + 4);
            }
            assert_eq!(stream.adler, 0x1234_5678);
            assert_eq!(stream.next_in, input[6..].as_mut_ptr());
            assert_eq!(stream.avail_in as usize, offered - 6);
            assert_eq!(input, encoded);
            assert_eq!(inflateEnd(&mut stream), Z_OK);
        }
    }
}

#[test]
fn dictionary_identifier_survives_null_empty_retries_at_every_partial_octet() {
    let prefix = header(0x78, 0x20);
    let encoded = [prefix[0], prefix[1], 0x12, 0x34, 0x56, 0x78, 0xa5, 0x5a];
    for split in 0..4 {
        let mut output = [0x5a];
        let mut stream = z_stream::default();
        unsafe {
            assert_eq!(
                inflateInit2_(
                    &mut stream,
                    15,
                    zlibVersion(),
                    core::mem::size_of::<z_stream>() as i32,
                ),
                Z_OK
            );
            stream.next_out = output.as_mut_ptr();
            stream.avail_out = 1;
            stream.next_in = encoded.as_ptr();
            stream.avail_in = (2 + split) as _;
            assert_eq!(inflate(&mut stream, Z_NO_FLUSH), Z_OK);
            assert_eq!(stream.total_in as usize, 2 + split);
            assert_eq!(stream.avail_in, 0);
            assert_eq!(stream.adler, 1);
            stream.next_in = core::ptr::null();
            assert_eq!(inflate(&mut stream, Z_NO_FLUSH), Z_BUF_ERROR);
            assert!(stream.next_in.is_null());
            assert_eq!(stream.total_in as usize, 2 + split);
            assert_eq!(stream.adler, 1);
            stream.next_in = encoded[2 + split..].as_ptr();
            stream.avail_in = (encoded.len() - 2 - split) as _;
            assert_eq!(inflate(&mut stream, Z_NO_FLUSH), Z_NEED_DICT);
            assert_eq!(stream.adler, 0x1234_5678);
            assert_eq!(stream.total_in, 6);
            assert_eq!(stream.next_in, encoded[6..].as_ptr());
            assert_eq!(stream.avail_in, 2);
            assert_eq!((stream.total_out, stream.avail_out, output), (0, 1, [0x5a]));
            assert_eq!(inflateEnd(&mut stream), Z_OK);
        }
    }
}

#[test]
fn invalid_headers_preserve_first_error_and_window_restrictions() {
    let cases: [([u8; 2], i32, &[u8]); 6] = [
        ([0x79, 0], 15, b"incorrect header check"),
        (header(0x79, 0), 15, b"unknown compression method"),
        (header(0x88, 0), 15, b"invalid window size"),
        (header(0x88, 0), 0, b"invalid window size"),
        (header(0x78, 0), 8, b"invalid window size"),
        (header(0x78, 0), 31, b"incorrect header check"),
    ];
    for (prefix, window, message) in cases {
        let mut input = [prefix[0], prefix[1], 0xa5];
        let mut output = [0x5a];
        let mut stream = z_stream::default();
        unsafe {
            assert_eq!(
                inflateInit2_(
                    &mut stream,
                    window,
                    zlibVersion(),
                    core::mem::size_of::<z_stream>() as i32,
                ),
                Z_OK
            );
            stream.next_in = input.as_mut_ptr();
            stream.avail_in = input.len() as _;
            stream.next_out = output.as_mut_ptr();
            stream.avail_out = 1;
            assert_eq!(inflate(&mut stream, Z_NO_FLUSH), Z_DATA_ERROR);
            assert!(!stream.msg.is_null());
            assert_eq!(core::ffi::CStr::from_ptr(stream.msg).to_bytes(), message);
            assert_eq!((stream.total_out, stream.avail_out, output), (0, 1, [0x5a]));
            assert_eq!(inflateEnd(&mut stream), Z_OK);
        }
    }
}

#[test]
fn zlib_checksum_words_accept_network_order_and_reject_a_changed_high_octet() {
    let expected = b"RFC1950 trailer byte order\0";
    let wire = [
        0x78, 0x9c, 0x0b, 0x72, 0x73, 0x36, 0xb4, 0x34, 0x35, 0x50, 0x28, 0x29, 0x4a, 0xcc, 0xcc,
        0x49, 0x2d, 0x52, 0x48, 0xaa, 0x2c, 0x49, 0x55, 0xc8, 0x2f, 0x4a, 0x49, 0x2d, 0x62, 0x00,
        0x00, 0x75, 0x65, 0x08, 0xce,
    ];
    for corrupt in [false, true] {
        let mut encoded = wire.to_vec();
        if corrupt {
            encoded[wire.len() - 4] ^= 1;
        }
        let end = encoded.len();
        encoded.push(0xa5);
        for chunk in 1..=encoded.len() {
            let mut input = encoded.clone();
            let mut output = [0x5a; 28];
            let mut stream = z_stream::default();
            unsafe {
                assert_eq!(
                    inflateInit2_(
                        &mut stream,
                        15,
                        zlibVersion(),
                        core::mem::size_of::<z_stream>() as i32,
                    ),
                    Z_OK
                );
                stream.next_out = output.as_mut_ptr();
                stream.avail_out = output.len() as _;
                let mut offered = 0;
                let mut calls = 0;
                loop {
                    if stream.avail_in == 0 && offered < input.len() {
                        let available = chunk.min(input.len() - offered);
                        stream.next_in = input[offered..].as_mut_ptr();
                        stream.avail_in = available as _;
                        offered += available;
                    }
                    let code = inflate(&mut stream, Z_NO_FLUSH);
                    let written = stream.total_out as usize;
                    assert!(written <= expected.len());
                    assert_eq!(&output[..written], &expected[..written]);
                    let final_code = if corrupt { Z_DATA_ERROR } else { Z_STREAM_END };
                    if code == final_code {
                        break;
                    }
                    assert!(code == Z_OK || code == Z_BUF_ERROR);
                    calls += 1;
                    assert!(calls <= input.len() + 4);
                }
                assert_eq!(stream.total_out as usize, expected.len());
                if corrupt {
                    assert!(!stream.msg.is_null());
                    assert_eq!(
                        core::ffi::CStr::from_ptr(stream.msg).to_bytes(),
                        b"incorrect data check"
                    );
                } else {
                    assert_eq!(stream.total_in as usize, end);
                    assert_eq!(stream.next_in, input[end..].as_mut_ptr());
                    assert_eq!(stream.avail_in as usize, offered - end);
                }
                assert_eq!(input, encoded);
                assert_eq!(inflateEnd(&mut stream), Z_OK);
            }
        }
    }
}
