use libz_rs_sys::{
    gz_header, inflate, inflateEnd, inflateGetHeader, inflateInit2_, inflateValidate, z_stream,
    zlibVersion, Z_BUF_ERROR, Z_DATA_ERROR, Z_NO_FLUSH, Z_OK, Z_STREAM_END,
};

// Each optional flag, including both FHCRC fixtures, independently decoded by zlib 1.3.1.
const HEADERS: [&[u8]; 7] = [
    &[0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 255],
    &[0x1f, 0x8b, 8, 1, 0, 0, 0, 0, 0, 255],
    &[0x1f, 0x8b, 8, 2, 0, 0, 0, 0, 0, 255, 0x90, 0xc9],
    &[0x1f, 0x8b, 8, 4, 0, 0, 0, 0, 0, 255, 0, 0],
    &[0x1f, 0x8b, 8, 8, 0, 0, 0, 0, 0, 255, 0],
    &[0x1f, 0x8b, 8, 16, 0, 0, 0, 0, 0, 255, 0],
    &[
        0x1f, 0x8b, 8, 31, 0, 0, 0, 0, 0, 255, 0, 0, 0, 0, 0x96, 0xea,
    ],
];

#[test]
fn gzip_strings_resume_and_preserve_truncated_header_buffers() {
    let name = b"file\0";
    let comment = b"comment\0";
    let mut encoded = vec![0x1f, 0x8b, 8, 24, 0, 0, 0, 0, 0, 255];
    encoded.extend_from_slice(name);
    encoded.extend_from_slice(comment);
    encoded.extend_from_slice(&[3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xa5]);
    for name_capacity in [0, 1, name.len() - 1, name.len() + 1] {
        for comment_capacity in [0, 1, comment.len() - 1, comment.len() + 1] {
            for split in 0..encoded.len() - 1 {
                let mut stream = z_stream::default();
                let mut name_buffer = vec![0x5a; name_capacity + 1];
                let mut comment_buffer = vec![0x5a; comment_capacity + 1];
                let mut header = gz_header {
                    name: name_buffer.as_mut_ptr(),
                    name_max: name_capacity as _,
                    comment: comment_buffer.as_mut_ptr(),
                    comm_max: comment_capacity as _,
                    ..Default::default()
                };
                let mut output = [0x5a];
                unsafe {
                    assert_eq!(
                        inflateInit2_(
                            &mut stream,
                            31,
                            zlibVersion(),
                            core::mem::size_of::<z_stream>() as i32,
                        ),
                        Z_OK
                    );
                    assert_eq!(inflateGetHeader(&mut stream, &mut header), Z_OK);
                    stream.next_out = output.as_mut_ptr();
                    stream.avail_out = 1;
                    stream.next_in = encoded.as_ptr();
                    stream.avail_in = split as _;
                    assert_eq!(
                        inflate(&mut stream, Z_NO_FLUSH),
                        if split == 0 { Z_BUF_ERROR } else { Z_OK }
                    );
                    let before_name = name_buffer.clone();
                    let before_comment = comment_buffer.clone();
                    stream.next_in = core::ptr::null();
                    stream.avail_in = 0;
                    assert_eq!(inflate(&mut stream, Z_NO_FLUSH), Z_BUF_ERROR);
                    assert_eq!(name_buffer, before_name);
                    assert_eq!(comment_buffer, before_comment);
                    stream.next_in = encoded[split..].as_ptr();
                    stream.avail_in = (encoded.len() - split) as _;
                    assert_eq!(inflate(&mut stream, Z_NO_FLUSH), Z_STREAM_END);
                    assert_eq!(header.done, 1);
                    assert_eq!(stream.total_in as usize, encoded.len() - 1);
                    assert_eq!(stream.avail_in, 1);
                    assert_eq!(stream.next_in, encoded[encoded.len() - 1..].as_ptr());
                    assert_eq!((stream.total_out, output), (0, [0x5a]));
                    assert_eq!(inflateEnd(&mut stream), Z_OK);
                }
                for (buffer, expected, capacity) in [
                    (&name_buffer, &name[..], name_capacity),
                    (&comment_buffer, &comment[..], comment_capacity),
                ] {
                    let copied = capacity.min(expected.len());
                    assert_eq!(&buffer[..copied], &expected[..copied]);
                    assert!(buffer[copied..].iter().all(|&byte| byte == 0x5a));
                }
            }
        }
    }
}

#[test]
fn gzip_length_survives_null_retries_and_honors_validation_at_each_split() {
    for corrupt in [false, true] {
        let encoded = [
            0x1f,
            0x8b,
            8,
            0,
            0,
            0,
            0,
            0,
            0,
            255,
            3,
            0,
            0,
            0,
            0,
            0,
            u8::from(corrupt),
            0,
            0,
            0,
            0xa5,
        ];
        for validate in [false, true] {
            for split in 0..4 {
                let mut stream = z_stream::default();
                let mut output = [0x5a];
                unsafe {
                    assert_eq!(
                        inflateInit2_(
                            &mut stream,
                            31,
                            zlibVersion(),
                            core::mem::size_of::<z_stream>() as i32,
                        ),
                        Z_OK
                    );
                    assert_eq!(inflateValidate(&mut stream, i32::from(validate)), Z_OK);
                    stream.next_out = output.as_mut_ptr();
                    stream.avail_out = 1;
                    stream.next_in = encoded.as_ptr();
                    stream.avail_in = (16 + split) as _;
                    assert_eq!(inflate(&mut stream, Z_NO_FLUSH), Z_OK);
                    assert_eq!(stream.total_in as usize, 16 + split);
                    assert_eq!(stream.avail_in, 0);
                    stream.next_in = core::ptr::null();
                    assert_eq!(inflate(&mut stream, Z_NO_FLUSH), Z_BUF_ERROR);
                    assert!(stream.next_in.is_null());
                    assert_eq!(stream.total_in as usize, 16 + split);
                    stream.next_in = encoded[16 + split..].as_ptr();
                    stream.avail_in = (encoded.len() - 16 - split) as _;
                    let rejected = validate && corrupt;
                    assert_eq!(
                        inflate(&mut stream, Z_NO_FLUSH),
                        if rejected { Z_DATA_ERROR } else { Z_STREAM_END }
                    );
                    assert_eq!(stream.total_in, 20);
                    assert_eq!(stream.next_in, encoded[20..].as_ptr());
                    assert_eq!(stream.avail_in, 1);
                    if rejected {
                        assert!(!stream.msg.is_null());
                        assert_eq!(
                            core::ffi::CStr::from_ptr(stream.msg).to_bytes(),
                            b"incorrect length check"
                        );
                    }
                    assert_eq!((stream.total_out, stream.avail_out, output), (0, 1, [0x5a]));
                    assert_eq!(inflateEnd(&mut stream), Z_OK);
                }
            }
        }
    }
}

#[test]
fn gzip_headers_resume_with_each_optional_flag_and_preserve_trailing_input() {
    for header in HEADERS {
        let mut encoded = header.to_vec();
        encoded.extend_from_slice(&[0x03, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xa5]);
        let end = encoded.len() - 1;
        for window in [31, 47] {
            for chunk in 1..=encoded.len() {
                let mut input = encoded.clone();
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
                        assert_eq!((stream.total_out, stream.avail_out, output), (0, 1, [0x5a]));
                        assert!(stream.total_in as usize <= end);
                        assert_eq!(stream.avail_in as usize, offered - stream.total_in as usize);
                        if code == Z_STREAM_END {
                            break;
                        }
                        assert!(code == Z_OK || code == Z_BUF_ERROR);
                        calls += 1;
                        assert!(calls <= input.len() + 4);
                    }
                    assert_eq!(stream.total_in as usize, end);
                    assert_eq!(stream.next_in, input[end..].as_mut_ptr());
                    assert_eq!(input, encoded);
                    assert_eq!(inflateEnd(&mut stream), Z_OK);
                }
            }
        }
    }
}

#[test]
fn gzip_trailer_words_accept_little_endian_and_reject_changed_crc_and_length_octets() {
    let expected = b"RFC1952 gzip trailer byte order\0";
    let wire = [
        0x1f, 0x8b, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x0a, 0x0b, 0x72, 0x73, 0x36, 0xb4,
        0x34, 0x35, 0x52, 0x48, 0xaf, 0xca, 0x2c, 0x50, 0x28, 0x29, 0x4a, 0xcc, 0xcc, 0x49, 0x2d,
        0x52, 0x48, 0xaa, 0x2c, 0x49, 0x55, 0xc8, 0x2f, 0x4a, 0x49, 0x2d, 0x62, 0x00, 0x00, 0xf2,
        0x1a, 0xe5, 0x7a, 0x20, 0x00, 0x00, 0x00,
    ];
    for corrupt in [None, Some(5), Some(1)] {
        let mut encoded = wire.to_vec();
        if let Some(offset) = corrupt {
            encoded[wire.len() - offset] ^= 1;
        }
        let end = encoded.len();
        encoded.push(0xa5);
        for window in [31, 47] {
            for chunk in 1..=encoded.len() {
                let mut input = encoded.clone();
                let mut output = [0x5a; 33];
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
                        let final_code = if corrupt.is_some() {
                            Z_DATA_ERROR
                        } else {
                            Z_STREAM_END
                        };
                        if code == final_code {
                            break;
                        }
                        assert!(code == Z_OK || code == Z_BUF_ERROR);
                        calls += 1;
                        assert!(calls <= input.len() + 4);
                    }
                    assert_eq!(stream.total_out as usize, expected.len());
                    if let Some(offset) = corrupt {
                        assert!(!stream.msg.is_null());
                        assert_eq!(
                            core::ffi::CStr::from_ptr(stream.msg).to_bytes(),
                            if offset == 5 {
                                b"incorrect data check".as_slice()
                            } else {
                                b"incorrect length check".as_slice()
                            }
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
}

#[test]
fn gzip_method_errors_precede_reserved_flags_and_reject_each_reserved_bit() {
    let cases: [(u8, u8, &[u8]); 6] = [
        (9, 0, b"unknown compression method"),
        (9, 0xe0, b"unknown compression method"),
        (8, 0x20, b"unknown header flags set"),
        (8, 0x40, b"unknown header flags set"),
        (8, 0x80, b"unknown header flags set"),
        (8, 0xe0, b"unknown header flags set"),
    ];
    for (method, flags, message) in cases {
        for window in [31, 47] {
            for chunk in [1, 2, 3, 5] {
                let mut input = [0x1f, 0x8b, method, flags, 0xa5];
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
                        assert_eq!((stream.total_out, stream.avail_out, output), (0, 1, [0x5a]));
                        if code == Z_DATA_ERROR {
                            break;
                        }
                        assert!(code == Z_OK || code == Z_BUF_ERROR);
                        calls += 1;
                        assert!(calls <= input.len() + 4);
                    }
                    assert!(!stream.msg.is_null());
                    assert_eq!(core::ffi::CStr::from_ptr(stream.msg).to_bytes(), message);
                    assert_eq!(inflateEnd(&mut stream), Z_OK);
                }
            }
        }
    }
}
