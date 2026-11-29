use super::{heap_dummy, Value};

#[test]
fn empty_alphabet_gains_symbols_zero_and_one() {
    let mut tree = [Value::new(0, 0xa5a5); 19];
    let mut depths = [127; 19];
    let mut heap = [u32::MAX; 5];
    let mut used = 0;
    let mut maximum = -1;
    for expected in [0, 1] {
        let node = heap_dummy::insert(&mut tree, &mut heap, &mut depths, &mut used, &mut maximum);
        assert_eq!(node, expected);
        assert_eq!(used, expected + 1);
        assert_eq!(maximum, expected as isize);
        assert_eq!(tree[node], Value::new(1, 0xa5a5));
        assert_eq!(depths[node], 0);
    }
    assert_eq!(&heap[1..3], &[0, 1]);
    assert_eq!(heap[0], u32::MAX);
    assert_eq!(&heap[3..], &[u32::MAX; 2]);
    assert!(tree[2..]
        .iter()
        .all(|value| *value == Value::new(0, 0xa5a5)));
    assert!(depths[2..].iter().all(|depth| *depth == 127));
}

#[test]
fn singleton_padding_selects_an_unused_low_symbol_and_preserves_frames() {
    for elements in [3, 19, 30, 286, 288] {
        for symbol in 0..elements {
            for frequency in [1, 32768, 65534] {
                let mut tree = vec![Value::new(0, 0xa5a5); elements];
                let mut depths = vec![127; elements + 2];
                let mut heap = [u32::MAX; 5];
                tree[symbol] = Value::new(frequency, 0xa5a5);
                depths[symbol] = 0;
                heap[1] = symbol as u32;
                let before_tree = tree.clone();
                let before_depths = depths.clone();
                let before_heap = heap;
                let mut used = 1;
                let mut maximum = symbol as isize;
                let node =
                    heap_dummy::insert(&mut tree, &mut heap, &mut depths, &mut used, &mut maximum);
                let expected = match symbol {
                    0 => 1,
                    1 => 2,
                    _ => 0,
                };
                assert_eq!(node, expected);
                assert_ne!(node, symbol);
                assert_eq!(used, 2);
                assert_eq!(maximum as usize, node.max(symbol));
                assert_eq!(&heap[1..3], &[symbol as u32, node as u32]);
                assert_eq!(heap[0], before_heap[0]);
                assert_eq!(&heap[3..], &before_heap[3..]);
                assert_eq!(tree[node], Value::new(1, 0xa5a5));
                assert_eq!(depths[node], 0);
                for index in 0..elements {
                    if index != node {
                        assert_eq!(tree[index], before_tree[index]);
                        assert_eq!(depths[index], before_depths[index]);
                    }
                }
                assert_eq!(&depths[elements..], &before_depths[elements..]);
                assert_eq!(
                    tree.iter().map(|value| value.freq() as u32).sum::<u32>(),
                    frequency as u32 + 1
                );
            }
        }
    }
}
