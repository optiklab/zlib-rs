use crate::{crc32::combine::X2N_TABLE, crc_proofs, crc_specs as model};
use vstd::prelude::*;

verus! {

// RFC mapping: gzip (RFC 1952), section 2.3.1 (CRC32) and appendix 8 (sample CRC code).
// Internal arithmetic helper: powers of two for CRC polynomial exponents, not a separate format
// requirement.
pub(crate) open spec fn power_of_two(index: nat) -> nat
    decreases index,
{
    if index == 0 { 1 } else { 2 * power_of_two((index - 1) as nat) }
}

pub(crate) proof fn power_positive(index: nat)
    ensures power_of_two(index) > 0,
    decreases index,
{
    if index > 0 {
        power_positive((index - 1) as nat);
    }
}

pub(crate) proof fn square_monomial(index: nat)
    ensures model::product(model::shift_bits(model::ONE, power_of_two(index)),
            model::shift_bits(model::ONE, power_of_two(index)))
        == model::shift_bits(model::ONE, power_of_two(index + 1)),
{
    crc_proofs::monomial_product(model::shift_bits(model::ONE, power_of_two(index)),
        power_of_two(index));
    crc_proofs::shift_compose(model::ONE, power_of_two(index), power_of_two(index));
}

// RFC mapping: gzip (RFC 1952), section 2.3.1 (CRC32) and appendix 8 (sample CRC code).
// Internal CRC power-table invariant: successive entries are polynomial squares.
pub(crate) open spec fn square_chain(table: Seq<u32>, index: nat) -> bool
    recommends table.len() == 32, index <= 32,
    decreases 32 - index,
{
    if index >= 32 { true } else {
        model::product(table[index as int], table[index as int])
            == table[if index < 31 { index as int + 1 } else { 0 }]
            && square_chain(table, index + 1)
    }
}

pub(crate) proof fn square_chain_at(table: Seq<u32>, start: nat, index: nat)
    requires table.len() == 32, start <= index < 32, square_chain(table, start),
    ensures model::product(table[index as int], table[index as int])
        == table[if index < 31 { index as int + 1 } else { 0 }],
    decreases index - start,
{
    if start < index {
        square_chain_at(table, start + 1, index);
    }
}

pub(crate) proof fn table_links(index: usize)
    requires index < 32,
    ensures X2N_TABLE@[0] == model::shift_bits(model::ONE, 1),
        model::product(X2N_TABLE@[index as int], X2N_TABLE@[index as int])
            == X2N_TABLE@[if index < 31 { index as int + 1 } else { 0 }],
{
    // Keep corrupted constants as solver-level rejections with a proof summary.
    assert(index >= 32 || X2N_TABLE@[0] == model::shift_bits(model::ONE, 1)) by (compute);
    assert(index >= 32 || square_chain(X2N_TABLE@, 0)) by (compute);
    square_chain_at(X2N_TABLE@, 0, index as nat);
}

pub(crate) proof fn table_value(index: usize)
    requires index < 32,
    ensures X2N_TABLE@[index as int] == model::shift_bits(model::ONE, power_of_two(index as nat)),
    decreases index,
{
    if index == 0 {
        table_links(0);
    } else {
        table_value((index - 1) as usize);
        table_links((index - 1) as usize);
        square_monomial((index - 1) as nat);
    }
}

pub(crate) proof fn power_period(index: nat)
    ensures model::shift_bits(model::ONE, power_of_two(index + 32))
        == model::shift_bits(model::ONE, power_of_two(index)),
    decreases index,
{
    if index == 0 {
        table_links(31);
        table_value(31);
        table_value(0);
        square_monomial(31);
    } else {
        power_period((index - 1) as nat);
        square_monomial(index + 31);
        square_monomial((index - 1) as nat);
    }
}

pub(crate) proof fn table_power(index: u32)
    ensures X2N_TABLE@[(index & 31) as int]
        == model::shift_bits(model::ONE, power_of_two(index as nat)),
    decreases index,
{
    if index < 32 {
        table_value(index as usize);
        assert(index & 31 == index) by (bit_vector) requires index < 32;
    } else {
        table_power((index - 32) as u32);
        power_period((index - 32) as nat);
        assert(((index - 32) as u32) & 31 == index & 31) by (bit_vector)
            requires index >= 32;
    }
}

pub(crate) proof fn table_index(index: u32)
    ensures (index as usize & 31) as int == (index & 31) as int,
        index as usize & 31 < 32,
{
    assert((index as usize & 31) as int == (index & 31) as int
        && index as usize & 31 < 32) by (bit_vector);
}

pub(crate) proof fn length_halves(length: u64)
    ensures length as nat == 2 * ((length >> 1) as nat) + ((length & 1) as nat),
        length & 1 <= 1,
{
    assert(length >> 1 == length / 2 && length & 1 == length % 2
        && length & 1 <= 1) by (bit_vector);
    vstd::arithmetic::div_mod::lemma_fundamental_div_mod(length as int, 2);
}

pub(crate) proof fn iteration_budget(initial: u64, remaining: u64, steps: u32)
    requires steps <= 64, remaining == initial >> steps, remaining > 0,
    ensures steps < 64, remaining >> 1 == initial >> (steps + 1),
        remaining >> 1 < remaining,
{
    assert(steps < 64 && remaining >> 1 == initial >> (steps + 1)
        && remaining >> 1 < remaining) by (bit_vector)
        requires steps <= 64, remaining == initial >> steps, remaining > 0;
}

pub(crate) proof fn residual_shift(value: u32, length: u64, index: u32, next: u32)
    requires next == if length & 1 != 0 {
        model::shift_bits(value, power_of_two(index as nat))
    } else { value },
    ensures model::shift_bits(next, ((length >> 1) as nat) * power_of_two(index as nat + 1))
        == model::shift_bits(value, length as nat * power_of_two(index as nat)),
{
    length_halves(length);
    let power = power_of_two(index as nat);
    let next_power = power_of_two(index as nat + 1);
    let half = (length >> 1) as nat;
    if length & 1 != 0 {
        assert(length as nat * power == power + half * next_power) by (nonlinear_arith)
            requires length as nat == 2 * half + 1, next_power == 2 * power;
        crc_proofs::shift_compose(value, power, half * next_power);
    } else {
        assert(length as nat * power == half * next_power) by (nonlinear_arith)
            requires length as nat == 2 * half, next_power == 2 * power;
    }
}

pub(crate) proof fn raw_concat(start: u32, first: Seq<u8>, second: Seq<u8>)
    ensures model::raw_update(start, first + second)
        == model::raw_update(model::raw_update(start, first), second),
    decreases second.len(),
{
    if second.len() > 0 {
        raw_concat(start, first, second.drop_last());
        assert((first + second).drop_last() =~= first + second.drop_last());
        assert((first + second).last() == second.last());
    } else {
        assert(first + second =~= first);
    }
}

pub(crate) proof fn raw_affine(start: u32, bytes: Seq<u8>)
    ensures model::raw_update(start, bytes)
        == model::shift_bits(start, 8 * bytes.len() as nat) ^ model::raw_update(0, bytes),
    decreases bytes.len(),
{
    if bytes.len() == 0 {
        crc_proofs::bit_identities(start);
    } else {
        let prefix = bytes.drop_last();
        raw_affine(start, prefix);
        let shifted = model::shift_bits(start, 8 * prefix.len() as nat);
        let zero = model::raw_update(0, prefix);
        crc_proofs::xor_reassociate(shifted, zero, bytes.last() as u32);
        crc_proofs::shift_linear(shifted, zero ^ bytes.last() as u32, 8);
        crc_proofs::shift_compose(start, 8 * prefix.len() as nat, 8);
    }
}

pub(crate) proof fn checksum_concat(start: u32, first: Seq<u8>, second: Seq<u8>)
    ensures model::checksum_update(start, first + second)
        == model::shift_bits(model::checksum_update(start, first), 8 * second.len() as nat)
            ^ model::checksum_update(0, second),
{
    raw_concat(!start, first, second);
    let first_raw = model::raw_update(!start, first);
    raw_affine(first_raw, second);
    raw_affine(!0u32, second);
    let count = 8 * second.len() as nat;
    crc_proofs::shift_linear(first_raw, u32::MAX, count);
    assert(!first_raw == first_raw ^ u32::MAX && !0u32 == u32::MAX) by (bit_vector);
    let shifted = model::shift_bits(first_raw, count);
    let ones = model::shift_bits(u32::MAX, count);
    let zero = model::raw_update(0, second);
    assert((shifted ^ ones) ^ !(ones ^ zero) == !(shifted ^ zero)) by (bit_vector);
}

}
