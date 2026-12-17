use libz_rs_sys::{
    inflate, inflateEnd, inflateInit2_, inflatePrime, inflateReset, inflateReset2,
    inflateResetKeep, z_stream, zlibVersion, Z_FINISH, Z_OK, Z_STREAM_END, Z_STREAM_ERROR,
};

#[test]
fn reset2_acceptance_extremes_and_rejection_frame() {
    let mut stream = z_stream::default();
    unsafe {
        assert_eq!(
            inflateInit2_(
                &mut stream,
                -15,
                zlibVersion(),
                core::mem::size_of::<z_stream>() as i32
            ),
            Z_OK
        );
        for bits in (-65..=80).chain([i32::MIN, i32::MIN + 1, i32::MAX - 1, i32::MAX]) {
            stream.total_in = 19;
            stream.total_out = 23;
            stream.adler = 42;
            let state = stream.state;
            let accepted = matches!(bits, -15..=-8 | 0 | 8..=16 | 24..=32 | 40..=47);
            assert_eq!(
                inflateReset2(&mut stream, bits),
                if accepted { Z_OK } else { Z_STREAM_ERROR },
                "{bits}"
            );
            assert_eq!(stream.state, state);
            assert_eq!(
                (stream.total_in, stream.total_out),
                if accepted { (0, 0) } else { (19, 23) }
            );
            if !accepted || bits < 0 {
                assert_eq!(stream.adler, 42);
            } else {
                assert_eq!(stream.adler, ((bits / 16 + 5) & 1) as _);
            }
        }
        assert_eq!(inflateEnd(&mut stream), Z_OK);
    }
}

#[test]
fn reset_variants_discard_primed_bits_and_reuse_decoder() {
    for variant in 0..3 {
        let mut stream = z_stream::default();
        let input = [3u8, 0];
        let mut output = [0x5a];
        unsafe {
            assert_eq!(
                inflateInit2_(
                    &mut stream,
                    -15,
                    zlibVersion(),
                    core::mem::size_of::<z_stream>() as i32
                ),
                Z_OK
            );
            for _ in 0..3 {
                assert_eq!(inflatePrime(&mut stream, 8, 255), Z_OK);
                stream.next_in = input.as_ptr();
                stream.avail_in = input.len() as _;
                stream.next_out = output.as_mut_ptr();
                stream.avail_out = 1;
                let result = match variant {
                    0 => inflateReset(&mut stream),
                    1 => inflateResetKeep(&mut stream),
                    _ => inflateReset2(&mut stream, -15),
                };
                assert_eq!(result, Z_OK);
                assert_eq!((stream.next_in, stream.avail_in), (input.as_ptr(), 2));
                assert_eq!(
                    (stream.next_out, stream.avail_out),
                    (output.as_mut_ptr(), 1)
                );
                assert_eq!(inflate(&mut stream, Z_FINISH), Z_STREAM_END);
                assert_eq!((stream.total_in, stream.total_out), (2, 0));
                assert_eq!(output, [0x5a]);
            }
            assert_eq!(inflateEnd(&mut stream), Z_OK);
        }
    }
}

#[test]
fn invalid_window_bits_initialization_releases_state() {
    for bits in [i32::MIN, -16, -7, 1, 7, 17, 23, 33, 39, 48, i32::MAX] {
        let mut stream = z_stream::default();
        unsafe {
            assert_eq!(
                inflateInit2_(
                    &mut stream,
                    bits,
                    zlibVersion(),
                    core::mem::size_of::<z_stream>() as i32
                ),
                Z_STREAM_ERROR
            );
        }
        assert!(stream.state.is_null());
    }
}
