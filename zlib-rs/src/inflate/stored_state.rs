use super::{
    state::{Flags, State},
    stored_decode,
    stored_start::StoredOutcome,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg(verus_keep_ghost)]
verus! {
impl State<'_> {
    // RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (block dispatch and stored bytes).
    // Internal frame condition: preserves state outside stored-block control, reader, writer,
    // flags, and table descriptors.
    pub(super) open spec fn same_non_stored_control_context(&self, before: &Self) -> bool {
        &&& self.wbits == before.wbits
        &&& self.wrap == before.wrap
        &&& self.flush == before.flush
        &&& self.window == before.window
        &&& self.ncode == before.ncode
        &&& self.nlen == before.nlen
        &&& self.ndist == before.ndist
        &&& self.have == before.have
        &&& self.next == before.next
        &&& self.total == before.total
        &&& self.offset == before.offset
        &&& self.extra == before.extra
        &&& self.back == before.back
        &&& self.was == before.was
        &&& self.chunksize == before.chunksize
        &&& self.in_available == before.in_available
        &&& self.out_available == before.out_available
        &&& self.gzip_flags == before.gzip_flags
        &&& self.checksum == before.checksum
        &&& self.crc_fold == before.crc_fold
        &&& self.head == before.head
        &&& self.dmax == before.dmax
        &&& self.codes_codes == before.codes_codes
        &&& self.len_codes == before.len_codes
        &&& self.dist_codes == before.dist_codes
        &&& self.lens == before.lens
        &&& self.work == before.work
        &&& self.allocation_start == before.allocation_start
        &&& self.total_allocation_size == before.total_allocation_size
    }

    // RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (block dispatch and stored bytes).
    // Internal frame condition: also preserves parser mode and error state during table work.
    pub(super) open spec fn same_non_stored_table_context(&self, before: &Self) -> bool {
        self.same_non_stored_control_context(before)
            && self.mode == before.mode && self.error_message == before.error_message
    }

    // RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (block dispatch and stored bytes).
    // Internal frame condition: also preserves literal/length and distance table descriptors.
    pub(super) open spec fn same_non_stored_context(&self, before: &Self) -> bool {
        self.same_non_stored_table_context(before)
            && self.len_table == before.len_table && self.dist_table == before.dist_table
    }

    // RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (block dispatch and stored bytes).
    // Internal frame condition: also preserves flags during stored-block I/O.
    pub(super) open spec fn same_non_stored_io(&self, before: &Self) -> bool {
        self.same_non_stored_context(before) && self.flags.0 == before.flags.0
    }
}
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl State<'_> {
    #[cfg_attr(verus_keep_ghost, verus_spec(last =>
        requires old(self).bit_reader.cache_valid(),
        ensures
            last == (old(self).flags.0 & 1 != 0),
            final(self).same_non_stored_io(old(self)),
            final(self).writer == old(self).writer, final(self).length == old(self).length,
            final(self).bit_reader.cache_valid(),
            old(self).bit_reader.clean_cache() ==> final(self).bit_reader.clean_cache(),
            final(self).bit_reader.original_input() == old(self).bit_reader.original_input(),
            final(self).bit_reader.pointer() == old(self).bit_reader.pointer(),
            final(self).bit_reader.remaining() == old(self).bit_reader.remaining(),
            final(self).bit_reader.consumed() == old(self).bit_reader.consumed(),
            final(self).bit_reader.source() == old(self).bit_reader.source(),
            final(self).bit_reader.count() == old(self).bit_reader.count() as int
                - if last { old(self).bit_reader.count() as int % 8 } else { 0int },
            crate::bit_specs::buffered_bits(final(self).bit_reader.word(), final(self).bit_reader.count())
                == crate::bit_specs::buffered_bits(old(self).bit_reader.word(), old(self).bit_reader.count())
                    .skip(if last { old(self).bit_reader.count() as int % 8 } else { 0int }),
            !last ==> final(self).bit_reader == old(self).bit_reader,
    ))]
    pub(super) fn align_last_block(&mut self) -> bool {
        if self.flags.contains(Flags::IS_LAST_BLOCK) {
            self.bit_reader.next_byte_boundary();
            true
        } else {
            #[cfg(verus_keep_ghost)]
            proof! {
                assert(crate::bit_specs::buffered_bits(self.bit_reader.word(), self.bit_reader.count()).skip(0)
                    =~= crate::bit_specs::buffered_bits(self.bit_reader.word(), self.bit_reader.count()));
            }
            false
        }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).bit_reader.cache_valid(),
        ensures
            final(self).same_non_stored_context(old(self)),
            final(self).writer == old(self).writer, final(self).length == old(self).length,
            final(self).flags.0 == match result {
                None => old(self).flags.0,
                Some((last, _)) => if last { old(self).flags.0 | 1 } else { old(self).flags.0 & !1u8 },
            },
            final(self).bit_reader.cache_valid(),
            old(self).bit_reader.clean_cache() ==> final(self).bit_reader.clean_cache(),
            final(self).bit_reader.original_input() == old(self).bit_reader.original_input(),
            final(self).bit_reader.remaining() <= old(self).bit_reader.remaining(),
            old(self).bit_reader.remaining() - final(self).bit_reader.remaining() <= 1,
            final(self).bit_reader.consumed() == old(self).bit_reader.consumed()
                + old(self).bit_reader.remaining() - final(self).bit_reader.remaining(),
            final(self).bit_reader.source() == old(self).bit_reader.source().skip(
                old(self).bit_reader.remaining() as int - final(self).bit_reader.remaining()),
            final(self).bit_reader.count() == old(self).bit_reader.count() as int
                + 8 * (old(self).bit_reader.remaining() as int - final(self).bit_reader.remaining())
                - if result.is_some() { 1int } else { 0int },
            old(self).bit_reader.count() <= 32 ==> final(self).bit_reader.count() <= 32,
            crate::bit_specs::buffered_bits(final(self).bit_reader.word(), final(self).bit_reader.count())
                + crate::bit_specs::input_bits(final(self).bit_reader.source())
                == (crate::bit_specs::buffered_bits(old(self).bit_reader.word(), old(self).bit_reader.count())
                    + crate::bit_specs::input_bits(old(self).bit_reader.source()))
                    .skip(if result.is_some() { 1int } else { 0int }),
            result == crate::block_start_specs::outcome(
                crate::bit_specs::buffered_bits(old(self).bit_reader.word(), old(self).bit_reader.count())
                    + crate::bit_specs::input_bits(old(self).bit_reader.source())),
            final(self).bit_reader.pointer().addr() == old(self).bit_reader.pointer().addr() as int
                + old(self).bit_reader.remaining() - final(self).bit_reader.remaining(),
            match result {
                None => final(self).bit_reader.count() < 3 && final(self).bit_reader.remaining() == 0,
                Some((_, kind)) => final(self).bit_reader.count() >= 2 && kind < 4,
            },
    ))]
    pub(super) fn read_block_header(&mut self) -> Option<(bool, u8)> {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost initial = *self;
        }
        let result = self.bit_reader.read_block_header();
        if let Some((last, _)) = result {
            self.flags.update(Flags::IS_LAST_BLOCK, last);
            self.bit_reader.drop_bits(1);
            #[cfg(verus_keep_ghost)]
            proof! {
                assert(crate::bit_specs::buffered_bits(self.bit_reader.word(), self.bit_reader.count())
                    + crate::bit_specs::input_bits(self.bit_reader.source())
                    =~= (crate::bit_specs::buffered_bits(initial.bit_reader.word(), initial.bit_reader.count())
                        + crate::bit_specs::input_bits(initial.bit_reader.source())).skip(1));
            }
        } else {
            #[cfg(verus_keep_ghost)]
            proof! {
                assert((crate::bit_specs::buffered_bits(initial.bit_reader.word(), initial.bit_reader.count())
                    + crate::bit_specs::input_bits(initial.bit_reader.source())).skip(0)
                    =~= crate::bit_specs::buffered_bits(initial.bit_reader.word(), initial.bit_reader.count())
                        + crate::bit_specs::input_bits(initial.bit_reader.source()));
            }
        }
        result
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).bit_reader.cache_valid(), old(self).bit_reader.count() <= 32,
        ensures
            final(self).same_non_stored_io(old(self)),
            final(self).writer == old(self).writer,
            final(self).bit_reader.cache_valid(),
            old(self).bit_reader.clean_cache() ==> final(self).bit_reader.clean_cache(),
            final(self).bit_reader.original_input() == old(self).bit_reader.original_input(),
            final(self).bit_reader.remaining() <= old(self).bit_reader.remaining(),
            old(self).bit_reader.remaining() - final(self).bit_reader.remaining() <= 4,
            final(self).bit_reader.consumed() == old(self).bit_reader.consumed()
                + old(self).bit_reader.remaining() - final(self).bit_reader.remaining(),
            final(self).bit_reader.source() == old(self).bit_reader.source().skip(
                old(self).bit_reader.remaining() as int - final(self).bit_reader.remaining()),
            result == crate::stored_start_specs::outcome(
                crate::bit_specs::buffered_bits(old(self).bit_reader.word(), old(self).bit_reader.count())
                    + crate::bit_specs::input_bits(old(self).bit_reader.source()),
                old(self).bit_reader.count() as nat % 8),
            final(self).bit_reader.pointer().addr() == old(self).bit_reader.pointer().addr() as int
                + old(self).bit_reader.remaining() - final(self).bit_reader.remaining(),
            !matches!(result, StoredOutcome::Length(_)) ==>
                final(self).bit_reader.count() == old(self).bit_reader.count() as int
                    - old(self).bit_reader.count() as int % 8
                    + 8 * (old(self).bit_reader.remaining() as int - final(self).bit_reader.remaining())
                && final(self).bit_reader.count() % 8 == 0
                && crate::bit_specs::buffered_bits(final(self).bit_reader.word(), final(self).bit_reader.count())
                    + crate::bit_specs::input_bits(final(self).bit_reader.source())
                    == (crate::bit_specs::buffered_bits(old(self).bit_reader.word(), old(self).bit_reader.count())
                        + crate::bit_specs::input_bits(old(self).bit_reader.source()))
                        .skip(old(self).bit_reader.count() as int % 8),
            match result {
                StoredOutcome::NeedInput => final(self).length == old(self).length
                    && final(self).bit_reader.count() < 32 && final(self).bit_reader.remaining() == 0,
                StoredOutcome::InvalidLength => final(self).length == old(self).length
                    && final(self).bit_reader.count() == 32,
                StoredOutcome::Length(length) => final(self).length == length && length <= 65535
                    && final(self).bit_reader.word() == 0 && final(self).bit_reader.count() == 0
                    && final(self).bit_reader.clean_cache()
                    && crate::bit_specs::input_bits(final(self).bit_reader.source())
                        == (crate::bit_specs::buffered_bits(old(self).bit_reader.word(), old(self).bit_reader.count())
                            + crate::bit_specs::input_bits(old(self).bit_reader.source()))
                            .skip(old(self).bit_reader.count() as int % 8 + 32),
            },
    ))]
    pub(super) fn start_stored_block(&mut self) -> StoredOutcome {
        let result = stored_decode::start_block(&mut self.bit_reader);
        if let StoredOutcome::Length(length) = result {
            self.length = length;
        }
        result
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(complete =>
        requires old(self).bit_reader.cache_valid(), old(self).bit_reader.clean_cache(),
            old(self).bit_reader.count() == 0, old(self).writer.valid(),
        ensures
            final(self).same_non_stored_io(old(self)),
            final(self).bit_reader.cache_valid(), final(self).bit_reader.clean_cache(),
            final(self).bit_reader.count() == 0,
            final(self).bit_reader.word() == old(self).bit_reader.word(),
            final(self).bit_reader.original_input() == old(self).bit_reader.original_input(),
            final(self).length <= old(self).length,
            final(self).bit_reader.remaining() <= old(self).bit_reader.remaining(),
            old(self).bit_reader.remaining() - final(self).bit_reader.remaining()
                == old(self).length - final(self).length,
            final(self).bit_reader.consumed() == old(self).bit_reader.consumed()
                + old(self).length - final(self).length,
            final(self).bit_reader.pointer().addr() == old(self).bit_reader.pointer().addr() as int
                + old(self).length - final(self).length,
            final(self).bit_reader.source() == old(self).bit_reader.source().skip(
                old(self).length as int - final(self).length),
            final(self).writer.valid(),
            final(self).writer.pointer_spec() == old(self).writer.pointer_spec(),
            final(self).writer.capacity_spec() == old(self).writer.capacity_spec(),
            final(self).writer.released() == old(self).writer.released(),
            final(self).writer.filled_spec() == old(self).writer.filled_spec()
                + old(self).length - final(self).length,
            final(self).length == old(self).length ==> final(self).writer == old(self).writer,
            final(self).writer.bytes() == old(self).writer.bytes()
                + old(self).bit_reader.source().take(old(self).length as int - final(self).length),
            final(self).writer.contents().skip(final(self).writer.filled_spec() as int)
                == old(self).writer.contents().skip(final(self).writer.filled_spec() as int),
            complete == (final(self).length == 0),
            !complete ==> final(self).writer.filled_spec() == final(self).writer.capacity_spec()
                || final(self).bit_reader.remaining() == 0,
            old(self).length as int - final(self).length == vstd::math::min(old(self).length as int,
                vstd::math::min(old(self).bit_reader.remaining() as int,
                    old(self).writer.capacity_spec() as int - old(self).writer.filled_spec())),
    ))]
    pub(super) fn copy_stored_block(&mut self) -> bool {
        stored_decode::copy_block(&mut self.bit_reader, &mut self.writer, &mut self.length)
    }
}
