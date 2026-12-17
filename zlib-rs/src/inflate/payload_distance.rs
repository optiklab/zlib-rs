#![forbid(unsafe_code)]

#[cfg(not(verus_keep_ghost))]
use super::{header_state::Mode, payload_decode, payload_state};
use crate::Code;
#[cfg(verus_keep_ghost)]
use crate::{
    bit_specs, header_state::Mode, huffman_specs as h, linked_table_specs as linked,
    payload_decode, payload_decode_specs as decode, payload_distance_proofs,
    payload_distance_specs as model, payload_state, payload_symbol_specs, root_table_specs,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[allow(clippy::too_many_arguments)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires payload_symbol_specs::ready(table@, width, false), *old(count) <= 64,
        *old(back) <= 30,
        bit_specs::cached_suffix(*old(word), *old(count), bit_specs::input_bits(input@)),
    ensures result.0 <= input.len(), result.0 <= 2, *final(count) <= 64,
        *final(count) <= *old(count) || *final(count) <= 22,
        *old(back) <= *final(back) <= *old(back) as int + 15,
        model::result(table@, width, *old(word), *old(count), bit_specs::input_bits(input@),
            result.0 as nat, *final(word), *final(count), *old(back), *old(offset), *old(extra),
            *final(back), *final(offset), *final(extra), result.1),
        bit_specs::cached_suffix(*final(word), *final(count), bit_specs::input_bits(input@).skip(8 * result.0 as int)),
        bit_specs::cached_suffix(*old(word), *old(count), Seq::empty()) ==>
            bit_specs::cached_suffix(*final(word), *final(count), Seq::empty()),
        *old(count) as int + 8 * input.len() >= 15 ==> result.1.is_some(),
        forall|lengths: Seq<u16>, used: nat|
            #[trigger] linked::table(h::Alphabet::Distances, lengths, width as nat, used, table@)
                ==> (forall|symbol: int| #[trigger] decode::source_prefix(lengths, symbol,
                    bit_specs::buffered_bits(*old(word), *old(count)) + bit_specs::input_bits(input@))
                    ==> result.1.is_some()),
        match result.1 {
            Some(mode) => matches!(mode, Mode::Bad | Mode::DistExt),
            None => result.0 == input.len() && *final(back) == *old(back)
                && *final(offset) == *old(offset) && *final(extra) == *old(extra)
                && *final(count) < 15,
        },
))]
pub(crate) fn read_distance(
    word: &mut u64,
    count: &mut u8,
    input: &[u8],
    table: &[Code],
    width: usize,
    back: &mut usize,
    offset: &mut usize,
    extra: &mut usize,
) -> (usize, Option<Mode>) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before = *word;
        let ghost before_count = *count;
        let ghost pending = bit_specs::input_bits(input@);
        let ghost old_back = *back;
        let ghost old_offset = *offset;
        let ghost old_extra = *extra;
    }
    let (advanced, outcome) =
        payload_decode::read_and_consume(word, count, input, table, width, false);
    // Keep exact outcome variants visible to the metadata and source proofs.
    #[allow(clippy::manual_map)]
    let mode = match outcome {
        Some((code, root)) => {
            *back += root as usize + code.bits as usize;
            Some(payload_state::distance_step(code, offset, extra))
        }
        None => None,
    };
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|lengths: Seq<u16>, used: nat|
            #[trigger] linked::table(h::Alphabet::Distances, lengths, width as nat, used, table@) implies
                decode::decoded(h::Alphabet::Distances, lengths, table@, width, false, before, before_count,
                    pending, advanced as nat, *word, *count, outcome)
                    && match (outcome, mode) {
                        (Some((code, root)), Some(next)) => code != root_table_specs::invalid_hole() ==>
                            model::source_relation(lengths, before, before_count, pending,
                                advanced as nat, *word, *count, old_back, old_offset, old_extra,
                                *back, *offset, *extra, next),
                        _ => true,
                    } by {
            if let (Some((code, root)), Some(next)) = (outcome, mode) {
                if code != root_table_specs::invalid_hole() {
                    payload_distance_proofs::source_step(lengths, table@, width, before, before_count,
                        pending, advanced as nat, *word, *count, code, root, old_back, old_offset,
                        old_extra, *back, *offset, *extra, next);
                }
            }
        }
        assert(model::path(table@, width, before, before_count, pending, advanced as nat,
            *word, *count, old_back, old_offset, old_extra, *back, *offset, *extra, outcome, mode));
    }
    (advanced, mode)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_distance_preserves_partial_metadata_and_counts_root_and_leaf_once() {
        let direct = Code {
            op: 16,
            bits: 1,
            val: 1,
        };
        let link = Code {
            op: 1,
            bits: 1,
            val: 2,
        };
        let child = Code {
            op: 17,
            bits: 1,
            val: 5,
        };
        let invalid = Code {
            op: 64,
            bits: 1,
            val: 0,
        };
        let table = [direct, link, child, invalid];
        let (mut word, mut count) = (1, 1);
        let (mut back, mut offset, mut extra) = (20, 777, 888);
        let (advanced, mode) = read_distance(
            &mut word,
            &mut count,
            &[],
            &table,
            1,
            &mut back,
            &mut offset,
            &mut extra,
        );
        assert!(mode.is_none());
        assert_eq!(
            (advanced, word, count, back, offset, extra),
            (0, 1, 1, 20, 777, 888)
        );
        let (advanced, mode) = read_distance(
            &mut word,
            &mut count,
            &[0],
            &table,
            1,
            &mut back,
            &mut offset,
            &mut extra,
        );
        assert!(matches!(mode, Some(Mode::DistExt)));
        assert_eq!(
            (advanced, word, count, back, offset, extra),
            (1, 0, 7, 22, 5, 1)
        );
        word = 3;
        count = 2;
        let (advanced, mode) = read_distance(
            &mut word,
            &mut count,
            &[],
            &table,
            1,
            &mut back,
            &mut offset,
            &mut extra,
        );
        assert!(matches!(mode, Some(Mode::Bad)));
        assert_eq!(
            (advanced, word, count, back, offset, extra),
            (0, 0, 0, 24, 5, 1)
        );
    }
}
