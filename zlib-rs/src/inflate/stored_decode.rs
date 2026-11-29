#[cfg(not(verus_keep_ghost))]
use super::{bitreader::BitReader, stored_start::StoredOutcome, writer::Writer};
#[cfg(verus_keep_ghost)]
use crate::{bitreader_owned::BitReader, stored_start::StoredOutcome, writer_owned::Writer};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires old(reader).cache_valid(), old(reader).count() <= 32,
    ensures
        final(reader).cache_valid(),
        old(reader).clean_cache() ==> final(reader).clean_cache(),
        final(reader).original_input() == old(reader).original_input(),
        final(reader).remaining() <= old(reader).remaining(),
        old(reader).remaining() - final(reader).remaining() <= 4,
        final(reader).consumed() == old(reader).consumed()
            + old(reader).remaining() - final(reader).remaining(),
        final(reader).source() == old(reader).source().skip(
            old(reader).remaining() as int - final(reader).remaining() as int),
        result == crate::stored_start_specs::outcome(
            crate::bit_specs::buffered_bits(old(reader).word(), old(reader).count())
                + crate::bit_specs::input_bits(old(reader).source()), old(reader).count() as nat % 8),
        final(reader).pointer().addr() == old(reader).pointer().addr() as int
            + old(reader).remaining() - final(reader).remaining(),
        !matches!(result, StoredOutcome::Length(_)) ==>
            final(reader).count() == old(reader).count() as int - old(reader).count() as int % 8
                + 8 * (old(reader).remaining() as int - final(reader).remaining())
            && final(reader).count() % 8 == 0
            && crate::bit_specs::buffered_bits(final(reader).word(), final(reader).count())
                + crate::bit_specs::input_bits(final(reader).source())
                == (crate::bit_specs::buffered_bits(old(reader).word(), old(reader).count())
                    + crate::bit_specs::input_bits(old(reader).source()))
                    .skip(old(reader).count() as int % 8),
        match result {
            StoredOutcome::NeedInput => final(reader).count() < 32 && final(reader).remaining() == 0,
            StoredOutcome::InvalidLength => final(reader).count() == 32,
            StoredOutcome::Length(length) => length <= 65535
                && final(reader).word() == 0 && final(reader).count() == 0 && final(reader).clean_cache()
                && crate::bit_specs::input_bits(final(reader).source())
                    == (crate::bit_specs::buffered_bits(old(reader).word(), old(reader).count())
                        + crate::bit_specs::input_bits(old(reader).source()))
                        .skip(old(reader).count() as int % 8 + 32),
        },
))]
pub(super) fn start_block(reader: &mut BitReader<'_>) -> StoredOutcome {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost initial = *reader;
        let ghost source = crate::bit_specs::buffered_bits(reader.word(), reader.count())
            + crate::bit_specs::input_bits(reader.source());
    }
    let result = reader.read_stored_length();
    if matches!(result, StoredOutcome::Length(_)) {
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(reader.count() == 32);
            assert(source.skip(initial.count() as int % 8).skip(32)
                =~= crate::bit_specs::input_bits(reader.source()));
            assert(source.skip(initial.count() as int % 8 + 32)
                =~= source.skip(initial.count() as int % 8).skip(32));
        }
        reader.init_bits();
    }
    result
}

#[cfg_attr(verus_keep_ghost, verus_spec(complete =>
    requires old(reader).cache_valid(), old(reader).clean_cache(), old(reader).count() == 0,
        old(writer).valid(),
    ensures
        final(reader).cache_valid(), final(reader).clean_cache(), final(reader).count() == 0,
        final(reader).word() == old(reader).word(),
        final(reader).original_input() == old(reader).original_input(),
        *final(left) <= *old(left),
        old(reader).remaining() - final(reader).remaining() == *old(left) - *final(left),
        final(reader).remaining() <= old(reader).remaining(),
        final(reader).consumed() == old(reader).consumed() + *old(left) - *final(left),
        final(reader).pointer().addr() == old(reader).pointer().addr() as int + *old(left) - *final(left),
        final(reader).source() == old(reader).source().skip(*old(left) as int - *final(left)),
        final(writer).valid(),
        final(writer).pointer_spec() == old(writer).pointer_spec(),
        final(writer).capacity_spec() == old(writer).capacity_spec(),
        final(writer).released() == old(writer).released(),
        final(writer).filled_spec() == old(writer).filled_spec() + *old(left) - *final(left),
        *final(left) == *old(left) ==> *final(writer) == *old(writer),
        final(writer).bytes() == old(writer).bytes() + old(reader).source().take(*old(left) as int - *final(left)),
        final(writer).contents().skip(final(writer).filled_spec() as int)
            == old(writer).contents().skip(final(writer).filled_spec() as int),
        complete == (*final(left) == 0),
        !complete ==> final(writer).filled_spec() == final(writer).capacity_spec()
            || final(reader).remaining() == 0,
        *old(left) as int - *final(left) == vstd::math::min(*old(left) as int,
            vstd::math::min(old(reader).remaining() as int,
                old(writer).capacity_spec() as int - old(writer).filled_spec())),
))]
pub(super) fn copy_block(
    reader: &mut BitReader<'_>,
    writer: &mut Writer<'_>,
    left: &mut usize,
) -> bool {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost initial_reader = *reader;
        let ghost initial_writer = *writer;
        let ghost initial_left = *left;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        reader.input_frame();
        writer.storage_len();
    }
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant
            initial_reader == *old(reader), initial_writer == *old(writer), initial_left == *old(left),
            reader.cache_valid(), reader.clean_cache(), reader.count() == 0,
            reader.word() == initial_reader.word(),
            initial_reader.source().len() == initial_reader.remaining(),
            reader.original_input() == initial_reader.original_input(),
            *left <= initial_left,
            reader.remaining() <= initial_reader.remaining(),
            initial_reader.remaining() - reader.remaining() == initial_left - *left,
            reader.consumed() == initial_reader.consumed() + initial_left - *left,
            reader.pointer().addr() == initial_reader.pointer().addr() as int + initial_left - *left,
            reader.source() == initial_reader.source().skip(initial_left as int - *left),
            writer.valid(),
            writer.filled_spec() <= writer.capacity_spec(),
            writer.contents().len() == writer.capacity_spec(),
            initial_writer.contents().len() == initial_writer.capacity_spec(),
            initial_writer.bytes().len() == initial_writer.filled_spec(),
            initial_writer.filled_spec() <= initial_writer.capacity_spec(),
            writer.pointer_spec() == initial_writer.pointer_spec(),
            writer.capacity_spec() == initial_writer.capacity_spec(),
            writer.released() == initial_writer.released(),
            writer.filled_spec() == initial_writer.filled_spec() + initial_left - *left,
            *left == initial_left ==> *writer == initial_writer,
            writer.bytes() == initial_writer.bytes() + initial_reader.source().take(initial_left as int - *left),
            writer.contents().skip(writer.filled_spec() as int)
                == initial_writer.contents().skip(writer.filled_spec() as int),
        decreases *left,
    ))]
    while *left > 0 {
        if writer.remaining() == 0 || reader.bytes_remaining() == 0 {
            return false;
        }
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost before_writer = *writer;
            let ghost before_reader = *reader;
        }
        let (copied, next_length) = writer.copy_stored(reader.as_slice(), *left);
        reader.advance(copied);
        *left = next_length;
        #[cfg(verus_keep_ghost)]
        proof! {
            writer.storage_len();
            assert(before_reader.source().len() == before_reader.remaining());
            assert(copied <= before_reader.remaining());
            assert(reader.source() == before_reader.source().skip(copied as int));
            assert(writer.bytes() == before_writer.bytes() + before_reader.source().take(copied as int));
            assert(reader.source() =~= initial_reader.source().skip(initial_left as int - *left));
            assert(writer.bytes() =~= initial_writer.bytes()
                + initial_reader.source().take(initial_left as int - *left));
            assert(before_writer.contents().skip(writer.filled_spec() as int)
                =~= before_writer.contents().skip(before_writer.filled_spec() as int).skip(copied as int));
            assert(initial_writer.contents().skip(writer.filled_spec() as int)
                =~= initial_writer.contents().skip(before_writer.filled_spec() as int).skip(copied as int));
            assert(writer.contents().skip(writer.filled_spec() as int)
                =~= initial_writer.contents().skip(writer.filled_spec() as int));
        }
    }
    true
}
