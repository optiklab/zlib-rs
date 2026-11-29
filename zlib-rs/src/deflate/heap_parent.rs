#[cfg(verus_keep_ghost)]
use crate::{encoder_heap_mass_proofs as lemmas, encoder_heap_mass_specs as model};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::Value;

#[cfg_attr(verus_keep_ghost, verus_spec(
    requires node < old(tree).len(), left < old(tree).len(), right < old(tree).len(),
        node < old(depths).len(), left < old(depths).len(), right < old(depths).len(),
        node != left, node != right, left != right, node <= 65535,
        old(tree)@[left as int].a as nat + old(tree)@[right as int].a as nat <= 65535,
        model::fibonacci(old(depths)@[left as int] as nat + 2) <= old(tree)@[left as int].a,
        model::fibonacci(old(depths)@[right as int] as nat + 2) <= old(tree)@[right as int].a,
        model::fibonacci(old(depths)@[left as int] as nat + 1) <= old(tree)@[right as int].a,
        model::fibonacci(old(depths)@[right as int] as nat + 1) <= old(tree)@[left as int].a,
    ensures final(tree).len() == old(tree).len(), final(depths).len() == old(depths).len(),
        final(tree)@[node as int].a as nat
            == old(tree)@[left as int].a as nat + old(tree)@[right as int].a as nat,
        final(depths)@[node as int] as nat
            == model::merged_depth(old(depths)@[left as int] as nat, old(depths)@[right as int] as nat),
        final(depths)@[node as int] <= 22,
        model::fibonacci(final(depths)@[node as int] as nat + 2) <= final(tree)@[node as int].a,
        final(tree)@[left as int].b == node, final(tree)@[right as int].b == node,
        forall|index: int| 0 <= index < old(tree).len() && index != node ==>
            #[trigger] final(tree)@[index].a == old(tree)@[index].a,
        forall|index: int| 0 <= index < old(tree).len() && index != left && index != right ==>
            #[trigger] final(tree)@[index].b == old(tree)@[index].b,
        forall|index: int| 0 <= index < old(depths).len() && index != node ==>
            #[trigger] final(depths)@[index] == old(depths)@[index],
))]
pub(super) fn create(
    tree: &mut [Value],
    depths: &mut [u8],
    node: usize,
    left: usize,
    right: usize,
) {
    #[cfg(verus_keep_ghost)]
    proof! {
        lemmas::merge_depth(tree@[left as int].a as nat, depths@[left as int] as nat,
            tree@[right as int].a as nat, depths@[right as int] as nat);
    }
    tree[node].a = tree[left].a + tree[right].a;
    depths[node] = Ord::max(depths[left], depths[right]) + 1;
    tree[left].b = node as u16;
    tree[right].b = node as u16;
}
