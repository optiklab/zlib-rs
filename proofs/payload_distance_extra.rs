use crate::{
    bit_specs, header_state::Mode, huffman_proofs as facts, huffman_specs as h,
    payload_distance_extra_specs as model, payload_distance_specs as distance,
    payload_extra_specs as field, Code,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn limit_boundaries(offset: usize, maximum: usize)
    ensures model::routing(false, maximum, offset, Mode::Match),
        model::routing(true, offset, offset, Mode::Match),
{
}

pub(crate) proof fn distance_completion_bounds(
    table: Seq<Code>, width: usize, before: u64, count: u8, pending: Seq<bool>,
    advanced: nat, word: u64, final_count: u8, old_back: usize, old_offset: usize, old_extra: usize,
    back: usize, offset: usize, extra: usize,
)
    requires distance::result(table, width, before, count, pending, advanced, word, final_count,
        old_back, old_offset, old_extra, back, offset, extra, Some(Mode::DistExt)),
    ensures back <= 45, offset <= 65535, extra <= 15,
{
    let outcome = choose|outcome: Option<(Code, u8)>|
        #[trigger] distance::path(table, width, before, count, pending, advanced, word, final_count,
            old_back, old_offset, old_extra, back, offset, extra, outcome, Some(Mode::DistExt));
    if let Some((code, root)) = outcome {
        let op = code.op;
        assert(op & 15 <= 15) by (bit_vector);
        assert(root as int + code.bits <= 15);
    }
}

pub(crate) proof fn distance_bounds(symbol: nat, value: u16)
    requires symbol <= 29,
        value < (1u64 << (h::distance_extra(symbol) as u64)),
    ensures 1 <= h::distance_base(symbol) + value <= 32768,
{
    let width = h::distance_extra(symbol) as u64;
    assert(width <= 13);
    facts::u32_shift_capacity(width as u32);
    assert((1u32 << (width as u32)) as u64 == 1u64 << width) by (bit_vector)
        requires width <= 13;
    assert(1 <= (1u64 << width) <= 8192) by (bit_vector) requires width <= 13;
    if symbol <= 3 {
        assert(value == 0);
    } else {
        facts::capacity_product(width as nat, 1);
        assert(h::capacity(1) == 2) by (compute);
        let remainder = symbol % 2;
        let capacity = h::capacity(width as nat);
        assert(0 <= remainder * capacity <= capacity) by (nonlinear_arith)
            requires 0 <= remainder < 2, capacity > 0;
    }
}

pub(crate) proof fn distance_source_step(
    symbol: nat, before: u64, count: u8, pending: Seq<bool>, width: usize,
    advanced: nat, word: u64, final_count: u8, value: u16,
)
    requires symbol <= 29, width == h::distance_extra(symbol),
        field::field_result(before, count, pending, width, advanced, word, final_count, Some(value)),
    ensures value as nat == bit_specs::low_first_value(
            (bit_specs::buffered_bits(before, count) + pending).take(h::distance_extra(symbol) as int)),
        1 <= h::distance_base(symbol) + value <= 32768,
        final_count as int == count as int + 8 * advanced - h::distance_extra(symbol),
        bit_specs::buffered_bits(word, final_count) + pending.skip(8 * advanced as int)
            == (bit_specs::buffered_bits(before, count) + pending).skip(h::distance_extra(symbol) as int),
{
    assert(h::distance_extra(symbol) <= 13);
    distance_bounds(symbol, value);
}

}
