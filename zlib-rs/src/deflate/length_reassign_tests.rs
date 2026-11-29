use super::{length_reassign, Value};

#[test]
fn reassignment_preserves_fields_and_exact_cost_at_admitted_product_boundaries() {
    for old in 1..=15u16 {
        for bits in 1..=15u16 {
            let frequency = u16::MAX / old.max(bits);
            let old_cost = old as usize * frequency as usize;
            let new_cost = bits as usize * frequency as usize;
            for initial in [old_cost.saturating_sub(new_cost), usize::MAX - new_cost] {
                let before = [
                    Value::new(u16::MAX, u16::MAX),
                    Value::new(frequency, old),
                    Value::new(0, u16::MAX),
                ];
                let mut tree = before;
                let mut optimal = initial;
                length_reassign::write(&mut tree, 1, bits, &mut optimal);
                assert_eq!(
                    optimal as u128 + old_cost as u128,
                    initial as u128 + new_cost as u128
                );
                assert_eq!(tree[0], before[0]);
                assert_eq!(tree[1], Value::new(frequency, bits));
                assert_eq!(tree[2], before[2]);
            }
        }
    }
}

#[test]
fn unchanged_length_does_not_evaluate_unused_products_or_counter_addition() {
    let mut tree = [Value::new(u16::MAX, 15)];
    let mut optimal = usize::MAX;
    length_reassign::write(&mut tree, 0, 15, &mut optimal);
    assert_eq!(tree, [Value::new(u16::MAX, 15)]);
    assert_eq!(optimal, usize::MAX);
}

#[test]
fn whole_reassignment_matches_balanced_lengths_and_preserves_internal_nodes() {
    let before = [
        Value::new(7, 3),
        Value::new(11, 2),
        Value::new(13, 3),
        Value::new(17, 1),
        Value::new(u16::MAX, u16::MAX),
        Value::new(u16::MAX, u16::MAX),
        Value::new(u16::MAX, u16::MAX),
        Value::new(u16::MAX, u16::MAX),
        Value::new(u16::MAX, u16::MAX),
    ];
    let heap = [u32::MAX, 6, 2, 7, 0, 3, 8, 1];
    let mut counts = [0; 16];
    counts[1] = 1;
    counts[2] = 1;
    counts[3] = 2;
    let mut tree = before;
    let mut optimal = 123 + 99;
    length_reassign::run(&mut tree, &heap, 1, 3, 3, &counts, &mut optimal);
    assert_eq!(
        &tree[..4],
        &[
            Value::new(7, 2),
            Value::new(11, 3),
            Value::new(13, 1),
            Value::new(17, 3),
        ]
    );
    assert_eq!(&tree[4..], &before[4..]);
    assert_eq!(optimal, 123 + 111);
}

#[test]
fn whole_reassignment_handles_full_alphabet_and_empty_buckets() {
    let mut tree = [Value::new(u16::MAX, u16::MAX); 575];
    let mut heap = Vec::new();
    for (node, value) in tree[..288].iter_mut().enumerate() {
        *value = Value::new((node % 17 + 1) as u16, 8);
        heap.push(node as u32);
        if node < 287 {
            heap.push((288 + node) as u32);
        }
    }
    let before = tree;
    let mut counts = [0; 16];
    counts[8] = 224;
    counts[9] = 64;
    let mut optimal = 47
        + tree[..288]
            .iter()
            .map(|value| 8 * value.a as usize)
            .sum::<usize>();
    length_reassign::run(&mut tree, &heap, 0, 287, 15, &counts, &mut optimal);
    let mut expected = 47;
    for (node, value) in tree[..288].iter().enumerate() {
        let bits = if node < 224 { 8 } else { 9 };
        assert_eq!(*value, Value::new(before[node].a, bits));
        expected += bits as usize * value.a as usize;
    }
    assert_eq!(optimal, expected);
    assert_eq!(&tree[288..], &before[288..]);
}

#[test]
fn whole_reassignment_keeps_unused_products_and_empty_archives_inert() {
    let mut tree = [Value::new(u16::MAX, 15), Value::new(u16::MAX, u16::MAX)];
    let before = tree;
    let mut counts = [0; 16];
    counts[15] = 1;
    let mut optimal = 15 * u16::MAX as usize;
    length_reassign::run(&mut tree, &[1, 0], 0, 0, 15, &counts, &mut optimal);
    assert_eq!(tree, before);
    assert_eq!(optimal, 15 * u16::MAX as usize);

    length_reassign::run(&mut tree, &[1], 0, 0, 15, &[0; 16], &mut optimal);
    assert_eq!(tree, before);
    assert_eq!(optimal, 15 * u16::MAX as usize);
}
