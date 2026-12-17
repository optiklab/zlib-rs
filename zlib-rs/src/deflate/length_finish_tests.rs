use super::length_finish;

#[test]
fn complete_histogram_skips_reassignment_without_changes() {
    for maximum in [1, 7, 15] {
        let mut counts = [0; 16];
        counts[1] = 2;
        let original = counts;
        let mut overflow = 0;
        assert!(!length_finish::finish(&mut counts, maximum, &mut overflow));
        assert_eq!(counts, original);
        assert_eq!(overflow, 0);
    }
}

#[test]
fn overflowing_histogram_requests_reassignment_after_balancing() {
    let mut counts = [0; 16];
    counts[1] = 1;
    counts[3] = 5;
    let mut overflow = 2;
    assert!(length_finish::finish(&mut counts, 3, &mut overflow));
    assert_eq!(overflow, 0);
    let mut expected = [0; 16];
    expected[2] = 2;
    expected[3] = 4;
    assert_eq!(counts, expected);
}
