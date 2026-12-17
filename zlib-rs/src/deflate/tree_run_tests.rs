use super::tree_run::{classify, Run};

#[test]
fn classified_groups_expand_to_the_original_run() {
    for previous in -1isize..=15 {
        for value in 0u16..=15 {
            let maximum = if value == 0 {
                138
            } else if previous == value as isize {
                6
            } else {
                7
            };
            for count in 1..=maximum {
                let mut decoded = if previous >= 0 {
                    vec![previous as u16]
                } else {
                    vec![]
                };
                let mut expected = decoded.clone();
                expected.extend(std::iter::repeat(value).take(count as usize));
                let result = classify(value, previous, count);
                match result {
                    Run::Literals { value, count } => {
                        assert!(value <= 15);
                        assert!((1..=3).contains(&count));
                        decoded.extend(std::iter::repeat(value).take(count as usize));
                    }
                    Run::Previous {
                        value,
                        first,
                        extra,
                    } => {
                        assert!(extra < 4);
                        if first {
                            decoded.push(value);
                        }
                        let previous = *decoded.last().expect("repeat requires a previous length");
                        decoded.extend(std::iter::repeat(previous).take(3 + extra as usize));
                    }
                    Run::ZeroShort { extra } => {
                        assert!(extra < 8);
                        decoded.resize(decoded.len() + 3 + extra as usize, 0);
                    }
                    Run::ZeroLong { extra } => {
                        assert!(extra < 128);
                        decoded.resize(decoded.len() + 11 + extra as usize, 0);
                    }
                }
                assert_eq!(decoded, expected, "{previous} {value} {count} {result:?}");
            }
        }
    }
}
