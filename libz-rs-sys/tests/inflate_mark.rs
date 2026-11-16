use libz_rs_sys::{
    inflate, inflateEnd, inflateInit2_, inflateMark, z_stream, zlibVersion, Z_NO_FLUSH, Z_OK,
};

fn check_partial_match(mut input: [u8; 4], initial_input: usize, length_extra_bits: usize) {
    let mut output = [0xa5; 32];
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
        stream.avail_in = initial_input as _;
        stream.next_out = output.as_mut_ptr();
        stream.avail_out = 2;
        assert_eq!(inflate(&mut stream, Z_NO_FLUSH), Z_OK);
        if initial_input < input.len() {
            assert_eq!(stream.total_out, 1);
            assert_eq!((inflateMark(&stream) >> 16) as usize, 7 + length_extra_bits);
            stream.next_in = input[initial_input..].as_mut_ptr();
            stream.avail_in = (input.len() - initial_input) as _;
            assert_eq!(inflate(&mut stream, Z_NO_FLUSH), Z_OK);
        }
        let mark = inflateMark(&stream);
        let total_out = stream.total_out;
        assert_eq!(inflateEnd(&mut stream), Z_OK);
        assert_eq!(total_out, 2);
        assert_eq!(&output[..2], b"AA");
        assert_eq!(mark & 0xffff, 1);
        // The current pair contains a seven-bit length and a five-bit distance.
        assert_eq!((mark >> 16) as usize, 7 + length_extra_bits + 5);
    }
}

#[test]
fn mark_counts_the_distance_code_when_output_suspends_a_match() {
    // Final fixed block: literal A, length 3, distance 1, EOB.
    check_partial_match([0x73, 0x04, 0x02, 0x00], 4, 0);
}

#[test]
fn mark_counts_the_distance_code_after_input_suspends_its_decoding() {
    // Final fixed block: literal A, length 19 + two zero extra bits, distance 1, EOB.
    check_partial_match([0x73, 0xc4, 0x02, 0x00], 3, 2);
}
