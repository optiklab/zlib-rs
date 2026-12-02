#[cfg(verus_keep_ghost)]
use crate::encoder_match_prefix_specs as model;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures *final(chain) == if *old(chain) == 0 { 65535int } else { *old(chain) as int - 1 },
        result == (*final(chain) > 0),
        result ==> model::chain_budget(*final(chain)) + 1 == model::chain_budget(*old(chain)),
        !result ==> model::chain_budget(*old(chain)) == 1,
))]
pub(super) fn advance_chain(chain: &mut u16) -> bool {
    // Preserve the existing release-mode wrap when tuning supplies a zero budget.
    *chain = chain.wrapping_sub(1);
    *chain > 0
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires mask < prev.len(),
    ensures *final(chain) == if *old(chain) == 0 { 65535int } else { *old(chain) as int - 1 },
        result == (*final(chain) > 0 && *final(current) > limit),
        *final(chain) > 0 ==> *final(current)
            == prev@[(((*old(current)) as usize) & mask) as int],
        *final(chain) == 0 ==> *final(current) == *old(current),
        result ==> model::chain_budget(*final(chain)) + 1 == model::chain_budget(*old(chain)),
))]
pub(super) fn next_chain(
    prev: &[u16],
    mask: usize,
    current: &mut u16,
    chain: &mut u16,
    limit: u16,
) -> bool {
    if advance_chain(chain) {
        let index = *current as usize & mask;
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(index <= mask) by (bit_vector)
                requires index == *current as usize & mask;
        }
        *current = prev[index];
        *current > limit
    } else {
        false
    }
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires 1 <= length <= 258,
    ensures result < length,
        result as int == length as int - if length >= 8 { 7int } else if length >= 4 { 3int } else { 1int },
        result as int + 8 <= 259,
        length >= 8 ==> result as int + 8 == length as int + 1,
))]
pub(super) fn probe_offset(length: usize) -> usize {
    let mut offset = length - 1;
    if length >= 4 {
        offset -= 2;
        if length >= 8 {
            offset -= 4;
        }
    }
    offset
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures crate::crc_word_specs::little_endian(result, 8) == bytes@,
))]
pub(super) fn word8(bytes: &[u8; 8]) -> u64 {
    let a = bytes[0];
    let b = bytes[1];
    let c = bytes[2];
    let d = bytes[3];
    let e = bytes[4];
    let f = bytes[5];
    let g = bytes[6];
    let h = bytes[7];
    let value = a as u64
        | (b as u64) << 8
        | (c as u64) << 16
        | (d as u64) << 24
        | (e as u64) << 32
        | (f as u64) << 40
        | (g as u64) << 48
        | (h as u64) << 56;
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|index: int| 0 <= index < 8 implies
            #[trigger] crate::crc_word_specs::little_endian(value, 8)[index] == bytes@[index] by {
            let i = index as u64;
            assert(((value >> (8 * i)) as u8)
                == (if i == 0 { a } else if i == 1 { b } else if i == 2 { c }
                    else if i == 3 { d } else if i == 4 { e } else if i == 5 { f }
                    else if i == 6 { g } else { h })) by (bit_vector)
                requires i < 8, value == a as u64 | (b as u64) << 8 | (c as u64) << 16
                    | (d as u64) << 24 | (e as u64) << 32 | (f as u64) << 40
                    | (g as u64) << 48 | (h as u64) << 56;
        }
        assert(crate::crc_word_specs::little_endian(value, 8) =~= bytes@);
    }
    value
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires src.len() == 256,
    ensures result <= 256, model::longest(Seq::new(256, |_: int| byte), src@, result as nat),
        forall|input: Seq<u8>, position: nat|
            #[trigger] model::rle_window(input, src@, position, byte) ==>
                input.take(position as int)
                    + crate::match_copy_specs::repeated(input.take(position as int), 1, result as nat)
                    == input.take((position + result) as int),
))]
pub(super) fn rle(byte: u8, src: &[u8]) -> usize {
    let target = word8(&[byte; 8]);
    let mut offset = 0;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant src.len() == 256, offset <= 256, offset % 8 == 0,
            model::matching(Seq::new(256, |_: int| byte), src@, offset as nat),
            crate::crc_word_specs::little_endian(target, 8) == Seq::new(8, |_: int| byte),
        decreases 256 - offset,
    ))]
    while offset < 256 {
        let chunk = [
            src[offset],
            src[offset + 1],
            src[offset + 2],
            src[offset + 3],
            src[offset + 4],
            src[offset + 5],
            src[offset + 6],
            src[offset + 7],
        ];
        let value = word8(&chunk);
        let difference = target ^ value;
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(chunk@ =~= src@.subrange(offset as int, (offset + 8) as int));
        }
        if difference != 0 {
            let count = zero_bytes(difference);
            #[cfg(verus_keep_ghost)]
            proof! {
                crate::encoder_match_prefix_proofs::xor_algebra(target, value);
                assert(model::word_pair(difference, target, value));
                crate::encoder_match_prefix_proofs::rle_chunk(src@, byte, offset as nat, count as nat);
                crate::encoder_match_prefix_proofs::rle_input_history(src@, byte, (offset + count) as nat);
            }
            return offset + count;
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(target == value) by (bit_vector) requires target ^ value == 0;
            crate::encoder_match_prefix_proofs::rle_chunk(src@, byte, offset as nat, 8);
        }
        offset += 8;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        crate::encoder_match_prefix_proofs::rle_input_history(src@, byte, offset as nat);
    }
    offset
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires left.len() == 256, right.len() == 256,
    ensures result <= 256, model::longest(left@, right@, result as nat),
        forall|input: Seq<u8>, position: nat, distance: nat|
            #[trigger] model::window_pair(input, left@, right@, position, distance) ==>
                input.take(position as int)
                    + crate::match_copy_specs::repeated(input.take(position as int), distance, result as nat)
                    == input.take((position + result) as int),
))]
pub(super) fn compare(left: &[u8], right: &[u8]) -> usize {
    let mut count = 0;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant left.len() == 256, right.len() == 256,
            count <= 256, model::matching(left@, right@, count as nat),
        decreases 256 - count,
    ))]
    while count < 256 && left[count] == right[count] {
        count += 1;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|input: Seq<u8>, position: nat, distance: nat|
            #[trigger] model::window_pair(input, left@, right@, position, distance) implies
                input.take(position as int)
                    + crate::match_copy_specs::repeated(input.take(position as int), distance, count as nat)
                    == input.take((position + count) as int) by {
            crate::encoder_match_prefix_proofs::window_history(input, left@, right@, position, distance, count as nat);
        }
    }
    count
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires tail <= 256,
    ensures result <= 258, result <= lookahead,
        result as int == (if tail + 2 <= lookahead { tail + 2 } else { lookahead as int }),
        forall|input: Seq<u8>, bytes: Seq<u8>, position: nat, byte: u8|
            #[trigger] model::rle_tail_window(input, bytes, position, byte)
                && model::matching(Seq::new(256, |_: int| byte), bytes, tail as nat) ==>
                input.take(position as int)
                    + crate::match_copy_specs::repeated(input.take(position as int), 1, result as nat)
                    == input.take((position + result) as int),
))]
pub(super) fn rle_finish(tail: usize, lookahead: usize) -> usize {
    let length = tail + 2;
    let length = Ord::min(length, lookahead);
    let length = Ord::min(length, super::tree_parameters::STD_MAX_MATCH);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|input: Seq<u8>, bytes: Seq<u8>, position: nat, byte: u8|
            #[trigger] model::rle_tail_window(input, bytes, position, byte)
                && model::matching(Seq::new(256, |_: int| byte), bytes, tail as nat) implies
                input.take(position as int)
                    + crate::match_copy_specs::repeated(input.take(position as int), 1, length as nat)
                    == input.take((position + length) as int) by {
            crate::encoder_match_prefix_proofs::rle_extended_history(
                input, bytes, position, byte, tail as nat, length as nat);
        }
    }
    length
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires scan.len() == 259,
    ensures
        !(scan@[0] == scan@[1] && scan@[1] == scan@[2]) ==> result == prior,
        scan@[0] == scan@[1] && scan@[1] == scan@[2] ==> result <= lookahead && result <= 258,
        prior < 3 && result >= 3 ==> scan@[0] == scan@[1] && scan@[1] == scan@[2],
        scan@[0] == scan@[1] && scan@[1] == scan@[2] ==> {
            let target = Seq::new(256, |_: int| scan@[0]);
            exists|matched: nat| matched <= 256
                && #[trigger] model::longest(target, scan@.skip(3), matched)
                && result as int == (if matched + 2 <= lookahead { matched as int + 2 } else { lookahead as int })
        },
        forall|input: Seq<u8>, position: nat|
            #[trigger] model::rle_probe_window(input, scan@, position)
                && scan@[0] == scan@[1] && scan@[1] == scan@[2] ==>
                input.take(position as int)
                    + crate::match_copy_specs::repeated(input.take(position as int), 1, result as nat)
                    == input.take((position + result) as int),
        forall|input: Seq<u8>, position: nat|
            #[trigger] model::rle_available_window(input, scan@, position, lookahead as nat)
                && scan@[0] == scan@[1] && scan@[1] == scan@[2] ==>
                input.take(position as int)
                    + crate::match_copy_specs::repeated(input.take(position as int), 1, result as nat)
                    == input.take((position + result) as int),
))]
pub(super) fn rle_probe(scan: &[u8], lookahead: usize, prior: usize) -> usize {
    if scan[0] == scan[1] && scan[1] == scan[2] {
        let bytes = &scan[3..];
        let tail = rle(scan[0], bytes);
        let result = rle_finish(tail, lookahead);
        #[cfg(verus_keep_ghost)]
        proof! {
            assert forall|input: Seq<u8>, position: nat|
                #[trigger] model::rle_probe_window(input, scan@, position) implies
                    input.take(position as int)
                        + crate::match_copy_specs::repeated(input.take(position as int), 1, result as nat)
                        == input.take((position + result) as int) by {
                assert(bytes@ =~= input.subrange((position + 2) as int, (position + 258) as int));
                assert(scan@[0] == input[position as int - 1]);
                assert(scan@[1] == input[position as int]);
                assert(scan@[2] == input[position as int + 1]);
                assert(model::rle_tail_window(input, bytes@, position, scan@[0]));
            }
            assert forall|input: Seq<u8>, position: nat|
                #[trigger] model::rle_available_window(input, scan@, position, lookahead as nat) implies
                    input.take(position as int)
                        + crate::match_copy_specs::repeated(input.take(position as int), 1, result as nat)
                        == input.take((position + result) as int) by {
                crate::encoder_match_prefix_proofs::rle_available_history(
                    input, scan@, position, lookahead as nat, tail as nat, result as nat);
            }
        }
        result
    } else {
        prior
    }
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires start > 0, start + 258 <= window.len(),
    ensures
        !(window@[start as int - 1] == window@[start as int]
            && window@[start as int] == window@[start as int + 1]) ==> result == prior,
        window@[start as int - 1] == window@[start as int]
            && window@[start as int] == window@[start as int + 1] ==>
                result <= lookahead && result <= 258 && {
                    let target = Seq::new(256, |_: int| window@[start as int - 1]);
                    exists|matched: nat| matched <= 256
                        && #[trigger] model::longest(target,
                            window@.subrange(start as int + 2, start as int + 258), matched)
                        && result as int == (if matched + 2 <= lookahead { matched as int + 2 } else { lookahead as int })
                },
        prior < 3 && result >= 3 ==> window@[start as int - 1] == window@[start as int]
            && window@[start as int] == window@[start as int + 1],
        forall|input: Seq<u8>, position: nat|
            #[trigger] model::rle_source_window(input, window@, start as nat, position, lookahead as nat)
                && window@[start as int - 1] == window@[start as int]
                && window@[start as int] == window@[start as int + 1] ==>
                input.take(position as int)
                    + crate::match_copy_specs::repeated(input.take(position as int), 1, result as nat)
                    == input.take((position + result) as int),
        forall|input: Seq<u8>, position: nat|
            #[trigger] model::window_input(input, window@, start as nat, position, lookahead as nat)
                && position > 0 && prior < 3 && result >= 3 ==>
                input.take(position as int)
                    + crate::match_copy_specs::repeated(input.take(position as int), 1, result as nat)
                    == input.take((position + result) as int),
))]
pub(super) fn rle_window_probe(
    window: &[u8],
    start: usize,
    lookahead: usize,
    prior: usize,
) -> usize {
    let scan = &window[start - 1..][..3 + 256];
    let result = rle_probe(scan, lookahead, prior);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(scan@ =~= window@.subrange(start as int - 1, start as int + 258));
        assert(scan@.skip(3) =~= window@.subrange(start as int + 2, start as int + 258));
        assert forall|input: Seq<u8>, position: nat|
            #[trigger] model::rle_source_window(input, window@, start as nat, position, lookahead as nat)
                && window@[start as int - 1] == window@[start as int]
                && window@[start as int] == window@[start as int + 1] implies
                input.take(position as int)
                    + crate::match_copy_specs::repeated(input.take(position as int), 1, result as nat)
                    == input.take((position + result) as int) by {
            crate::encoder_match_prefix_proofs::rle_source_slice(
                input, window@, start as nat, position, lookahead as nat);
        }
        assert forall|input: Seq<u8>, position: nat|
            #[trigger] model::window_input(input, window@, start as nat, position, lookahead as nat)
                && position > 0 && prior < 3 && result >= 3 implies
                input.take(position as int)
                    + crate::match_copy_specs::repeated(input.take(position as int), 1, result as nat)
                    == input.take((position + result) as int) by {
            crate::encoder_match_prefix_proofs::window_source(
                input, window@, start as nat, position, lookahead as nat);
        }
    }
    result
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result <= 8, (result == 8) == (word == 0),
        model::longest(crate::crc_word_specs::little_endian(word, 8),
            Seq::new(8, |_: int| 0u8), result as nat),
        forall|left: u64, right: u64| #[trigger] model::word_pair(word, left, right) ==>
            model::longest(crate::crc_word_specs::little_endian(left, 8),
                crate::crc_word_specs::little_endian(right, 8), result as nat),
        forall|input: Seq<u8>, left: u64, right: u64, position: nat, distance: nat|
            model::word_pair(word, left, right)
                && #[trigger] model::window_pair(input, crate::crc_word_specs::little_endian(left, 8),
                    crate::crc_word_specs::little_endian(right, 8), position, distance) ==>
                input.take(position as int)
                    + crate::match_copy_specs::repeated(input.take(position as int), distance, result as nat)
                    == input.take((position + result) as int),
))]
pub(super) fn zero_bytes(word: u64) -> usize {
    let zeros = word.trailing_zeros();
    #[cfg(verus_keep_ghost)]
    proof! {
        vstd::std_specs::bits::axiom_u64_trailing_zeros(word);
        crate::encoder_match_prefix_proofs::zero_word_prefix(word);
        assert forall|left: u64, right: u64| #[trigger] model::word_pair(word, left, right) implies
            model::longest(crate::crc_word_specs::little_endian(left, 8),
                crate::crc_word_specs::little_endian(right, 8), (zeros / 8) as nat) by {
            crate::encoder_match_prefix_proofs::xor_algebra(left, right);
            crate::encoder_match_prefix_proofs::xor_prefix(left, right, (zeros / 8) as nat);
        }
        assert forall|input: Seq<u8>, left: u64, right: u64, position: nat, distance: nat|
            model::word_pair(word, left, right)
                && #[trigger] model::window_pair(input, crate::crc_word_specs::little_endian(left, 8),
                    crate::crc_word_specs::little_endian(right, 8), position, distance) implies
                input.take(position as int)
                    + crate::match_copy_specs::repeated(input.take(position as int), distance, (zeros / 8) as nat)
                    == input.take((position + zeros / 8) as int) by {
            crate::encoder_match_prefix_proofs::window_history(input,
                crate::crc_word_specs::little_endian(left, 8),
                crate::crc_word_specs::little_endian(right, 8), position, distance, (zeros / 8) as nat);
        }
    }
    zeros as usize / 8
}
