use zlib_rs::inflate::{decompress_slice, InflateConfig};
use zlib_rs::ReturnCode;

fn bits(output: &mut Vec<u8>, position: &mut usize, value: u16, count: usize) {
    for bit in 0..count {
        if (*position).is_multiple_of(8) {
            output.push(0);
        }
        output[*position / 8] |= (((value >> bit) & 1) as u8) << (*position % 8);
        *position += 1;
    }
}

fn main() {
    let mut input = Vec::new();
    let mut position = 0;
    bits(&mut input, &mut position, 3, 3);
    for byte in b"ABCDEFGHIJKL" {
        bits(
            &mut input,
            &mut position,
            (u16::from(*byte) + 48).reverse_bits() >> 8,
            8,
        );
    }
    bits(&mut input, &mut position, 1u16.reverse_bits() >> 9, 7);
    bits(&mut input, &mut position, 5u16.reverse_bits() >> 11, 5);
    bits(&mut input, &mut position, 1, 1);
    bits(&mut input, &mut position, 0, 7);

    let mut storage = [0xa5; 66];
    let decoded_len;
    {
        let (decoded, result) = decompress_slice(
            &mut storage[1..65],
            &input,
            InflateConfig { window_bits: -15 },
        );
        assert_eq!(result, ReturnCode::Ok);
        assert_eq!(decoded, b"ABCDEFGHIJKLEFG");
        decoded_len = decoded.len();
    }
    assert_eq!((storage[0], storage[65]), (0xa5, 0xa5));
    let changed: Vec<_> = storage[1 + decoded_len..65]
        .iter()
        .enumerate()
        .filter_map(|(index, &value)| (value != 0xa5).then_some((decoded_len + index, value)))
        .collect();
    println!("input={input:?}");
    println!("decoded_len={decoded_len}; changed_unused_output={changed:?}");
    println!("outside_output_canaries_preserved=true");
    if std::env::args().any(|arg| arg == "--require-unused-preserved") {
        assert!(changed.is_empty(), "unused output bytes were modified");
    } else {
        assert!(
            !changed.is_empty(),
            "expected frame counterexample was absent"
        );
    }
}
