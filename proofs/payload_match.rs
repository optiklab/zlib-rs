use crate::{
    bit_specs, header_state::Mode, huffman_specs as h, linked_table_specs as linked,
    payload_decode_specs as decode, payload_distance_extra_proofs,
    payload_distance_extra_specs as extra_field, payload_distance_specs as distance,
    payload_match_specs as model, payload_state_specs as state, root_table_specs, Code,
};
use vstd::arithmetic::div_mod::{lemma_mod_add_multiples_vanish, lemma_small_mod};
use vstd::prelude::*;

verus! {

pub(crate) proof fn decoded_distance_base(
    lengths: Seq<u16>, table: Seq<Code>, width: usize, used: nat,
    before: u64, count: u8, pending: Seq<bool>, advanced: nat, word: u64, final_count: u8,
    old_back: usize, old_offset: usize, old_extra: usize, back: usize, offset: usize, extra: usize,
)
    requires linked::table(h::Alphabet::Distances, lengths, width as nat, used, table),
        distance::result(table, width, before, count, pending, advanced, word, final_count,
            old_back, old_offset, old_extra, back, offset, extra, Some(Mode::DistExt)),
    ensures exists|symbol: nat| symbol <= 29
        && #[trigger] h::distance_base(symbol) == offset && h::distance_extra(symbol) == extra,
{
    let outcome = choose|outcome: Option<(Code, u8)>|
        #[trigger] distance::path(table, width, before, count, pending, advanced, word, final_count,
            old_back, old_offset, old_extra, back, offset, extra, outcome, Some(Mode::DistExt));
    if let Some((code, root)) = outcome {
        assert(code.op & 64 == 0);
        assert(64u8 & 64u8 == 64u8) by (bit_vector);
        assert(code != root_table_specs::invalid_hole());
        assert(distance::source_relation(lengths, before, count, pending, advanced, word, final_count,
            old_back, old_offset, old_extra, back, offset, extra, Mode::DistExt));
        let symbol = choose|symbol: int|
            #[trigger] decode::source_prefix(lengths, symbol, bit_specs::buffered_bits(before, count) + pending)
                && state::distance_symbol(symbol as nat, old_offset, old_extra, offset, extra, Mode::DistExt)
                && back as int == old_back as int + lengths[symbol] as int
                && final_count as int == count as int + 8 * advanced - lengths[symbol] as int
                && bit_specs::buffered_bits(word, final_count) + pending.skip(8 * advanced as int)
                    == (bit_specs::buffered_bits(before, count) + pending).skip(lengths[symbol] as int);
        assert(symbol as nat <= 29 && h::distance_base(symbol as nat) == offset
            && h::distance_extra(symbol as nat) == extra);
    }
}

pub(crate) proof fn completed_distance_bounds(
    lengths: Seq<u16>, table: Seq<Code>, width: usize, used: nat,
    before: u64, count: u8, pending: Seq<bool>, advanced: nat, word: u64, final_count: u8,
    old_back: usize, old_offset: usize, old_extra: usize, back: usize, offset: usize, extra: usize,
    field_advanced: nat, field_word: u64, field_count: u8,
    final_offset: usize, final_back: usize, maximum: usize, strict: bool,
)
    requires linked::table(h::Alphabet::Distances, lengths, width as nat, used, table),
        distance::result(table, width, before, count, pending, advanced, word, final_count,
            old_back, old_offset, old_extra, back, offset, extra, Some(Mode::DistExt)),
        extra_field::result(word, final_count, pending.skip(8 * advanced as int), extra,
            field_advanced, field_word, field_count, offset, back, final_offset, final_back,
            maximum, strict, Some(Mode::Match)),
    ensures 1 <= final_offset <= 32768,
{
    decoded_distance_base(lengths, table, width, used, before, count, pending, advanced, word,
        final_count, old_back, old_offset, old_extra, back, offset, extra);
    let symbol = choose|symbol: nat| symbol <= 29
        && #[trigger] h::distance_base(symbol) == offset && h::distance_extra(symbol) == extra;
    let outcome = choose|outcome: Option<u16>|
        #[trigger] extra_field::path(word, final_count, pending.skip(8 * advanced as int), extra,
            field_advanced, field_word, field_count, offset, back, final_offset, final_back,
            maximum, strict, Some(Mode::Match), outcome);
    if let Some(value) = outcome {
        payload_distance_extra_proofs::distance_bounds(symbol, value);
    }
}

pub(crate) proof fn window_start(
    have: usize, next: usize, size: usize, needed: usize, start: usize, span: usize,
)
    requires model::window_valid(have, next, size), 0 < needed <= have,
        if needed > next {
            start as int == size as int - (needed as int - next)
                && span as int == needed as int - next
        } else {
            start as int == next as int - needed && span == needed
        },
    ensures size > 0, start < have, 0 < span, start as int + span <= have,
        start as int == model::window_origin(next, size, needed as nat),
        span as nat == model::smaller(needed as nat, (size as int - start) as nat),
{
    if needed > next {
        lemma_small_mod(start as nat, size as nat);
    } else {
        lemma_small_mod(start as nat, size as nat);
        lemma_mod_add_multiples_vanish(start as int, size as int);
    }
}

pub(crate) proof fn window_source(
    bytes: Seq<u8>, have: usize, next: usize, needed: usize, start: usize, count: usize,
)
    requires bytes.len() <= usize::MAX,
        model::window_valid(have, next, bytes.len() as usize),
        0 < needed <= have,
        start as int == model::window_origin(next, bytes.len() as usize, needed as nat),
        count <= needed, start as int + count <= bytes.len(),
    ensures forall|i: int| 0 <= i < count ==>
        #[trigger] bytes[start as int + i]
            == model::window_history(bytes, have, next)[have as int - needed + i],
{
    let size = bytes.len() as int;
    assert(size > 0);
    assert forall|i: int| 0 <= i < count implies
        #[trigger] bytes[start as int + i]
            == model::window_history(bytes, have, next)[have as int - needed + i] by {
        let raw = next as int + size - needed;
        if needed > next {
            lemma_small_mod(raw as nat, size as nat);
            lemma_small_mod((raw + i) as nat, size as nat);
        } else {
            lemma_small_mod((next as int - needed) as nat, size as nat);
            lemma_mod_add_multiples_vanish(next as int - needed, size);
            lemma_small_mod((start as int + i) as nat, size as nat);
            lemma_mod_add_multiples_vanish(start as int + i, size);
        }
    }
}

}
