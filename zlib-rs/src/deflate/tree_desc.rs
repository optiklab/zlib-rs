#[cfg(verus_keep_ghost)]
use crate::{
    encoder_heap_initial_specs as initial, encoder_heap_padding_specs as padding,
    encoder_heap_specs as heap_model, encoder_length_encoded_cost_specs as encoded,
    encoder_match_word_specs as words, encoder_tree_specs as tree_model, huffman_specs as huffman,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::{static_tree_desc::StaticTreeDesc, tree_build, tree_heap::Heap, Value};

#[cfg_attr(verus_keep_ghost, verus_verify)]
#[derive(Clone)]
pub(crate) struct TreeDesc<const N: usize> {
    pub(super) dyn_tree: [Value; N],
    pub(super) max_code: usize,
    pub(super) stat_desc: &'static StaticTreeDesc,
}

#[cfg(test)]
impl<const N: usize> TreeDesc<N> {
    pub(super) const EMPTY: Self = Self::empty();
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl<const N: usize> TreeDesc<N> {
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == *self,
    ))]
    pub(super) fn copy_for_state(&self) -> Self {
        Self {
            dyn_tree: self.dyn_tree,
            max_code: self.max_code,
            stat_desc: self.stat_desc,
        }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result.max_code == 0,
            result.stat_desc.elems == 0, result.stat_desc.extra_base == 0,
            result.stat_desc.max_length == 0, result.stat_desc.static_tree.len() == 0,
            result.stat_desc.extra_bits.len() == 0,
            forall|node: int| 0 <= node < N ==> #[trigger] result.dyn_tree@[node].a == 0
                && result.dyn_tree@[node].b == 0,
    ))]
    pub(super) const fn empty() -> Self {
        Self {
            dyn_tree: [Value::new(0, 0); N],
            max_code: 0,
            stat_desc: &StaticTreeDesc::EMPTY,
        }
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(
    requires 3 <= old(desc).stat_desc.elems <= 286, 2 * old(desc).stat_desc.elems - 1 <= N,
        1 <= old(desc).stat_desc.max_length <= 15,
        old(desc).stat_desc.elems <= huffman::capacity(old(desc).stat_desc.max_length as nat),
        initial::frequency_sum(old(desc).dyn_tree@, old(desc).stat_desc.elems as nat)
            + padding::count(heap_model::selected(old(desc).dyn_tree@, old(desc).stat_desc.elems as nat).len()) <= 65535,
        old(desc).stat_desc.max_length != 15 ==> forall|node: int| 0 <= node < old(desc).stat_desc.elems ==>
            old(desc).stat_desc.max_length * #[trigger] old(desc).dyn_tree@[node].a <= u16::MAX,
        old(desc).stat_desc.elems <= old(desc).stat_desc.extra_base
            || old(desc).stat_desc.elems - old(desc).stat_desc.extra_base <= old(desc).stat_desc.extra_bits.len(),
        forall|index: int| 0 <= index && index + old(desc).stat_desc.extra_base < old(desc).stat_desc.elems ==>
            #[trigger] old(desc).stat_desc.extra_bits@[index] <= 13,
        old(desc).stat_desc.static_tree.len() == 0
            || (old(desc).stat_desc.elems <= old(desc).stat_desc.static_tree.len()
                && forall|node: int| 0 <= node < old(desc).stat_desc.elems ==>
                    #[trigger] old(desc).stat_desc.static_tree@[node].b <= 15),
        *old(optimal) >= padding::count(heap_model::selected(old(desc).dyn_tree@, old(desc).stat_desc.elems as nat).len()),
        *old(fixed) >= padding::cost(old(desc).stat_desc.static_tree@,
            heap_model::selected(old(desc).dyn_tree@, old(desc).stat_desc.elems as nat).len(),
            heap_model::maximum(old(desc).dyn_tree@, old(desc).stat_desc.elems as nat)),
        *old(optimal) as int + 572 * 1900515 <= usize::MAX,
        *old(fixed) as int + 572 * 1834980 <= usize::MAX,
    ensures final(desc).stat_desc == old(desc).stat_desc,
        final(desc).max_code < old(desc).stat_desc.elems,
        forall|node: int| final(desc).max_code < node < old(desc).stat_desc.elems ==>
            #[trigger] final(desc).dyn_tree@[node].b == 0,
        tree_model::assigned(final(desc).dyn_tree@, final(desc).dyn_tree@,
            old(desc).stat_desc.elems as nat, old(desc).stat_desc.elems as nat),
        forall|node: int| 0 <= node <= final(desc).max_code ==>
            #[trigger] final(desc).dyn_tree@[node].b <= old(desc).stat_desc.max_length,
        forall|node: int| 0 <= node < old(desc).stat_desc.elems && #[trigger] old(desc).dyn_tree@[node].a > 0 ==>
            node <= final(desc).max_code && 1 <= final(desc).dyn_tree@[node].b <= old(desc).stat_desc.max_length
                && words::node_ready(final(desc).dyn_tree@[node]),
        *old(optimal) + initial::frequency_sum(old(desc).dyn_tree@, old(desc).stat_desc.elems as nat) <= *final(optimal),
        encoded::zero_dummy_extra(old(desc).stat_desc.extra_bits@, old(desc).stat_desc.extra_base as nat) ==>
            *final(optimal) as int >= *old(optimal) as int
                + encoded::fixed_prefix(old(desc).dyn_tree@, final(desc).dyn_tree@,
                    old(desc).stat_desc.extra_bits@, old(desc).stat_desc.extra_base as nat,
                    old(desc).stat_desc.elems as nat),
        *final(optimal) <= *old(optimal) + 28 * (initial::frequency_sum(old(desc).dyn_tree@, old(desc).stat_desc.elems as nat)
            + padding::count(heap_model::selected(old(desc).dyn_tree@, old(desc).stat_desc.elems as nat).len())),
        *final(fixed) <= *old(fixed) + 28 * (initial::frequency_sum(old(desc).dyn_tree@, old(desc).stat_desc.elems as nat)
            + padding::count(heap_model::selected(old(desc).dyn_tree@, old(desc).stat_desc.elems as nat).len())),
        (old(desc).stat_desc.static_tree.len() == 0
            || encoded::zero_dummy_extra(old(desc).stat_desc.extra_bits@, old(desc).stat_desc.extra_base as nat)) ==>
            *final(fixed) as int == *old(fixed) as int
                + encoded::fixed_prefix(old(desc).dyn_tree@, old(desc).stat_desc.static_tree@,
                    old(desc).stat_desc.extra_bits@, old(desc).stat_desc.extra_base as nat, old(desc).stat_desc.elems as nat),
        forall|bound: u16| #[trigger] encoded::static_maximum(old(desc).stat_desc.static_tree@,
            old(desc).stat_desc.extra_bits@, old(desc).stat_desc.extra_base as nat, old(desc).stat_desc.elems as nat, bound) ==>
            *final(fixed) as int + padding::cost(old(desc).stat_desc.static_tree@,
                heap_model::selected(old(desc).dyn_tree@, old(desc).stat_desc.elems as nat).len(),
                heap_model::maximum(old(desc).dyn_tree@, old(desc).stat_desc.elems as nat))
                <= *old(fixed) as int + (initial::frequency_sum(old(desc).dyn_tree@, old(desc).stat_desc.elems as nat)
                    + padding::count(heap_model::selected(old(desc).dyn_tree@, old(desc).stat_desc.elems as nat).len())) * bound,
        forall|minimum: u16| #[trigger] encoded::static_minimum(old(desc).stat_desc.static_tree@, old(desc).stat_desc.elems as nat, minimum) ==>
            *final(fixed) as int + padding::cost(old(desc).stat_desc.static_tree@,
                heap_model::selected(old(desc).dyn_tree@, old(desc).stat_desc.elems as nat).len(),
                heap_model::maximum(old(desc).dyn_tree@, old(desc).stat_desc.elems as nat))
                >= *old(fixed) as int + (initial::frequency_sum(old(desc).dyn_tree@, old(desc).stat_desc.elems as nat)
                    + padding::count(heap_model::selected(old(desc).dyn_tree@, old(desc).stat_desc.elems as nat).len())) * minimum,
        tree_model::assigned(final(desc).dyn_tree@, final(desc).dyn_tree@,
            final(desc).max_code as nat + 1, final(desc).max_code as nat + 1),
        exists|counts: Seq<u16>| #[trigger] huffman::valid_histogram(
                tree_model::lengths(final(desc).dyn_tree@, final(desc).max_code as nat + 1), counts)
            && huffman::valid_histogram(
                tree_model::lengths(final(desc).dyn_tree@, old(desc).stat_desc.elems as nat), counts)
            && huffman::valid_prefix(counts, 15) && huffman::slots(counts, 15) == 0 && counts[0] == 0,
))]
pub(super) fn build<const N: usize>(
    desc: &mut TreeDesc<N>,
    optimal: &mut usize,
    fixed: &mut usize,
) {
    let tree = &mut desc.dyn_tree;
    let stree = desc.stat_desc.static_tree;
    let elements = desc.stat_desc.elems;

    let mut heap = Heap::new();
    // The pkzip format requires that at least one distance code exists,
    // and that at least one bit should be sent even if there is only one
    // possible code. So to avoid special checks later on we force at least
    // two codes of non zero frequency.
    let _counts = tree_build::build(
        tree,
        elements,
        &mut heap.heap,
        &mut heap.depth,
        &mut heap.heap_len,
        &mut heap.heap_max,
        &mut desc.max_code,
        desc.stat_desc.max_length,
        desc.stat_desc.extra_bits,
        desc.stat_desc.extra_base,
        stree,
        optimal,
        fixed,
    );
}
