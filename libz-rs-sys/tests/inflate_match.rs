use libz_rs_sys::{
    inflate, inflateEnd, inflateInit2_, z_stream, zlibVersion, Z_NO_FLUSH, Z_OK, Z_STREAM_END,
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
