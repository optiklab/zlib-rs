use crate::tree_run::Run;
use crate::{bit_specs as bits, dynamic_header_specs as decoder};
use vstd::prelude::*;

verus! {

// RFC 1951 3.2.7: reuse the decoder's literal/repeat interpretation.
// DEFLATE, RFC 1951 section 3.2.7: expands a literal length or repeat symbol, rejecting invalid extras and missing previous lengths.
pub(crate) open spec fn expand_token(prefix: Seq<u16>, symbol: nat, extra: nat) -> Option<Seq<u16>> {
    if symbol < 16 && extra == 0 {
        Some(prefix.push(symbol as u16))
    } else if 16 <= symbol <= 18 && extra < decoder::repeat_extra_limit(symbol)
        && (symbol != 16 || prefix.len() > 0) {
        Some(prefix + Seq::new(decoder::repeat_count(symbol, extra),
            |index: int| decoder::repeat_value(prefix, prefix.len(), symbol)))
    } else {
        None
    }
}

// DEFLATE, RFC 1951 section 3.2.7: expands code-length tokens in order and propagates invalid-token failure.
pub(crate) open spec fn expand(prefix: Seq<u16>, tokens: Seq<(nat, nat)>) -> Option<Seq<u16>>
    decreases tokens.len(),
{
    if tokens.len() == 0 { Some(prefix) }
    else {
        match expand(prefix, tokens.drop_last()) {
            Some(values) => expand_token(values, tokens.last().0, tokens.last().1),
            None => None,
        }
    }
}

// DEFLATE, RFC 1951 section 3.2.7: constructs repeated literal code-length tokens with zero extra values.
pub(crate) open spec fn literals(value: u16, count: nat) -> Seq<(nat, nat)> {
    Seq::new(count, |index: int| (value as nat, 0nat))
}

// DEFLATE, RFC 1951 section 3.2.7: internal histogram count totals occurrences of one code-length symbol.
pub(crate) open spec fn occurrences(tokens: Seq<(nat, nat)>, symbol: nat) -> nat
    decreases tokens.len(),
{
    if tokens.len() == 0 { 0 }
    else { occurrences(tokens.drop_last(), symbol) + if tokens.last().0 == symbol { 1nat } else { 0nat } }
}

// DEFLATE, RFC 1951 section 3.2.7: internal readiness requires usable code-length codes and valid extra values for every token.
pub(crate) open spec fn coded_tokens_ready(
    tree: Seq<crate::Value>, tokens: Seq<(nat, nat)>,
) -> bool {
    tree.len() >= 19 && forall|index: int| 0 <= index < tokens.len() ==>
        #[trigger] coded_token_ready(tree, tokens[index])
}

// DEFLATE, RFC 1951 section 3.2.7: bounds a token's symbol, extra value, and stored code width to at most seven bits.
pub(crate) open spec fn coded_token_ready(tree: Seq<crate::Value>, token: (nat, nat)) -> bool {
    tree.len() >= 19 && token.0 < 19
        && crate::encoder_match_word_specs::node_ready(tree[token.0 as int])
        && tree[token.0 as int].b <= 7
        && if token.0 < 16 { token.1 == 0 }
            else { token.1 < decoder::repeat_extra_limit(token.0) }
}

// DEFLATE, RFC 1951 sections 3.2.2 and 3.2.7: extracts a prefix of code-length alphabet widths from internal tree entries.
pub(crate) open spec fn lengths(tree: Seq<crate::Value>, used: nat) -> Seq<u16> {
    Seq::new(used, |index: int| tree[index].b)
}

// DEFLATE, RFC 1951 section 3.2.7: requires zero extra bits for literal lengths and the specified widths for repeat symbols.
pub(crate) open spec fn code_length_extras(extra: Seq<u8>) -> bool {
    extra.len() >= 19 && forall|symbol: int| 0 <= symbol < 19 ==>
        #[trigger] extra[symbol] as nat
            == if symbol < 16 { 0nat } else { decoder::repeat_extra_width(symbol as nat) }
}

// DEFLATE, RFC 1951 section 3.2.7: counts a code-length token's Huffman bits and repeat extra bits.
pub(crate) open spec fn coded_token_size(tree: Seq<crate::Value>, token: (nat, nat)) -> nat
    recommends coded_token_ready(tree, token),
{
    tree[token.0 as int].b as nat
        + if token.0 < 16 { 0nat } else { decoder::repeat_extra_width(token.0) }
}

// DEFLATE, RFC 1951 section 3.2.7: internal cost sums encoded code-length token widths.
pub(crate) open spec fn coded_tokens_cost(tree: Seq<crate::Value>, tokens: Seq<(nat, nat)>) -> nat
    recommends coded_tokens_ready(tree, tokens),
    decreases tokens.len(),
{
    if tokens.len() == 0 { 0 }
    else { coded_tokens_cost(tree, tokens.drop_last()) + coded_token_size(tree, tokens.last()) }
}

// DEFLATE, RFC 1951 sections 3.1.1 and 3.2.7: emits a stored code-length code followed by low-bit-first repeat extra bits.
pub(crate) open spec fn coded_token_bits(tree: Seq<crate::Value>, token: (nat, nat)) -> Seq<bool>
    recommends coded_token_ready(tree, token),
{
    bits::buffered_bits(tree[token.0 as int].a as u64, tree[token.0 as int].b as u8)
        + bits::buffered_bits(token.1 as u64,
            if token.0 < 16 { 0u8 } else { decoder::repeat_extra_width(token.0) as u8 })
}

// DEFLATE, RFC 1951 sections 3.1.1 and 3.2.7: concatenates stored code-length token encodings in sequence order.
pub(crate) open spec fn coded_tokens_bits(tree: Seq<crate::Value>, tokens: Seq<(nat, nat)>) -> Seq<bool>
    recommends coded_tokens_ready(tree, tokens),
    decreases tokens.len(),
{
    if tokens.len() == 0 { Seq::empty() }
    else { coded_tokens_bits(tree, tokens.drop_last()) + coded_token_bits(tree, tokens.last()) }
}

// DEFLATE, RFC 1951 sections 3.1.1, 3.2.2, and 3.2.7: emits a canonical code-length code and its repeat extra bits.
pub(crate) open spec fn canonical_token_bits(values: Seq<u16>, token: (nat, nat)) -> Seq<bool>
    recommends token.0 < values.len(), 1 <= values[token.0 as int] <= 15,
{
    crate::encoder_code_specs::bits(
        crate::huffman_specs::canonical_code(values, token.0 as int) as u16,
        values[token.0 as int])
        + bits::buffered_bits(token.1 as u64,
            if token.0 < 16 { 0u8 } else { decoder::repeat_extra_width(token.0) as u8 })
}

// DEFLATE, RFC 1951 sections 3.1.1, 3.2.2, and 3.2.7: concatenates canonical code-length token encodings.
pub(crate) open spec fn canonical_tokens_bits(values: Seq<u16>, tokens: Seq<(nat, nat)>) -> Seq<bool>
    recommends forall|index: int| 0 <= index < tokens.len() ==>
        tokens[index].0 < values.len() && 1 <= values[tokens[index].0 as int] <= 15,
    decreases tokens.len(),
{
    if tokens.len() == 0 { Seq::empty() }
    else { canonical_tokens_bits(values, tokens.drop_last())
        + canonical_token_bits(values, tokens.last()) }
}

// DEFLATE, RFC 1951 section 3.2.7: internal scan requires exact token expansion and adds each symbol's frequency to the tree.
pub(crate) open spec fn scanned(
    values: Seq<u16>, before: Seq<crate::Value>, after: Seq<crate::Value>, tokens: Seq<(nat, nat)>,
) -> bool {
    expand(Seq::empty(), tokens) == Some(values)
        && forall|node: int| 0 <= node < 19 ==> #[trigger] after[node].a
            == before[node].a + occurrences(tokens, node as nat)
}

// DEFLATE, RFC 1951 section 3.2.7: tests whether a previous code length exists and equals the proposed repeated value.
pub(crate) open spec fn same(prefix: Seq<u16>, value: u16) -> bool {
    prefix.len() > 0 && prefix.last() == value
}

// DEFLATE, RFC 1951 section 3.2.7: internal grouping chooses literal or repeat tokens using the previous code length.
pub(crate) open spec fn group(prefix: Seq<u16>, value: u16, count: nat) -> Seq<(nat, nat)> {
    group_with_previous(same(prefix, value), value, count)
}

// DEFLATE, RFC 1951 section 3.2.7: internal policy chooses literal lengths, zero repeats, or previous-length repeats from the run count.
pub(crate) open spec fn group_with_previous(previous_matches: bool, value: u16, count: nat) -> Seq<(nat, nat)> {
    if value == 0 {
        if count < 3 { literals(0, count) }
        else if count <= 10 { seq![(17nat, (count - 3) as nat)] }
        else { seq![(18nat, (count - 11) as nat)] }
    } else if previous_matches {
        if count < 3 { literals(value, count) }
        else { seq![(16nat, (count - 3) as nat)] }
    } else {
        if count < 4 { literals(value, count) }
        else { seq![(value as nat, 0nat), (16nat, (count - 4) as nat)] }
    }
}

// DEFLATE, RFC 1951 section 3.2.7: maps internal run variants to literal and repeat symbols with their extra values.
pub(crate) open spec fn tokens(run: Run) -> Seq<(nat, nat)> {
    match run {
        Run::Literals { value, count } => literals(value, count as nat),
        Run::Previous { value, first, extra } =>
            (if first { seq![(value as nat, 0nat)] } else { Seq::empty() }) + seq![(16nat, extra as nat)],
        Run::ZeroShort { extra } => seq![(17nat, extra as nat)],
        Run::ZeroLong { extra } => seq![(18nat, extra as nat)],
    }
}

// DEFLATE, RFC 1951 section 3.2.7: internal run validity bounds literal groups and repeat extras, reserving previous-length runs for nonzero lengths.
pub(crate) open spec fn valid(run: Run) -> bool {
    match run {
        Run::Literals { value, count } => value <= 15 && 1 <= count <= 3,
        Run::Previous { value, first, extra } => 1 <= value <= 15 && extra < 4,
        Run::ZeroShort { extra } => extra < 8,
        Run::ZeroLong { extra } => extra < 128,
    }
}

// DEFLATE, RFC 1951 section 3.2.7: internal grouping bounds allow 138 zeros, six previous lengths, or seven lengths with an initial literal.
pub(crate) open spec fn admissible(prefix: Seq<u16>, value: u16, count: nat) -> bool {
    value <= 15 && 1 <= count
        && if value == 0 { count <= 138 }
            else if same(prefix, value) { count <= 6 }
            else { count <= 7 }
}

}
