use crate::encoder_match_prefix_specs as model;
use vstd::prelude::*;

verus! {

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
