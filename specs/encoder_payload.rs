use crate::{
    bit_specs as bits, encoder_match_specs as mapping, encoder_tree_specs as tree,
    huffman_specs as h, Value,
};
use vstd::prelude::*;

verus! {

pub(crate) open spec fn table_ready(nodes: Seq<Value>, used: nat) -> bool {
    used <= nodes.len() && tree::assigned(nodes, nodes, used, used)
        && exists|counts: Seq<u16>| #[trigger] h::valid_histogram(tree::lengths(nodes, used), counts)
            && h::valid_prefix(counts, 15)
}

pub(crate) open spec fn codeword(values: Seq<u16>, symbol: int) -> Seq<bool> {
    bits::buffered_bits(h::canonical_prefix(values, symbol) as u64, values[symbol] as u8)
}

pub(crate) open spec fn record_domain(lcodes: nat, dcodes: nat, record: (u16, u8)) -> bool {
    if record.0 == 0 { record.1 < lcodes }
    else {
        (forall|symbol: nat| #[trigger] mapping::length_cell(record.1 as int, symbol) ==> symbol + 257 < lcodes)
            && (forall|symbol: nat| #[trigger] mapping::distance_value(record.0 as int, symbol) ==> symbol < dcodes)
    }
}

pub(crate) open spec fn records_domain(lcodes: nat, dcodes: nat, tokens: Seq<(u16, u8)>) -> bool {
    forall|index: int| 0 <= index < tokens.len() ==> #[trigger] record_domain(lcodes, dcodes, tokens[index])
}

pub(crate) open spec fn length_field(values: Seq<u16>, offset: u8, stream: Seq<bool>) -> bool {
    exists|symbol: nat| #[trigger] mapping::length_cell(offset as int, symbol)
        && symbol + 257 < values.len() && 1 <= values[(symbol + 257) as int] <= 15
        && stream.len() == values[(symbol + 257) as int] + h::length_extra(symbol + 257)
        && stream.take(values[(symbol + 257) as int] as int) == codeword(values, (symbol + 257) as int)
        && h::length_base(symbol + 257)
            + bits::low_first_value(stream.skip(values[(symbol + 257) as int] as int)) == offset as int + 3
}

pub(crate) open spec fn distance_field(values: Seq<u16>, distance: u16, stream: Seq<bool>) -> bool {
    exists|symbol: nat| #[trigger] mapping::distance_value(distance as int, symbol)
        && symbol < values.len() && 1 <= values[symbol as int] <= 15
        && stream.len() == values[symbol as int] + h::distance_extra(symbol)
        && stream.take(values[symbol as int] as int) == codeword(values, symbol as int)
        && h::distance_base(symbol) + bits::low_first_value(stream.skip(values[symbol as int] as int)) == distance
}

pub(crate) open spec fn record_field(
    literal: Seq<u16>, distance: Seq<u16>, record: (u16, u8), stream: Seq<bool>,
) -> bool {
    if record.0 == 0 {
        record.1 < literal.len() && 1 <= literal[record.1 as int] <= 15
            && stream == codeword(literal, record.1 as int)
    } else {
        exists|left: Seq<bool>, right: Seq<bool>|
            #[trigger] length_field(literal, record.1, left)
            && #[trigger] distance_field(distance, record.0, right) && stream == left + right
    }
}

pub(crate) open spec fn fields(
    literal: Seq<u16>, distance: Seq<u16>, tokens: Seq<(u16, u8)>, words: Seq<(u64, u8)>,
) -> bool {
    words.len() == tokens.len() && forall|index: int| 0 <= index < tokens.len() ==>
        #[trigger] record_field(literal, distance, tokens[index], bits::buffered_bits(words[index].0, words[index].1))
}

}
