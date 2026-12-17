use libz_rs_sys::{
    deflate, deflateEnd, deflateInit2_, deflatePending, deflateReset, deflateResetKeep,
    deflateSetHeader, gz_header, inflate, inflateEnd, inflateInit2_, z_stream, zlibVersion,
    Z_DEFLATED, Z_FINISH, Z_NO_FLUSH, Z_OK, Z_STREAM_END,
};

fn reset_after_partial_header(reset: unsafe extern "C" fn(*mut z_stream) -> i32) {
    let mut extra = [0x5au8; 600];
    let mut header = gz_header {
        extra: extra.as_mut_ptr(),
        extra_len: extra.len() as _,
        ..Default::default()
    };
    let mut first_output = [0u8; 511];
    let mut input = *b"ABCABC";
    let mut output = [0u8; 2048];
    let mut stream = z_stream::default();
    unsafe {
        assert_eq!(
            deflateInit2_(
                &mut stream,
                6,
                Z_DEFLATED,
                31,
                1,
                0,
                zlibVersion(),
                core::mem::size_of::<z_stream>() as i32,
            ),
            Z_OK,
        );
        assert_eq!(deflateSetHeader(&mut stream, &mut header), Z_OK);
        stream.next_out = first_output.as_mut_ptr();
        stream.avail_out = first_output.len() as _;
        assert_eq!(deflate(&mut stream, Z_NO_FLUSH), Z_OK);
        assert_eq!(stream.total_out as usize, first_output.len());

        let mut pending = 0;
        let mut bits = 0;
        assert_eq!(deflatePending(&mut stream, &mut pending, &mut bits), Z_OK);
        assert_eq!((pending, bits), (1, 0));
        assert_eq!(reset(&mut stream), Z_OK);
        assert_eq!(deflateSetHeader(&mut stream, core::ptr::null_mut()), Z_OK);
        assert_eq!(deflatePending(&mut stream, &mut pending, &mut bits), Z_OK);
        assert_eq!((pending, bits), (0, 0));
        assert_eq!(stream.total_out, 0);

        stream.next_in = input.as_mut_ptr();
        stream.avail_in = input.len() as _;
        stream.next_out = output.as_mut_ptr();
        stream.avail_out = output.len() as _;
        assert_eq!(deflate(&mut stream, Z_FINISH), Z_STREAM_END);
        let written = stream.total_out as usize;
        assert_eq!(deflateEnd(&mut stream), Z_OK);
        assert_eq!(&output[..4], &[0x1f, 0x8b, 8, 0]);

        let mut decoded = [0u8; 32];
        let mut decoder = z_stream::default();
        assert_eq!(
            inflateInit2_(
                &mut decoder,
                31,
                zlibVersion(),
                core::mem::size_of::<z_stream>() as i32,
            ),
            Z_OK,
        );
        decoder.next_in = output.as_mut_ptr();
        decoder.avail_in = written as _;
        decoder.next_out = decoded.as_mut_ptr();
        decoder.avail_out = decoded.len() as _;
        assert_eq!(inflate(&mut decoder, Z_FINISH), Z_STREAM_END);
        assert_eq!(decoder.total_out as usize, input.len());
        assert_eq!(inflateEnd(&mut decoder), Z_OK);
        assert_eq!(&decoded[..input.len()], &input);
    }
}

#[test]
fn reset_reclaims_pending_capacity_after_partial_gzip_header() {
    reset_after_partial_header(deflateReset);
}

#[test]
fn reset_keep_reclaims_pending_capacity_after_partial_gzip_header() {
    reset_after_partial_header(deflateResetKeep);
}
