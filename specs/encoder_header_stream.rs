use crate::{
    encoder_header_prefix_specs as prefix, encoder_tree_cursor_specs as cursor,
    encoder_tree_run_specs as runs,
};
use vstd::prelude::*;

verus! {

// DEFLATE, RFC 1951 sections 3.2.2 and 3.2.7: combines header constraints with internal sentinels and a 30-distance-code limit.
pub(crate) open spec fn ready(
    literal: Seq<crate::Value>, distance: Seq<crate::Value>, codes: Seq<crate::Value>,
    lcodes: nat, dcodes: nat, blcodes: nat,
) -> bool {
    257 <= lcodes <= 286 && 1 <= dcodes <= 30 && 4 <= blcodes <= 19
        && lcodes < literal.len() && dcodes < distance.len()
        && literal[lcodes as int].b == u16::MAX && distance[dcodes as int].b == u16::MAX
        && (forall|node: int| 0 <= node < lcodes ==> #[trigger] literal[node].b <= 15)
        && (forall|node: int| 0 <= node < dcodes ==> #[trigger] distance[node].b <= 15)
        && prefix::short_lengths(codes) && prefix::canonical_codes(codes)
        && (forall|rank: nat| blcodes <= rank < 19 ==>
            #[trigger] codes[crate::dynamic_header_specs::wire_symbol(rank) as int].b == 0)
}

// DEFLATE, RFC 1951 sections 3.1.1 and 3.2.7: emits biased alphabet counts followed by code-length alphabet lengths.
pub(crate) open spec fn prefix_bits(
    codes: Seq<crate::Value>, lcodes: nat, dcodes: nat, blcodes: nat,
) -> Seq<bool> {
    prefix::prefix((lcodes - 257) as u64, (dcodes - 1) as u64,
        (blcodes - 4) as u64, codes, blcodes + 3)
}

// DEFLATE, RFC 1951 section 3.2.7: internal bit cost sums count fields, code-length fields, and encoded length runs.
pub(crate) open spec fn cost(
    codes: Seq<crate::Value>, blcodes: nat, left: Seq<u16>, right: Seq<u16>,
    schedules: (Seq<int>, Seq<int>),
) -> nat {
    14 + 3 * blcodes + runs::coded_tokens_cost(codes, cursor::pair_tokens(left, right, schedules))
}

// DEFLATE, RFC 1951 sections 3.1.1, 3.2.2, and 3.2.7: joins the dynamic header prefix and canonical length-run codes.
pub(crate) open spec fn wire_bits(
    codes: Seq<crate::Value>, lcodes: nat, dcodes: nat, blcodes: nat,
    left: Seq<u16>, right: Seq<u16>, schedules: (Seq<int>, Seq<int>),
) -> Seq<bool> {
    prefix_bits(codes, lcodes, dcodes, blcodes)
        + runs::canonical_tokens_bits(runs::lengths(codes, 19), cursor::pair_tokens(left, right, schedules))
}

}
