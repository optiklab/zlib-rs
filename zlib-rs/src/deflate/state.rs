#[cfg(verus_keep_ghost)]
use super::hash_calc;
use super::{
    hash_calc::{RollHashCalc, StandardHashCalc},
    hash_chain, hash_head, hash_value, BitWriter, StaticTreeDesc, SymBuf, TreeDesc, Window,
    BL_CODES, D_CODES, HEAP_SIZE, MIN_LOOKAHEAD, STD_MAX_MATCH, STD_MIN_MATCH,
};
use crate::c_api::gz_header;
#[cfg(verus_keep_ghost)]
use crate::{
    encoder_heap_initial_specs as frequency, encoder_history_specs as tokens,
    encoder_symbol_specs as storage,
};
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

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl HashCalcVariant {
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == if max_chain_length > 1024 { Self::Roll } else { Self::Standard },
    ))]
    /// Rolling hash is used by the level-nine slow algorithm.
    pub fn for_max_chain_length(max_chain_length: u16) -> Self {
        if max_chain_length > 1024 {
            Self::Roll
        } else {
            Self::Standard
        }
    }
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

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(super) struct StateStorage<'a> {
    pub window: Window<'a>,
    pub prev: hash_chain::HashChain<'a>,
    pub head: hash_head::HashHead<'a, HASH_SIZE>,
    pub pending: super::Pending<'a>,
    pub sym_buf: SymBuf<'a>,
    pub allocation_start: NonNull<u8>,
    pub total_allocation_size: usize,
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl<'a> State<'a> {
    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).token_tally_ready(),
        ensures final(self).same_non_match_tally_state(old(self)),
            final(self).d_desc == old(self).d_desc, final(self).matches == old(self).matches,
            final(self).sym_buf.valid(), final(self).sym_buf.storage_initialized(),
            final(self).sym_buf.capacity_spec() == old(self).sym_buf.capacity_spec(),
            final(self).sym_buf.pointer_spec() == old(self).sym_buf.pointer_spec(),
            final(self).sym_buf.owns_storage() == old(self).sym_buf.owns_storage(),
            final(self).sym_buf.released() == old(self).sym_buf.released(),
            final(self).sym_buf.filled_spec() == old(self).sym_buf.filled_spec() + 3,
            final(self).sym_buf.filled_spec() + 3 <= final(self).sym_buf.capacity_spec(),
            final(self).sym_buf.records() == old(self).sym_buf.records().push((0u16, unmatched)),
            storage::valid_records(final(self).sym_buf.records()),
            storage::zero_tail(final(self).sym_buf.values(), final(self).sym_buf.filled_spec() as nat),
            storage::literal_histogram(final(self).l_desc.dyn_tree@, final(self).sym_buf.records()),
            storage::length_histogram(final(self).l_desc.dyn_tree@, final(self).sym_buf.records()),
            storage::distance_histogram(final(self).d_desc.dyn_tree@, final(self).sym_buf.records()),
            final(self).l_desc.dyn_tree@[256].a == 1,
            frequency::frequency_sum(final(self).l_desc.dyn_tree@, 286)
                == final(self).sym_buf.filled_spec() / 3 + 1,
            result == (final(self).sym_buf.filled_spec() == final(self).sym_buf.capacity_spec() - 3),
            !result ==> final(self).token_tally_ready(),
            forall|input: Seq<u8>, origin: nat, position: nat|
                #[trigger] tokens::prefix(input, origin, old(self).sym_buf.records(), position)
                    && position < input.len() && input[position as int] == unmatched ==>
                    tokens::prefix(input, origin, final(self).sym_buf.records(), position + 1),
    ))]
    pub(super) fn tally_lit(&mut self, unmatched: u8) -> bool {
        Self::tally_lit_help(&mut self.sym_buf, &mut self.l_desc, unmatched)
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).token_tally_ready(),
            old(self).window.valid(), old(self).window.storage_initialized(),
            0 < old(self).strstart <= old(self).window.capacity_spec(),
        ensures final(self).same_non_match_tally_state(old(self)),
            final(self).d_desc == old(self).d_desc, final(self).matches == old(self).matches,
            final(self).sym_buf.valid(), final(self).sym_buf.storage_initialized(),
            final(self).sym_buf.capacity_spec() == old(self).sym_buf.capacity_spec(),
            final(self).sym_buf.pointer_spec() == old(self).sym_buf.pointer_spec(),
            final(self).sym_buf.owns_storage() == old(self).sym_buf.owns_storage(),
            final(self).sym_buf.released() == old(self).sym_buf.released(),
            final(self).sym_buf.filled_spec() == old(self).sym_buf.filled_spec() + 3,
            final(self).sym_buf.filled_spec() + 3 <= final(self).sym_buf.capacity_spec(),
            final(self).sym_buf.records() == old(self).sym_buf.records().push(
                (0u16, old(self).window.values()[old(self).strstart as int - 1])),
            storage::valid_records(final(self).sym_buf.records()),
            storage::zero_tail(final(self).sym_buf.values(), final(self).sym_buf.filled_spec() as nat),
            storage::literal_histogram(final(self).l_desc.dyn_tree@, final(self).sym_buf.records()),
            storage::length_histogram(final(self).l_desc.dyn_tree@, final(self).sym_buf.records()),
            storage::distance_histogram(final(self).d_desc.dyn_tree@, final(self).sym_buf.records()),
            final(self).l_desc.dyn_tree@[256].a == 1,
            frequency::frequency_sum(final(self).l_desc.dyn_tree@, 286)
                == final(self).sym_buf.filled_spec() / 3 + 1,
            result == (final(self).sym_buf.filled_spec() == final(self).sym_buf.capacity_spec() - 3),
            !result ==> final(self).token_tally_ready(),
            forall|input: Seq<u8>, origin: nat, position: nat|
                crate::encoder_match_prefix_specs::full_lz_window(input,
                    old(self).window.values(), old(self).strstart as nat, position + 1, old(self).lookahead as nat)
                    && #[trigger] tokens::prefix(input, origin, old(self).sym_buf.records(), position)
                    ==> tokens::prefix(input, origin, final(self).sym_buf.records(), position + 1),
    ))]
    pub(super) fn tally_previous_literal(&mut self) -> bool {
        let literal = self.window.filled()[self.strstart - 1];
        #[cfg(verus_keep_ghost)]
        proof! {
            assert forall|input: Seq<u8>, position: nat|
                #[trigger] crate::encoder_match_prefix_specs::full_lz_window(input,
                    self.window.values(), self.strstart as nat, position, self.lookahead as nat)
                implies position > 0 && position <= input.len()
                    && input[position as int - 1] == literal by {
                crate::encoder_match_prefix_proofs::full_lz_previous(
                    input, self.window.values(), self.strstart as nat, position, self.lookahead as nat);
            }
        }
        self.tally_lit(literal)
    }

    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(sym_buf).valid(), old(sym_buf).storage_initialized(),
            old(sym_buf).filled_spec() + 6 <= old(sym_buf).capacity_spec(),
            storage::zero_tail(old(sym_buf).values(), old(sym_buf).filled_spec() as nat),
            old(l_desc).dyn_tree@[256].a == 1,
            frequency::frequency_sum(old(l_desc).dyn_tree@, 286)
                == old(sym_buf).filled_spec() / 3 + 1,
        ensures final(sym_buf).valid(), final(sym_buf).storage_initialized(),
            final(sym_buf).capacity_spec() == old(sym_buf).capacity_spec(),
            final(sym_buf).pointer_spec() == old(sym_buf).pointer_spec(),
            final(sym_buf).owns_storage() == old(sym_buf).owns_storage(),
            final(sym_buf).released() == old(sym_buf).released(),
            final(sym_buf).filled_spec() == old(sym_buf).filled_spec() + 3,
            final(sym_buf).filled_spec() + 3 <= final(sym_buf).capacity_spec(),
            final(sym_buf).records() == old(sym_buf).records().push((0u16, unmatched)),
            storage::valid_records(old(sym_buf).records())
                ==> storage::valid_records(final(sym_buf).records()),
            storage::zero_tail(final(sym_buf).values(), final(sym_buf).filled_spec() as nat),
            final(l_desc).stat_desc == old(l_desc).stat_desc,
            final(l_desc).max_code == old(l_desc).max_code,
            final(l_desc).dyn_tree@[256].a == 1,
            frequency::frequency_sum(final(l_desc).dyn_tree@, 286)
                == final(sym_buf).filled_spec() / 3 + 1,
            storage::literal_histogram(old(l_desc).dyn_tree@, old(sym_buf).records())
                ==> storage::literal_histogram(final(l_desc).dyn_tree@, final(sym_buf).records()),
            storage::length_histogram(old(l_desc).dyn_tree@, old(sym_buf).records())
                ==> storage::length_histogram(final(l_desc).dyn_tree@, final(sym_buf).records()),
            forall|distance: Seq<crate::Value>|
                #[trigger] storage::distance_histogram(distance, old(sym_buf).records())
                    ==> storage::distance_histogram(distance, final(sym_buf).records()),
            result == (final(sym_buf).filled_spec() == final(sym_buf).capacity_spec() - 3),
            !result ==> final(sym_buf).filled_spec() + 6 <= final(sym_buf).capacity_spec(),
            forall|input: Seq<u8>, origin: nat, position: nat|
                #[trigger] tokens::prefix(input, origin, old(sym_buf).records(), position)
                    && position < input.len() && input[position as int] == unmatched ==>
                    tokens::prefix(input, origin, final(sym_buf).records(), position + 1),
    ))]
    // This helper is to work around an ownership issue in algorithm/medium.
    pub(super) fn tally_lit_help(
        sym_buf: &mut SymBuf,
        l_desc: &mut TreeDesc<HEAP_SIZE>,
        unmatched: u8,
    ) -> bool {
        #[cfg(not(verus_keep_ghost))]
        const _VERIFY: () = {
            // Verify during compilation that even the largest possible value
            // of unmatched will fit within the expected range.
            assert!(
                u8::MAX as usize <= STD_MAX_MATCH - STD_MIN_MATCH,
                "tally_lit: bad literal"
            );
        };
        #[cfg(verus_keep_ghost)]
        proof! { assert(u8::MAX as usize <= STD_MAX_MATCH - STD_MIN_MATCH); }

        sym_buf.tally_lit(&mut l_desc.dyn_tree, unmatched)
    }
}

#[cfg(verus_keep_ghost)]
verus! {
impl<'a> State<'a> {
    // RFC mapping: DEFLATE (RFC 1951), sections 3.2.3-3.2.5 (blocks, stored bytes, and matches).
    // Models a matching input prefix of at most 258 bytes at an earlier position, with stricter
    // implementation window bounds.
    pub(super) open spec fn current_match(&self, length: usize, start: u16) -> bool {
        length <= 258 && length <= self.lookahead && (start as usize) < self.strstart
            && self.strstart - start <= self.w_size - MIN_LOOKAHEAD
            && crate::encoder_match_prefix_specs::matching(
                self.window.values().subrange(self.strstart as int, self.strstart as int + 258),
                self.window.values().subrange(start as int, start as int + 258), length as nat)
    }

    // RFC mapping: DEFLATE (RFC 1951), sections 3.2.3-3.2.5 (blocks, stored bytes, and matches).
    // Models a saved length-3-to-258 match at the preceding position for the non-normative lazy
    // search in section 4.
    pub(super) open spec fn deferred_match(&self) -> bool {
        3 <= self.prev_length <= 258 && 0 < self.strstart
            && self.match_start as int + 1 < self.strstart
            && self.prev_length as int <= self.lookahead as int + 1
            && self.strstart as int - 1 - self.match_start <= self.w_size - MIN_LOOKAHEAD
            && crate::encoder_match_prefix_specs::matching(
                self.window.values().subrange(self.strstart as int - 1, self.strstart as int + 257),
                self.window.values().subrange(self.match_start as int, self.match_start as int + 258),
                self.prev_length as nat)
    }

    // RFC mapping: DEFLATE (RFC 1951), sections 3.2.3-3.2.5 (blocks, stored bytes, and matches).
    // Internal initial block invariant: empty symbol storage and an initial frequency of one for
    // end-of-block symbol 256.
    pub(super) open spec fn block_initialized(&self) -> bool {
        self.sym_buf.valid() && self.sym_buf.storage_initialized()
            && self.sym_buf.filled_spec() == 0
            && storage::zero_tail(self.sym_buf.values(), 0)
            && self.sym_buf.records() == Seq::<(u16, u8)>::empty()
            && frequency::frequency_sum(self.l_desc.dyn_tree@, 286) == 1
            && frequency::frequency_sum(self.d_desc.dyn_tree@, 30) == 0
            && storage::literal_histogram(self.l_desc.dyn_tree@, self.sym_buf.records())
            && storage::length_histogram(self.l_desc.dyn_tree@, self.sym_buf.records())
            && storage::distance_histogram(self.d_desc.dyn_tree@, self.sym_buf.records())
            && self.opt_len == 0 && self.static_len == 0 && self.matches == 0
            && (forall|node: int| 0 <= node < 286 ==>
                #[trigger] self.l_desc.dyn_tree@[node].a == if node == 256 { 1int } else { 0int })
            && (forall|node: int| 0 <= node < 30 ==> #[trigger] self.d_desc.dyn_tree@[node].a == 0)
            && (forall|node: int| 0 <= node < 19 ==> #[trigger] self.bl_desc.dyn_tree@[node].a == 0)
    }

    #[verifier::prophetic]
    // RFC mapping: DEFLATE (RFC 1951), sections 3.2.3-3.2.5 (blocks, stored bytes, and matches).
    // Internal frame condition: only symbol storage, match count, and frequency trees can change
    // during match tallying.
    pub(super) open spec fn same_non_match_tally_state(&self, before: &Self) -> bool {
        Self {
            sym_buf: before.sym_buf, matches: before.matches,
            l_desc: before.l_desc, d_desc: before.d_desc, ..*self
        } == *before
            && self.l_desc.stat_desc == before.l_desc.stat_desc
            && self.d_desc.stat_desc == before.d_desc.stat_desc
            && self.l_desc.max_code == before.l_desc.max_code
            && self.d_desc.max_code == before.d_desc.max_code
    }

    // RFC mapping: DEFLATE (RFC 1951), sections 3.2.3-3.2.5 (blocks, stored bytes, and matches).
    // Internal tally precondition: room for symbol records, consistent frequencies, and a bounded
    // match window.
    pub(super) open spec fn token_tally_ready(&self) -> bool {
        self.sym_buf.valid() && self.sym_buf.storage_initialized()
            && self.sym_buf.filled_spec() + 6 <= self.sym_buf.capacity_spec()
            && storage::zero_tail(self.sym_buf.values(), self.sym_buf.filled_spec() as nat)
            && storage::valid_records(self.sym_buf.records())
            && self.l_desc.dyn_tree@[256].a == 1
            && frequency::frequency_sum(self.l_desc.dyn_tree@, 286)
                == self.sym_buf.filled_spec() / 3 + 1
            && frequency::frequency_sum(self.d_desc.dyn_tree@, 30)
                <= self.sym_buf.filled_spec() / 3
            && storage::literal_histogram(self.l_desc.dyn_tree@, self.sym_buf.records())
            && storage::length_histogram(self.l_desc.dyn_tree@, self.sym_buf.records())
            && storage::distance_histogram(self.d_desc.dyn_tree@, self.sym_buf.records())
            && MIN_LOOKAHEAD <= self.w_size <= 32768
    }

    #[verifier::prophetic]
    // RFC mapping: DEFLATE (RFC 1951), sections 3.2.3-3.2.5 (blocks, stored bytes, and matches).
    // Internal frame condition: preserves state outside tree, symbol, cost, and bit-writer fields.
    pub(super) open spec fn same_non_tree_state(&self, before: &Self) -> bool {
        Self {
            bit_writer: before.bit_writer, sym_buf: before.sym_buf,
            l_desc: before.l_desc, d_desc: before.d_desc, bl_desc: before.bl_desc,
            opt_len: before.opt_len, static_len: before.static_len, matches: before.matches,
            ..*self
        } == *before
    }

    // RFC mapping: DEFLATE (RFC 1951), sections 3.2.3-3.2.5 (blocks, stored bytes, and matches).
    // Internal one-call capacity condition for a stored payload and its five-byte aligned header
    // under section 3.2.4.
    pub(super) open spec fn stored_finish_fits(&self, available_in: u32, available_out: u32) -> bool {
        let payload = self.strstart as int - self.block_start + available_in;
        0 <= payload <= MAX_STORED && payload + 5 <= available_out
    }

    // RFC mapping: DEFLATE (RFC 1951), sections 3.2.3-3.2.5 (blocks, stored bytes, and matches).
    // Internal policy for selecting a buffered stored block and its final flag. Flush policy is not
    // an RFC requirement.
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

    // RFC mapping: DEFLATE (RFC 1951), sections 3.2.3-3.2.5 (blocks, stored bytes, and matches).
    // Internal policy for selecting a direct stored block that fits the output. Flush policy is not
    // an RFC requirement.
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
    // RFC mapping: DEFLATE (RFC 1951), sections 3.2.3-3.2.5 (blocks, stored bytes, and matches).
    // Internal frame condition: only the bit writer and block-start position can change.
    pub(super) open spec fn same_non_buffered_state(&self, before: &Self) -> bool {
        Self { bit_writer: before.bit_writer, block_start: before.block_start, ..*self } == *before
    }

    #[verifier::prophetic]
    // RFC mapping: DEFLATE (RFC 1951), sections 3.2.3-3.2.5 (blocks, stored bytes, and matches).
    // Internal frame condition: only the window and match counter can change.
    pub(super) open spec fn same_non_sliding_state(&self, before: &Self) -> bool {
        Self { window: before.window, matches: before.matches, ..*self } == *before
    }

    #[verifier::prophetic]
    // RFC mapping: DEFLATE (RFC 1951), sections 3.2.3-3.2.5 (blocks, stored bytes, and matches).
    // Internal frame condition: preserves every state field outside the bit writer.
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
    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).token_tally_ready(),
            1 <= dist, dist - 1 < old(self).w_size - MIN_LOOKAHEAD, len < 256,
        ensures final(self).same_non_match_tally_state(old(self)),
            final(self).sym_buf.valid(), final(self).sym_buf.storage_initialized(),
            final(self).sym_buf.capacity_spec() == old(self).sym_buf.capacity_spec(),
            final(self).sym_buf.pointer_spec() == old(self).sym_buf.pointer_spec(),
            final(self).sym_buf.owns_storage() == old(self).sym_buf.owns_storage(),
            final(self).sym_buf.released() == old(self).sym_buf.released(),
            final(self).sym_buf.filled_spec() == old(self).sym_buf.filled_spec() + 3,
            final(self).sym_buf.filled_spec() + 3 <= final(self).sym_buf.capacity_spec(),
            final(self).sym_buf.records()
                == old(self).sym_buf.records().push((dist as u16, len as u8)),
            storage::valid_records(final(self).sym_buf.records()),
            storage::zero_tail(final(self).sym_buf.values(), final(self).sym_buf.filled_spec() as nat),
            storage::literal_histogram(final(self).l_desc.dyn_tree@, final(self).sym_buf.records()),
            storage::length_histogram(final(self).l_desc.dyn_tree@, final(self).sym_buf.records()),
            storage::distance_histogram(final(self).d_desc.dyn_tree@, final(self).sym_buf.records()),
            final(self).l_desc.dyn_tree@[256].a == 1,
            frequency::frequency_sum(final(self).l_desc.dyn_tree@, 286)
                == final(self).sym_buf.filled_spec() / 3 + 1,
            frequency::frequency_sum(final(self).d_desc.dyn_tree@, 30)
                == frequency::frequency_sum(old(self).d_desc.dyn_tree@, 30) + 1,
            final(self).matches as int ==
                if old(self).matches < 255 { old(self).matches as int + 1 } else { 255 },
            result == (final(self).sym_buf.filled_spec() == final(self).sym_buf.capacity_spec() - 3),
            !result ==> final(self).token_tally_ready(),
            forall|input: Seq<u8>, origin: nat, position: nat|
                #[trigger] tokens::prefix(input, origin, old(self).sym_buf.records(), position)
                    && dist <= position && position + len + 3 <= input.len()
                    && input.take(position as int)
                        + crate::match_copy_specs::repeated(
                            input.take(position as int), dist as nat, len as nat + 3)
                        == input.take((position + len + 3) as int) ==>
                    tokens::prefix(input, origin, final(self).sym_buf.records(), (position + len + 3) as nat),
    ))]
    pub(super) fn tally_dist(&mut self, dist: usize, len: usize) -> bool {
        self.sym_buf.tally_match(
            &mut self.l_desc.dyn_tree,
            &mut self.d_desc.dyn_tree,
            &mut self.matches,
            self.w_size,
            dist,
            len,
        )
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).token_tally_ready(),
            old(self).window.valid(), old(self).window.storage_initialized(),
            old(self).prev_match as int + 1 < old(self).strstart,
            old(self).strstart as int + 257 <= old(self).window.capacity_spec(),
            old(self).strstart as int - 1 - old(self).prev_match <= old(self).w_size - MIN_LOOKAHEAD,
            3 <= old(self).prev_length <= 258,
            old(self).prev_length as int <= old(self).lookahead as int + 1,
        ensures final(self).same_non_match_tally_state(old(self)),
            final(self).sym_buf.valid(), final(self).sym_buf.storage_initialized(),
            final(self).sym_buf.capacity_spec() == old(self).sym_buf.capacity_spec(),
            final(self).sym_buf.pointer_spec() == old(self).sym_buf.pointer_spec(),
            final(self).sym_buf.owns_storage() == old(self).sym_buf.owns_storage(),
            final(self).sym_buf.released() == old(self).sym_buf.released(),
            final(self).sym_buf.filled_spec() == old(self).sym_buf.filled_spec() + 3,
            final(self).sym_buf.filled_spec() + 3 <= final(self).sym_buf.capacity_spec(),
            final(self).sym_buf.records() == old(self).sym_buf.records().push(
                ((old(self).strstart - 1 - old(self).prev_match) as u16,
                    (old(self).prev_length - 3) as u8)),
            storage::valid_records(final(self).sym_buf.records()),
            storage::zero_tail(final(self).sym_buf.values(), final(self).sym_buf.filled_spec() as nat),
            storage::literal_histogram(final(self).l_desc.dyn_tree@, final(self).sym_buf.records()),
            storage::length_histogram(final(self).l_desc.dyn_tree@, final(self).sym_buf.records()),
            storage::distance_histogram(final(self).d_desc.dyn_tree@, final(self).sym_buf.records()),
            final(self).l_desc.dyn_tree@[256].a == 1,
            frequency::frequency_sum(final(self).l_desc.dyn_tree@, 286)
                == final(self).sym_buf.filled_spec() / 3 + 1,
            frequency::frequency_sum(final(self).d_desc.dyn_tree@, 30)
                == frequency::frequency_sum(old(self).d_desc.dyn_tree@, 30) + 1,
            final(self).matches as int ==
                if old(self).matches < 255 { old(self).matches as int + 1 } else { 255 },
            result == (final(self).sym_buf.filled_spec() == final(self).sym_buf.capacity_spec() - 3),
            !result ==> final(self).token_tally_ready(),
            forall|input: Seq<u8>, origin: nat, position: nat|
                crate::encoder_match_prefix_specs::full_lz_window(input,
                    old(self).window.values(), old(self).strstart as nat, position + 1, old(self).lookahead as nat)
                    && #[trigger] tokens::prefix(input, origin, old(self).sym_buf.records(), position)
                    && crate::encoder_match_prefix_specs::matching(
                        old(self).window.values().subrange(old(self).strstart as int - 1, old(self).strstart as int + 257),
                        old(self).window.values().subrange(old(self).prev_match as int, old(self).prev_match as int + 258),
                        old(self).prev_length as nat)
                    ==> tokens::prefix(input, origin, final(self).sym_buf.records(),
                        position + old(self).prev_length as nat),
    ))]
    pub(super) fn tally_previous_match(&mut self) -> bool {
        #[cfg(verus_keep_ghost)]
        proof! {
            self.window.storage_values();
            assert forall|input: Seq<u8>, position: nat|
                #[trigger] crate::encoder_match_prefix_specs::full_lz_window(input,
                    self.window.values(), self.strstart as nat, position, self.lookahead as nat)
                && crate::encoder_match_prefix_specs::matching(
                    self.window.values().subrange(self.strstart as int - 1, self.strstart as int + 257),
                    self.window.values().subrange(self.prev_match as int, self.prev_match as int + 258),
                    self.prev_length as nat)
                implies position > 0
                    && 0 < self.strstart as int - 1 - self.prev_match <= position - 1
                    && input.take((position - 1) as int)
                        + crate::match_copy_specs::repeated(input.take((position - 1) as int),
                            (self.strstart - 1 - self.prev_match) as nat, self.prev_length as nat)
                        == input.take((position - 1 + self.prev_length) as int) by {
                crate::encoder_match_prefix_proofs::full_lz_previous_match(
                    input, self.window.values(), self.strstart as nat, position, self.lookahead as nat,
                    self.prev_match as nat, self.prev_length as nat);
            }
        }
        self.tally_dist(
            self.strstart - 1 - self.prev_match as usize,
            self.prev_length as usize - STD_MIN_MATCH,
        )
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.w_size > 0,
        ensures result as int == self.w_size as int - 1, result < self.w_size,
    ))]
    pub(super) fn w_mask(&self) -> usize {
        self.w_size - 1
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.w_size >= MIN_LOOKAHEAD,
        ensures result as int + MIN_LOOKAHEAD == self.w_size,
    ))]
    pub(super) fn max_dist(&self) -> usize {
        self.w_size - MIN_LOOKAHEAD
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).window.valid(), count <= old(self).lookahead,
            old(self).strstart as int + old(self).lookahead <= old(self).window.capacity_spec(),
        ensures final(self).strstart as int == old(self).strstart as int + count,
            final(self).lookahead as int == old(self).lookahead as int - count,
            (Self { strstart: old(self).strstart, lookahead: old(self).lookahead, ..*final(self) }) == *old(self),
            forall|input: Seq<u8>, position: nat|
                #[trigger] crate::encoder_match_prefix_specs::full_lz_window(input,
                    old(self).window.values(), old(self).strstart as nat, position, old(self).lookahead as nat)
                ==> crate::encoder_match_prefix_specs::full_lz_window(input,
                    final(self).window.values(), final(self).strstart as nat,
                    position + count as nat, final(self).lookahead as nat),
    ))]
    pub(super) fn advance_match_input(&mut self, count: usize) {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost window = self.window.values();
            let ghost start = self.strstart;
            let ghost lookahead = self.lookahead;
        }
        self.strstart += count;
        self.lookahead -= count;
        #[cfg(verus_keep_ghost)]
        proof! {
            assert forall|input: Seq<u8>, position: nat|
                #[trigger] crate::encoder_match_prefix_specs::full_lz_window(
                    input, window, start as nat, position, lookahead as nat)
                implies crate::encoder_match_prefix_specs::full_lz_window(
                    input, self.window.values(), self.strstart as nat,
                    position + count as nat, self.lookahead as nat) by {
                crate::encoder_match_prefix_proofs::full_lz_advance(
                    input, window, start as nat, position, lookahead as nat, count as nat);
            }
        }
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).window.valid(), old(self).lookahead > 0,
            old(self).strstart as int + old(self).lookahead <= old(self).window.capacity_spec(),
            length <= STD_MAX_MATCH,
            length >= STD_MIN_MATCH ==>
                old(self).current_match(length, old(self).match_start),
        ensures final(self).prev_length == length,
            final(self).strstart as int == old(self).strstart as int + 1,
            final(self).lookahead as int + 1 == old(self).lookahead,
            (Self { prev_length: old(self).prev_length, strstart: old(self).strstart,
                lookahead: old(self).lookahead, ..*final(self) }) == *old(self),
            length >= STD_MIN_MATCH ==> final(self).deferred_match(),
            forall|input: Seq<u8>, position: nat|
                #[trigger] crate::encoder_match_prefix_specs::full_lz_window(input,
                    old(self).window.values(), old(self).strstart as nat, position, old(self).lookahead as nat)
                ==> crate::encoder_match_prefix_specs::full_lz_window(input,
                    final(self).window.values(), final(self).strstart as nat,
                    position + 1, final(self).lookahead as nat),
    ))]
    pub(super) fn defer_match_input(&mut self, length: usize) {
        self.prev_length = length as u16;
        self.advance_match_input(1);
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result < HASH_SIZE,
            match self.hash_calc_variant {
                HashCalcVariant::Standard =>
                    result as nat == ((val as nat * 2654435761) % 4294967296) / 65536,
                HashCalcVariant::Roll => result < 32768
                    && result == ((h << 5u32) ^ val) & 32767u32,
            },
    ))]
    pub(super) fn update_hash(&self, h: u32, val: u32) -> u32 {
        match self.hash_calc_variant {
            HashCalcVariant::Standard => hash_value::standard_index(val),
            HashCalcVariant::Roll => hash_value::rolling_index(h, val),
        }
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).head.valid(), old(self).prev.valid(),
            0 < old(self).w_size <= old(self).prev.capacity_spec(),
            old(self).window.valid(), old(self).window.storage_initialized(),
            match old(self).hash_calc_variant {
                HashCalcVariant::Standard => string as int + 4 <= old(self).window.capacity_spec(),
                HashCalcVariant::Roll => string as int + 3 <= old(self).window.capacity_spec(),
            },
        ensures match old(self).hash_calc_variant {
            HashCalcVariant::Standard => hash_calc::standard_inserted(old(self), final(self), string,
                hash_calc::standard_word(old(self).window.values(), string), result),
            HashCalcVariant::Roll => hash_calc::rolling_inserted(old(self), final(self), string, result),
        },
    ))]
    pub(super) fn quick_insert_string(&mut self, string: usize) -> u16 {
        match self.hash_calc_variant {
            HashCalcVariant::Standard => StandardHashCalc::quick_insert_string(self, string),
            HashCalcVariant::Roll => RollHashCalc::quick_insert_string(self, string),
        }
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).head.valid(), old(self).prev.valid(),
            0 < old(self).w_size <= old(self).prev.capacity_spec(),
            old(self).window.valid(), old(self).window.storage_initialized(),
            old(self).window.capacity_spec() <= 65536,
            match old(self).hash_calc_variant {
                HashCalcVariant::Standard => string <= old(self).window.capacity_spec()
                    && count <= usize::MAX - 3,
                HashCalcVariant::Roll => string as int + count + 2 <= old(self).window.capacity_spec(),
            },
        ensures match old(self).hash_calc_variant {
            HashCalcVariant::Standard =>
                hash_calc::standard_batch_inserted(old(self), final(self), string, count),
            HashCalcVariant::Roll =>
                hash_calc::rolling_batch_inserted(old(self), final(self), string, count),
        },
    ))]
    pub(super) fn insert_string(&mut self, string: usize, count: usize) {
        match self.hash_calc_variant {
            HashCalcVariant::Standard => StandardHashCalc::insert_string(self, string, count),
            HashCalcVariant::Roll => RollHashCalc::insert_string(self, string, count),
        }
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).head.valid(), old(self).prev.valid(),
            0 < old(self).w_size <= old(self).prev.capacity_spec(),
            old(self).window.valid(), old(self).window.storage_initialized(),
            old(self).strstart as int + STD_MAX_MATCH + 2 <= old(self).window.capacity_spec() <= 65536,
            old(self).strstart as int + old(self).lookahead <= old(self).window.capacity_spec(),
            3 <= old(self).prev_length <= 258,
            old(self).prev_length as int - 1 <= old(self).lookahead,
            max_insert as int == old(self).strstart as int + old(self).lookahead - STD_MIN_MATCH,
        ensures hash_calc::hash_storage(old(self), final(self)),
            (Self {
                head: old(self).head, prev: old(self).prev, ins_h: old(self).ins_h,
                strstart: old(self).strstart, lookahead: old(self).lookahead,
                prev_length: old(self).prev_length, match_available: old(self).match_available,
                ..*final(self)
            }) == *old(self),
            final(self).strstart as int == old(self).strstart as int + old(self).prev_length - 1,
            final(self).lookahead as int == old(self).lookahead as int - old(self).prev_length + 1,
            final(self).prev_length == 0, !final(self).match_available,
            ({
                let count = if max_insert > old(self).strstart {
                    vstd::math::min(old(self).prev_length as int - 2, max_insert as int - old(self).strstart) as nat
                } else { 0nat };
                match old(self).hash_calc_variant {
                    HashCalcVariant::Standard =>
                        final(self).ins_h == old(self).ins_h
                        && (final(self).head.values(), final(self).prev.values()) == super::hash_batch::prefix(
                            old(self).window.values(), old(self).strstart as int + 1,
                            (old(self).w_size - 1) as usize, old(self).head.values(), old(self).prev.values(), count),
                    HashCalcVariant::Roll =>
                        (final(self).head.values(), final(self).prev.values(), final(self).ins_h)
                            == super::hash_roll_batch::prefix(old(self).window.values(),
                                old(self).strstart as int + 1, (old(self).w_size - 1) as usize,
                                old(self).head.values(), old(self).prev.values(), old(self).ins_h, count),
                }
            }),
            forall|input: Seq<u8>, position: nat|
                #[trigger] crate::encoder_match_prefix_specs::full_lz_window(input,
                    old(self).window.values(), old(self).strstart as nat, position, old(self).lookahead as nat)
                ==> crate::encoder_match_prefix_specs::full_lz_window(input,
                    final(self).window.values(), final(self).strstart as nat,
                    (position + old(self).prev_length - 1) as nat, final(self).lookahead as nat),
    ))]
    pub(super) fn finish_previous_match(&mut self, max_insert: usize) {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost window = self.window.values();
            let ghost start = self.strstart;
            let ghost lookahead = self.lookahead;
            let ghost length = self.prev_length;
        }
        self.prev_length -= 1;
        self.lookahead -= self.prev_length as usize;
        let mov_fwd = self.prev_length as usize - 1;
        if max_insert > self.strstart {
            let insert_cnt = Ord::min(mov_fwd, max_insert - self.strstart);
            self.insert_string(self.strstart + 1, insert_cnt);
        } else {
            #[cfg(verus_keep_ghost)]
            proof! {
                reveal_with_fuel(super::hash_batch::prefix, 1);
                reveal_with_fuel(super::hash_roll_batch::prefix, 1);
            }
        }
        self.prev_length = 0;
        self.match_available = false;
        self.strstart += mov_fwd + 1;
        #[cfg(verus_keep_ghost)]
        proof! {
            assert forall|input: Seq<u8>, position: nat|
                #[trigger] crate::encoder_match_prefix_specs::full_lz_window(
                    input, window, start as nat, position, lookahead as nat)
                implies crate::encoder_match_prefix_specs::full_lz_window(
                    input, self.window.values(), self.strstart as nat,
                    (position + length - 1) as nat, self.lookahead as nat) by {
                crate::encoder_match_prefix_proofs::full_lz_advance(
                    input, window, start as nat, position, lookahead as nat, (length - 1) as nat);
            }
        }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires storage.pending.valid(),
        ensures result.window == storage.window, result.prev == storage.prev,
            result.head == storage.head, result.sym_buf == storage.sym_buf,
            result.bit_writer.pending == storage.pending,
            result.bit_writer.bit_buffer == self.bit_writer.bit_buffer,
            result.bit_writer.bits_valid == self.bit_writer.bits_valid,
            result.bit_writer.bits_used == self.bit_writer.bits_used,
            result.allocation_start == storage.allocation_start,
            result.total_allocation_size == storage.total_allocation_size,
            result.gzhead.is_none(),
            (Self {
                window: self.window, prev: self.prev, head: self.head,
                sym_buf: self.sym_buf, bit_writer: self.bit_writer,
                allocation_start: self.allocation_start,
                total_allocation_size: self.total_allocation_size,
                gzhead: self.gzhead, ..result
            }) == *self,
    ))]
    pub(super) fn clone_with_storage(&self, storage: StateStorage<'a>) -> Self {
        let mut bit_writer = BitWriter::from_pending(storage.pending);
        bit_writer.bit_buffer = self.bit_writer.bit_buffer;
        bit_writer.bits_valid = self.bit_writer.bits_valid;
        bit_writer.bits_used = self.bit_writer.bits_used;
        Self {
            status: self.status,
            bit_writer,
            last_flush: self.last_flush,
            wrap: self.wrap,
            strategy: self.strategy,
            level: self.level,
            good_match: self.good_match,
            nice_match: self.nice_match,
            l_desc: self.l_desc.copy_for_state(),
            d_desc: self.d_desc.copy_for_state(),
            bl_desc: self.bl_desc.copy_for_state(),
            prev_match: self.prev_match,
            match_available: self.match_available,
            strstart: self.strstart,
            match_start: self.match_start,
            prev_length: self.prev_length,
            max_chain_length: self.max_chain_length,
            max_lazy_match: self.max_lazy_match,
            block_start: self.block_start,
            block_open: self.block_open,
            window: storage.window,
            sym_buf: storage.sym_buf,
            lit_bufsize: self.lit_bufsize,
            window_size: self.window_size,
            matches: self.matches,
            opt_len: self.opt_len,
            static_len: self.static_len,
            insert: self.insert,
            w_size: self.w_size,
            lookahead: self.lookahead,
            prev: storage.prev,
            head: storage.head,
            ins_h: self.ins_h,
            hash_calc_variant: self.hash_calc_variant,
            crc_fold: self.crc_fold,
            gzhead: None,
            gzindex: self.gzindex,
            allocation_start: storage.allocation_start,
            total_allocation_size: storage.total_allocation_size,
            _cache_line_0: (),
            _cache_line_1: (),
            _cache_line_2: (),
            _cache_line_3: (),
            _padding_0: self._padding_0,
        }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires storage.pending.valid(),
        ensures
            result.window == storage.window, result.prev == storage.prev,
            result.head == storage.head, result.sym_buf == storage.sym_buf,
            result.bit_writer.valid(), result.bit_writer.pending == storage.pending,
            result.bit_writer.bit_buffer == 0, result.bit_writer.bits_valid == 0,
            result.bit_writer.bits_used == 0,
            result.w_size == w_size, result.lit_bufsize == lit_bufsize,
            result.level == level, result.wrap == wrap, result.strategy == strategy,
            result.status == Status::Init, result.last_flush == 0,
            result.strstart == 0, result.block_start == 0, result.block_open == 0,
            result.window_size == 0, result.insert == 0, result.matches == 0,
            result.opt_len == 0, result.static_len == 0, result.lookahead == 0,
            result.ins_h == 0, result.max_chain_length == 0, result.max_lazy_match == 0,
            result.good_match == 0, result.nice_match == 0,
            result.match_start == 0, result.prev_match == 0, !result.match_available,
            result.prev_length == 0, result.hash_calc_variant == HashCalcVariant::Standard,
            result.gzhead.is_none(), result.gzindex == 0, result.crc_fold == crc_fold,
            result.allocation_start == storage.allocation_start,
            result.total_allocation_size == storage.total_allocation_size,
            result.l_desc.max_code == 0, result.d_desc.max_code == 0, result.bl_desc.max_code == 0,
    ))]
    pub(super) fn from_allocated_storage(
        storage: StateStorage<'a>,
        w_size: usize,
        lit_bufsize: usize,
        level: i8,
        wrap: i8,
        strategy: Strategy,
        crc_fold: crate::crc32::Crc32Fold,
    ) -> Self {
        Self {
            status: Status::Init,
            w_size,
            window: storage.window,
            prev: storage.prev,
            head: storage.head,
            bit_writer: BitWriter::from_pending(storage.pending),
            lit_bufsize,
            sym_buf: storage.sym_buf,
            level,
            strategy,
            last_flush: 0,
            wrap,
            strstart: 0,
            block_start: 0,
            block_open: 0,
            window_size: 0,
            insert: 0,
            matches: 0,
            opt_len: 0,
            static_len: 0,
            lookahead: 0,
            ins_h: 0,
            max_chain_length: 0,
            max_lazy_match: 0,
            good_match: 0,
            nice_match: 0,
            l_desc: TreeDesc::empty(),
            d_desc: TreeDesc::empty(),
            bl_desc: TreeDesc::empty(),
            crc_fold,
            gzhead: None,
            gzindex: 0,
            match_start: 0,
            prev_match: 0,
            match_available: false,
            prev_length: 0,
            allocation_start: storage.allocation_start,
            total_allocation_size: storage.total_allocation_size,
            hash_calc_variant: HashCalcVariant::Standard,
            _cache_line_0: (),
            _cache_line_1: (),
            _cache_line_2: (),
            _cache_line_3: (),
            _padding_0: [0; 16],
        }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).w_size <= usize::MAX / 2,
        ensures final(self).window_size == 2 * old(self).w_size,
            (Self { window_size: old(self).window_size, ..*final(self) }) == *old(self),
    ))]
    pub(super) fn initialize_window_size(&mut self) {
        self.window_size = 2 * self.w_size;
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires 0 <= level <= 9,
        ensures final(self).level == level,
            final(self).good_match == super::level_config::parameters(level as int).0,
            final(self).max_lazy_match == super::level_config::parameters(level as int).1,
            final(self).nice_match == super::level_config::parameters(level as int).2,
            final(self).max_chain_length == super::level_config::parameters(level as int).3,
            final(self).hash_calc_variant
                == if level == 9 { HashCalcVariant::Roll } else { HashCalcVariant::Standard },
            (Self {
                level: old(self).level, good_match: old(self).good_match,
                max_lazy_match: old(self).max_lazy_match, nice_match: old(self).nice_match,
                max_chain_length: old(self).max_chain_length,
                hash_calc_variant: old(self).hash_calc_variant, ..*final(self)
            }) == *old(self),
    ))]
    pub(super) fn configure_level(&mut self, level: i8) {
        let config = super::level_config::get(level);
        self.max_lazy_match = config.max_lazy;
        self.good_match = config.good_length;
        self.nice_match = config.nice_length;
        self.max_chain_length = config.max_chain;
        self.hash_calc_variant = HashCalcVariant::for_max_chain_length(self.max_chain_length);
        self.level = level;
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).head.valid(), old(self).w_size <= usize::MAX / 2,
            0 <= old(self).level <= 9,
        ensures final(self).window_size == 2 * old(self).w_size,
            final(self).strstart == 0, final(self).block_start == 0,
            final(self).lookahead == 0, final(self).insert == 0,
            final(self).prev_length == 0, !final(self).match_available,
            final(self).match_start == 0, final(self).ins_h == 0,
            final(self).good_match == super::level_config::parameters(old(self).level as int).0,
            final(self).max_lazy_match == super::level_config::parameters(old(self).level as int).1,
            final(self).nice_match == super::level_config::parameters(old(self).level as int).2,
            final(self).max_chain_length == super::level_config::parameters(old(self).level as int).3,
            final(self).hash_calc_variant == if old(self).level == 9 {
                HashCalcVariant::Roll
            } else { HashCalcVariant::Standard },
            final(self).head.valid(),
            final(self).head.pointer_spec() == old(self).head.pointer_spec(),
            final(self).head.owns_storage() == old(self).head.owns_storage(),
            final(self).head.released() == old(self).head.released(),
            forall|i: int| 0 <= i < HASH_SIZE ==>
                #[trigger] final(self).head.contents()[i] == vstd::raw_ptr::MemContents::Init(0u16),
            (Self {
                head: old(self).head, window_size: old(self).window_size,
                strstart: old(self).strstart, block_start: old(self).block_start,
                lookahead: old(self).lookahead, insert: old(self).insert,
                prev_length: old(self).prev_length, match_available: old(self).match_available,
                match_start: old(self).match_start, ins_h: old(self).ins_h,
                good_match: old(self).good_match, max_lazy_match: old(self).max_lazy_match,
                nice_match: old(self).nice_match, max_chain_length: old(self).max_chain_length,
                hash_calc_variant: old(self).hash_calc_variant, ..*final(self)
            }) == *old(self),
    ))]
    pub(super) fn initialize_match_state(&mut self) {
        self.initialize_window_size();
        self.head.clear();
        self.configure_level(self.level);
        self.reset_match_positions();
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        ensures final(self).strstart == 0, final(self).block_start == 0,
            final(self).lookahead == 0, final(self).insert == 0,
            final(self).prev_length == 0, !final(self).match_available,
            final(self).match_start == 0, final(self).ins_h == 0,
            (Self {
                strstart: old(self).strstart, block_start: old(self).block_start,
                lookahead: old(self).lookahead, insert: old(self).insert,
                prev_length: old(self).prev_length, match_available: old(self).match_available,
                match_start: old(self).match_start, ins_h: old(self).ins_h, ..*final(self)
            }) == *old(self),
    ))]
    pub(super) fn reset_match_positions(&mut self) {
        self.strstart = 0;
        self.block_start = 0;
        self.lookahead = 0;
        self.insert = 0;
        self.prev_length = 0;
        self.match_available = false;
        self.match_start = 0;
        self.ins_h = 0;
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).sym_buf.valid(), old(self).bit_writer.pending.valid(),
        ensures final(self).same_non_tree_state(old(self)), final(self).block_initialized(),
            final(self).bit_writer.valid(),
            final(self).bit_writer.pending == old(self).bit_writer.pending,
            final(self).bit_writer.bit_buffer == 0, final(self).bit_writer.bits_valid == 0,
            final(self).bit_writer.bits_used == 0,
            final(self).sym_buf.pointer_spec() == old(self).sym_buf.pointer_spec(),
            final(self).sym_buf.capacity_spec() == old(self).sym_buf.capacity_spec(),
            final(self).sym_buf.owns_storage() == old(self).sym_buf.owns_storage(),
            final(self).sym_buf.released() == old(self).sym_buf.released(),
            crate::static_tree_desc::literal_ready(final(self).l_desc.stat_desc),
            crate::static_tree_desc::distance_ready(final(self).d_desc.stat_desc),
            crate::static_tree_desc::code_lengths_ready(final(self).bl_desc.stat_desc),
            final(self).l_desc.max_code == old(self).l_desc.max_code,
            final(self).d_desc.max_code == old(self).d_desc.max_code,
            final(self).bl_desc.max_code == old(self).bl_desc.max_code,
    ))]
    pub(super) fn zng_tr_init(&mut self) {
        #[cfg(verus_keep_ghost)]
        proof! { crate::bit_flush_proofs::zero_clean(); }
        self.l_desc.stat_desc = &StaticTreeDesc::L;

        self.d_desc.stat_desc = &StaticTreeDesc::D;

        self.bl_desc.stat_desc = &StaticTreeDesc::BL;

        self.bit_writer.bit_buffer = 0;
        self.bit_writer.bits_valid = 0;
        self.bit_writer.bits_used = 0;

        #[cfg(feature = "ZLIB_DEBUG")]
        {
            self.bit_writer.compressed_len = 0;
            self.bit_writer.bits_sent = 0;
        }

        // Initialize the first block of the first file:
        self.init_block();
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).sym_buf.valid(),
        ensures final(self).same_non_tree_state(old(self)), final(self).block_initialized(),
            final(self).bit_writer == old(self).bit_writer,
            final(self).sym_buf.pointer_spec() == old(self).sym_buf.pointer_spec(),
            final(self).sym_buf.capacity_spec() == old(self).sym_buf.capacity_spec(),
            final(self).sym_buf.owns_storage() == old(self).sym_buf.owns_storage(),
            final(self).sym_buf.released() == old(self).sym_buf.released(),
            final(self).l_desc.stat_desc == old(self).l_desc.stat_desc,
            final(self).d_desc.stat_desc == old(self).d_desc.stat_desc,
            final(self).bl_desc.stat_desc == old(self).bl_desc.stat_desc,
            final(self).l_desc.max_code == old(self).l_desc.max_code,
            final(self).d_desc.max_code == old(self).d_desc.max_code,
            final(self).bl_desc.max_code == old(self).bl_desc.max_code,
    ))]
    /// Initializes a new block.
    pub(super) fn init_block(&mut self) {
        self.sym_buf.initialize_state_block(
            &mut self.l_desc.dyn_tree,
            &mut self.d_desc.dyn_tree,
            &mut self.bl_desc.dyn_tree,
            &mut self.opt_len,
            &mut self.static_len,
            &mut self.matches,
        );
    }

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
