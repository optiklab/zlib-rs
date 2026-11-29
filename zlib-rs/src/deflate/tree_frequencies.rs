#[cfg(verus_keep_ghost)]
use crate::{encoder_heap_initial_proofs as lemmas, encoder_heap_initial_specs as frequency};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::Value;

#[cfg_attr(verus_keep_ghost, verus_spec(
    requires used <= old(tree).len(), used <= 288,
    ensures final(tree).len() == old(tree).len(),
        frequency::frequency_sum(final(tree)@, used as nat) == 0,
        forall|node: int| 0 <= node < used ==> #[trigger] final(tree)@[node].a == 0,
        forall|node: int| used <= node < old(tree).len() ==> #[trigger] final(tree)@[node].a == old(tree)@[node].a,
        forall|node: int| 0 <= node < old(tree).len() ==> #[trigger] final(tree)@[node].b == old(tree)@[node].b,
))]
pub(super) fn reset(tree: &mut [Value], used: usize) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost original = tree@;
    }
    let mut node = 0;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant node <= used <= tree.len(), used <= 288, tree.len() == original.len(),
            frequency::frequency_sum(tree@, node as nat) == 0,
            forall|index: int| 0 <= index < node ==> #[trigger] tree@[index].a == 0,
            forall|index: int| node <= index < original.len() ==> #[trigger] tree@[index].a == original[index].a,
            forall|index: int| 0 <= index < original.len() ==> #[trigger] tree@[index].b == original[index].b,
        decreases used - node,
    ))]
    while node < used {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost before = tree@;
        }
        tree[node].a = 0;
        #[cfg(verus_keep_ghost)]
        proof! {
            lemmas::frequency_frame(before, tree@, node as nat);
            assert(frequency::frequency_sum(tree@, node as nat + 1) == 0);
        }
        node += 1;
    }
}
