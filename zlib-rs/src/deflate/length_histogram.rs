#[cfg(verus_keep_ghost)]
use crate::{encoder_length_balance_proofs as lemmas, encoder_length_balance_specs as model};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_spec(
    requires 1 <= bits <= 15, model::count(old(counts)@, 15) < 288,
    ensures final(counts)@[bits as int] == old(counts)@[bits as int] + 1,
        forall|index: int| 0 <= index < 16 && index != bits ==>
            #[trigger] final(counts)@[index] == old(counts)@[index],
        model::count(final(counts)@, 15) == model::count(old(counts)@, 15) + 1,
))]
pub(super) fn insert(counts: &mut [u16; 16], bits: u16) {
    #[cfg(verus_keep_ghost)]
    proof_decl! { let ghost before = counts@; }
    #[cfg(verus_keep_ghost)]
    proof! {
        lemmas::entry_bound(counts@, 15, bits as nat);
    }
    counts[usize::from(bits)] += 1;
    #[cfg(verus_keep_ghost)]
    proof! {
        lemmas::delta(before, counts@, 15, 15, bits as nat);
    }
}
