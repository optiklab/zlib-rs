use crate::encoder_block_cost_specs as model;
use vstd::prelude::*;

verus! {

pub(crate) proof fn rounding(bits: nat)
    ensures bits + 3 <= 8 * model::rounded(bits) <= bits + 3 + 7,
{
}

pub(crate) proof fn capacity(bits: nat, slots: nat)
    requires model::record_budget(bits, slots),
    ensures model::rounded(bits) + 9 <= 4 * slots,
{
}

pub(crate) proof fn stored_capacity(bits: nat, slots: nat, best: nat, stored: nat, incoming: nat)
    requires model::record_budget(bits, slots),
        best <= model::rounded(bits), stored + 4 <= best, incoming <= 64,
    ensures stored + 4 + (incoming + 3 + 7) / 8 <= 4 * slots,
{
    capacity(bits, slots);
}

pub(crate) proof fn compressed_capacity(
    fixed_bits: nat, slots: nat, selected: nat, body: nat, incoming: nat,
)
    requires model::record_budget(fixed_bits, slots),
        selected <= model::rounded(fixed_bits), body + 3 <= 8 * selected, incoming <= 64,
    ensures model::framed_capacity(body, incoming, slots),
{
    capacity(fixed_bits, slots);
}

pub(crate) proof fn selected_body_bound(
    dynamic_bits: nat, fixed_bits: nat, selected: nat, body: nat,
)
    requires selected <= model::rounded(fixed_bits),
        selected != model::rounded(fixed_bits) ==> selected == model::rounded(dynamic_bits),
        body <= (if selected == model::rounded(fixed_bits) { fixed_bits } else { dynamic_bits }),
    ensures body + 3 <= 8 * selected,
{
    if selected == model::rounded(fixed_bits) {
        rounding(fixed_bits);
    } else {
        rounding(dynamic_bits);
    }
}

pub(crate) proof fn selection_capacity(optimal: nat, fixed: nat, selected: nat)
    requires selected <= fixed, selected != fixed ==> selected == optimal,
    ensures model::selected_capacity(optimal, fixed, selected),
{
    assert forall|dynamic_bits: nat, fixed_bits: nat, slots: nat, incoming: nat, body: nat|
        optimal == #[trigger] model::rounded(dynamic_bits)
            && fixed == #[trigger] model::rounded(fixed_bits)
            && #[trigger] model::record_budget(fixed_bits, slots)
            && incoming <= 64 && body <= (if selected == fixed { fixed_bits } else { dynamic_bits }) implies
        #[trigger] model::framed_capacity(body, incoming, slots) by {
        selected_body_bound(dynamic_bits, fixed_bits, selected, body);
        compressed_capacity(fixed_bits, slots, selected, body, incoming);
    }
}

}
