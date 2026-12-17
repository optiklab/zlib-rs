use super::{heap_construct, heap_merge, heap_sift, Value};

fn check_archive(tree: &[Value], heap: &[u32], depths: &[u8], start: usize, first: usize) {
    let archived = &heap[start..];
    let root = archived[0] as usize;
    assert!(archived
        .windows(2)
        .all(|pair| tree[pair[0] as usize].freq() >= tree[pair[1] as usize].freq()));
    assert_eq!((archived.len() - 1) % 2, 0);
    for pair in archived[1..].chunks_exact(2) {
        let right = pair[0] as usize;
        let left = pair[1] as usize;
        let parent = tree[right].dad() as usize;
        assert_eq!(tree[left].dad() as usize, parent);
        assert_eq!(
            tree[parent].freq() as u32,
            tree[right].freq() as u32 + tree[left].freq() as u32
        );
    }
    let mut children = vec![0; tree.len()];
    let mut seen = vec![false; tree.len()];
    for (position, &node) in archived.iter().enumerate() {
        let node = node as usize;
        assert!(!seen[node]);
        seen[node] = true;
        if position != 0 {
            let parent = tree[node].dad() as usize;
            assert!(node < parent && parent <= root);
            assert!(seen[parent]);
            assert!(depths[node] < depths[parent]);
            children[parent] += 1;
        }
        let mut current = node;
        let mut length = 0;
        while current != root {
            let parent = tree[current].dad() as usize;
            assert!(current < parent && parent <= root);
            current = parent;
            length += 1;
            assert!(length <= 22);
        }
        assert!(length as u32 * tree[node].freq() as u32 <= tree[root].freq() as u32);
    }
    assert!(children[..first].iter().all(|count| *count == 0));
    assert!(children[first..=root].iter().all(|count| *count == 2));
}

fn check_merges(frequencies: &[u16]) {
    let size = frequencies.len();
    let total: u32 = frequencies.iter().map(|value| *value as u32).sum();
    assert!((2..=288).contains(&size) && total <= u16::MAX as u32);
    let mut tree = vec![Value::new(77, 0xa5a5); 2 * size + 3];
    let mut depths = vec![127; tree.len()];
    let mut heap = vec![u32::MAX; tree.len()];
    for (symbol, frequency) in frequencies.iter().copied().enumerate() {
        assert!(frequency > 0);
        tree[symbol] = Value::new(frequency, 0xa5a5);
        depths[symbol] = 0;
        heap[symbol + 1] = symbol as u32;
    }
    let mut used = size;
    let mut end = heap.len();
    let mut node = size;
    for root in (1..=used / 2).rev() {
        heap_sift::sift(&tree, &mut heap, &depths, used, root);
    }
    let mut full_tree = tree.clone();
    let mut full_depths = depths.clone();
    let mut full_heap = heap.clone();
    let mut full_used = used;
    let mut full_end = end;
    heap_construct::construct(
        &mut full_tree,
        &mut full_heap,
        &mut full_depths,
        &mut full_used,
        &mut full_end,
        node,
    );
    while used >= 2 {
        let before_tree = tree.clone();
        let before_depths = depths.clone();
        let before_heap = heap.clone();
        let before_used = used;
        let before_end = end;
        let parent = node;
        let mut priorities: Vec<_> = heap[1..=used]
            .iter()
            .map(|symbol| (tree[*symbol as usize].freq(), depths[*symbol as usize]))
            .collect();
        priorities.sort_unstable();
        heap_merge::merge(
            &mut tree,
            &mut heap,
            &mut depths,
            &mut used,
            &mut end,
            &mut node,
        );
        assert_eq!(
            (used, end, node),
            (before_used - 1, before_end - 2, parent + 1)
        );
        let left = heap[before_end - 1] as usize;
        let right = heap[before_end - 2] as usize;
        assert!(heap[end..]
            .windows(2)
            .all(|pair| tree[pair[0] as usize].freq() >= tree[pair[1] as usize].freq()));
        for &active in &heap[1..=used] {
            assert!(tree[active as usize].freq() >= tree[right].freq());
        }
        assert_eq!(left, before_heap[1] as usize);
        assert_ne!(left, right);
        assert_eq!(
            (before_tree[left].freq(), before_depths[left]),
            priorities[0]
        );
        assert_eq!(
            (before_tree[right].freq(), before_depths[right]),
            priorities[1]
        );
        assert_eq!(tree[left].dad() as usize, parent);
        assert_eq!(tree[right].dad() as usize, parent);
        assert!(left < parent && right < parent);
        for index in 0..tree.len() {
            if index != parent {
                assert_eq!(tree[index].freq(), before_tree[index].freq());
                assert_eq!(depths[index], before_depths[index]);
            }
            if index != left && index != right {
                assert_eq!(tree[index].dad(), before_tree[index].dad());
            }
            if (index == 0 || index > used) && index != before_end - 1 && index != before_end - 2 {
                assert_eq!(heap[index], before_heap[index]);
            }
        }
        let mut active = heap[1..=used].to_vec();
        active.sort_unstable();
        let mut expected = before_heap[1..=before_used].to_vec();
        expected.retain(|symbol| *symbol != left as u32 && *symbol != right as u32);
        expected.push(parent as u32);
        expected.sort_unstable();
        assert_eq!(active, expected);
        assert!(active.windows(2).all(|pair| pair[0] != pair[1]));
        assert!(active.iter().all(|symbol| *symbol < node as u32));
        assert_eq!(
            active
                .iter()
                .map(|symbol| tree[*symbol as usize].freq() as u32)
                .sum::<u32>(),
            total
        );
        for child in 2..=used {
            let key = |slot: usize| {
                let symbol = heap[slot] as usize;
                (tree[symbol].freq(), depths[symbol])
            };
            assert!(key(child / 2) <= key(child));
        }
    }
    let root = heap[1] as usize;
    assert_eq!(tree[root].freq() as u32, total);
    assert_eq!(node, 2 * size - 1);
    let mut maximum_path = 0;
    for leaf in 0..size {
        let mut current = leaf;
        let mut path = 0;
        while current != root {
            let parent = tree[current].dad() as usize;
            assert!(parent > current && parent < node);
            current = parent;
            path += 1;
        }
        maximum_path = maximum_path.max(path);
    }
    assert_eq!(depths[root] as usize, maximum_path);
    assert!(maximum_path <= 22);
    end -= 1;
    heap[end] = heap[1];
    assert_eq!((full_used, full_end), (used, end));
    assert_eq!(full_tree, tree);
    assert_eq!(full_depths, depths);
    assert_eq!(full_heap, heap);
    check_archive(&full_tree, &full_heap, &full_depths, full_end, size);
}

#[test]
fn repeated_merges_preserve_mass_inventory_frames_and_parent_paths() {
    for size in [2, 3, 7, 19, 30, 286, 288] {
        let frequencies: Vec<_> = (0..size)
            .map(|symbol| ((symbol * 17) % 31 + 1) as u16)
            .collect();
        check_merges(&frequencies);
    }
    let mut fibonacci = vec![1u16, 1];
    while fibonacci.len() < 22 {
        let end = fibonacci.len();
        fibonacci.push(fibonacci[end - 1] + fibonacci[end - 2]);
    }
    check_merges(&fibonacci);
}

#[test]
fn full_u16_mass_is_conserved_at_the_root() {
    check_merges(&[1, 65534]);
    check_merges(&[40000, 25535]);
}

#[test]
fn construction_preserves_unused_leaves_and_archives_the_root_first() {
    let mut tree = vec![Value::new(0, 0xa5a5); 13];
    let mut depths = vec![127; 13];
    let mut heap = vec![u32::MAX; 13];
    for (slot, (symbol, frequency)) in [(1, 1), (3, 2), (7, 4)].into_iter().enumerate() {
        tree[symbol] = Value::new(frequency, 0xa5a5);
        depths[symbol] = 0;
        heap[slot + 1] = symbol as u32;
    }
    let before_tree = tree.clone();
    let before_depths = depths.clone();
    let mut used = 3;
    let mut end = heap.len();
    heap_construct::construct(&mut tree, &mut heap, &mut depths, &mut used, &mut end, 8);
    assert_eq!((used, end), (1, 8));
    assert_eq!(&heap[end..], &[9, 7, 8, 3, 1]);
    assert_eq!(heap[0], u32::MAX);
    assert_eq!((tree[9].freq(), depths[9]), (7, 2));
    check_archive(&tree, &heap, &depths, end, 8);
    for (child, parent) in [(1, 8), (3, 8), (7, 9), (8, 9)] {
        assert_eq!(tree[child].dad() as usize, parent);
    }
    for index in [0, 2, 4, 5, 6, 10, 11, 12] {
        assert_eq!(tree[index], before_tree[index]);
        assert_eq!(depths[index], before_depths[index]);
    }
}
