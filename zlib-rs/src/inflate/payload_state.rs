#![forbid(unsafe_code)]

#[cfg(not(verus_keep_ghost))]
use super::{header_state::Mode, payload_decode};
use crate::Code;
#[cfg(verus_keep_ghost)]
use crate::{
    bit_specs, header_state::Mode, huffman_specs as h, linked_table_specs as linked,
    payload_decode, payload_decode_specs as decode, payload_state_proofs,
    payload_state_specs as model, payload_symbol_specs, root_table_specs,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures model::literal(code, root, *old(extra), *final(back), *final(length), *final(extra), result),
        forall|symbol: nat| #[trigger] h::entry_meaning(h::Alphabet::LiteralLengths, symbol, code.op, code.val)
            && h::symbol_domain(h::Alphabet::LiteralLengths, symbol) ==>
                model::literal_symbol(symbol, root as nat + code.bits as nat, *old(extra),
                    *final(back), *final(length), *final(extra), result),
))]
pub(crate) fn literal_step(
    code: Code,
    root: u8,
    back: &mut usize,
    length: &mut usize,
    extra: &mut usize,
) -> Mode {
    #[cfg(verus_keep_ghost)]
    proof_decl! { let ghost old_extra = *extra; }
    #[cfg(verus_keep_ghost)]
    proof! {
        let op = code.op;
        assert(32u8 & op == op & 32u8) by (bit_vector);
    }
    *back = root as usize + code.bits as usize;
    *length = code.val as usize;
    let mode = if code.op == 0 {
        Mode::Lit
    } else if code.op & 32 != 0 {
        *back = usize::MAX;
        Mode::Type
    } else if code.op & 64 != 0 {
        Mode::Bad
    } else {
        *extra = (code.op & 15) as usize;
        Mode::LenExt
    };
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|symbol: nat| #[trigger] h::entry_meaning(h::Alphabet::LiteralLengths, symbol, code.op, code.val)
            && h::symbol_domain(h::Alphabet::LiteralLengths, symbol) implies
                model::literal_symbol(symbol, root as nat + code.bits as nat, old_extra,
                    *back, *length, *extra, mode) by {
            payload_state_proofs::literal_symbol(symbol, code, root, old_extra, *back, *length, *extra, mode);
        }
    }
    mode
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures model::distance(code, *old(offset), *old(extra), *final(offset), *final(extra), result),
        forall|symbol: nat| #[trigger] h::entry_meaning(h::Alphabet::Distances, symbol, code.op, code.val)
            && h::symbol_domain(h::Alphabet::Distances, symbol) ==>
                model::distance_symbol(symbol, *old(offset), *old(extra), *final(offset), *final(extra), result),
))]
pub(crate) fn distance_step(code: Code, offset: &mut usize, extra: &mut usize) -> Mode {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost old_offset = *offset;
        let ghost old_extra = *extra;
    }
    let mode = if code.op & 64 != 0 {
        Mode::Bad
    } else {
        *offset = code.val as usize;
        *extra = (code.op & 15) as usize;
        Mode::DistExt
    };
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|symbol: nat| #[trigger] h::entry_meaning(h::Alphabet::Distances, symbol, code.op, code.val)
            && h::symbol_domain(h::Alphabet::Distances, symbol) implies
                model::distance_symbol(symbol, old_offset, old_extra, *offset, *extra, mode) by {
            payload_state_proofs::distance_symbol(symbol, code, old_offset, old_extra, *offset, *extra, mode);
        }
    }
    mode
}

#[inline]
#[allow(clippy::too_many_arguments)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires payload_symbol_specs::ready(table@, width, true), *old(count) <= 64,
        bit_specs::cached_suffix(*old(word), *old(count), bit_specs::input_bits(input@)),
    ensures result.0 <= input.len(), result.0 <= 2, *final(count) <= 64,
        *final(count) <= *old(count) || *final(count) <= 22,
        model::literal_read(table@, width, *old(word), *old(count), bit_specs::input_bits(input@),
            result.0 as nat, *final(word), *final(count), *old(length), *old(extra),
            *final(back), *final(length), *final(extra), result.1),
        bit_specs::cached_suffix(*final(word), *final(count), bit_specs::input_bits(input@).skip(8 * result.0 as int)),
        bit_specs::cached_suffix(*old(word), *old(count), Seq::empty()) ==>
            bit_specs::cached_suffix(*final(word), *final(count), Seq::empty()),
        *old(count) as int + 8 * input.len() >= 15 ==> result.1.is_some(),
        forall|lengths: Seq<u16>, used: nat|
            #[trigger] linked::table(h::Alphabet::LiteralLengths, lengths, width as nat, used, table@)
                ==> (forall|symbol: int| #[trigger] decode::source_prefix(lengths, symbol,
                    bit_specs::buffered_bits(*old(word), *old(count)) + bit_specs::input_bits(input@))
                    ==> result.1.is_some()),
        match result.1 {
            Some(mode) => matches!(mode, Mode::Lit | Mode::Type | Mode::Bad | Mode::LenExt),
            None => result.0 == input.len() && *final(back) == 0
                && *final(length) == *old(length) && *final(extra) == *old(extra)
                && *final(count) < 15,
        },
))]
pub(crate) fn read_literal(
    word: &mut u64,
    count: &mut u8,
    input: &[u8],
    table: &[Code],
    width: usize,
    back: &mut usize,
    length: &mut usize,
    extra: &mut usize,
) -> (usize, Option<Mode>) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before = *word;
        let ghost before_count = *count;
        let ghost pending = bit_specs::input_bits(input@);
        let ghost old_length = *length;
        let ghost old_extra = *extra;
    }
    *back = 0;
    let (advanced, outcome) =
        payload_decode::read_and_consume(word, count, input, table, width, true);
    // Keep the exact variant relation available without a closure contract.
    #[allow(clippy::manual_map)]
    let mode = match outcome {
        Some((code, root)) => Some(literal_step(code, root, back, length, extra)),
        None => None,
    };
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|lengths: Seq<u16>, used: nat|
            #[trigger] linked::table(h::Alphabet::LiteralLengths, lengths, width as nat, used, table@) implies
                decode::decoded(h::Alphabet::LiteralLengths, lengths, table@, width, true, before, before_count,
                    pending, advanced as nat, *word, *count, outcome)
                    && match (outcome, mode) {
                        (Some((code, root)), Some(next)) => code != root_table_specs::invalid_hole() ==>
                            exists|symbol: int|
                                #[trigger] decode::source_prefix(lengths, symbol,
                                    bit_specs::buffered_bits(before, before_count) + pending)
                                    && lengths[symbol] == root as int + code.bits as int
                                    && model::literal_symbol(symbol as nat, lengths[symbol] as nat, old_extra,
                                        *back, *length, *extra, next)
                                    && *count as int == before_count as int + 8 * advanced as int - lengths[symbol] as int
                                    && bit_specs::buffered_bits(*word, *count) + pending.skip(8 * advanced as int)
                                        == (bit_specs::buffered_bits(before, before_count) + pending).skip(lengths[symbol] as int),
                        _ => true,
                    } by {
            if let (Some((code, root)), Some(next)) = (outcome, mode) {
                if code != root_table_specs::invalid_hole() {
                    payload_state_proofs::decoded_literal(lengths, table@, width, before, before_count,
                        pending, advanced as nat, *word, *count, code, root, old_extra, *back, *length, *extra, next);
                }
            }
        }
        assert(model::literal_read_path(table@, width, before, before_count, pending,
            advanced as nat, *word, *count, old_length, old_extra, *back, *length, *extra, outcome, mode));
    }
    (advanced, mode)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_state_literal_read_frames_suspension_and_consumes_before_interpretation() {
        let literal = Code {
            op: 0,
            bits: 1,
            val: 65,
        };
        let link = Code {
            op: 1,
            bits: 1,
            val: 2,
        };
        let eob = Code {
            op: 96,
            bits: 1,
            val: 0,
        };
        let length_code = Code {
            op: 21,
            bits: 1,
            val: 227,
        };
        let table = [literal, link, eob, length_code];
        let (mut word, mut count) = (1, 1);
        let (mut back, mut length, mut extra) = (777, 888, 999);
        let (advanced, mode) = read_literal(
            &mut word,
            &mut count,
            &[],
            &table,
            1,
            &mut back,
            &mut length,
            &mut extra,
        );
        assert_eq!(
            (advanced, word, count, back, length, extra),
            (0, 1, 1, 0, 888, 999)
        );
        assert!(mode.is_none());
        let (advanced, mode) = read_literal(
            &mut word,
            &mut count,
            &[1, 0xee],
            &table,
            1,
            &mut back,
            &mut length,
            &mut extra,
        );
        assert_eq!(
            (advanced, word, count, back, length, extra),
            (1, 0, 7, 2, 227, 5)
        );
        assert!(matches!(mode, Some(Mode::LenExt)));
        word = 1;
        count = 2;
        let (advanced, mode) = read_literal(
            &mut word,
            &mut count,
            &[],
            &table,
            1,
            &mut back,
            &mut length,
            &mut extra,
        );
        assert_eq!(
            (advanced, word, count, back, length, extra),
            (0, 0, 0, usize::MAX, 0, 5)
        );
        assert!(matches!(mode, Some(Mode::Type)));
    }

    #[test]
    fn payload_state_prioritizes_eob_and_preserves_unused_metadata() {
        let mut back = 777;
        let mut length = 888;
        let mut extra = 999;
        let eob = Code {
            op: 96,
            bits: 7,
            val: 0,
        };
        assert!(matches!(
            literal_step(eob, 0, &mut back, &mut length, &mut extra),
            Mode::Type
        ));
        assert_eq!((back, length, extra), (usize::MAX, 0, 999));
        let literal = Code {
            op: 0,
            bits: 8,
            val: 65,
        };
        assert!(matches!(
            literal_step(literal, 1, &mut back, &mut length, &mut extra),
            Mode::Lit
        ));
        assert_eq!((back, length, extra), (9, 65, 999));
        let length_code = Code {
            op: 21,
            bits: 4,
            val: 227,
        };
        assert!(matches!(
            literal_step(length_code, 9, &mut back, &mut length, &mut extra),
            Mode::LenExt
        ));
        assert_eq!((back, length, extra), (13, 227, 5));
        let reserved = Code {
            op: 64,
            bits: 1,
            val: 0,
        };
        assert!(matches!(
            literal_step(reserved, 0, &mut back, &mut length, &mut extra),
            Mode::Bad
        ));
        assert_eq!((back, length, extra), (1, 0, 5));
        let mut offset = 123;
        assert!(matches!(
            distance_step(reserved, &mut offset, &mut extra),
            Mode::Bad
        ));
        assert_eq!((offset, extra), (123, 5));
        let distance = Code {
            op: 29,
            bits: 5,
            val: 24577,
        };
        assert!(matches!(
            distance_step(distance, &mut offset, &mut extra),
            Mode::DistExt
        ));
        assert_eq!((offset, extra), (24577, 13));
    }
}
