use crate::{bit_specs, huffman_specs as h};
use vstd::prelude::*;

verus! {

// DEFLATE RFC 1951 sections 3.1.1 and 3.2.5: Implementation accounting helper consuming extra bits only when the field is complete.
pub(crate) open spec fn dropped(width: usize, outcome: Option<u16>) -> nat {
    if outcome.is_some() { width as nat } else { 0 }
}

// DEFLATE RFC 1951 sections 3.1.1 and 3.2.5: Decode a low-first field with implementation refill, suspension, and exact buffer accounting.
pub(crate) open spec fn field_result(
    before: u64, count: u8, pending: Seq<bool>, width: usize,
    advanced: nat, word: u64, final_count: u8, outcome: Option<u16>,
) -> bool {
    let source = bit_specs::buffered_bits(before, count) + pending;
    count <= 64 && width <= 15 && pending.len() % 8 == 0
        && advanced == if pending.len() / 8 < bit_specs::needed_bytes(count, width) {
        pending.len() / 8
    } else { bit_specs::needed_bytes(count, width) }
        && outcome.is_some() == (width <= source.len())
        && final_count <= 64
        && final_count as int == count as int + 8 * advanced - dropped(width, outcome)
        && bit_specs::buffered_bits(word, final_count) + pending.skip(8 * advanced as int)
            == source.skip(dropped(width, outcome) as int)
        && match outcome {
            Some(value) => value as nat == bit_specs::low_first_value(source.take(width as int))
                && value < (1u64 << width),
            None => true,
        }
        && exists|loaded: u64|
            #[trigger] bit_specs::filled_word(before, count, loaded, pending.take(8 * advanced as int))
                && word == loaded >> (dropped(width, outcome) as u8)
}

// DEFLATE RFC 1951 sections 3.1.1 and 3.2.5: Decode a match length as its symbol base plus low-first extra bits.
pub(crate) open spec fn length_value(symbol: nat, source: Seq<bool>, length: usize) -> bool {
    257 <= symbol <= 285 && h::length_extra(symbol) <= source.len()
        && length as int == h::length_base(symbol)
            + bit_specs::low_first_value(source.take(h::length_extra(symbol) as int))
}

// DEFLATE RFC 1951 section 3.2.5: Model length extra-bit decoding with implementation saved-length and consumed-bit counters.
pub(crate) open spec fn length_path(
    before: u64, count: u8, pending: Seq<bool>, width: usize, advanced: nat, word: u64, final_count: u8,
    old_length: usize, old_back: usize, old_was: usize,
    length: usize, back: usize, was: usize, complete: bool, outcome: Option<u16>,
) -> bool {
    field_result(before, count, pending, width, advanced, word, final_count, outcome)
        && complete == outcome.is_some()
        && match outcome {
            Some(value) => length == old_length as int + value && back == old_back as int + width
                && was == length,
            None => length == old_length && back == old_back && was == old_was,
        }
}

// DEFLATE RFC 1951 section 3.2.5: Require an implementation length-extra path through field completion or input suspension.
pub(crate) open spec fn length_result(
    before: u64, count: u8, pending: Seq<bool>, width: usize, advanced: nat, word: u64, final_count: u8,
    old_length: usize, old_back: usize, old_was: usize,
    length: usize, back: usize, was: usize, complete: bool,
) -> bool {
    exists|outcome: Option<u16>| #[trigger] length_path(before, count, pending, width, advanced,
        word, final_count, old_length, old_back, old_was, length, back, was, complete, outcome)
}

}
