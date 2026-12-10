use vstd::prelude::*;

verus! {

// DEFLATE, RFC 1951 section 4 (non-normative): internal search budget interprets a zero counter as 65536 attempts.
pub(crate) open spec fn chain_budget(chain: u16) -> nat {
    if chain == 0 { 65536 } else { chain as nat }
}

// DEFLATE, RFC 1951 section 4 (non-normative): internal match probe counts equal bytes in an eight-byte prefix.
pub(crate) open spec fn prefix8(left: Seq<u8>, right: Seq<u8>) -> nat {
    if left[0] != right[0] { 0 }
    else if left[1] != right[1] { 1 }
    else if left[2] != right[2] { 2 }
    else if left[3] != right[3] { 3 }
    else if left[4] != right[4] { 4 }
    else if left[5] != right[5] { 5 }
    else if left[6] != right[6] { 6 }
    else if left[7] != right[7] { 7 }
    else { 8 }
}

// DEFLATE, RFC 1951 section 4 (non-normative): internal hash chain visits nonincreasing positions until its limit or budget.
#[verifier::opaque]
pub(crate) open spec fn ordered_chain(
    prev: Seq<u16>, current: u16, limit: u16, budget: nat,
) -> bool
    decreases budget,
{
    if budget <= 1 {
        true
    } else {
        let next = prev[((current as usize) & ((prev.len() - 1) as usize)) as int];
        next <= current && (next <= limit
            || ordered_chain(prev, next, limit, (budget - 1) as nat))
    }
}

// DEFLATE, RFC 1951 section 4 (non-normative): internal circular hash links point backward for recent positions.
pub(crate) open spec fn recent_links(links: Seq<u16>, upper: nat) -> bool {
    0 < links.len() <= 32768 && 1 <= upper <= 65536
        && forall|i: int| 1 <= i < upper && upper <= i + links.len() ==>
            (#[trigger] links[((i as usize) & ((links.len() - 1) as usize)) as int] as int) < i
}

// DEFLATE, RFC 1951 section 4 (non-normative): internal hash window widths are powers of two from 512 through 32768.
pub(crate) open spec fn hash_window_width(width: nat) -> bool {
    width == 512 || width == 1024 || width == 2048 || width == 4096
        || width == 8192 || width == 16384 || width == 32768
}

// DEFLATE, RFC 1951 section 4 (non-normative): internal chain search tests two eight-byte regions and returns its remaining search state.
#[verifier::opaque]
pub(crate) open spec fn probe_search(
    window: Seq<u8>, prev: Seq<u16>, scan: usize, offset: usize,
    match_offset: u16, current: u16, chain: u16, limit: u16,
) -> (bool, u16, u16)
    decreases chain_budget(chain),
{
    let candidate = current as int - match_offset;
    if window.subrange(candidate + offset, candidate + offset + 8)
            == window.subrange(scan as int + offset, scan as int + offset + 8)
        && window.subrange(candidate, candidate + 8)
            == window.subrange(scan as int, scan as int + 8)
    {
        (true, current, chain)
    } else if chain == 1 {
        (false, current, 0)
    } else {
        let remaining = if chain == 0 { 65535u16 } else { (chain - 1) as u16 };
        let next = prev[((current as usize) & ((prev.len() - 1) as usize)) as int];
        if next <= limit {
            (false, next, remaining)
        } else {
            probe_search(window, prev, scan, offset, match_offset, next, remaining, limit)
        }
    }
}

// DEFLATE, RFC 1951 section 4 (non-normative): internal chain search finds a better short prefix or an eight-byte match.
// Some(0) marks the eight-byte match.
#[verifier::opaque]
pub(crate) open spec fn prefix_search(
    window: Seq<u8>, prev: Seq<u16>, scan: usize, best: usize,
    match_offset: u16, current: u16, chain: u16, limit: u16,
) -> (Option<usize>, u16, u16)
    decreases chain_budget(chain),
{
    let candidate = current as int - match_offset;
    let count = prefix8(window.subrange(scan as int, scan as int + 8),
        window.subrange(candidate, candidate + 8));
    if count == 8 {
        (Some(0), current, chain)
    } else if count > best {
        (Some(count as usize), current, chain)
    } else if chain == 1 {
        (None, current, 0)
    } else {
        let remaining = if chain == 0 { 65535u16 } else { (chain - 1) as u16 };
        let next = prev[((current as usize) & ((prev.len() - 1) as usize)) as int];
        if next <= limit {
            (None, next, remaining)
        } else {
            prefix_search(window, prev, scan, best, match_offset, next, remaining, limit)
        }
    }
}

// DEFLATE, RFC 1951 section 4 (non-normative): internal match predicate requires equal bounded prefixes.
pub(crate) open spec fn matching(left: Seq<u8>, right: Seq<u8>, count: nat) -> bool {
    count <= left.len() && count <= right.len()
        && forall|index: int| 0 <= index < count ==> #[trigger] left[index] == right[index]
}

// DEFLATE, RFC 1951 section 4 (non-normative): internal longest prefix ends at a sequence boundary or the first unequal byte.
pub(crate) open spec fn longest(left: Seq<u8>, right: Seq<u8>, count: nat) -> bool {
    matching(left, right, count)
        && (count == left.len() || count == right.len() || left[count as int] != right[count as int])
}

// DEFLATE, RFC 1951 section 4 (non-normative): internal word comparison uses the XOR of two probe words.
pub(crate) open spec fn word_pair(word: u64, left: u64, right: u64) -> bool {
    word == left ^ right
}

// DEFLATE, RFC 1951 sections 3.2.3 and 3.2.5: internal distance-one probe relates its source slice and preceding byte to input.
pub(crate) open spec fn rle_window(input: Seq<u8>, src: Seq<u8>, position: nat, byte: u8) -> bool {
    0 < position && position + src.len() <= input.len() && input[position as int - 1] == byte
        && src == input.subrange(position as int, (position + src.len()) as int)
}

// DEFLATE, RFC 1951 section 3.2.3: internal match windows represent equal-sized input slices separated by a backward distance.
pub(crate) open spec fn window_pair(
    input: Seq<u8>, left: Seq<u8>, right: Seq<u8>, position: nat, distance: nat,
) -> bool {
    0 < distance <= position && position + left.len() <= input.len() && right.len() == left.len()
        && left == input.subrange(position as int, (position + left.len()) as int)
        && right == input.subrange((position - distance) as int, (position - distance + right.len()) as int)
}

// DEFLATE, RFC 1951 section 3.2.5: internal window correspondence includes history and at most 258 lookahead bytes.
pub(crate) open spec fn lz_window(
    input: Seq<u8>, window: Seq<u8>, start: nat, position: nat, lookahead: nat,
) -> bool {
    let readable = if lookahead < 258 { lookahead } else { 258 };
    start <= position && position + lookahead <= input.len()
        && start + readable <= window.len()
        && window.take((start + readable) as int)
            == input.subrange((position - start) as int, (position + readable) as int)
}

// DEFLATE, RFC 1951 section 3.2.3: internal window correspondence includes history and all available lookahead bytes.
pub(crate) open spec fn full_lz_window(
    input: Seq<u8>, window: Seq<u8>, start: nat, position: nat, lookahead: nat,
) -> bool {
    start <= position && position + lookahead <= input.len()
        && start + lookahead <= window.len()
        && window.take((start + lookahead) as int)
            == input.subrange((position - start) as int, (position + lookahead) as int)
}

// DEFLATE, RFC 1951 section 3.2.5: internal 258-byte run probe has two initial repeated bytes and a 256-byte tail.
pub(crate) open spec fn rle_tail_window(input: Seq<u8>, tail: Seq<u8>, position: nat, byte: u8) -> bool {
    0 < position && position + 258 <= input.len() && tail.len() == 256
        && input[position as int - 1] == byte && input[position as int] == byte
        && input[position as int + 1] == byte
        && tail == input.subrange((position + 2) as int, (position + 258) as int)
}

// DEFLATE, RFC 1951 section 3.2.5: internal run probe contains the preceding byte and 258 possible match bytes.
pub(crate) open spec fn rle_probe_window(input: Seq<u8>, scan: Seq<u8>, start: nat) -> bool {
    0 < start && start + 258 <= input.len() && scan.len() == 259
        && scan == input.subrange((start - 1) as int, (start + 258) as int)
}

// DEFLATE, RFC 1951 section 3.2.5: internal 259-byte run buffer matches input only through the available lookahead, capped at 258.
pub(crate) open spec fn rle_available_window(
    input: Seq<u8>, scan: Seq<u8>, start: nat, lookahead: nat,
) -> bool {
    let readable = if lookahead < 258 { lookahead } else { 258 };
    0 < start && start + lookahead <= input.len() && scan.len() == 259
        && scan.take((readable + 1) as int)
            == input.subrange((start - 1) as int, (start + readable) as int)
}

// DEFLATE, RFC 1951 section 3.2.5: internal run source reserves 258 bytes and matches input from the preceding byte through lookahead.
pub(crate) open spec fn rle_source_window(
    input: Seq<u8>, window: Seq<u8>, start: nat, position: nat, lookahead: nat,
) -> bool {
    let readable = if lookahead < 258 { lookahead } else { 258 };
    0 < start && start + 258 <= window.len()
        && 0 < position && position + lookahead <= input.len()
        && forall|index: int| -1 <= index < readable ==>
            #[trigger] input[position + index] == window[start + index]
}

// DEFLATE, RFC 1951 section 4 (non-normative): internal capacity partitions the window into consumed space, lookahead, and free space.
pub(crate) open spec fn window_capacity(
    size: nat, start: nat, lookahead: nat, free: nat,
) -> bool {
    start + lookahead + free == size
}

// DEFLATE, RFC 1951 section 3.2.3: internal window invariant matches input throughout lookahead and the preceding byte when available.
pub(crate) open spec fn window_input(
    input: Seq<u8>, window: Seq<u8>, start: nat, position: nat, lookahead: nat,
) -> bool {
    start + lookahead <= window.len() && position + lookahead <= input.len()
        && forall|index: int| -1 <= index < lookahead
            && 0 <= start + index && 0 <= position + index ==>
                #[trigger] input[position + index] == window[start + index]
}

// DEFLATE, RFC 1951 section 3.2.5: internal pending run window matches input from the preceding byte through at most 258 lookahead bytes.
pub(crate) open spec fn rle_pending_window(
    input: Seq<u8>, window: Seq<u8>, start: nat, position: nat, lookahead: nat,
) -> bool {
    let readable = if lookahead < 258 { lookahead } else { 258 };
    0 < start && start + lookahead <= window.len()
        && 0 < position && position + lookahead <= input.len()
        && window.subrange((start - 1) as int, (start + readable) as int)
            == input.subrange((position - 1) as int, (position + readable) as int)
}

}
