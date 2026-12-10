use crate::{encoder_length_cost_specs as cost, Value};
use vstd::prelude::*;

verus! {

// RFC 1951 section 3.2.5: each occurrence costs its code length plus extra bits.
// The tree still contains frequencies here, before canonical code assignment.
// DEFLATE, RFC 1951 sections 3.2.5 and 3.2.7: internal node cost multiplies frequency by assigned length plus extra bits.
pub(crate) open spec fn weight(
    tree: Seq<Value>, max_code: nat, extra: Seq<u8>, base: nat,
) -> spec_fn(u32) -> int {
    |node: u32| if node <= max_code {
        tree[node as int].a * (tree[node as int].b as nat + cost::extra(extra, base, node))
    } else { 0 }
}

// DEFLATE, RFC 1951 section 3.2.1: internal weight selects symbol frequencies and assigns zero to parent nodes.
pub(crate) open spec fn mass(tree: Seq<Value>, max_code: nat) -> spec_fn(u32) -> int {
    |node: u32| if node <= max_code { tree[node as int].a as int } else { 0 }
}

// DEFLATE, RFC 1951 sections 3.2.5 and 3.2.6: internal cost sums frequency-weighted fixed widths over a tree prefix.
pub(crate) open spec fn fixed_prefix(
    tree: Seq<Value>, static_tree: Seq<Value>, extra: Seq<u8>, base: nat, used: nat,
) -> int
    recommends used <= tree.len(), used <= 288,
        static_tree.len() == 0 || used <= static_tree.len(),
        used <= base || used - base <= extra.len(),
    decreases used,
{
    if used == 0 || static_tree.len() == 0 { 0 }
    else {
        fixed_prefix(tree, static_tree, extra, base, (used - 1) as nat)
            + tree[used as int - 1].a
                * (static_tree[used as int - 1].b as nat
                    + cost::extra(extra, base, (used - 1) as u32))
    }
}

// DEFLATE, RFC 1951 section 3.2.6: internal bound sets a minimum fixed code length, with zero for an absent table.
pub(crate) open spec fn static_minimum(tree: Seq<Value>, used: nat, minimum: u16) -> bool {
    if tree.len() == 0 { minimum == 0 }
    else {
        used <= tree.len() && forall|node: int| 0 <= node < used ==>
            #[trigger] tree[node].b >= minimum
    }
}

// DEFLATE, RFC 1951 sections 3.2.5 and 3.2.6: internal symbol width includes fixed code and extra bits, or zero without a table.
pub(crate) open spec fn fixed_width(
    static_tree: Seq<Value>, extra: Seq<u8>, base: nat, symbol: u32,
) -> int {
    if static_tree.len() == 0 { 0 }
    else { static_tree[symbol as int].b as int + cost::extra(extra, base, symbol) }
}

// DEFLATE, RFC 1951 sections 3.2.5 and 3.2.7: internal padding condition gives possible dummy symbols zero extra-bit cost.
pub(crate) open spec fn zero_dummy_extra(extra: Seq<u8>, base: nat) -> bool {
    (3 <= base || 3 - base <= extra.len())
        && forall|symbol: u32| symbol < 3 ==> #[trigger] cost::extra(extra, base, symbol) == 0
}

// DEFLATE, RFC 1951 sections 3.2.5 and 3.2.6: internal bound caps fixed code lengths plus extra-bit widths.
pub(crate) open spec fn static_maximum(
    tree: Seq<Value>, extra: Seq<u8>, base: nat, used: nat, maximum: u16,
) -> bool {
    tree.len() == 0 || (used <= tree.len()
        && (used <= base || used - base <= extra.len())
        && forall|symbol: int| 0 <= symbol < used ==>
            #[trigger] tree[symbol].b as nat
                + (if symbol >= base { extra[symbol - base] as nat } else { 0nat }) <= maximum)
}

}
