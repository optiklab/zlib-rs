use super::{heap_parent, heap_remove, heap_sift, Value};

#[test]
fn repeated_removal_returns_minima_and_preserves_remaining_symbols() {
    for size in [2, 3, 7, 16, 286, 288] {
        let tree: Vec<_> = (0..size)
            .map(|symbol| Value::new(((symbol * 17) % 31 + 1) as u16, 0))
            .collect();
        let depths: Vec<_> = (0..size).map(|symbol| (symbol % 256) as u8).collect();
        let mut heap = vec![u32::MAX; size + 3];
        for symbol in 0..size {
            heap[symbol + 1] = symbol as u32;
        }
        let mut used = size;
        for root in (1..=used / 2).rev() {
            heap_sift::sift(&tree, &mut heap, &depths, used, root);
        }
        let mut remaining: Vec<_> = (0..size as u32).collect();
        while used >= 2 {
            let before = heap.clone();
            let old_used = used;
            let expected = remaining
                .iter()
                .map(|symbol| (tree[*symbol as usize].freq(), depths[*symbol as usize]))
                .min()
                .unwrap();
            let removed = heap_remove::remove(&tree, &mut heap, &depths, &mut used);
            assert_eq!(removed, before[1]);
            assert_eq!(
                (tree[removed as usize].freq(), depths[removed as usize]),
                expected
            );
            assert_eq!(used, old_used - 1);
            assert_eq!(heap[0], before[0]);
            assert_eq!(&heap[old_used..], &before[old_used..]);
            remaining.retain(|symbol| *symbol != removed);
            let mut active = heap[1..=used].to_vec();
            active.sort_unstable();
            assert_eq!(active, remaining);
        }
    }
}

#[test]
fn parent_creation_preserves_frames_at_frequency_and_depth_boundaries() {
    for (left_frequency, left_depth, right_frequency, right_depth) in [
        (1, 0, 1, 0),
        (1, 0, 2, 1),
        (28657, 21, 17711, 20),
        (40000, 1, 25535, 12),
    ] {
        let mut tree = [Value::new(77, 0xa5a5); 10];
        let mut depths = [127; 10];
        tree[2] = Value::new(left_frequency, 0xabcd);
        tree[4] = Value::new(right_frequency, 0xbcde);
        depths[2] = left_depth;
        depths[4] = right_depth;
        let before = tree;
        let before_depths = depths;

        heap_parent::create(&mut tree, &mut depths, 7, 2, 4);

        for index in 0..tree.len() {
            assert_eq!(
                tree[index].freq(),
                if index == 7 {
                    left_frequency + right_frequency
                } else {
                    before[index].freq()
                }
            );
            assert_eq!(
                tree[index].dad(),
                if index == 2 || index == 4 {
                    7
                } else {
                    before[index].dad()
                }
            );
            assert_eq!(
                depths[index],
                if index == 7 {
                    left_depth.max(right_depth) + 1
                } else {
                    before_depths[index]
                }
            );
        }
    }
}
