use super::length_leaf;

#[test]
fn reverse_scan_skips_internal_nodes_and_preserves_the_unvisited_prefix() {
    let heap = [111, 222, 90, 7, 80, 2, 70];
    let mut cursor = heap.len();
    assert_eq!(length_leaf::take(&heap, 2, &mut cursor, 7), 2);
    assert_eq!(cursor, 5);
    assert_eq!(length_leaf::take(&heap, 2, &mut cursor, 7), 7);
    assert_eq!(cursor, 3);
}

#[test]
fn reverse_scan_consumes_the_complete_maximal_alphabet() {
    let heap: Vec<u32> = (0..288).collect();
    let mut cursor = heap.len();
    for expected in (0..288).rev() {
        assert_eq!(length_leaf::take(&heap, 0, &mut cursor, 287), expected);
        assert_eq!(cursor, expected);
    }
}
