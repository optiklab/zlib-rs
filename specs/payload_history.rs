use crate::{
    huffman_specs as h, payload_decode_specs as decode, payload_distance_extra_specs as distance,
    payload_extra_specs as length,
};
use vstd::prelude::*;

verus! {

// DEFLATE RFC 1951 section 3.2.3: Append the bytes of a possibly overlapping backward match to the output history.
pub(crate) open spec fn copied(before: Seq<u8>, offset: nat, count: nat) -> Seq<u8> {
    before + crate::match_copy_specs::repeated(before, offset, count)
}

// RFC 1951 sections 3.2.3 and 3.2.5, using the decoder's existing field meanings.
// DEFLATE RFC 1951 sections 3.2.3 and 3.2.5: Relate one literal or valid length/distance record to its output-history extension.
pub(crate) open spec fn record(
    literals: Seq<u16>, distances: Seq<u16>, source: Seq<bool>,
    before: Seq<u8>, after: Seq<u8>,
) -> bool {
    (exists|symbol: int| 0 <= symbol < 256
        && #[trigger] decode::source_prefix(literals, symbol, source)
        && source.len() == literals[symbol] && after == before.push(symbol as u8))
    || (exists|ls: nat, ds: nat, left: Seq<bool>, right: Seq<bool>, count: usize, offset: usize|
        257 <= ls <= 285 && ds <= 29
        && #[trigger] decode::source_prefix(literals, ls as int, left)
        && #[trigger] decode::source_prefix(distances, ds as int, right)
        && left.len() == literals[ls as int] + h::length_extra(ls)
        && right.len() == distances[ds as int] + h::distance_extra(ds)
        && #[trigger] length::length_value(ls, left.skip(literals[ls as int] as int), count)
        && #[trigger] distance::distance_value(ds, right.skip(distances[ds as int] as int), offset)
        && source == left + right
        && 3 <= count <= 258 && 1 <= offset <= 32768 && offset <= before.len()
        && after == copied(before, offset as nat, count as nat))
}

// DEFLATE RFC 1951 sections 3.2.3 and 3.2.5: Model a sequence of literal and match records before the end-of-block code.
pub(crate) open spec fn prefix(
    literals: Seq<u16>, distances: Seq<u16>, source: Seq<bool>,
    before: Seq<u8>, after: Seq<u8>,
) -> bool
    decreases source.len(),
{
    if source.len() == 0 { after == before }
    else {
        exists|split: nat, middle: Seq<u8>| split < source.len()
            && prefix(literals, distances, source.take(split as int), before, middle)
            && #[trigger] record(literals, distances, source.skip(split as int), middle, after)
    }
}

// DEFLATE RFC 1951 sections 3.2.3 and 3.2.5: Model a payload's output history and final end-of-block code, excluding its block header.
pub(crate) open spec fn payload(
    literals: Seq<u16>, distances: Seq<u16>, source: Seq<bool>,
    before: Seq<u8>, after: Seq<u8>,
) -> bool {
    256 < literals.len() && 1 <= literals[256] <= 15 && literals[256] <= source.len()
        && prefix(literals, distances, source.take(source.len() - literals[256]), before, after)
        && decode::source_prefix(literals, 256, source.skip(source.len() - literals[256]))
}

}
