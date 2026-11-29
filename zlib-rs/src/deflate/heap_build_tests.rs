use super::{heap_build, Value};

fn check(frequencies: &[u16], expected: &[u16], debit: (usize, usize)) {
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
    let maximum = heap_build::build(
        &mut tree,
        elements,
        &mut heap,
        &mut depths,
        &mut used,
        &mut end,
        &mut optimal,
        &mut fixed,
        &[Value::new(0, 3), Value::new(0, 5), Value::new(0, 7)],
    );
    let selected: Vec<_> = expected
        .iter()
        .enumerate()
        .filter_map(|(node, frequency)| (*frequency > 0).then_some(node as u32))
        .collect();
    let root = elements + selected.len() - 2;
    assert_eq!((optimal, fixed), (10 - debit.0, 50 - debit.1));
    assert_eq!((used, end), (1, heap.len() - 2 * selected.len() + 1));
    assert_eq!(heap[1] as usize, root);
    assert_eq!(heap[end] as usize, root);
    assert_eq!(maximum, *selected.last().unwrap() as usize);
    assert_eq!(
        tree[root].freq() as u32,
        expected.iter().map(|value| *value as u32).sum::<u32>()
    );
    assert_eq!(tree[root].dad(), 77);
    let mut archive = heap[end..].to_vec();
    archive.sort_unstable();
    let mut inventory = selected.clone();
    inventory.extend((elements..=root).map(|node| node as u32));
    assert_eq!(archive, inventory);
    for (node, &frequency) in expected.iter().enumerate() {
        assert_eq!(tree[node].freq(), frequency);
        if frequency == 0 {
            assert_eq!(tree[node].len(), 0);
        }
    }
    for &node in &heap[end..] {
        let mut current = node as usize;
        let mut distance = 0u32;
        while current != root {
            let parent = tree[current].dad() as usize;
            assert!(current < parent && parent <= root);
            current = parent;
            distance += 1;
        }
        assert!(distance * tree[node as usize].freq() as u32 <= tree[root].freq() as u32);
    }
    for pair in heap[end..].windows(2) {
        assert!(tree[pair[0] as usize].freq() >= tree[pair[1] as usize].freq());
    }
    for siblings in heap[end + 1..].chunks_exact(2) {
        let left = siblings[0] as usize;
        let right = siblings[1] as usize;
        assert_eq!(tree[left].dad(), tree[right].dad());
        assert_eq!(
            tree[left].freq() as u32 + tree[right].freq() as u32,
            tree[tree[left].dad() as usize].freq() as u32
        );
    }
    assert!(tree[root + 1..]
        .iter()
        .all(|node| node.freq() == 61 && node.len() == 77));
    assert!(depths[root + 1..].iter().all(|depth| *depth == 127));
    assert_eq!(heap[0], u32::MAX);
}

#[test]
fn complete_degenerate_producers() {
    for (frequencies, expected, debit) in [
        ([0, 0, 0, 0], [1, 1, 0, 0], (2, 8)),
        ([11, 0, 0, 0], [11, 1, 0, 0], (1, 5)),
        ([0, 11, 0, 0], [0, 11, 1, 0], (1, 7)),
        ([0, 0, 11, 0], [1, 0, 11, 0], (1, 3)),
        ([0, 0, 0, 11], [1, 0, 0, 11], (1, 3)),
    ] {
        check(&frequencies, &expected, debit);
    }
}

#[test]
fn complete_boundary_producers() {
    check(&[1; 288], &[1; 288], (0, 0));
    check(&[1, 32767, 32767], &[1, 32767, 32767], (0, 0));
}
