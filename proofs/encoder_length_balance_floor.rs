use crate::{
    encoder_length_balance_proofs as balance_lemmas, encoder_length_balance_specs as balance,
    huffman_proofs, huffman_specs as huffman,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn zero_suffix(counts: Seq<u16>, start: nat, end: nat, maximum: nat)
    requires start <= end <= maximum < counts.len(),
        forall|index: int| start < index <= end ==> #[trigger] counts[index] == 0,
    ensures balance::weight(counts, end, maximum) == balance::weight(counts, start, maximum),
    decreases end - start,
{
    if start < end {
        zero_suffix(counts, start, (end - 1) as nat, maximum);
    }
}

pub(crate) proof fn available_bucket(counts: Seq<u16>, bits: nat, maximum: nat)
    requires 1 <= bits < maximum < counts.len(),
        forall|index: int| bits < index < maximum ==> #[trigger] counts[index] == 0,
        balance::weight(counts, (maximum - 1) as nat, maximum) < huffman::capacity(maximum),
        balance::weight(counts, maximum, maximum) > huffman::capacity(maximum),
    ensures huffman::capacity((maximum - bits) as nat) < balance::count(counts, maximum),
{
    zero_suffix(counts, bits, (maximum - 1) as nat, maximum);
    balance_lemmas::slots_weight(counts, bits, maximum);
    balance_lemmas::entry_bound(counts, maximum, maximum);
    huffman_proofs::capacity_positive((maximum - bits) as nat);
    let remaining = huffman::slots(counts, bits);
    let unit = huffman::capacity((maximum - bits) as nat);
    let lower = balance::weight(counts, bits, maximum);
    let total = huffman::capacity(maximum);
    assert(remaining > 0) by(nonlinear_arith)
        requires remaining * unit + lower == total, lower < total, unit > 0;
    assert(lower + unit <= total) by(nonlinear_arith)
        requires remaining * unit + lower == total, remaining > 0, unit > 0;
    assert(huffman::capacity(0) == 1);
    assert(balance::weight(counts, maximum, maximum) == lower + counts[maximum as int]);
}

pub(crate) proof fn literal_distance_floor(counts: Seq<u16>, bits: nat)
    requires counts.len() == 16, 1 <= bits < 15,
        forall|index: int| bits < index < 15 ==> #[trigger] counts[index] == 0,
        balance::weight(counts, 14, 15) < huffman::capacity(15),
        balance::weight(counts, 15, 15) > huffman::capacity(15),
        balance::count(counts, 15) <= 288,
    ensures bits >= 7,
{
    available_bucket(counts, bits, 15);
    if bits < 7 {
        huffman_proofs::capacity_monotone(9, (15 - bits) as nat);
        assert(huffman::capacity(9) == 512) by(compute);
    }
}

}
