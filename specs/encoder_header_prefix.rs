use crate::{bit_specs as bits, dynamic_header_specs as header};
use vstd::prelude::*;

verus! {

pub(crate) open spec fn short_lengths(tree: Seq<crate::Value>) -> bool {
    tree.len() >= 19 && forall|index: int| 0 <= index < 19 ==> #[trigger] tree[index].b <= 7
}

pub(crate) open spec fn canonical_codes(tree: Seq<crate::Value>) -> bool {
    tree.len() >= 19 && crate::encoder_tree_specs::assigned(tree, tree, 19, 19)
        && exists|counts: Seq<u16>| #[trigger] crate::huffman_specs::valid_histogram(
            crate::encoder_tree_specs::lengths(tree, 19), counts)
            && crate::huffman_specs::valid_prefix(counts, 15)
}

pub(crate) open spec fn length_fields(tree: Seq<crate::Value>, used: nat) -> Seq<bool>
    recommends short_lengths(tree), used <= 19,
    decreases used,
{
    if used == 0 { Seq::empty() }
    else { length_fields(tree, (used - 1) as nat)
        + bits::buffered_bits(tree[header::wire_symbol((used - 1) as nat) as int].b as u64, 3) }
}

pub(crate) open spec fn size(fields: nat) -> nat {
    if fields < 3 { 5 * fields } else { 14 + 3 * ((fields - 3) as nat) }
}

pub(crate) open spec fn prefix(
    literal: u64, distance: u64, code_length: u64, tree: Seq<crate::Value>, fields: nat,
) -> Seq<bool>
    recommends short_lengths(tree), fields <= 22,
{
    if fields == 0 { Seq::empty() }
    else if fields == 1 { bits::buffered_bits(literal, 5) }
    else if fields == 2 { bits::buffered_bits(literal, 5) + bits::buffered_bits(distance, 5) }
    else { bits::buffered_bits(literal, 5) + bits::buffered_bits(distance, 5)
        + bits::buffered_bits(code_length, 4) + length_fields(tree, (fields - 3) as nat) }
}

}
