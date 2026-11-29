use super::{heap_padding, Value};

#[test]
fn exact_padding_budgets_are_consumed_without_borrowing_from_other_costs() {
    let cases: [(Option<usize>, &[usize]); 5] = [
        (None, &[0, 1]),
        (Some(0), &[1]),
        (Some(1), &[2]),
        (Some(2), &[0]),
        (Some(7), &[0]),
    ];
    let ordinary = [Value::new(0, 7), Value::new(0, 8), Value::new(0, 9)];
    let largest = [Value::new(0, u16::MAX); 3];
    for stree in [&[][..], &ordinary[..], &largest[..]] {
        for (symbol, expected) in cases {
            for surplus in [0, 11] {
                let mut tree = [Value::new(0, 0xa5a5); 8];
                let mut heap = [u32::MAX; 9];
                let mut depths = [127; 8];
                let mut used = usize::from(symbol.is_some());
                let mut maximum = symbol.map_or(-1, |symbol| symbol as isize);
                if let Some(symbol) = symbol {
                    tree[symbol] = Value::new(65534, 0xa5a5);
                    heap[1] = symbol as u32;
                    depths[symbol] = 0;
                }
                let cost = |nodes: &[usize]| {
                    nodes
                        .iter()
                        .map(|&node| {
                            if stree.is_empty() {
                                0
                            } else {
                                stree[node].len() as usize
                            }
                        })
                        .sum::<usize>()
                };
                let mut optimal = expected.len() + surplus;
                let mut static_cost = cost(expected) + surplus;
                for (index, &wanted) in expected.iter().enumerate() {
                    let node = heap_padding::insert(
                        &mut tree,
                        &mut heap,
                        &mut depths,
                        &mut used,
                        &mut maximum,
                        &mut optimal,
                        &mut static_cost,
                        stree,
                    );
                    assert_eq!(node, wanted);
                    assert_eq!(optimal, expected.len() - index - 1 + surplus);
                    assert_eq!(static_cost, cost(&expected[index + 1..]) + surplus);
                    assert_eq!(tree[node], Value::new(1, 0xa5a5));
                }
                assert_eq!(used, 2);
                assert_eq!((optimal, static_cost), (surplus, surplus));
            }
        }
    }
}
