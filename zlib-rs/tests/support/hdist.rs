pub fn witnesses() -> Vec<(Vec<u8>, &'static [u8])> {
    [
        ("05de0104000000802000000000000000000100000000000000000000000000000000000000000000001500000010", &b"A"[..]),
        ("05df0104000000802000000000000000000100000000000000000000000000000000000000000000001500000020", &b"A"[..]),
        ("0dde0104000000802000000000000000000100000000000000000000000000000000000000000000005f000000c002", &b"AAAA"[..]),
        ("0ddf0104000000802000000000000000000100000000000000000000000000000000000000000000005f0000008005", &b"AAAA"[..]),
    ]
    .into_iter()
    .map(|(hex, expected)| {
        let bytes = hex.as_bytes().chunks_exact(2).map(|pair| {
            u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()
        }).collect();
        (bytes, expected)
    })
    .collect()
}

// RFC 1951 sections 3.1.1 and 3.2.7: fields are low-bit first, Huffman codes high-bit first.
pub fn dynamic(nlen: usize, distances: &[u16], emitted_distance: Option<usize>) -> Vec<u8> {
    fn number(bits: &mut Vec<u8>, value: usize, width: usize) {
        bits.extend((0..width).map(|i| ((value >> i) & 1) as u8));
    }
    fn code(bits: &mut Vec<u8>, value: usize, width: usize) {
        bits.extend((0..width).rev().map(|i| ((value >> i) & 1) as u8));
    }
    fn symbol(bits: &mut Vec<u8>, lengths: &[u16], selected: usize) {
        let mut next = 0;
        for width in 1..=15 {
            next = (next
                + lengths
                    .iter()
                    .filter(|&&n| n == width - 1 && n != 0)
                    .count())
                * 2;
            if lengths[selected] == width {
                let rank = lengths[..selected].iter().filter(|&&n| n == width).count();
                code(bits, next + rank, width as usize);
                return;
            }
        }
        panic!("selected symbol has no code");
    }
    assert!((257..=288).contains(&nlen));
    assert!((1..=32).contains(&distances.len()));
    let mut bits = vec![1, 0, 1];
    number(&mut bits, nlen - 257, 5);
    number(&mut bits, distances.len() - 1, 5);
    number(&mut bits, 15, 4);
    for symbol in [
        16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
    ] {
        number(&mut bits, if symbol < 16 { 4 } else { 0 }, 3);
    }
    let mut literals = vec![0; nlen];
    literals[65] = 1;
    literals[256] = if emitted_distance.is_some() { 2 } else { 1 };
    if emitted_distance.is_some() {
        literals[257] = 2;
    }
    for &length in literals.iter().chain(distances) {
        code(&mut bits, length as usize, 4);
    }
    symbol(&mut bits, &literals, 65);
    if let Some(distance) = emitted_distance {
        symbol(&mut bits, &literals, 257);
        symbol(&mut bits, distances, distance);
        assert!(
            distance == 0 || distance >= 30,
            "fixture omits distance extra bits"
        );
    }
    symbol(&mut bits, &literals, 256);
    bits.chunks(8)
        .map(|chunk| {
            chunk
                .iter()
                .enumerate()
                .fold(0, |byte, (i, bit)| byte | (bit << i))
        })
        .collect()
}
