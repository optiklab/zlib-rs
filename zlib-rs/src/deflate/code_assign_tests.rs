use super::{gen_codes, Value};

#[test]
fn assignment_preserves_unused_entries_and_tail() {
    let mut tree = [
        Value::new(17, 1),
        Value::new(0xbeef, 0),
        Value::new(23, 1),
        Value::new(0xabcd, u16::MAX),
    ];
    let mut counts = [0; 16];
    counts[1] = 2;

    gen_codes(&mut tree, 2, &counts);

    assert_eq!(
        tree,
        [
            Value::new(0, 1),
            Value::new(0xbeef, 0),
            Value::new(1, 1),
            Value::new(0xabcd, u16::MAX),
        ]
    );
}
