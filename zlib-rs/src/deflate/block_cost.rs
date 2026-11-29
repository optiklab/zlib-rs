#[cfg(verus_keep_ghost)]
use crate::{encoder_block_cost_proofs as facts, encoder_block_cost_specs as model};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires bits as nat + 10 <= usize::MAX,
    ensures result as nat == model::rounded(bits as nat),
        bits as nat + 3 <= 8 * result <= bits as nat + 10,
        forall|slots: nat| #[trigger] model::record_budget(bits as nat, slots) ==>
            result as nat + 9 <= 4 * slots,
))]
pub(super) fn bytes(bits: usize) -> usize {
    let total = bits + 3 + 7;
    let result = total >> 3;
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(total >> 3 == total / 8) by(bit_vector);
        facts::rounding(bits as nat);
        assert forall|slots: nat| #[trigger] model::record_budget(bits as nat, slots)
            implies result as nat + 9 <= 4 * slots by {
            facts::capacity(bits as nat, slots);
        }
    }
    result
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result <= fixed,
        result == if fixed <= optimal || force_fixed { fixed } else { optimal },
        !force_fixed ==> result <= optimal,
        model::selected_capacity(optimal as nat, fixed as nat, result as nat),
))]
pub(super) fn best(optimal: usize, fixed: usize, force_fixed: bool) -> usize {
    let result = if fixed <= optimal || force_fixed {
        fixed
    } else {
        optimal
    };
    #[cfg(verus_keep_ghost)]
    proof! { facts::selection_capacity(optimal as nat, fixed as nat, result as nat); }
    result
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires stored as nat + 4 <= usize::MAX,
    ensures result == (stored as nat + 4 <= best && has_window),
))]
pub(super) fn stored_fits(stored: u32, best: usize, has_window: bool) -> bool {
    stored as usize + 4 <= best && has_window
}
