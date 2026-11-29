use super::{tree_length, Value};

#[test]
fn archived_parent_fields_are_reused_as_lengths_in_order() {
    for maximum in 1..=15 {
        let mut tree = [
            Value::new(1, 3),
            Value::new(2, 3),
            Value::new(3, 4),
            Value::new(3, 4),
            Value::new(6, 0xa5a5),
        ];
        let before = tree;
        let heap = [u32::MAX, 4, 4, 2, 3, 1, 0];
        let depths = [0, 0, 0, 1, 2];
        tree_length::initialize(&mut tree, &heap, &depths, 2, maximum);
        assert_eq!(tree[4], Value::new(6, 0));
        assert_eq!(tree[..4], before[..4]);
        let mut overflow = 0;
        for &node in &heap[3..] {
            tree_length::assign(&mut tree, node as usize, maximum, &mut overflow);
        }
        assert_eq!(overflow, if maximum == 1 { 2 } else { 0 });
        for (node, length) in [2, 2, 1, 1, 0].into_iter().enumerate() {
            assert_eq!(
                tree[node],
                Value::new(before[node].freq(), length.min(maximum))
            );
        }
    }
}

#[test]
fn parent_lengths_are_clamped_and_overflow_is_counted_once() {
    for maximum in 1..=15 {
        for parent_length in 0..=maximum {
            for initial_overflow in [0, i32::MAX - 1] {
                let mut tree = [
                    Value::new(17, 2),
                    Value::new(23, 0xa5a5),
                    Value::new(40, parent_length),
                ];
                let before = tree;
                let mut overflow = initial_overflow;
                let length = tree_length::assign(&mut tree, 0, maximum, &mut overflow);
                assert_eq!(length, (parent_length + 1).min(maximum));
                assert_eq!(
                    overflow,
                    initial_overflow + i32::from(parent_length == maximum)
                );
                assert_eq!(tree[0], Value::new(before[0].freq(), length));
                assert_eq!(tree[1..], before[1..]);
            }
        }
    }
}
