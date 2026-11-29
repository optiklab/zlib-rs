use crate::{encoder_heap_specs as model, Value};
use vstd::prelude::*;

verus! {

proof fn push_membership(values: Seq<u32>, value: u32, wanted: u32)
    ensures values.push(value).contains(wanted) == (values.contains(wanted) || value == wanted),
{
    if values.contains(wanted) {
        let index = choose|index: int|
            0 <= index < values.len() && #[trigger] values[index] == wanted;
        assert(values.push(value)[index] == wanted);
    } else if value == wanted {
        assert(values.push(value)[values.len() as int] == wanted);
    } else {
        assert forall|index: int| 0 <= index < values.push(value).len() implies
            #[trigger] values.push(value)[index] != wanted by {
            if index < values.len() {
                assert(values[index] != wanted);
            } else {
                assert(index == values.len());
            }
        }
    }
}

pub(crate) proof fn selected_membership(tree: Seq<Value>, used: nat, symbol: int)
    requires used <= tree.len(), used <= 288, 0 <= symbol < used,
    ensures model::selected(tree, used).contains(symbol as u32) == (tree[symbol].a > 0),
    decreases used,
{
    if tree[used as int - 1].a > 0 {
        push_membership(model::selected(tree, (used - 1) as nat),
            (used - 1) as u32, symbol as u32);
    }
    if symbol < used - 1 {
        selected_membership(tree, (used - 1) as nat, symbol);
    } else {
        selected_bounds(tree, (used - 1) as nat);
        assert(!model::selected(tree, (used - 1) as nat).contains(symbol as u32)) by {
            if model::selected(tree, (used - 1) as nat).contains(symbol as u32) {
                let index = choose|index: int|
                    0 <= index < model::selected(tree, (used - 1) as nat).len()
                    && #[trigger] model::selected(tree, (used - 1) as nat)[index] == symbol as u32;
            }
        }
    }
}

pub(crate) proof fn selected_bounds(tree: Seq<Value>, used: nat)
    requires used <= tree.len(), used <= 288,
    ensures model::selected(tree, used).len() <= used,
        forall|index: int| 0 <= index < model::selected(tree, used).len() ==>
            #[trigger] model::selected(tree, used)[index] < used,
        forall|left: int, right: int|
            0 <= left < right < model::selected(tree, used).len() ==>
            #[trigger] model::selected(tree, used)[left]
                < #[trigger] model::selected(tree, used)[right],
    decreases used,
{
    if used > 0 {
        selected_bounds(tree, (used - 1) as nat);
    }
}

pub(crate) proof fn selected_maximum(tree: Seq<Value>, used: nat)
    requires used <= tree.len(), used <= 288,
    ensures -1 <= model::maximum(tree, used) < used,
        model::maximum(tree, used) >= 0 ==>
            tree[model::maximum(tree, used)].a > 0,
        forall|symbol: int| 0 <= symbol < used && #[trigger] tree[symbol].a > 0 ==>
            symbol <= model::maximum(tree, used),
{
    selected_bounds(tree, used);
    let active = model::selected(tree, used);
    if active.len() > 0 {
        let last = active.len() as int - 1;
        assert(active.contains(active[last]));
        selected_membership(tree, used, active[last] as int);
    }
    assert forall|symbol: int| 0 <= symbol < used && #[trigger] tree[symbol].a > 0 implies
        symbol <= model::maximum(tree, used) by {
        selected_membership(tree, used, symbol);
        let index = choose|index: int|
            0 <= index < active.len() && #[trigger] active[index] == symbol as u32;
        if index < active.len() - 1 {
            assert(active[index] < active[active.len() as int - 1]);
        }
    }
}

}
