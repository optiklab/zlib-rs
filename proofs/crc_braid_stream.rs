use crate::{crc_generator_proofs, crc_proofs, crc_specs as crc, crc_word_stream_specs as stream};
use vstd::prelude::*;

verus! {

pub proof fn words_length(words: Seq<usize>, width: nat, little: bool)
    requires width <= 8,
    ensures stream::words_bytes(words, width, little).len() == width * words.len(),
    decreases words.len(),
{
    let count = words.len();
    if count == 0 {
        assert(width * count == 0) by (nonlinear_arith) requires count == 0;
    } else {
        words_length(words.drop_last(), width, little);
        let previous = words.drop_last().len();
        assert(width * count == width * previous + width) by (nonlinear_arith)
            requires count == previous + 1;
    }
}

pub proof fn words_concat(first: Seq<usize>, second: Seq<usize>, width: nat, little: bool)
    requires width <= 8,
    ensures stream::words_bytes(first + second, width, little)
        == stream::words_bytes(first, width, little) + stream::words_bytes(second, width, little),
    decreases second.len(),
{
    if second.len() == 0 {
        assert(first + second =~= first);
    } else {
        words_concat(first, second.drop_last(), width, little);
        assert((first + second).drop_last() =~= first + second.drop_last());
        assert((first + second).last() == second.last());
        vstd::seq_lib::lemma_concat_associative(
            stream::words_bytes(first, width, little),
            stream::words_bytes(second.drop_last(), width, little),
            stream::native_bytes(second.last(), width, little));
    }
}

pub proof fn lane_terms_extensional(
    first: Seq<u32>, second: Seq<u32>, count: nat, width: nat, index: nat,
)
    requires index <= count, first.len() == second.len(),
        forall|slot: int| index <= slot < first.len() ==> #[trigger] first[slot] == second[slot],
    ensures stream::lane_terms(first, count, width, index)
        == stream::lane_terms(second, count, width, index),
    decreases count - index,
{
    if index < count && index < first.len() {
        lane_terms_extensional(first, second, count, width, index + 1);
    }
}

pub proof fn lane_terms_shift(lanes: Seq<u32>, count: nat, width: nat, index: nat, extra: nat)
    requires index <= count, lanes.len() <= count,
    ensures stream::lane_terms(lanes, count + extra, width, index)
        == crc::shift_bits(stream::lane_terms(lanes, count, width, index), 8 * width * extra),
    decreases count - index,
{
    let stride: nat = 8 * width;
    let padding: nat = stride * extra;
    crc_proofs::shift_zero(padding);
    if index < lanes.len() {
        lane_terms_shift(lanes, count, width, index + 1, extra);
        let before = (count - index) as nat;
        let after = (count + extra - index) as nat;
        assert(after == before + extra);
        assert(stride * after == stride * before + padding) by (nonlinear_arith)
            requires after == before + extra, padding == stride * extra;
        let head = crc::shift_bits(lanes[index as int], stride * before);
        let tail = stream::lane_terms(lanes, count, width, index + 1);
        crc_proofs::shift_compose(lanes[index as int], stride * before, padding);
        crc_proofs::shift_linear(head, tail, padding);
    }
}

pub proof fn lane_terms_zero(lanes: Seq<u32>, count: nat, width: nat, index: nat)
    requires index <= count,
        forall|slot: int| 0 <= slot < lanes.len() ==> #[trigger] lanes[slot] == 0,
    ensures stream::lane_terms(lanes, count, width, index) == 0,
    decreases count - index,
{
    if index < count && index < lanes.len() {
        lane_terms_zero(lanes, count, width, index + 1);
        crc_proofs::shift_zero(8 * width * ((count - index) as nat));
        crc_proofs::bit_identities(0);
    }
}

pub proof fn lane_first_seed(lanes: Seq<u32>, count: nat, width: nat)
    requires lanes.len() > 0, count >= 1,
    ensures stream::lane_terms(lanes, count, width, 0)
        == crc::shift_bits(lanes[0], 8 * width * count)
            ^ stream::lane_terms(lanes.update(0, 0), count, width, 0),
{
    let cleared = lanes.update(0, 0);
    lane_terms_extensional(lanes, cleared, count, width, 1);
    crc_proofs::shift_zero(8 * width * count);
    crc_proofs::bit_identities(stream::lane_terms(lanes, count, width, 1));
}

pub proof fn initial_lanes(lanes: Seq<u32>, start: u32, width: nat)
    requires lanes.len() > 0, lanes[0] == start,
        forall|slot: int| 1 <= slot < lanes.len() ==> #[trigger] lanes[slot] == 0,
    ensures stream::lane_terms(lanes, lanes.len(), width, 0)
        == crc::shift_bits(start, 8 * width * lanes.len()),
{
    let cleared = lanes.update(0, 0);
    lane_terms_zero(cleared, lanes.len(), width, 0);
    lane_first_seed(lanes, lanes.len(), width);
    crc_proofs::bit_identities(crc::shift_bits(start, 8 * width * lanes.len()));
}

pub proof fn block_tail(
    before: Seq<u32>, after: Seq<u32>, words: Seq<usize>,
    width: nat, little: bool, index: nat,
)
    requires words.len() > 0, width <= 8, index <= words.len(),
        before.len() == words.len(), after.len() == words.len(),
        forall|lane: int| 0 <= lane < words.len() ==>
            #[trigger] after[lane] == crc::shift_bits(
                crc::raw_update(before[lane], stream::native_bytes(words[lane], width, little)),
                8 * width * ((words.len() - 1) as nat)),
    ensures stream::lane_terms(after, words.len(), width, index)
        == crc::shift_bits(stream::lane_terms(before, words.len(), width, index),
                8 * width * words.len())
            ^ crc::shift_bits(crc::raw_update(0,
                stream::words_bytes(words.skip(index as int), width, little)),
                8 * width * words.len()),
    decreases words.len() - index,
{
    let count = words.len();
    let stride: nat = 8 * width;
    let span: nat = stride * count;
    crc_proofs::shift_zero(span);
    if index == count {
        assert(words.skip(index as int) =~= Seq::<usize>::empty());
        crc_proofs::bit_identities(0);
    } else {
        block_tail(before, after, words, width, little, index + 1);
        let head_bytes = stream::native_bytes(words[index as int], width, little);
        let tail_words = words.skip(index as int + 1);
        let tail_bytes = stream::words_bytes(tail_words, width, little);
        let singleton = seq![words[index as int]];
        assert(singleton.drop_last() =~= Seq::<usize>::empty());
        assert(stream::words_bytes(singleton, width, little) == head_bytes) by {
            reveal_with_fuel(stream::words_bytes, 2);
        }
        assert(words.skip(index as int) =~= singleton + tail_words);
        words_concat(singleton, tail_words, width, little);
        words_length(tail_words, width, little);

        let padded_words = (count - 1) as nat;
        let remaining_words = (count - index) as nat;
        let trailing_words = (count - index - 1) as nat;
        let padding: nat = stride * padded_words;
        let head_count: nat = stride * remaining_words;
        let tail_count: nat = stride * trailing_words;
        let tail_length = tail_bytes.len();
        assert(count == padded_words + 1);
        assert(remaining_words == trailing_words + 1);
        assert(tail_words.len() == trailing_words);
        assert(stride + padding == span && padding + head_count == tail_count + span)
            by (nonlinear_arith)
            requires count == padded_words + 1, remaining_words == trailing_words + 1,
                padding == stride * padded_words, head_count == stride * remaining_words,
                tail_count == stride * trailing_words, span == stride * count;
        assert(8 * tail_length == tail_count) by (nonlinear_arith)
            requires tail_length == width * trailing_words, stride == 8 * width,
                tail_count == stride * trailing_words;

        let seed = before[index as int];
        let word_zero = crc::raw_update(0, head_bytes);
        let rest_zero = crc::raw_update(0, tail_bytes);
        let old_head = crc::shift_bits(seed, head_count);
        let old_tail = stream::lane_terms(before, count, width, index + 1);
        crc_generator_proofs::raw_affine(seed, head_bytes);
        crc_generator_proofs::raw_concat(0, head_bytes, tail_bytes);
        crc_generator_proofs::raw_affine(word_zero, tail_bytes);
        crc_proofs::shift_compose(crc::raw_update(seed, head_bytes), padding, head_count);
        crc_proofs::shift_linear(crc::shift_bits(seed, stride), word_zero, padding + head_count);
        crc_proofs::shift_compose(seed, stride, padding + head_count);
        crc_proofs::shift_compose(seed, head_count, span);
        crc_proofs::shift_compose(word_zero, tail_count, span);
        crc_proofs::shift_linear(old_head, old_tail, span);
        crc_proofs::shift_linear(crc::shift_bits(word_zero, tail_count), rest_zero, span);
        let a = crc::shift_bits(old_head, span);
        let b = crc::shift_bits(crc::shift_bits(word_zero, tail_count), span);
        let c = crc::shift_bits(old_tail, span);
        let d = crc::shift_bits(rest_zero, span);
        crc_proofs::xor_reassociate(a, b, c ^ d);
        crc_proofs::xor_reassociate(b, c, d);
        crc_proofs::xor_commutes(b, c);
        crc_proofs::xor_reassociate(c, b, d);
        crc_proofs::xor_reassociate(a, c, b ^ d);
    }
}

pub proof fn block_progress(
    before: Seq<u32>, after: Seq<u32>, prefix: Seq<usize>, block: Seq<usize>,
    start: u32, width: nat, little: bool,
)
    requires block.len() > 0, width <= 8,
        before.len() == block.len(), after.len() == block.len(),
        stream::lane_terms(before, block.len(), width, 0)
            == crc::shift_bits(crc::raw_update(start, stream::words_bytes(prefix, width, little)),
                8 * width * block.len()),
        forall|lane: int| 0 <= lane < block.len() ==>
            #[trigger] after[lane] == crc::shift_bits(
                crc::raw_update(before[lane], stream::native_bytes(block[lane], width, little)),
                8 * width * ((block.len() - 1) as nat)),
    ensures stream::lane_terms(after, block.len(), width, 0)
        == crc::shift_bits(crc::raw_update(start, stream::words_bytes(prefix + block, width, little)),
            8 * width * block.len()),
{
    block_tail(before, after, block, width, little, 0);
    assert(block.skip(0) =~= block);
    words_concat(prefix, block, width, little);
    words_length(block, width, little);
    let prefix_bytes = stream::words_bytes(prefix, width, little);
    let block_bytes = stream::words_bytes(block, width, little);
    let prefix_crc = crc::raw_update(start, prefix_bytes);
    let span: nat = 8 * width * block.len();
    let length = block_bytes.len();
    let count = block.len();
    assert(8 * length == span) by (nonlinear_arith)
        requires length == width * count, span == 8 * width * count;
    crc_generator_proofs::raw_concat(start, prefix_bytes, block_bytes);
    crc_generator_proofs::raw_affine(prefix_crc, block_bytes);
    crc_proofs::shift_linear(crc::shift_bits(prefix_crc, span), crc::raw_update(0, block_bytes), span);
}

pub proof fn final_merge(
    lanes: Seq<u32>, prefix: Seq<usize>, tail: Seq<usize>,
    start: u32, width: nat, little: bool,
)
    requires lanes.len() > 0, tail.len() >= lanes.len(), width <= 8,
        stream::lane_terms(lanes, lanes.len(), width, 0)
            == crc::shift_bits(crc::raw_update(start, stream::words_bytes(prefix, width, little)),
                8 * width * lanes.len()),
    ensures crc::raw_update(lanes[0], stream::words_bytes(tail, width, little))
        ^ stream::lane_terms(lanes.update(0, 0), tail.len(), width, 0)
        == crc::raw_update(start, stream::words_bytes(prefix + tail, width, little)),
{
    let count = lanes.len();
    let remainder = tail.len();
    let extra = (remainder - count) as nat;
    let stride: nat = 8 * width;
    let span: nat = stride * count;
    let padding: nat = stride * extra;
    let total: nat = stride * remainder;
    words_concat(prefix, tail, width, little);
    words_length(tail, width, little);
    let prefix_bytes = stream::words_bytes(prefix, width, little);
    let tail_bytes = stream::words_bytes(tail, width, little);
    let prefix_crc = crc::raw_update(start, prefix_bytes);
    let length = tail_bytes.len();
    assert(span + padding == total) by (nonlinear_arith)
        requires remainder == count + extra, span == stride * count,
            padding == stride * extra, total == stride * remainder;
    assert(8 * length == total) by (nonlinear_arith)
        requires length == width * remainder, stride == 8 * width, total == stride * remainder;
    lane_terms_shift(lanes, count, width, 0, extra);
    lane_first_seed(lanes, remainder, width);
    crc_proofs::shift_compose(prefix_crc, span, padding);
    crc_generator_proofs::raw_concat(start, prefix_bytes, tail_bytes);
    crc_generator_proofs::raw_affine(prefix_crc, tail_bytes);
    crc_generator_proofs::raw_affine(lanes[0], tail_bytes);
    let a = crc::shift_bits(lanes[0], total);
    let b = crc::raw_update(0, tail_bytes);
    let c = stream::lane_terms(lanes.update(0, 0), remainder, width, 0);
    crc_proofs::xor_reassociate(a, b, c);
    crc_proofs::xor_commutes(b, c);
    crc_proofs::xor_reassociate(a, c, b);
}

}
