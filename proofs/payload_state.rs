use crate::{
    bit_specs, header_state::Mode, huffman_specs as h, payload_decode_proofs,
    payload_decode_specs as decode, payload_state_specs as model, root_table_specs, Code,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn literal_symbol(
    symbol: nat, code: Code, root: u8, old_extra: usize,
    back: usize, length: usize, extra: usize, mode: Mode,
)
    requires h::symbol_domain(h::Alphabet::LiteralLengths, symbol),
        h::entry_meaning(h::Alphabet::LiteralLengths, symbol, code.op, code.val),
        model::literal(code, root, old_extra, back, length, extra, mode),
    ensures model::literal_symbol(symbol, root as nat + code.bits as nat, old_extra,
        back, length, extra, mode),
{
    let op = code.op;
    assert(32u8 & op == op & 32u8) by (bit_vector);
    if symbol == 256 {
        assert(op & 32 != 0 && op != 0) by (bit_vector) requires op == 96;
    } else if 257 <= symbol <= 285 {
        assert(h::length_extra(symbol) <= 5);
        assert(op != 0 && op & 32 == 0 && op & 64 == 0
            && op & 15 == op - 16) by (bit_vector) requires 16 <= op <= 31;
    } else if symbol > 285 {
        assert(op != 0) by (bit_vector) requires op & 64 != 0;
    }
}

pub(crate) proof fn distance_symbol(
    symbol: nat, code: Code, old_offset: usize, old_extra: usize,
    offset: usize, extra: usize, mode: Mode,
)
    requires h::symbol_domain(h::Alphabet::Distances, symbol),
        h::entry_meaning(h::Alphabet::Distances, symbol, code.op, code.val),
        model::distance(code, old_offset, old_extra, offset, extra, mode),
    ensures model::distance_symbol(symbol, old_offset, old_extra, offset, extra, mode),
{
    let op = code.op;
    if symbol <= 29 {
        assert(h::distance_extra(symbol) <= 13);
        assert(op & 64 == 0 && op & 15 == op - 16) by (bit_vector)
            requires 16 <= op <= 31;
    }
}

pub(crate) proof fn decoded_literal(
    lengths: Seq<u16>, table: Seq<Code>, width: usize,
    before: u64, count: u8, pending: Seq<bool>, advanced: nat, word: u64, final_count: u8,
    code: Code, root: u8, old_extra: usize, back: usize, length: usize, extra: usize, mode: Mode,
)
    requires decode::decoded(h::Alphabet::LiteralLengths, lengths, table, width, true,
        before, count, pending, advanced, word, final_count, Some((code, root))),
        decode::result(table, width, true, before, count, pending,
            advanced, word, final_count, Some((code, root))),
        code != root_table_specs::invalid_hole(),
        model::literal(code, root, old_extra, back, length, extra, mode),
    ensures exists|symbol: int|
        #[trigger] decode::source_prefix(lengths, symbol, bit_specs::buffered_bits(before, count) + pending)
            && lengths[symbol] == root as int + code.bits as int
            && model::literal_symbol(symbol as nat, lengths[symbol] as nat, old_extra,
                back, length, extra, mode)
            && final_count as int == count as int + 8 * advanced - lengths[symbol] as int
            && bit_specs::buffered_bits(word, final_count) + pending.skip(8 * advanced as int)
                == (bit_specs::buffered_bits(before, count) + pending).skip(lengths[symbol] as int),
{
    payload_decode_proofs::decoded_source_symbol(h::Alphabet::LiteralLengths, lengths, table, width,
        true, before, count, pending, advanced, word, final_count, code, root);
    let symbol = choose|symbol: int|
        #[trigger] decode::source_prefix(lengths, symbol, bit_specs::buffered_bits(before, count) + pending)
            && lengths[symbol] == root as int + code.bits as int
            && h::symbol_domain(h::Alphabet::LiteralLengths, symbol as nat)
            && h::entry_meaning(h::Alphabet::LiteralLengths, symbol as nat, code.op, code.val)
            && final_count as int == count as int + 8 * advanced - lengths[symbol] as int
            && bit_specs::buffered_bits(word, final_count) + pending.skip(8 * advanced as int)
                == (bit_specs::buffered_bits(before, count) + pending).skip(lengths[symbol] as int);
    literal_symbol(symbol as nat, code, root, old_extra, back, length, extra, mode);
}

pub(crate) proof fn decoded_distance(
    lengths: Seq<u16>, table: Seq<Code>, width: usize,
    before: u64, count: u8, pending: Seq<bool>, advanced: nat, word: u64, final_count: u8,
    code: Code, root: u8, old_offset: usize, old_extra: usize,
    offset: usize, extra: usize, mode: Mode,
)
    requires decode::decoded(h::Alphabet::Distances, lengths, table, width, false,
        before, count, pending, advanced, word, final_count, Some((code, root))),
        decode::result(table, width, false, before, count, pending,
            advanced, word, final_count, Some((code, root))),
        code != root_table_specs::invalid_hole(),
        model::distance(code, old_offset, old_extra, offset, extra, mode),
    ensures exists|symbol: int|
        #[trigger] decode::source_prefix(lengths, symbol, bit_specs::buffered_bits(before, count) + pending)
            && lengths[symbol] == root as int + code.bits as int
            && model::distance_symbol(symbol as nat, old_offset, old_extra, offset, extra, mode)
            && final_count as int == count as int + 8 * advanced - lengths[symbol] as int
            && bit_specs::buffered_bits(word, final_count) + pending.skip(8 * advanced as int)
                == (bit_specs::buffered_bits(before, count) + pending).skip(lengths[symbol] as int),
{
    payload_decode_proofs::decoded_source_symbol(h::Alphabet::Distances, lengths, table, width,
        false, before, count, pending, advanced, word, final_count, code, root);
    let symbol = choose|symbol: int|
        #[trigger] decode::source_prefix(lengths, symbol, bit_specs::buffered_bits(before, count) + pending)
            && lengths[symbol] == root as int + code.bits as int
            && h::symbol_domain(h::Alphabet::Distances, symbol as nat)
            && h::entry_meaning(h::Alphabet::Distances, symbol as nat, code.op, code.val)
            && final_count as int == count as int + 8 * advanced - lengths[symbol] as int
            && bit_specs::buffered_bits(word, final_count) + pending.skip(8 * advanced as int)
                == (bit_specs::buffered_bits(before, count) + pending).skip(lengths[symbol] as int);
    distance_symbol(symbol as nat, code, old_offset, old_extra, offset, extra, mode);
}

}
