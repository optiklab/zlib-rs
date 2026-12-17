use crate::{encoder_heap_archive_specs as model, Value};
use vstd::prelude::*;

verus! {

// RFC mapping: DEFLATE (RFC 1951), section 3.2.1 (Huffman coding).
// Internal heap model: places two selected nodes between active and retired nodes. The RFC does not
// prescribe this layout.
pub(crate) open spec fn with_pair(active: Seq<u32>, retired: Seq<u32>, left: u32, right: u32) -> Seq<u32> {
    active + seq![right, left] + retired
}

pub(crate) proof fn retired_disjoint(active: Seq<u32>, retired: Seq<u32>, value: u32)
    requires (active + retired).no_duplicates(), retired.contains(value),
    ensures !active.contains(value),
{
    if active.contains(value) {
        let left = choose|index: int| 0 <= index < active.len() && #[trigger] active[index] == value;
        let right = choose|index: int| 0 <= index < retired.len() && #[trigger] retired[index] == value;
        assert((active + retired)[left] == value);
        assert((active + retired)[active.len() as int + right] == value);
    }
}

pub(crate) proof fn active_disjoint(
    heap: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, used: nat, end: nat, next: nat, value: u32,
)
    requires model::ready(heap, tree, depths, used, end, next),
        heap.subrange(1, used as int + 1).contains(value),
    ensures !heap.subrange(end as int, heap.len() as int).contains(value),
{
    let active = heap.subrange(1, used as int + 1);
    let retired = heap.subrange(end as int, heap.len() as int);
    if retired.contains(value) {
        retired_disjoint(active, retired, value);
    }
}

pub(crate) proof fn member_after_merge(
    before: Seq<u32>, after: Seq<u32>, left: u32, right: u32, parent: u32, value: u32,
)
    requires after.to_multiset() == before.to_multiset().remove(left).remove(right).insert(parent),
        before.contains(value), value != left, value != right,
    ensures after.contains(value),
{
    broadcast use vstd::multiset::group_multiset_axioms;
    vstd::seq_lib::to_multiset_contains(before, value);
    vstd::seq_lib::to_multiset_contains(after, value);
}

pub(crate) proof fn inventory_step(
    active: Seq<u32>, retired: Seq<u32>, after: Seq<u32>, left: u32, right: u32, parent: u32,
)
    requires (active + retired).no_duplicates(), active.contains(left), active.contains(right),
        left != right,
        forall|index: int| 0 <= index < (active + retired).len() ==>
            #[trigger] (active + retired)[index] < parent,
        after.to_multiset() == active.to_multiset().remove(left).remove(right).insert(parent),
    ensures (after + seq![right, left] + retired).to_multiset()
            == (active + retired).to_multiset().insert(parent),
        (after + seq![right, left] + retired).no_duplicates(),
        forall|index: int| 0 <= index < with_pair(after, retired, left, right).len() ==>
            #[trigger] with_pair(after, retired, left, right)[index] <= parent,
{
    broadcast use vstd::multiset::group_multiset_axioms;
    let before = active + retired;
    let result = after + seq![right, left] + retired;
    vstd::seq_lib::to_multiset_contains(active, left);
    vstd::seq_lib::to_multiset_contains(active, right);
    vstd::seq_lib::lemma_multiset_commutative(active, retired);
    vstd::seq_lib::lemma_multiset_commutative(after, seq![right, left]);
    vstd::seq_lib::lemma_multiset_commutative(after + seq![right, left], retired);
    vstd::seq_lib::to_multiset_build(Seq::<u32>::empty(), right);
    vstd::seq_lib::to_multiset_build(seq![right], left);
    assert(Seq::<u32>::empty().push(right) =~= seq![right]);
    vstd::seq_lib::to_multiset_len(Seq::<u32>::empty());
    assert(seq![right].push(left) =~= seq![right, left]);
    vstd::assert_multisets_equal!(result.to_multiset(), before.to_multiset().insert(parent));
    before.lemma_multiset_has_no_duplicates();
    assert(!before.contains(parent));
    vstd::seq_lib::to_multiset_contains(before, parent);
    result.lemma_multiset_has_no_duplicates_conv();
    assert forall|index: int| 0 <= index < result.len() implies #[trigger] result[index] <= parent by {
        if result[index] != parent {
            assert(result.contains(result[index]));
            vstd::seq_lib::to_multiset_contains(result, result[index]);
            vstd::seq_lib::to_multiset_contains(before, result[index]);
            let source = choose|source: int| 0 <= source < before.len()
                && #[trigger] before[source] == result[index];
            assert(before[source] < parent);
        }
    }
}

pub(crate) proof fn initialize(
    heap: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, used: nat, next: nat,
)
    requires 1 <= used < heap.len(), next <= tree.len(), next <= depths.len(),
        heap.subrange(1, used as int + 1).no_duplicates(),
        forall|index: int| 1 <= index <= used ==> #[trigger] heap[index] < next,
    ensures model::ready(heap, tree, depths, used, heap.len(), next),
{
    assert(model::inventory(heap, used, heap.len()) =~= heap.subrange(1, used as int + 1));
    assert forall|index: int| 0 <= index < model::inventory(heap, used, heap.len()).len() implies
        #[trigger] model::inventory(heap, used, heap.len())[index] < next by {
        assert(model::inventory(heap, used, heap.len())[index] == heap[index + 1]);
    }
}

pub(crate) proof fn merge(
    before: Seq<u32>, after: Seq<u32>, tree: Seq<Value>, new_tree: Seq<Value>,
    depths: Seq<u8>, new_depths: Seq<u8>, used: nat, end: nat, parent: u32,
)
    requires model::ready(before, tree, depths, used, end, parent as nat),
        used >= 2, 2 * used <= end, parent < tree.len(), parent < depths.len(),
        after.len() == before.len(), new_tree.len() == tree.len(), new_depths.len() == depths.len(),
        after[end as int - 1] == before[1],
        after[end as int - 2] != before[1], after[end as int - 2] < parent,
        before.subrange(1, used as int + 1).contains(after[end as int - 2]),
        after.subrange(1, used as int).contains(parent),
        after.subrange(1, used as int).to_multiset()
            == before.subrange(1, used as int + 1).to_multiset()
                .remove(before[1]).remove(after[end as int - 2]).insert(parent),
        forall|index: int| end <= index < before.len() ==> #[trigger] after[index] == before[index],
        new_tree[before[1] as int].b == parent,
        new_tree[after[end as int - 2] as int].b == parent,
        forall|index: int| 0 <= index < tree.len()
            && index != before[1] && index != after[end as int - 2] ==>
            #[trigger] new_tree[index].b == tree[index].b,
        forall|index: int| 0 <= index < depths.len() && index != parent ==>
            #[trigger] new_depths[index] == depths[index],
        new_depths[parent as int] > depths[before[1] as int],
        new_depths[parent as int] > depths[after[end as int - 2] as int],
    ensures model::ready(after, new_tree, new_depths, (used - 1) as nat, (end - 2) as nat, parent as nat + 1),
        model::inventory(after, (used - 1) as nat, (end - 2) as nat).to_multiset()
            == model::inventory(before, used, end).to_multiset().insert(parent),
{
    let active = before.subrange(1, used as int + 1);
    let retired = before.subrange(end as int, before.len() as int);
    let next = after.subrange(1, used as int);
    let left = before[1];
    let right = after[end as int - 2];
    assert(active[0] == left);
    assert(active.contains(left));
    assert(model::inventory(before, used, end)[0] == left);
    inventory_step(active, retired, next, left, right, parent);
    assert(after.subrange(end as int - 2, after.len() as int) =~= seq![right, left] + retired);
    assert(model::inventory(after, (used - 1) as nat, (end - 2) as nat)
        =~= with_pair(next, retired, left, right));
    assert forall|index: int| #![trigger new_tree[after[index] as int].b]
        end - 2 <= index < after.len() implies {
            let child = after[index];
            let dad = new_tree[child as int].b as u32;
            child < dad < parent as nat + 1
                && new_depths[child as int] < new_depths[dad as int]
                && (next.contains(dad) || after.subrange(end as int - 2, index).contains(dad))
        } by {
        let child = after[index];
        let dad = new_tree[child as int].b as u32;
        if index < end {
            assert(child == left || child == right);
            assert(dad == parent);
            assert(next.contains(dad));
        } else {
            assert(retired[index - end] == child);
            assert(retired.contains(child));
            retired_disjoint(active, retired, child);
            assert(child != left && child != right);
            assert(dad == tree[before[index] as int].b as u32);
            assert(child < dad < parent);
            assert(depths[child as int] < depths[dad as int]);
            if active.contains(dad) {
                if dad == left {
                    assert(after.subrange(end as int - 2, index)[1] == dad);
                } else if dad == right {
                    assert(after.subrange(end as int - 2, index)[0] == dad);
                } else {
                    member_after_merge(active, next, left, right, parent, dad);
                }
            } else {
                let earlier = before.subrange(end as int, index);
                assert(earlier.contains(dad));
                let source = choose|source: int| 0 <= source < earlier.len()
                    && #[trigger] earlier[source] == dad;
                assert(after.subrange(end as int - 2, index)[source + 2] == dad);
            }
        }
    }
}

pub(crate) proof fn finish(
    before: Seq<u32>, after: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, end: nat, next: nat,
)
    requires model::ready(before, tree, depths, 1, end, next),
        before[1] as nat + 1 == next,
        after == before.update(end as int - 1, before[1]),
    ensures model::finished(after, tree, depths, (end - 1) as nat, before[1]),
{
    assert(before.subrange(1, 2) =~= seq![before[1]]);
    assert(after.subrange(end as int - 1, after.len() as int)
        =~= model::inventory(before, 1, end));
    assert forall|index: int| end - 1 <= index < after.len() implies #[trigger] after[index] <= before[1] by {
        assert(model::inventory(before, 1, end)[index - end + 1] == after[index]);
    }
    assert forall|index: int| #![trigger tree[after[index] as int].b]
        end <= index < after.len() implies {
            let child = after[index];
            let parent = tree[child as int].b as u32;
            child < parent <= before[1]
                && depths[child as int] < depths[parent as int]
                && after.subrange(end as int - 1, index).contains(parent)
        } by {
        let parent = tree[after[index] as int].b as u32;
        assert(after[index] == before[index]);
        if before.subrange(1, 2).contains(parent) {
            assert(parent == before[1]);
            assert(after.subrange(end as int - 1, index)[0] == parent);
        } else {
            let earlier = before.subrange(end as int, index);
            assert(earlier.contains(parent));
            let source = choose|source: int| 0 <= source < earlier.len()
                && #[trigger] earlier[source] == parent;
            assert(after.subrange(end as int - 1, index)[source + 1] == parent);
        }
    }
}

pub(crate) proof fn path_to_root(
    heap: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, start: nat, root: u32, position: int,
) -> (nodes: Seq<u32>)
    requires model::finished(heap, tree, depths, start, root), start <= position < heap.len(),
    ensures model::path(tree, nodes, heap[position], root),
        nodes.len() - 1 <= depths[root as int] - depths[heap[position] as int],
    decreases position - start,
{
    let child = heap[position];
    if position == start {
        seq![root]
    } else {
        let parent = tree[child as int].b as u32;
        let earlier = heap.subrange(start as int, position);
        assert(earlier.contains(parent));
        let source = choose|index: int| 0 <= index < earlier.len()
            && #[trigger] earlier[index] == parent;
        assert(heap[start as int + source] == parent);
        let suffix = path_to_root(heap, tree, depths, start, root, start as int + source);
        let nodes = seq![child] + suffix;
        assert forall|index: int| 0 <= index < nodes.len() implies #[trigger] nodes[index] < tree.len() by {
            if index > 0 {
                assert(nodes[index] == suffix[index - 1]);
            }
        }
        assert forall|index: int| 0 <= index && index + 1 < nodes.len() implies
            #[trigger] model::edge(tree, nodes, index) by {
            if index == 0 {
                assert(nodes[0] == child);
                assert(nodes[1] == parent);
                assert(child < parent);
            } else {
                assert(nodes[index] == suffix[index - 1]);
                assert(nodes[index + 1] == suffix[index]);
                assert(model::edge(tree, suffix, index - 1));
            }
        }
        nodes
    }
}

pub(crate) proof fn count_concat(left: Seq<u32>, right: Seq<u32>, tree: Seq<Value>, parent: u32)
    ensures model::child_count(left + right, tree, parent)
        == model::child_count(left, tree, parent) + model::child_count(right, tree, parent),
    decreases right.len(),
{
    if right.len() == 0 {
        assert(left + right =~= left);
    } else {
        assert((left + right).drop_last() =~= left + right.drop_last());
        count_concat(left, right.drop_last(), tree, parent);
    }
}

pub(crate) proof fn count_frame(nodes: Seq<u32>, tree: Seq<Value>, after: Seq<Value>, parent: u32)
    requires forall|index: int| 0 <= index < nodes.len() ==> #[trigger] nodes[index] < tree.len()
        && nodes[index] < after.len() && tree[nodes[index] as int].b == after[nodes[index] as int].b,
    ensures model::child_count(nodes, tree, parent) == model::child_count(nodes, after, parent),
    decreases nodes.len(),
{
    if nodes.len() > 0 {
        count_frame(nodes.drop_last(), tree, after, parent);
        assert(tree[nodes.last() as int].b == after[nodes.last() as int].b);
    }
}

pub(crate) proof fn count_zero(nodes: Seq<u32>, tree: Seq<Value>, parent: u32)
    requires forall|index: int| 0 <= index < nodes.len() ==> #[trigger] nodes[index] < tree.len()
        && tree[nodes[index] as int].b as u32 != parent,
    ensures model::child_count(nodes, tree, parent) == 0,
    decreases nodes.len(),
{
    if nodes.len() > 0 {
        count_zero(nodes.drop_last(), tree, parent);
        assert(tree[nodes.last() as int].b as u32 != parent);
    }
}

pub(crate) proof fn binary_merge(
    retired: Seq<u32>, tree: Seq<Value>, after: Seq<Value>, first: nat, parent: u32, left: u32, right: u32,
)
    requires model::binary(retired, tree, first, parent as nat), parent < 65536,
        tree.len() == after.len(), left < tree.len(), right < tree.len(),
        !retired.contains(left), !retired.contains(right), left != right,
        after[left as int].b == parent, after[right as int].b == parent,
        forall|index: int| 0 <= index < tree.len() && index != left && index != right ==>
            #[trigger] after[index].b == tree[index].b,
    ensures model::binary(seq![right, left] + retired, after, first, parent as nat + 1),
{
    let result = seq![right, left] + retired;
    assert forall|index: int| 0 <= index < retired.len() implies #[trigger] retired[index] < tree.len()
        && retired[index] < after.len() && tree[retired[index] as int].b == after[retired[index] as int].b by {
        assert(retired.contains(retired[index]));
        assert(retired[index] != left && retired[index] != right);
    }
    assert forall|index: int| 0 <= index < result.len() implies #[trigger] result[index] < after.len()
        && first <= after[result[index] as int].b < parent as nat + 1 by {
        if index >= 2 {
            assert(result[index] == retired[index - 2]);
        }
    }
    assert forall|wanted: u32| first <= wanted < parent as nat + 1 implies
        #[trigger] model::child_count(result, after, wanted) == 2 by {
        count_concat(seq![right, left], retired, after, wanted);
        count_frame(retired, tree, after, wanted);
        reveal_with_fuel(model::child_count, 3);
        assert(seq![right, left].drop_last() =~= seq![right]);
        if wanted == parent {
            count_zero(retired, tree, parent);
        } else {
            assert(model::child_count(retired, tree, wanted) == 2);
        }
    }
}

pub(crate) proof fn children(nodes: Seq<u32>, tree: Seq<Value>, parent: u32) -> (indices: Seq<int>)
    requires forall|index: int| 0 <= index < nodes.len() ==> #[trigger] nodes[index] < tree.len(),
    ensures indices.len() == model::child_count(nodes, tree, parent), indices.no_duplicates(),
        forall|index: int| 0 <= index < indices.len() ==> 0 <= #[trigger] indices[index] < nodes.len()
            && tree[nodes[indices[index]] as int].b as u32 == parent,
        forall|index: int| 0 <= index < nodes.len() && tree[#[trigger] nodes[index] as int].b as u32 == parent
            ==> indices.contains(index),
    decreases nodes.len(),
{
    if nodes.len() == 0 {
        Seq::empty()
    } else {
        let prefix = children(nodes.drop_last(), tree, parent);
        let last = nodes.len() as int - 1;
        if tree[nodes.last() as int].b as u32 == parent {
            let result = prefix.push(last);
            assert(!prefix.contains(last));
            assert forall|index: int| 0 <= index < result.len() implies
                0 <= #[trigger] result[index] < nodes.len()
                && tree[nodes[result[index]] as int].b as u32 == parent by {
                if index < prefix.len() {
                    assert(nodes[prefix[index]] == nodes.drop_last()[prefix[index]]);
                }
            }
            assert forall|index: int| 0 <= index < nodes.len()
                && tree[#[trigger] nodes[index] as int].b as u32 == parent implies result.contains(index) by {
                if index < last {
                    assert(nodes.drop_last()[index] == nodes[index]);
                    assert(prefix.contains(index));
                    let position = choose|position: int| 0 <= position < prefix.len()
                        && #[trigger] prefix[position] == index;
                    assert(result[position] == index);
                } else {
                    assert(result[prefix.len() as int] == index);
                }
            }
            result
        } else {
            assert forall|index: int| 0 <= index < nodes.len()
                && tree[#[trigger] nodes[index] as int].b as u32 == parent implies prefix.contains(index) by {
                assert(index < last);
                assert(nodes.drop_last()[index] == nodes[index]);
            }
            prefix
        }
    }
}

pub(crate) proof fn binary_children(
    nodes: Seq<u32>, tree: Seq<Value>, first: nat, next: nat, parent: u32,
) -> (pair: (u32, u32))
    requires model::binary(nodes, tree, first, next), nodes.no_duplicates(), first <= parent < next,
    ensures pair.0 != pair.1, nodes.contains(pair.0), nodes.contains(pair.1),
        pair.0 < tree.len(), pair.1 < tree.len(),
        tree[pair.0 as int].b == parent, tree[pair.1 as int].b == parent,
        forall|index: int| 0 <= index < nodes.len() && tree[#[trigger] nodes[index] as int].b as u32 == parent
            ==> nodes[index] == pair.0 || nodes[index] == pair.1,
{
    let indices = children(nodes, tree, parent);
    assert(indices.len() == 2);
    assert(indices[0] != indices[1]);
    let left = nodes[indices[0]];
    let right = nodes[indices[1]];
    assert forall|index: int| 0 <= index < nodes.len()
        && tree[#[trigger] nodes[index] as int].b as u32 == parent implies
        nodes[index] == left || nodes[index] == right by {
        assert(indices.contains(index));
        assert(index == indices[0] || index == indices[1]);
    }
    (left, right)
}

}
