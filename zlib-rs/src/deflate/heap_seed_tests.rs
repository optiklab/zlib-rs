use super::{heap_seed, Value};

#[test]
fn leaf_prefix_initialization_does_not_select_or_clear_parent_storage() {
    let mut tree = vec![Value::new(77, 0xa5a5); 41];
    for (symbol, entry) in tree[..19].iter_mut().enumerate() {
        *entry = Value::new(if [1, 5, 18].contains(&symbol) { 3 } else { 0 }, 0xa5a5);
    }
    let before = tree.clone();
    let mut depths = vec![127; 43];
    let mut heap = vec![u32::MAX; 43];
    let mut used = usize::MAX;
    let mut end = usize::MAX;
    let maximum = heap_seed::initialize(&mut tree, 19, &mut heap, &mut depths, &mut used, &mut end);
    assert_eq!((maximum, used, end), (18, 3, 43));
    assert_eq!(&heap[1..4], &[1, 5, 18]);
    assert_eq!(heap[0], u32::MAX);
    assert!(heap[4..].iter().all(|symbol| *symbol == u32::MAX));
    assert_eq!(&tree[19..], &before[19..]);
    for index in 0..19 {
        assert_eq!(tree[index].freq(), before[index].freq());
        assert_eq!(
            tree[index].len(),
            if before[index].freq() == 0 { 0 } else { 0xa5a5 }
        );
        assert_eq!(
            depths[index],
            if before[index].freq() > 0 { 0 } else { 127 }
        );
    }
    assert!(depths[19..].iter().all(|depth| *depth == 127));
}
