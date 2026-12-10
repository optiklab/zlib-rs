use vstd::prelude::*;

verus! {

// RFC 1951 section 3.2.3: three header bits, rounded up to whole octets.
// DEFLATE, RFC 1951 section 3.2.3: internal byte estimate includes the three block header bits.
pub(crate) open spec fn rounded(bits: nat) -> nat {
    (bits + 3 + 7) / 8
}

// DEFLATE, RFC 1951 sections 3.2.5 and 3.2.6: internal fixed-code budget and buffer limits, not format requirements.
pub(crate) open spec fn record_budget(bits: nat, slots: nat) -> bool {
    128 <= slots <= 32768 && bits <= 31 * slots + 8
}

// DEFLATE, RFC 1951 sections 3.1.1 and 3.2.3: internal output capacity bound includes buffered bits and block framing.
pub(crate) open spec fn framed_capacity(body: nat, incoming: nat, slots: nat) -> bool {
    8 * ((incoming + 3 + body) / 64) <= (incoming + 3 + body + 7) / 8
        && (incoming + 3 + body + 7) / 8 + 1 <= 4 * slots
}

// DEFLATE, RFC 1951 sections 3.2.3, 3.2.6, and 3.2.7: internal capacity condition for the selected block cost.
pub(crate) open spec fn selected_capacity(optimal: nat, fixed: nat, selected: nat) -> bool {
    forall|dynamic_bits: nat, fixed_bits: nat, slots: nat, incoming: nat, body: nat|
        optimal == #[trigger] rounded(dynamic_bits) && fixed == #[trigger] rounded(fixed_bits)
            && #[trigger] record_budget(fixed_bits, slots)
            && incoming <= 64 && body <= (if selected == fixed { fixed_bits } else { dynamic_bits }) ==>
        #[trigger] framed_capacity(body, incoming, slots)
}

}
