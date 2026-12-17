use super::{state::Flags, type_dispatch::TypeStep, wrapper_word::LengthOutcome, Mode, State};
use crate::{InflateFlush, ReturnCode};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg(verus_keep_ghost)]
verus! {
impl State<'_> {
    // RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (block dispatch and stored blocks).
    // Internal frame condition: control changes preserve the payload reader, writer, length, flags,
    // and tables.
    pub(super) open spec fn same_control_payload(&self, before: &Self) -> bool {
        self.same_non_stored_control_context(before)
            && self.flags.0 == before.flags.0 && self.length == before.length
            && self.bit_reader == before.bit_reader && self.writer == before.writer
            && self.len_table == before.len_table && self.dist_table == before.dist_table
    }
}
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl State<'_> {
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).bit_reader.valid(), 16 <= old(self).bit_reader.count(),
        ensures final(self).same_control_payload(&State {
                bit_reader: final(self).bit_reader, wbits: final(self).wbits,
                dmax: final(self).dmax, gzip_flags: final(self).gzip_flags,
                checksum: final(self).checksum, ..*old(self)
            }),
            final(self).mode == old(self).mode, final(self).error_message == old(self).error_message,
            final(self).bit_reader.valid(),
            final(self).bit_reader.source() == old(self).bit_reader.source(),
            final(self).bit_reader.remaining() == old(self).bit_reader.remaining(),
            final(self).bit_reader.consumed() == old(self).bit_reader.consumed(),
            final(self).bit_reader.original_input() == old(self).bit_reader.original_input(),
            final(self).bit_reader.pointer() == old(self).bit_reader.pointer(),
            old(self).bit_reader.cache_valid() ==> final(self).bit_reader.cache_valid(),
            old(self).bit_reader.clean_cache() ==> final(self).bit_reader.clean_cache(),
            old(self).bit_reader.count() <= 32 ==> final(self).bit_reader.count() <= 32,
            final(self).wbits == crate::zlib_header_specs::window(
                old(self).bit_reader.word(), old(self).wbits, old(self).wrap & 1 != 0),
            match crate::zlib_header_specs::decode(
                old(self).bit_reader.word(), old(self).wbits, old(self).wrap & 1 != 0) {
                Ok((length, dictionary)) => result == Ok(dictionary)
                    && final(self).bit_reader.word() == 0 && final(self).bit_reader.count() == 0
                    && final(self).dmax == (1usize << length)
                    && final(self).gzip_flags == 0 && final(self).checksum == 1,
                Err(message) => result == Err(message)
                    && final(self).bit_reader.word() == old(self).bit_reader.word()
                        >> (crate::zlib_header_specs::consumed(
                            old(self).bit_reader.word(), old(self).wrap & 1 != 0) as u8)
                    && final(self).bit_reader.count() == old(self).bit_reader.count() as int
                        - crate::zlib_header_specs::consumed(
                            old(self).bit_reader.word(), old(self).wrap & 1 != 0)
                    && final(self).dmax == old(self).dmax
                    && final(self).gzip_flags == old(self).gzip_flags
                    && final(self).checksum == old(self).checksum,
            },
            crate::bit_specs::buffered_bits(final(self).bit_reader.word(), final(self).bit_reader.count())
                + crate::bit_specs::input_bits(final(self).bit_reader.source())
                == (crate::bit_specs::buffered_bits(old(self).bit_reader.word(), old(self).bit_reader.count())
                    + crate::bit_specs::input_bits(old(self).bit_reader.source())).skip(
                        if result.is_ok() { old(self).bit_reader.count() as int }
                        else { crate::zlib_header_specs::consumed(
                            old(self).bit_reader.word(), old(self).wrap & 1 != 0) as int }),
    ))]
    pub(super) fn start_zlib_header(&mut self) -> Result<bool, &'static str> {
        self.bit_reader.start_zlib_header(
            &mut self.wbits,
            &mut self.dmax,
            &mut self.gzip_flags,
            &mut self.checksum,
            ((self.wrap & 1) != 0, crate::ADLER32_INITIAL_VALUE as _),
        )
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).bit_reader.cache_valid(),
        ensures final(self).same_control_payload(&State {
                bit_reader: final(self).bit_reader, checksum: final(self).checksum, ..*old(self)
            }),
            final(self).mode == old(self).mode, final(self).error_message == old(self).error_message,
            final(self).bit_reader.cache_valid(), final(self).bit_reader.count() < 32,
            final(self).bit_reader.original_input() == old(self).bit_reader.original_input(),
            old(self).bit_reader.clean_cache() ==> final(self).bit_reader.clean_cache(),
            final(self).bit_reader.remaining() <= old(self).bit_reader.remaining(),
            old(self).bit_reader.remaining() - final(self).bit_reader.remaining() <= 4,
            old(self).bit_reader.remaining() - final(self).bit_reader.remaining()
                == if old(self).bit_reader.remaining()
                    < crate::bit_specs::needed_bytes(old(self).bit_reader.count(), 32) {
                    old(self).bit_reader.remaining()
                } else { crate::bit_specs::needed_bytes(old(self).bit_reader.count(), 32) },
            final(self).bit_reader.consumed() == old(self).bit_reader.consumed()
                + old(self).bit_reader.remaining() - final(self).bit_reader.remaining(),
            final(self).bit_reader.source() == old(self).bit_reader.source().skip(
                old(self).bit_reader.remaining() as int - final(self).bit_reader.remaining() as int),
            result == (old(self).bit_reader.count() as int + 8 * old(self).bit_reader.remaining() >= 32),
            if result {
                final(self).bit_reader.word() == 0 && final(self).bit_reader.count() == 0
                    && Some(final(self).checksum) == crate::wrapper_word_specs::identifier(
                        crate::bit_specs::buffered_bits(old(self).bit_reader.word(), old(self).bit_reader.count())
                            + crate::bit_specs::input_bits(old(self).bit_reader.source()))
                    && (old(self).bit_reader.count() <= 32 && old(self).bit_reader.count() % 8 == 0 ==>
                        old(self).bit_reader.count() as int + 8 * (old(self).bit_reader.remaining() as int
                            - final(self).bit_reader.remaining() as int) == 32)
                    && (crate::bit_specs::buffered_bits(old(self).bit_reader.word(), old(self).bit_reader.count())
                        + crate::bit_specs::input_bits(old(self).bit_reader.source())).skip(
                            old(self).bit_reader.count() as int + 8 * (old(self).bit_reader.remaining() as int
                                - final(self).bit_reader.remaining() as int))
                        == crate::bit_specs::input_bits(final(self).bit_reader.source())
            } else {
                final(self).bit_reader.remaining() == 0 && final(self).checksum == old(self).checksum
                    && final(self).bit_reader.count() == old(self).bit_reader.count() as int
                        + 8 * old(self).bit_reader.remaining()
                    && crate::bit_specs::buffered_bits(final(self).bit_reader.word(), final(self).bit_reader.count())
                        == crate::bit_specs::buffered_bits(old(self).bit_reader.word(), old(self).bit_reader.count())
                            + crate::bit_specs::input_bits(old(self).bit_reader.source())
            },
    ))]
    pub(super) fn read_zlib_identifier(&mut self) -> bool {
        self.bit_reader.read_zlib_identifier(&mut self.checksum)
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == (old(self).flags.0 & 2 != 0),
            final(self).same_control_payload(&State { checksum: final(self).checksum, ..*old(self) }),
            final(self).mode == old(self).mode, final(self).error_message == old(self).error_message,
            final(self).checksum == if result { 1u32 } else { old(self).checksum },
    ))]
    pub(super) fn resume_dictionary(&mut self) -> bool {
        if !self.flags.contains(Flags::HAVE_DICT) {
            return false;
        }
        self.checksum = crate::ADLER32_INITIAL_VALUE as _;
        true
    }

    /// Stored in the `z_stream.data_type` field.
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.bit_reader.count() < 64,
        ensures result == self.bit_reader.count() as i32
            | (if self.flags.0 & 1 != 0 { 64i32 } else { 0i32 })
            | (match self.mode {
                Mode::Type => 128i32,
                Mode::Len_ | Mode::CopyBlock => 256i32,
                _ => 0i32,
            }),
    ))]
    pub(super) fn decoding_state(&self) -> i32 {
        let bit_reader_bits = self.bit_reader.bits_in_buffer() as i32;
        debug_assert!(bit_reader_bits < 64);
        let last = if self.flags.contains(Flags::IS_LAST_BLOCK) {
            64
        } else {
            0
        };
        let mode = match self.mode {
            Mode::Type => 128,
            Mode::Len_ | Mode::CopyBlock => 256,
            _ => 0,
        };
        bit_reader_bits | last | mode
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).writer.valid(), written <= old(self).writer.filled_spec(),
            old(self).window.valid(), old(self).window.ring_valid(), old(self).window.storage_initialized(),
        ensures final(self).same_control_payload(&State { window: final(self).window, ..*old(self) }),
            final(self).mode == old(self).mode, final(self).error_message == old(self).error_message,
            final(self).window.valid(), final(self).window.ring_valid(), final(self).window.storage_initialized(),
            final(self).window.capacity_spec() == old(self).window.capacity_spec(),
            final(self).window.size_spec() == old(self).window.size_spec(),
            final(self).window.pointer_spec() == old(self).window.pointer_spec(),
            final(self).window.released() == old(self).window.released(),
            final(self).window.owns_storage() == old(self).window.owns_storage(),
            final(self).window.have_spec() == if written >= old(self).window.size_spec() - old(self).window.have_spec() {
                old(self).window.size_spec()
            } else { (old(self).window.have_spec() + written) as usize },
            final(self).window.next_spec() as int == if written >= old(self).window.size_spec() { 0 }
                else { (old(self).window.next_spec() as int + written) % old(self).window.size_spec() as int },
            final(self).window.history() == (old(self).window.history() + old(self).writer.bytes().take(written as int))
                .skip(old(self).window.have_spec() as int + written as int - final(self).window.have_spec()),
            final(self).window.contents().skip(final(self).window.size_spec() as int)
                == old(self).window.contents().skip(old(self).window.size_spec() as int),
    ))]
    pub(super) fn append_output_history(&mut self, written: usize) {
        self.window
            .append_without_checksum(&self.writer.filled()[..written]);
    }

    #[cfg(any(not(verus_keep_ghost), target_arch = "x86"))]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).writer.valid(), written <= old(self).writer.filled_spec(),
            old(self).window.valid(), old(self).window.ring_valid(), old(self).window.storage_initialized(),
        ensures final(self).same_control_payload(&State {
                window: final(self).window, checksum: final(self).checksum, ..*old(self)
            }),
            final(self).mode == old(self).mode, final(self).error_message == old(self).error_message,
            final(self).window.valid(), final(self).window.ring_valid(), final(self).window.storage_initialized(),
            final(self).window.capacity_spec() == old(self).window.capacity_spec(),
            final(self).window.size_spec() == old(self).window.size_spec(),
            final(self).window.pointer_spec() == old(self).window.pointer_spec(),
            final(self).window.released() == old(self).window.released(),
            final(self).window.owns_storage() == old(self).window.owns_storage(),
            final(self).window.have_spec() == if written >= old(self).window.size_spec() - old(self).window.have_spec() {
                old(self).window.size_spec()
            } else { (old(self).window.have_spec() + written) as usize },
            final(self).window.next_spec() as int == if written >= old(self).window.size_spec() { 0 }
                else { (old(self).window.next_spec() as int + written) % old(self).window.size_spec() as int },
            final(self).window.history() == (old(self).window.history() + old(self).writer.bytes().take(written as int))
                .skip(old(self).window.have_spec() as int + written as int - final(self).window.have_spec()),
            final(self).window.contents().skip(final(self).window.size_spec() as int)
                == old(self).window.contents().skip(old(self).window.size_spec() as int),
            final(self).checksum as int ==
                crate::specs::scalar_update(old(self).checksum, old(self).writer.bytes().take(written as int)),
    ))]
    pub(super) fn append_output_history_adler(&mut self, written: usize) {
        self.window
            .append_with_adler(&self.writer.filled()[..written], &mut self.checksum);
    }

    #[cfg(any(not(verus_keep_ghost), target_arch = "x86"))]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).writer.valid(), written <= old(self).writer.filled_spec(),
            old(self).window.valid(), old(self).window.ring_valid(), old(self).window.storage_initialized(),
            old(self).gzip_flags == 0,
        ensures final(self).same_control_payload(&State {
                window: final(self).window, checksum: final(self).checksum, ..*old(self)
            }),
            final(self).mode == old(self).mode, final(self).error_message == old(self).error_message,
            *final(adler) == final(self).checksum as crate::c_api::z_checksum,
            final(self).window.valid(), final(self).window.ring_valid(), final(self).window.storage_initialized(),
            final(self).window.capacity_spec() == old(self).window.capacity_spec(),
            final(self).window.size_spec() == old(self).window.size_spec(),
            final(self).window.pointer_spec() == old(self).window.pointer_spec(),
            final(self).window.released() == old(self).window.released(),
            final(self).window.owns_storage() == old(self).window.owns_storage(),
            {
                let update = old(self).window.size_spec() != 0 || written != 0
                    && !matches!(old(self).mode, Mode::Bad | Mode::Mem | Mode::Sync)
                    && (!matches!(old(self).mode, Mode::Check | Mode::Length | Mode::Bad | Mode::Mem | Mode::Sync)
                        || !matches!(old(self).flush, InflateFlush::Finish));
                &&& final(self).checksum as int == if update && old(self).wrap & 4 != 0 {
                    crate::specs::scalar_update(old(self).checksum, old(self).writer.bytes().take(written as int))
                } else { old(self).checksum as int }
                &&& if update {
                    final(self).window.have_spec() == if written >= old(self).window.size_spec() - old(self).window.have_spec() {
                        old(self).window.size_spec()
                    } else { (old(self).window.have_spec() + written) as usize }
                    && final(self).window.next_spec() as int == if written >= old(self).window.size_spec() { 0 }
                        else { (old(self).window.next_spec() as int + written) % old(self).window.size_spec() as int }
                    && final(self).window.history() ==
                        (old(self).window.history() + old(self).writer.bytes().take(written as int))
                            .skip(old(self).window.have_spec() as int + written as int - final(self).window.have_spec())
                    && final(self).window.contents().skip(final(self).window.size_spec() as int)
                        == old(self).window.contents().skip(old(self).window.size_spec() as int)
                } else { final(self).window == old(self).window }
            },
    ))]
    pub(super) fn finish_adler_history(
        &mut self,
        written: usize,
        adler: &mut crate::c_api::z_checksum,
    ) {
        #[cfg(verus_keep_ghost)]
        proof! { self.window.history_frame(); }
        if super::stream_accounting::window_update_required(
            self.window.size(),
            self.mode,
            self.flush,
            written,
        ) {
            if self.wrap & 4 != 0 {
                self.append_output_history_adler(written);
            } else {
                self.append_output_history(written);
            }
        }
        *adler = self.checksum as crate::c_api::z_checksum;
    }

    #[allow(clippy::too_many_arguments)]
    #[cfg(any(not(verus_keep_ghost), target_arch = "x86"))]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).bit_reader.valid(), old(self).writer.valid(),
            old(next_in).addr() as nat + old(self).bit_reader.consumed()
                == old(self).bit_reader.pointer().addr(),
            old(self).bit_reader.remaining() <= u32::MAX,
            old(self).writer.capacity_spec() <= u32::MAX,
            old(self).writer.capacity_spec() - old(self).writer.filled_spec()
                <= old(self).out_available <= old(self).writer.capacity_spec(),
            old(self).window.valid(), old(self).window.ring_valid(), old(self).window.storage_initialized(),
            old(self).gzip_flags == 0,
        ensures final(self).same_control_payload(&State {
                total: final(self).total, window: final(self).window,
                checksum: final(self).checksum, ..*old(self)
            }),
            final(self).mode == old(self).mode, final(self).error_message == old(self).error_message,
            result.0 == old(self).bit_reader.consumed(),
            result.1 == old(self).writer.filled_spec()
                - (old(self).writer.capacity_spec() - old(self).out_available),
            result.1 <= old(self).writer.filled_spec(),
            *final(total_in) as nat == (*old(total_in) as nat + result.0 as nat)
                % (core::ffi::c_ulong::MAX as nat + 1),
            final(self).total as nat == (old(self).total as nat + result.1 as nat) % (usize::MAX as nat + 1),
            *final(total_out) as nat == final(self).total as nat % (core::ffi::c_ulong::MAX as nat + 1),
            *final(avail_in) == old(self).bit_reader.remaining(),
            *final(next_in) == old(self).bit_reader.pointer() as *mut u8,
            *final(avail_out) == old(self).writer.capacity_spec() - old(self).writer.filled_spec(),
            final(next_out)@.provenance == old(self).writer.pointer_spec()@.provenance,
            final(next_out).addr() == old(self).writer.pointer_spec().addr() + old(self).writer.filled_spec(),
            forall|base: nat|
                #[trigger] super::output_count::accounts(base, old(self).total,
                    (old(self).writer.capacity_spec() - old(self).out_available) as nat) ==>
                    super::output_count::accounts(base, final(self).total, old(self).writer.filled_spec() as nat),
            *final(adler) == final(self).checksum as crate::c_api::z_checksum,
            final(self).window.valid(), final(self).window.ring_valid(), final(self).window.storage_initialized(),
            final(self).window.capacity_spec() == old(self).window.capacity_spec(),
            final(self).window.size_spec() == old(self).window.size_spec(),
            final(self).window.pointer_spec() == old(self).window.pointer_spec(),
            final(self).window.released() == old(self).window.released(),
            final(self).window.owns_storage() == old(self).window.owns_storage(),
            {
                let update = old(self).window.size_spec() != 0 || result.1 != 0
                    && !matches!(old(self).mode, Mode::Bad | Mode::Mem | Mode::Sync)
                    && (!matches!(old(self).mode, Mode::Check | Mode::Length | Mode::Bad | Mode::Mem | Mode::Sync)
                        || !matches!(old(self).flush, InflateFlush::Finish));
                &&& final(self).checksum as int == if update && old(self).wrap & 4 != 0 {
                    crate::specs::scalar_update(old(self).checksum, old(self).writer.bytes().take(result.1 as int))
                } else { old(self).checksum as int }
                &&& if update {
                    final(self).window.have_spec() == if result.1 >= old(self).window.size_spec() - old(self).window.have_spec() {
                        old(self).window.size_spec()
                    } else { (old(self).window.have_spec() + result.1) as usize }
                    && final(self).window.next_spec() as int == if result.1 >= old(self).window.size_spec() { 0 }
                        else { (old(self).window.next_spec() as int + result.1) % old(self).window.size_spec() as int }
                    && final(self).window.history() ==
                        (old(self).window.history() + old(self).writer.bytes().take(result.1 as int))
                            .skip(old(self).window.have_spec() as int + result.1 as int - final(self).window.have_spec())
                    && final(self).window.contents().skip(final(self).window.size_spec() as int)
                        == old(self).window.contents().skip(old(self).window.size_spec() as int)
                } else { final(self).window == old(self).window }
            },
    ))]
    pub(super) fn settle_adler_output(
        &mut self,
        next_in: &mut *mut u8,
        avail_in: &mut u32,
        total_in: &mut core::ffi::c_ulong,
        next_out: &mut *mut u8,
        avail_out: &mut u32,
        total_out: &mut core::ffi::c_ulong,
        adler: &mut crate::c_api::z_checksum,
    ) -> (usize, usize) {
        let counts = super::stream_accounting::settle(
            &self.bit_reader,
            &mut self.writer,
            self.out_available,
            &mut self.total,
            next_in,
            avail_in,
            total_in,
            next_out,
            avail_out,
            total_out,
        );
        self.finish_adler_history(counts.1, adler);
        counts
    }

    #[cfg(any(not(verus_keep_ghost), target_arch = "x86"))]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).writer.valid(), old(self).bit_reader.valid(),
            32 <= old(self).bit_reader.count(), old(self).gzip_flags == 0,
        ensures final(self).same_control_payload(&State {
                bit_reader: final(self).bit_reader, checksum: final(self).checksum,
                total: final(self).total, out_available: final(self).out_available, ..*old(self)
            }),
            final(self).mode == old(self).mode, final(self).error_message == old(self).error_message,
            final(self).total as nat ==
                (old(self).total as nat + old(self).writer.filled_spec() as nat) % (usize::MAX as nat + 1),
            final(self).out_available == old(self).writer.capacity_spec() - old(self).writer.filled_spec(),
            final(self).checksum as int == if old(self).wrap & 4 != 0 {
                crate::specs::scalar_update(old(self).checksum, old(self).writer.bytes())
            } else { old(self).checksum as int },
            result == (old(self).wrap & 4 == 0 ||
                crate::wrapper_word_specs::checksum_word(old(self).bit_reader.word(), 0) == final(self).checksum),
            final(self).bit_reader.valid(),
            final(self).bit_reader.pointer() == old(self).bit_reader.pointer(),
            final(self).bit_reader.original_input() == old(self).bit_reader.original_input(),
            final(self).bit_reader.remaining() == old(self).bit_reader.remaining(),
            final(self).bit_reader.consumed() == old(self).bit_reader.consumed(),
            final(self).bit_reader.source() == old(self).bit_reader.source(),
            old(self).bit_reader.cache_valid() ==> final(self).bit_reader.cache_valid(),
            old(self).bit_reader.clean_cache() ==> final(self).bit_reader.clean_cache(),
            if result {
                final(self).bit_reader.word() == 0 && final(self).bit_reader.count() == 0
                    && final(self).bit_reader.cache_valid() && final(self).bit_reader.clean_cache()
            } else { final(self).bit_reader == old(self).bit_reader },
    ))]
    pub(super) fn finish_adler_checksum(&mut self) -> bool {
        #[cfg(verus_keep_ghost)]
        proof! { self.writer.storage_len(); }
        let (total, remaining) =
            super::output_count::checkpoint(self.total, self.writer.capacity(), self.writer.len());
        self.total = total;
        if self.wrap & 4 != 0 {
            self.update_adler_checksum_from_output();
        }
        let given_checksum =
            super::wrapper_word::checksum_word(self.bit_reader.hold(), self.gzip_flags);
        self.out_available = remaining;
        if self.wrap & 4 != 0 && given_checksum != self.checksum {
            return false;
        }
        self.bit_reader.init_bits();
        true
    }

    #[cfg(any(not(verus_keep_ghost), target_arch = "x86"))]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).writer.valid(), old(self).bit_reader.cache_valid(), old(self).gzip_flags == 0,
        ensures final(self).same_control_payload(&State {
                bit_reader: final(self).bit_reader, checksum: final(self).checksum,
                total: final(self).total, out_available: final(self).out_available, ..*old(self)
            }),
            final(self).bit_reader.pointer().addr() == old(self).bit_reader.pointer().addr() as int
                + old(self).bit_reader.remaining() - final(self).bit_reader.remaining(),
            final(self).mode == old(self).mode, final(self).error_message == old(self).error_message,
            final(self).bit_reader.cache_valid(),
            old(self).bit_reader.clean_cache() ==> final(self).bit_reader.clean_cache(),
            final(self).bit_reader.original_input() == old(self).bit_reader.original_input(),
            final(self).bit_reader.remaining() <= old(self).bit_reader.remaining(),
            old(self).bit_reader.remaining() - final(self).bit_reader.remaining() <= 4,
            old(self).bit_reader.remaining() - final(self).bit_reader.remaining()
                == if old(self).bit_reader.remaining()
                    < crate::bit_specs::needed_bytes(old(self).bit_reader.count(), 32) {
                    old(self).bit_reader.remaining()
                } else { crate::bit_specs::needed_bytes(old(self).bit_reader.count(), 32) },
            final(self).bit_reader.consumed() == old(self).bit_reader.consumed()
                + old(self).bit_reader.remaining() - final(self).bit_reader.remaining(),
            final(self).bit_reader.source() == old(self).bit_reader.source().skip(
                old(self).bit_reader.remaining() as int - final(self).bit_reader.remaining() as int),
            result.is_some() == (old(self).bit_reader.count() as int
                + 8 * old(self).bit_reader.remaining() >= 32),
            if result.is_some() {
                final(self).total as nat ==
                    (old(self).total as nat + old(self).writer.filled_spec() as nat) % (usize::MAX as nat + 1)
                    && final(self).out_available == old(self).writer.capacity_spec() - old(self).writer.filled_spec()
                    && final(self).checksum as int == if old(self).wrap & 4 != 0 {
                        crate::specs::scalar_update(old(self).checksum, old(self).writer.bytes())
                    } else { old(self).checksum as int }
                    && result == Some(old(self).wrap & 4 == 0 ||
                        crate::wrapper_word_specs::identifier(
                            crate::bit_specs::buffered_bits(old(self).bit_reader.word(), old(self).bit_reader.count())
                                + crate::bit_specs::input_bits(old(self).bit_reader.source()))
                            == Some(final(self).checksum))
                    && (old(self).bit_reader.count() <= 32 && old(self).bit_reader.count() % 8 == 0 ==>
                        old(self).bit_reader.count() as int + 8 * (old(self).bit_reader.remaining() as int
                            - final(self).bit_reader.remaining() as int) == 32)
            } else {
                final(self).total == old(self).total && final(self).out_available == old(self).out_available
                    && final(self).checksum == old(self).checksum
                    && final(self).bit_reader.remaining() == 0 && final(self).bit_reader.count() < 32
            },
            if result == Some(true) {
                final(self).bit_reader.word() == 0 && final(self).bit_reader.count() == 0
                    && final(self).bit_reader.clean_cache()
            } else {
                final(self).bit_reader.count() == old(self).bit_reader.count() as int
                    + 8 * (old(self).bit_reader.remaining() as int - final(self).bit_reader.remaining() as int)
                    && crate::bit_specs::buffered_bits(final(self).bit_reader.word(), final(self).bit_reader.count())
                        == crate::bit_specs::buffered_bits(old(self).bit_reader.word(), old(self).bit_reader.count())
                            + crate::bit_specs::input_bits(old(self).bit_reader.source()).take(
                                8 * (old(self).bit_reader.remaining() as int - final(self).bit_reader.remaining() as int))
            },
    ))]
    pub(super) fn read_adler_checksum(&mut self) -> Option<bool> {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost input = self.bit_reader.source();
            let ghost remaining = self.bit_reader.remaining();
            let ghost source = crate::bit_specs::buffered_bits(self.bit_reader.word(), self.bit_reader.count())
                + crate::bit_specs::input_bits(input);
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            self.bit_reader.input_frame();
            crate::bit_proofs::needed_bytes_bounds(self.bit_reader.count(), 32);
            assert(self.bit_reader.count() as int
                + 8 * crate::bit_specs::needed_bytes(self.bit_reader.count(), 32) <= 64);
        }
        if self.bit_reader.need_bits(32).is_err() {
            return None;
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            crate::bit_proofs::input_suffix(input, remaining as int - self.bit_reader.remaining() as int);
            assert(crate::bit_specs::buffered_bits(self.bit_reader.word(), self.bit_reader.count())
                + crate::bit_specs::input_bits(self.bit_reader.source()) =~= source);
            crate::bit_proofs::numeric_field(self.bit_reader.word(), self.bit_reader.count(), 32,
                source, crate::bit_specs::input_bits(self.bit_reader.source()));
            let word = self.bit_reader.word();
            assert((word & (((1u64 << 32u8) - 1) as u64)) == word as u32 as u64) by (bit_vector);
            assert(Some(crate::wrapper_word_specs::checksum_word(word, 0))
                == crate::wrapper_word_specs::identifier(source));
        }
        Some(self.finish_adler_checksum())
    }

    #[cfg(any(not(verus_keep_ghost), target_arch = "x86"))]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).writer.valid(), old(self).bit_reader.cache_valid(), old(self).gzip_flags == 0,
        ensures final(self).same_control_payload(&State {
                bit_reader: final(self).bit_reader, checksum: final(self).checksum,
                total: final(self).total, out_available: final(self).out_available, ..*old(self)
            }),
            final(self).bit_reader.pointer().addr() == old(self).bit_reader.pointer().addr() as int
                + old(self).bit_reader.remaining() - final(self).bit_reader.remaining(),
            final(self).bit_reader.cache_valid(),
            old(self).bit_reader.clean_cache() ==> final(self).bit_reader.clean_cache(),
            final(self).bit_reader.original_input() == old(self).bit_reader.original_input(),
            final(self).bit_reader.remaining() <= old(self).bit_reader.remaining(),
            old(self).bit_reader.remaining() - final(self).bit_reader.remaining() <= 4,
            old(self).bit_reader.remaining() - final(self).bit_reader.remaining()
                == if old(self).bit_reader.remaining()
                    < crate::bit_specs::needed_bytes(old(self).bit_reader.count(), 32) {
                    old(self).bit_reader.remaining()
                } else { crate::bit_specs::needed_bytes(old(self).bit_reader.count(), 32) },
            final(self).bit_reader.consumed() == old(self).bit_reader.consumed()
                + old(self).bit_reader.remaining() - final(self).bit_reader.remaining(),
            final(self).bit_reader.source() == old(self).bit_reader.source().skip(
                old(self).bit_reader.remaining() as int - final(self).bit_reader.remaining() as int),
            {
                let ready = old(self).bit_reader.count() as int + 8 * old(self).bit_reader.remaining() >= 32;
                let checksum = if old(self).wrap & 4 != 0 {
                    crate::specs::scalar_update(old(self).checksum, old(self).writer.bytes())
                } else { old(self).checksum as int };
                let identifier = crate::wrapper_word_specs::identifier(
                    crate::bit_specs::buffered_bits(old(self).bit_reader.word(), old(self).bit_reader.count())
                        + crate::bit_specs::input_bits(old(self).bit_reader.source()));
                &&& result == if !ready { ReturnCode::Ok }
                    else if old(self).wrap & 4 == 0 || identifier == Some(checksum as u32) { ReturnCode::StreamEnd }
                    else { ReturnCode::DataError }
                &&& if ready {
                    final(self).total as nat ==
                        (old(self).total as nat + old(self).writer.filled_spec() as nat) % (usize::MAX as nat + 1)
                        && final(self).out_available == old(self).writer.capacity_spec() - old(self).writer.filled_spec()
                        && final(self).checksum as int == checksum
                } else {
                    final(self).total == old(self).total && final(self).out_available == old(self).out_available
                        && final(self).checksum == old(self).checksum
                        && final(self).bit_reader.remaining() == 0 && final(self).bit_reader.count() < 32
                }
            },
            final(self).mode == match result {
                ReturnCode::Ok => Mode::Check,
                ReturnCode::StreamEnd => Mode::Done,
                _ => Mode::Bad,
            },
            final(self).error_message == if result == ReturnCode::DataError {
                Some("incorrect data check\0")
            } else { old(self).error_message },
            if result == ReturnCode::StreamEnd {
                final(self).bit_reader.word() == 0 && final(self).bit_reader.count() == 0
                    && final(self).bit_reader.clean_cache()
            } else {
                final(self).bit_reader.count() == old(self).bit_reader.count() as int
                    + 8 * (old(self).bit_reader.remaining() as int - final(self).bit_reader.remaining() as int)
                    && crate::bit_specs::buffered_bits(final(self).bit_reader.word(), final(self).bit_reader.count())
                        == crate::bit_specs::buffered_bits(old(self).bit_reader.word(), old(self).bit_reader.count())
                            + crate::bit_specs::input_bits(old(self).bit_reader.source()).take(
                                8 * (old(self).bit_reader.remaining() as int - final(self).bit_reader.remaining() as int))
            },
    ))]
    pub(super) fn finish_zlib_trailer(&mut self) -> ReturnCode {
        match self.read_adler_checksum() {
            None => self.publish_dispatch(Mode::Check, ReturnCode::Ok),
            Some(false) => {
                let result = self.bad("incorrect data check\0");
                self.publish_dispatch(Mode::Bad, result)
            }
            Some(true) => self.finish_stream_length(),
        }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == (!cfg!(feature = "__internal-fuzz-disable-checksum") && self.wrap != 0),
    ))]
    pub(super) fn checksum_required(&self) -> bool {
        !cfg!(feature = "__internal-fuzz-disable-checksum") && self.wrap != 0
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).bit_reader.cache_valid(),
        ensures final(self).same_control_payload(old(self)),
            final(self).error_message == old(self).error_message,
            if step == TypeStep::Next(Mode::Check) && old(self).wrap == 0 {
                result == TypeStep::Return(ReturnCode::StreamEnd) && final(self).mode == Mode::Done
            } else { result == step && *final(self) == *old(self) },
    ))]
    pub(super) fn finish_stored_control(&mut self, step: TypeStep) -> TypeStep {
        match step {
            TypeStep::Next(Mode::Check) if self.wrap == 0 => {
                TypeStep::Return(self.finish_stream_length())
            }
            other => other,
        }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == match self.flush {
            InflateFlush::Block | InflateFlush::Trees => None,
            _ => Some(Mode::TypeDo),
        },
    ))]
    pub(super) fn next_block_mode(&self) -> Option<Mode> {
        match self.flush {
            InflateFlush::Block | InflateFlush::Trees => None,
            InflateFlush::NoFlush | InflateFlush::SyncFlush | InflateFlush::Finish => {
                Some(Mode::TypeDo)
            }
        }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == return_code, final(self).same_control_payload(old(self)),
            final(self).mode == mode, final(self).error_message == old(self).error_message,
    ))]
    pub(super) fn publish_dispatch(&mut self, mode: Mode, return_code: ReturnCode) -> ReturnCode {
        self.mode = mode;
        return_code
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == ReturnCode::DataError, final(self).same_control_payload(old(self)),
            final(self).mode == old(self).mode, final(self).error_message == Some(msg),
    ))]
    pub(super) fn bad(&mut self, msg: &'static str) -> ReturnCode {
        #[cfg(all(feature = "std", test))]
        dbg!(msg);
        self.error_message = Some(msg);
        self.inflate_leave(ReturnCode::DataError)
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == ReturnCode::DataError, final(self).same_control_payload(old(self)),
            final(self).mode == old(self).mode,
            final(self).error_message == match old(self).error_message {
                Some(message) => Some(message),
                None => Some("repeated call with bad state\0"),
            },
    ))]
    pub(super) fn retry_bad(&mut self) -> ReturnCode {
        if self.error_message.is_none() {
            self.error_message = Some("repeated call with bad state\0");
        }
        self.inflate_leave(ReturnCode::DataError)
    }

    // Outer inflate owns the actual exit accounting.
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == return_code, *final(self) == *old(self),
    ))]
    pub(super) fn inflate_leave(&mut self, return_code: ReturnCode) -> ReturnCode {
        return_code
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).bit_reader.cache_valid(),
        ensures
            final(self).same_non_stored_control_context(old(self)),
            final(self).flags.0 == old(self).flags.0, final(self).length == old(self).length,
            final(self).len_table == old(self).len_table, final(self).dist_table == old(self).dist_table,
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
            old(self).wrap == 0 || old(self).gzip_flags == 0 ==>
                final(self).bit_reader == old(self).bit_reader,
            {
                let outcome = if old(self).wrap != 0 && old(self).gzip_flags != 0 {
                    crate::wrapper_word_specs::length_outcome(
                        crate::bit_specs::buffered_bits(old(self).bit_reader.word(), old(self).bit_reader.count())
                            + crate::bit_specs::input_bits(old(self).bit_reader.source()),
                        old(self).total, (old(self).wrap & 4) != 0)
                } else { LengthOutcome::Complete };
                &&& result == match outcome {
                    LengthOutcome::NeedInput => ReturnCode::Ok,
                    LengthOutcome::InvalidLength => ReturnCode::DataError,
                    LengthOutcome::Complete => ReturnCode::StreamEnd,
                }
                &&& final(self).mode == match outcome {
                    LengthOutcome::NeedInput => Mode::Length,
                    LengthOutcome::InvalidLength => Mode::Bad,
                    LengthOutcome::Complete => Mode::Done,
                }
                &&& final(self).error_message == if outcome == LengthOutcome::InvalidLength {
                    Some("incorrect length check\0")
                } else { old(self).error_message }
                &&& outcome == LengthOutcome::NeedInput ==> final(self).bit_reader.count() < 32
                    && final(self).bit_reader.remaining() == 0
                &&& old(self).wrap != 0 && old(self).gzip_flags != 0
                    && outcome == LengthOutcome::Complete ==>
                        final(self).bit_reader.word() == 0 && final(self).bit_reader.count() == 0
            },
    ))]
    pub(super) fn finish_stream_length(&mut self) -> ReturnCode {
        if self.wrap != 0 && self.gzip_flags != 0 {
            match self
                .bit_reader
                .read_gzip_length(self.total, (self.wrap & 0b100) != 0)
            {
                LengthOutcome::NeedInput => {
                    return self.publish_dispatch(Mode::Length, ReturnCode::Ok);
                }
                LengthOutcome::InvalidLength => {
                    let result = self.bad("incorrect length check\0");
                    return self.publish_dispatch(Mode::Bad, result);
                }
                LengthOutcome::Complete => {}
            }
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            if self.wrap == 0 || self.gzip_flags == 0 {
                assert(self.bit_reader.source().skip(0) =~= self.bit_reader.source());
            }
        }
        self.publish_dispatch(Mode::Done, ReturnCode::StreamEnd)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inflate::writer::Writer;

    #[test]
    fn output_history_appends_only_written_prefix_and_preserves_owners() {
        use core::mem::MaybeUninit;
        for size in [1, 8] {
            for written in [0, 1, 3] {
                let mut storage = vec![0xa5; size + 66];
                let mut output = [0xa5; 7];
                let mut state = State::new(&[], Writer::new(&mut output[1..6]));
                // SAFETY: the initialized window and padding remain live and disjoint from output.
                state.window = unsafe {
                    super::super::Window::from_raw_parts(storage[1..].as_mut_ptr(), size + 64)
                };
                let history = [1, 2, 3, 4, 5, 6, 7, 8, 9];
                state.window.append_without_checksum(&history);
                for byte in [41, 42, 43] {
                    state.writer.push(byte);
                }
                state.checksum = 31;
                state.total = 23;
                state.mode = Mode::CopyBlock;
                state.append_output_history(written);
                let mut saved = [MaybeUninit::<u8>::uninit(); 8];
                let count = state.window.copy_history(&mut saved);
                let actual: Vec<_> = saved[..count]
                    .iter()
                    // SAFETY: copy_history initializes exactly the returned prefix.
                    .map(|byte| unsafe { byte.assume_init() })
                    .collect();
                let mut expected = history.to_vec();
                expected.extend_from_slice(&[41, 42, 43][..written]);
                assert_eq!(actual, expected[expected.len() - size..]);
                assert_eq!((state.checksum, state.total), (31, 23));
                assert!(matches!(state.mode, Mode::CopyBlock));
                assert_eq!(state.writer.filled(), &[41, 42, 43]);
                assert_eq!(storage[0], 0xa5);
                assert!(storage[1 + size..].iter().all(|&byte| byte == 0xa5));
                assert_eq!(output, [0xa5, 41, 42, 43, 0xa5, 0xa5, 0xa5]);
            }
        }
    }

    #[test]
    fn stream_length_publishes_resume_rejection_and_completion() {
        for (input, wrap, expected) in [
            (&[3, 0, 0][..], 5, ReturnCode::Ok),
            (&[3, 0, 0, 0, 0x5a][..], 5, ReturnCode::StreamEnd),
            (&[9, 0, 0, 0, 0x5a][..], 5, ReturnCode::DataError),
            (&[9, 0, 0, 0, 0x5a][..], 1, ReturnCode::StreamEnd),
        ] {
            let mut output = [0xa5; 3];
            let mut state = State::new(input, Writer::new(&mut output[1..2]));
            state.wrap = wrap;
            state.gzip_flags = 1;
            state.total = 3;
            state.checksum = 123;
            state.error_message = Some("previous\0");
            assert_eq!(state.finish_stream_length(), expected);
            assert!(match expected {
                ReturnCode::Ok => matches!(state.mode, Mode::Length),
                ReturnCode::DataError => matches!(state.mode, Mode::Bad),
                _ => matches!(state.mode, Mode::Done),
            });
            assert_eq!(
                state.error_message,
                if expected == ReturnCode::DataError {
                    Some("incorrect length check\0")
                } else {
                    Some("previous\0")
                }
            );
            assert_eq!(
                state.bit_reader.as_slice(),
                if input.len() < 4 {
                    &[][..]
                } else {
                    &[0x5a][..]
                }
            );
            assert_eq!(
                state.bit_reader.bits_in_buffer(),
                match expected {
                    ReturnCode::Ok => 24,
                    ReturnCode::DataError => 32,
                    _ => 0,
                }
            );
            assert_eq!(state.checksum, 123);
            assert_eq!(state.total, 3);
            assert_eq!(state.writer.len(), 0);
            assert_eq!(output, [0xa5; 3]);
        }
    }

    #[test]
    fn stream_length_raw_and_non_gzip_preserve_cached_input() {
        for (wrap, gzip_flags) in [(0, 0), (0, 1), (1, 0), (5, 0)] {
            let input = [0xff, 0x5a];
            let mut output = [0xa5];
            let mut state = State::new(&input, Writer::new(&mut output));
            state.wrap = wrap;
            state.gzip_flags = gzip_flags;
            state.bit_reader.need_bits(8).unwrap();
            state.bit_reader.drop_bits(3);
            state.error_message = Some("previous\0");
            assert_eq!(state.finish_stream_length(), ReturnCode::StreamEnd);
            assert!(matches!(state.mode, Mode::Done));
            assert_eq!(state.bit_reader.as_slice(), &[0x5a]);
            assert_eq!(
                (state.bit_reader.hold(), state.bit_reader.bits_in_buffer()),
                (31, 5)
            );
            assert_eq!(state.error_message, Some("previous\0"));
            assert_eq!(state.writer.len(), 0);
            assert_eq!(output, [0xa5]);
        }
    }
}
