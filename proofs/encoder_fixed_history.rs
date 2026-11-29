use crate::{
    bit_specs as bits, encoder_history_specs as history, encoder_match_specs as mapping,
    encoder_match_word_specs as words, encoder_payload_specs as fields,
    encoder_symbol_specs as storage, fixed_tree_specs as fixed, huffman_specs as h,
    payload_history_specs as decoded, Value,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn distributions()
    ensures h::valid_histogram(fixed::literal_lengths(), h::histogram(fixed::literal_lengths())),
        h::valid_histogram(fixed::distance_lengths(), h::histogram(fixed::distance_lengths())),
        h::valid_prefix(h::histogram(fixed::literal_lengths()), 15),
        h::valid_prefix(h::histogram(fixed::distance_lengths()), 15),
{
    crate::fixed_tree_proofs::complete_fixed_distributions();
    assert forall|level: int| 1 <= level <= 15 implies
        h::histogram(fixed::literal_lengths())[level]
            == h::occurrences(fixed::literal_lengths(), level as u16) by {
        crate::fixed_tree_proofs::literal_prefix_population(288, level as u16);
        assert(fixed::literal_lengths().take(288) =~= fixed::literal_lengths());
    }
    assert forall|level: int| 1 <= level <= 15 implies
        h::histogram(fixed::distance_lengths())[level]
            == h::occurrences(fixed::distance_lengths(), level as u16) by {
        crate::fixed_tree_proofs::distance_prefix_population(32, level as u16);
        assert(fixed::distance_lengths().take(32) =~= fixed::distance_lengths());
    }
}

pub(crate) proof fn literal(symbol: int)
    requires 0 <= symbol < 288,
    ensures bits::buffered_bits(crate::encoder_fixed_specs::literal(symbol).a as u64,
            crate::encoder_fixed_specs::literal(symbol).b as u8)
        == fields::codeword(fixed::literal_lengths(), symbol),
{
    distributions();
    crate::fixed_tree_proofs::literal_assignment(symbol);
    crate::encoder_fixed_proofs::literal_wire(symbol);
    crate::encoder_payload_proofs::wire_prefix(
        fixed::literal_lengths(), h::histogram(fixed::literal_lengths()), symbol);
}

pub(crate) proof fn length(offset: u8, word: u64, width: nat)
    requires words::length_fields(
        Seq::new(288, |symbol: int| crate::encoder_fixed_specs::literal(symbol)), offset, word, width),
    ensures fields::length_field(fixed::literal_lengths(), offset, bits::buffered_bits(word, width as u8)),
{
    let nodes = Seq::new(288, |symbol: int| crate::encoder_fixed_specs::literal(symbol));
    let code = choose|code: nat| #[trigger] mapping::length_cell(offset as int, code)
        && code + 257 < nodes.len() && words::node_ready(nodes[(code + 257) as int])
        && width == nodes[(code + 257) as int].b + h::length_extra(code + 257)
        && bits::buffered_bits(word, width as u8).take(nodes[(code + 257) as int].b as int)
            == bits::buffered_bits(nodes[(code + 257) as int].a as u64, nodes[(code + 257) as int].b as u8)
        && h::length_base(code + 257)
            + bits::low_first_value(bits::buffered_bits(word, width as u8)
                .skip(nodes[(code + 257) as int].b as int)) == offset as int + 3;
    literal((code + 257) as int);
}

pub(crate) proof fn distance(offset: u16, word: u64, width: nat)
    requires words::distance_fields(
        Seq::new(30, |symbol: int| Value { a: fixed::reverse_five(symbol as u32) as u16, b: 5 }),
        offset, word, width),
    ensures fields::distance_field(fixed::distance_lengths(), offset, bits::buffered_bits(word, width as u8)),
{
    let nodes = Seq::new(30, |symbol: int| Value { a: fixed::reverse_five(symbol as u32) as u16, b: 5 });
    let code = choose|code: nat| #[trigger] mapping::distance_value(offset as int, code)
        && code < nodes.len() && words::node_ready(nodes[code as int])
        && width == nodes[code as int].b + h::distance_extra(code)
        && bits::buffered_bits(word, width as u8).take(nodes[code as int].b as int)
            == bits::buffered_bits(nodes[code as int].a as u64, nodes[code as int].b as u8)
        && h::distance_base(code)
            + bits::low_first_value(bits::buffered_bits(word, width as u8)
                .skip(nodes[code as int].b as int)) == offset;
    crate::fixed_tree_proofs::distance_prefix(code as u32);
    crate::fixed_tree_proofs::five_bit_reversal(code as u32);
    assert(nodes[code as int].a as u32 == fixed::reverse_five(code as u32));
}

pub(crate) proof fn record(token: (u16, u8), field: (u64, u8))
    requires token.0 <= 32768, storage::fixed_record_field(token, field),
    ensures field.1 <= 64,
        fields::record_field(fixed::literal_lengths(), fixed::distance_lengths(),
            token, bits::buffered_bits(field.0, field.1)),
{
    hide(fields::length_field);
    hide(fields::distance_field);
    if token.0 == 0 {
        literal(token.1 as int);
    } else {
        let literals = Seq::new(288, |symbol: int| crate::encoder_fixed_specs::literal(symbol));
        let distances = Seq::new(30, |symbol: int| Value { a: fixed::reverse_five(symbol as u32) as u16, b: 5 });
        let (left, left_width, right, right_width) =
            choose|left: u64, left_width: nat, right: u64, right_width: nat|
                #[trigger] words::match_parts(literals, distances, token.1, token.0,
                    field.0, field.1 as nat, left, left_width, right, right_width);
        length(token.1, left, left_width);
        distance(token.0, right, right_width);
    }
}

pub(crate) proof fn payload(
    tokens: Seq<(u16, u8)>, values: Seq<(u64, u8)>, input: Seq<u8>, origin: nat, position: nat,
)
    requires storage::valid_records(tokens), storage::fixed_record_fields(tokens, values),
        history::prefix(input, origin, tokens, position),
    ensures decoded::payload(fixed::literal_lengths(), fixed::distance_lengths(),
        storage::field_bits(values)
            + bits::buffered_bits(crate::encoder_fixed_specs::literal(256).a as u64, 7),
        input.take(origin as int), input.take(position as int)),
{
    distributions();
    assert forall|index: int| 0 <= index < tokens.len() implies
        #[trigger] fields::record_field(fixed::literal_lengths(), fixed::distance_lengths(),
            tokens[index], bits::buffered_bits(values[index].0, values[index].1)) by {
        record(tokens[index], values[index]);
    }
    assert forall|index: int| 0 <= index < values.len() implies #[trigger] values[index].1 <= 64 by {
        record(tokens[index], values[index]);
    }
    crate::encoder_payload_history_proofs::payload(
        fixed::literal_lengths(), fixed::distance_lengths(),
        h::histogram(fixed::literal_lengths()), h::histogram(fixed::distance_lengths()),
        tokens, values, input.take(origin as int));
    literal(256);
}

}
