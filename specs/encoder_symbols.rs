use crate::{
    encoder_match_specs as match_model, encoder_match_word_specs as words,
    fixed_tree_specs as fixed, huffman_specs as h, Value,
};
use vstd::prelude::*;

verus! {

// DEFLATE, RFC 1951 section 3.2.5: bounds internal record distances by 32768, with zero reserved for literals.
pub(crate) open spec fn valid_records(tokens: Seq<(u16, u8)>) -> bool {
    forall|index: int| 0 <= index < tokens.len() ==> #[trigger] tokens[index].0 <= 32768
}

// DEFLATE, RFC 1951 section 3.2.5: maps an internal record to its literal byte or length symbol.
pub(crate) open spec fn literal_symbol(record: (u16, u8)) -> nat {
    if record.0 == 0 { record.1 as nat }
    else { 257 + match_model::length_code(record.1 as int) }
}

// DEFLATE, RFC 1951 sections 3.2.5 and 3.2.6: counts fixed-code bits for one literal or match record.
pub(crate) open spec fn fixed_record_size(record: (u16, u8)) -> nat
    recommends record.0 <= 32768,
{
    if record.0 == 0 { fixed::literal_length(record.1 as int) as nat }
    else { words::fixed_match_size(record.1, record.0) }
}

// DEFLATE, RFC 1951 sections 3.2.5 and 3.2.6: internal cost sums fixed record widths without framing or end-of-block bits.
pub(crate) open spec fn fixed_record_sum(tokens: Seq<(u16, u8)>) -> nat
    recommends valid_records(tokens),
    decreases tokens.len(),
{
    if tokens.len() == 0 { 0 }
    else { fixed_record_sum(tokens.drop_last()) + fixed_record_size(tokens.last()) }
}

// DEFLATE, RFC 1951 sections 3.1.1, 3.2.5, and 3.2.6: relates one record to its packed fixed-code word and width.
pub(crate) open spec fn fixed_record_field(record: (u16, u8), field: (u64, u8)) -> bool {
    field.1 == fixed_record_size(record)
        && if record.0 == 0 {
            field.0 == crate::encoder_fixed_specs::literal(record.1 as int).a as u64
                && field.1 == crate::encoder_fixed_specs::literal(record.1 as int).b
        } else {
            words::fixed_match_fields(record.1, record.0, field.0, field.1 as nat)
        }
}

// DEFLATE, RFC 1951 sections 3.1.1, 3.2.5, and 3.2.6: pairs each record with its packed fixed-code field.
pub(crate) open spec fn fixed_record_fields(
    tokens: Seq<(u16, u8)>, fields: Seq<(u64, u8)>,
) -> bool {
    fields.len() == tokens.len() && forall|index: int| 0 <= index < tokens.len() ==>
        #[trigger] fixed_record_field(tokens[index], fields[index])
}

// DEFLATE, RFC 1951 section 3.1.1: concatenates internal packed fields in low-bit-first output order.
pub(crate) open spec fn field_bits(fields: Seq<(u64, u8)>) -> Seq<bool>
    decreases fields.len(),
{
    if fields.len() == 0 { Seq::empty() }
    else {
        field_bits(fields.drop_last())
            + crate::bit_specs::buffered_bits(fields.last().0, fields.last().1)
    }
}

// DEFLATE, RFC 1951 sections 3.2.5 and 3.2.6: requires fixed literal/length widths and the specified length extra-bit widths.
pub(crate) open spec fn fixed_literal_table(literal: Seq<Value>, length_extra: Seq<u8>) -> bool {
    literal.len() >= 286 && length_extra.len() >= 29
        && (forall|symbol: int| 0 <= symbol < 286 ==>
            #[trigger] literal[symbol].b == fixed::literal_length(symbol))
        && (forall|code: int| 0 <= code < 29 ==>
            #[trigger] length_extra[code] == h::length_extra((code + 257) as nat))
}

// DEFLATE, RFC 1951 sections 3.2.2 and 3.2.5: internal dynamic tables provide usable stored codes for all records.
pub(crate) open spec fn dynamic_records_ready(
    literal: Seq<Value>, distance: Seq<Value>, tokens: Seq<(u16, u8)>,
) -> bool {
    literal.len() >= 286 && distance.len() >= 30
        && forall|index: int| 0 <= index < tokens.len() ==>
            #[trigger] words::record_ready(literal, distance, tokens[index].1, tokens[index].0)
}

// DEFLATE, RFC 1951 section 3.2.5: internal cost sums record widths under supplied trees, without header or end-of-block bits.
pub(crate) open spec fn dynamic_record_sum(
    literal: Seq<Value>, distance: Seq<Value>, tokens: Seq<(u16, u8)>,
) -> nat
    recommends dynamic_records_ready(literal, distance, tokens),
    decreases tokens.len(),
{
    if tokens.len() == 0 { 0 }
    else {
        words::record_size(literal, distance, tokens.first().1, tokens.first().0)
            + dynamic_record_sum(literal, distance, tokens.skip(1))
    }
}

// DEFLATE, RFC 1951 sections 3.1.1 and 3.2.5: relates one record to its packed field under supplied code tables.
pub(crate) open spec fn dynamic_record_field(
    literal: Seq<Value>, distance: Seq<Value>, record: (u16, u8), field: (u64, u8),
) -> bool {
    field.1 == words::record_size(literal, distance, record.1, record.0)
        && if record.0 == 0 {
            field.0 == literal[record.1 as int].a as u64
                && field.1 == literal[record.1 as int].b
        } else {
            words::match_fields(literal, distance, record.1, record.0, field.0, field.1 as nat)
        }
}

// DEFLATE, RFC 1951 sections 3.1.1 and 3.2.5: pairs every record with its packed field under supplied code tables.
pub(crate) open spec fn dynamic_record_fields(
    literal: Seq<Value>, distance: Seq<Value>, tokens: Seq<(u16, u8)>, fields: Seq<(u64, u8)>,
) -> bool {
    fields.len() == tokens.len() && forall|index: int| 0 <= index < tokens.len() ==>
        #[trigger] dynamic_record_field(literal, distance, tokens[index], fields[index])
}

// DEFLATE, RFC 1951 sections 3.2.5 and 3.2.6: requires five-bit fixed distance codes and the specified extra-bit widths.
pub(crate) open spec fn fixed_distance_table(distance: Seq<Value>, distance_extra: Seq<u8>) -> bool {
    distance.len() >= 30 && distance_extra.len() >= 30
        && (forall|code: int| 0 <= code < 30 ==>
            #[trigger] distance[code].b == 5)
        && (forall|code: int| 0 <= code < 30 ==>
            #[trigger] distance_extra[code] == h::distance_extra(code as nat))
}

// DEFLATE, RFC 1951 sections 3.2.5 and 3.2.6: combines fixed literal/length and distance width-table requirements.
pub(crate) open spec fn fixed_tables(
    literal: Seq<Value>, distance: Seq<Value>, length_extra: Seq<u8>, distance_extra: Seq<u8>,
) -> bool {
    fixed_literal_table(literal, length_extra) && fixed_distance_table(distance, distance_extra)
}

// SymBuf storage records: little-endian distance followed by literal/length byte.
// DEFLATE, RFC 1951 section 3.2.5: internal three-byte symbol records store a little-endian distance and a literal/length byte.
// This storage layout is not the wire format.
pub(crate) open spec fn records(bytes: Seq<u8>, filled: nat) -> Seq<(u16, u8)> {
    Seq::new(filled / 3, |index: int|
        ((bytes[3 * index] as int + 256 * bytes[3 * index + 1] as int) as u16,
            bytes[3 * index + 2]))
}

// DEFLATE, RFC 1951 section 3.2.5: internal symbol-buffer invariant clears unused bytes, not a wire-format requirement.
pub(crate) open spec fn zero_tail(bytes: Seq<u8>, filled: nat) -> bool {
    forall|index: int| filled <= index < bytes.len() ==> #[trigger] bytes[index] == 0
}

// Only distance-zero records denote literal bytes (RFC 1951 section 3.2.3).
// DEFLATE, RFC 1951 section 3.2.5: internal frequency count includes this byte only in distance-zero literal records.
pub(crate) open spec fn literal_occurrences(tokens: Seq<(u16, u8)>, byte: u8) -> nat
    decreases tokens.len(),
{
    if tokens.len() == 0 { 0 }
    else {
        literal_occurrences(tokens.drop_last(), byte)
            + if tokens.last().0 == 0 && tokens.last().1 == byte { 1nat } else { 0nat }
    }
}

// DEFLATE, RFC 1951 section 3.2.5: internal histogram records literal frequencies and one end-of-block occurrence.
pub(crate) open spec fn literal_histogram(tree: Seq<Value>, tokens: Seq<(u16, u8)>) -> bool {
    tree.len() >= 286 && tree[256].a == 1
        && forall|index: int| 0 <= index < 256 ==>
            #[trigger] tree[index].a == literal_occurrences(tokens, index as u8)
}

// DEFLATE, RFC 1951 section 3.2.5: internal frequency count includes match records mapped to the specified length code.
pub(crate) open spec fn length_occurrences(tokens: Seq<(u16, u8)>, code: nat) -> nat
    decreases tokens.len(),
{
    if tokens.len() == 0 { 0 }
    else {
        length_occurrences(tokens.drop_last(), code)
            + if tokens.last().0 != 0 && match_model::length_cell(tokens.last().1 as int, code) {
                1nat
            } else { 0nat }
    }
}

// DEFLATE, RFC 1951 section 3.2.5: internal frequency count includes records whose distance belongs to the specified code interval.
pub(crate) open spec fn distance_occurrences(tokens: Seq<(u16, u8)>, code: nat) -> nat
    decreases tokens.len(),
{
    if tokens.len() == 0 { 0 }
    else {
        distance_occurrences(tokens.drop_last(), code)
            + if match_model::distance_value(tokens.last().0 as int, code) {
                1nat
            } else { 0nat }
    }
}

// DEFLATE, RFC 1951 section 3.2.5: internal tree frequencies match occurrences of length symbols 257 through 285.
pub(crate) open spec fn length_histogram(tree: Seq<Value>, tokens: Seq<(u16, u8)>) -> bool {
    tree.len() >= 286 && forall|index: int| 257 <= index < 286 ==>
        #[trigger] tree[index].a == length_occurrences(tokens, (index - 257) as nat)
}

// DEFLATE, RFC 1951 section 3.2.5: internal tree frequencies match occurrences of distance codes zero through 29.
pub(crate) open spec fn distance_histogram(tree: Seq<Value>, tokens: Seq<(u16, u8)>) -> bool {
    tree.len() >= 30 && forall|index: int| 0 <= index < 30 ==>
        #[trigger] tree[index].a == distance_occurrences(tokens, index as nat)
}

}
