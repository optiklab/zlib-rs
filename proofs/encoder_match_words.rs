use crate::{
    bit_append_proofs, bit_proofs, bit_specs as bits, encoder_match_proofs as facts,
    encoder_match_specs as mapping, encoder_match_word_specs as model, huffman_proofs,
    huffman_specs as h, reader_state_proofs, Value,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn numeric_extra(value: u64, width: u8)
    requires width <= 13, value < h::capacity(width as nat),
    ensures bits::cached_suffix(value, width, Seq::empty()),
        bits::low_first_value(bits::buffered_bits(value, width)) == value,
{
    huffman_proofs::capacity_is_power(width as nat);
    vstd::bits::lemma_u64_pow2_no_overflow(width as nat);
    vstd::bits::lemma_u64_shl_is_mul(1, width as u64);
    assert(value < (1u64 << width));
    reveal(bits::cached_suffix);
    assert forall|index: nat| width <= index < 64 implies
        !(#[trigger] bits::word_bit(value, index)) by {
        let position = index as u64;
        assert((value >> position) & 1 == 0) by(bit_vector)
            requires width <= position < 64, width <= 13, value < (1u64 << width);
    }
    bit_proofs::buffered_value(value, width);
    assert(value & (((1u64 << width) - 1) as u64) == value) by(bit_vector)
        requires width <= 13, value < (1u64 << width);
}

pub(crate) proof fn pack(word: u64, width: u8, extra: u64, extra_width: u8)
    requires 1 <= width <= 15, extra_width <= 13,
        bits::cached_suffix(word, width, Seq::empty()),
        extra < h::capacity(extra_width as nat),
    ensures bits::buffered_bits(word | (extra << width), (width + extra_width) as u8)
            == bits::buffered_bits(word, width) + bits::buffered_bits(extra, extra_width),
        bits::cached_suffix(word | (extra << width), (width + extra_width) as u8, Seq::empty()),
        bits::low_first_value(bits::buffered_bits(extra, extra_width)) == extra,
{
    numeric_extra(extra, extra_width);
    append_clean(word, width, extra, extra_width);
}

pub(crate) proof fn append_clean(word: u64, width: u8, value: u64, added: u8)
    requires width < 64, width as int + added as int <= 64,
        bits::cached_suffix(word, width, Seq::empty()),
        bits::cached_suffix(value, added, Seq::empty()),
    ensures bits::buffered_bits(word | (value << width), (width + added) as u8)
            == bits::buffered_bits(word, width) + bits::buffered_bits(value, added),
        bits::cached_suffix(word | (value << width), (width + added) as u8, Seq::empty()),
        (value << width) | word == word | (value << width),
{
    assert((value << width) | word == word | (value << width)) by(bit_vector);
    let pending = bits::buffered_bits(value, added);
    bit_append_proofs::clean_read(value, added);
    reader_state_proofs::clean_cache_retarget(word, width, pending);
    assert(pending.take(added as int) == pending);
    assert(pending.skip(added as int) =~= Seq::<bool>::empty());
    bit_proofs::cached_append(word, width, value, added, pending);
}

pub(crate) proof fn rfc_length_prefix(tree: Seq<Value>)
    requires tree == Seq::new(286, |_: int| Value { a: 5, b: 3 }),
    ensures model::length_fields(tree, 255, 5, 3),
        !model::length_fields(tree, 255, 4, 3),
{
    facts::capacities();
    numeric_extra(5, 3);
    numeric_extra(4, 3);
    assert(mapping::length_cell(255, 28));
    assert(model::node_ready(tree[285]));
    assert(h::length_base(285) == 258 && h::length_extra(285) == 0);
    assert(bits::buffered_bits(5, 3).take(3) == bits::buffered_bits(5, 3));
    assert(bits::buffered_bits(5, 3).skip(3) =~= Seq::<bool>::empty());
    assert(bits::buffered_bits(4, 3).take(3) == bits::buffered_bits(4, 3));
    assert(bits::buffered_bits(4, 3)[0] != bits::buffered_bits(5, 3)[0]);
    assert(model::length_fields(tree, 255, 5, 3));
}

pub(crate) proof fn rfc_distance_prefix(tree: Seq<Value>)
    requires tree == Seq::new(30, |_: int| Value { a: 5, b: 3 }),
    ensures model::distance_fields(tree, 1, 5, 3),
        !model::distance_fields(tree, 1, 4, 3),
{
    facts::capacities();
    numeric_extra(5, 3);
    numeric_extra(4, 3);
    assert(mapping::distance_value(1, 0));
    assert(model::node_ready(tree[0]));
    assert(h::distance_base(0) == 1 && h::distance_extra(0) == 0);
    assert(bits::buffered_bits(5, 3).take(3) == bits::buffered_bits(5, 3));
    assert(bits::buffered_bits(5, 3).skip(3) =~= Seq::<bool>::empty());
    assert(bits::buffered_bits(4, 3).take(3) == bits::buffered_bits(4, 3));
    assert(bits::buffered_bits(4, 3)[0] != bits::buffered_bits(5, 3)[0]);
    assert(model::distance_fields(tree, 1, 5, 3));
}

pub(crate) proof fn length_prefix_first(
    literal: Seq<Value>, distance: Seq<Value>, offset: u8, value: u16, word: u64, width: nat,
)
    requires model::match_fields(literal, distance, offset, value, word, width),
    ensures exists|code: nat| #[trigger] mapping::length_cell(offset as int, code)
        && code + 257 < literal.len()
        && bits::buffered_bits(word, width as u8).take(literal[(code + 257) as int].b as int)
            == bits::buffered_bits(literal[(code + 257) as int].a as u64,
                literal[(code + 257) as int].b as u8),
{
    hide(model::length_fields);
    hide(model::distance_fields);
    hide(bits::cached_suffix);
    hide(mapping::length_cell);
    hide(mapping::distance_value);
    hide(h::length_base);
    hide(h::length_extra);
    hide(h::distance_base);
    hide(h::distance_extra);
    let (left, left_width, right, right_width) =
        choose|left: u64, left_width: nat, right: u64, right_width: nat|
            #[trigger] model::match_parts(literal, distance, offset, value, word, width,
                left, left_width, right, right_width);
    assert(left_width <= 20 && right_width <= 28
        && exists|code: nat| #[trigger] mapping::length_cell(offset as int, code)
            && code + 257 < literal.len()
            && literal[(code + 257) as int].b <= left_width
            && bits::buffered_bits(left, left_width as u8).take(literal[(code + 257) as int].b as int)
                == bits::buffered_bits(literal[(code + 257) as int].a as u64,
                    literal[(code + 257) as int].b as u8)) by {
        reveal(model::length_fields);
        reveal(model::distance_fields);
    }
    let code = choose|code: nat| #[trigger] mapping::length_cell(offset as int, code)
        && code + 257 < literal.len()
        && literal[(code + 257) as int].b <= left_width
        && bits::buffered_bits(left, left_width as u8).take(literal[(code + 257) as int].b as int)
            == bits::buffered_bits(literal[(code + 257) as int].a as u64,
                literal[(code + 257) as int].b as u8);
    assert(bits::buffered_bits(word, width as u8).take(literal[(code + 257) as int].b as int)
        =~= bits::buffered_bits(left, left_width as u8).take(literal[(code + 257) as int].b as int));
}

pub(crate) proof fn fixed_literal_ready(symbol: int)
    requires 0 <= symbol < 288,
    ensures model::node_ready(crate::encoder_fixed_specs::literal(symbol)),
{
    crate::encoder_fixed_proofs::literal_wire(symbol);
    let node = crate::encoder_fixed_specs::literal(symbol);
    let word = node.a;
    let width = node.b;
    reveal(bits::cached_suffix);
    assert forall|index: nat| width <= index < 64 implies
        !(#[trigger] bits::word_bit(word as u64, index)) by {
        let position = index as u64;
        assert(((word as u64 >> position) & 1) == 0) by(bit_vector)
            requires 7 <= width <= 9, width <= position < 64,
                (word as u32) < (1u32 << width);
    }
}

pub(crate) proof fn short_length_fits(tree: Seq<Value>, offset: u8, word: u64, width: nat)
    requires model::length_fields(tree, offset, word, width),
        forall|symbol: int| 0 <= symbol < tree.len() ==> #[trigger] tree[symbol].b <= 9,
    ensures width <= 14, word <= u16::MAX,
{
    let code = choose|code: nat| #[trigger] mapping::length_cell(offset as int, code)
        && code + 257 < tree.len()
        && width == tree[(code + 257) as int].b + h::length_extra(code + 257);
    assert(width <= 14);
    reader_state_proofs::clean_cache_bound(word, width as u8, 16);
    assert((1u64 << 16) == 65536) by(compute);
}

pub(crate) proof fn fixed_distance_ready(symbol: u32)
    requires symbol < 30,
    ensures model::node_ready(Value {
        a: crate::fixed_tree_specs::reverse_five(symbol) as u16, b: 5,
    }),
{
    let word = crate::fixed_tree_specs::reverse_five(symbol);
    assert(word < 32) by(bit_vector)
        requires word == ((symbol & 1) << 4) | ((symbol & 2) << 2)
            | (symbol & 4) | ((symbol & 8) >> 2) | ((symbol & 16) >> 4);
    facts::capacities();
    numeric_extra(word as u64, 5);
}

pub(crate) proof fn fixed_match_width(offset: u8, value: u16, word: u64, width: nat)
    requires model::fixed_match_fields(offset, value, word, width),
    ensures width <= 31, width == model::fixed_match_size(offset, value),
{
    hide(bits::cached_suffix);
    hide(bits::low_first_value);
    hide(h::length_base);
    hide(h::distance_base);
    hide(h::capacity);
    let literal = Seq::new(288, |symbol: int| crate::encoder_fixed_specs::literal(symbol));
    let distance = Seq::new(30, |symbol: int| Value {
        a: crate::fixed_tree_specs::reverse_five(symbol as u32) as u16, b: 5,
    });
    let (left, left_width, right, right_width) =
        choose|left: u64, left_width: nat, right: u64, right_width: nat|
            #[trigger] model::match_parts(literal, distance, offset, value, word, width,
                left, left_width, right, right_width);
    let length_code = choose|code: nat| #[trigger] mapping::length_cell(offset as int, code)
        && code + 257 < literal.len()
        && left_width == literal[(code + 257) as int].b + h::length_extra(code + 257);
    let distance_code = choose|code: nat| #[trigger] mapping::distance_value(value as int, code)
        && code < distance.len()
        && right_width == distance[code as int].b + h::distance_extra(code);
    assert(length_code < 29 && distance_code < 30);
    assert(literal[(length_code + 257) as int].b <= 8);
    assert(h::length_extra(length_code + 257) <= 5);
    assert(h::distance_extra(distance_code) <= 13);
    assert(left_width <= 13 && right_width <= 18);
    facts::length_total(offset as int);
    facts::distance_total(value as int);
    facts::length_unique(offset as int, length_code, mapping::length_code(offset as int));
    facts::distance_unique(value as int, distance_code, mapping::distance_code(value as int));
}

pub(crate) proof fn record_match_width(
    literal: Seq<Value>, distance: Seq<Value>, offset: u8, value: u16, word: u64, width: nat,
)
    requires 1 <= value <= 32768,
        model::match_fields(literal, distance, offset, value, word, width),
    ensures width == model::record_size(literal, distance, offset, value),
{
    hide(bits::cached_suffix);
    hide(bits::low_first_value);
    hide(h::length_base);
    hide(h::distance_base);
    hide(h::capacity);
    let (left, left_width, right, right_width) =
        choose|left: u64, left_width: nat, right: u64, right_width: nat|
            #[trigger] model::match_parts(literal, distance, offset, value, word, width,
                left, left_width, right, right_width);
    let length_code = choose|code: nat| #[trigger] mapping::length_cell(offset as int, code)
        && code + 257 < literal.len()
        && left_width == literal[(code + 257) as int].b + h::length_extra(code + 257);
    let distance_code = choose|code: nat| #[trigger] mapping::distance_value(value as int, code)
        && code < distance.len()
        && right_width == distance[code as int].b + h::distance_extra(code);
    facts::length_total(offset as int);
    facts::distance_total(value as int);
    facts::length_unique(offset as int, length_code, mapping::length_code(offset as int));
    facts::distance_unique(value as int, distance_code, mapping::distance_code(value as int));
}

pub(crate) proof fn assigned_node_ready(tree: Seq<Value>, used: nat, symbol: int)
    requires 0 <= symbol < used <= tree.len(), 1 <= tree[symbol].b <= 15,
        crate::encoder_tree_specs::assigned(tree, tree, used, used),
    ensures model::node_ready(tree[symbol]),
{
    reveal(crate::encoder_tree_specs::entry);
    assert(crate::encoder_tree_specs::entry(tree, used, symbol, tree[symbol]));
}

}
