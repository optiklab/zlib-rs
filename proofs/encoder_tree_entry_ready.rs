use crate::{
    encoder_heap_inventory_specs as inventory, encoder_heap_preparation_specs as preparation,
    encoder_heap_specs as heap_model, huffman_specs as huffman, Value,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn trim(tree: Seq<Value>, used: nat, maximum: nat)
    requires used <= tree.len(), used <= 288, maximum < used,
        heap_model::maximum(tree, used) == maximum,
    ensures heap_model::selected(tree, used) == heap_model::selected(tree, maximum + 1),
    decreases used - maximum,
{
    if used > maximum + 1 {
        assert(!heap_model::active(tree[used as int - 1]));
        trim(tree, (used - 1) as nat, maximum);
    }
}

pub(crate) proof fn padding_product(tree: Seq<Value>, initial_max: int, steps: nat, node: int, maximum: nat)
    requires 0 <= node < tree.len(), maximum <= 15, tree[node].a * maximum <= 65535,
    ensures preparation::frequency(tree, initial_max, steps, node) * maximum <= 65535,
    decreases steps,
{
    if steps > 0 {
        padding_product(tree, initial_max, (steps - 1) as nat, node, maximum);
        let value = preparation::frequency(tree, initial_max, steps, node);
        let previous = preparation::frequency(tree, initial_max, (steps - 1) as nat, node);
        assert(value == 1 || value == previous);
        if value == 1 {
            assert(value * maximum == maximum) by(nonlinear_arith)
                requires value == 1;
        }
    }
}

pub(crate) proof fn prepare(
    original: Seq<Value>, current: Seq<Value>, heap: Seq<u32>, start: nat, root: u32,
    elements: nat, max_code: nat, maximum: nat, initial_max: int, steps: nat,
)
    requires elements <= original.len(), elements <= current.len(), elements <= 288,
        max_code < elements <= huffman::capacity(maximum),
        heap_model::maximum(current, elements) == max_code,
        heap.subrange(start as int, heap.len() as int).to_multiset()
            == inventory::nodes(heap_model::selected(current, elements), elements, root as nat + 1).to_multiset(),
        maximum <= 15,
        maximum != 15 ==> forall|node: int| 0 <= node < elements ==>
            #[trigger] original[node].a * maximum <= 65535,
        forall|node: int| 0 <= node < elements ==>
            #[trigger] current[node].a == preparation::frequency(original, initial_max, steps, node),
    ensures max_code + 1 <= huffman::capacity(maximum),
        heap.subrange(start as int, heap.len() as int).to_multiset()
            == inventory::nodes(heap_model::selected(current, max_code + 1), elements, root as nat + 1).to_multiset(),
        maximum != 15 ==> forall|node: int| 0 <= node <= max_code ==>
            #[trigger] current[node].a * maximum <= 65535,
{
    trim(current, elements, max_code);
    if maximum != 15 {
        assert forall|node: int| 0 <= node <= max_code implies #[trigger] current[node].a * maximum <= 65535 by {
            padding_product(original, initial_max, steps, node, maximum);
        }
    }
}

}
