use super::{
    heap_construct, heap_init, heap_sift, length_balance, length_generate, length_histogram,
    tree_length, Value,
};

#[test]
fn histogram_increment_preserves_other_buckets_at_leaf_capacity() {
    for bits in 1..=15u16 {
        let mut counts = [0; 16];
        counts[0] = u16::MAX;
        for expected in 1..=288 {
            length_histogram::insert(&mut counts, bits);
            assert_eq!(counts[bits as usize], expected);
            assert_eq!(counts[0], u16::MAX);
            assert!(counts[1..]
                .iter()
                .enumerate()
                .all(|(index, count)| index + 1 == bits as usize || *count == 0));
        }
    }
}

fn check_generated_histogram(frequencies: &[u16], maximum: u16) -> bool {
    let elements = frequencies.len();
    let leaves = frequencies
        .iter()
        .filter(|frequency| **frequency != 0)
        .count();
    assert!((2..=288).contains(&leaves));
    assert!(frequencies.iter().map(|value| *value as u32).sum::<u32>() <= u16::MAX as u32);
    let mut tree = vec![Value::new(0, 0xa5a5); 2 * elements + 1];
    for (node, &frequency) in frequencies.iter().enumerate() {
        tree[node].a = frequency;
    }
    let mut heap = vec![u32::MAX; tree.len()];
    let mut depths = vec![127; tree.len()];
    let mut used = 0;
    let mut start = 0;
    let max_code = heap_init::initialize(
        &mut tree[..elements],
        &mut heap,
        &mut depths,
        &mut used,
        &mut start,
    ) as usize;
    for root in (1..=used / 2).rev() {
        heap_sift::sift(&tree, &mut heap, &depths, used, root);
    }
    heap_construct::construct(
        &mut tree,
        &mut heap,
        &mut depths,
        &mut used,
        &mut start,
        elements,
    );
    let original = tree.clone();
    let root = heap[start] as usize;
    tree_length::initialize(&mut tree, &heap, &depths, start, maximum);
    let mut counts = [0; 16];
    let mut overflow = 0;
    let mut expected_overflow = 0;
    for &node in &heap[start + 1..] {
        let node = node as usize;
        let mut ancestor = node;
        let mut distance = 0;
        while ancestor != root {
            ancestor = original[ancestor].dad() as usize;
            distance += 1;
            assert!(distance <= 22);
        }
        expected_overflow += i32::from(distance > maximum);
        let bits = tree_length::assign(&mut tree, node, maximum, &mut overflow);
        assert_eq!(bits, distance.min(maximum));
        if node <= max_code {
            length_histogram::insert(&mut counts, bits);
        }
    }
    assert_eq!(overflow, expected_overflow);
    assert!(tree
        .iter()
        .zip(&original)
        .all(|(after, before)| after.a == before.a));
    for (base, has_static) in [(0, true), (elements / 2, true), (elements, false)] {
        let extra: Vec<_> = (0..elements - base)
            .map(|index| (index % 14) as u8)
            .collect();
        let static_tree: Vec<_> = if has_static {
            (0..elements)
                .map(|index| Value::new(0, (index % 15 + 1) as u16))
                .collect()
        } else {
            Vec::new()
        };
        let mut generated = original.clone();
        let initial = usize::MAX - (heap.len() - start - 1) * (u16::MAX as usize * 28);
        let mut optimal = initial;
        let mut fixed = initial;
        let result = length_generate::first_pass(
            &mut generated,
            &heap,
            &depths,
            start,
            max_code,
            maximum,
            &extra,
            base,
            &static_tree,
            &mut optimal,
            &mut fixed,
        );
        assert_eq!(result, (counts, overflow));
        assert_eq!(generated, tree);
        let mut expected_optimal = 0;
        let mut expected_fixed = 0;
        for node in 0..elements {
            let extra_bits = if node >= base {
                extra[node - base] as usize
            } else {
                0
            };
            let frequency = frequencies[node] as usize;
            expected_optimal += frequency * (tree[node].len() as usize + extra_bits);
            if has_static {
                expected_fixed += frequency * (static_tree[node].len() as usize + extra_bits);
            }
        }
        assert_eq!(optimal - initial, expected_optimal);
        assert_eq!(fixed - initial, expected_fixed);
    }
    let weight = |end: u16, counts: &[u16; 16]| {
        (1..=end)
            .map(|bits| (counts[bits as usize] as i32) << (maximum - bits))
            .sum::<i32>()
    };
    let capacity = 1 << maximum;
    assert_eq!(overflow, 2 * (weight(maximum, &counts) - capacity));
    assert!(weight(maximum - 1, &counts) <= capacity);
    assert_eq!(
        counts.iter().map(|count| *count as usize).sum::<usize>(),
        leaves
    );
    let needed_balancing = overflow > 0;
    if needed_balancing {
        length_balance::balance(&mut counts, maximum as usize, &mut overflow);
    }
    assert_eq!(overflow, 0);
    assert_eq!(weight(maximum, &counts), capacity);
    assert_eq!(
        counts.iter().map(|count| *count as usize).sum::<usize>(),
        leaves
    );
    assert_eq!(counts[0], 0);
    assert!(counts[maximum as usize + 1..]
        .iter()
        .all(|count| *count == 0));
    let mut slots = 1;
    for &count in &counts[1..] {
        slots = 2 * slots - count as i32;
        assert!(slots >= 0);
    }
    assert_eq!(slots, 0);
    needed_balancing
}

#[test]
fn constructed_tree_lengths_establish_actual_balancing_entry_conditions() {
    for elements in [2, 19, 30, 286, 288] {
        let maximum = if elements == 19 { 7 } else { 15 };
        assert!(!check_generated_histogram(&vec![1; elements], maximum));
        let mut skewed = vec![0; elements];
        skewed[..2].fill(1);
        for index in 2..elements.min(22) {
            skewed[index] = skewed[index - 1] + skewed[index - 2];
        }
        let balanced = check_generated_histogram(&skewed, maximum);
        assert_eq!(balanced, elements > 2);
        if elements > 22 {
            skewed[elements - 1] = skewed[0];
            skewed[0] = 0;
            assert!(check_generated_histogram(&skewed, maximum));
        }
    }
}
