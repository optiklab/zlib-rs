use libz_rs_sys::{
    deflate, deflateEnd, deflateInit2_, deflatePrime, z_stream, zlibVersion, Z_DEFLATED, Z_FINISH,
    Z_OK, Z_STREAM_END,
};

fn compress_with_priming(fields: &[(i32, i32)]) -> Vec<u8> {
    let mut input = *b"ABCABC";
    let mut output = [0u8; 128];
    let mut stream = z_stream::default();
    unsafe {
        assert_eq!(
            deflateInit2_(
                &mut stream,
                6,
                Z_DEFLATED,
                -15,
                8,
                0,
                zlibVersion(),
                core::mem::size_of::<z_stream>() as i32,
            ),
            Z_OK,
        );
        for &(bits, value) in fields {
            assert_eq!(deflatePrime(&mut stream, bits, value), Z_OK);
        }
        stream.next_in = input.as_mut_ptr();
        stream.avail_in = input.len() as _;
        stream.next_out = output.as_mut_ptr();
        stream.avail_out = output.len() as _;
        let status = deflate(&mut stream, Z_FINISH);
        let written = stream.total_out as usize;
        assert_eq!(deflateEnd(&mut stream), Z_OK);
        assert_eq!(status, Z_STREAM_END);
        output[..written].to_vec()
    }
}

#[test]
fn zero_bit_priming_preserves_the_compressed_stream() {
    let expected = compress_with_priming(&[]);
    for value in [0, 1, -1, i32::MIN, i32::MAX] {
        assert_eq!(
            compress_with_priming(&[(0, value)]),
            expected,
            "zero-bit value={value}",
        );
    }
}

#[test]
fn priming_uses_only_the_requested_low_bits() {
    for bits in [1, 7, 8, 15, 16] {
        let mask = (1i32 << bits) - 1;
        for value in [0, -1, i32::MIN, 0x1234_5678] {
            for prefix in [None, Some((3, 5)), Some((8, 0x5a))] {
                let mut fields: Vec<_> = prefix.into_iter().collect();
                let mut expected = fields.clone();
                fields.push((bits, value));
                expected.push((bits, value & mask));
                assert_eq!(
                    compress_with_priming(&fields),
                    compress_with_priming(&expected),
                    "bits={bits}, value={value}, prefix={prefix:?}",
                );
            }
        }
    }
}
