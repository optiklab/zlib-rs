use crate::Value;
use vstd::prelude::*;

verus! {

// DEFLATE, RFC 1951 section 3.2.1: internal dummy insertion advances the maximum symbol only when it is below two.
pub(crate) open spec fn next(maximum: int) -> int {
    if maximum < 2 { maximum + 1 } else { maximum }
}

// DEFLATE, RFC 1951 section 3.2.1: internal dummy selection chooses the next low symbol or symbol zero.
pub(crate) open spec fn chosen(maximum: int) -> int {
    if maximum < 2 { maximum + 1 } else { 0 }
}

// DEFLATE, RFC 1951 section 3.2.1: internal maximum symbol tracks repeated dummy insertions.
pub(crate) open spec fn maximum(original: int, steps: nat) -> int
    decreases steps,
{
    if steps == 0 { original }
    else { next(maximum(original, (steps - 1) as nat)) }
}

// DEFLATE, RFC 1951 section 3.2.1: internal dummy insertion sets selected frequencies to one and preserves other frequencies.
pub(crate) open spec fn frequency(tree: Seq<Value>, maximum: int, steps: nat, node: int) -> u16
    recommends 0 <= node < tree.len(),
    decreases steps,
{
    if steps == 0 { tree[node].a }
    else if node == chosen(self::maximum(maximum, (steps - 1) as nat)) { 1u16 }
    else { frequency(tree, maximum, (steps - 1) as nat, node) }
}

}
