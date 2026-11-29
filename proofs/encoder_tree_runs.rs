use crate::encoder_tree_run_specs as model;
use vstd::prelude::*;

verus! {

pub(crate) proof fn canonical_tokens(tree: Seq<crate::Value>, tokens: Seq<(nat, nat)>)
    requires crate::encoder_header_prefix_specs::canonical_codes(tree),
        model::coded_tokens_ready(tree, tokens),
    ensures model::coded_tokens_bits(tree, tokens)
        == model::canonical_tokens_bits(model::lengths(tree, 19), tokens),
        model::canonical_tokens_bits(model::lengths(tree, 19), tokens).len()
            == model::coded_tokens_cost(tree, tokens),
    decreases tokens.len(),
{
    if tokens.len() > 0 {
        assert forall|index: int| 0 <= index < tokens.drop_last().len() implies
            #[trigger] model::coded_token_ready(tree, tokens.drop_last()[index]) by {
            assert(tokens.drop_last()[index] == tokens[index]);
        }
        canonical_tokens(tree, tokens.drop_last());
        let last = tokens.last();
        assert(model::coded_token_ready(tree, last));
        assert(crate::encoder_tree_specs::entry(tree, 19, last.0 as int, tree[last.0 as int]));
        reveal(crate::encoder_tree_specs::entry);
        assert(crate::encoder_tree_specs::lengths(tree, 19) =~= model::lengths(tree, 19));
        assert(model::coded_token_bits(tree, last)
            =~= model::canonical_token_bits(model::lengths(tree, 19), last));
    }
}

pub(crate) proof fn coded_concat(
    tree: Seq<crate::Value>, left: Seq<(nat, nat)>, right: Seq<(nat, nat)>,
)
    requires model::coded_tokens_ready(tree, left + right),
    ensures model::coded_tokens_ready(tree, left), model::coded_tokens_ready(tree, right),
        model::coded_tokens_cost(tree, left + right)
            == model::coded_tokens_cost(tree, left) + model::coded_tokens_cost(tree, right),
        model::coded_tokens_bits(tree, left + right)
            == model::coded_tokens_bits(tree, left) + model::coded_tokens_bits(tree, right),
    decreases right.len(),
{
    assert forall|index: int| 0 <= index < left.len() implies
        #[trigger] model::coded_token_ready(tree, left[index]) by {
        assert((left + right)[index] == left[index]);
    }
    assert forall|index: int| 0 <= index < right.len() implies
        #[trigger] model::coded_token_ready(tree, right[index]) by {
        assert((left + right)[left.len() as int + index] == right[index]);
    }
    if right.len() == 0 {
        assert(left + right =~= left);
    } else {
        assert((left + right).drop_last() =~= left + right.drop_last());
        assert forall|index: int| 0 <= index < (left + right.drop_last()).len() implies
            #[trigger] model::coded_token_ready(tree, (left + right.drop_last())[index]) by {
            assert((left + right.drop_last())[index] == (left + right)[index]);
        }
        coded_concat(tree, left, right.drop_last());
        assert((model::coded_tokens_bits(tree, left) + model::coded_tokens_bits(tree, right.drop_last()))
            + model::coded_token_bits(tree, right.last())
            =~= model::coded_tokens_bits(tree, left)
                + (model::coded_tokens_bits(tree, right.drop_last()) + model::coded_token_bits(tree, right.last())));
    }
}

pub(crate) proof fn coded_bounds(tree: Seq<crate::Value>, tokens: Seq<(nat, nat)>)
    requires model::coded_tokens_ready(tree, tokens),
    ensures tokens.len() <= model::coded_tokens_cost(tree, tokens) <= 14 * tokens.len(),
    decreases tokens.len(),
{
    if tokens.len() > 0 {
        let last = tokens.last();
        assert(model::coded_token_ready(tree, last));
        assert(1 <= model::coded_token_size(tree, last) <= 14);
        assert forall|index: int| 0 <= index < tokens.drop_last().len() implies
            #[trigger] model::coded_token_ready(tree, tokens.drop_last()[index]) by {
            assert(tokens.drop_last()[index] == tokens[index]);
        }
        coded_bounds(tree, tokens.drop_last());
    }
}

pub(crate) proof fn token_frame(
    prefix: Seq<u16>, decoded: Seq<u16>, symbol: nat, extra: nat, result: Seq<u16>,
)
    requires model::expand_token(decoded, symbol, extra) == Some(result),
    ensures model::expand_token(prefix + decoded, symbol, extra) == Some(prefix + result),
{
    if symbol < 16 {
        assert((prefix + decoded).push(symbol as u16) =~= prefix + decoded.push(symbol as u16));
    } else {
        let repeated = Seq::new(crate::dynamic_header_specs::repeat_count(symbol, extra),
            |index: int| crate::dynamic_header_specs::repeat_value(decoded, decoded.len(), symbol));
        assert((prefix + decoded) + repeated =~= prefix + (decoded + repeated));
    }
}

pub(crate) proof fn expand_frame(prefix: Seq<u16>, tokens: Seq<(nat, nat)>, values: Seq<u16>)
    requires model::expand(Seq::empty(), tokens) == Some(values),
    ensures model::expand(prefix, tokens) == Some(prefix + values),
    decreases tokens.len(),
{
    if tokens.len() == 0 {
        assert(prefix + values =~= prefix);
    } else if let Some(decoded) = model::expand(Seq::empty(), tokens.drop_last()) {
        expand_frame(prefix, tokens.drop_last(), decoded);
        token_frame(prefix, decoded, tokens.last().0, tokens.last().1, values);
    }
}

pub(crate) proof fn scans_compose(
    left: Seq<u16>, right: Seq<u16>,
    before: Seq<crate::Value>, middle: Seq<crate::Value>, after: Seq<crate::Value>,
    left_tokens: Seq<(nat, nat)>, right_tokens: Seq<(nat, nat)>,
)
    requires model::scanned(left, before, middle, left_tokens),
        model::scanned(right, middle, after, right_tokens),
    ensures model::scanned(left + right, before, after, left_tokens + right_tokens),
{
    expand_frame(left, right_tokens, right);
    expand_concat(Seq::empty(), left_tokens, right_tokens);
    assert forall|node: int| 0 <= node < 19 implies #[trigger] after[node].a
        == before[node].a + model::occurrences(left_tokens + right_tokens, node as nat) by {
        occurrences_concat(left_tokens, right_tokens, node as nat);
    }
}

pub(crate) proof fn expand_concat(prefix: Seq<u16>, left: Seq<(nat, nat)>, right: Seq<(nat, nat)>)
    ensures model::expand(prefix, left + right) == match model::expand(prefix, left) {
        Some(values) => model::expand(values, right),
        None => None,
    },
    decreases right.len(),
{
    if right.len() == 0 {
        assert(left + right =~= left);
    } else {
        expand_concat(prefix, left, right.drop_last());
        assert((left + right).drop_last() =~= left + right.drop_last());
    }
}

pub(crate) proof fn occurrences_concat(left: Seq<(nat, nat)>, right: Seq<(nat, nat)>, symbol: nat)
    ensures model::occurrences(left + right, symbol)
        == model::occurrences(left, symbol) + model::occurrences(right, symbol),
    decreases right.len(),
{
    if right.len() == 0 {
        assert(left + right =~= left);
    } else {
        occurrences_concat(left, right.drop_last(), symbol);
        assert((left + right).drop_last() =~= left + right.drop_last());
    }
}

pub(crate) proof fn literal_occurrences(value: u16, count: nat, symbol: nat)
    ensures model::occurrences(model::literals(value, count), symbol)
        == if value == symbol { count } else { 0nat },
    decreases count,
{
    if count > 0 {
        literal_occurrences(value, (count - 1) as nat, symbol);
        assert(model::literals(value, count).drop_last() =~= model::literals(value, (count - 1) as nat));
    }
}

pub(crate) proof fn positive_literal(tokens: Seq<(nat, nat)>, values: Seq<u16>, index: int)
    requires model::expand(Seq::empty(), tokens) == Some(values),
        0 <= index < values.len(), values[index] > 0,
    ensures exists|symbol: nat| 1 <= symbol <= 15
        && #[trigger] model::occurrences(tokens, symbol) > 0,
    decreases tokens.len(),
{
    if tokens.len() > 0 {
        let before = model::expand(Seq::empty(), tokens.drop_last()).unwrap();
        let last = tokens.last();
        assert(model::expand_token(before, last.0, last.1) == Some(values));
        if index < before.len() {
            assert(before[index] == values[index]);
            positive_literal(tokens.drop_last(), before, index);
        } else if last.0 < 16 {
            assert(values[index] == last.0 as u16);
            assert(1 <= last.0 <= 15);
            assert(model::occurrences(tokens, last.0) > 0);
        } else {
            assert(last.0 == 16);
            assert(before.len() > 0 && before.last() == values[index]);
            positive_literal(tokens.drop_last(), before, before.len() as int - 1);
        }
        if index < before.len() || last.0 >= 16 {
            let symbol = choose|symbol: nat| 1 <= symbol <= 15
                && #[trigger] model::occurrences(tokens.drop_last(), symbol) > 0;
            assert(model::occurrences(tokens, symbol) > 0);
        }
    }
}

pub(crate) proof fn literal_run(prefix: Seq<u16>, value: u16, count: nat)
    requires value <= 15,
    ensures model::expand(prefix, model::literals(value, count))
        == Some(prefix + Seq::new(count, |index: int| value)),
    decreases count,
{
    if count > 0 {
        literal_run(prefix, value, (count - 1) as nat);
        assert(model::literals(value, count).drop_last() =~= model::literals(value, (count - 1) as nat));
        assert((prefix + Seq::new((count - 1) as nat, |index: int| value)).push(value)
            =~= prefix + Seq::new(count, |index: int| value));
    } else {
        assert(prefix + Seq::new(count, |index: int| value) =~= prefix);
    }
}

pub(crate) proof fn expanded_occurrence(
    tokens: Seq<(nat, nat)>, values: Seq<u16>, index: int,
)
    requires model::expand(Seq::empty(), tokens) == Some(values), 0 <= index < tokens.len(),
    ensures tokens[index].0 < 19, model::occurrences(tokens, tokens[index].0) > 0,
        tokens[index].0 < 16 ==> tokens[index].1 == 0,
        tokens[index].0 >= 16 ==>
            tokens[index].1 < crate::dynamic_header_specs::repeat_extra_limit(tokens[index].0),
    decreases tokens.len(),
{
    let before = model::expand(Seq::empty(), tokens.drop_last()).unwrap();
    assert(model::expand_token(before, tokens.last().0, tokens.last().1) == Some(values));
    if index < tokens.len() - 1 {
        assert(tokens.drop_last()[index] == tokens[index]);
        expanded_occurrence(tokens.drop_last(), before, index);
    } else {
        assert(tokens[index] == tokens.last());
    }
}

pub(crate) proof fn constructed_codes_ready(
    values: Seq<u16>, before: Seq<crate::Value>, frequencies: Seq<crate::Value>,
    codes: Seq<crate::Value>, tokens: Seq<(nat, nat)>,
)
    requires before.len() >= 19, frequencies.len() >= 19, codes.len() >= 19,
        model::scanned(values, before, frequencies, tokens),
        forall|node: int| 0 <= node < 19 && #[trigger] frequencies[node].a > 0 ==>
            crate::encoder_match_word_specs::node_ready(codes[node]) && codes[node].b <= 7,
    ensures model::coded_tokens_ready(codes, tokens),
{
    assert forall|index: int| 0 <= index < tokens.len() implies
        #[trigger] model::coded_token_ready(codes, tokens[index]) by {
        expanded_occurrence(tokens, values, index);
        let symbol = tokens[index].0 as int;
        assert(frequencies[symbol].a == before[symbol].a + model::occurrences(tokens, symbol as nat));
        assert(frequencies[symbol].a > 0);
    }
}

pub(crate) proof fn group_roundtrip(prefix: Seq<u16>, value: u16, count: nat)
    requires model::admissible(prefix, value, count),
    ensures model::expand(prefix, model::group(prefix, value, count))
        == Some(prefix + Seq::new(count, |index: int| value)),
        1 <= model::group(prefix, value, count).len() <= count,
{
    if value == 0 {
        if count < 3 {
            literal_run(prefix, value, count);
        } else {
            reveal_with_fuel(model::expand, 2);
        }
    } else if model::same(prefix, value) {
        if count < 3 {
            literal_run(prefix, value, count);
        } else {
            reveal_with_fuel(model::expand, 2);
        }
    } else if count < 4 {
        literal_run(prefix, value, count);
    } else {
        reveal_with_fuel(model::expand, 3);
        assert(prefix.push(value) + Seq::new((count - 1) as nat, |index: int| value)
            =~= prefix + Seq::new(count, |index: int| value));
    }
}

pub(crate) proof fn coded_tokens_cost(
    frequencies: Seq<crate::Value>, codes: Seq<crate::Value>,
    extra: Seq<u8>, tokens: Seq<(nat, nat)>,
)
    requires frequencies.len() >= 19, model::coded_tokens_ready(codes, tokens),
        model::code_length_extras(extra),
        forall|symbol: int| 0 <= symbol < 19 ==>
            #[trigger] frequencies[symbol].a == model::occurrences(tokens, symbol as nat),
    ensures crate::encoder_length_encoded_cost_specs::fixed_prefix(frequencies, codes, extra, 0, 19)
        == model::coded_tokens_cost(codes, tokens),
    decreases tokens.len(),
{
    if tokens.len() == 0 {
        crate::encoder_symbol_proofs::zero_fixed(frequencies, codes, extra, 0, 19);
    } else {
        let last = tokens.last();
        let rest = tokens.drop_last();
        assert(model::coded_token_ready(codes, last));
        let symbol = last.0 as int;
        assert(frequencies[symbol].a > 0);
        let before = frequencies.update(symbol, crate::Value {
            a: (frequencies[symbol].a - 1) as u16, b: frequencies[symbol].b,
        });
        assert forall|node: int| 0 <= node < 19 implies
            #[trigger] before[node].a == model::occurrences(rest, node as nat) by {}
        assert forall|index: int| 0 <= index < rest.len() implies
            #[trigger] model::coded_token_ready(codes, rest[index]) by {
            assert(rest[index] == tokens[index]);
        }
        coded_tokens_cost(before, codes, extra, rest);
        crate::encoder_length_encoded_cost_proofs::fixed_frequency_delta(
            before, frequencies, codes, extra, 0, 19, symbol as u32, 1);
        assert(extra[symbol] as nat == if symbol < 16 { 0nat }
            else { crate::dynamic_header_specs::repeat_extra_width(symbol as nat) });
    }
}

}
