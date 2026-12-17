use super::length_balance;

#[test]
fn one_step_handles_separate_and_overlapping_maximum_buckets() {
    for (shorter, maximum, expected_shorter, expected_maximum) in [(1, 5, 0, 4), (3, 3, 2, 4)] {
        let mut counts = [0; 16];
        let level = if shorter == 1 { 1 } else { 2 };
        counts[level] = shorter;
        counts[3] = maximum;
        let mut overflow = 2;
        length_balance::adjust(&mut counts, 3, &mut overflow);
        assert_eq!(overflow, 0);
        assert_eq!(counts[level], expected_shorter);
        assert_eq!(counts[3], expected_maximum);
        if level == 1 {
            assert_eq!(counts[2], 2);
        }
    }
}

#[test]
fn balancing_terminates_with_complete_code_space_and_the_same_leaf_count() {
    for (maximum, longest) in [(3, 5), (7, 3), (8, 249), (15, 3)] {
        let mut counts = [0u16; 16];
        counts[1..maximum].fill(1);
        counts[maximum] = longest;
        let leaves: u32 = counts.iter().map(|count| *count as u32).sum();
        let capacity = 1u32 << maximum;
        let weight = |counts: &[u16; 16]| {
            (1..=maximum)
                .map(|length| (counts[length] as u32) << (maximum - length))
                .sum::<u32>()
        };
        assert!(leaves <= 288 && leaves <= capacity);
        let mut overflow = (2 * (weight(&counts) - capacity)) as i32;
        assert!(overflow > 0);
        length_balance::balance(&mut counts, maximum, &mut overflow);
        assert_eq!(overflow, 0);
        assert_eq!(
            counts.iter().map(|count| *count as u32).sum::<u32>(),
            leaves
        );
        assert_eq!(weight(&counts), capacity);
        let mut slots = 1i32;
        for &count in &counts[1..] {
            slots = 2 * slots - count as i32;
            assert!(slots >= 0);
        }
        assert_eq!(slots, 0);
        assert_eq!(counts[0], 0);
        assert!(counts[maximum + 1..].iter().all(|count| *count == 0));
    }
}
