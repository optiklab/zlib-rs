use crate::Value;
use vstd::prelude::*;

verus! {

// DEFLATE, RFC 1951 section 3.2.1: internal padding adds enough dummy leaves to reach two, not a format requirement.
pub(crate) open spec fn count(used: nat) -> nat {
    if used < 2 { (2 - used) as nat } else { 0 }
}

// DEFLATE, RFC 1951 section 3.2.1: internal cost sums code lengths of the selected dummy leaves.
pub(crate) open spec fn cost(tree: Seq<Value>, used: nat, maximum: int) -> nat {
    if tree.len() == 0 || used >= 2 {
        0
    } else if used == 0 {
        tree[0].b as nat + tree[1].b as nat
    } else if 0 <= maximum < 2 {
        tree[maximum + 1].b as nat
    } else {
        tree[0].b as nat
    }
}

}
