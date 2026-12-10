use crate::huffman_specs as h;
use vstd::prelude::*;

verus! {

// DEFLATE RFC 1951 sections 3.2.2 and 3.2.5: Helper bounding remaining Huffman leaves for a table-space proof.
pub(crate) open spec fn state(bound: nat, depth: nat, available: nat, remaining: nat) -> bool {
    1 <= depth <= 15 && available <= remaining <= bound
        && remaining <= available * h::capacity((15 - depth) as nat)
}

// DEFLATE RFC 1951 sections 3.2.2 and 3.2.5: Model one tree-depth step in the implementation's table-space proof.
pub(crate) open spec fn edge(bound: nat, depth: nat, available: nat, remaining: nat,
    leaves: nat) -> bool {
    depth < 15 && leaves <= available <= remaining
        && state(bound, depth + 1, 2 * (available - leaves) as nat, (remaining - leaves) as nat)
}

// DEFLATE RFC 1951 section 3.2.2: Count implementation table entries charged when leaf groups close.
pub(crate) open spec fn closing(root: nat, depth: nat, available: nat, leaves: nat) -> nat {
    if depth <= root { 0 }
    else {
        let capacity = h::capacity((depth - root) as nat);
        (((available + capacity - 1) / capacity
            - (((available - leaves) as nat + capacity - 1) / capacity)) * capacity) as nat
    }
}

// DEFLATE RFC 1951 sections 3.2.2 and 3.2.7: Sum implementation table-closing costs through depth 15.
pub(crate) open spec fn forest(counts: Seq<u16>, root: nat, depth: nat,
    available: nat) -> nat
    decreases 16 - depth,
{
    if counts.len() != 16 || depth == 0 || depth > 15 { 0 }
    else {
        closing(root, depth, available, counts[depth as int] as nat)
            + if depth == 15 { 0 } else {
                forest(counts, root, depth + 1, 2 * (available - counts[depth as int]) as nat)
            }
    }
}

// DEFLATE RFC 1951 section 3.2.2: State an inductive bound on implementation table costs, not a format limit.
pub(crate) open spec fn certificate(upper: spec_fn(nat, nat, nat) -> Option<nat>,
    root: nat, bound: nat) -> bool {
    1 <= root <= 15
        && forall|depth: nat, available: nat, remaining: nat|
            state(bound, depth, available, remaining) ==>
            match #[trigger] upper(depth, available, remaining) {
                None => true,
                Some(value) => if depth == 15 {
                    closing(root, depth, available, available) <= value
                } else {
                    forall|leaves: nat| #[trigger] edge(bound, depth, available, remaining, leaves)
                        ==> match upper(depth + 1, 2 * (available - leaves) as nat,
                            (remaining - leaves) as nat) {
                            Some(next) => closing(root, depth, available, leaves) + next <= value,
                            None => false,
                        }
                },
            }
}

}
