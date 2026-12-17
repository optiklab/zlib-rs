use crate::{
    bit_proofs, bit_specs, huffman_lookahead, huffman_specs as h, linked_table_proofs,
    linked_table_specs as linked, payload_decode_specs as model, root_table_specs, Code,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn source_prefix_extend(lengths: Seq<u16>, symbol: int,
    prefix: Seq<bool>, suffix: Seq<bool>)
    requires model::source_prefix(lengths, symbol, prefix),
    ensures model::source_prefix(lengths, symbol, prefix + suffix),
{
    assert((prefix + suffix).take(lengths[symbol] as int) =~= prefix.take(lengths[symbol] as int));
}

pub(crate) proof fn source_prefix_unique(
    lengths: Seq<u16>, counts: Seq<u16>, source: Seq<bool>, first: int, second: int,
)
    requires h::valid_histogram(lengths, counts), h::valid_prefix(counts, 15),
        model::source_prefix(lengths, first, source),
        model::source_prefix(lengths, second, source),
    ensures first == second,
{
    let width = if lengths[first] >= lengths[second] { lengths[first] } else { lengths[second] };
    let prefix = source.take(width as int);
    let word = bit_proofs::source_word(prefix);
    assert(prefix + source.skip(width as int) =~= source);
    bit_proofs::numeric_field(word, width as u8, lengths[first] as u8,
        source, source.skip(width as int));
    bit_proofs::numeric_field(word, width as u8, lengths[second] as u8,
        source, source.skip(width as int));
    huffman_lookahead::peek_root_index(word, lengths[first] as u32,
        word & (((1u64 << lengths[first]) - 1) as u64));
    huffman_lookahead::peek_root_index(word, lengths[second] as u32,
        word & (((1u64 << lengths[second]) - 1) as u64));
    crate::huffman_decode::matching_symbol_unique(lengths, counts, first, second, word as u32);
}

pub(crate) proof fn decoded_source_symbol(
    alphabet: h::Alphabet, lengths: Seq<u16>, table: Seq<Code>, width: usize, literals: bool,
    before: u64, count: u8, pending: Seq<bool>, advanced: nat, word: u64, final_count: u8,
    code: Code, root: u8,
)
    requires model::decoded(alphabet, lengths, table, width, literals, before, count,
        pending, advanced, word, final_count, Some((code, root))),
        model::result(table, width, literals, before, count,
            pending, advanced, word, final_count, Some((code, root))),
        code != root_table_specs::invalid_hole(),
    ensures exists|symbol: int|
        #[trigger] model::source_prefix(lengths, symbol, bit_specs::buffered_bits(before, count) + pending)
            && lengths[symbol] == root as int + code.bits as int
            && h::symbol_domain(alphabet, symbol as nat)
            && h::entry_meaning(alphabet, symbol as nat, code.op, code.val)
            && final_count as int == count as int + 8 * advanced - lengths[symbol] as int
            && bit_specs::buffered_bits(word, final_count) + pending.skip(8 * advanced as int)
                == (bit_specs::buffered_bits(before, count) + pending).skip(lengths[symbol] as int),
{
    let (read_word, read_count) = choose|read_word: u64, read_count: u8|
        #[trigger] model::decoded_path(alphabet, lengths, table, width, literals,
            before, count, pending, advanced, word, final_count, Some((code, root)), read_word, read_count);
    assert(linked::leaf(alphabet, lengths, code, read_word as u32, root as nat));
    let symbol = choose|symbol: int| #[trigger] h::code_prefix_matches(lengths, symbol, read_word as u32);
    linked_table_proofs::leaf_consumption(alphabet, lengths, code, read_word as u32, root as nat, symbol);
    let used = (root as int + code.bits as int) as u8;
    let source = bit_specs::buffered_bits(before, count) + pending;
    bit_proofs::numeric_field(read_word, read_count, used, source, pending.skip(8 * advanced as int));
    let masked = read_word & (((1u64 << used) - 1) as u64);
    huffman_lookahead::peek_root_index(read_word, used as u32, masked);
    assert(model::source_prefix(lengths, symbol, source));
}

pub(crate) proof fn returned_entry(
    table: Seq<Code>, width: usize, literals: bool,
    before: u64, count: u8, pending: Seq<bool>, advanced: nat, word: u64, final_count: u8,
    code: Code, root: u8,
) -> (index: int)
    requires crate::payload_symbol_specs::ready(table, width, literals),
        model::result(table, width, literals, before, count,
            pending, advanced, word, final_count, Some((code, root))),
    ensures 0 <= index < table.len(), table[index] == code,
{
    let (read_word, read_count) = choose|read_word: u64, read_count: u8|
        #[trigger] model::path(table, width, literals, before, count,
            pending, advanced, word, final_count, Some((code, root)), read_word, read_count);
    crate::payload_symbol_proofs::returned_entry(table, width, literals, before, count,
        pending, advanced, read_word, read_count, code, root)
}

pub(crate) proof fn decoded_expected_symbol(
    alphabet: h::Alphabet, lengths: Seq<u16>, counts: Seq<u16>,
    table: Seq<Code>, width: usize, literals: bool,
    before: u64, count: u8, pending: Seq<bool>, advanced: nat, word: u64, final_count: u8,
    code: Code, root: u8, expected: int,
)
    requires h::valid_histogram(lengths, counts), h::valid_prefix(counts, 15),
        model::source_prefix(lengths, expected, bit_specs::buffered_bits(before, count) + pending),
        model::decoded(alphabet, lengths, table, width, literals, before, count,
            pending, advanced, word, final_count, Some((code, root))),
        model::result(table, width, literals, before, count,
            pending, advanced, word, final_count, Some((code, root))),
        code != root_table_specs::invalid_hole(),
    ensures lengths[expected] == root as int + code.bits as int,
        h::symbol_domain(alphabet, expected as nat),
        h::entry_meaning(alphabet, expected as nat, code.op, code.val),
        final_count as int == count as int + 8 * advanced - lengths[expected] as int,
        bit_specs::buffered_bits(word, final_count) + pending.skip(8 * advanced as int)
            == (bit_specs::buffered_bits(before, count) + pending).skip(lengths[expected] as int),
{
    decoded_source_symbol(alphabet, lengths, table, width, literals,
        before, count, pending, advanced, word, final_count, code, root);
    let source = bit_specs::buffered_bits(before, count) + pending;
    let symbol = choose|symbol: int|
        #[trigger] model::source_prefix(lengths, symbol, source)
            && lengths[symbol] == root as int + code.bits as int
            && h::symbol_domain(alphabet, symbol as nat)
            && h::entry_meaning(alphabet, symbol as nat, code.op, code.val)
            && final_count as int == count as int + 8 * advanced - lengths[symbol] as int
            && bit_specs::buffered_bits(word, final_count) + pending.skip(8 * advanced as int)
                == source.skip(lengths[symbol] as int);
    source_prefix_unique(lengths, counts, source, symbol, expected);
}

}
