use super::{Heap, Value};

#[test]
fn bottom_up_sifting_preserves_symbols_and_orders_priorities() {
    for size in [1, 2, 3, 7, 16, 286, 288] {
        for pattern in 0..4 {
            let mut tree: Vec<_> = (0..size)
                .map(|symbol| {
                    Value::new(
                        match pattern {
                            0 => (size - symbol) as u16,
                            1 => 1,
                            2 => u16::MAX - symbol as u16,
                            _ => ((symbol * 17) % 31 + 1) as u16,
                        },
                        0,
                    )
                })
                .collect();
            let mut heap = Heap::new();
            heap.initialize(&mut tree);
            heap.heap[0] = u32::MAX;
            heap.heap[size + 1..].fill(u32::MAX);
            for symbol in 0..size {
                heap.depth[symbol] = ((size - symbol) % 256) as u8;
            }
            let depths = heap.depth;
            for root in (1..=size).rev() {
                let before = heap.heap;
                heap.pqdownheap(&tree, root);
                assert_eq!(&heap.heap[..root], &before[..root]);
                assert_eq!(&heap.heap[size + 1..], &before[size + 1..]);
                let mut symbols = heap.heap[1..=size].to_vec();
                symbols.sort_unstable();
                assert_eq!(symbols, (0..size as u32).collect::<Vec<_>>());
                for parent in root..=size {
                    for child in [2 * parent, 2 * parent + 1] {
                        if child <= size {
                            let left = heap.heap[parent] as usize;
                            let right = heap.heap[child] as usize;
                            assert!(
                                (tree[left].freq(), depths[left])
                                    <= (tree[right].freq(), depths[right])
                            );
                        }
                    }
                }
            }
            assert_eq!(heap.depth, depths);
            assert_eq!(heap.heap_len, size);
        }
    }
}

#[test]
fn equal_child_priorities_keep_original_right_child_choice() {
    let mut tree = [Value::new(9, 0), Value::new(1, 0), Value::new(1, 0)];
    let mut heap = Heap::new();
    heap.initialize(&mut tree);
    heap.pqdownheap(&tree, 1);
    assert_eq!(&heap.heap[1..=3], &[2, 1, 0]);
}
