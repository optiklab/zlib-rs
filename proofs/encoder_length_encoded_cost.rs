use crate::{
    encoder_heap_initial_specs as initial, encoder_heap_inventory_specs as inventory,
    encoder_heap_lengths_specs as lengths, encoder_heap_padding_specs as padding,
    encoder_heap_preparation_specs as preparation, encoder_heap_proofs as heap_facts,
    encoder_heap_specs as selection, encoder_length_cost_specs as cost,
    encoder_length_encoded_cost_specs as encoded, encoder_length_reassign_specs as reassign,
    encoder_tree_weight_proofs as weights, encoder_tree_weight_specs as sum, Value,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn selected_mass(tree: Seq<Value>, used: nat, max_code: nat)
    requires used <= max_code + 1 <= 288, max_code < tree.len(),
    ensures sum::sum(selection::selected(tree, used), encoded::mass(tree, max_code))
        == initial::frequency_sum(tree, used),
    decreases used,
{
    if used > 0 {
        selected_mass(tree, (used - 1) as nat, max_code);
        if selection::active(tree[used as int - 1]) {
            let selected = selection::selected(tree, used);
            assert(selected.drop_last() =~= selection::selected(tree, (used - 1) as nat));
            assert(selected.last() == (used - 1) as u32);
        }
    }
}

pub(crate) proof fn maximum_mass(tree: Seq<Value>, used: nat, maximum: nat)
    requires used <= tree.len(), used <= 288, maximum < used,
        selection::maximum(tree, used) == maximum,
    ensures initial::frequency_sum(tree, used) == initial::frequency_sum(tree, maximum + 1),
        forall|node: int| maximum < node < used ==> #[trigger] tree[node].a == 0,
    decreases used - maximum,
{
    if used > maximum + 1 {
        assert(!selection::active(tree[used as int - 1]));
        maximum_mass(tree, (used - 1) as nat, maximum);
    }
}

pub(crate) proof fn archive_mass(
    tree: Seq<Value>, heap: Seq<u32>, start: nat, first: nat, root: u32, max_code: nat,
)
    requires start < heap.len(), heap[start as int] == root,
        max_code < first <= root < 65536, max_code < tree.len(), max_code < 288,
        heap.subrange(start as int, heap.len() as int).to_multiset()
            == inventory::nodes(selection::selected(tree, max_code + 1),
                first, root as nat + 1).to_multiset(),
    ensures sum::sum(heap.subrange(start as int + 1, heap.len() as int), encoded::mass(tree, max_code))
        == initial::frequency_sum(tree, max_code + 1),
{
    let archived = heap.subrange(start as int, heap.len() as int);
    let nonroot = heap.subrange(start as int + 1, heap.len() as int);
    let selected = selection::selected(tree, max_code + 1);
    let internal = inventory::nodes(Seq::empty(), first, root as nat + 1);
    let mass = encoded::mass(tree, max_code);
    weights::parent_range(first, root as nat + 1);
    assert(inventory::nodes(selected, first, root as nat + 1) =~= selected + internal);
    weights::permutation(archived, selected + internal, mass);
    weights::concat(selected, internal, mass);
    weights::extensional(internal, mass, |node: u32| 0int);
    weights::zero(internal);
    selected_mass(tree, max_code + 1, max_code);
    assert(archived =~= seq![root] + nonroot);
    weights::concat(seq![root], nonroot, mass);
    assert(sum::sum(seq![root], mass) == 0) by {
        reveal_with_fuel(sum::sum, 2);
    }
}

pub(crate) proof fn selected_fixed(
    tree: Seq<Value>, static_tree: Seq<Value>, extra: Seq<u8>, base: nat, used: nat, max_code: nat,
)
    requires used <= max_code + 1 <= 288, max_code < tree.len(),
        static_tree.len() == 0 || max_code < static_tree.len(),
        max_code < base || max_code - base < extra.len(),
    ensures sum::sum(selection::selected(tree, used), cost::fixed(tree, static_tree, max_code, extra, base))
        == encoded::fixed_prefix(tree, static_tree, extra, base, used),
    decreases used,
{
    if used > 0 {
        selected_fixed(tree, static_tree, extra, base, (used - 1) as nat, max_code);
        let weight = cost::fixed(tree, static_tree, max_code, extra, base);
        let before = selection::selected(tree, (used - 1) as nat);
        let node = (used - 1) as u32;
        assert(encoded::fixed_prefix(tree, static_tree, extra, base, used)
            == encoded::fixed_prefix(tree, static_tree, extra, base, (used - 1) as nat) + weight(node));
        if selection::active(tree[used as int - 1]) {
            let selected = selection::selected(tree, used);
            assert(selected =~= before.push(node));
            assert(selected.drop_last() =~= selection::selected(tree, (used - 1) as nat));
            assert(selected.last() == (used - 1) as u32);
            assert(sum::sum(selected, weight) == sum::sum(before, weight) + weight(node));
        } else {
            assert(tree[node as int].a == 0);
            assert(weight(node) == tree[node as int].a
                * encoded::fixed_width(static_tree, extra, base, node));
            assert(weight(node) == 0);
        }
    }
}

pub(crate) proof fn archive_fixed(
    tree: Seq<Value>, static_tree: Seq<Value>, extra: Seq<u8>, base: nat,
    heap: Seq<u32>, start: nat, first: nat, root: u32, max_code: nat,
)
    requires start < heap.len(), heap[start as int] == root,
        max_code < first <= root < 65536, max_code < tree.len(), max_code < 288,
        static_tree.len() == 0 || max_code < static_tree.len(),
        max_code < base || max_code - base < extra.len(),
        heap.subrange(start as int, heap.len() as int).to_multiset()
            == inventory::nodes(selection::selected(tree, max_code + 1),
                first, root as nat + 1).to_multiset(),
    ensures sum::sum(heap.subrange(start as int + 1, heap.len() as int),
            cost::fixed(tree, static_tree, max_code, extra, base))
        == encoded::fixed_prefix(tree, static_tree, extra, base, max_code + 1),
{
    let archived = heap.subrange(start as int, heap.len() as int);
    let nonroot = heap.subrange(start as int + 1, heap.len() as int);
    let selected = selection::selected(tree, max_code + 1);
    let internal = inventory::nodes(Seq::empty(), first, root as nat + 1);
    let weight = cost::fixed(tree, static_tree, max_code, extra, base);
    weights::parent_range(first, root as nat + 1);
    assert(inventory::nodes(selected, first, root as nat + 1) =~= selected + internal);
    weights::permutation(archived, selected + internal, weight);
    weights::concat(selected, internal, weight);
    weights::extensional(internal, weight, |node: u32| 0int);
    weights::zero(internal);
    selected_fixed(tree, static_tree, extra, base, max_code + 1, max_code);
    assert(archived =~= seq![root] + nonroot);
    weights::concat(seq![root], nonroot, weight);
    assert(sum::sum(seq![root], weight) == 0) by {
        reveal_with_fuel(sum::sum, 2);
    }
}

pub(crate) proof fn fixed_frequency_delta(
    before: Seq<Value>, after: Seq<Value>, static_tree: Seq<Value>, extra: Seq<u8>,
    base: nat, used: nat, wanted: u32, delta: int,
)
    requires used <= before.len(), used <= after.len(), used <= 288, wanted < 288,
        static_tree.len() == 0 || (used <= static_tree.len() && wanted < static_tree.len()),
        used <= base || used - base <= extra.len(),
        wanted < base || wanted - base < extra.len(),
        forall|node: int| 0 <= node < used ==> #[trigger] after[node].a as int
            == before[node].a as int + if node == wanted { delta } else { 0int },
    ensures encoded::fixed_prefix(after, static_tree, extra, base, used)
        == encoded::fixed_prefix(before, static_tree, extra, base, used)
            + if wanted < used { delta * encoded::fixed_width(static_tree, extra, base, wanted) } else { 0int },
    decreases used,
{
    if used > 0 {
        fixed_frequency_delta(before, after, static_tree, extra, base, (used - 1) as nat, wanted, delta);
        let last = (used - 1) as u32;
        let width = encoded::fixed_width(static_tree, extra, base, last);
        assert(encoded::fixed_prefix(after, static_tree, extra, base, used)
            == encoded::fixed_prefix(after, static_tree, extra, base, (used - 1) as nat)
                + after[last as int].a * width);
        assert(encoded::fixed_prefix(before, static_tree, extra, base, used)
            == encoded::fixed_prefix(before, static_tree, extra, base, (used - 1) as nat)
                + before[last as int].a * width);
        if last == wanted {
            let old = before[last as int].a as int;
            let new = after[last as int].a as int;
            assert(new * width == old * width + delta * width
                && delta * width == width * delta) by(nonlinear_arith)
                requires new == old + delta;
        }
    }
}

pub(crate) proof fn archive_encoded(
    original: Seq<Value>, generated: Seq<Value>, codes: Seq<Value>, extra: Seq<u8>, base: nat,
    heap: Seq<u32>, start: nat, first: nat, root: u32, max_code: nat,
)
    requires start < heap.len(), heap[start as int] == root,
        max_code < first <= root < 65536, max_code < 288,
        max_code < original.len(), max_code < generated.len(), max_code < codes.len(),
        max_code < base || max_code - base < extra.len(),
        forall|node: int| 0 <= node <= max_code ==>
            #[trigger] generated[node].a == original[node].a && generated[node].b == codes[node].b,
        heap.subrange(start as int, heap.len() as int).to_multiset()
            == inventory::nodes(selection::selected(original, max_code + 1),
                first, root as nat + 1).to_multiset(),
    ensures sum::sum(heap.subrange(start as int + 1, heap.len() as int),
            encoded::weight(generated, max_code, extra, base))
        == encoded::fixed_prefix(original, codes, extra, base, max_code + 1),
{
    let nodes = heap.subrange(start as int + 1, heap.len() as int);
    let dynamic = encoded::weight(generated, max_code, extra, base);
    let weighted = cost::fixed(original, codes, max_code, extra, base);
    assert forall|index: int| 0 <= index < nodes.len() implies
        dynamic(#[trigger] nodes[index]) == weighted(nodes[index]) by {
        let node = nodes[index];
        if node <= max_code {
            assert(generated[node as int].a == original[node as int].a);
            assert(generated[node as int].b == codes[node as int].b);
        }
    }
    weights::extensional(nodes, dynamic, weighted);
    archive_fixed(original, codes, extra, base, heap, start, first, root, max_code);
}

pub(crate) proof fn dummy_code_minimum(
    original: Seq<Value>, padded: Seq<Value>, codes: Seq<Value>, elements: nat,
)
    requires 3 <= elements <= 288,
        elements <= original.len(), elements <= padded.len(), elements <= codes.len(),
        forall|node: int| 0 <= node < elements ==> #[trigger] padded[node].a
            == preparation::frequency(original, selection::maximum(original, elements),
                padding::count(selection::selected(original, elements).len()), node),
        forall|node: int| 0 <= node < elements && #[trigger] padded[node].a > 0 ==>
            codes[node].b >= 1,
    ensures padding::cost(codes, selection::selected(original, elements).len(),
        selection::maximum(original, elements))
            >= padding::count(selection::selected(original, elements).len()),
{
    reveal_with_fuel(preparation::frequency, 3);
    reveal_with_fuel(preparation::maximum, 3);
    let selected = selection::selected(original, elements);
    let maximum = selection::maximum(original, elements);
    heap_facts::selected_maximum(original, elements);
    if selected.len() == 0 {
        assert(padded[0].a == 1 && padded[1].a == 1);
        assert(codes[0].b >= 1 && codes[1].b >= 1);
    } else if selected.len() == 1 {
        let chosen = preparation::chosen(maximum);
        assert(0 <= chosen < 3);
        assert(padded[chosen].a == 1);
        assert(codes[chosen].b >= 1);
    }
}

pub(crate) proof fn maximum_fixed(
    tree: Seq<Value>, static_tree: Seq<Value>, extra: Seq<u8>, base: nat, used: nat, maximum: nat,
)
    requires used <= tree.len(), used <= 288, maximum < used,
        static_tree.len() == 0 || used <= static_tree.len(),
        used <= base || used - base <= extra.len(),
        selection::maximum(tree, used) == maximum,
    ensures encoded::fixed_prefix(tree, static_tree, extra, base, used)
        == encoded::fixed_prefix(tree, static_tree, extra, base, maximum + 1),
    decreases used - maximum,
{
    if used > maximum + 1 {
        assert(!selection::active(tree[used as int - 1]));
        maximum_fixed(tree, static_tree, extra, base, (used - 1) as nat, maximum);
        assert(tree[used as int - 1].a == 0);
        assert(encoded::fixed_prefix(tree, static_tree, extra, base, used)
            == encoded::fixed_prefix(tree, static_tree, extra, base, (used - 1) as nat)
                + tree[used as int - 1].a * encoded::fixed_width(static_tree, extra, base, (used - 1) as u32));
        assert(encoded::fixed_prefix(tree, static_tree, extra, base, used)
            == encoded::fixed_prefix(tree, static_tree, extra, base, (used - 1) as nat));
    }
}

pub(crate) proof fn weighted_code_frame(
    frequencies: Seq<Value>, before: Seq<Value>, after: Seq<Value>,
    extra: Seq<u8>, base: nat, used: nat,
)
    requires used <= 288, used <= frequencies.len(), used <= before.len(), used <= after.len(),
        used <= base || used - base <= extra.len(),
        forall|node: int| 0 <= node < used && #[trigger] frequencies[node].a > 0 ==>
            before[node].b == after[node].b,
    ensures encoded::fixed_prefix(frequencies, before, extra, base, used)
        == encoded::fixed_prefix(frequencies, after, extra, base, used),
    decreases used,
{
    if used > 0 {
        weighted_code_frame(frequencies, before, after, extra, base, (used - 1) as nat);
        let last = used as int - 1;
        if frequencies[last].a > 0 {
            assert(before[last].b == after[last].b);
        } else {
            assert(frequencies[last].a == 0);
        }
    }
}

pub(crate) proof fn padded_fixed(
    before: Seq<Value>, after: Seq<Value>, static_tree: Seq<Value>, extra: Seq<u8>, base: nat, elements: nat,
)
    requires 3 <= elements <= 288, elements <= before.len(), elements <= after.len(),
        static_tree.len() == 0 || elements <= static_tree.len(),
        elements <= base || elements - base <= extra.len(),
        static_tree.len() == 0 || encoded::zero_dummy_extra(extra, base),
        forall|node: int| 0 <= node < elements ==> #[trigger] after[node].a
            == preparation::frequency(before, selection::maximum(before, elements),
                padding::count(selection::selected(before, elements).len()), node),
    ensures encoded::fixed_prefix(after, static_tree, extra, base, elements)
        == encoded::fixed_prefix(before, static_tree, extra, base, elements)
            + padding::cost(static_tree, selection::selected(before, elements).len(),
                selection::maximum(before, elements)),
{
    reveal_with_fuel(preparation::frequency, 3);
    reveal_with_fuel(preparation::maximum, 3);
    let selected = selection::selected(before, elements);
    let maximum = selection::maximum(before, elements);
    if static_tree.len() == 0 {
    } else if selected.len() >= 2 {
        fixed_frequency_delta(before, after, static_tree, extra, base, elements, 0, 0);
    } else if selected.len() == 0 {
        heap_facts::selected_membership(before, elements, 0);
        heap_facts::selected_membership(before, elements, 1);
        assert(before[0].a == 0 && before[1].a == 0);
        let middle = Seq::new(before.len(), |node: int| Value {
            a: if node == 0 { 1u16 } else { before[node].a },
            b: before[node].b,
        });
        fixed_frequency_delta(before, middle, static_tree, extra, base, elements, 0, 1);
        assert forall|node: int| 0 <= node < elements implies
            #[trigger] after[node].a as int == middle[node].a as int
                + if node == 1 { 1int } else { 0int } by {}
        fixed_frequency_delta(middle, after, static_tree, extra, base, elements, 1, 1);
        assert(encoded::fixed_width(static_tree, extra, base, 0) == static_tree[0].b);
        assert(encoded::fixed_width(static_tree, extra, base, 1) == static_tree[1].b);
    } else {
        heap_facts::selected_maximum(before, elements);
        let chosen = preparation::chosen(maximum);
        assert(0 <= chosen < 3 && chosen != maximum);
        assert(selected =~= seq![maximum as u32]);
        assert(!selected.contains(chosen as u32));
        heap_facts::selected_membership(before, elements, chosen);
        assert(before[chosen].a == 0);
        assert forall|node: int| 0 <= node < elements implies
            #[trigger] after[node].a as int == before[node].a as int
                + if node == chosen { 1int } else { 0int } by {}
        fixed_frequency_delta(before, after, static_tree, extra, base, elements, chosen as u32, 1);
        assert(encoded::fixed_width(static_tree, extra, base, chosen as u32) == static_tree[chosen].b);
    }
}

pub(crate) proof fn normalize(
    original: Seq<Value>, first: Seq<Value>, finished: Seq<Value>, heap: Seq<u32>,
    start: nat, root: u32, limit: nat, max_code: nat, extra: Seq<u8>, base: nat,
)
    requires lengths::prefix(original, first, heap, start, heap.len(), root, limit),
        finished.len() == original.len(), max_code < original.len(),
        forall|node: int| 0 <= node < original.len() ==>
            #[trigger] finished[node].a == original[node].a,
        forall|index: int| start < index < heap.len() ==>
            #[trigger] heap[index] < original.len(),
        max_code < base || max_code - base < extra.len(),
    ensures sum::sum(heap.subrange(start as int + 1, heap.len() as int),
            cost::dynamic(original, root, limit, max_code, extra, base))
            + reassign::cost(finished, heap.subrange(start as int + 1, heap.len() as int), max_code)
        == reassign::cost(first, heap.subrange(start as int + 1, heap.len() as int), max_code)
            + sum::sum(heap.subrange(start as int + 1, heap.len() as int),
                encoded::weight(finished, max_code, extra, base)),
{
    let nodes = heap.subrange(start as int + 1, heap.len() as int);
    let dynamic = cost::dynamic(original, root, limit, max_code, extra, base);
    let first_cost = reassign::cost_weight(first, max_code);
    let last_cost = reassign::cost_weight(finished, max_code);
    let encoded_cost = encoded::weight(finished, max_code, extra, base);
    assert forall|index: int| 0 <= index < nodes.len() implies
        dynamic(#[trigger] nodes[index]) + last_cost(nodes[index])
            == first_cost(nodes[index]) + encoded_cost(nodes[index]) by {
        let node = nodes[index];
        assert(node == heap[start + 1 + index]);
        if node <= max_code {
            assert(first[node as int].b
                == lengths::clamp(lengths::distance(original, node, root), limit));
            let frequency = original[node as int].a as int;
            let old_bits = first[node as int].b as int;
            let new_bits = finished[node as int].b as int;
            let extra_bits = cost::extra(extra, base, node) as int;
            assert(first[node as int].a == frequency && finished[node as int].a == frequency);
            assert(frequency * (old_bits + extra_bits) + new_bits * frequency
                == old_bits * frequency + frequency * (new_bits + extra_bits))
                by(nonlinear_arith);
        }
    }
    weights::extensional(nodes, |node: u32| dynamic(node) + last_cost(node),
        |node: u32| first_cost(node) + encoded_cost(node));
    weights::linear(nodes, dynamic, last_cost);
    weights::linear(nodes, first_cost, encoded_cost);
}

pub(crate) proof fn mass_lower_bound(
    tree: Seq<Value>, nodes: Seq<u32>, max_code: nat, extra: Seq<u8>, base: nat,
)
    requires max_code < tree.len(), max_code < base || max_code - base < extra.len(),
        forall|index: int| 0 <= index < nodes.len() ==> #[trigger] nodes[index] < tree.len(),
        forall|index: int| 0 <= index < nodes.len() && #[trigger] nodes[index] <= max_code ==>
            tree[nodes[index] as int].b >= 1,
    ensures sum::sum(nodes, encoded::weight(tree, max_code, extra, base))
        >= sum::sum(nodes, encoded::mass(tree, max_code)),
{
    let mass = encoded::mass(tree, max_code);
    let weight = encoded::weight(tree, max_code, extra, base);
    assert forall|index: int| 0 <= index < nodes.len() implies
        mass(#[trigger] nodes[index]) <= weight(nodes[index]) by {
        let node = nodes[index];
        if node <= max_code {
            assert(tree[node as int].a as int
                <= tree[node as int].a * (tree[node as int].b as nat + cost::extra(extra, base, node)))
                by(nonlinear_arith)
                requires tree[node as int].a >= 0, tree[node as int].b >= 1,
                    cost::extra(extra, base, node) >= 0;
        }
    }
    weights::monotone(nodes, mass, weight);
}

pub(crate) proof fn mass_upper_bound(
    tree: Seq<Value>, nodes: Seq<u32>, max_code: nat, extra: Seq<u8>, base: nat,
)
    requires max_code < tree.len(), max_code < base || max_code - base < extra.len(),
        forall|index: int| 0 <= index && index + base <= max_code ==> #[trigger] extra[index] <= 13,
        forall|index: int| 0 <= index < nodes.len() ==> #[trigger] nodes[index] < tree.len(),
        forall|index: int| 0 <= index < nodes.len() && #[trigger] nodes[index] <= max_code ==>
            tree[nodes[index] as int].b <= 15,
    ensures sum::sum(nodes, encoded::weight(tree, max_code, extra, base))
        <= sum::sum(nodes, encoded::mass(tree, max_code)) * 28,
{
    let mass = encoded::mass(tree, max_code);
    let weight = encoded::weight(tree, max_code, extra, base);
    assert forall|index: int| 0 <= index < nodes.len() implies
        weight(#[trigger] nodes[index]) <= mass(nodes[index]) * 28 by {
        let node = nodes[index];
        if node <= max_code {
            assert(cost::extra(extra, base, node) <= 13);
            assert(tree[node as int].a * (tree[node as int].b as nat + cost::extra(extra, base, node))
                <= tree[node as int].a * 28)
                by(nonlinear_arith)
                requires tree[node as int].a >= 0, tree[node as int].b <= 15,
                    cost::extra(extra, base, node) <= 13;
        }
    }
    weights::monotone(nodes, weight, |node: u32| mass(node) * 28);
    weights::scale(nodes, mass, 28);
}

pub(crate) proof fn fixed_bounds(
    tree: Seq<Value>, static_tree: Seq<Value>, nodes: Seq<u32>, max_code: nat,
    extra: Seq<u8>, base: nat, minimum: u16,
)
    requires max_code < tree.len(), max_code < base || max_code - base < extra.len(),
        forall|index: int| 0 <= index && index + base <= max_code ==> #[trigger] extra[index] <= 13,
        forall|index: int| 0 <= index < nodes.len() ==> #[trigger] nodes[index] < tree.len(),
        static_tree.len() == 0 ==> minimum == 0,
        static_tree.len() > 0 ==> max_code < static_tree.len()
            && forall|node: int| 0 <= node <= max_code ==>
                minimum <= #[trigger] static_tree[node].b <= 15,
    ensures sum::sum(nodes, encoded::mass(tree, max_code)) * minimum
        <= sum::sum(nodes, cost::fixed(tree, static_tree, max_code, extra, base))
        <= sum::sum(nodes, encoded::mass(tree, max_code)) * 28,
{
    let mass = encoded::mass(tree, max_code);
    let weight = cost::fixed(tree, static_tree, max_code, extra, base);
    assert forall|index: int| 0 <= index < nodes.len() implies
        mass(#[trigger] nodes[index]) * minimum <= weight(nodes[index])
            && weight(nodes[index]) <= mass(nodes[index]) * 28 by {
        let node = nodes[index];
        if node <= max_code && static_tree.len() > 0 {
            assert(cost::extra(extra, base, node) <= 13);
            let frequency = tree[node as int].a as int;
            let bits = static_tree[node as int].b as int;
            let extras = cost::extra(extra, base, node) as int;
            assert(mass(node) == frequency);
            assert(weight(node) == frequency * (bits + extras));
            assert(frequency * minimum <= frequency * (bits + extras) <= frequency * 28)
                by(nonlinear_arith)
                requires frequency >= 0, minimum <= bits <= 15, 0 <= extras <= 13;
        } else {
            assert(weight(node) == 0);
            assert(mass(node) >= 0);
            assert(mass(node) * minimum == 0) by(nonlinear_arith)
                requires mass(node) == 0 || minimum == 0;
        }
    }
    weights::monotone(nodes, |node: u32| mass(node) * minimum, weight);
    weights::monotone(nodes, weight, |node: u32| mass(node) * 28);
    weights::scale(nodes, mass, minimum as int);
    weights::scale(nodes, mass, 28);
}

pub(crate) proof fn fixed_upper_bound(
    tree: Seq<Value>, static_tree: Seq<Value>, nodes: Seq<u32>, max_code: nat,
    extra: Seq<u8>, base: nat, maximum: u16,
)
    requires max_code < tree.len(),
        encoded::static_maximum(static_tree, extra, base, max_code + 1, maximum),
    ensures sum::sum(nodes, cost::fixed(tree, static_tree, max_code, extra, base))
        <= sum::sum(nodes, encoded::mass(tree, max_code)) * maximum,
{
    let mass = encoded::mass(tree, max_code);
    let weight = cost::fixed(tree, static_tree, max_code, extra, base);
    assert forall|index: int| 0 <= index < nodes.len() implies
        weight(#[trigger] nodes[index]) <= mass(nodes[index]) * maximum by {
        let node = nodes[index];
        if node <= max_code && static_tree.len() > 0 {
            let frequency = tree[node as int].a as int;
            let bits = static_tree[node as int].b as int;
            let extras = cost::extra(extra, base, node) as int;
            assert(bits + extras <= maximum);
            assert(frequency * (bits + extras) <= frequency * maximum)
                by(nonlinear_arith)
                requires frequency >= 0, bits + extras <= maximum;
        } else {
            assert(weight(node) == 0 && mass(node) >= 0);
            assert(0 <= mass(node) * maximum) by(nonlinear_arith)
                requires mass(node) >= 0, maximum >= 0;
        }
    }
    weights::monotone(nodes, weight, |node: u32| mass(node) * maximum);
    weights::scale(nodes, mass, maximum as int);
}

}
