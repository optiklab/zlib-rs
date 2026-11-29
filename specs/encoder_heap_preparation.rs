use crate::Value;
use vstd::prelude::*;

verus! {

pub(crate) open spec fn next(maximum: int) -> int {
    if maximum < 2 { maximum + 1 } else { maximum }
}

pub(crate) open spec fn chosen(maximum: int) -> int {
    if maximum < 2 { maximum + 1 } else { 0 }
}

pub(crate) open spec fn maximum(original: int, steps: nat) -> int
    decreases steps,
{
    if steps == 0 { original }
    else { next(maximum(original, (steps - 1) as nat)) }
}

pub(crate) open spec fn frequency(tree: Seq<Value>, maximum: int, steps: nat, node: int) -> u16
    recommends 0 <= node < tree.len(),
    decreases steps,
{
    if steps == 0 { tree[node].a }
    else if node == chosen(self::maximum(maximum, (steps - 1) as nat)) { 1u16 }
    else { frequency(tree, maximum, (steps - 1) as nat, node) }
}

}
