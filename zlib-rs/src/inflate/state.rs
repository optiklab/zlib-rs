#[cfg(not(verus_keep_ghost))]
use super::{dictionary, reset_state};
use super::{BitReader, Crc32Fold, Mode, Table, Window, Writer};
#[cfg(not(verus_keep_ghost))]
use crate::adler32::adler32;
#[cfg(all(verus_keep_ghost, target_arch = "x86"))]
use crate::adler_dispatch::adler32;
use crate::{c_api::gz_header, Code, InflateFlush, ReturnCode};
#[cfg(verus_keep_ghost)]
use crate::{dictionary, header_state::Codes, reset_state};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_verify)]
#[derive(Clone, Copy)]
pub(super) struct Flags(pub(super) u8);

impl Default for Flags {
    fn default() -> Self {
        Self::SANE
    }
}

impl Flags {
    /// set if currently processing the last block
    #[cfg_attr(verus_keep_ghost, verus_verify)]
    pub(super) const IS_LAST_BLOCK: Self = Self(0b0000_0001);

    /// set if a custom dictionary was provided
    #[cfg_attr(verus_keep_ghost, verus_verify)]
    pub(super) const HAVE_DICT: Self = Self(0b0000_0010);

    /// if false, allow invalid distance too far
    #[cfg_attr(verus_keep_ghost, verus_verify)]
    pub(super) const SANE: Self = Self(0b0000_0100);

    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires other.0 == 1 || other.0 == 2 || other.0 == 4,
        ensures result == (self.0 & other.0 != 0),
    ))]
    pub(super) const fn contains(self, other: Self) -> bool {
        #[cfg(verus_keep_ghost)]
        proof! { reveal_with_fuel(vstd::std_specs::bits::nat_count_ones, 3); }
        debug_assert!(other.0.count_ones() == 1);
        self.0 & other.0 != 0
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        ensures final(self).0 == if value { old(self).0 | other.0 } else { old(self).0 & !other.0 },
    ))]
    pub(super) fn update(&mut self, other: Self, value: bool) {
        if value {
            *self = Self(self.0 | other.0);
        } else {
            *self = Self(self.0 & !other.0);
        }
    }
}

#[repr(C, align(64))]
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(crate) struct State<'a> {
    /// Current inflate mode
    pub(super) mode: Mode,

    pub(super) flags: Flags,

    /// log base 2 of requested window size
    pub(super) wbits: u8,

    /// bitflag
    ///
    /// - bit 0 true if zlib
    /// - bit 1 true if gzip
    /// - bit 2 true to validate check value
    pub(super) wrap: u8,

    pub(super) flush: InflateFlush,

    // allocated window if needed (capacity == 0 if unused)
    pub(super) window: Window<'a>,

    /// number of code length code lengths
    pub(super) ncode: usize,
    /// number of length code lengths
    pub(super) nlen: usize,
    /// number of distance code lengths
    pub(super) ndist: usize,
    /// number of code lengths in lens[]
    pub(super) have: usize,
    /// next available space in codes[]
    pub(super) next: usize,

    pub(super) bit_reader: BitReader<'a>,
    pub(super) writer: Writer<'a>,
    pub(super) total: usize,

    /// length of a block to copy
    pub(super) length: usize,
    /// distance back to copy the string from
    pub(super) offset: usize,
    /// extra bits needed
    pub(super) extra: usize,
    /// bits back of last unprocessed length/lit
    pub(super) back: usize,
    /// initial length of match
    pub(super) was: usize,
    /// size of memory copying chunk
    pub(super) chunksize: usize,

    pub(super) in_available: usize,
    pub(super) out_available: usize,
    pub(super) gzip_flags: i32,
    pub(super) checksum: u32,
    pub(super) crc_fold: Crc32Fold,
    pub(super) error_message: Option<&'static str>,

    /// place to store gzip header if needed
    pub(super) head: Option<&'a mut gz_header>,
    pub(super) dmax: usize,

    /// table for length/literal codes
    pub(super) len_table: Table,
    /// table for dist codes
    pub(super) dist_table: Table,
    pub(super) codes_codes: [Code; crate::ENOUGH_LENS],
    pub(super) len_codes: [Code; crate::ENOUGH_LENS],
    pub(super) dist_codes: [Code; crate::ENOUGH_DISTS],

    /// temporary storage space for code lengths
    pub(super) lens: [u16; 320],
    /// work area for code table building
    pub(super) work: [u16; 288],
    pub(super) allocation_start: *mut u8,
    pub(super) total_allocation_size: usize,
}

#[cfg(verus_keep_ghost)]
verus! {
impl State<'_> {
    // RFC mapping: zlib (RFC 1950), section 2.2 (dictionary and checksum state); gzip (RFC 1952),
    // section 2.3.1 (checksum state).
    // Internal reset frame condition: preserves work buffers, I/O fields, and allocation metadata.
    pub(super) open spec fn same_reset_work(&self, before: &Self) -> bool {
        &&& self.flush == before.flush
        &&& self.writer == before.writer
        &&& self.ncode == before.ncode
        &&& self.nlen == before.nlen
        &&& self.ndist == before.ndist
        &&& self.have == before.have
        &&& self.length == before.length
        &&& self.offset == before.offset
        &&& self.extra == before.extra
        &&& self.was == before.was
        &&& self.chunksize == before.chunksize
        &&& self.in_available == before.in_available
        &&& self.out_available == before.out_available
        &&& self.crc_fold == before.crc_fold
        &&& self.codes_codes == before.codes_codes
        &&& self.len_codes == before.len_codes
        &&& self.dist_codes == before.dist_codes
        &&& self.lens == before.lens
        &&& self.work == before.work
        &&& self.allocation_start == before.allocation_start
        &&& self.total_allocation_size == before.total_allocation_size
    }

    // RFC mapping: zlib (RFC 1950), section 2.2 (dictionary and checksum state); gzip (RFC 1952),
    // section 2.3.1 (checksum state).
    // Internal reset frame condition: preserves parser metadata, checksum, reader, and table
    // descriptors.
    pub(super) open spec fn same_reset_metadata(&self, before: &Self) -> bool {
        &&& self.mode == before.mode
        &&& self.flags.0 == before.flags.0
        &&& self.next == before.next
        &&& self.total == before.total
        &&& self.gzip_flags == before.gzip_flags
        &&& self.checksum == before.checksum
        &&& self.head == before.head
        &&& self.dmax == before.dmax
        &&& self.bit_reader == before.bit_reader
        &&& self.back == before.back
        &&& self.len_table == before.len_table
        &&& self.dist_table == before.dist_table
    }

    // RFC mapping: zlib (RFC 1950), section 2.2 (dictionary and checksum state); gzip (RFC 1952),
    // section 2.3.1 (checksum state).
    // Internal dictionary frame condition: preserves state outside dictionary flags and window
    // history.
    pub(super) open spec fn same_dictionary_context(&self, before: &Self) -> bool {
        &&& self.same_reset_work(before)
        &&& self.wrap == before.wrap
        &&& self.wbits == before.wbits
        &&& self.error_message == before.error_message
        &&& self.mode == before.mode
        &&& self.next == before.next
        &&& self.total == before.total
        &&& self.gzip_flags == before.gzip_flags
        &&& self.checksum == before.checksum
        &&& self.head == before.head
        &&& self.dmax == before.dmax
        &&& self.bit_reader == before.bit_reader
        &&& self.back == before.back
        &&& self.len_table == before.len_table
        &&& self.dist_table == before.dist_table
    }

    // RFC mapping: zlib (RFC 1950), section 2.2 (dictionary and checksum state); gzip (RFC 1952),
    // section 2.3.1 (checksum state).
    // Internal checksum frame condition: preserves all state except the checksum value.
    pub(super) open spec fn same_checksum_context(&self, before: &Self) -> bool {
        &&& self.same_reset_work(before)
        &&& self.window == before.window
        &&& self.flags.0 == before.flags.0
        &&& self.wrap == before.wrap
        &&& self.wbits == before.wbits
        &&& self.error_message == before.error_message
        &&& self.mode == before.mode
        &&& self.next == before.next
        &&& self.total == before.total
        &&& self.gzip_flags == before.gzip_flags
        &&& self.head == before.head
        &&& self.dmax == before.dmax
        &&& self.bit_reader == before.bit_reader
        &&& self.back == before.back
        &&& self.len_table == before.len_table
        &&& self.dist_table == before.dist_table
    }

    #[verifier::prophetic]
    // RFC mapping: zlib (RFC 1950), section 2.2 (dictionary and checksum state); gzip (RFC 1952),
    // section 2.3.1 (checksum state).
    // Models preset-dictionary acceptance and retained history for zlib RFC 1950 sections 2.2 and
    // 2.3, plus internal API error handling.
    pub(super) open spec fn dictionary_result(
        &self, before: &Self, bytes: Seq<u8>, identifier: int, result: ReturnCode,
    ) -> bool {
        &&& self.same_dictionary_context(before)
        &&& self.window.valid() && self.window.ring_valid() && self.window.storage_initialized()
        &&& self.window.capacity_spec() == before.window.capacity_spec()
        &&& self.window.size_spec() == before.window.size_spec()
        &&& self.window.pointer_spec() == before.window.pointer_spec()
        &&& self.window.released() == before.window.released()
        &&& self.window.owns_storage() == before.window.owns_storage()
        &&& result == (if before.wrap != 0 && before.mode != Mode::Dict {
            ReturnCode::StreamError
        } else if before.mode == Mode::Dict && identifier != before.checksum {
            ReturnCode::DataError
        } else { ReturnCode::Ok })
        &&& (result != ReturnCode::Ok ==> (
            self.window.contents() == before.window.contents()
            && self.window.history() == before.window.history()
            && self.window.have_spec() == before.window.have_spec()
            && self.window.next_spec() == before.window.next_spec()
            && self.flags.0 == before.flags.0))
        &&& (result == ReturnCode::Ok ==> (
            self.flags.0 == before.flags.0 | 2u8
            && self.window.have_spec() ==
                if bytes.len() >= before.window.size_spec() - before.window.have_spec() {
                    before.window.size_spec()
                } else { (before.window.have_spec() + bytes.len()) as usize }
            && self.window.history() == (before.window.history() + bytes)
                .skip(before.window.have_spec() as int + bytes.len() as int - self.window.have_spec())
            && self.window.contents().skip(self.window.size_spec() as int)
                == before.window.contents().skip(before.window.size_spec() as int)))
    }
}
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl<'a> State<'a> {
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).window.valid(), old(self).window.ring_valid(),
            old(self).window.storage_initialized(),
        ensures final(self).dictionary_result(old(self), bytes@, identifier as int, result),
    ))]
    pub(super) fn install_dictionary(&mut self, identifier: u32, bytes: &[u8]) -> ReturnCode {
        dictionary::install(
            &mut self.window,
            &mut self.flags.0,
            self.wrap,
            self.mode,
            self.checksum,
            identifier,
            bytes,
        )
    }

    #[cfg(any(not(verus_keep_ghost), target_arch = "x86"))]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).window.valid(), old(self).window.ring_valid(),
            old(self).window.storage_initialized(),
        ensures final(self).dictionary_result(old(self), bytes@,
            if old(self).mode == Mode::Dict { crate::specs::scalar_update(1, bytes@) } else { 0 },
            result),
    ))]
    pub(super) fn set_dictionary(&mut self, bytes: &[u8]) -> ReturnCode {
        let identifier = if matches!(self.mode, Mode::Dict) {
            adler32(1, bytes)
        } else {
            0
        };
        self.install_dictionary(identifier, bytes)
    }

    #[cfg(any(not(verus_keep_ghost), target_arch = "x86"))]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).writer.valid(),
        ensures final(self).same_checksum_context(old(self)),
            final(self).checksum as int ==
                crate::specs::scalar_update(old(self).checksum, old(self).writer.bytes()),
    ))]
    pub(super) fn update_adler_checksum_from_output(&mut self) {
        self.checksum = adler32(self.checksum, self.writer.filled());
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == ReturnCode::Ok,
            *final(total_in) == 0, *final(total_out) == 0, (*final(message)).addr() == 0,
            *final(adler) == if old(self).wrap == 0 { *old(adler) }
                else { (old(self).wrap & 1) as core::ffi::c_ulong },
            final(self).same_reset_work(old(self)),
            final(self).wrap == old(self).wrap, final(self).wbits == old(self).wbits,
            final(self).window == old(self).window,
            final(self).error_message == old(self).error_message,
            final(self).total == 0, final(self).mode == Mode::Head, final(self).next == 0,
            final(self).len_table.codes == Codes::Fixed && final(self).len_table.bits == 0,
            final(self).dist_table.codes == Codes::Fixed && final(self).dist_table.bits == 0,
            final(self).checksum == 1, final(self).flags.0 == (old(self).flags.0 & 252u8) | 4u8,
            final(self).gzip_flags == -1, final(self).dmax == 32768,
            final(self).head.is_none(), final(self).back == usize::MAX,
            final(self).bit_reader.valid(), final(self).bit_reader.cache_valid(),
            final(self).bit_reader.clean_cache(), final(self).bit_reader.remaining() == 0,
            final(self).bit_reader.source() == Seq::<u8>::empty(),
            final(self).bit_reader.word() == 0, final(self).bit_reader.count() == 0,
    ))]
    pub(super) fn reset_keep_fields(
        &mut self,
        total_in: &mut core::ffi::c_ulong,
        total_out: &mut core::ffi::c_ulong,
        message: &mut *mut core::ffi::c_char,
        adler: &mut core::ffi::c_ulong,
    ) -> ReturnCode {
        reset_state::keep(
            total_in,
            total_out,
            &mut self.total,
            message,
            self.wrap,
            adler,
            &mut self.mode,
            &mut self.next,
            &mut self.len_table,
            &mut self.dist_table,
            &mut self.checksum,
            &mut self.flags.0,
            &mut self.gzip_flags,
            &mut self.dmax,
            &mut self.head,
            &mut self.bit_reader,
            &mut self.back,
        )
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).window.valid(),
        ensures final(self).same_reset_work(old(self)), final(self).same_reset_metadata(old(self)),
            final(self).wrap == old(self).wrap, final(self).wbits == old(self).wbits,
            final(self).window.valid(), final(self).window.have_spec() == 0,
            final(self).window.next_spec() == 0, final(self).window.history() == Seq::<u8>::empty(),
            final(self).window.capacity_spec() == old(self).window.capacity_spec(),
            final(self).window.size_spec() == old(self).window.size_spec(),
            final(self).window.pointer_spec() == old(self).window.pointer_spec(),
            final(self).window.contents() == old(self).window.contents(),
            final(self).window.storage_initialized() == old(self).window.storage_initialized(),
            final(self).window.released() == old(self).window.released(),
            final(self).window.owns_storage() == old(self).window.owns_storage(),
            old(self).window.ring_valid() ==> final(self).window.ring_valid(),
            final(self).error_message == None,
    ))]
    pub(super) fn reset_window(&mut self) {
        reset_state::window(&mut self.window, &mut self.error_message);
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).window.valid(),
        ensures result.is_ok() == crate::reset_config::accepted(bits),
            final(self).same_reset_work(old(self)), final(self).same_reset_metadata(old(self)),
            final(self).window.valid(),
            final(self).window.capacity_spec() == old(self).window.capacity_spec(),
            final(self).window.size_spec() == old(self).window.size_spec(),
            final(self).window.pointer_spec() == old(self).window.pointer_spec(),
            final(self).window.contents() == old(self).window.contents(),
            final(self).window.storage_initialized() == old(self).window.storage_initialized(),
            final(self).window.released() == old(self).window.released(),
            final(self).window.owns_storage() == old(self).window.owns_storage(),
            old(self).window.ring_valid() ==> final(self).window.ring_valid(),
            match result {
                Ok(()) => final(self).wrap as int == crate::reset_config::wrapper(bits)
                    && final(self).wbits as int == crate::reset_config::width(bits)
                    && final(self).window.have_spec() == 0 && final(self).window.next_spec() == 0
                    && final(self).window.history() == Seq::<u8>::empty()
                    && final(self).error_message == None,
                Err(trace) => trace == (bits >= -15)
                    && final(self).wrap == old(self).wrap && final(self).wbits == old(self).wbits
                    && final(self).error_message == old(self).error_message
                    && final(self).window.have_spec() == old(self).window.have_spec()
                    && final(self).window.next_spec() == old(self).window.next_spec()
                    && final(self).window.history() == old(self).window.history(),
            },
    ))]
    pub(super) fn configure_reset_window(&mut self, bits: i32) -> Result<(), bool> {
        reset_state::configure_window(
            bits,
            &mut self.wrap,
            &mut self.wbits,
            &mut self.window,
            &mut self.error_message,
        )
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires reader.len() == 0, writer.valid(),
        ensures result.mode == Mode::Head, result.wrap == 0, result.flags.0 == 4,
            result.flush == InflateFlush::NoFlush, result.length == 0,
            result.writer == writer, result.writer.valid(),
            result.bit_reader.valid(), result.bit_reader.cache_valid(), result.bit_reader.clean_cache(),
            result.bit_reader.remaining() == 0, result.bit_reader.count() == 0,
            result.bit_reader.word() == 0, result.bit_reader.consumed() == 0,
            result.window.valid(), result.window.ring_valid(), result.window.storage_initialized(),
            result.window.capacity_spec() == 0, result.window.size_spec() == 0,
            result.window.have_spec() == 0, result.window.next_spec() == 0,
            result.window.owns_storage(), result.window.released().is_none(),
            result.head.is_none(), result.error_message.is_none(),
            result.total == 0, result.checksum == 0, result.crc_fold == crc_fold,
            result.in_available == 0, result.out_available == writer.capacity_spec(),
            result.wbits == 0, result.gzip_flags == 0, result.dmax == 0,
            result.allocation_start.addr() == 0, result.total_allocation_size == 0,
    ))]
    pub(super) fn new_with_crc(reader: &'a [u8], writer: Writer<'a>, crc_fold: Crc32Fold) -> Self {
        let in_available = reader.len();
        let out_available = writer.capacity();
        Self {
            flush: InflateFlush::NoFlush,
            flags: Flags::SANE,
            wrap: 0,
            mode: Mode::Head,
            length: 0,
            len_table: Table::default(),
            dist_table: Table::default(),
            wbits: 0,
            offset: 0,
            extra: 0,
            back: 0,
            was: 0,
            chunksize: 0,
            in_available,
            out_available,
            bit_reader: BitReader::new(reader),
            writer,
            total: 0,
            window: Window::empty(),
            head: None,
            lens: [0u16; 320],
            work: [0u16; 288],
            ncode: 0,
            nlen: 0,
            ndist: 0,
            have: 0,
            next: 0,
            error_message: None,
            checksum: 0,
            crc_fold,
            dmax: 0,
            gzip_flags: 0,
            codes_codes: [Code::default(); crate::ENOUGH_LENS],
            len_codes: [Code::default(); crate::ENOUGH_LENS],
            dist_codes: [Code::default(); crate::ENOUGH_DISTS],
            allocation_start: core::ptr::null_mut(),
            total_allocation_size: 0,
        }
    }
}
