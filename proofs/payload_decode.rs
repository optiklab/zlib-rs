use crate::{
    bit_proofs, bit_specs, huffman_lookahead, huffman_specs as h, linked_table_proofs,
    linked_table_specs as linked, payload_decode_specs as model, root_table_specs, Code,
};
use vstd::prelude::*;

verus! {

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

}
