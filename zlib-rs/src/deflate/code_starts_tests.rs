use super::{gen_codes, Value};

#[test]
fn generated_fixed_codes_match_rfc_ranges() {
    let mut tree: Vec<Value> = (0..288)
        .map(|symbol| {
            let length = match symbol {
                0..=143 | 280..=287 => 8,
                144..=255 => 9,
                _ => 7,
            };
            Value::new(0, length)
        })
        .collect();
    let mut counts = [0u16; 16];
    for node in &tree {
        counts[node.len() as usize] += 1;
    }
    gen_codes(&mut tree, 287, &counts);
    for (symbol, node) in tree.iter().enumerate() {
        let canonical = match symbol {
            0..=143 => 0x30 + symbol,
            144..=255 => 0x190 + symbol - 144,
            256..=279 => symbol - 256,
            _ => 0xc0 + symbol - 280,
        } as u16;
        assert_eq!(node.code(), canonical.reverse_bits() >> (16 - node.len()));
    }
}

#[test]
fn complete_uniform_trees_cover_every_width_and_preserve_unused_symbols() {
    for length in 1..=15 {
        let count = 1usize << length;
        let mut counts = [0u16; 16];
        counts[length as usize] = count as u16;
        let mut tree = vec![Value::new(0, length); count];
        tree.extend_from_slice(&[Value::new(0xbeef, 0); 2]);
        gen_codes(&mut tree, count + 1, &counts);
        for (symbol, node) in tree[..count].iter().enumerate() {
            assert_eq!(node.code(), (symbol as u16).reverse_bits() >> (16 - length));
            assert_eq!(node.len(), length);
        }
        assert_eq!(&tree[count..], &[Value::new(0xbeef, 0); 2]);
    }
}
