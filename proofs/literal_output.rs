use crate::{
    bit_specs, header_state::Mode, huffman_specs as h, linked_table_specs as linked,
    literal_output_specs as model, payload_decode_specs as decode, payload_state_specs as state,
    root_table_specs, Code,
};
use core::mem::MaybeUninit;
use vstd::prelude::*;
use vstd::std_specs::maybe_uninit::MaybeUninitAdditionalSpecFns;

verus! {

pub(crate) proof fn storage_frame(
    before: Seq<MaybeUninit<u8>>, filled: nat, byte: u8,
    after: Seq<MaybeUninit<u8>>, final_filled: nat,
)
    requires model::write(before, filled, byte, after, final_filled),
    ensures after.take(filled as int) == before.take(filled as int),
        after.skip(final_filled as int) == before.skip(final_filled as int),
{
    assert(after.take(filled as int) =~= before.take(filled as int));
    assert(after.skip(final_filled as int) =~= before.skip(final_filled as int));
}

pub(crate) proof fn append(
    before: Seq<MaybeUninit<u8>>, filled: nat, byte: u8,
    after: Seq<MaybeUninit<u8>>, final_filled: nat,
)
    requires model::write(before, filled, byte, after, final_filled),
    ensures model::prefix(after, final_filled) == model::prefix(before, filled).push(byte),
        model::initialized(before, filled) ==> model::initialized(after, final_filled),
{
    assert(model::prefix(after, final_filled) =~= model::prefix(before, filled).push(byte));
    if model::initialized(before, filled) {
        assert forall|i: int| 0 <= i < final_filled implies
            #[trigger] after[i].as_option().is_some() by {
            if i != filled {
                assert(after[i] == before[i]);
            }
        }
    }
}

pub(crate) proof fn decoded_literal_byte(
    lengths: Seq<u16>, table: Seq<Code>, width: usize, used: nat,
    before: u64, count: u8, pending: Seq<bool>, advanced: nat, word: u64, final_count: u8,
    old_length: usize, old_extra: usize, back: usize, length: usize, extra: usize,
)
    requires linked::table(h::Alphabet::LiteralLengths, lengths, width as nat, used, table),
        state::literal_read(table, width, before, count, pending, advanced, word, final_count,
            old_length, old_extra, back, length, extra, Some(Mode::Lit)),
    ensures length < 256,
        decode::source_prefix(lengths, length as int, bit_specs::buffered_bits(before, count) + pending),
{
    let outcome = choose|outcome: Option<(Code, u8)>|
        #[trigger] state::literal_read_path(table, width, before, count, pending, advanced, word,
            final_count, old_length, old_extra, back, length, extra, outcome, Some(Mode::Lit));
    if let Some((code, root)) = outcome {
        assert(code.op == 0);
        assert(code != root_table_specs::invalid_hole());
        let symbol = choose|symbol: int|
            #[trigger] decode::source_prefix(lengths, symbol, bit_specs::buffered_bits(before, count) + pending)
                && lengths[symbol] == root as int + code.bits as int
                && state::literal_symbol(symbol as nat, lengths[symbol] as nat, old_extra,
                    back, length, extra, Mode::Lit)
                && final_count as int == count as int + 8 * advanced - lengths[symbol] as int
                && bit_specs::buffered_bits(word, final_count) + pending.skip(8 * advanced as int)
                    == (bit_specs::buffered_bits(before, count) + pending).skip(lengths[symbol] as int);
        assert(symbol == length && symbol < 256);
    }
}

}
