use crate::{
    bit_specs as bits, encoder_match_specs as mapping, encoder_match_word_specs as words,
    encoder_payload_specs as model, encoder_symbol_specs as records, encoder_tree_specs as tree,
    Value,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn wire_prefix(values: Seq<u16>, counts: Seq<u16>, symbol: int)
    requires crate::huffman_specs::valid_histogram(values, counts),
        crate::huffman_specs::valid_prefix(counts, 15),
        0 <= symbol < values.len(), 1 <= values[symbol] <= 15,
    ensures crate::encoder_code_specs::bits(
            crate::huffman_specs::canonical_code(values, symbol) as u16, values[symbol])
        == bits::buffered_bits(crate::huffman_specs::canonical_prefix(values, symbol) as u64, values[symbol] as u8),
        bits::low_first_value(crate::encoder_code_specs::bits(
            crate::huffman_specs::canonical_code(values, symbol) as u16, values[symbol]))
            == crate::huffman_specs::canonical_prefix(values, symbol),
{
    use crate::{huffman_specs as h, huffman_proofs as facts, huffman_decode as decode};
    facts::canonical_code_bound(values, counts, symbol);
    facts::u32_shift_capacity(values[symbol] as u32);
    decode::canonical_word(values, counts, symbol);
    crate::constructor_pages_proofs::canonical_self(values, counts, symbol);
    let length = values[symbol] as u32;
    let shift = (32 - length) as u32;
    let code = h::canonical_code(values, symbol) as u32;
    let prefix = h::canonical_prefix(values, symbol);
    let cursor = (h::canonical_code(values, symbol) * h::capacity(shift as nat)) as u32;
    facts::capacity_is_power(shift as nat);
    vstd::bits::lemma_u32_shl_is_mul(code, shift);
    assert(cursor == code << shift);
    assert(code <= 65535) by(bit_vector)
        requires 1 <= length <= 15, code < (1u32 << length);
    let expected = crate::encoder_code_specs::bits(code as u16, values[symbol]);
    let actual = bits::buffered_bits(prefix as u64, values[symbol] as u8);
    assert forall|index: int| 0 <= index < actual.len() implies
        #[trigger] actual[index] == expected[index] by {
        let position = index as u32;
        assert(h::word_bit(prefix, position) == h::word_bit(cursor, (31 - position) as u32));
        assert(((prefix as u64) >> (position as u64)) & 1
            == (((code as u16) as u64) >> ((length - 1 - position) as u64)) & 1) by(bit_vector)
            requires 1 <= length <= 15, position < length, shift == (32 - length) as u32,
                code <= 65535, cursor == code << shift,
                (prefix >> position) & 1 == (cursor >> ((31 - position) as u32)) & 1;
    }
    assert(actual =~= expected);
    let width = values[symbol] as u8;
    crate::bit_proofs::buffered_value(prefix as u64, width);
    assert((prefix as u64) & (((1u64 << width) - 1) as u64) == prefix as u64)
        by(bit_vector) requires 1 <= length <= 15, width == length,
            prefix < (1u32 << length);
}

pub(crate) proof fn codeword(nodes: Seq<Value>, used: nat, symbol: int)
    requires model::table_ready(nodes, used), 0 <= symbol < used, 1 <= nodes[symbol].b <= 15,
    ensures bits::buffered_bits(nodes[symbol].a as u64, nodes[symbol].b as u8)
        == model::codeword(tree::lengths(nodes, used), symbol),
        bits::low_first_value(bits::buffered_bits(nodes[symbol].a as u64, nodes[symbol].b as u8))
            == crate::huffman_specs::canonical_prefix(tree::lengths(nodes, used), symbol),
{
    let counts = choose|counts: Seq<u16>|
        #[trigger] crate::huffman_specs::valid_histogram(tree::lengths(nodes, used), counts)
            && crate::huffman_specs::valid_prefix(counts, 15);
    wire_prefix(tree::lengths(nodes, used), counts, symbol);
    assert(tree::entry(nodes, used, symbol, nodes[symbol]));
    reveal(tree::entry);
}

pub(crate) proof fn length_field(nodes: Seq<Value>, used: nat, offset: u8, word: u64, width: nat)
    requires model::table_ready(nodes, used), words::length_fields(nodes, offset, word, width),
        forall|symbol: nat| #[trigger] mapping::length_cell(offset as int, symbol) ==> symbol + 257 < used,
    ensures model::length_field(tree::lengths(nodes, used), offset, bits::buffered_bits(word, width as u8)),
{
    let symbol = choose|symbol: nat| #[trigger] mapping::length_cell(offset as int, symbol)
        && symbol + 257 < nodes.len() && words::node_ready(nodes[(symbol + 257) as int])
        && width == nodes[(symbol + 257) as int].b + crate::huffman_specs::length_extra(symbol + 257)
        && bits::buffered_bits(word, width as u8).take(nodes[(symbol + 257) as int].b as int)
            == bits::buffered_bits(nodes[(symbol + 257) as int].a as u64, nodes[(symbol + 257) as int].b as u8)
        && crate::huffman_specs::length_base(symbol + 257)
            + bits::low_first_value(bits::buffered_bits(word, width as u8).skip(nodes[(symbol + 257) as int].b as int))
                == offset as int + 3;
    codeword(nodes, used, (symbol + 257) as int);
}

pub(crate) proof fn distance_field(nodes: Seq<Value>, used: nat, distance: u16, word: u64, width: nat)
    requires model::table_ready(nodes, used), words::distance_fields(nodes, distance, word, width),
        forall|symbol: nat| #[trigger] mapping::distance_value(distance as int, symbol) ==> symbol < used,
    ensures model::distance_field(tree::lengths(nodes, used), distance, bits::buffered_bits(word, width as u8)),
{
    let symbol = choose|symbol: nat| #[trigger] mapping::distance_value(distance as int, symbol)
        && symbol < nodes.len() && words::node_ready(nodes[symbol as int])
        && width == nodes[symbol as int].b + crate::huffman_specs::distance_extra(symbol)
        && bits::buffered_bits(word, width as u8).take(nodes[symbol as int].b as int)
            == bits::buffered_bits(nodes[symbol as int].a as u64, nodes[symbol as int].b as u8)
        && crate::huffman_specs::distance_base(symbol)
            + bits::low_first_value(bits::buffered_bits(word, width as u8).skip(nodes[symbol as int].b as int))
                == distance;
    codeword(nodes, used, symbol as int);
}

pub(crate) proof fn record_field(
    literal: Seq<Value>, distance: Seq<Value>, lcodes: nat, dcodes: nat, token: (u16, u8), field: (u64, u8),
)
    requires model::table_ready(literal, lcodes), model::table_ready(distance, dcodes),
        model::record_domain(lcodes, dcodes, token), words::record_ready(literal, distance, token.1, token.0),
        records::dynamic_record_field(literal, distance, token, field),
    ensures model::record_field(tree::lengths(literal, lcodes), tree::lengths(distance, dcodes),
        token, bits::buffered_bits(field.0, field.1)),
{
    hide(model::table_ready);
    hide(model::codeword);
    hide(model::length_field);
    hide(model::distance_field);
    hide(words::length_fields);
    hide(words::distance_fields);
    if token.0 == 0 {
        codeword(literal, lcodes, token.1 as int);
    } else {
        let (left, left_width, right, right_width) =
            choose|left: u64, left_width: nat, right: u64, right_width: nat|
                #[trigger] words::match_parts(literal, distance, token.1, token.0,
                    field.0, field.1 as nat, left, left_width, right, right_width);
        length_field(literal, lcodes, token.1, left, left_width);
        distance_field(distance, dcodes, token.0, right, right_width);
    }
}

pub(crate) proof fn fields(
    literal: Seq<Value>, distance: Seq<Value>, lcodes: nat, dcodes: nat,
    tokens: Seq<(u16, u8)>, values: Seq<(u64, u8)>,
)
    requires model::table_ready(literal, lcodes), model::table_ready(distance, dcodes),
        model::records_domain(lcodes, dcodes, tokens), records::dynamic_records_ready(literal, distance, tokens),
        records::dynamic_record_fields(literal, distance, tokens, values),
    ensures model::fields(tree::lengths(literal, lcodes), tree::lengths(distance, dcodes), tokens, values),
{
    assert forall|index: int| 0 <= index < tokens.len() implies
        #[trigger] model::record_field(tree::lengths(literal, lcodes), tree::lengths(distance, dcodes),
            tokens[index], bits::buffered_bits(values[index].0, values[index].1)) by {
        record_field(literal, distance, lcodes, dcodes, tokens[index], values[index]);
    }
}

pub(crate) proof fn histogram_domain(
    literal: Seq<Value>, distance: Seq<Value>, tokens: Seq<(u16, u8)>, lcodes: nat, dcodes: nat,
)
    requires records::valid_records(tokens), records::literal_histogram(literal, tokens),
        records::length_histogram(literal, tokens), records::distance_histogram(distance, tokens),
        forall|node: int| 0 <= node < 286 && #[trigger] literal[node].a > 0 ==> node < lcodes,
        forall|node: int| 0 <= node < 30 && #[trigger] distance[node].a > 0 ==> node < dcodes,
    ensures model::records_domain(lcodes, dcodes, tokens),
{
    assert forall|index: int| 0 <= index < tokens.len() implies
        #[trigger] model::record_domain(lcodes, dcodes, tokens[index]) by {
        if tokens[index].0 == 0 {
            crate::encoder_symbol_proofs::literal_occurrences_positive(tokens, index);
            assert(literal[tokens[index].1 as int].a == records::literal_occurrences(tokens, tokens[index].1));
        } else {
            assert forall|symbol: nat| #[trigger] mapping::length_cell(tokens[index].1 as int, symbol)
                implies symbol + 257 < lcodes by {
                crate::encoder_symbol_proofs::match_occurrences_positive(tokens, index, symbol);
                assert(literal[(symbol + 257) as int].a == records::length_occurrences(tokens, symbol));
            }
            assert forall|symbol: nat| #[trigger] mapping::distance_value(tokens[index].0 as int, symbol)
                implies symbol < dcodes by {
                crate::encoder_symbol_proofs::match_occurrences_positive(tokens, index, symbol);
                assert(distance[symbol as int].a == records::distance_occurrences(tokens, symbol));
            }
        }
    }
}

}
