#[cfg(verus_keep_ghost)]
use crate::{
    encoder_heap_archive_specs as archive, encoder_heap_lengths_proofs as lemmas,
    encoder_heap_lengths_specs as model,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::Value;

#[cfg_attr(verus_keep_ghost, verus_spec(
    requires archive::finished(heap@, old(tree)@, _depths@, start as nat, heap@[start as int]),
        1 <= _maximum <= 15,
    ensures model::prefix(old(tree)@, final(tree)@, heap@, start as nat, start as nat + 1,
        heap@[start as int], _maximum as nat),
))]
pub(super) fn initialize(
    tree: &mut [Value],
    heap: &[u32],
    _depths: &[u8],
    start: usize,
    _maximum: u16,
) {
    #[cfg(verus_keep_ghost)]
    proof_decl! { let ghost before = tree@; }
    tree[heap[start] as usize].b = 0;
    #[cfg(verus_keep_ghost)]
    proof! {
        lemmas::initialize(before, tree@, heap@, _depths@, start as nat,
            heap@[start as int], _maximum as nat);
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires node < old(tree).len(),
        old(tree)@[node as int].b < old(tree).len(),
        old(tree)@[node as int].b != node,
        1 <= maximum <= 15,
        old(tree)@[old(tree)@[node as int].b as int].b <= maximum,
        0 <= *old(overflow) < i32::MAX,
    ensures 1 <= result <= maximum,
        result as nat == model::clamp(
            old(tree)@[old(tree)@[node as int].b as int].b as nat + 1, maximum as nat),
        *final(overflow) == *old(overflow)
            + if old(tree)@[old(tree)@[node as int].b as int].b == maximum { 1int } else { 0int },
        final(tree).len() == old(tree).len(),
        final(tree)@[node as int].b == result,
        forall|index: int| 0 <= index < old(tree).len() ==>
            #[trigger] final(tree)@[index].a == old(tree)@[index].a,
        forall|index: int| 0 <= index < old(tree).len() && index != node ==>
            #[trigger] final(tree)@[index].b == old(tree)@[index].b,
))]
pub(super) fn assign(tree: &mut [Value], node: usize, maximum: u16, overflow: &mut i32) -> u16 {
    let mut bits = tree[tree[node].b as usize].b + 1;
    if bits > maximum {
        bits = maximum;
        *overflow += 1;
    }
    tree[node].b = bits;
    bits
}
