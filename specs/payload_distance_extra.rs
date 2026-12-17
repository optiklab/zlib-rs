use crate::{bit_specs, header_state::Mode, huffman_specs as h, payload_extra_specs as field};
use vstd::prelude::*;

verus! {

// Compatibility: 5dbef501d08c31190bedf07dae5d3d3a29149831, inflate.rs,
// State::{len_and_friends,dispatch}, DistExt. Native INFLATE_STRICT is false.
// DEFLATE RFC 1951 section 3.2.5: Model the implementation's optional maximum-distance check, not an unconditional RFC validation rule.
pub(crate) open spec fn routing(strict: bool, maximum: usize, offset: usize, mode: Mode) -> bool {
    mode == if strict && offset > maximum { Mode::Bad } else { Mode::Match }
}

// RFC 1951 sections 3.1.1 and 3.2.5: low-first extra bits plus distance base.
// DEFLATE RFC 1951 sections 3.1.1 and 3.2.5: Decode a distance as its symbol base plus low-first extra bits.
pub(crate) open spec fn distance_value(symbol: nat, source: Seq<bool>, offset: usize) -> bool {
    symbol <= 29 && h::distance_extra(symbol) <= source.len()
        && offset as int == h::distance_base(symbol)
            + bit_specs::low_first_value(source.take(h::distance_extra(symbol) as int))
}

// DEFLATE RFC 1951 sections 3.1.1 and 3.2.5: Model distance extra-bit decoding with implementation accounting and optional strict routing.
pub(crate) open spec fn path(
    before: u64, count: u8, pending: Seq<bool>, width: usize,
    advanced: nat, word: u64, final_count: u8, old_offset: usize, old_back: usize,
    offset: usize, back: usize, maximum: usize, strict: bool, mode: Option<Mode>, outcome: Option<u16>,
) -> bool {
    field::field_result(before, count, pending, width, advanced, word, final_count, outcome)
        && match (outcome, mode) {
            (None, None) => offset == old_offset && back == old_back,
            (Some(value), Some(next)) => offset as int == old_offset as int + value
                && back as int == old_back as int + width
                && routing(strict, maximum, offset, next),
            _ => false,
        }
}

// DEFLATE RFC 1951 section 3.2.5: Require an implementation distance-extra path through completion, optional rejection, or input suspension.
pub(crate) open spec fn result(
    before: u64, count: u8, pending: Seq<bool>, width: usize,
    advanced: nat, word: u64, final_count: u8, old_offset: usize, old_back: usize,
    offset: usize, back: usize, maximum: usize, strict: bool, mode: Option<Mode>,
) -> bool {
    exists|outcome: Option<u16>|
        #[trigger] path(before, count, pending, width, advanced, word, final_count,
            old_offset, old_back, offset, back, maximum, strict, mode, outcome)
}

}
