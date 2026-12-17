use super::{stored_decode, stored_stream_history::{self as history, StoredFrame}};
use crate::{bit_specs as bits, bitreader_owned::BitReader, stored_start::StoredOutcome, writer_owned::Writer};
use vstd::prelude::*;

verus! {

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (BFINAL and stored blocks).
// Encodes an aligned stored-block tag with BTYPE=00 and zero padding, followed by its LEN/NLEN and
// payload body.
pub(super) open spec fn frame_bytes(frame: StoredFrame) -> Seq<u8> {
    seq![if frame.last { 1u8 } else { 0u8 }] + frame.body
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (BFINAL and stored blocks).
// Concatenates aligned stored-frame byte encodings in stream order.
pub(super) open spec fn wire_bytes(frames: Seq<StoredFrame>) -> Seq<u8>
    decreases frames.len(),
{
    if frames.len() == 0 { Seq::empty() }
    else { wire_bytes(frames.drop_last()) + frame_bytes(frames.last()) }
}

pub(super) proof fn frame_encoding(frame: StoredFrame)
    ensures bits::input_bits(frame_bytes(frame))
        == bits::octet_padded(crate::block_header_specs::bits(crate::block_header::BlockType::StoredBlock, frame.last))
            + bits::input_bits(frame.body),
{
    let byte = if frame.last { 1u8 } else { 0u8 };
    let header = bits::octet_padded(crate::block_header_specs::bits(
        crate::block_header::BlockType::StoredBlock, frame.last));
    assert forall|i: int| 0 <= i < 8 implies
        #[trigger] bits::input_bits(seq![byte])[i] == header[i] by {
        let shift = i as u64;
        assert(((byte as u64 >> shift) & 1 == 1) == (byte == 1 && shift == 0))
            by (bit_vector) requires byte <= 1, shift < 8;
    }
    assert(bits::input_bits(seq![byte]) =~= header);
    crate::encoder_symbol_proofs::input_bits_concat(seq![byte], frame.body);
}

pub(super) proof fn stream_encoding(frames: Seq<StoredFrame>)
    ensures bits::input_bits(wire_bytes(frames)) == history::wire_bits(frames),
    decreases frames.len(),
{
    if frames.len() == 0 {
        assert(bits::input_bits(Seq::empty()) =~= Seq::<bool>::empty());
    } else {
        stream_encoding(frames.drop_last());
        frame_encoding(frames.last());
        crate::encoder_symbol_proofs::input_bits_concat(wire_bytes(frames.drop_last()), frame_bytes(frames.last()));
    }
}

pub(super) proof fn split_first(frames: Seq<StoredFrame>)
    requires frames.len() > 0,
    ensures
        wire_bytes(frames) == frame_bytes(frames[0]) + wire_bytes(frames.skip(1)),
        history::payloads(frames) == frames[0].payload + history::payloads(frames.skip(1)),
    decreases frames.len(),
{
    if frames.len() == 1 {
        assert(frames.skip(1) =~= Seq::<StoredFrame>::empty());
        assert(frames.drop_last() =~= Seq::<StoredFrame>::empty());
    } else {
        split_first(frames.drop_last());
        assert(frames.drop_last().skip(1) =~= frames.skip(1).drop_last());
        assert(frames.skip(1).last() == frames.last());
        assert(frame_bytes(frames[0]) + wire_bytes(frames.skip(1)) =~=
            wire_bytes(frames.drop_last()) + frame_bytes(frames.last()));
        assert(frames[0].payload + history::payloads(frames.skip(1)) =~=
            history::payloads(frames.drop_last()) + frames.last().payload);
    }
}

pub(super) proof fn bits_injective(left: Seq<u8>, right: Seq<u8>)
    requires bits::input_bits(left) == bits::input_bits(right),
    ensures left == right,
{
    assert(bits::input_bits(left).len() == 8 * left.len());
    assert(bits::input_bits(right).len() == 8 * right.len());
    assert(left.len() == right.len());
    assert forall|i: int| 0 <= i < left.len() implies #[trigger] left[i] == right[i] by {
        let a = left[i];
        let b = right[i];
        assert forall|j: int| 0 <= j < 8 implies
            #[trigger] bits::buffered_bits(a as u64, 8)[j] == bits::buffered_bits(b as u64, 8)[j] by {
            assert((8 * i + j) / 8 == i && (8 * i + j) % 8 == j);
            assert(bits::input_bits(left)[8 * i + j] == bits::input_bits(right)[8 * i + j]);
            assert(bits::input_bits(left)[8 * i + j] == bits::word_bit(a as u64, j as nat));
            assert(bits::input_bits(right)[8 * i + j] == bits::word_bit(b as u64, j as nat));
        }
        assert(bits::buffered_bits(a as u64, 8) =~= bits::buffered_bits(b as u64, 8));
        crate::bit_proofs::buffered_value(a as u64, 8);
        crate::bit_proofs::buffered_value(b as u64, 8);
        assert(((1u64 << 8u8) - 1) as u64 == 255) by (bit_vector);
        assert((a as u64) & 255 == a as u64 && (b as u64) & 255 == b as u64) by (bit_vector);
    }
    assert(left =~= right);
}

#[verifier::spinoff_prover]
fn decode_complete_frame(
    reader: &mut BitReader<'_>, writer: &mut Writer<'_>,
    frame: Ghost<StoredFrame>, tail: Ghost<Seq<u8>>,
) -> (last: bool)
    requires
        old(reader).cache_valid(), old(reader).clean_cache(), old(reader).count() == 0,
        old(writer).valid(),
        old(writer).filled_spec() + frame@.payload.len() <= old(writer).capacity_spec(),
        crate::stored_block_specs::body(frame@.body, frame@.payload),
        bits::input_bits(old(reader).source())
            == bits::octet_padded(crate::block_header_specs::bits(crate::block_header::BlockType::StoredBlock, frame@.last))
                + bits::input_bits(frame@.body) + bits::input_bits(tail@),
    ensures
        last == frame@.last,
        final(reader).cache_valid(), final(reader).clean_cache(), final(reader).count() == 0,
        final(reader).source() == tail@,
        final(reader).original_input() == old(reader).original_input(),
        final(reader).consumed() == old(reader).consumed() + 5 + frame@.payload.len(),
        final(reader).remaining() == tail@.len(),
        final(writer).valid(),
        final(writer).pointer_spec() == old(writer).pointer_spec(),
        final(writer).capacity_spec() == old(writer).capacity_spec(),
        final(writer).released() == old(writer).released(),
        final(writer).filled_spec() == old(writer).filled_spec() + frame@.payload.len(),
        final(writer).bytes() == old(writer).bytes() + frame@.payload,
        final(writer).contents().skip(final(writer).filled_spec() as int)
            == old(writer).contents().skip(final(writer).filled_spec() as int),
{
    let ghost initial_reader = *reader;
    proof {
        reader.input_frame();
        writer.storage_len();
        let header = crate::block_header_specs::bits(crate::block_header::BlockType::StoredBlock, frame@.last);
        let suffix = Seq::new(5, |_: int| false) + bits::input_bits(frame@.body) + bits::input_bits(tail@);
        assert(bits::input_bits(reader.source()) =~= header + suffix);
        crate::block_start_proofs::emitted(crate::block_header::BlockType::StoredBlock, frame@.last, suffix);
    }
    let (last, kind) = reader.read_block_header().unwrap();
    assert(kind == 0);
    proof { assert(reader.count() == 8); }
    reader.drop_bits(3);
    proof {
        let source = bits::buffered_bits(reader.word(), reader.count()) + bits::input_bits(reader.source());
        assert(reader.count() == 5);
        assert(source =~= bits::input_bits(initial_reader.source()).skip(3));
        assert(source.skip(5) =~= bits::input_bits(frame@.body) + bits::input_bits(tail@));
        crate::stored_start_proofs::emitted_body(frame@.body, frame@.payload);
        assert(bits::input_bits(frame@.body).len() >= 32);
        assert(bits::input_bits(frame@.body).skip(0) =~= bits::input_bits(frame@.body));
        assert(source.skip(5).take(32) =~= bits::input_bits(frame@.body).take(32));
        assert(crate::stored_start_specs::outcome(source, 5) == StoredOutcome::Length(frame@.payload.len() as usize));
    }
    let length = match stored_decode::start_block(reader) {
        StoredOutcome::Length(length) => length,
        _ => { assert(false); 0 }
    };
    proof {
        crate::bit_proofs::input_suffix(frame@.body, 4);
        crate::encoder_symbol_proofs::input_bits_concat(frame@.payload, tail@);
        assert(bits::input_bits(reader.source()) =~= bits::input_bits(frame@.payload + tail@));
        bits_injective(reader.source(), frame@.payload + tail@);
        reader.input_frame();
    }
    let mut left = length;
    let complete = stored_decode::copy_block(reader, writer, &mut left);
    assert(complete);
    proof {
        assert(reader.source() =~= tail@);
        assert((frame@.payload + tail@).take(frame@.payload.len() as int) =~= frame@.payload);
    }
    last
}

#[verifier::spinoff_prover]
fn decode_complete_stream(
    reader: &mut BitReader<'_>, writer: &mut Writer<'_>,
    frames: Ghost<Seq<StoredFrame>>, tail: Ghost<Seq<u8>>,
)
    requires
        old(reader).cache_valid(), old(reader).clean_cache(), old(reader).count() == 0,
        old(writer).valid(),
        history::frames_valid(frames@), history::finished(frames@),
        old(writer).filled_spec() + history::payloads(frames@).len() <= old(writer).capacity_spec(),
        bits::input_bits(old(reader).source()) == history::wire_bits(frames@) + bits::input_bits(tail@),
    ensures
        final(reader).cache_valid(), final(reader).clean_cache(), final(reader).count() == 0,
        final(reader).source() == tail@,
        final(reader).original_input() == old(reader).original_input(),
        final(reader).consumed() == old(reader).consumed() + wire_bytes(frames@).len(),
        final(reader).remaining() == tail@.len(),
        final(writer).valid(),
        final(writer).pointer_spec() == old(writer).pointer_spec(),
        final(writer).capacity_spec() == old(writer).capacity_spec(),
        final(writer).released() == old(writer).released(),
        final(writer).filled_spec() == old(writer).filled_spec() + history::payloads(frames@).len(),
        final(writer).bytes() == old(writer).bytes() + history::payloads(frames@),
        final(writer).contents().skip(final(writer).filled_spec() as int)
            == old(writer).contents().skip(final(writer).filled_spec() as int),
{
    let ghost initial_reader = *reader;
    let ghost initial_writer = *writer;
    let ghost todo = frames@;
    let ghost decoded = Seq::<u8>::empty();
    proof {
        reader.input_frame();
        writer.storage_len();
        stream_encoding(frames@);
        crate::encoder_symbol_proofs::input_bits_concat(wire_bytes(frames@), tail@);
        bits_injective(reader.source(), wire_bytes(frames@) + tail@);
        assert(initial_writer.bytes() + decoded =~= initial_writer.bytes());
    }
    let mut last = false;
    while !last
        invariant
            initial_reader == *old(reader), initial_writer == *old(writer),
            reader.cache_valid(), reader.clean_cache(), reader.count() == 0,
            reader.original_input() == initial_reader.original_input(),
            reader.source() == wire_bytes(todo) + tail@,
            reader.source().len() == reader.remaining(),
            reader.consumed() + reader.remaining() == initial_reader.consumed() + initial_reader.remaining(),
            initial_reader.remaining() == wire_bytes(frames@).len() + tail@.len(),
            history::frames_valid(todo),
            todo.len() > 0 ==> history::finished(todo),
            last == (todo.len() == 0),
            decoded + history::payloads(todo) == history::payloads(frames@),
            writer.valid(),
            writer.contents().len() == writer.capacity_spec(),
            writer.bytes().len() == writer.filled_spec(),
            writer.filled_spec() + history::payloads(todo).len() <= writer.capacity_spec(),
            writer.pointer_spec() == initial_writer.pointer_spec(),
            writer.capacity_spec() == initial_writer.capacity_spec(),
            writer.released() == initial_writer.released(),
            writer.bytes() == initial_writer.bytes() + decoded,
            initial_writer.bytes().len() == initial_writer.filled_spec(),
            initial_writer.contents().len() == initial_writer.capacity_spec(),
            writer.contents().skip(writer.filled_spec() as int)
                == initial_writer.contents().skip(writer.filled_spec() as int),
        decreases todo.len(),
    {
        let ghost current = todo[0];
        let ghost rest = todo.skip(1);
        let ghost suffix = wire_bytes(rest) + tail@;
        let ghost before_writer = *writer;
        proof {
            split_first(todo);
            assert(crate::stored_block_specs::body(current.body, current.payload));
            frame_encoding(current);
            assert(reader.source() =~= frame_bytes(current) + suffix);
            crate::encoder_symbol_proofs::input_bits_concat(frame_bytes(current), suffix);
            assert(history::frames_valid(rest)) by {
                assert forall|i: int| 0 <= i < rest.len() implies
                    crate::stored_block_specs::body((#[trigger] rest[i]).body, rest[i].payload)
                        && (i + 1 < rest.len() ==> !rest[i].last) by {
                    assert(rest[i] == todo[i + 1]);
                }
            }
            if todo.len() > 1 {
                assert(rest.last() == todo.last());
                assert(!current.last);
            } else {
                assert(current == todo.last());
            }
        }
        last = decode_complete_frame(reader, writer, Ghost(current), Ghost(suffix));
        proof {
            reader.input_frame();
            writer.storage_len();
            assert(writer.contents().skip(writer.filled_spec() as int)
                =~= before_writer.contents().skip(before_writer.filled_spec() as int)
                    .skip(current.payload.len() as int));
            assert(initial_writer.contents().skip(writer.filled_spec() as int)
                =~= initial_writer.contents().skip(before_writer.filled_spec() as int)
                    .skip(current.payload.len() as int));
            decoded = decoded + current.payload;
            todo = rest;
            assert(writer.bytes() =~= initial_writer.bytes() + decoded);
            assert(decoded + history::payloads(todo) =~= history::payloads(frames@));
        }
    }
    proof {
        assert(wire_bytes(todo) =~= Seq::<u8>::empty());
        assert(history::payloads(todo) =~= Seq::<u8>::empty());
        assert(reader.source() =~= tail@);
        assert(decoded =~= history::payloads(frames@));
    }
}

fn decode_completed_history(
    reader: &mut BitReader<'_>, writer: &mut Writer<'_>,
    frames: Ghost<Seq<StoredFrame>>, accepted: Ghost<Seq<u8>>,
)
    requires
        old(reader).cache_valid(), old(reader).clean_cache(), old(reader).count() == 0,
        old(writer).valid(),
        history::history_valid(frames@, accepted@, bits::input_bits(old(reader).source()),
            Seq::empty(), Seq::empty(), true),
        old(writer).filled_spec() + accepted@.len() <= old(writer).capacity_spec(),
    ensures
        final(reader).cache_valid(), final(reader).clean_cache(), final(reader).count() == 0,
        final(reader).remaining() == 0,
        final(reader).consumed() == old(reader).consumed() + old(reader).remaining(),
        final(reader).original_input() == old(reader).original_input(),
        final(writer).valid(),
        final(writer).pointer_spec() == old(writer).pointer_spec(),
        final(writer).capacity_spec() == old(writer).capacity_spec(),
        final(writer).released() == old(writer).released(),
        final(writer).filled_spec() == old(writer).filled_spec() + accepted@.len(),
        final(writer).bytes() == old(writer).bytes() + accepted@,
        final(writer).contents().skip(final(writer).filled_spec() as int)
            == old(writer).contents().skip(final(writer).filled_spec() as int),
{
    proof {
        reader.input_frame();
        stream_encoding(frames@);
        assert(accepted@ =~= history::payloads(frames@));
        assert(bits::input_bits(reader.source()) =~= history::wire_bits(frames@));
        bits_injective(reader.source(), wire_bytes(frames@));
        assert(bits::input_bits(Seq::empty()) =~= Seq::<bool>::empty());
        assert(history::wire_bits(frames@) + bits::input_bits(Seq::empty()) =~= history::wire_bits(frames@));
    }
    decode_complete_stream(reader, writer, frames, Ghost(Seq::empty()));
}

}
