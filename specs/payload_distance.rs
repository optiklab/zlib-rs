use crate::{
    bit_specs, header_state::Mode, huffman_specs as h, linked_table_specs as linked,
    payload_decode_specs as decode, payload_state_specs as state, root_table_specs, Code,
};
use vstd::prelude::*;

verus! {

// DEFLATE RFC 1951 section 3.2.5: Implementation accounting helper adding the consumed distance-code width.
pub(crate) open spec fn advance_back(old_back: usize, code: Code, root: u8, back: usize) -> bool {
    back as int == old_back as int + root as int + code.bits as int
}

// DEFLATE RFC 1951 sections 3.1.1, 3.2.2, and 3.2.5: Relate a distance symbol's input prefix to implementation state and remaining bits.
pub(crate) open spec fn source_relation(
    lengths: Seq<u16>, before: u64, count: u8, pending: Seq<bool>,
    advanced: nat, word: u64, final_count: u8, old_back: usize, old_offset: usize, old_extra: usize,
    back: usize, offset: usize, extra: usize, mode: Mode,
) -> bool {
    exists|symbol: int|
        #[trigger] decode::source_prefix(lengths, symbol, bit_specs::buffered_bits(before, count) + pending)
            && state::distance_symbol(symbol as nat, old_offset, old_extra, offset, extra, mode)
            && back as int == old_back as int + lengths[symbol] as int
            && final_count as int == count as int + 8 * advanced - lengths[symbol] as int
            && bit_specs::buffered_bits(word, final_count) + pending.skip(8 * advanced as int)
                == (bit_specs::buffered_bits(before, count) + pending).skip(lengths[symbol] as int)
}

// DEFLATE RFC 1951 sections 3.2.2 and 3.2.5: Connect implementation distance lookup and state changes to canonical distance symbols.
pub(crate) open spec fn path(
    table: Seq<Code>, width: usize, before: u64, count: u8, pending: Seq<bool>,
    advanced: nat, word: u64, final_count: u8, old_back: usize, old_offset: usize, old_extra: usize,
    back: usize, offset: usize, extra: usize, outcome: Option<(Code, u8)>, mode: Option<Mode>,
) -> bool {
    decode::result(table, width, false, before, count, pending, advanced, word, final_count, outcome)
        && match (outcome, mode) {
            (None, None) => back == old_back && offset == old_offset && extra == old_extra,
            (Some((code, root)), Some(next)) => advance_back(old_back, code, root, back)
                && state::distance(code, old_offset, old_extra, offset, extra, next),
            _ => false,
        }
        && forall|lengths: Seq<u16>, used: nat|
            #[trigger] linked::table(h::Alphabet::Distances, lengths, width as nat, used, table) ==>
                decode::decoded(h::Alphabet::Distances, lengths, table, width, false, before, count,
                    pending, advanced, word, final_count, outcome)
                    && match (outcome, mode) {
                        (Some((code, root)), Some(next)) => code != root_table_specs::invalid_hole() ==>
                            source_relation(lengths, before, count, pending, advanced, word, final_count,
                                old_back, old_offset, old_extra, back, offset, extra, next),
                        _ => true,
                    }
}

// DEFLATE RFC 1951 sections 3.2.2 and 3.2.5: Model distance decoding or input suspension with implementation buffer and counter bounds.
pub(crate) open spec fn result(
    table: Seq<Code>, width: usize, before: u64, count: u8, pending: Seq<bool>,
    advanced: nat, word: u64, final_count: u8, old_back: usize, old_offset: usize, old_extra: usize,
    back: usize, offset: usize, extra: usize, mode: Option<Mode>,
) -> bool {
    count <= 64 && old_back <= 30 && exists|outcome: Option<(Code, u8)>|
        #[trigger] path(table, width, before, count, pending, advanced, word, final_count,
            old_back, old_offset, old_extra, back, offset, extra, outcome, mode)
}

}
