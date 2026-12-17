use super::{Heap, Value};

fn check_initialization(mut tree: Vec<Value>) {
    let before = tree.clone();
    let expected: Vec<_> = before
        .iter()
        .enumerate()
        .filter(|(_, node)| node.freq() != 0)
        .map(|(symbol, _)| symbol as u32)
        .collect();
    let mut heap = Heap::new();
    heap.heap.fill(u32::MAX);
    heap.depth.fill(127);
    heap.heap_len = usize::MAX;
    heap.heap_max = usize::MAX;

    let maximum = heap.initialize(&mut tree);

    assert_eq!(heap.heap_len, expected.len());
    assert_eq!(
        maximum,
        expected.last().map_or(-1, |symbol| *symbol as isize)
    );
    assert_eq!(heap.heap_max, heap.heap.len());
    assert_eq!(&heap.heap[1..1 + heap.heap_len], expected.as_slice());
    assert_eq!(heap.heap[0], u32::MAX);
    assert!(heap.heap[1 + heap.heap_len..]
        .iter()
        .all(|value| *value == u32::MAX));
    for (symbol, node) in tree.iter().enumerate() {
        assert_eq!(node.freq(), before[symbol].freq());
        assert_eq!(
            node.len(),
            if before[symbol].freq() == 0 {
                0
            } else {
                before[symbol].len()
            }
        );
        assert_eq!(
            heap.depth[symbol],
            if before[symbol].freq() == 0 { 127 } else { 0 }
        );
    }
    assert!(heap.depth[tree.len()..].iter().all(|value| *value == 127));
}

#[test]
fn all_small_frequency_patterns_preserve_frames() {
    for mask in 0u16..256 {
        check_initialization(
            (0..8)
                .map(|symbol| {
                    Value::new(
                        if mask & (1 << symbol) == 0 {
                            0
                        } else {
                            u16::MAX - symbol
                        },
                        17 + symbol,
                    )
                })
                .collect(),
        );
    }
}

#[test]
fn empty_and_maximum_rfc_alphabets() {
    check_initialization(Vec::new());
    check_initialization(vec![Value::new(1, 23); 288]);
}
