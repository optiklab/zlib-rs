use crate::{encoder_header_stream_specs as header, encoder_symbol_specs as records};
use vstd::prelude::*;

verus! {

// DEFLATE, RFC 1951 sections 3.2.5 and 3.2.7: internal bit cost includes the dynamic header, records, and end-of-block code.
// The three block header bits are excluded.
pub(crate) open spec fn cost(
    literal: Seq<crate::Value>, distance: Seq<crate::Value>, codes: Seq<crate::Value>,
    blcodes: nat, left: Seq<u16>, right: Seq<u16>, schedules: (Seq<int>, Seq<int>),
    tokens: Seq<(u16, u8)>,
) -> nat {
    header::cost(codes, blcodes, left, right, schedules)
        + literal[256].b as nat + records::dynamic_record_sum(literal, distance, tokens)
}

}
