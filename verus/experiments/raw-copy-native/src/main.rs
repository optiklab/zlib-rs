use vstd::prelude::{Ghost, Tracked};
use vstd::raw_slice::copy_nonoverlapping_bytes;

fn main() {
    let mut cases = 0;
    for len in [0, 1, 7, 32] {
        for source_start in [0, 1, 7] {
            for destination_start in [0, 2, 9] {
                let source: Vec<u8> = (0..source_start + len + 3)
                    .map(|i| (i * 37 + 3) as u8)
                    .collect();
                let original = source.clone();
                let mut destination = vec![0xa5; destination_start + len + 5];
                let mut expected = destination.clone();
                expected[destination_start..destination_start + len]
                    .copy_from_slice(&source[source_start..source_start + len]);
                // Native-only erased arguments are not proof evidence; the Verus
                // regression suite checks capabilities and rejected accesses.
                copy_nonoverlapping_bytes(
                    source.as_ptr().wrapping_add(source_start),
                    destination.as_mut_ptr().wrapping_add(destination_start),
                    len,
                    Ghost::assume_new(),
                    Ghost::assume_new(),
                    Tracked::assume_new(),
                    Tracked::assume_new(),
                );
                assert_eq!(destination, expected);
                assert_eq!(source, original);
                cases += 1;
            }
        }
    }

    let mut destination = [0xa5; 8];
    let pointer = destination.as_mut_ptr();
    copy_nonoverlapping_bytes(
        pointer,
        pointer,
        0,
        Ghost::assume_new(),
        Ghost::assume_new(),
        Tracked::assume_new(),
        Tracked::assume_new(),
    );
    assert_eq!(destination, [0xa5; 8]);
    println!("{} native byte-copy/frame cases passed", cases + 1);
}
