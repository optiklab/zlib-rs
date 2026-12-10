use crate::{
    bit_specs, header_state::Mode, huffman_specs as h, linked_table_specs as linked,
    payload_decode_specs as decode, root_table_specs, Code,
};
use vstd::prelude::*;

verus! {

// DEFLATE RFC 1951 sections 3.2.3 and 3.2.5: Map implementation literal/length entry flags to decoder modes, values, and counters.
pub(crate) open spec fn literal(
    code: Code, root: u8, old_extra: usize, back: usize, length: usize, extra: usize, mode: Mode,
) -> bool {
    length == code.val && if code.op == 0 {
        mode == Mode::Lit && back == root as int + code.bits && extra == old_extra
    } else if code.op & 32 != 0 {
        mode == Mode::Type && back == usize::MAX && extra == old_extra
    } else if code.op & 64 != 0 {
        mode == Mode::Bad && back == root as int + code.bits && extra == old_extra
    } else {
        mode == Mode::LenExt && back == root as int + code.bits && extra == code.op & 15
    }
}

// DEFLATE RFC 1951 section 3.2.5: Map implementation distance entry flags to the base distance, extra width, or invalid-code mode.
pub(crate) open spec fn distance(
    code: Code, old_offset: usize, old_extra: usize, offset: usize, extra: usize, mode: Mode,
) -> bool {
    if code.op & 64 != 0 {
        mode == Mode::Bad && offset == old_offset && extra == old_extra
    } else {
        mode == Mode::DistExt && offset == code.val && extra == code.op & 15
    }
}

// RFC 1951 section 3.2.5: interpretation is expressed by symbol numbers, not op flags.
// DEFLATE RFC 1951 sections 3.2.3 and 3.2.5: Interpret literal, end-of-block, length, and reserved symbols in implementation decoder state.
pub(crate) open spec fn literal_symbol(
    symbol: nat, used: nat, old_extra: usize,
    back: usize, length: usize, extra: usize, mode: Mode,
) -> bool {
    symbol <= 287 && if symbol < 256 {
        mode == Mode::Lit && length == symbol && back == used && extra == old_extra
    } else if symbol == 256 {
        mode == Mode::Type && length == 0 && back == usize::MAX && extra == old_extra
    } else if symbol <= 285 {
        mode == Mode::LenExt && length == h::length_base(symbol)
            && extra == h::length_extra(symbol) && back == used
    } else {
        mode == Mode::Bad && length == 0 && back == used && extra == old_extra
    }
}

// DEFLATE RFC 1951 section 3.2.5: Interpret valid and reserved distance symbols in implementation decoder state.
pub(crate) open spec fn distance_symbol(
    symbol: nat, old_offset: usize, old_extra: usize, offset: usize, extra: usize, mode: Mode,
) -> bool {
    symbol <= 31 && if symbol <= 29 {
        mode == Mode::DistExt && offset == h::distance_base(symbol)
            && extra == h::distance_extra(symbol)
    } else {
        mode == Mode::Bad && offset == old_offset && extra == old_extra
    }
}

// DEFLATE RFC 1951 sections 3.2.2 and 3.2.5: Relate implementation literal/length lookup and state changes to canonical input symbols.
pub(crate) open spec fn literal_read_path(
    table: Seq<Code>, width: usize, before: u64, count: u8, pending: Seq<bool>,
    advanced: nat, word: u64, final_count: u8, old_length: usize, old_extra: usize,
    back: usize, length: usize, extra: usize, outcome: Option<(Code, u8)>, mode: Option<Mode>,
) -> bool {
    decode::result(table, width, true, before, count, pending, advanced, word, final_count, outcome)
        && match (outcome, mode) {
            (None, None) => back == 0 && length == old_length && extra == old_extra,
            (Some((code, root)), Some(next)) => literal(code, root, old_extra, back, length, extra, next),
            _ => false,
        }
        && forall|lengths: Seq<u16>, used: nat|
            #[trigger] linked::table(h::Alphabet::LiteralLengths, lengths, width as nat, used, table) ==>
                decode::decoded(h::Alphabet::LiteralLengths, lengths, table, width, true, before, count,
                    pending, advanced, word, final_count, outcome)
                    && match (outcome, mode) {
                        (Some((code, root)), Some(next)) => code != root_table_specs::invalid_hole() ==>
                            exists|symbol: int|
                                #[trigger] decode::source_prefix(lengths, symbol,
                                    bit_specs::buffered_bits(before, count) + pending)
                                    && lengths[symbol] == root as int + code.bits as int
                                    && literal_symbol(symbol as nat, lengths[symbol] as nat, old_extra,
                                        back, length, extra, next)
                                    && final_count as int == count as int + 8 * advanced - lengths[symbol] as int
                                    && bit_specs::buffered_bits(word, final_count) + pending.skip(8 * advanced as int)
                                        == (bit_specs::buffered_bits(before, count) + pending).skip(lengths[symbol] as int),
                        _ => true,
                    }
}

// DEFLATE RFC 1951 sections 3.2.2 and 3.2.5: Require an implementation literal/length read path through decoding or input suspension.
pub(crate) open spec fn literal_read(
    table: Seq<Code>, width: usize, before: u64, count: u8, pending: Seq<bool>,
    advanced: nat, word: u64, final_count: u8, old_length: usize, old_extra: usize,
    back: usize, length: usize, extra: usize, mode: Option<Mode>,
) -> bool {
    exists|outcome: Option<(Code, u8)>| #[trigger] literal_read_path(table, width, before, count,
        pending, advanced, word, final_count, old_length, old_extra, back, length, extra, outcome, mode)
}

}
