use super::{heap_order, Value};

#[test]
fn bottom_up_ordering_preserves_empty_single_duplicate_and_full_heaps() {
    let mut tree: Vec<_> = (0..17)
        .map(|symbol| Value::new((symbol * 1877) as u16, 0))
        .collect();
    let mut depths: Vec<_> = (0..17).map(|symbol| (symbol * 19) as u8).collect();
    tree[16] = Value::new(u16::MAX, 0);
    depths[16] = u8::MAX;
    for used in [0, 1, 2, 3, 7, 30, 286, 288] {
        let mut heap = vec![u32::MAX; used + 3];
        for index in 1..=used {
            heap[index] = ((used - index) % tree.len()) as u32;
        }
        let before = heap.clone();
        heap_order::build(&tree, &mut heap, &depths, used);
        assert_eq!(heap[0], before[0]);
        assert_eq!(&heap[used + 1..], &before[used + 1..]);
        let mut expected = before[1..used + 1].to_vec();
        let mut actual = heap[1..used + 1].to_vec();
        expected.sort_unstable();
        actual.sort_unstable();
        assert_eq!(actual, expected);
        let key = |slot: usize| {
            let symbol = heap[slot] as usize;
            (tree[symbol].freq(), depths[symbol])
        };
        for child in 2..=used {
            assert!(key(child / 2) <= key(child));
        }
        if used > 0 {
            assert_eq!(Some(key(1)), (1..=used).map(key).min());
        }
    }
}
