use super::{
    hash_chain, hash_head, hash_value, BitWriter, SymBuf, TreeDesc, Window, BL_CODES, D_CODES,
    HEAP_SIZE,
};
use crate::c_api::gz_header;
use core::ptr::NonNull;
#[cfg(verus_keep_ghost)]
use vstd::{prelude::*, raw_slice::PointsToSlice};

// Position relative to the current window
pub(crate) type Pos = u16;
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(crate) const HASH_SIZE: usize = hash_value::HASH_SIZE;
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(crate) const MAX_STORED: usize = 65535;

#[derive(Debug, Clone, Copy)]
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub enum HashCalcVariant {
    Standard,
    Roll,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
#[cfg_attr(feature = "__internal-fuzz", derive(arbitrary::Arbitrary))]
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub enum Strategy {
    #[default]
    Default = 0,
    Filtered = 1,
    HuffmanOnly = 2,
    Rle = 3,
    Fixed = 4,
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(super) enum Status {
    Init = 1,
    GZip = 4,
    Extra = 5,
    Name = 6,
    Comment = 7,
    Hcrc = 8,
    Busy = 2,
    Finish = 3,
}

#[repr(C, align(64))]
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(crate) struct State<'a> {
    pub(super) status: Status,
    pub(super) last_flush: i8, /* value of flush param for previous deflate call */
    pub(crate) wrap: i8,       /* bit 0 true for zlib, bit 1 true for gzip */
    pub(crate) strategy: Strategy,
    pub(crate) level: i8,

    /// Whether or not a block is currently open for the QUICK deflation scheme.
    /// 0 if the block is closed, 1 if there is an active block, or 2 if there
    /// is an active block and it is the last block.
    pub(crate) block_open: u8,
    pub(crate) hash_calc_variant: HashCalcVariant,
    pub(crate) match_available: bool, /* set if previous match exists */

    /// Use a faster search when the previous match is longer than this
    pub(crate) good_match: u16,
    /// Stop searching when current match exceeds this
    pub(crate) nice_match: u16,
    pub(crate) match_start: Pos, /* start of matching string */
    pub(crate) prev_match: Pos,  /* previous match */
    pub(crate) strstart: usize,  /* start of string to insert */
    pub(crate) window: Window<'a>,
    pub(crate) w_size: usize,    /* LZ77 window size (32K by default) */
    pub(crate) lookahead: usize, /* number of valid bytes ahead in window */
    pub(super) _cache_line_0: (),

    /// prev[N], where N is an offset in the current window, contains the offset in the window
    /// of the previous 4-byte sequence that hashes to the same value as the 4-byte sequence
    /// starting at N. Together with head, prev forms a chained hash table that can be used
    /// to find earlier strings in the window that are potential matches for new input being
    /// deflated.
    pub(crate) prev: hash_chain::HashChain<'a>,
    /// head[H] contains the offset of the last 4-character sequence seen so far in
    /// the current window that hashes to H (as calculated using the hash_calc_variant).
    pub(crate) head: hash_head::HashHead<'a, HASH_SIZE>,
    /// Length of the best match at previous step. Matches not greater than this
    /// are discarded. This is used in the lazy match evaluation.
    pub(crate) prev_length: u16,
    /// To speed up deflation, hash chains are never searched beyond this length.
    /// A higher limit improves compression ratio but degrades the speed.
    pub(crate) max_chain_length: u16,

    // TODO untangle this mess! zlib uses the same field differently based on compression level
    // we should just have 2 fields for clarity!
    //
    // Insert new strings in the hash table only if the match length is not
    // greater than this length. This saves time but degrades compression.
    // max_insert_length is used only for compression levels <= 6.
    // define max_insert_length  max_lazy_match
    /// Attempt to find a better match only when the current match is strictly smaller
    /// than this value. This mechanism is used only for compression levels >= 4.
    pub(crate) max_lazy_match: u16,

    /// number of string matches in current block
    /// NOTE: this is a saturating 8-bit counter, to help keep the struct compact. The code that
    /// makes decisions based on this field only cares whether the count is greater than 2, so
    /// an 8-bit counter is sufficient.
    pub(crate) matches: u8,
    /// Window position at the beginning of the current output block. Gets
    /// negative when the window is moved backwards.
    pub(crate) block_start: isize,
    pub(crate) sym_buf: SymBuf<'a>,
    pub(super) _cache_line_1: (),

    /// Size of match buffer for literals/lengths.  There are 4 reasons for
    /// limiting lit_bufsize to 64K:
    ///   - frequencies can be kept in 16 bit counters
    ///   - if compression is not successful for the first block, all input
    ///     data is still in the window so we can still emit a stored block even
    ///     when input comes from standard input.  (This can also be done for
    ///     all blocks if lit_bufsize is not greater than 32K.)
    ///   - if compression is not successful for a file smaller than 64K, we can
    ///     even emit a stored file instead of a stored block (saving 5 bytes).
    ///     This is applicable only for zip (not gzip or zlib).
    ///   - creating new Huffman trees less frequently may not provide fast
    ///     adaptation to changes in the input data statistics. (Take for
    ///     example a binary file with poorly compressible code followed by
    ///     a highly compressible string table.) Smaller buffer sizes give
    ///     fast adaptation but have of course the overhead of transmitting
    ///     trees more frequently.
    ///   - I can't count above 4
    pub(super) lit_bufsize: usize,
    /// Actual size of window: 2*w_size, except when the user input buffer is directly used as sliding window.
    pub(crate) window_size: usize,
    pub(super) bit_writer: BitWriter<'a>,
    pub(super) _cache_line_2: (),
    /// bit length of current block with optimal trees
    pub(super) opt_len: usize,
    /// bit length of current block with static trees
    pub(super) static_len: usize,
    /// bytes at end of window left to insert
    pub(crate) insert: usize,
    /// hash index of string to be inserted
    pub(crate) ins_h: u32,
    pub(super) gzhead: Option<&'a mut gz_header>,
    pub(super) gzindex: usize,
    pub(super) _padding_0: [u8; 16],
    pub(super) _cache_line_3: (),
    pub(super) crc_fold: crate::crc32::Crc32Fold,
    /// The (unaligned) address of the state allocation that can be passed to zfree.
    pub(super) allocation_start: NonNull<u8>,
    /// Total size of the allocation in bytes.
    pub(super) total_allocation_size: usize,
    pub(super) l_desc: TreeDesc<HEAP_SIZE>, /* literal and length tree */
    pub(super) d_desc: TreeDesc<{ 2 * D_CODES + 1 }>, /* distance tree */
    pub(super) bl_desc: TreeDesc<{ 2 * BL_CODES + 1 }>, /* Huffman tree for bit lengths */
}

#[cfg(verus_keep_ghost)]
verus! {
impl<'a> State<'a> {
    pub(super) open spec fn stored_buffered_selection(
        &self, available_in: u32, no_flush: bool, finish: bool,
    ) -> Option<(usize, bool)> {
        let header = (self.bit_writer.bits_valid as int + 42) / 8;
        let available = vstd::math::min(
            self.bit_writer.pending.capacity_spec() as int - header, MAX_STORED as int);
        let minimum = vstd::math::min(available, self.w_size as int);
        let left = self.strstart as int - self.block_start;
        if left >= minimum
            || ((left > 0 || finish) && !no_flush && available_in == 0 && left <= available) {
            let length = vstd::math::min(left, available);
            Some((length as usize, finish && available_in == 0 && length == left))
        } else {
            None
        }
    }

    pub(super) open spec fn stored_direct_selection(
        &self, available_in: u32, available_out: u32, minimum: usize,
        no_flush: bool, finish: bool,
    ) -> Option<(usize, usize, bool)> {
        let header = (self.bit_writer.bits_valid as int + 42) / 8;
        let left = self.strstart as int - self.block_start;
        let length = vstd::math::min(MAX_STORED as int,
            vstd::math::min(left + available_in, available_out as int - header));
        if available_out < header
            || (length < minimum
                && ((length == 0 && !finish) || no_flush || length != left + available_in)) {
            None
        } else {
            Some((length as usize, left as usize, finish && length == left + available_in))
        }
    }

    #[verifier::prophetic]
    pub(super) open spec fn same_non_buffered_state(&self, before: &Self) -> bool {
        Self { bit_writer: before.bit_writer, block_start: before.block_start, ..*self } == *before
    }

    #[verifier::prophetic]
    pub(super) open spec fn same_non_sliding_state(&self, before: &Self) -> bool {
        Self { window: before.window, matches: before.matches, ..*self } == *before
    }

    #[verifier::prophetic]
    pub(super) open spec fn same_non_writer_state(&self, before: &Self) -> bool {
        self.status == before.status && self.last_flush == before.last_flush
            && self.wrap == before.wrap && self.strategy == before.strategy
            && self.level == before.level && self.block_open == before.block_open
            && self.hash_calc_variant == before.hash_calc_variant
            && self.match_available == before.match_available
            && self.good_match == before.good_match && self.nice_match == before.nice_match
            && self.match_start == before.match_start && self.prev_match == before.prev_match
            && self.strstart == before.strstart && self.window == before.window
            && self.w_size == before.w_size && self.lookahead == before.lookahead
            && self._cache_line_0 == before._cache_line_0
            && self.prev == before.prev && self.head == before.head
            && self.prev_length == before.prev_length
            && self.max_chain_length == before.max_chain_length
            && self.max_lazy_match == before.max_lazy_match && self.matches == before.matches
            && self.block_start == before.block_start && self.sym_buf == before.sym_buf
            && self._cache_line_1 == before._cache_line_1
            && self.lit_bufsize == before.lit_bufsize && self.window_size == before.window_size
            && self._cache_line_2 == before._cache_line_2
            && self.opt_len == before.opt_len && self.static_len == before.static_len
            && self.insert == before.insert && self.ins_h == before.ins_h
            && self.gzhead == before.gzhead && self.gzindex == before.gzindex
            && self._padding_0 == before._padding_0 && self._cache_line_3 == before._cache_line_3
            && self.crc_fold == before.crc_fold && self.allocation_start == before.allocation_start
            && self.total_allocation_size == before.total_allocation_size
            && self.l_desc == before.l_desc && self.d_desc == before.d_desc
            && self.bl_desc == before.bl_desc
    }
}
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl<'a> State<'a> {
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.bit_writer.bits_valid <= 64, minimum > 0,
            self.strstart <= isize::MAX,
            0 <= self.block_start <= self.strstart,
            self.strstart as int - self.block_start + available_in <= usize::MAX,
        ensures result == self.stored_direct_selection(
                available_in, available_out, minimum, no_flush, finish),
            result.is_some() ==> result.unwrap().0 <= MAX_STORED,
            result.is_some() ==> result.unwrap().1 == self.strstart as int - self.block_start,
            result.is_some() ==> result.unwrap().0 <= result.unwrap().1 + available_in,
            result.is_some() ==> result.unwrap().0
                + (self.bit_writer.bits_valid as int + 10) / 8 + 4 <= available_out,
            result.is_some() ==> result.unwrap().2
                == (finish && result.unwrap().0 == result.unwrap().1 + available_in),
            result.is_some() ==> result.unwrap().0 > 0 || result.unwrap().2,
    ))]
    pub(super) fn plan_stored_direct(
        &self,
        available_in: u32,
        available_out: u32,
        minimum: usize,
        no_flush: bool,
        finish: bool,
    ) -> Option<(usize, usize, bool)> {
        let mut length = MAX_STORED;
        let header = ((self.bit_writer.bits_valid + 42) / 8) as usize;
        if available_out < header as u32 {
            return None;
        }
        let left = self.strstart as isize - self.block_start;
        let left = core::cmp::max(0, left) as usize;
        let available = available_out as usize - header;
        if length > left + available_in as usize {
            length = left + available_in as usize;
        }
        length = core::cmp::min(length, available);
        if length < minimum
            && ((length == 0 && !finish) || no_flush || length != left + available_in as usize)
        {
            return None;
        }
        Some((
            length,
            left,
            finish && length == left + available_in as usize,
        ))
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.bit_writer.pending.valid(), self.bit_writer.bits_valid <= 64,
            (self.bit_writer.bits_valid as int + 42) / 8 < self.bit_writer.pending.capacity_spec(),
            self.w_size > 0, self.strstart <= isize::MAX,
            0 <= self.block_start <= self.strstart,
        ensures result == self.stored_buffered_selection(available_in, no_flush, finish),
            result.is_some() ==> result.unwrap().0 <= MAX_STORED,
            result.is_some() ==> result.unwrap().0 <= self.strstart as int - self.block_start,
            result.is_some() ==> result.unwrap().0
                + (self.bit_writer.bits_valid as int + 10) / 8 + 4
                    <= self.bit_writer.pending.capacity_spec(),
            result.is_some() ==> result.unwrap().1
                == (finish && available_in == 0
                    && result.unwrap().0 == self.strstart as int - self.block_start),
            result.is_some() ==> result.unwrap().0 > 0 || result.unwrap().1,
    ))]
    pub(super) fn plan_stored_buffered(
        &self,
        available_in: u32,
        no_flush: bool,
        finish: bool,
    ) -> Option<(usize, bool)> {
        let count = self.bit_writer.bits_valid + 42;
        let header = (count >> 3) as usize;
        #[cfg(verus_keep_ghost)]
        proof! { assert(count >> 3 == count / 8) by (bit_vector); }
        let available = core::cmp::min(self.bit_writer.pending.capacity() - header, MAX_STORED);
        let minimum = core::cmp::min(available, self.w_size);
        let left = self.strstart as isize - self.block_start;
        if left >= minimum as isize
            || ((left > 0 || finish)
                && !no_flush
                && available_in == 0
                && left <= available as isize)
        {
            let length = core::cmp::min(left as usize, available);
            Some((
                length,
                finish && available_in == 0 && length == left as usize,
            ))
        } else {
            None
        }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).window.valid(), old(self).window.storage_initialized(),
            old(self).bit_writer.valid(), length <= MAX_STORED,
            0 <= old(self).block_start,
            old(self).block_start + length <= old(self).strstart,
            old(self).strstart <= old(self).window.capacity_spec(),
            old(self).strstart <= isize::MAX,
            old(self).bit_writer.pending.out_spec() as int + old(self).bit_writer.pending.pending_spec()
                + (old(self).bit_writer.bits_valid as int + 10) / 8 + 4 + length
                    <= old(self).bit_writer.pending.capacity_spec(),
        ensures final(self).same_non_buffered_state(old(self)),
            final(self).block_start == old(self).block_start + length,
            final(self).bit_writer.valid(), final(self).bit_writer.same_storage(&old(self).bit_writer),
            final(self).bit_writer.pending.pending_spec() == old(self).bit_writer.pending.pending_spec()
                + (old(self).bit_writer.bits_valid as int + 10) / 8 + 4 + length,
            final(self).bit_writer.bit_buffer == 0, final(self).bit_writer.bits_valid == 0,
            1 <= final(self).bit_writer.bits_used <= 8,
            exists|emitted: Seq<u8>, body: Seq<u8>|
                #[trigger] crate::stored_block_specs::body(body,
                    old(self).window.values().subrange(old(self).block_start as int, old(self).block_start + length))
                && emitted.len() == (old(self).bit_writer.bits_valid as int + 10) / 8 + 4 + length
                && final(self).bit_writer.pending.bytes() == old(self).bit_writer.pending.bytes() + emitted
                && #[trigger] crate::bit_specs::input_bits(emitted)
                    == crate::bit_specs::octet_padded(crate::bit_specs::buffered_bits(
                        old(self).bit_writer.bit_buffer, old(self).bit_writer.bits_valid)
                            + crate::block_header_specs::bits(crate::block_header::BlockType::StoredBlock, last))
                        + crate::bit_specs::input_bits(body),
            forall|i: int| 0 <= i < old(self).bit_writer.pending.capacity_spec()
                && (i < old(self).bit_writer.pending.out_spec() as int + old(self).bit_writer.pending.pending_spec()
                    || old(self).bit_writer.pending.out_spec() as int + final(self).bit_writer.pending.pending_spec() <= i) ==>
                #[trigger] final(self).bit_writer.pending.contents()[i] == old(self).bit_writer.pending.contents()[i],
    ))]
    pub(super) fn emit_stored_buffered(&mut self, length: usize, last: bool) {
        let start = self.block_start as usize;
        self.bit_writer
            .emit_stored_frame(self.window.filled(), start..start + length, last);
        self.block_start += length as isize;
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).window.valid(), old(self).window.storage_initialized(),
            old(self).w_size <= old(self).window.capacity_spec(),
        ensures final(self).same_non_sliding_state(old(self)),
            final(self).window.valid(), final(self).window.storage_initialized(),
            final(self).window.pointer_spec() == old(self).window.pointer_spec(),
            final(self).window.capacity_spec() == old(self).window.capacity_spec(),
            final(self).window.owns_storage() == old(self).window.owns_storage(),
            final(self).window.released() == old(self).window.released(),
            final(self).matches == if old(self).matches < 2 { old(self).matches + 1 } else { old(self).matches as int },
            forall|i: int| 0 <= i < old(self).window.capacity_spec() ==>
                #[trigger] final(self).window.values()[i] ==
                    if i < vstd::math::min(old(self).strstart as int,
                        old(self).window.capacity_spec() as int - old(self).w_size) {
                        old(self).window.values()[old(self).w_size + i]
                    } else { old(self).window.values()[i] },
    ))]
    pub(super) fn slide_stored_bytes(&mut self) {
        #[cfg(verus_keep_ghost)]
        proof_decl! { let ghost before = self.window.values(); }
        #[cfg(verus_keep_ghost)]
        proof! { self.window.storage_values(); }
        let copy = core::cmp::min(self.strstart, self.window.filled().len() - self.w_size);
        {
            let bytes = self.window.filled_mut();
            bytes.copy_within(self.w_size..self.w_size + copy, 0);
            #[cfg(verus_keep_ghost)]
            proof! {
                assert forall|i: int| 0 <= i < bytes.len() implies
                    #[trigger] bytes@[i] == if i < copy { before[self.w_size + i] } else { before[i] } by {}
            }
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            self.window.storage_values();
            assert forall|i: int| 0 <= i < self.window.capacity_spec() implies
                #[trigger] self.window.values()[i] ==
                    if i < copy { before[self.w_size + i] } else { before[i] } by {
                assert(self.window.contents()[i] == vstd::raw_ptr::MemContents::Init(
                    if i < copy { before[self.w_size + i] } else { before[i] }));
            }
        }
        if self.matches < 2 {
            self.matches += 1;
        }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).bit_writer.valid(),
            old(self).bit_writer.pending.out_spec() as int + old(self).bit_writer.pending.pending_spec()
                + (old(self).bit_writer.bits_valid as int + 10) / 8 + 4
                <= old(self).bit_writer.pending.capacity_spec(),
        ensures final(self).same_non_writer_state(old(self)),
            final(self).bit_writer.valid(), final(self).bit_writer.same_storage(&old(self).bit_writer),
            final(self).bit_writer.pending.pending_spec() == old(self).bit_writer.pending.pending_spec()
                + (old(self).bit_writer.bits_valid as int + 10) / 8 + 4,
            final(self).bit_writer.bit_buffer == 0, final(self).bit_writer.bits_valid == 0,
            1 <= final(self).bit_writer.bits_used <= 8,
            exists|wire: Seq<u8>| #[trigger] crate::stored_block_specs::direct_header(
                    wire, crate::bit_specs::buffered_bits(old(self).bit_writer.bit_buffer,
                        old(self).bit_writer.bits_valid), last, length as nat)
                && final(self).bit_writer.pending.bytes() == old(self).bit_writer.pending.bytes() + wire,
            forall|i: int| 0 <= i < old(self).bit_writer.pending.capacity_spec()
                && (i < old(self).bit_writer.pending.out_spec() as int + old(self).bit_writer.pending.pending_spec()
                    || old(self).bit_writer.pending.out_spec() as int + final(self).bit_writer.pending.pending_spec() <= i) ==>
                #[trigger] final(self).bit_writer.pending.contents()[i] == old(self).bit_writer.pending.contents()[i],
    ))]
    pub(super) fn emit_stored_direct_header(&mut self, length: u16, last: bool) {
        self.bit_writer.emit_stored_direct_header(length, last);
    }

    /// # Safety
    ///
    /// When output is available, `next` must point to that many exclusively
    /// writable bytes, disjoint from pending storage.
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).bit_writer.valid(),
            old(self).bit_writer.pending.out_spec() as int + old(self).bit_writer.pending.pending_spec()
                + old(self).bit_writer.bits_valid as int / 8 <= old(self).bit_writer.pending.capacity_spec(),
            start@ <= permission@.len(),
            *old(available) > 0 ==> permission@.matches_range(
                *old(next), start@, *old(available) as nat),
            *old(total) as int + vstd::math::min(
                old(self).bit_writer.pending.pending_spec() as int + old(self).bit_writer.bits_valid as int / 8,
                *old(available) as int) <= core::ffi::c_ulong::MAX,
        ensures final(self).same_non_writer_state(old(self)),
            final(self).bit_writer.valid(),
            result as int == vstd::math::min(
                old(self).bit_writer.pending.pending_spec() as int + old(self).bit_writer.bits_valid as int / 8,
                *old(available) as int),
            final(self).bit_writer.bits_valid == old(self).bit_writer.bits_valid % 8,
            final(self).bit_writer.bits_used == old(self).bit_writer.bits_used,
            final(self).bit_writer.pending.pending_spec() == old(self).bit_writer.pending.pending_spec() as int
                + old(self).bit_writer.bits_valid as int / 8 - result,
            final(self).bit_writer.pending.out_spec() == if result == 0 { old(self).bit_writer.pending.out_spec() as int }
                else if final(self).bit_writer.pending.pending_spec() == 0 { 0int }
                else { old(self).bit_writer.pending.out_spec() as int + result },
            final(self).bit_writer.pending.pointer_spec() == old(self).bit_writer.pending.pointer_spec(),
            final(self).bit_writer.pending.capacity_spec() == old(self).bit_writer.pending.capacity_spec(),
            final(self).bit_writer.pending.owns_storage() == old(self).bit_writer.pending.owns_storage(),
            final(self).bit_writer.pending.released() == old(self).bit_writer.pending.released(),
            *final(total) == *old(total) as int + result,
            *final(available) == *old(available) as int - result,
            (*final(next)).addr() == ((*old(next)).addr() as int + result)
                % (usize::MAX as int + 1),
            (*final(next))@.provenance == (*old(next))@.provenance,
            mut_ref_future(permission@).ptr() == permission@.ptr(),
            mut_ref_future(permission@).len() == permission@.len(),
            result == 0 ==> final(self).bit_writer.stream_bits() == old(self).bit_writer.stream_bits(),
            result > 0 ==> mut_ref_future(permission@).matches_range(
                    *old(next), start@, result as nat)
                && mut_ref_future(permission@).initialized(start@, result as nat)
                && crate::bit_specs::input_bits(mut_ref_future(permission@).values(start@, result as nat))
                    + final(self).bit_writer.stream_bits() == old(self).bit_writer.stream_bits(),
            forall|i: int| 0 <= i < permission@.len()
                && !(start@ <= i < start@ + result) ==>
                #[trigger] mut_ref_future(permission@).view().contents[i]
                    == permission@.view().contents[i],
    ))]
    pub(super) unsafe fn flush_to_raw_output(
        &mut self,
        next: &mut *mut u8,
        total: &mut core::ffi::c_ulong,
        available: &mut core::ffi::c_uint,
        #[cfg(verus_keep_ghost)] start: Ghost<nat>,
        #[cfg(verus_keep_ghost)] permission: Tracked<&mut PointsToSlice<u8>>,
    ) -> usize {
        unsafe {
            self.bit_writer.flush_to_raw_output(
                next,
                total,
                available,
                #[cfg(verus_keep_ghost)]
                start,
                #[cfg(verus_keep_ghost)]
                permission,
            )
        }
    }
}
