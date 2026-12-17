use crate::constructor_pages_specs as ownership;
use crate::huffman_specs as h;
use vstd::prelude::*;

verus! {

// DEFLATE RFC 1951 section 3.2.2: Table-cost helper locating a sorted symbol position in a code-length bucket.
pub(crate) open spec fn bucket(counts: Seq<u16>, position: nat, level: nat) -> bool {
    counts.len() == 16 && 1 <= level <= 15
        && h::before(counts, level) <= position < h::before(counts, level + 1)
}

// DEFLATE RFC 1951 section 3.2.2: Table-cost helper selecting the code length at a sorted symbol position.
pub(crate) open spec fn source_length(counts: Seq<u16>, position: nat) -> nat {
    choose|level: nat| #[trigger] bucket(counts, position, level)
}

// DEFLATE RFC 1951 section 3.2.2: Table-cost helper deriving a root-prefix group from the canonical-code cursor.
pub(crate) open spec fn root_key(counts: Seq<u16>, root: nat, position: nat) -> int {
    h::normalized_cursor(counts, source_length(counts, position), position)
        / h::capacity((32 - root) as nat)
}

// DEFLATE RFC 1951 section 3.2.2: Identify the first sorted symbol in an implementation subtable group.
pub(crate) open spec fn first_group(counts: Seq<u16>, root: nat, max: nat,
    position: nat) -> bool {
    counts.len() == 16 && position < h::before(counts, 16)
        && 1 <= root < source_length(counts, position) <= max <= 15
        && forall|earlier: nat| earlier < position && root < source_length(counts, earlier) <= 15
            ==> #[trigger] root_key(counts, root, earlier) != root_key(counts, root, position)
}

// DEFLATE RFC 1951 section 3.2.2: Charge implementation subtable capacity to the first symbol of its group.
pub(crate) open spec fn charge(counts: Seq<u16>, root: nat, max: nat,
    position: nat) -> nat {
    if first_group(counts, root, max, position) {
        h::capacity(ownership::opening_width(counts, position,
            source_length(counts, position), root, max)) as nat
    } else { 0 }
}

// DEFLATE RFC 1951 section 3.2.2: Sum implementation subtable charges for a processed symbol prefix.
pub(crate) open spec fn sum(counts: Seq<u16>, root: nat, max: nat, processed: nat) -> nat
    decreases processed,
{
    if processed == 0 { 0 }
    else { sum(counts, root, max, (processed - 1) as nat)
        + charge(counts, root, max, (processed - 1) as nat) }
}

// DEFLATE RFC 1951 sections 3.2.2 and 3.2.7: Helper tracking available prefixes and remaining leaves through a complete 15-bit-bounded tree.
pub(crate) open spec fn path(counts: Seq<u16>, depth: nat, available: nat,
    remaining: nat) -> bool
    decreases 16 - depth,
{
    counts.len() == 16 && 1 <= depth <= 15 && available <= remaining
        && counts[depth as int] <= available
        && if depth == 15 {
            available == counts[depth as int] && remaining == counts[depth as int]
        } else {
            path(counts, depth + 1, 2 * (available - counts[depth as int]) as nat,
                (remaining - counts[depth as int]) as nat)
        }
}

}
