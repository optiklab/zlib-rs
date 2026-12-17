use crate::{
    bit_specs as bits, encoder_history_specs as history, encoder_match_specs as mapping,
    encoder_payload_specs as fields, encoder_symbol_specs as storage, huffman_specs as h,
    payload_decode_specs as decode, payload_history_specs as model,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn codeword_source(values: Seq<u16>, counts: Seq<u16>, symbol: int)
    requires h::valid_histogram(values, counts), h::valid_prefix(counts, 15),
        0 <= symbol < values.len(), 1 <= values[symbol] <= 15,
    ensures decode::source_prefix(values, symbol, fields::codeword(values, symbol)),
        fields::codeword(values, symbol).len() == values[symbol],
        bits::low_first_value(fields::codeword(values, symbol)) == h::canonical_prefix(values, symbol),
{
    crate::encoder_payload_proofs::wire_prefix(values, counts, symbol);
    let word = fields::codeword(values, symbol);
    assert(word.len() == values[symbol]);
    assert(bits::low_first_value(word) == h::canonical_prefix(values, symbol));
    assert(word.take(values[symbol] as int) =~= word);
}

pub(crate) proof fn length_source(values: Seq<u16>, counts: Seq<u16>, offset: u8, source: Seq<bool>)
    -> (symbol: nat)
    requires h::valid_histogram(values, counts), h::valid_prefix(counts, 15),
        fields::length_field(values, offset, source),
    ensures 257 <= symbol <= 285, decode::source_prefix(values, symbol as int, source),
        source.len() == values[symbol as int] + h::length_extra(symbol),
        crate::payload_extra_specs::length_value(
            symbol, source.skip(values[symbol as int] as int), (offset as nat + 3) as usize),
{
    hide(h::valid_histogram);
    hide(h::valid_prefix);
    hide(fields::codeword);
    let code = choose|code: nat| #[trigger] mapping::length_cell(offset as int, code)
        && code + 257 < values.len() && 1 <= values[(code + 257) as int] <= 15
        && source.len() == values[(code + 257) as int] + h::length_extra(code + 257)
        && source.take(values[(code + 257) as int] as int) == fields::codeword(values, (code + 257) as int)
        && h::length_base(code + 257)
            + bits::low_first_value(source.skip(values[(code + 257) as int] as int)) == offset as int + 3;
    codeword_source(values, counts, (code + 257) as int);
    let extra = source.skip(values[(code + 257) as int] as int);
    assert(extra.take(h::length_extra(code + 257) as int) =~= extra);
    code + 257
}

pub(crate) proof fn distance_source(values: Seq<u16>, counts: Seq<u16>, offset: u16, source: Seq<bool>)
    -> (symbol: nat)
    requires h::valid_histogram(values, counts), h::valid_prefix(counts, 15),
        fields::distance_field(values, offset, source),
    ensures symbol <= 29, decode::source_prefix(values, symbol as int, source),
        source.len() == values[symbol as int] + h::distance_extra(symbol),
        crate::payload_distance_extra_specs::distance_value(
            symbol, source.skip(values[symbol as int] as int), offset as usize),
{
    hide(h::valid_histogram);
    hide(h::valid_prefix);
    hide(fields::codeword);
    let code = choose|code: nat| #[trigger] mapping::distance_value(offset as int, code)
        && code < values.len() && 1 <= values[code as int] <= 15
        && source.len() == values[code as int] + h::distance_extra(code)
        && source.take(values[code as int] as int) == fields::codeword(values, code as int)
        && h::distance_base(code)
            + bits::low_first_value(source.skip(values[code as int] as int)) == offset;
    codeword_source(values, counts, code as int);
    let extra = source.skip(values[code as int] as int);
    assert(extra.take(h::distance_extra(code) as int) =~= extra);
    code
}

pub(crate) proof fn copy_output(before: Seq<u8>, token: (u16, u8))
    requires 1 <= token.0 <= 32768, token.0 <= before.len(),
    ensures model::copied(before, token.0 as nat, token.1 as nat + 3) == history::append(before, token),
{
    hide(crate::match_copy_specs::repeated);
}

pub(crate) proof fn record(
    literals: Seq<u16>, distances: Seq<u16>, literal_counts: Seq<u16>, distance_counts: Seq<u16>,
    token: (u16, u8), source: Seq<bool>, before: Seq<u8>,
)
    requires h::valid_histogram(literals, literal_counts), h::valid_prefix(literal_counts, 15),
        h::valid_histogram(distances, distance_counts), h::valid_prefix(distance_counts, 15),
        fields::record_field(literals, distances, token, source),
        history::record_valid(before, token),
    ensures source.len() > 0,
        model::record(literals, distances, source, before, history::append(before, token)),
{
    hide(h::valid_histogram);
    hide(h::valid_prefix);
    hide(fields::codeword);
    hide(model::record);
    hide(model::copied);
    hide(crate::match_copy_specs::repeated);
    if token.0 == 0 {
        let byte = token.1;
        assert(byte ^ 0u8 == byte) by (bit_vector);
        codeword_source(literals, literal_counts, token.1 as int);
        assert(decode::source_prefix(literals, token.1 as int, source));
        reveal(model::record);
    } else {
        let (left, right) = choose|left: Seq<bool>, right: Seq<bool>|
            #[trigger] fields::length_field(literals, token.1, left)
                && #[trigger] fields::distance_field(distances, token.0, right) && source == left + right;
        let ls = length_source(literals, literal_counts, token.1, left);
        let ds = distance_source(distances, distance_counts, token.0, right);
        let count = (token.1 as nat + 3) as usize;
        let offset = token.0 as usize;
        copy_output(before, token);
        assert(crate::payload_extra_specs::length_value(
            ls, left.skip(literals[ls as int] as int), count));
        assert(crate::payload_distance_extra_specs::distance_value(
            ds, right.skip(distances[ds as int] as int), offset));
        reveal(model::record);
        assert(model::record(literals, distances, source, before, history::append(before, token)));
    }
}

pub(crate) proof fn append(
    literals: Seq<u16>, distances: Seq<u16>, left: Seq<bool>, right: Seq<bool>,
    before: Seq<u8>, middle: Seq<u8>, after: Seq<u8>,
)
    requires model::prefix(literals, distances, left, before, middle),
        model::record(literals, distances, right, middle, after), right.len() > 0,
    ensures model::prefix(literals, distances, left + right, before, after),
{
    hide(model::record);
    let source = left + right;
    assert(source.take(left.len() as int) == left);
    assert(source.skip(left.len() as int) == right);
    assert(model::prefix(literals, distances, source.take(left.len() as int), before, middle));
    assert(model::record(literals, distances, source.skip(left.len() as int), middle, after));
    reveal_with_fuel(model::prefix, 2);
}

pub(crate) proof fn record_extent(
    literals: Seq<u16>, distances: Seq<u16>, source: Seq<bool>,
    before: Seq<u8>, after: Seq<u8>,
)
    requires model::record(literals, distances, source, before, after),
    ensures source.len() > 0, after.len() > before.len(),
{
}

pub(crate) proof fn record_symbol(
    literals: Seq<u16>, distances: Seq<u16>, source: Seq<bool>,
    before: Seq<u8>, after: Seq<u8>,
) -> (symbol: int)
    requires model::record(literals, distances, source, before, after),
    ensures 0 <= symbol <= 285, symbol != 256,
        decode::source_prefix(literals, symbol, source),
{
    if exists|symbol: int| 0 <= symbol < 256
        && #[trigger] decode::source_prefix(literals, symbol, source)
    {
        choose|symbol: int| 0 <= symbol < 256
            && #[trigger] decode::source_prefix(literals, symbol, source)
    } else {
        let (ls, ds, left, right, count, offset) =
            choose|ls: nat, ds: nat, left: Seq<bool>, right: Seq<bool>, count: usize, offset: usize|
                257 <= ls <= 285 && ds <= 29
                    && #[trigger] decode::source_prefix(literals, ls as int, left)
                    && #[trigger] decode::source_prefix(distances, ds as int, right)
                    && left.len() == literals[ls as int] + h::length_extra(ls)
                    && right.len() == distances[ds as int] + h::distance_extra(ds)
                    && #[trigger] crate::payload_extra_specs::length_value(
                        ls, left.skip(literals[ls as int] as int), count)
                    && #[trigger] crate::payload_distance_extra_specs::distance_value(
                        ds, right.skip(distances[ds as int] as int), offset)
                    && source == left + right
                    && 3 <= count <= 258 && 1 <= offset <= 32768 && offset <= before.len()
                    && after == model::copied(before, offset as nat, count as nat);
        crate::payload_decode_proofs::source_prefix_extend(literals, ls as int, left, right);
        ls as int
    }
}

pub(crate) proof fn prefix_extent(
    literals: Seq<u16>, distances: Seq<u16>, source: Seq<bool>,
    before: Seq<u8>, after: Seq<u8>,
)
    requires model::prefix(literals, distances, source, before, after),
    ensures before.len() <= after.len(), (source.len() == 0) == (before.len() == after.len()),
    decreases source.len(),
{
    if source.len() != 0 {
        let (split, middle) = choose|split: nat, middle: Seq<u8>| split < source.len()
            && model::prefix(literals, distances, source.take(split as int), before, middle)
            && #[trigger] model::record(literals, distances, source.skip(split as int), middle, after);
        prefix_extent(literals, distances, source.take(split as int), before, middle);
        record_extent(literals, distances, source.skip(split as int), middle, after);
    }
}

pub(crate) proof fn prefix_first(
    literals: Seq<u16>, distances: Seq<u16>, source: Seq<bool>,
    before: Seq<u8>, after: Seq<u8>,
) -> (first: (nat, Seq<u8>))
    requires model::prefix(literals, distances, source, before, after), source.len() > 0,
    ensures 0 < first.0 <= source.len(),
        model::record(literals, distances, source.take(first.0 as int), before, first.1),
        model::prefix(literals, distances, source.skip(first.0 as int), first.1, after),
    decreases source.len(),
{
    hide(model::record);
    let (split, middle) = choose|split: nat, middle: Seq<u8>| split < source.len()
        && model::prefix(literals, distances, source.take(split as int), before, middle)
        && #[trigger] model::record(literals, distances, source.skip(split as int), middle, after);
    if split == 0 {
        assert(middle == before);
        assert(source.take(source.len() as int) =~= source);
        assert(source.skip(source.len() as int) =~= Seq::<bool>::empty());
        (source.len(), after)
    } else {
        let first = prefix_first(literals, distances, source.take(split as int), before, middle);
        let left = source.take(split as int).skip(first.0 as int);
        let right = source.skip(split as int);
        assert(source.take(split as int).take(first.0 as int) =~= source.take(first.0 as int));
        assert(left + right =~= source.skip(first.0 as int));
        append(literals, distances, left, right, first.1, middle, after);
        first
    }
}

pub(crate) proof fn payload_first(
    literals: Seq<u16>, distances: Seq<u16>, source: Seq<bool>,
    before: Seq<u8>, after: Seq<u8>,
) -> (first: Option<(nat, Seq<u8>)>)
    requires model::payload(literals, distances, source, before, after),
    ensures match first {
        None => before == after && source.len() == literals[256]
            && decode::source_prefix(literals, 256, source),
        Some((split, middle)) => 0 < split < source.len()
            && model::record(literals, distances, source.take(split as int), before, middle)
            && model::payload(literals, distances, source.skip(split as int), middle, after),
    },
{
    hide(model::record);
    let end = source.len() - literals[256];
    let body = source.take(end);
    if body.len() == 0 {
        assert(before == after);
        assert(source.skip(end) =~= source);
        None
    } else {
        let first = prefix_first(literals, distances, body, before, after);
        let rest = source.skip(first.0 as int);
        assert(body.take(first.0 as int) =~= source.take(first.0 as int));
        assert(rest.take(rest.len() - literals[256]) =~= body.skip(first.0 as int));
        assert(rest.skip(rest.len() - literals[256]) =~= source.skip(end));
        Some(first)
    }
}

pub(crate) proof fn prefix(
    literals: Seq<u16>, distances: Seq<u16>, literal_counts: Seq<u16>, distance_counts: Seq<u16>,
    records: Seq<(u16, u8)>, words: Seq<(u64, u8)>, before: Seq<u8>,
)
    requires h::valid_histogram(literals, literal_counts), h::valid_prefix(literal_counts, 15),
        h::valid_histogram(distances, distance_counts), h::valid_prefix(distance_counts, 15),
        fields::fields(literals, distances, records, words), history::valid(before, records),
        forall|index: int| 0 <= index < words.len() ==> #[trigger] words[index].1 <= 64,
    ensures model::prefix(literals, distances, storage::field_bits(words),
        before, history::output(before, records)),
    decreases records.len(),
{
    hide(model::prefix);
    hide(model::record);
    if records.len() == 0 {
        assert(words.len() == 0);
        reveal(model::prefix);
        assert(model::prefix(literals, distances, storage::field_bits(words),
            before, history::output(before, records)));
    } else {
        let earlier = records.drop_last();
        let preceding = words.drop_last();
        assert(fields::fields(literals, distances, earlier, preceding));
        prefix(literals, distances, literal_counts, distance_counts, earlier, preceding, before);
        let middle = history::output(before, earlier);
        let last = bits::buffered_bits(words.last().0, words.last().1);
        record(literals, distances, literal_counts, distance_counts, records.last(), last, middle);
        let source = storage::field_bits(words);
        let initial = storage::field_bits(preceding);
        assert(source == initial + last);
        append(literals, distances, initial, last, before, middle, history::output(before, records));
    }
}

pub(crate) proof fn payload(
    literals: Seq<u16>, distances: Seq<u16>, literal_counts: Seq<u16>, distance_counts: Seq<u16>,
    records: Seq<(u16, u8)>, words: Seq<(u64, u8)>, before: Seq<u8>,
)
    requires h::valid_histogram(literals, literal_counts), h::valid_prefix(literal_counts, 15),
        h::valid_histogram(distances, distance_counts), h::valid_prefix(distance_counts, 15),
        256 < literals.len(), 1 <= literals[256] <= 15,
        fields::fields(literals, distances, records, words), history::valid(before, records),
        forall|index: int| 0 <= index < words.len() ==> #[trigger] words[index].1 <= 64,
    ensures model::payload(literals, distances,
        storage::field_bits(words) + fields::codeword(literals, 256),
        before, history::output(before, records)),
{
    prefix(literals, distances, literal_counts, distance_counts, records, words, before);
    codeword_source(literals, literal_counts, 256);
    let body = storage::field_bits(words);
    let eob = fields::codeword(literals, 256);
    assert((body + eob).take(body.len() as int) == body);
    assert((body + eob).skip(body.len() as int) == eob);
}

pub(crate) proof fn dynamic_payload(
    literal: Seq<crate::Value>, distance: Seq<crate::Value>, lcodes: nat, dcodes: nat,
    records: Seq<(u16, u8)>, words: Seq<(u64, u8)>,
    input: Seq<u8>, origin: nat, position: nat,
)
    requires fields::table_ready(literal, lcodes), fields::table_ready(distance, dcodes),
        fields::records_domain(lcodes, dcodes, records),
        storage::dynamic_records_ready(literal, distance, records),
        storage::dynamic_record_fields(literal, distance, records, words),
        256 < lcodes, 1 <= literal[256].b <= 15,
        history::prefix(input, origin, records, position),
    ensures model::payload(
        crate::encoder_tree_specs::lengths(literal, lcodes),
        crate::encoder_tree_specs::lengths(distance, dcodes),
        storage::field_bits(words)
            + fields::codeword(crate::encoder_tree_specs::lengths(literal, lcodes), 256),
        input.take(origin as int), input.take(position as int)),
{
    let literals = crate::encoder_tree_specs::lengths(literal, lcodes);
    let distances = crate::encoder_tree_specs::lengths(distance, dcodes);
    let literal_counts = choose|counts: Seq<u16>| #[trigger] h::valid_histogram(literals, counts)
        && h::valid_prefix(counts, 15);
    let distance_counts = choose|counts: Seq<u16>| #[trigger] h::valid_histogram(distances, counts)
        && h::valid_prefix(counts, 15);
    crate::encoder_payload_proofs::fields(literal, distance, lcodes, dcodes, records, words);
    assert forall|index: int| 0 <= index < words.len() implies #[trigger] words[index].1 <= 64 by {
        assert(storage::dynamic_record_field(literal, distance, records[index], words[index]));
        assert(crate::encoder_match_word_specs::record_ready(
            literal, distance, records[index].1, records[index].0));
    }
    payload(literals, distances, literal_counts, distance_counts,
        records, words, input.take(origin as int));
}

}
