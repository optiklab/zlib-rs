use crate::{crc_generator_proofs, crc_proofs, crc_specs as crc, crc_word_stream_specs as stream};
use vstd::prelude::*;

verus! {

pub proof fn raw_seed_xor(seed: u32, extra: u32, bytes: Seq<u8>)
    ensures crc::raw_update(seed ^ extra, bytes)
        == crc::raw_update(seed, bytes) ^ crc::shift_bits(extra, 8 * bytes.len()),
{
    crc_generator_proofs::raw_affine(seed ^ extra, bytes);
    crc_generator_proofs::raw_affine(seed, bytes);
    let count = 8 * bytes.len();
    crc_proofs::shift_linear(seed, extra, count);
    let left = crc::shift_bits(seed, count);
    let right = crc::shift_bits(extra, count);
    let zero = crc::raw_update(0, bytes);
    crc_proofs::xor_commutes(right, zero);
    crc_proofs::xor_reassociate(left, right, zero);
    crc_proofs::xor_reassociate(left, zero, right);
}

pub proof fn bytes_step(words: Seq<usize>, width: nat, little: bool, index: int)
    requires width <= 8, 0 <= index < words.len(),
    ensures stream::words_bytes(words.take(index + 1), width, little)
        == stream::words_bytes(words.take(index), width, little)
            + stream::native_bytes(words[index], width, little),
{
    assert(words.take(index + 1).drop_last() == words.take(index));
    assert(words.take(index + 1).last() == words[index]);
}

pub proof fn lane_terms_advance(lanes: Seq<u32>, count: nat, width: nat, index: nat)
    requires index <= count,
    ensures stream::lane_terms(lanes, count + 1, width, index)
        == crc::shift_bits(stream::lane_terms(lanes, count, width, index), 8 * width)
            ^ crc::shift_bits(stream::lane_at(lanes, count as int), 8 * width),
    decreases count - index,
{
    let stride = 8 * width;
    reveal_with_fuel(stream::lane_terms, 2);
    let last = stream::lane_at(lanes, count as int);
    crc_proofs::shift_zero(stride);
    if index == count {
        assert(stride * 1 == stride) by (nonlinear_arith);
        assert(stream::lane_terms(lanes, count + 1, width, index + 1) == 0);
        crc_proofs::bit_identities(crc::shift_bits(last, stride));
    } else if index >= lanes.len() {
        crc_proofs::bit_identities(0);
    } else {
        lane_terms_advance(lanes, count, width, index + 1);
        let earlier = crc::shift_bits(lanes[index as int],
            stride * ((count - index) as nat));
        let later = stream::lane_terms(lanes, count, width, index + 1);
        assert(stride * ((count + 1 - index) as nat)
            == stride * ((count - index) as nat) + stride) by (nonlinear_arith)
            requires index < count;
        crc_proofs::shift_compose(lanes[index as int],
            stride * ((count - index) as nat), stride);
        crc_proofs::shift_linear(earlier, later, stride);
        crc_proofs::xor_reassociate(crc::shift_bits(earlier, stride),
            crc::shift_bits(later, stride), crc::shift_bits(last, stride));
    }
}

pub proof fn lane_advance(lanes: Seq<u32>, count: nat, width: nat)
    ensures stream::lane_terms(lanes, count + 1, width, 0)
        == crc::shift_bits(stream::lane_terms(lanes, count, width, 0)
            ^ stream::lane_at(lanes, count as int), 8 * width),
{
    lane_terms_advance(lanes, count, width, 0);
    crc_proofs::shift_linear(stream::lane_terms(lanes, count, width, 0),
        stream::lane_at(lanes, count as int), 8 * width);
}

pub proof fn single_lane(seed: u32, width: nat)
    ensures stream::lane_terms(seq![seed], 1, width, 0) == crc::shift_bits(seed, 8 * width),
{
    reveal_with_fuel(stream::lane_terms, 2);
    assert(stream::lane_terms(seq![seed], 1, width, 1) == 0);
    assert(8 * width * 1 == 8 * width) by (nonlinear_arith);
    assert(stream::lane_terms(seq![seed], 1, width, 0)
        == crc::shift_bits(seed, 8 * width) ^ 0);
    crc_proofs::bit_identities(crc::shift_bits(seed, 8 * width));
}

pub proof fn no_lanes(count: nat, width: nat)
    ensures stream::lane_terms(Seq::<u32>::empty(), count, width, 0) == 0,
{}

pub proof fn two_lanes(first: u32, second: u32, width: nat)
    ensures stream::lane_terms(seq![first, second], 2, width, 0)
        == crc::shift_bits(first, 16 * width) ^ crc::shift_bits(second, 8 * width),
{
    reveal_with_fuel(stream::lane_terms, 3);
    assert(8 * width * 2 == 16 * width && 8 * width * 1 == 8 * width)
        by (nonlinear_arith);
    assert(stream::lane_terms(seq![first, second], 2, width, 2) == 0);
    crc_proofs::bit_identities(crc::shift_bits(second, 8 * width));
}

pub proof fn word_step(words: Seq<usize>, lanes: Seq<u32>, start: u32,
    width: nat, little: bool, index: int)
    requires width <= 8, 0 <= index < words.len(),
    ensures crc::raw_update(
            (crc::raw_update(start, stream::words_bytes(words.take(index), width, little))
                ^ stream::lane_terms(lanes, index as nat, width, 0))
                ^ stream::lane_at(lanes, index),
            stream::native_bytes(words[index], width, little))
        == crc::raw_update(start, stream::words_bytes(words.take(index + 1), width, little))
            ^ stream::lane_terms(lanes, (index + 1) as nat, width, 0),
{
    bytes_step(words, width, little, index);
    lane_advance(lanes, index as nat, width);
    let prefix = stream::words_bytes(words.take(index), width, little);
    let bytes = stream::native_bytes(words[index], width, little);
    let seed = crc::raw_update(start, prefix);
    let earlier = stream::lane_terms(lanes, index as nat, width, 0);
    let lane = stream::lane_at(lanes, index);
    crc_proofs::xor_reassociate(seed, earlier, lane);
    raw_seed_xor(seed, earlier ^ lane, bytes);
    crc_generator_proofs::raw_concat(start, prefix, bytes);
}

}
