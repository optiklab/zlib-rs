use crate::{bit_specs as bits, encoder_match_specs as mapping, huffman_specs as h, Value};
use vstd::prelude::*;

verus! {

// DEFLATE, RFC 1951 sections 3.2.5 and 3.2.6: counts fixed length-code bits plus length extra bits.
pub(crate) open spec fn fixed_length_size(offset: u8) -> nat {
    let code = mapping::length_code(offset as int);
    crate::fixed_tree_specs::literal_length((code + 257) as int) as nat + h::length_extra(code + 257)
}

// DEFLATE, RFC 1951 sections 3.2.5 and 3.2.6: counts the five fixed distance-code bits plus extra bits.
pub(crate) open spec fn fixed_distance_size(value: u16) -> nat
    recommends 1 <= value <= 32768,
{
    5 + h::distance_extra(mapping::distance_code(value as int))
}

// DEFLATE, RFC 1951 sections 3.2.5 and 3.2.6: sums fixed length and distance widths for one match.
pub(crate) open spec fn fixed_match_size(offset: u8, value: u16) -> nat
    recommends 1 <= value <= 32768,
{
    fixed_length_size(offset) + fixed_distance_size(value)
}

// DEFLATE, RFC 1951 sections 3.1.1 and 3.2.2: internal stored code uses one to fifteen bits with no higher set bits.
pub(crate) open spec fn node_ready(node: Value) -> bool {
    1 <= node.b <= 15 && bits::cached_suffix(node.a as u64, node.b as u8, Seq::empty())
}

// DEFLATE, RFC 1951 section 3.2.5: counts a literal code or both match codes and their extra bits.
pub(crate) open spec fn record_size(
    literal: Seq<Value>, distance: Seq<Value>, offset: u8, value: u16,
) -> nat
    recommends literal.len() >= 286, distance.len() >= 30, value <= 32768,
{
    if value == 0 { literal[offset as int].b as nat }
    else {
        let length_code = mapping::length_code(offset as int);
        let distance_code = mapping::distance_code(value as int);
        literal[(length_code + 257) as int].b as nat + h::length_extra(length_code + 257)
            + distance[distance_code as int].b as nat + h::distance_extra(distance_code)
    }
}

// DEFLATE, RFC 1951 sections 3.2.2 and 3.2.5: internal record readiness bounds distance and requires usable stored codes.
pub(crate) open spec fn record_ready(
    literal: Seq<Value>, distance: Seq<Value>, offset: u8, value: u16,
) -> bool {
    literal.len() >= 286 && distance.len() >= 30 && value <= 32768
        && if value == 0 { node_ready(literal[offset as int]) }
        else {
            (forall|code: nat| #[trigger] mapping::length_cell(offset as int, code)
                ==> node_ready(literal[(code + 257) as int]))
            && (forall|code: nat| #[trigger] mapping::distance_value(value as int, code)
                ==> node_ready(distance[code as int]))
        }
}

// DEFLATE, RFC 1951 sections 3.1.1 and 3.2.5: internal packed word holds a length code followed by its low-bit-first extra bits.
pub(crate) open spec fn length_fields(tree: Seq<Value>, offset: u8, word: u64, width: nat) -> bool {
    1 <= width <= 20 && bits::cached_suffix(word, width as u8, Seq::empty())
        && exists|code: nat| #[trigger] mapping::length_cell(offset as int, code)
            && code + 257 < tree.len() && node_ready(tree[(code + 257) as int])
            && width == tree[(code + 257) as int].b + h::length_extra(code + 257)
            && bits::buffered_bits(word, width as u8).take(tree[(code + 257) as int].b as int)
                == bits::buffered_bits(tree[(code + 257) as int].a as u64,
                    tree[(code + 257) as int].b as u8)
            && h::length_base(code + 257)
                + bits::low_first_value(bits::buffered_bits(word, width as u8)
                    .skip(tree[(code + 257) as int].b as int))
                == offset as int + 3
}

// DEFLATE, RFC 1951 sections 3.1.1 and 3.2.5: internal packed word holds a distance code followed by its low-bit-first extra bits.
pub(crate) open spec fn distance_fields(tree: Seq<Value>, distance: u16, word: u64, width: nat) -> bool {
    1 <= width <= 28 && bits::cached_suffix(word, width as u8, Seq::empty())
        && exists|code: nat| #[trigger] mapping::distance_value(distance as int, code)
            && code < tree.len() && node_ready(tree[code as int])
            && width == tree[code as int].b + h::distance_extra(code)
            && bits::buffered_bits(word, width as u8).take(tree[code as int].b as int)
                == bits::buffered_bits(tree[code as int].a as u64, tree[code as int].b as u8)
            && h::distance_base(code)
                + bits::low_first_value(bits::buffered_bits(word, width as u8)
                    .skip(tree[code as int].b as int)) == distance
}

// DEFLATE, RFC 1951 sections 3.1.1 and 3.2.5: concatenates packed length and distance fields in that order.
pub(crate) open spec fn match_parts(
    literal: Seq<Value>, distance: Seq<Value>, offset: u8, value: u16, word: u64, width: nat,
    left: u64, left_width: nat, right: u64, right_width: nat,
) -> bool {
    length_fields(literal, offset, left, left_width)
        && distance_fields(distance, value, right, right_width)
        && width == left_width + right_width
        && bits::buffered_bits(word, width as u8)
            == bits::buffered_bits(left, left_width as u8)
                + bits::buffered_bits(right, right_width as u8)
}

// DEFLATE, RFC 1951 sections 3.1.1 and 3.2.5: internal match word contains both fields within 48 bits and clears higher bits.
pub(crate) open spec fn match_fields(
    literal: Seq<Value>, distance: Seq<Value>, offset: u8, value: u16, word: u64, width: nat,
) -> bool {
    2 <= width <= 48 && bits::cached_suffix(word, width as u8, Seq::empty())
        && exists|left: u64, left_width: nat, right: u64, right_width: nat|
            #[trigger] match_parts(literal, distance, offset, value, word, width,
                left, left_width, right, right_width)
}

// DEFLATE, RFC 1951 sections 3.1.1, 3.2.5, and 3.2.6: packs a match with fixed literal/length and distance codes.
pub(crate) open spec fn fixed_match_fields(
    offset: u8, value: u16, word: u64, width: nat,
) -> bool {
    match_fields(
        Seq::new(288, |symbol: int| crate::encoder_fixed_specs::literal(symbol)),
        Seq::new(30, |symbol: int| Value {
            a: crate::fixed_tree_specs::reverse_five(symbol as u32) as u16, b: 5,
        }),
        offset, value, word, width,
    )
}

}
