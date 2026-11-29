use super::{heap_construct, heap_prepare, Value};

fn check(frequencies: &[u16], expected: &[u16], debits: (usize, usize), static_tree: &[Value]) {
    let elements = frequencies.len();
    let mut tree = vec![Value::new(61, 77); 2 * elements + 3];
    for (node, &frequency) in frequencies.iter().enumerate() {
        tree[node] = Value::new(frequency, 99);
    }
    let mut heap = vec![u32::MAX; tree.len()];
    let mut depths = vec![127; tree.len()];
    let mut used = usize::MAX;
    let mut end = usize::MAX;
    let mut optimal = 10;
    let mut fixed = 50;
    let maximum = heap_prepare::prepare(
        &mut tree[..elements],
        elements,
        &mut heap,
        &mut depths,
        &mut used,
        &mut end,
        &mut optimal,
        &mut fixed,
        static_tree,
    );
    assert_eq!((optimal, fixed), (10 - debits.0, 50 - debits.1));
    assert_eq!(end, heap.len());
    let symbols: Vec<_> = expected
        .iter()
        .enumerate()
        .filter_map(|(node, frequency)| (*frequency > 0).then_some(node as u32))
        .collect();
    assert_eq!(maximum, *symbols.last().unwrap() as usize);
    assert_eq!(used, symbols.len());
    let mut active = heap[1..=used].to_vec();
    active.sort_unstable();
    assert_eq!(active, symbols);
    for node in 0..elements {
        assert_eq!(tree[node].freq(), expected[node]);
        assert_eq!(
            tree[node].len(),
            if frequencies[node] == 0 { 0 } else { 99 }
        );
        assert_eq!(depths[node], if expected[node] > 0 { 0 } else { 127 });
    }
    assert!(tree[elements..]
        .iter()
        .all(|node| node.freq() == 61 && node.len() == 77));
    assert!(depths[elements..].iter().all(|depth| *depth == 127));
    assert_eq!(heap[0], u32::MAX);
    assert!(heap[used + 1..].iter().all(|node| *node == u32::MAX));
    for child in 2..=used {
        let priority = |slot: usize| {
            let node = heap[slot] as usize;
            (tree[node].freq(), depths[node])
        };
        assert!(priority(child / 2) <= priority(child));
    }
    let total: u32 = expected.iter().map(|value| *value as u32).sum();
    assert!(total <= u16::MAX as u32);
    heap_construct::construct(
        &mut tree,
        &mut heap,
        &mut depths,
        &mut used,
        &mut end,
        elements,
    );
    assert_eq!(used, 1);
    assert_eq!(tree[heap[1] as usize].freq() as u32, total);
}

#[test]
fn forced_leaves_have_exact_identity_and_debits() {
    let static_tree = [Value::new(0, 3), Value::new(0, 5), Value::new(0, 7)];
    for (frequencies, expected, debits) in [
        ([0, 0, 0, 0], [1, 1, 0, 0], (2, 8)),
        ([11, 0, 0, 0], [11, 1, 0, 0], (1, 5)),
        ([0, 11, 0, 0], [0, 11, 1, 0], (1, 7)),
        ([0, 0, 11, 0], [1, 0, 11, 0], (1, 3)),
        ([0, 0, 0, 11], [1, 0, 0, 11], (1, 3)),
    ] {
        check(&frequencies, &expected, debits, &static_tree);
        check(&frequencies, &expected, (debits.0, 0), &[]);
    }
}

#[test]
fn nondegenerate_patterns_preserve_frequencies_and_costs() {
    for mask in 0u16..256 {
        if mask.count_ones() < 2 {
            continue;
        }
        let frequencies: Vec<_> = (0..8)
            .map(|symbol| {
                if mask & (1 << symbol) == 0 {
                    0
                } else {
                    3 * symbol + 1
                }
            })
            .collect();
        check(&frequencies, &frequencies, (0, 0), &[]);
    }
}

#[test]
fn full_alphabet_and_full_u16_mass_reach_constructor() {
    let frequencies = vec![1; 288];
    check(&frequencies, &frequencies, (0, 0), &[]);
    check(&[1, 32767, 32767], &[1, 32767, 32767], (0, 0), &[]);
    check(&[0, 65534, 0], &[0, 65534, 1], (1, 0), &[]);
}
