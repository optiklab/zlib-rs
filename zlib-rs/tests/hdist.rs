#[path = "support/hdist.rs"]
mod fixtures;

use zlib_rs::{decompress_slice, Inflate, InflateConfig, InflateFlush, ReturnCode, Status};

fn accepts(input: &[u8], expected: &[u8]) {
    let mut buffer = [0; 32];
    let (output, code) = decompress_slice(&mut buffer, input, InflateConfig { window_bits: -15 });
    assert_eq!(code, ReturnCode::Ok);
    assert_eq!(output, expected);
    for split in 0..=input.len() {
        for capacity in [1, 32] {
            let mut decoder = Inflate::new(false, 15);
            let mut offered = split;
            let mut decoded = Vec::new();
            let mut status = Status::Ok;
            for _ in 0..32 {
                let before_in = decoder.total_in() as usize;
                let before_out = decoder.total_out() as usize;
                status = decoder
                    .decompress(
                        &input[before_in..offered],
                        &mut buffer[..capacity],
                        InflateFlush::NoFlush,
                    )
                    .unwrap();
                decoded.extend_from_slice(&buffer[..decoder.total_out() as usize - before_out]);
                if status == Status::StreamEnd {
                    break;
                }
                offered = input.len();
            }
            assert_eq!(
                status,
                Status::StreamEnd,
                "split={split}, capacity={capacity}"
            );
            assert_eq!(decoded, expected);
            assert_eq!(decoder.total_in() as usize, input.len());
        }
    }
}

#[test]
fn rfc_hdist_frozen_witnesses() {
    for (input, expected) in fixtures::witnesses() {
        accepts(&input, expected);
    }
}

#[test]
fn rfc_hdist_all_counts_and_maximum_combined_lengths() {
    for ndist in 1..=32 {
        let mut distances = vec![0; ndist];
        distances[0] = 1;
        if ndist > 1 {
            distances[1] = 1;
        }
        accepts(&fixtures::dynamic(257, &distances, None), b"A");
        accepts(&fixtures::dynamic(286, &distances, Some(0)), b"AAAA");
    }
}

#[test]
fn rfc_hdist_reserved_symbols_are_invalid_only_when_used() {
    for symbol in [30, 31] {
        let mut distances = vec![0; symbol + 1];
        distances[0] = 1;
        distances[symbol] = 1;
        accepts(&fixtures::dynamic(286, &distances, Some(0)), b"AAAA");
        let input = fixtures::dynamic(286, &distances, Some(symbol));
        let mut buffer = [0; 32];
        let (_, code) = decompress_slice(&mut buffer, &input, InflateConfig { window_bits: -15 });
        assert_eq!(code, ReturnCode::DataError);
    }
}

#[test]
fn rfc_hdist_wider_counts_do_not_accept_malformed_headers() {
    let mut distances = [0; 32];
    distances[..3].fill(1);
    let mut inputs = vec![fixtures::dynamic(286, &distances, None)];
    distances[2] = 0;
    for nlen in [287, 288] {
        inputs.push(fixtures::dynamic(nlen, &distances, None));
    }
    for input in inputs {
        let mut buffer = [0; 32];
        let (_, code) = decompress_slice(&mut buffer, &input, InflateConfig { window_bits: -15 });
        assert_eq!(code, ReturnCode::DataError);
    }
}
