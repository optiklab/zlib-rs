use super::{BitReader, Crc32Fold, Mode, Table, Window, Writer};
use crate::{c_api::gz_header, Code, InflateFlush};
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

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl<'a> State<'a> {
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
