use super::{tree_cursor, tree_run::Run, tree_scan, Value};

fn check(lengths: &[u16]) {
    let mut tree: Vec<_> = lengths.iter().map(|&value| Value::new(0, value)).collect();
    tree.push(Value::new(0, 0));
    let mut scanned = [Value::new(0, 0); 19];
    tree_scan::scan(&mut scanned, &mut tree, lengths.len() - 1);
    let mut cursor = 0;
    let mut previous = -1;
    let mut frequencies = [0u16; 19];
    let mut decoded = Vec::new();
    while cursor < lengths.len() {
        let start = cursor;
        match tree_cursor::next(&tree, lengths.len() - 1, &mut cursor, &mut previous) {
            Run::Literals { value, count } => {
                frequencies[value as usize] += count;
                decoded.resize(decoded.len() + count as usize, value);
            }
            Run::Previous {
                value,
                first,
                extra,
            } => {
                if first {
                    frequencies[value as usize] += 1;
                    decoded.push(value);
                }
                frequencies[16] += 1;
                let value = *decoded.last().expect("repeat requires a previous length");
                decoded.resize(decoded.len() + 3 + extra as usize, value);
            }
            Run::ZeroShort { extra } => {
                frequencies[17] += 1;
                decoded.resize(decoded.len() + 3 + extra as usize, 0);
            }
            Run::ZeroLong { extra } => {
                frequencies[18] += 1;
                decoded.resize(decoded.len() + 11 + extra as usize, 0);
            }
        }
        assert!(start < cursor && cursor <= lengths.len());
        assert_eq!(previous, lengths[cursor - 1] as isize);
        assert_eq!(decoded, lengths[..cursor]);
    }
    for (symbol, frequency) in frequencies.iter().enumerate() {
        assert_eq!(*frequency, scanned[symbol].a);
    }
}

#[test]
fn cursor_groups_match_the_existing_scanner() {
    for length in 1..=288 {
        for value in 0..=15 {
            check(&vec![value; length]);
        }
        let mixed: Vec<_> = (0..length)
            .map(|node| ((node / 7 + node / 139) % 16) as u16)
            .collect();
        check(&mixed);
    }
}
