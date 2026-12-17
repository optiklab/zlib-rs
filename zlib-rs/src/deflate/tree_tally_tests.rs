use super::{tree_tally, Value};

#[test]
fn block_initializer_seeds_eob_and_preserves_lengths_and_tails() {
    let mut literal = [Value::new(17, 91); 600];
    let mut distance = [Value::new(23, 92); 64];
    let mut bit_lengths = [Value::new(29, 93); 40];
    tree_tally::initialize(&mut literal, &mut distance, &mut bit_lengths);
    for (node, value) in literal.iter().enumerate() {
        assert_eq!(
            value.a,
            if node == 256 {
                1
            } else if node < 286 {
                0
            } else {
                17
            }
        );
        assert_eq!(value.b, 91);
    }
    for (node, value) in distance.iter().enumerate() {
        assert_eq!(value.a, if node < 30 { 0 } else { 23 });
        assert_eq!(value.b, 92);
    }
    for (node, value) in bit_lengths.iter().enumerate() {
        assert_eq!(value.a, if node < 19 { 0 } else { 29 });
        assert_eq!(value.b, 93);
    }
}

#[test]
fn data_symbol_tally_preserves_eob_at_the_frequency_frontier() {
    for symbol in (0..286).filter(|&node| node != 256) {
        let mut literal = [Value::new(17, 91); 600];
        let mut distance = [Value::new(23, 92); 64];
        let mut bit_lengths = [Value::new(29, 93); 40];
        tree_tally::initialize(&mut literal, &mut distance, &mut bit_lengths);
        literal[symbol].a = u16::MAX - 2;
        tree_tally::literal_or_length(&mut literal, symbol);
        assert_eq!(literal[symbol].a, u16::MAX - 1);
        assert_eq!(literal[256].a, 1);
        assert_eq!(literal[..286].iter().filter(|value| value.a > 0).count(), 2);
        assert_eq!(
            literal[..286]
                .iter()
                .map(|value| value.a as u32)
                .sum::<u32>(),
            u16::MAX as u32
        );
        assert!(literal.iter().all(|value| value.b == 91));
        assert!(literal[286..].iter().all(|value| value.a == 17));
    }
}

#[test]
fn match_tally_updates_only_the_rfc_symbols_at_the_frequency_frontier() {
    for (length_offset, distance_offset, length_symbol, distance_symbol) in [
        (0, 0, 257, 0),
        (7, 3, 264, 3),
        (8, 4, 265, 4),
        (254, 255, 284, 15),
        (255, 256, 285, 16),
        (255, 32767, 285, 29),
    ] {
        for preceding_literals in [0, 7] {
            let mut literal = [Value::new(17, 91); 600];
            let mut distance = [Value::new(23, 92); 64];
            let mut bit_lengths = [Value::new(29, 93); 40];
            tree_tally::initialize(&mut literal, &mut distance, &mut bit_lengths);
            literal[65].a = preceding_literals;
            literal[length_symbol].a = u16::MAX - 2 - preceding_literals;
            distance[distance_symbol].a = u16::MAX - 1;
            let before_literal = literal;
            let before_distance = distance;

            tree_tally::matched(&mut literal, &mut distance, length_offset, distance_offset);

            for (node, value) in literal.iter().enumerate() {
                assert_eq!(
                    value.a,
                    before_literal[node].a + u16::from(node == length_symbol)
                );
                assert_eq!(value.b, before_literal[node].b);
            }
            for (node, value) in distance.iter().enumerate() {
                assert_eq!(
                    value.a,
                    before_distance[node].a + u16::from(node == distance_symbol)
                );
                assert_eq!(value.b, before_distance[node].b);
            }
            assert_eq!(literal[256].a, 1);
            assert_eq!(
                literal[..286]
                    .iter()
                    .map(|value| value.a as u32)
                    .sum::<u32>(),
                u16::MAX as u32
            );
            assert_eq!(
                distance[..30]
                    .iter()
                    .map(|value| value.a as u32)
                    .sum::<u32>(),
                u16::MAX as u32
            );
        }
    }
}
