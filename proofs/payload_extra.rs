use crate::{
    bit_specs, header_state::Mode, huffman_proofs as facts, huffman_specs as h,
    payload_extra_specs as model, payload_state_specs as state, Code,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn literal_completion_bounds(
    table: Seq<Code>, width: usize, before: u64, count: u8, pending: Seq<bool>,
    advanced: nat, word: u64, final_count: u8, old_length: usize, old_extra: usize,
    back: usize, length: usize, extra: usize,
)
    requires state::literal_read(table, width, before, count, pending, advanced, word,
        final_count, old_length, old_extra, back, length, extra, Some(Mode::LenExt)),
    ensures back <= 15, length <= 65535, extra <= 15,
{
    let outcome = choose|outcome: Option<(Code, u8)>|
        #[trigger] state::literal_read_path(table, width, before, count, pending, advanced,
            word, final_count, old_length, old_extra, back, length, extra, outcome, Some(Mode::LenExt));
    if let Some((code, root)) = outcome {
        let op = code.op;
        assert(op & 15 <= 15) by (bit_vector);
        assert(root as int + code.bits <= 15);
    }
}

pub(crate) proof fn length_bounds(symbol: nat, value: u16)
    requires 257 <= symbol <= 285,
        value < (1u64 << (h::length_extra(symbol) as u64)),
    ensures 3 <= h::length_base(symbol) + value <= 258,
{
    let width = h::length_extra(symbol) as u64;
    assert(width <= 5);
    facts::u32_shift_capacity(width as u32);
    assert((1u32 << (width as u32)) as u64 == 1u64 << width) by (bit_vector)
        requires width <= 5;
    assert(1 <= (1u64 << width) <= 32) by (bit_vector) requires width <= 5;
    if symbol <= 264 || symbol == 285 {
        assert(value == 0);
    } else {
        facts::capacity_product(width as nat, 2);
        assert(h::capacity(2) == 4) by (compute);
        let remainder = (symbol - 265) % 4;
        let capacity = h::capacity(width as nat);
        assert(remainder * capacity <= 3 * capacity) by (nonlinear_arith)
            requires 0 <= remainder < 4, capacity > 0;
        assert(remainder * capacity >= 0) by (nonlinear_arith)
            requires remainder >= 0, capacity > 0;
    }
}

pub(crate) proof fn length_source_step(
    symbol: nat, before: u64, count: u8, pending: Seq<bool>, width: usize,
    advanced: nat, word: u64, final_count: u8, value: u16,
)
    requires 257 <= symbol <= 285, width == h::length_extra(symbol),
        model::field_result(before, count, pending, width, advanced, word, final_count, Some(value)),
    ensures value as nat == bit_specs::low_first_value(
            (bit_specs::buffered_bits(before, count) + pending).take(h::length_extra(symbol) as int)),
        3 <= h::length_base(symbol) + value <= 258,
        final_count as int == count as int + 8 * advanced - h::length_extra(symbol),
        bit_specs::buffered_bits(word, final_count) + pending.skip(8 * advanced as int)
            == (bit_specs::buffered_bits(before, count) + pending).skip(h::length_extra(symbol) as int),
{
    assert(h::length_extra(symbol) <= 5);
    length_bounds(symbol, value);
}

}
