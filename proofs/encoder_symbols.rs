use crate::{
    encoder_length_encoded_cost_proofs as cost_facts, encoder_length_encoded_cost_specs as encoded,
    encoder_match_proofs as match_facts, encoder_match_specs as match_model,
    encoder_match_word_specs as words, encoder_symbol_specs as model, Value,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn fixed_fields_append(
    tokens: Seq<(u16, u8)>, fields: Seq<(u64, u8)>, record: (u16, u8), field: (u64, u8),
)
    requires model::fixed_record_fields(tokens, fields), model::fixed_record_field(record, field),
    ensures model::fixed_record_fields(tokens.push(record), fields.push(field)),
        model::field_bits(fields.push(field))
            == model::field_bits(fields) + crate::bit_specs::buffered_bits(field.0, field.1),
{
    assert(fields.push(field).drop_last() == fields);
    assert(fields.push(field).last() == field);
    assert forall|index: int| 0 <= index < tokens.push(record).len() implies
        #[trigger] model::fixed_record_field(tokens.push(record)[index], fields.push(field)[index])
        by {
        if index < tokens.len() {
            assert(tokens.push(record)[index] == tokens[index]);
            assert(fields.push(field)[index] == fields[index]);
        } else {
            assert(tokens.push(record)[index] == record);
            assert(fields.push(field)[index] == field);
        }
    }
}

pub(crate) proof fn input_bits_concat(left: Seq<u8>, right: Seq<u8>)
    ensures crate::bit_specs::input_bits(left + right)
        == crate::bit_specs::input_bits(left) + crate::bit_specs::input_bits(right),
{
    assert(crate::bit_specs::input_bits(left + right)
        =~= crate::bit_specs::input_bits(left) + crate::bit_specs::input_bits(right));
}

pub(crate) proof fn append_bit_history(
    emitted: Seq<bool>, before: Seq<bool>, incoming: Seq<bool>, fields: Seq<bool>,
    added: Seq<bool>, after: Seq<bool>, field: Seq<bool>,
)
    requires emitted + before == incoming + fields, added + after == before + field,
    ensures (emitted + added) + after == incoming + (fields + field),
{
    assert((emitted + added) + after =~= emitted + (added + after));
    assert(emitted + (before + field) =~= (emitted + before) + field);
    assert((incoming + fields) + field =~= incoming + (fields + field));
}

pub(crate) proof fn valid_records_append(tokens: Seq<(u16, u8)>, record: (u16, u8))
    ensures model::valid_records(tokens.push(record))
        <==> model::valid_records(tokens) && record.0 <= 32768,
{
    let appended = tokens.push(record);
    assert(appended[tokens.len() as int] == record);
    if model::valid_records(tokens) && record.0 <= 32768 {
        assert forall|index: int| 0 <= index < appended.len() implies
            #[trigger] appended[index].0 <= 32768 by {
            if index < tokens.len() {
                assert(appended[index] == tokens[index]);
            } else {
                assert(appended[index] == record);
            }
        }
    }
    if model::valid_records(appended) {
        assert forall|index: int| 0 <= index < tokens.len() implies
            #[trigger] tokens[index].0 <= 32768 by {
            assert(appended[index] == tokens[index]);
            assert(appended[index].0 <= 32768);
        }
    }
}

pub(crate) proof fn dynamic_ready_valid(
    literal: Seq<Value>, distance: Seq<Value>, tokens: Seq<(u16, u8)>,
)
    requires model::dynamic_records_ready(literal, distance, tokens),
    ensures model::valid_records(tokens),
{
    assert forall|index: int| 0 <= index < tokens.len() implies
        #[trigger] tokens[index].0 <= 32768 by {
        assert(words::record_ready(literal, distance, tokens[index].1, tokens[index].0));
    }
}

pub(crate) proof fn dynamic_record_head(
    literal: Seq<Value>, distance: Seq<Value>, tokens: Seq<(u16, u8)>,
)
    requires model::dynamic_records_ready(literal, distance, tokens), tokens.len() > 0,
    ensures words::record_ready(literal, distance, tokens.first().1, tokens.first().0),
        model::dynamic_records_ready(literal, distance, tokens.skip(1)),
        model::dynamic_record_sum(literal, distance, tokens)
            == words::record_size(literal, distance, tokens.first().1, tokens.first().0)
                + model::dynamic_record_sum(literal, distance, tokens.skip(1)),
{
    assert(tokens.first() == tokens[0]);
    assert forall|index: int| 0 <= index < tokens.skip(1).len() implies
        #[trigger] words::record_ready(
            literal, distance, tokens.skip(1)[index].1, tokens.skip(1)[index].0) by {
        assert(tokens.skip(1)[index] == tokens[index + 1]);
        assert(words::record_ready(literal, distance, tokens[index + 1].1, tokens[index + 1].0));
    }
}

pub(crate) proof fn dynamic_fields_append(
    literal: Seq<Value>, distance: Seq<Value>,
    tokens: Seq<(u16, u8)>, fields: Seq<(u64, u8)>, record: (u16, u8), field: (u64, u8),
)
    requires model::dynamic_record_fields(literal, distance, tokens, fields),
        model::dynamic_record_field(literal, distance, record, field),
    ensures model::dynamic_record_fields(literal, distance, tokens.push(record), fields.push(field)),
        model::field_bits(fields.push(field))
            == model::field_bits(fields) + crate::bit_specs::buffered_bits(field.0, field.1),
{
    assert(fields.push(field).drop_last() == fields);
    assert(fields.push(field).last() == field);
    assert forall|index: int| 0 <= index < tokens.push(record).len() implies
        #[trigger] model::dynamic_record_field(
            literal, distance, tokens.push(record)[index], fields.push(field)[index]) by {
        if index < tokens.len() {
            assert(tokens.push(record)[index] == tokens[index]);
            assert(fields.push(field)[index] == fields[index]);
        } else {
            assert(tokens.push(record)[index] == record);
            assert(fields.push(field)[index] == field);
        }
    }
}

pub(crate) proof fn fixed_record_bounds(record: (u16, u8))
    requires record.0 <= 32768,
    ensures 8 <= model::fixed_record_size(record) <= 31,
        record.0 != 0 ==> 12 <= model::fixed_record_size(record),
{
    if record.0 != 0 {
        match_facts::length_total(record.1 as int);
        match_facts::distance_total(record.0 as int);
    }
}

pub(crate) proof fn fixed_record_sum_bounds(tokens: Seq<(u16, u8)>)
    requires model::valid_records(tokens),
    ensures 8 * tokens.len() <= model::fixed_record_sum(tokens) <= 31 * tokens.len(),
    decreases tokens.len(),
{
    if tokens.len() > 0 {
        fixed_record_bounds(tokens.last());
        fixed_record_sum_bounds(tokens.drop_last());
    }
}

pub(crate) proof fn valid_records_concat(left: Seq<(u16, u8)>, right: Seq<(u16, u8)>)
    ensures model::valid_records(left + right)
        <==> model::valid_records(left) && model::valid_records(right),
{
    let joined = left + right;
    if model::valid_records(left) && model::valid_records(right) {
        assert forall|index: int| 0 <= index < joined.len() implies
            #[trigger] joined[index].0 <= 32768 by {
            if index < left.len() {
                assert(joined[index] == left[index]);
            } else {
                assert(joined[index] == right[index - left.len() as int]);
            }
        }
    }
    if model::valid_records(joined) {
        assert forall|index: int| 0 <= index < left.len() implies
            #[trigger] left[index].0 <= 32768 by {
            assert(joined[index] == left[index]);
            assert(joined[index].0 <= 32768);
        }
        assert forall|index: int| 0 <= index < right.len() implies
            #[trigger] right[index].0 <= 32768 by {
            assert(joined[index + left.len() as int] == right[index]);
            assert(joined[index + left.len() as int].0 <= 32768);
        }
    }
}

pub(crate) proof fn fixed_record_sum_concat(left: Seq<(u16, u8)>, right: Seq<(u16, u8)>)
    requires model::valid_records(left), model::valid_records(right),
    ensures model::valid_records(left + right),
        model::fixed_record_sum(left + right)
            == model::fixed_record_sum(left) + model::fixed_record_sum(right),
    decreases right.len(),
{
    valid_records_concat(left, right);
    if right.len() > 0 {
        fixed_record_sum_concat(left, right.drop_last());
        assert((left + right).drop_last() =~= left + right.drop_last());
        assert((left + right).last() == right.last());
    } else {
        assert(left + right == left);
    }
}

pub(crate) proof fn fixed_record_sum_head(tokens: Seq<(u16, u8)>)
    requires model::valid_records(tokens), tokens.len() > 0,
    ensures tokens.first().0 <= 32768,
        model::valid_records(tokens.skip(1)),
        model::fixed_record_sum(tokens)
            == model::fixed_record_size(tokens.first()) + model::fixed_record_sum(tokens.skip(1)),
{
    let head = seq![tokens.first()];
    let tail = tokens.skip(1);
    assert(tokens =~= head + tail);
    valid_records_concat(head, tail);
    fixed_record_sum_concat(head, tail);
    assert(head.drop_last() =~= Seq::<(u16, u8)>::empty());
    assert(head.last() == tokens.first());
    assert(model::fixed_record_sum(head.drop_last()) == 0);
    assert(model::fixed_record_sum(head) == model::fixed_record_size(tokens.first()));
}

pub(crate) proof fn zero_fixed(
    tree: Seq<Value>, fixed: Seq<Value>, extra: Seq<u8>, base: nat, used: nat,
)
    requires used <= tree.len(), used <= fixed.len(), used <= 288,
        used <= base || used - base <= extra.len(),
        forall|node: int| 0 <= node < used ==> #[trigger] tree[node].a == 0,
    ensures encoded::fixed_prefix(tree, fixed, extra, base, used) == 0,
    decreases used,
{
    if used > 0 {
        zero_fixed(tree, fixed, extra, base, (used - 1) as nat);
    }
}

pub(crate) proof fn fixed_record_cost(
    literal: Seq<Value>, distance: Seq<Value>, tokens: Seq<(u16, u8)>,
    fixed_literal: Seq<Value>, fixed_distance: Seq<Value>,
    length_extra: Seq<u8>, distance_extra: Seq<u8>,
)
    requires model::valid_records(tokens),
        model::literal_histogram(literal, tokens), model::length_histogram(literal, tokens),
        model::distance_histogram(distance, tokens),
        model::fixed_tables(fixed_literal, fixed_distance, length_extra, distance_extra),
    ensures encoded::fixed_prefix(literal, fixed_literal, length_extra, 257, 286)
        + encoded::fixed_prefix(distance, fixed_distance, distance_extra, 0, 30)
            == 7 + model::fixed_record_sum(tokens),
    decreases tokens.len(),
{
    if tokens.len() == 0 {
        let empty_literal = literal.update(256, Value { a: 0, b: literal[256].b });
        zero_fixed(empty_literal, fixed_literal, length_extra, 257, 286);
        zero_fixed(distance, fixed_distance, distance_extra, 0, 30);
        cost_facts::fixed_frequency_delta(empty_literal, literal, fixed_literal,
            length_extra, 257, 286, 256, 1);
    } else {
        let tail = tokens.last();
        let rest = tokens.drop_last();
        let (before_literal, before_distance) = histogram_pop(literal, distance, tokens);
        assert(model::valid_records(rest));
        fixed_record_cost(before_literal, before_distance, rest,
            fixed_literal, fixed_distance, length_extra, distance_extra);
        let symbol = model::literal_symbol(tail) as u32;
        cost_facts::fixed_frequency_delta(before_literal, literal, fixed_literal,
            length_extra, 257, 286, symbol, 1);
        if tail.0 != 0 {
            match_facts::length_total(tail.1 as int);
            match_facts::distance_total(tail.0 as int);
            let code = match_model::distance_code(tail.0 as int) as u32;
            cost_facts::fixed_frequency_delta(before_distance, distance, fixed_distance,
                distance_extra, 0, 30, code, 1);
        } else {
            cost_facts::fixed_frequency_delta(before_distance, distance, fixed_distance,
                distance_extra, 0, 30, 0, 0);
        }
    }
}

pub(crate) proof fn dynamic_record_sum_append(
    literal: Seq<Value>, distance: Seq<Value>, tokens: Seq<(u16, u8)>, record: (u16, u8),
)
    requires model::dynamic_records_ready(literal, distance, tokens.push(record)),
    ensures model::dynamic_records_ready(literal, distance, tokens),
        model::dynamic_record_sum(literal, distance, tokens.push(record))
            == model::dynamic_record_sum(literal, distance, tokens)
                + words::record_size(literal, distance, record.1, record.0),
    decreases tokens.len(),
{
    assert forall|index: int| 0 <= index < tokens.len() implies
        #[trigger] words::record_ready(literal, distance, tokens[index].1, tokens[index].0) by {
        assert(tokens[index] == tokens.push(record)[index]);
    }
    if tokens.len() > 0 {
        dynamic_record_head(literal, distance, tokens.push(record));
        dynamic_record_head(literal, distance, tokens);
        assert(tokens.push(record).first() == tokens.first());
        assert(tokens.push(record).skip(1) =~= tokens.skip(1).push(record));
        dynamic_record_sum_append(literal, distance, tokens.skip(1), record);
    } else {
        assert(tokens.push(record).first() == record);
        assert(tokens.push(record).skip(1) =~= Seq::<(u16, u8)>::empty());
    }
}

pub(crate) proof fn dynamic_record_cost(
    frequencies_literal: Seq<Value>, frequencies_distance: Seq<Value>,
    literal: Seq<Value>, distance: Seq<Value>, tokens: Seq<(u16, u8)>,
    length_extra: Seq<u8>, distance_extra: Seq<u8>,
)
    requires model::dynamic_records_ready(literal, distance, tokens),
        model::literal_histogram(frequencies_literal, tokens),
        model::length_histogram(frequencies_literal, tokens),
        model::distance_histogram(frequencies_distance, tokens),
        length_extra.len() >= 29, distance_extra.len() >= 30,
        forall|code: int| 0 <= code < 29 ==>
            #[trigger] length_extra[code] == crate::huffman_specs::length_extra((code + 257) as nat),
        forall|code: int| 0 <= code < 30 ==>
            #[trigger] distance_extra[code] == crate::huffman_specs::distance_extra(code as nat),
    ensures encoded::fixed_prefix(frequencies_literal, literal, length_extra, 257, 286)
        + encoded::fixed_prefix(frequencies_distance, distance, distance_extra, 0, 30)
            == literal[256].b + model::dynamic_record_sum(literal, distance, tokens),
    decreases tokens.len(),
{
    dynamic_ready_valid(literal, distance, tokens);
    if tokens.len() == 0 {
        let empty_literal = frequencies_literal.update(256, Value {
            a: 0, b: frequencies_literal[256].b,
        });
        zero_fixed(empty_literal, literal, length_extra, 257, 286);
        zero_fixed(frequencies_distance, distance, distance_extra, 0, 30);
        cost_facts::fixed_frequency_delta(empty_literal, frequencies_literal, literal,
            length_extra, 257, 286, 256, 1);
    } else {
        let tail = tokens.last();
        let rest = tokens.drop_last();
        assert(tokens =~= rest.push(tail));
        dynamic_record_sum_append(literal, distance, rest, tail);
        let (before_literal, before_distance) =
            histogram_pop(frequencies_literal, frequencies_distance, tokens);
        dynamic_record_cost(before_literal, before_distance, literal, distance, rest,
            length_extra, distance_extra);
        let symbol = model::literal_symbol(tail) as u32;
        cost_facts::fixed_frequency_delta(before_literal, frequencies_literal, literal,
            length_extra, 257, 286, symbol, 1);
        if tail.0 != 0 {
            match_facts::length_total(tail.1 as int);
            match_facts::distance_total(tail.0 as int);
            let code = match_model::distance_code(tail.0 as int) as u32;
            cost_facts::fixed_frequency_delta(before_distance, frequencies_distance, distance,
                distance_extra, 0, 30, code, 1);
        } else {
            cost_facts::fixed_frequency_delta(before_distance, frequencies_distance, distance,
                distance_extra, 0, 30, 0, 0);
        }
    }
}

pub(crate) proof fn histogram_pop(
    literal: Seq<Value>, distance: Seq<Value>, tokens: Seq<(u16, u8)>,
) -> (prior: (Seq<Value>, Seq<Value>))
    requires tokens.len() > 0, model::valid_records(tokens),
        model::literal_histogram(literal, tokens), model::length_histogram(literal, tokens),
        model::distance_histogram(distance, tokens),
    ensures model::literal_histogram(prior.0, tokens.drop_last()),
        model::length_histogram(prior.0, tokens.drop_last()),
        model::distance_histogram(prior.1, tokens.drop_last()),
        prior.0.len() == literal.len(), prior.1.len() == distance.len(),
        model::literal_symbol(tokens.last()) < 286,
        forall|node: int| 0 <= node < 286 ==> #[trigger] literal[node].a as int
            == prior.0[node].a as int + if node == model::literal_symbol(tokens.last()) { 1int } else { 0int },
        forall|node: int| 0 <= node < 30 ==> #[trigger] distance[node].a as int
            == prior.1[node].a as int
                + if tokens.last().0 != 0 && node == match_model::distance_code(tokens.last().0 as int) {
                    1int
                } else { 0int },
{
    let tail = tokens.last();
    let rest = tokens.drop_last();
    assert(tokens =~= rest.push(tail));
    assert(tail.0 <= 32768);
    if tail.0 != 0 {
        match_facts::length_total(tail.1 as int);
        match_facts::distance_total(tail.0 as int);
        match_occurrences_append(rest, tail, match_model::length_code(tail.1 as int));
        match_occurrences_append(rest, tail, match_model::distance_code(tail.0 as int));
    } else {
        occurrences_append(rest, tail, tail.1);
    }
    let symbol = model::literal_symbol(tail) as int;
    assert(0 <= symbol < 286 && symbol != 256);
    assert(literal[symbol].a > 0);
    let previous_literal = literal.update(symbol, Value {
        a: (literal[symbol].a - 1) as u16, b: literal[symbol].b,
    });
    let previous_distance = if tail.0 == 0 {
        distance
    } else {
        let code = match_model::distance_code(tail.0 as int) as int;
        assert(distance[code].a > 0);
        distance.update(code, Value { a: (distance[code].a - 1) as u16, b: distance[code].b })
    };
    assert forall|node: int| 0 <= node < 256 implies
        #[trigger] previous_literal[node].a == model::literal_occurrences(rest, node as u8) by {
        occurrences_append(rest, tail, node as u8);
    }
    assert forall|node: int| 257 <= node < 286 implies
        #[trigger] previous_literal[node].a == model::length_occurrences(rest, (node - 257) as nat) by {
        let code = (node - 257) as nat;
        match_occurrences_append(rest, tail, code);
        if tail.0 != 0 && match_model::length_cell(tail.1 as int, code) {
            match_facts::length_unique(tail.1 as int, code, match_model::length_code(tail.1 as int));
        }
    }
    assert forall|node: int| 0 <= node < 30 implies
        #[trigger] previous_distance[node].a == model::distance_occurrences(rest, node as nat) by {
        match_occurrences_append(rest, tail, node as nat);
        if match_model::distance_value(tail.0 as int, node as nat) {
            match_facts::distance_unique(tail.0 as int, node as nat, match_model::distance_code(tail.0 as int));
        }
    }
    (previous_literal, previous_distance)
}

pub(crate) proof fn occurrences_append(tokens: Seq<(u16, u8)>, record: (u16, u8), byte: u8)
    ensures model::literal_occurrences(tokens.push(record), byte)
        == model::literal_occurrences(tokens, byte)
            + if record.0 == 0 && record.1 == byte { 1nat } else { 0nat },
{
    assert(tokens.push(record).drop_last() =~= tokens);
}

pub(crate) proof fn literal_and_match_records_are_distinct()
    ensures model::literal_occurrences(seq![(0u16, 7u8), (1u16, 7u8), (0u16, 9u8), (0u16, 7u8)], 7) == 2,
        model::literal_occurrences(seq![(0u16, 7u8), (1u16, 7u8), (0u16, 9u8), (0u16, 7u8)], 9) == 1,
        model::literal_occurrences(seq![(0u16, 7u8), (1u16, 7u8), (0u16, 9u8), (0u16, 7u8)], 8) == 0,
{
    reveal_with_fuel(model::literal_occurrences, 5);
}

pub(crate) proof fn match_occurrences_append(tokens: Seq<(u16, u8)>, record: (u16, u8), code: nat)
    ensures model::length_occurrences(tokens.push(record), code)
        == model::length_occurrences(tokens, code)
            + if record.0 != 0 && match_model::length_cell(record.1 as int, code) { 1nat } else { 0nat },
        model::distance_occurrences(tokens.push(record), code)
        == model::distance_occurrences(tokens, code)
            + if match_model::distance_value(record.0 as int, code) { 1nat } else { 0nat },
{
    assert(tokens.push(record).drop_last() =~= tokens);
}

pub(crate) proof fn match_record_histograms_are_rfc()
    ensures
        model::length_occurrences(seq![(0u16, 255u8), (1u16, 255u8), (32768u16, 254u8),
            (0u16, 254u8), (256u16, 255u8)], 28) == 2,
        model::length_occurrences(seq![(0u16, 255u8), (1u16, 255u8), (32768u16, 254u8),
            (0u16, 254u8), (256u16, 255u8)], 27) == 1,
        model::distance_occurrences(seq![(0u16, 255u8), (1u16, 255u8), (32768u16, 254u8),
            (0u16, 254u8), (256u16, 255u8)], 0) == 1,
        model::distance_occurrences(seq![(0u16, 255u8), (1u16, 255u8), (32768u16, 254u8),
            (0u16, 254u8), (256u16, 255u8)], 29) == 1,
        model::distance_occurrences(seq![(0u16, 255u8), (1u16, 255u8), (32768u16, 254u8),
            (0u16, 254u8), (256u16, 255u8)], 15) == 1,
        model::distance_occurrences(seq![(0u16, 255u8), (1u16, 255u8), (32768u16, 254u8),
            (0u16, 254u8), (256u16, 255u8)], 16) == 0,
{
    match_facts::capacities();
    reveal_with_fuel(model::length_occurrences, 6);
    reveal_with_fuel(model::distance_occurrences, 6);
}

pub(crate) proof fn record_roundtrip(distance: u16, value: u8)
    ensures model::records(seq![(distance % 256) as u8, (distance / 256) as u8, value], 3)
        == seq![(distance, value)],
{
    assert(distance as int == distance as int % 256 + 256 * (distance as int / 256));
    assert(model::records(seq![(distance % 256) as u8, (distance / 256) as u8, value], 3)
        =~= seq![(distance, value)]);
}

pub(crate) proof fn match_occurrences_positive(tokens: Seq<(u16, u8)>, position: int, code: nat)
    requires 0 <= position < tokens.len(),
    ensures tokens[position].0 != 0 && match_model::length_cell(tokens[position].1 as int, code)
            ==> model::length_occurrences(tokens, code) > 0,
        match_model::distance_value(tokens[position].0 as int, code)
            ==> model::distance_occurrences(tokens, code) > 0,
    decreases tokens.len(),
{
    if position < tokens.len() - 1 {
        match_occurrences_positive(tokens.drop_last(), position, code);
    } else {
        assert(tokens.last() == tokens[position]);
    }
}

pub(crate) proof fn literal_occurrences_positive(tokens: Seq<(u16, u8)>, position: int)
    requires 0 <= position < tokens.len(), tokens[position].0 == 0,
    ensures model::literal_occurrences(tokens, tokens[position].1) > 0,
    decreases tokens.len(),
{
    if position < tokens.len() - 1 {
        assert(tokens.drop_last()[position] == tokens[position]);
        literal_occurrences_positive(tokens.drop_last(), position);
    } else {
        assert(tokens.last() == tokens[position]);
    }
}

pub(crate) proof fn constructed_records_ready(
    before_literal: Seq<Value>, before_distance: Seq<Value>,
    literal: Seq<Value>, distance: Seq<Value>, tokens: Seq<(u16, u8)>,
)
    requires literal.len() >= 286, distance.len() >= 30,
        model::valid_records(tokens), model::literal_histogram(before_literal, tokens),
        model::length_histogram(before_literal, tokens),
        model::distance_histogram(before_distance, tokens),
        forall|node: int| 0 <= node < 286 && #[trigger] before_literal[node].a > 0 ==>
            words::node_ready(literal[node]),
        forall|node: int| 0 <= node < 30 && #[trigger] before_distance[node].a > 0 ==>
            words::node_ready(distance[node]),
    ensures model::dynamic_records_ready(literal, distance, tokens),
        words::node_ready(literal[256]),
{
    assert(before_literal[256].a == 1);
    assert forall|position: int| 0 <= position < tokens.len() implies
        #[trigger] words::record_ready(
            literal, distance, tokens[position].1, tokens[position].0) by {
        if tokens[position].0 == 0 {
            literal_occurrences_positive(tokens, position);
            assert(before_literal[tokens[position].1 as int].a
                == model::literal_occurrences(tokens, tokens[position].1));
            assert(words::node_ready(literal[tokens[position].1 as int]));
        } else {
            match_nodes_ready(before_literal, before_distance, literal, distance, tokens, position);
        }
    }
}

pub(crate) proof fn match_nodes_ready(
    before_literal: Seq<Value>, before_distance: Seq<Value>,
    literal: Seq<Value>, distance: Seq<Value>, tokens: Seq<(u16, u8)>, position: int,
)
    requires 0 <= position < tokens.len(), 1 <= tokens[position].0 <= 32768,
        literal.len() >= 286, distance.len() >= 30,
        model::length_histogram(before_literal, tokens),
        model::distance_histogram(before_distance, tokens),
        forall|node: int| 0 <= node < 286 && #[trigger] before_literal[node].a > 0 ==>
            words::node_ready(literal[node]),
        forall|node: int| 0 <= node < 30 && #[trigger] before_distance[node].a > 0 ==>
            words::node_ready(distance[node]),
    ensures forall|code: nat| #[trigger] match_model::length_cell(tokens[position].1 as int, code)
            ==> words::node_ready(literal[(code + 257) as int]),
        forall|code: nat| #[trigger] match_model::distance_value(tokens[position].0 as int, code)
            ==> words::node_ready(distance[code as int]),
{
    assert forall|code: nat| #[trigger] match_model::length_cell(tokens[position].1 as int, code)
        implies words::node_ready(literal[(code + 257) as int]) by {
        match_occurrences_positive(tokens, position, code);
        assert(before_literal[(code + 257) as int].a == model::length_occurrences(tokens, code));
    }
    assert forall|code: nat| #[trigger] match_model::distance_value(tokens[position].0 as int, code)
        implies words::node_ready(distance[code as int]) by {
        match_occurrences_positive(tokens, position, code);
        assert(before_distance[code as int].a == model::distance_occurrences(tokens, code));
    }
}

}
