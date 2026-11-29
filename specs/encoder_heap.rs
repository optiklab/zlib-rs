use crate::Value;
use vstd::prelude::*;

verus! {

pub(crate) open spec fn active(node: Value) -> bool {
    node.a > 0
}

pub(crate) open spec fn selected(tree: Seq<Value>, used: nat) -> Seq<u32>
    recommends used <= tree.len(), used <= 288,
    decreases used,
{
    if used == 0 {
        Seq::empty()
    } else if active(tree[used as int - 1]) {
        selected(tree, (used - 1) as nat).push((used - 1) as u32)
    } else {
        selected(tree, (used - 1) as nat)
    }
}

pub(crate) open spec fn maximum(tree: Seq<Value>, used: nat) -> int
    recommends used <= tree.len(), used <= 288,
{
    let active = selected(tree, used);
    if active.len() == 0 { -1 } else { active.last() as int }
}

}
