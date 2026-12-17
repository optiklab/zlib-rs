use crate::encoder_heap_inventory_specs as model;
use vstd::prelude::*;

verus! {

pub(crate) proof fn initialize(original: Seq<u32>, first: nat)
    ensures model::nodes(original, first, first) == original,
{
    assert(model::nodes(original, first, first) =~= original);
}

pub(crate) proof fn step(original: Seq<u32>, first: nat, next: nat)
    requires first <= next < 65536,
    ensures model::nodes(original, first, next + 1).to_multiset()
        == model::nodes(original, first, next).to_multiset().insert(next as u32),
{
    let before = model::nodes(original, first, next);
    let after = model::nodes(original, first, next + 1);
    assert(after =~= before.push(next as u32));
    vstd::seq_lib::to_multiset_build(before, next as u32);
}

pub(crate) proof fn membership(original: Seq<u32>, first: nat, next: nat, value: u32)
    requires first <= next <= 65536,
    ensures model::nodes(original, first, next).contains(value)
        == (original.contains(value) || first <= value < next),
{
    let nodes = model::nodes(original, first, next);
    if original.contains(value) {
        let index = choose|index: int| 0 <= index < original.len() && #[trigger] original[index] == value;
        assert(nodes[index] == value);
    } else if first <= value < next {
        assert(nodes[original.len() + value - first] == value);
    } else {
        assert forall|index: int| 0 <= index < nodes.len() implies #[trigger] nodes[index] != value by {
            if index < original.len() {
                assert(nodes[index] == original[index]);
            } else {
                assert(first <= nodes[index] < next);
            }
        }
    }
}

}
