use vstd::prelude::*;

verus! {

// RFC 1951 section 3.2.3: three header bits, rounded up to whole octets.
pub(crate) open spec fn rounded(bits: nat) -> nat {
    (bits + 3 + 7) / 8
}

pub(crate) open spec fn record_budget(bits: nat, slots: nat) -> bool {
    128 <= slots <= 32768 && bits <= 31 * slots + 8
}

pub(crate) open spec fn framed_capacity(body: nat, incoming: nat, slots: nat) -> bool {
    8 * ((incoming + 3 + body) / 64) <= (incoming + 3 + body + 7) / 8
        && (incoming + 3 + body + 7) / 8 + 1 <= 4 * slots
}

pub(crate) open spec fn selected_capacity(optimal: nat, fixed: nat, selected: nat) -> bool {
    forall|dynamic_bits: nat, fixed_bits: nat, slots: nat, incoming: nat, body: nat|
        optimal == #[trigger] rounded(dynamic_bits) && fixed == #[trigger] rounded(fixed_bits)
            && #[trigger] record_budget(fixed_bits, slots)
            && incoming <= 64 && body <= (if selected == fixed { fixed_bits } else { dynamic_bits }) ==>
        #[trigger] framed_capacity(body, incoming, slots)
}

}
