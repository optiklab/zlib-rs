use crate::{
    bit_specs as bits, bitreader_owned::BitReader, fixed_tree_specs as fixed,
    header_state::Mode, huffman_specs as h, payload_decode_specs as decode,
    payload_state_specs as state, payload_history_specs as history,
    payload_extra_specs as length_field, payload_distance_extra_specs as distance_field,
    writer_owned::Writer, Code,
};
use vstd::prelude::*;

verus! {

// RFC mapping: DEFLATE (RFC 1951), sections 3.1.1, 3.2.5, and 3.2.6 (packed fixed-code payloads).
// Models the decoder input as cached bits followed by unread source bits.
spec fn source(reader: &BitReader<'_>) -> Seq<bool> {
    bits::buffered_bits(reader.word(), reader.count()) + bits::input_bits(reader.source())
}

fn read_literal(
    reader: &mut BitReader<'_>, back: &mut usize, length: &mut usize, extra: &mut usize,
    expected: Ghost<int>,
) -> (mode: Mode)
    requires old(reader).cache_valid(), 0 <= expected@ <= 285,
        decode::source_prefix(fixed::literal_lengths(), expected@, source(old(reader))),
    ensures final(reader).cache_valid(),
        old(reader).clean_cache() ==> final(reader).clean_cache(),
        final(reader).original_input() == old(reader).original_input(),
        final(reader).remaining() <= old(reader).remaining(),
        final(reader).consumed() == old(reader).consumed()
            + old(reader).remaining() - final(reader).remaining(),
        source(final(reader)) == source(old(reader)).skip(fixed::literal_lengths()[expected@] as int),
        state::literal_symbol(expected@ as nat, fixed::literal_lengths()[expected@] as nat,
            *old(extra), *final(back), *final(length), *final(extra), mode),
        mode != Mode::Bad,
{
    let ghost initial = *reader;
    let ghost old_length = *length;
    let ghost old_extra = *extra;
    let table = crate::fixed_tables::fixed_literal_table();
    proof {
        crate::linked_table_proofs::direct_table(
            h::Alphabet::LiteralLengths, fixed::literal_lengths(), 9, table@);
        assert(h::capacity(9) == 512) by (compute);
    }
    let mode = reader.read_payload_literal(table, 9, back, length, extra).unwrap();
    proof {
        let pending = bits::input_bits(initial.source());
        let advanced = (initial.remaining() - reader.remaining()) as nat;
        let outcome = choose|outcome: Option<(Code, u8)>|
            #[trigger] state::literal_read_path(table@, 9, initial.word(), initial.count(),
                pending, advanced, reader.word(), reader.count(), old_length, old_extra,
                *back, *length, *extra, outcome, Some(mode));
        let (code, root) = outcome.unwrap();
        let index = crate::payload_decode_proofs::returned_entry(table@, 9, true,
            initial.word(), initial.count(), pending, advanced, reader.word(), reader.count(),
            code, root);
        assert(code == fixed::literal_entry(index));
        assert(code != crate::root_table_specs::invalid_hole());
        crate::encoder_fixed_history_proofs::distributions();
        crate::payload_decode_proofs::decoded_expected_symbol(
            h::Alphabet::LiteralLengths, fixed::literal_lengths(),
            h::histogram(fixed::literal_lengths()), table@, 9, true,
            initial.word(), initial.count(), pending, advanced, reader.word(), reader.count(),
            code, root, expected@);
        crate::payload_state_proofs::literal_symbol(expected@ as nat, code, root, old_extra,
            *back, *length, *extra, mode);
        crate::bit_proofs::input_suffix(initial.source(), advanced as int);
    }
    mode
}

fn read_distance(
    reader: &mut BitReader<'_>, back: &mut usize, offset: &mut usize, extra: &mut usize,
    expected: Ghost<int>,
) -> (mode: Mode)
    requires old(reader).cache_valid(), *old(back) <= 30, 0 <= expected@ <= 29,
        decode::source_prefix(fixed::distance_lengths(), expected@, source(old(reader))),
    ensures final(reader).cache_valid(),
        old(reader).clean_cache() ==> final(reader).clean_cache(),
        final(reader).original_input() == old(reader).original_input(),
        final(reader).remaining() <= old(reader).remaining(),
        final(reader).consumed() == old(reader).consumed()
            + old(reader).remaining() - final(reader).remaining(),
        source(final(reader)) == source(old(reader)).skip(5),
        *final(back) == *old(back) as int + 5,
        state::distance_symbol(expected@ as nat, *old(offset), *old(extra),
            *final(offset), *final(extra), mode),
        mode == Mode::DistExt,
{
    let ghost initial = *reader;
    let ghost old_back = *back;
    let ghost old_offset = *offset;
    let ghost old_extra = *extra;
    let table = crate::fixed_tables::fixed_distance_table();
    proof {
        crate::linked_table_proofs::direct_table(
            h::Alphabet::Distances, fixed::distance_lengths(), 5, table@);
        assert(h::capacity(5) == 32) by (compute);
    }
    let mode = reader.read_payload_distance(table, 5, back, offset, extra).unwrap();
    proof {
        let pending = bits::input_bits(initial.source());
        let advanced = (initial.remaining() - reader.remaining()) as nat;
        let outcome = choose|outcome: Option<(Code, u8)>|
            #[trigger] crate::payload_distance_specs::path(table@, 5, initial.word(), initial.count(),
                pending, advanced, reader.word(), reader.count(), old_back, old_offset, old_extra,
                *back, *offset, *extra, outcome, Some(mode));
        let (code, root) = outcome.unwrap();
        let index = crate::payload_decode_proofs::returned_entry(table@, 5, false,
            initial.word(), initial.count(), pending, advanced, reader.word(), reader.count(),
            code, root);
        assert(code == fixed::distance_entry(index));
        assert(code != crate::root_table_specs::invalid_hole());
        crate::encoder_fixed_history_proofs::distributions();
        crate::payload_decode_proofs::decoded_expected_symbol(
            h::Alphabet::Distances, fixed::distance_lengths(),
            h::histogram(fixed::distance_lengths()), table@, 5, false,
            initial.word(), initial.count(), pending, advanced, reader.word(), reader.count(),
            code, root, expected@);
        crate::payload_state_proofs::distance_symbol(expected@ as nat, code, old_offset, old_extra,
            *offset, *extra, mode);
        crate::bit_proofs::input_suffix(initial.source(), advanced as int);
    }
    mode
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.1.1, 3.2.5, and 3.2.6 (packed fixed-code payloads).
// Models one fixed-Huffman literal code and the corresponding appended output byte.
spec fn literal_record(record: Seq<bool>, before: Seq<u8>, after: Seq<u8>, symbol: int) -> bool {
    0 <= symbol < 256 && decode::source_prefix(fixed::literal_lengths(), symbol, record)
        && record.len() == fixed::literal_lengths()[symbol] && after == before.push(symbol as u8)
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.1.1, 3.2.5, and 3.2.6 (packed fixed-code payloads).
// Models fixed length/distance codes with extra bits and the resulting possibly overlapping
// backward copy from section 3.2.3.
spec fn match_record(record: Seq<bool>, before: Seq<u8>, after: Seq<u8>,
    ls: nat, ds: nat, left: Seq<bool>, right: Seq<bool>, count: usize, offset: usize) -> bool {
    257 <= ls <= 285 && ds <= 29
        && decode::source_prefix(fixed::literal_lengths(), ls as int, left)
        && decode::source_prefix(fixed::distance_lengths(), ds as int, right)
        && left.len() == fixed::literal_lengths()[ls as int] + h::length_extra(ls)
        && right.len() == 5 + h::distance_extra(ds)
        && length_field::length_value(ls, left.skip(fixed::literal_lengths()[ls as int] as int), count)
        && distance_field::distance_value(ds, right.skip(5), offset)
        && record == left + right
        && 3 <= count <= 258 && 1 <= offset <= 32768 && offset <= before.len()
        && after == history::copied(before, offset as nat, count as nat)
}

#[verifier::rlimit(40)]
fn decode_record(
    reader: &mut BitReader<'_>, writer: &mut Writer<'_>,
    record: Ghost<Seq<bool>>, tail: Ghost<Seq<bool>>, after: Ghost<Seq<u8>>,
)
    requires old(reader).cache_valid(), old(writer).valid(),
        source(old(reader)) == record@ + tail@,
        history::record(fixed::literal_lengths(), fixed::distance_lengths(),
            record@, old(writer).bytes(), after@),
        after@.len() <= old(writer).capacity_spec(),
    ensures final(reader).cache_valid(),
        old(reader).clean_cache() ==> final(reader).clean_cache(),
        final(reader).original_input() == old(reader).original_input(),
        final(reader).remaining() <= old(reader).remaining(),
        final(reader).consumed() == old(reader).consumed()
            + old(reader).remaining() - final(reader).remaining(),
        source(final(reader)) == tail@,
        final(writer).valid(), final(writer).bytes() == after@,
        final(writer).pointer_spec() == old(writer).pointer_spec(),
        final(writer).capacity_spec() == old(writer).capacity_spec(),
        final(writer).released() == old(writer).released(),
        final(writer).contents().skip(final(writer).filled_spec() as int)
            == old(writer).contents().skip(final(writer).filled_spec() as int),
{
    let ghost before = writer.bytes();
    let ghost literal = exists|symbol: int| 0 <= symbol < 256
        && #[trigger] decode::source_prefix(fixed::literal_lengths(), symbol, record@)
        && record@.len() == fixed::literal_lengths()[symbol] && after@ == before.push(symbol as u8);
    let ghost fields: (int, nat, Seq<bool>, Seq<bool>, usize, usize) = if literal {
        let symbol = choose|symbol: int| 0 <= symbol < 256
            && #[trigger] decode::source_prefix(fixed::literal_lengths(), symbol, record@)
            && record@.len() == fixed::literal_lengths()[symbol] && after@ == before.push(symbol as u8);
        assert(literal_record(record@, before, after@, symbol));
        (symbol, 0nat, Seq::empty(), Seq::empty(), 0usize, 0usize)
    } else {
        let (ls, ds, left, right, count, offset) =
            choose|ls: nat, ds: nat, left: Seq<bool>, right: Seq<bool>, count: usize, offset: usize|
                257 <= ls <= 285 && ds <= 29
                    && #[trigger] decode::source_prefix(fixed::literal_lengths(), ls as int, left)
                    && #[trigger] decode::source_prefix(fixed::distance_lengths(), ds as int, right)
                    && left.len() == fixed::literal_lengths()[ls as int] + h::length_extra(ls)
                    && right.len() == fixed::distance_lengths()[ds as int] + h::distance_extra(ds)
                    && #[trigger] length_field::length_value(
                        ls, left.skip(fixed::literal_lengths()[ls as int] as int), count)
                    && #[trigger] distance_field::distance_value(
                        ds, right.skip(fixed::distance_lengths()[ds as int] as int), offset)
                    && record@ == left + right
                    && 3 <= count <= 258 && 1 <= offset <= 32768 && offset <= before.len()
                    && after@ == history::copied(before, offset as nat, count as nat);
        assert(match_record(record@, before, after@, ls, ds, left, right, count, offset));
        (ls as int, ds, left, right, count, offset)
    };
    let ghost symbol = fields.0;
    proof {
        writer.storage_len();
        if literal {
            crate::payload_decode_proofs::source_prefix_extend(
                fixed::literal_lengths(), symbol, record@, tail@);
        } else {
            assert(source(reader) =~= fields.2 + (fields.3 + tail@));
            crate::payload_decode_proofs::source_prefix_extend(
                fixed::literal_lengths(), symbol, fields.2, fields.3 + tail@);
        }
    }
    let mut back = 0;
    let mut length = 0;
    let mut extra = 0;
    let mode = read_literal(reader, &mut back, &mut length, &mut extra, Ghost(symbol));
    if matches!(mode, Mode::Lit) {
        assert(literal);
        writer.push(length as u8);
        assert(source(reader) =~= tail@);
    } else {
        assert(!literal && mode == Mode::LenExt);
        let ghost left = fields.2;
        let ghost right = fields.3;
        let ghost ls = symbol as nat;
        let ghost ds = fields.1;
        let ghost length_bits = fixed::literal_lengths()[symbol] as int;
        let ghost extra_source = source(reader);
        proof {
            assert(extra_source =~= left.skip(length_bits) + (right + tail@));
            assert(extra_source.take(h::length_extra(ls) as int) =~= left.skip(length_bits));
            assert(left.skip(length_bits).take(h::length_extra(ls) as int) =~= left.skip(length_bits));
        }
        let mut was = 0;
        let complete = reader.read_payload_length_extra(extra, &mut length, &mut back, &mut was);
        assert(complete.is_ok());
        proof {
            assert(length_field::length_value(ls, extra_source, length));
            assert(length == fields.4);
            assert(source(reader) =~= right + tail@);
            crate::payload_decode_proofs::source_prefix_extend(
                fixed::distance_lengths(), ds as int, right, tail@);
        }
        let mut offset = 0;
        read_distance(reader, &mut back, &mut offset, &mut extra, Ghost(ds as int));
        let ghost distance_source = source(reader);
        proof {
            assert(distance_source =~= right.skip(5) + tail@);
            assert(distance_source.take(h::distance_extra(ds) as int) =~= right.skip(5));
            assert(right.skip(5).take(h::distance_extra(ds) as int) =~= right.skip(5));
        }
        let complete = reader.read_payload_distance_extra(extra, &mut offset, &mut back, 32768, true);
        assert(complete.is_ok());
        proof {
            assert(distance_field::distance_value(ds, distance_source, offset));
            assert(offset == fields.5);
            assert(complete == Ok(Mode::Match));
            assert(source(reader) =~= tail@);
        }
        writer.copy_match(offset, length);
    }
}

#[verifier::rlimit(40)]
fn decode_payload(
    reader: &mut BitReader<'_>, writer: &mut Writer<'_>,
    payload: Ghost<Seq<bool>>, tail: Ghost<Seq<bool>>, after: Ghost<Seq<u8>>,
)
    requires old(reader).cache_valid(), old(writer).valid(),
        source(old(reader)) == payload@ + tail@,
        history::payload(fixed::literal_lengths(), fixed::distance_lengths(),
            payload@, old(writer).bytes(), after@),
        after@.len() <= old(writer).capacity_spec(),
    ensures final(reader).cache_valid(),
        old(reader).clean_cache() ==> final(reader).clean_cache(),
        final(reader).original_input() == old(reader).original_input(),
        final(reader).remaining() <= old(reader).remaining(),
        final(reader).consumed() == old(reader).consumed()
            + old(reader).remaining() - final(reader).remaining(),
        source(final(reader)) == tail@,
        final(writer).valid(), final(writer).bytes() == after@,
        final(writer).filled_spec() == after@.len(),
        final(writer).pointer_spec() == old(writer).pointer_spec(),
        final(writer).capacity_spec() == old(writer).capacity_spec(),
        final(writer).released() == old(writer).released(),
        final(writer).contents().skip(after@.len() as int)
            == old(writer).contents().skip(after@.len() as int),
{
    let ghost initial_reader = *reader;
    let ghost initial_writer = *writer;
    let ghost todo = payload@;
    let ghost expected_output = after@.len();
    proof {
        writer.storage_len();
        crate::encoder_payload_history_proofs::prefix_extent(
            fixed::literal_lengths(), fixed::distance_lengths(),
            todo.take(todo.len() - 7), writer.bytes(), after@);
    }
    while true
        invariant_except_break source(reader) == todo + tail@,
        invariant
            reader.cache_valid(),
            initial_reader.clean_cache() ==> reader.clean_cache(),
            reader.original_input() == initial_reader.original_input(),
            reader.remaining() <= initial_reader.remaining(),
            reader.consumed() == initial_reader.consumed()
                + initial_reader.remaining() - reader.remaining(),
            history::payload(fixed::literal_lengths(), fixed::distance_lengths(),
                todo, writer.bytes(), after@),
            writer.valid(), writer.bytes().len() == writer.filled_spec(),
            writer.contents().len() == writer.capacity_spec(),
            writer.filled_spec() <= expected_output,
            expected_output == after@.len(), expected_output <= writer.capacity_spec(),
            writer.pointer_spec() == initial_writer.pointer_spec(),
            writer.capacity_spec() == initial_writer.capacity_spec(),
            writer.released() == initial_writer.released(),
            writer.contents().skip(expected_output as int)
                == initial_writer.contents().skip(expected_output as int),
        ensures source(reader) == tail@, writer.bytes() == after@,
        decreases todo.len(),
    {
        let ghost first = crate::encoder_payload_history_proofs::payload_first(
            fixed::literal_lengths(), fixed::distance_lengths(), todo, writer.bytes(), after@);
        let ghost symbol = match first {
            None => 256int,
            Some((split, middle)) => {
                let record = todo.take(split as int);
                let symbol = crate::encoder_payload_history_proofs::record_symbol(
                    fixed::literal_lengths(), fixed::distance_lengths(),
                    record, writer.bytes(), middle);
                crate::payload_decode_proofs::source_prefix_extend(
                    fixed::literal_lengths(), symbol, record, todo.skip(split as int));
                assert(record + todo.skip(split as int) =~= todo);
                symbol
            },
        };
        proof {
            crate::payload_decode_proofs::source_prefix_extend(
                fixed::literal_lengths(), symbol, todo, tail@);
        }
        let mut lookahead = *reader;
        let mut back = 0;
        let mut length = 0;
        let mut extra = 0;
        let mode = read_literal(&mut lookahead, &mut back, &mut length, &mut extra, Ghost(symbol));
        if matches!(mode, Mode::Type) {
            assert(first.is_none());
            assert(writer.bytes() == after@);
            assert(source(&lookahead) =~= tail@);
            *reader = lookahead;
            break;
        }
        let ghost (split, middle) = first.unwrap();
        let ghost rest = todo.skip(split as int);
        let ghost contents = writer.contents();
        proof {
            assert(first.is_some());
            assert(source(reader) =~= todo.take(split as int) + (rest + tail@));
            crate::encoder_payload_history_proofs::prefix_extent(
                fixed::literal_lengths(), fixed::distance_lengths(),
                rest.take(rest.len() - 7), middle, after@);
        }
        decode_record(reader, writer, Ghost(todo.take(split as int)), Ghost(rest + tail@), Ghost(middle));
        proof {
            writer.storage_len();
            let filled = writer.filled_spec() as int;
            assert(writer.contents().skip(filled).skip(expected_output as int - filled)
                =~= writer.contents().skip(expected_output as int));
            assert(contents.skip(filled).skip(expected_output as int - filled)
                =~= contents.skip(expected_output as int));
            assert(writer.contents().skip(expected_output as int)
                =~= contents.skip(expected_output as int));
            todo = rest;
        }
    }
}

pub(super) fn decode_frame(
    reader: &mut BitReader<'_>, writer: &mut Writer<'_>,
    payload: Ghost<Seq<bool>>, after: Ghost<Seq<u8>>,
)
    requires old(reader).cache_valid(), old(reader).count() == 0,
        old(writer).valid(), old(writer).filled_spec() == 0,
        bits::input_bits(old(reader).source()) == bits::octet_padded(
            crate::block_header_specs::bits(crate::block_header::BlockType::StaticTrees, true) + payload@),
        history::payload(fixed::literal_lengths(), fixed::distance_lengths(),
            payload@, Seq::empty(), after@),
        after@.len() <= old(writer).capacity_spec(),
    ensures final(reader).cache_valid(),
        old(reader).clean_cache() ==> final(reader).clean_cache(),
        final(reader).count() < 8, final(reader).remaining() == 0,
        final(reader).original_input() == old(reader).original_input(),
        final(reader).consumed() == old(reader).consumed() + old(reader).remaining(),
        final(writer).valid(), final(writer).bytes() == after@,
        final(writer).filled_spec() == after@.len(),
        final(writer).pointer_spec() == old(writer).pointer_spec(),
        final(writer).capacity_spec() == old(writer).capacity_spec(),
        final(writer).released() == old(writer).released(),
        final(writer).contents().skip(after@.len() as int)
            == old(writer).contents().skip(after@.len() as int),
{
    let ghost header = crate::block_header_specs::bits(
        crate::block_header::BlockType::StaticTrees, true);
    let ghost padding = Seq::new(((8 - (header + payload@).len() % 8) % 8) as nat, |_: int| false);
    proof {
        writer.storage_len();
        assert(writer.bytes() =~= Seq::<u8>::empty());
        assert(bits::buffered_bits(reader.word(), reader.count()) =~= Seq::<bool>::empty());
        assert(source(reader) =~= header + (payload@ + padding));
        crate::block_start_proofs::emitted(
            crate::block_header::BlockType::StaticTrees, true, payload@ + padding);
    }
    let (last, kind) = reader.read_block_header().unwrap();
    assert(last && kind == 1);
    let ghost loaded = bits::buffered_bits(reader.word(), reader.count());
    let ghost pending = bits::input_bits(reader.source());
    reader.drop_bits(3);
    proof {
        assert(source(reader) =~= (loaded + pending).skip(3));
        assert(source(reader) =~= payload@ + padding);
    }
    decode_payload(reader, writer, payload, Ghost(padding), after);
    proof {
        reader.input_frame();
        assert(padding.len() < 8);
    }
}

}
