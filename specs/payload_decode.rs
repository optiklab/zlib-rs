use crate::{
    bit_specs, huffman_specs as h, linked_table_specs as linked, payload_symbol_specs as symbol,
    Code,
};
use vstd::prelude::*;

verus! {

pub(crate) open spec fn consumed(outcome: Option<(Code, u8)>) -> nat {
    match outcome { Some((code, root)) => root as nat + code.bits as nat, None => 0 }
}

pub(crate) open spec fn finish(
    read_word: u64, read_count: u8, word: u64, count: u8, outcome: Option<(Code, u8)>,
) -> bool {
    match outcome {
        Some((code, root)) =>
            1 <= code.bits && root as int + code.bits <= 15
                && root as int + code.bits <= read_count
                && count as int == read_count as int - root as int - code.bits as int
                && word == read_word >> ((root as int + code.bits as int) as u8),
        None => word == read_word && count == read_count,
    }
}

pub(crate) open spec fn path(
    table: Seq<Code>, width: usize, literals: bool, before: u64, count: u8,
    pending: Seq<bool>, advanced: nat, word: u64, final_count: u8,
    outcome: Option<(Code, u8)>, read_word: u64, read_count: u8,
) -> bool {
    symbol::result(table, width, literals, before, count, pending,
        advanced, read_word, read_count, outcome)
        && bit_specs::buffered_bits(read_word, read_count) + pending.skip(8 * advanced as int)
            == bit_specs::buffered_bits(before, count) + pending
        && finish(read_word, read_count, word, final_count, outcome)
}

pub(crate) open spec fn decoded_path(
    alphabet: h::Alphabet, lengths: Seq<u16>, table: Seq<Code>, width: usize, literals: bool,
    before: u64, count: u8, pending: Seq<bool>, advanced: nat, word: u64, final_count: u8,
    outcome: Option<(Code, u8)>, read_word: u64, read_count: u8,
) -> bool {
    path(table, width, literals, before, count, pending, advanced, word, final_count,
        outcome, read_word, read_count)
        && match outcome {
            Some((code, root)) => linked::leaf(alphabet, lengths, code, read_word as u32, root as nat),
            None => true,
        }
}

pub(crate) open spec fn decoded(
    alphabet: h::Alphabet, lengths: Seq<u16>, table: Seq<Code>, width: usize, literals: bool,
    before: u64, count: u8, pending: Seq<bool>, advanced: nat, word: u64, final_count: u8,
    outcome: Option<(Code, u8)>,
) -> bool {
    exists|read_word: u64, read_count: u8| #[trigger] decoded_path(alphabet, lengths, table,
        width, literals, before, count, pending, advanced, word, final_count, outcome,
        read_word, read_count)
}

pub(crate) open spec fn source_prefix(lengths: Seq<u16>, symbol: int, source: Seq<bool>) -> bool {
    0 <= symbol < lengths.len() && 1 <= lengths[symbol] <= 15
        && lengths[symbol] <= source.len()
        && bit_specs::low_first_value(source.take(lengths[symbol] as int))
            == h::canonical_prefix(lengths, symbol)
}

pub(crate) open spec fn result(
    table: Seq<Code>, width: usize, literals: bool, before: u64, count: u8,
    pending: Seq<bool>, advanced: nat, word: u64, final_count: u8,
    outcome: Option<(Code, u8)>,
) -> bool {
    advanced <= pending.len() / 8 && final_count <= 64
        && final_count as int == count as int + 8 * advanced - consumed(outcome) as int
        && bit_specs::buffered_bits(word, final_count) + pending.skip(8 * advanced as int)
            == (bit_specs::buffered_bits(before, count) + pending).skip(consumed(outcome) as int)
        && exists|read_word: u64, read_count: u8|
            #[trigger] path(table, width, literals, before, count, pending,
                advanced, word, final_count, outcome, read_word, read_count)
}

}
