use crate::encoder_match_prefix_specs as model;
use vstd::prelude::*;

verus! {

pub(crate) proof fn prefix8_longest(left: Seq<u8>, right: Seq<u8>, count: nat)
    requires left.len() == 8, right.len() == 8, model::longest(left, right, count),
    ensures model::prefix8(left, right) == count,
{}

pub(crate) proof fn extend_matching_prefix(
    left: Seq<u8>, right: Seq<u8>, prefix: nat, tail: nat,
)
    requires model::matching(left, right, prefix),
        model::longest(left.skip(prefix as int), right.skip(prefix as int), tail),
    ensures model::longest(left, right, prefix + tail),
{
    assert forall|index: int| 0 <= index < prefix + tail implies
        #[trigger] left[index] == right[index] by {
        if index >= prefix {
            assert(left.skip(prefix as int)[index - prefix]
                == right.skip(prefix as int)[index - prefix]);
        }
    }
}

pub(crate) proof fn ordered_self_chain(
    prev: Seq<u16>, current: u16, limit: u16, budget: nat,
)
    requires 0 < prev.len() <= usize::MAX,
        ((current as usize) & ((prev.len() - 1) as usize)) < prev.len(),
        prev[((current as usize) & ((prev.len() - 1) as usize)) as int] == current,
    ensures model::ordered_chain(prev, current, limit, budget),
    decreases budget,
{
    reveal_with_fuel(model::ordered_chain, 1);
    if budget > 1 && current > limit {
        ordered_self_chain(prev, current, limit, (budget - 1) as nat);
    }
}

pub(crate) proof fn recent_indices(width: usize, position: usize, earlier: usize)
    requires model::hash_window_width(width as nat), earlier <= position < 65536,
        position < earlier as int + width,
    ensures position & ((width - 1) as usize) < width,
        earlier & ((width - 1) as usize) < width,
        earlier < position ==>
            earlier & ((width - 1) as usize) != position & ((width - 1) as usize),
{
    assert(position & ((width - 1) as usize) < width
        && earlier & ((width - 1) as usize) < width
        && (earlier < position ==>
            earlier & ((width - 1) as usize) != position & ((width - 1) as usize))) by (bit_vector)
        requires earlier <= position, position < 65536,
            position - earlier < width,
            width == 512 || width == 1024 || width == 2048 || width == 4096
                || width == 8192 || width == 16384 || width == 32768;
}

pub(crate) proof fn recent_link_insert(links: Seq<u16>, position: usize, previous: u16)
    requires model::hash_window_width(links.len()), model::recent_links(links, position as nat),
        position < 65536, previous < position,
    ensures model::recent_links(links.update(
        (position & ((links.len() - 1) as usize)) as int, previous), position as nat + 1),
{
    let width = links.len() as usize;
    let mask = (width - 1) as usize;
    recent_indices(width, position, position);
    let after = links.update((position & mask) as int, previous);
    assert forall|i: int| 1 <= i < position + 1 && position + 1 <= i + links.len() implies
        (#[trigger] after[((i as usize) & mask) as int] as int) < i by {
        recent_indices(width, position, i as usize);
        if i < position {
            assert((links[((i as usize) & mask) as int] as int) < i);
        }
    }
}

pub(crate) proof fn recent_ordered_chain(
    links: Seq<u16>, upper: nat, current: u16, limit: u16, budget: nat,
)
    requires model::recent_links(links, upper), 0 < current < upper,
        limit <= current, upper <= limit as int + links.len(),
    ensures model::ordered_chain(links, current, limit, budget),
    decreases current,
{
    reveal_with_fuel(model::ordered_chain, 1);
    if budget > 1 {
        let mask = (links.len() - 1) as usize;
        let position = current as usize;
        assert(position & mask <= mask) by (bit_vector);
        let next = links[(position & mask) as int];
        assert(next < current);
        if next > limit {
            recent_ordered_chain(links, upper, next, limit, (budget - 1) as nat);
        }
    }
}

pub(crate) proof fn window_consumed(
    input: Seq<u8>, window: Seq<u8>, start: nat, position: nat, lookahead: nat, count: nat,
)
    requires model::window_input(input, window, start, position, lookahead), count <= lookahead,
    ensures model::window_input(input, window, start + count, position + count, (lookahead - count) as nat),
{
    assert forall|index: int| -1 <= index < lookahead - count
        && 0 <= start + count + index && 0 <= position + count + index implies
            #[trigger] input[position + count + index] == window[start + count + index] by {
        let old_index = count + index;
        assert(-1 <= old_index < lookahead);
        assert(input[position + old_index] == window[start + old_index]);
    }
}

pub(crate) proof fn full_lz_search_window(
    input: Seq<u8>, window: Seq<u8>, start: nat, position: nat, lookahead: nat,
)
    requires model::full_lz_window(input, window, start, position, lookahead),
    ensures model::lz_window(input, window, start, position, lookahead),
{
    let readable = if lookahead < 258 { lookahead } else { 258 };
    assert forall|i: int| 0 <= i < start + readable implies
        window[i] == input[position - start + i] by {
        assert(window.take((start + lookahead) as int)[i]
            == input.subrange((position - start) as int, (position + lookahead) as int)[i]);
    }
    assert(window.take((start + readable) as int) =~=
        input.subrange((position - start) as int, (position + readable) as int));
}

pub(crate) proof fn full_lz_advance(
    input: Seq<u8>, window: Seq<u8>, start: nat, position: nat, lookahead: nat, count: nat,
)
    requires model::full_lz_window(input, window, start, position, lookahead), count <= lookahead,
    ensures model::full_lz_window(input, window, start + count, position + count, (lookahead - count) as nat),
{}

pub(crate) proof fn full_lz_previous(
    input: Seq<u8>, window: Seq<u8>, start: nat, position: nat, lookahead: nat,
)
    requires model::full_lz_window(input, window, start, position, lookahead), start > 0,
    ensures position > 0, position <= input.len(),
        model::full_lz_window(input, window, (start - 1) as nat, (position - 1) as nat, lookahead + 1),
        window[start as int - 1] == input[position as int - 1],
{
    assert(window.take((start + lookahead) as int)[start as int - 1]
        == input.subrange((position - start) as int, (position + lookahead) as int)[start as int - 1]);
}

pub(crate) proof fn full_lz_slide(
    input: Seq<u8>, before: Seq<u8>, after: Seq<u8>,
    start: nat, position: nat, lookahead: nat, width: nat,
)
    requires model::full_lz_window(input, before, start, position, lookahead),
        width <= start, start + lookahead <= 2 * width,
        before.len() == 2 * width, after.len() == before.len(),
        after.take(width as int) == before.subrange(width as int, 2 * width as int),
    ensures model::full_lz_window(input, after, (start - width) as nat, position, lookahead),
{
    let end = start - width + lookahead;
    assert forall|i: int| 0 <= i < end implies
        after[i] == input[position - (start - width) + i] by {
        assert(0 <= i < width);
        assert(0 <= width + i < start + lookahead);
        assert(after[i] == after.take(width as int)[i]);
        assert(after.take(width as int)[i]
            == before.subrange(width as int, 2 * width as int)[i]);
        assert(before.subrange(width as int, 2 * width as int)[i] == before[width + i]);
        assert(before[width + i] == before.take((start + lookahead) as int)[width + i]);
        assert(before.take((start + lookahead) as int)[width + i]
            == input.subrange((position - start) as int, (position + lookahead) as int)[width + i]);
        assert(input.subrange((position - start) as int, (position + lookahead) as int)[width + i]
            == input[position - start + width + i]);
    }
    assert(after.take(end as int) =~=
        input.subrange((position - (start - width)) as int, (position + lookahead) as int));
}

pub(crate) proof fn full_lz_previous_match(
    input: Seq<u8>, window: Seq<u8>, start: nat, position: nat, lookahead: nat,
    candidate: nat, count: nat,
)
    requires model::full_lz_window(input, window, start, position, lookahead),
        candidate + 1 < start, start + 257 <= window.len(),
        count <= 258, count <= lookahead + 1,
        model::matching(window.subrange((start - 1) as int, (start + 257) as int),
            window.subrange(candidate as int, (candidate + 258) as int), count),
    ensures position > 0, 0 < start - 1 - candidate <= position - 1,
        input.take((position - 1) as int)
            + crate::match_copy_specs::repeated(input.take((position - 1) as int),
                (start - 1 - candidate) as nat, count)
            == input.take((position - 1 + count) as int),
{
    full_lz_previous(input, window, start, position, lookahead);
    full_lz_search_window(input, window, (start - 1) as nat, (position - 1) as nat, lookahead + 1);
    lz_window_history(input, window, (start - 1) as nat, candidate,
        (position - 1) as nat, lookahead + 1, count);
}

pub(crate) proof fn full_lz_append(
    input: Seq<u8>, before: Seq<u8>, after: Seq<u8>,
    start: nat, position: nat, lookahead: nat, count: nat,
)
    requires model::full_lz_window(input, before, start, position, lookahead),
        after.len() == before.len(), start + lookahead + count <= after.len(),
        position + lookahead + count <= input.len(),
        after.take((start + lookahead) as int) == before.take((start + lookahead) as int),
        after.subrange((start + lookahead) as int, (start + lookahead + count) as int)
            == input.subrange((position + lookahead) as int, (position + lookahead + count) as int),
    ensures model::full_lz_window(input, after, start, position, lookahead + count),
{
    assert forall|i: int| 0 <= i < start + lookahead + count implies
        after[i] == input[position - start + i] by {
        if i < start + lookahead {
            assert(after[i] == after.take((start + lookahead) as int)[i]);
            assert(after.take((start + lookahead) as int)[i]
                == before.take((start + lookahead) as int)[i]);
            assert(before.take((start + lookahead) as int)[i]
                == input.subrange((position - start) as int, (position + lookahead) as int)[i]);
            assert(input.subrange((position - start) as int, (position + lookahead) as int)[i]
                == input[position - start + i]);
        } else {
            let j = i - start - lookahead;
            assert(0 <= j < count);
            assert(after[i]
                == after.subrange((start + lookahead) as int, (start + lookahead + count) as int)[j]);
            assert(after.subrange((start + lookahead) as int, (start + lookahead + count) as int)[j]
                == input.subrange((position + lookahead) as int, (position + lookahead + count) as int)[j]);
            assert(input.subrange((position + lookahead) as int, (position + lookahead + count) as int)[j]
                == input[position + lookahead + j]);
        }
    }
    assert(after.take((start + lookahead + count) as int) =~=
        input.subrange((position - start) as int, (position + lookahead + count) as int));
}

pub(crate) proof fn window_source(
    input: Seq<u8>, window: Seq<u8>, start: nat, position: nat, lookahead: nat,
)
    requires model::window_input(input, window, start, position, lookahead),
        start > 0, position > 0, start + 258 <= window.len(),
    ensures model::rle_source_window(input, window, start, position, lookahead),
{
    let readable = if lookahead < 258 { lookahead } else { 258 };
    assert forall|index: int| -1 <= index < readable implies
        #[trigger] input[position + index] == window[start + index] by {
        assert(-1 <= index < lookahead);
    }
}

pub(crate) proof fn window_input_slid(
    input: Seq<u8>, before: Seq<u8>, after: Seq<u8>, wsize: nat,
    start: nat, position: nat, lookahead: nat,
)
    requires 0 < wsize, 2 * wsize <= before.len(), after.len() == before.len(),
        after.take(wsize as int) == before.subrange(wsize as int, (2 * wsize) as int),
        wsize < start, start + lookahead <= 2 * wsize,
        model::window_input(input, before, start, position, lookahead),
    ensures model::window_input(input, after, (start - wsize) as nat, position, lookahead),
{
    let next = (start - wsize) as nat;
    let copied = after.take(wsize as int);
    let source = before.subrange(wsize as int, (2 * wsize) as int);
    assert forall|index: int| -1 <= index < lookahead
        && 0 <= next + index && 0 <= position + index implies
            #[trigger] input[position + index] == after[next + index] by {
        assert(input[position + index] == before[start + index]);
        assert(copied[next + index] == source[next + index]);
    }
}

pub(crate) proof fn input_history(input: Seq<u8>, position: nat, distance: nat, length: nat)
    requires 0 < distance <= position, position + length <= input.len(),
        forall|index: int| 0 <= index < length ==>
            #[trigger] input[position + index] == input[position + index - distance],
    ensures input.take(position as int)
        + crate::match_copy_specs::repeated(input.take(position as int), distance, length)
            == input.take((position + length) as int),
    decreases length,
{
    let history = input.take(position as int);
    let added = crate::match_copy_specs::repeated(history, distance, length);
    if length == 0 {
        assert(history + added =~= history);
    } else {
        let previous = (length - 1) as nat;
        input_history(input, position, distance, previous);
        assert(added.take(previous as int)
            =~= crate::match_copy_specs::repeated(history, distance, previous));
        let before = history + added.take(previous as int);
        assert(before == input.take((position + previous) as int));
        crate::match_copy_proofs::rfc_step(history, distance, length, previous);
        assert(added[previous as int] == input[(position + previous) as int]);
        assert forall|index: int| 0 <= index < position + length implies
            #[trigger] (history + added)[index] == input[index] by {
            if index < position + previous {
                assert((history + added)[index] == before[index]);
            }
        }
        assert(history + added =~= input.take((position + length) as int));
    }
}

pub(crate) proof fn rle_chunk(input: Seq<u8>, byte: u8, position: nat, count: nat)
    requires position + 8 <= input.len(),
        model::matching(Seq::new(input.len(), |_: int| byte), input, position),
        model::longest(Seq::new(8, |_: int| byte),
            input.subrange(position as int, (position + 8) as int), count),
    ensures model::matching(Seq::new(input.len(), |_: int| byte), input, position + count),
        count < 8 ==> model::longest(Seq::new(input.len(), |_: int| byte), input, position + count),
{
    let prefix = Seq::new(input.len(), |_: int| byte);
    let repeated = Seq::new(8, |_: int| byte);
    let chunk = input.subrange(position as int, (position + 8) as int);
    assert forall|index: int| 0 <= index < position + count implies
        #[trigger] prefix[index] == input[index] by {
        if index < position {
            assert(prefix[index] == input[index]);
        } else {
            assert(repeated[index - position] == chunk[index - position]);
        }
    }
    if count < 8 {
        assert(repeated[count as int] != chunk[count as int]);
    }
}

pub(crate) proof fn window_history(
    input: Seq<u8>, left: Seq<u8>, right: Seq<u8>, position: nat, distance: nat, count: nat,
)
    requires model::window_pair(input, left, right, position, distance),
        model::matching(left, right, count),
    ensures input.take(position as int)
        + crate::match_copy_specs::repeated(input.take(position as int), distance, count)
            == input.take((position + count) as int),
{
    assert forall|index: int| 0 <= index < count implies
        #[trigger] input[position + index] == input[position + index - distance] by {
        assert(left[index] == right[index]);
    }
    input_history(input, position, distance, count);
}

pub(crate) proof fn lz_window_history(
    input: Seq<u8>, window: Seq<u8>, start: nat, candidate: nat,
    position: nat, lookahead: nat, count: nat,
)
    requires model::lz_window(input, window, start, position, lookahead),
        candidate < start, start + 258 <= window.len(), count <= 258, count <= lookahead,
        model::matching(
            window.subrange(start as int, (start + 258) as int),
            window.subrange(candidate as int, (candidate + 258) as int), count),
    ensures 0 < start - candidate <= position,
        input.take(position as int)
            + crate::match_copy_specs::repeated(
                input.take(position as int), (start - candidate) as nat, count)
            == input.take((position + count) as int),
{
    let readable = if lookahead < 258 { lookahead } else { 258 };
    let physical = window.take((start + readable) as int);
    let logical = input.subrange((position - start) as int, (position + readable) as int);
    let distance = (start - candidate) as nat;
    assert forall|i: int| 0 <= i < count implies
        #[trigger] input[position + i] == input[position + i - distance] by {
        assert(window.subrange(start as int, (start + 258) as int)[i]
            == window.subrange(candidate as int, (candidate + 258) as int)[i]);
        assert(physical[start + i] == logical[start + i]);
        assert(physical[candidate + i] == logical[candidate + i]);
    }
    input_history(input, position, distance, count);
}

pub(crate) proof fn rle_input_history(src: Seq<u8>, byte: u8, count: nat)
    requires model::matching(Seq::new(src.len(), |_: int| byte), src, count),
    ensures forall|input: Seq<u8>, position: nat|
        #[trigger] model::rle_window(input, src, position, byte) ==>
            input.take(position as int)
                + crate::match_copy_specs::repeated(input.take(position as int), 1, count)
                == input.take((position + count) as int),
{
    let target = Seq::new(src.len(), |_: int| byte);
    assert forall|input: Seq<u8>, position: nat|
        #[trigger] model::rle_window(input, src, position, byte) implies
            input.take(position as int)
                + crate::match_copy_specs::repeated(input.take(position as int), 1, count)
                == input.take((position + count) as int) by {
        assert forall|index: int| 0 <= index < count implies
            #[trigger] input[position + index] == input[position + index - 1] by {
            assert(target[index] == src[index]);
            if index > 0 {
                assert(target[index - 1] == src[index - 1]);
            }
        }
        input_history(input, position, 1, count);
    }
}

pub(crate) proof fn rle_extended_history(
    input: Seq<u8>, tail: Seq<u8>, position: nat, byte: u8, count: nat, length: nat,
)
    requires model::rle_tail_window(input, tail, position, byte),
        model::matching(Seq::new(256, |_: int| byte), tail, count), length <= count + 2,
    ensures input.take(position as int)
        + crate::match_copy_specs::repeated(input.take(position as int), 1, length)
        == input.take((position + length) as int),
{
    let target = Seq::new(256, |_: int| byte);
    assert forall|index: int| 0 <= index < length implies
        #[trigger] input[position + index] == input[position + index - 1] by {
        if index >= 2 {
            assert(target[index - 2] == tail[index - 2]);
            if index > 2 {
                assert(target[index - 3] == tail[index - 3]);
            }
        }
    }
    input_history(input, position, 1, length);
}

pub(crate) proof fn rle_available_history(
    input: Seq<u8>, scan: Seq<u8>, position: nat, lookahead: nat, tail: nat, length: nat,
)
    requires model::rle_available_window(input, scan, position, lookahead),
        scan[0] == scan[1], scan[1] == scan[2],
        model::matching(Seq::new(256, |_: int| scan[0]), scan.skip(3), tail),
        length <= tail + 2, length <= lookahead,
    ensures input.take(position as int)
        + crate::match_copy_specs::repeated(input.take(position as int), 1, length)
        == input.take((position + length) as int),
{
    let target = Seq::new(256, |_: int| scan[0]);
    let readable = if lookahead < 258 { lookahead } else { 258 };
    let available = scan.take((readable + 1) as int);
    assert(length <= readable);
    assert forall|index: int| 0 <= index < length implies
        #[trigger] input[position + index] == input[position + index - 1] by {
        assert(available[index + 1] == scan[index + 1]);
        assert(available[index] == scan[index]);
        assert(input[position + index] == scan[index + 1]);
        assert(input[position + index - 1] == scan[index]);
        if index >= 2 {
            assert(target[index - 2] == scan.skip(3)[index - 2]);
            if index > 2 {
                assert(target[index - 3] == scan.skip(3)[index - 3]);
            }
        }
    }
    input_history(input, position, 1, length);
}

pub(crate) proof fn rle_source_slice(
    input: Seq<u8>, window: Seq<u8>, start: nat, position: nat, lookahead: nat,
)
    requires model::rle_source_window(input, window, start, position, lookahead),
    ensures model::rle_available_window(input,
        window.subrange((start - 1) as int, (start + 258) as int), position, lookahead),
{
    let readable = if lookahead < 258 { lookahead } else { 258 };
    let scan = window.subrange((start - 1) as int, (start + 258) as int);
    let prefix = scan.take((readable + 1) as int);
    assert forall|index: int| 0 <= index < readable + 1 implies
        #[trigger] prefix[index] == input[position - 1 + index] by {
        assert(window[start + (index - 1)] == input[position + (index - 1)]);
    }
    assert(prefix =~= input.subrange((position - 1) as int, (position + readable) as int));
}

pub(crate) proof fn rle_slid_window(
    input: Seq<u8>, before: Seq<u8>, after: Seq<u8>, wsize: nat,
    start: nat, position: nat, lookahead: nat,
)
    requires 512 <= wsize, 2 * wsize <= before.len(), after.len() == before.len(),
        after.take(wsize as int) == before.subrange(wsize as int, (2 * wsize) as int),
        wsize < start, start + lookahead <= 2 * wsize,
        model::rle_pending_window(input, before, start, position, lookahead),
    ensures model::rle_source_window(input, after, (start - wsize) as nat, position, lookahead),
{
    let readable = if lookahead < 258 { lookahead } else { 258 };
    let next = (start - wsize) as nat;
    let original = before.subrange((start - 1) as int, (start + readable) as int);
    let copied = after.take(wsize as int);
    let source = before.subrange(wsize as int, (2 * wsize) as int);
    assert forall|index: int| -1 <= index < readable implies
        #[trigger] input[position + index] == after[next + index] by {
        assert(original[index + 1] == input[position + index]);
        assert(copied[next + index] == source[next + index]);
    }
}

pub(crate) proof fn zero_word_prefix(word: u64)
    ensures model::longest(crate::crc_word_specs::little_endian(word, 8),
        Seq::new(8, |_: int| 0u8), (vstd::std_specs::bits::u64_trailing_zeros(word) / 8) as nat),
{
    vstd::std_specs::bits::axiom_u64_trailing_zeros(word);
    let zeros = vstd::std_specs::bits::u64_trailing_zeros(word) as u64;
    let count = zeros / 8;
    let bytes = crate::crc_word_specs::little_endian(word, 8);
    assert(word << ((64u64 - zeros) as u64) == 0);
    assert forall|index: int| 0 <= index < count implies #[trigger] bytes[index] == 0u8 by {
        let shift = (8 * index) as u64;
        assert((word >> (shift as u32)) as u8 == 0) by (bit_vector)
            requires zeros <= 64, shift <= 56, shift + 8 <= zeros,
                word << ((64u64 - zeros) as u64) == 0;
    }
    if count < 8 {
        let shift = (count * 8) as u64;
        assert((word >> zeros) & 1u64 == 1u64);
        assert((word >> (shift as u32)) as u8 != 0) by (bit_vector)
            requires zeros < 64, shift <= zeros, zeros < shift + 8, shift <= 56,
                (word >> zeros) & 1u64 == 1u64;
        assert(bytes[count as int] != 0);
    }
}

pub(crate) proof fn xor_algebra(left: u64, right: u64)
    ensures left ^ right == right ^ left, (left ^ right) ^ 0u64 == left ^ right,
{
    assert((left ^ right == right ^ left)
        && ((left ^ right) ^ 0u64 == left ^ right)) by (bit_vector);
}

pub(crate) proof fn xor_octet(left: u64, right: u64, index: u32)
    requires index < 8,
    ensures (((left ^ right) >> (8 * index)) as u8 == 0)
        == ((left >> (8 * index)) as u8 == (right >> (8 * index)) as u8),
{
    assert((((left ^ right) >> (8 * index)) as u8 == 0)
        == ((left >> (8 * index)) as u8 == (right >> (8 * index)) as u8)) by (bit_vector)
        requires index < 8;
}

pub(crate) proof fn xor_prefix(left: u64, right: u64, count: nat)
    requires model::longest(crate::crc_word_specs::little_endian(left ^ right, 8),
        Seq::new(8, |_: int| 0u8), count),
    ensures model::longest(crate::crc_word_specs::little_endian(left, 8),
        crate::crc_word_specs::little_endian(right, 8), count),
{
    let difference = crate::crc_word_specs::little_endian(left ^ right, 8);
    let zeroes = Seq::new(8, |_: int| 0u8);
    let left_bytes = crate::crc_word_specs::little_endian(left, 8);
    let right_bytes = crate::crc_word_specs::little_endian(right, 8);
    assert(difference.len() == 8 && left_bytes.len() == 8 && right_bytes.len() == 8);
    assert forall|index: int| 0 <= index < 8 implies
        ((#[trigger] difference[index] == 0) == (left_bytes[index] == right_bytes[index])) by {
        xor_octet(left, right, index as u32);
    }
    assert forall|index: int| 0 <= index < count implies
        #[trigger] left_bytes[index] == right_bytes[index] by {
        assert(zeroes[index] == 0);
        assert(difference[index] == zeroes[index]);
    }
    if count < 8 {
        assert(difference[count as int] != 0);
        assert(left_bytes[count as int] != right_bytes[count as int]);
    }
}

pub(crate) proof fn maximal(left: Seq<u8>, right: Seq<u8>, count: nat)
    requires model::longest(left, right, count),
    ensures count <= left.len(), count <= right.len(),
        forall|index: int| 0 <= index < count ==> #[trigger] left[index] == right[index],
        forall|other: nat| #[trigger] model::matching(left, right, other) ==> other <= count,
{
    assert forall|other: nat| #[trigger] model::matching(left, right, other) implies other <= count by {
        if other > count {
            assert(left[count as int] == right[count as int]);
        }
    }
}

}
