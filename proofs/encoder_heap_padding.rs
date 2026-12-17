use crate::{encoder_heap_padding_specs as model, Value};
use vstd::prelude::*;

verus! {

pub(crate) proof fn step(tree: Seq<Value>, used: nat, maximum: int, chosen: nat, next: int)
    requires used < 2, tree.len() == 0 || tree.len() >= 3,
        used == 0 ==> maximum == -1, used == 1 ==> maximum >= 0,
        chosen as int == if maximum < 2 { maximum + 1 } else { 0 },
        next == if maximum < 2 { maximum + 1 } else { maximum },
    ensures chosen < 3, model::count(used) == model::count(used + 1) + 1,
        model::cost(tree, used, maximum) == model::cost(tree, used + 1, next)
            + if tree.len() == 0 { 0nat } else { tree[chosen as int].b as nat },
{
}

}
