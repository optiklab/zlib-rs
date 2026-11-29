use crate::Value;
use vstd::prelude::*;

verus! {

pub(crate) open spec fn frequency_sum(tree: Seq<Value>, used: nat) -> nat
    recommends used <= tree.len(),
    decreases used,
{
    if used == 0 { 0 }
    else { frequency_sum(tree, (used - 1) as nat) + tree[used as int - 1].a as nat }
}

}
