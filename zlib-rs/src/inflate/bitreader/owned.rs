#[cfg(not(verus_keep_ghost))]
use super::{
    super::{
        block_start,
        header_state::{Mode, Table},
        header_tables, payload_distance, payload_distance_extra, payload_extra, payload_state,
        reset_state, stored_start, wrapper_word, zlib_header,
    },
    buffer, input, sync_buffer,
};
#[cfg(verus_keep_ghost)]
use crate::{
    bit_proofs, bit_specs, bitreader as sync_buffer, block_start, buffer,
    header_state::{Mode, Table},
    header_tables, payload_distance, payload_distance_extra, payload_extra, payload_state,
    reader_input as input, reader_state_proofs, reset_state, stored_start, wrapper_word,
    zlib_header,
};
use crate::{Code, ReturnCode};
use core::marker::PhantomData;
#[cfg(verus_keep_ghost)]
use vstd::{prelude::*, raw_slice::PointsToSlice};

#[cfg_attr(verus_keep_ghost, verus_verify)]
#[cfg_attr(not(verus_keep_ghost), derive(Debug))]
#[derive(Clone, Copy)]
pub(crate) struct BitReader<'a> {
    pub(super) ptr: *const u8,
    pub(super) end: *const u8,
    pub(super) bit_buffer: u64,
    pub(super) bits_used: u8,
    pub(super) _marker: PhantomData<&'a [u8]>,
    #[cfg(verus_keep_ghost)]
    start: Ghost<nat>,
    #[cfg(verus_keep_ghost)]
    origin: Ghost<nat>,
    #[cfg(verus_keep_ghost)]
    permission: Tracked<Option<&'a PointsToSlice<u8>>>,
}

#[cfg(verus_keep_ghost)]
verus! {
impl<'a> BitReader<'a> {
    // RFC mapping: DEFLATE (RFC 1951), section 3.1.1 (packing bits into bytes).
    // Internal reader invariant: pointer range, input permissions, consumed history, and a cache of
    // at most 64 bits.
    pub closed spec fn valid(&self) -> bool {
        self.origin@ <= self.start@
            && self.ptr.addr() <= self.end.addr()
            && self.ptr@.provenance == self.end@.provenance
            && input::readable(self.ptr, self.remaining() as usize, self.start@, self.permission@)
            && (self.consumed() > 0 ==> self.permission@.is_some()
                && self.permission@.unwrap().matches_range(
                    self.ptr as *mut u8, self.start@, self.remaining())
                && self.permission@.unwrap().initialized(
                    self.origin@, self.consumed() + self.remaining()))
            && self.bits_used <= 64
    }

    // RFC mapping: DEFLATE (RFC 1951), section 3.1.1 (packing bits into bytes).
    // Internal count of input bytes between the current pointer and the end pointer.
    pub closed spec fn remaining(&self) -> nat {
        (self.end.addr() as int - self.ptr.addr() as int) as nat
    }

    // RFC mapping: DEFLATE (RFC 1951), section 3.1.1 (packing bits into bytes).
    // Models the unread source bytes.
    pub closed spec fn source(&self) -> Seq<u8> {
        input::bytes(self.remaining() as usize, self.start@, self.permission@)
    }

    // RFC mapping: DEFLATE (RFC 1951), section 3.1.1 (packing bits into bytes).
    // Internal model of the current input address.
    pub closed spec fn pointer(&self) -> *const u8 { self.ptr }
    // RFC mapping: DEFLATE (RFC 1951), section 3.1.1 (packing bits into bytes).
    // Internal model of the end of the input range.
    pub closed spec fn end_pointer(&self) -> *const u8 { self.end }
    // RFC mapping: DEFLATE (RFC 1951), section 3.1.1 (packing bits into bytes).
    // Internal condition that the reader no longer holds an input permission.
    pub closed spec fn input_retired(&self) -> bool { self.permission@.is_none() }
    // RFC mapping: DEFLATE (RFC 1951), section 3.1.1 (packing bits into bytes).
    // Internal cached word that holds packed input bits.
    pub closed spec fn word(&self) -> u64 { self.bit_buffer }
    // RFC mapping: DEFLATE (RFC 1951), section 3.1.1 (packing bits into bytes).
    // Internal number of cached input bits.
    pub closed spec fn count(&self) -> u8 { self.bits_used }
    // RFC mapping: DEFLATE (RFC 1951), section 3.1.1 (packing bits into bytes).
    // Internal count of source bytes consumed since the input origin.
    pub closed spec fn consumed(&self) -> nat { (self.start@ - self.origin@) as nat }

    // RFC mapping: DEFLATE (RFC 1951), section 3.1.1 (packing bits into bytes).
    // Models the original input range, including consumed and remaining bytes.
    pub closed spec fn original_input(&self) -> Seq<u8> {
        if self.consumed() + self.remaining() == 0 { Seq::empty() }
        else { self.permission@.unwrap().values(self.origin@, self.consumed() + self.remaining()) }
    }

    pub proof fn input_frame(&self)
        requires self.valid(),
        ensures self.original_input().len() == self.consumed() + self.remaining(),
            self.source() == self.original_input().skip(self.consumed() as int),
            self.consumed() <= self.pointer().addr(),
            self.original_input().len() <= usize::MAX, self.count() <= 64,
    {
        assert(self.source() =~= self.original_input().skip(self.consumed() as int));
    }

    // RFC mapping: DEFLATE (RFC 1951), section 3.1.1 (packing bits into bytes).
    // Internal condition that cached whole bytes match previously consumed input and can be
    // returned without rewinding before the origin.
    pub open spec fn rewind_ready(&self) -> bool {
        self.valid() && self.count() as nat / 8 <= self.consumed()
            && bit_specs::buffered_bits(self.word(), self.count()).skip(self.count() as int % 8)
                == bit_specs::input_bits(self.original_input()).subrange(
                    8 * (self.consumed() as int - self.count() as int / 8),
                    8 * self.consumed() as int)
    }

    // RFC mapping: DEFLATE (RFC 1951), section 3.1.1 (packing bits into bytes).
    // Internal relation between the cached bit suffix and the remaining source bits.
    pub open spec fn cache_valid(&self) -> bool {
        self.valid() && bit_specs::cached_suffix(self.word(), self.count(),
            bit_specs::input_bits(self.source()))
    }

    // RFC mapping: DEFLATE (RFC 1951), section 3.1.1 (packing bits into bytes).
    // Internal cached-suffix condition with no following source bits.
    pub open spec fn clean_cache(&self) -> bool {
        bit_specs::cached_suffix(self.word(), self.count(), Seq::empty())
    }
}
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl<'a> BitReader<'a> {
    /// # Safety
    ///
    /// The returned reader retains only raw input metadata and cached bits.
    /// Replace its input before accessing storage through the returned reader.
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(),
        ensures result.input_retired(),
            result.pointer() == self.pointer(), result.end_pointer() == self.end_pointer(),
            result.word() == self.word(), result.count() == self.count(),
            result.remaining() == self.remaining(), result.consumed() == self.consumed(),
            result.clean_cache() == self.clean_cache(),
            result.remaining() > 0 ==> !result.valid(),
    ))]
    #[cfg_attr(not(any(test, verus_keep_ghost)), expect(dead_code))]
    pub unsafe fn retire<'b>(self) -> BitReader<'b> {
        BitReader {
            ptr: self.ptr,
            end: self.end,
            bit_buffer: self.bit_buffer,
            bits_used: self.bits_used,
            _marker: PhantomData,
            #[cfg(verus_keep_ghost)]
            start: self.start,
            #[cfg(verus_keep_ghost)]
            origin: self.origin,
            #[cfg(verus_keep_ghost)]
            permission: verus_exec_expr!(Tracked(None)),
        }
    }

    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires slice.len() == 0,
        ensures result.valid(), result.cache_valid(), result.clean_cache(),
            result.remaining() == 0, result.consumed() == 0,
            result.source() == Seq::<u8>::empty(),
            result.original_input() == Seq::<u8>::empty(),
            result.pointer().addr() != 0, result.count() == 0, result.word() == 0,
    ))]
    pub fn new(slice: &'a [u8]) -> Self {
        let ptr = slice.as_ptr();
        let end = ptr.wrapping_add(slice.len());
        let mut bit_buffer = 0;
        let mut bits_used = 0;
        buffer::reset_bits(&mut bit_buffer, &mut bits_used);
        #[cfg(verus_keep_ghost)]
        proof! {
            vstd::arithmetic::div_mod::lemma_small_mod(ptr.addr() as nat, usize::MAX as nat + 1);
            assert(end.addr() == ptr.addr());
            assert(end@.provenance == ptr@.provenance);
        }
        Self {
            ptr,
            end,
            bit_buffer,
            bits_used,
            _marker: PhantomData,
            #[cfg(verus_keep_ghost)]
            start: verus_exec_expr!(Ghost(0)),
            #[cfg(verus_keep_ghost)]
            origin: verus_exec_expr!(Ghost(0)),
            #[cfg(verus_keep_ghost)]
            permission: verus_exec_expr!(Tracked(None)),
        }
    }

    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result.valid(), result.cache_valid(), result.clean_cache(), result.remaining() == 0,
            result.source() == Seq::<u8>::empty(), result.count() == 0, result.word() == 0,
    ))]
    pub(super) fn empty() -> Self {
        let mut ptr = core::ptr::null();
        let mut end = ptr;
        let mut word = 0;
        let mut count = 0;
        reset_state::reader(&mut ptr, &mut end, &mut word, &mut count);
        Self {
            ptr,
            end,
            bit_buffer: word,
            bits_used: count,
            _marker: PhantomData,
            #[cfg(verus_keep_ghost)]
            start: verus_exec_expr!(Ghost(0)),
            #[cfg(verus_keep_ghost)]
            origin: verus_exec_expr!(Ghost(0)),
            #[cfg(verus_keep_ghost)]
            permission: verus_exec_expr!(Tracked(None)),
        }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        ensures final(self).valid(), final(self).cache_valid(), final(self).clean_cache(),
            final(self).remaining() == 0,
            final(self).source() == Seq::<u8>::empty(),
            final(self).count() == 0, final(self).word() == 0,
    ))]
    pub(crate) fn reset(&mut self) {
        *self = Self::empty();
    }

    /// # Safety
    ///
    /// Nonempty input must remain initialized and readable for `'a`, with the
    /// allocation and aliasing guarantees of `core::slice::from_raw_parts`.
    /// Empty input may use a null pointer.
    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).count() <= 64,
            input::readable(ptr, len, start@, permission@),
        ensures final(self).valid(), final(self).remaining() == len,
            final(self).consumed() == 0,
            final(self).original_input() == input::bytes(len, start@, permission@),
            old(self).clean_cache() ==> final(self).cache_valid(),
            final(self).pointer() == ptr,
            final(self).source() == input::bytes(len, start@, permission@),
            final(self).word() == old(self).word(), final(self).count() == old(self).count(),
            final(self).cache_valid() == bit_specs::cached_suffix(old(self).word(), old(self).count(),
                bit_specs::input_bits(input::bytes(len, start@, permission@))),
    ))]
    pub unsafe fn update_slice(
        &mut self,
        ptr: *const u8,
        len: usize,
        #[cfg(verus_keep_ghost)] start: Ghost<nat>,
        #[cfg(verus_keep_ghost)] permission: Tracked<Option<&'a PointsToSlice<u8>>>,
    ) {
        #[cfg(verus_keep_ghost)]
        vstd::layout::layout_for_type_is_valid::<u8>();
        #[cfg(verus_keep_ghost)]
        proof! {
            vstd::arithmetic::div_mod::lemma_small_mod(
                ptr.addr() as nat + len as nat, usize::MAX as nat + 1);
        }
        let end = ptr.wrapping_add(len);
        *self = Self {
            ptr,
            end,
            bit_buffer: self.bit_buffer,
            bits_used: self.bits_used,
            _marker: PhantomData,
            #[cfg(verus_keep_ghost)]
            start,
            #[cfg(verus_keep_ghost)]
            origin: start,
            #[cfg(verus_keep_ghost)]
            permission,
        };
        #[cfg(verus_keep_ghost)]
        proof! {
            if self.clean_cache() {
                reader_state_proofs::clean_cache_retarget(
                    self.bit_buffer, self.bits_used, bit_specs::input_bits(self.source()));
            }
        }
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == self.pointer(),
    ))]
    pub fn as_ptr(&self) -> *const u8 {
        self.ptr
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == old(self).pointer() as *mut u8, *final(self) == *old(self),
    ))]
    pub fn as_mut_ptr(&mut self) -> *mut u8 {
        self.ptr as *mut u8
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(),
        ensures result@ == self.source(), result.len() == self.remaining(),
    ))]
    pub fn as_slice(&self) -> &'a [u8] {
        let len = self.bytes_remaining();
        unsafe {
            input::borrow(
                self.ptr,
                len,
                #[cfg(verus_keep_ghost)]
                self.start,
                #[cfg(verus_keep_ghost)]
                self.permission,
            )
        }
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result => ensures result == self.count(),))]
    pub fn bits_in_buffer(&self) -> u8 {
        self.bits_used
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result => ensures result == self.word(),))]
    pub fn hold(&self) -> u64 {
        self.bit_buffer
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(),
        ensures result == self.remaining(),
    ))]
    pub fn bytes_remaining(&self) -> usize {
        self.end as usize - self.ptr as usize
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(),
        ensures result == self.remaining() + self.count() as nat / 8,
    ))]
    pub fn bytes_remaining_including_buffer(&self) -> usize {
        #[cfg(verus_keep_ghost)]
        vstd::layout::layout_for_type_is_valid::<u8>();
        let count = self.bits_used as usize;
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(self.remaining() <= isize::MAX);
            assert(count >> 3 == count / 8) by (bit_vector);
        }
        (self.end as usize - self.ptr as usize) + (count >> 3)
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).valid(), 16 <= old(self).count(),
        ensures final(self).valid(),
            final(self).source() == old(self).source(),
            final(self).remaining() == old(self).remaining(),
            final(self).consumed() == old(self).consumed(),
            final(self).original_input() == old(self).original_input(),
            final(self).pointer() == old(self).pointer(),
            old(self).cache_valid() ==> final(self).cache_valid(),
            old(self).clean_cache() ==> final(self).clean_cache(),
            *final(window) == crate::zlib_header_specs::window(
                old(self).word(), *old(window), configuration.0),
            old(self).count() <= 32 ==> final(self).count() <= 32,
            match crate::zlib_header_specs::decode(old(self).word(), *old(window), configuration.0) {
                Ok((length, dictionary)) => result == Ok(dictionary)
                    && final(self).word() == 0 && final(self).count() == 0
                    && *final(limit) == (1usize << length)
                    && *final(flags) == 0 && *final(checksum) == configuration.1,
                Err(message) => result == Err(message)
                    && final(self).word() == old(self).word()
                        >> (crate::zlib_header_specs::consumed(old(self).word(), configuration.0) as u8)
                    && final(self).count() == old(self).count() as int
                        - crate::zlib_header_specs::consumed(old(self).word(), configuration.0)
                    && *final(limit) == *old(limit) && *final(flags) == *old(flags)
                    && *final(checksum) == *old(checksum),
            },
            bit_specs::buffered_bits(final(self).word(), final(self).count())
                + bit_specs::input_bits(final(self).source())
                == (bit_specs::buffered_bits(old(self).word(), old(self).count())
                    + bit_specs::input_bits(old(self).source())).skip(
                        if result.is_ok() { old(self).count() as int }
                        else { crate::zlib_header_specs::consumed(old(self).word(), configuration.0) as int }),
    ))]
    pub(crate) fn start_zlib_header(
        &mut self,
        window: &mut u8,
        limit: &mut usize,
        flags: &mut i32,
        checksum: &mut u32,
        configuration: (bool, u32),
    ) -> Result<bool, &'static str> {
        #[cfg(verus_keep_ghost)]
        proof_decl! { let ghost before = *self; }
        let result = zlib_header::start(
            &mut self.bit_buffer,
            &mut self.bits_used,
            window,
            limit,
            flags,
            checksum,
            configuration,
        );
        #[cfg(verus_keep_ghost)]
        proof! {
            if result.is_ok() {
                bit_proofs::empty_cache(0, bit_specs::input_bits(before.source()));
                bit_proofs::empty_cache(0, Seq::empty());
                assert((bit_specs::buffered_bits(before.word(), before.count())
                    + bit_specs::input_bits(before.source())).skip(before.count() as int)
                    =~= bit_specs::input_bits(before.source()));
            } else {
                let used = crate::zlib_header_specs::consumed(before.word(), configuration.0) as u8;
                if before.cache_valid() {
                    bit_proofs::cached_consume(before.word(), before.count(), used,
                        bit_specs::input_bits(before.source()));
                }
                if before.clean_cache() {
                    bit_proofs::cached_consume(before.word(), before.count(), used, Seq::empty());
                }
                bit_proofs::shifted_buffer(before.word(), before.count(), used);
                assert((bit_specs::buffered_bits(before.word(), before.count())
                    + bit_specs::input_bits(before.source())).skip(used as int)
                    =~= bit_specs::buffered_bits(before.word(), before.count()).skip(used as int)
                        + bit_specs::input_bits(before.source()));
            }
        }
        result
    }

    #[cfg(feature = "std")]
    #[inline]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).valid(), old(self).count() == 0,
        ensures final(self).valid(),
            result == if old(out).len() < old(self).remaining() { old(out).len() as nat }
                else { old(self).remaining() },
            final(out)@ == old(self).source().take(result as int) + old(out)@.skip(result as int),
            final(self).source() == old(self).source().skip(result as int),
            final(self).remaining() == old(self).remaining() - result,
            final(self).consumed() == old(self).consumed() + result,
            final(self).original_input() == old(self).original_input(),
            final(self).word() == old(self).word(), final(self).count() == 0,
            old(self).clean_cache() ==> final(self).cache_valid() && final(self).clean_cache(),
    ))]
    pub(super) fn read_bytes(&mut self, out: &mut [u8]) -> usize {
        let count = Ord::min(out.len(), self.bytes_remaining());
        out[..count].copy_from_slice(&self.as_slice()[..count]);
        self.advance(count);
        count
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(),
        ensures final(self).valid(),
            final(self).original_input() == old(self).original_input(),
            final(self).remaining() == old(self).remaining()
                - if bytes < old(self).remaining() { bytes as nat } else { old(self).remaining() },
            final(self).consumed() == old(self).consumed()
                + old(self).remaining() - final(self).remaining(),
            final(self).pointer().addr() == old(self).pointer().addr() as int
                + old(self).remaining() - final(self).remaining(),
            final(self).source() == old(self).source().skip(
                old(self).remaining() as int - final(self).remaining() as int),
            final(self).word() == old(self).word(), final(self).count() == old(self).count(),
            final(self).clean_cache() == old(self).clean_cache(),
            old(self).clean_cache() ==> final(self).cache_valid(),
    ))]
    pub fn advance(&mut self, bytes: usize) {
        let advanced = Ord::min(bytes, self.bytes_remaining());
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost initial_source = self.source();
        }
        #[cfg(verus_keep_ghost)]
        vstd::layout::layout_for_type_is_valid::<u8>();
        #[cfg(verus_keep_ghost)]
        proof! {
            vstd::arithmetic::div_mod::lemma_small_mod(
                self.ptr.addr() as nat + advanced as nat, usize::MAX as nat + 1);
        }
        self.ptr = self.ptr.wrapping_add(advanced);
        #[cfg(verus_keep_ghost)]
        {
            self.start = verus_exec_expr!(Ghost(self.start@ + advanced as nat));
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(self.source() =~= initial_source.skip(advanced as int));
            if self.clean_cache() {
                reader_state_proofs::clean_cache_retarget(
                    self.bit_buffer, self.bits_used, bit_specs::input_bits(self.source()));
            }
        }
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).cache_valid(), target <= 64,
            old(self).count() as int + 8 * bit_specs::needed_bytes(old(self).count(), target) <= 64,
        ensures final(self).cache_valid(),
            final(self).pointer()@.provenance == old(self).pointer()@.provenance,
            final(self).original_input() == old(self).original_input(),
            old(self).clean_cache() ==> final(self).clean_cache(),
            final(self).remaining() <= old(self).remaining(),
            old(self).remaining() - final(self).remaining()
                == if old(self).remaining() < bit_specs::needed_bytes(old(self).count(), target) {
                    old(self).remaining()
                } else { bit_specs::needed_bytes(old(self).count(), target) },
            final(self).source() == old(self).source().skip(
                old(self).remaining() as int - final(self).remaining() as int),
            final(self).consumed() == old(self).consumed()
                + old(self).remaining() - final(self).remaining(),
            final(self).pointer().addr() == old(self).pointer().addr() as int
                + old(self).remaining() - final(self).remaining(),
            result == (old(self).remaining() >= bit_specs::needed_bytes(old(self).count(), target)),
            result == (final(self).count() >= target),
            final(self).count() == old(self).count() as int
                + 8 * (old(self).remaining() - final(self).remaining()),
            bit_specs::buffered_bits(final(self).word(), final(self).count())
                == bit_specs::buffered_bits(old(self).word(), old(self).count())
                    + bit_specs::input_bits(old(self).source()).take(
                        8 * (old(self).remaining() as int - final(self).remaining() as int)),
    ))]
    pub(super) fn fill_bits(&mut self, target: usize) -> bool {
        if self.bits_used as usize >= target {
            return true;
        }
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost initial_source = self.source();
        }
        let available = self.bytes_remaining();
        let (_consumed, complete) = unsafe {
            input::fill(
                &mut self.ptr,
                available,
                &mut self.bit_buffer,
                &mut self.bits_used,
                target,
                #[cfg(verus_keep_ghost)]
                self.start,
                #[cfg(verus_keep_ghost)]
                self.permission,
            )
        };
        #[cfg(verus_keep_ghost)]
        {
            self.start = verus_exec_expr!(Ghost(self.start@ + _consumed as nat));
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(self.source() =~= initial_source.skip(_consumed as int));
            bit_proofs::input_suffix(initial_source, _consumed as int);
        }
        complete
    }

    /// Fill the cache to 56 through 63 bits using an eight-byte read.
    ///
    /// # Safety
    ///
    /// The reader must have at least eight readable bytes and fewer than
    /// 64 buffered bits.
    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).cache_valid(), old(self).remaining() >= 8, old(self).count() < 64,
        ensures final(self).cache_valid(), 56 <= final(self).count() <= 63,
            final(self).original_input() == old(self).original_input(),
            final(self).remaining() == old(self).remaining() - (63 - old(self).count() as int) / 8,
            final(self).consumed() == old(self).consumed() + (63 - old(self).count() as int) / 8,
            final(self).pointer().addr() == old(self).pointer().addr() as int
                + (63 - old(self).count() as int) / 8,
            final(self).source() == old(self).source().skip((63 - old(self).count() as int) / 8),
            final(self).count() == old(self).count() as int
                + 8 * ((63 - old(self).count() as int) / 8),
            bit_specs::buffered_bits(final(self).word(), final(self).count())
                + bit_specs::input_bits(final(self).source())
                == bit_specs::buffered_bits(old(self).word(), old(self).count())
                    + bit_specs::input_bits(old(self).source()),
    ))]
    pub unsafe fn refill(&mut self) {
        debug_assert!(self.bytes_remaining() >= 8);
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost initial_source = self.source();
        }
        let input = unsafe {
            input::borrow(
                self.ptr,
                self.bytes_remaining(),
                #[cfg(verus_keep_ghost)]
                self.start,
                #[cfg(verus_keep_ghost)]
                self.permission,
            )
        };
        let increment = buffer::refill_from_slice(&mut self.bit_buffer, &mut self.bits_used, input);
        #[cfg(verus_keep_ghost)]
        vstd::layout::layout_for_type_is_valid::<u8>();
        #[cfg(verus_keep_ghost)]
        proof! {
            vstd::arithmetic::div_mod::lemma_small_mod(
                self.ptr.addr() as nat + increment as nat, usize::MAX as nat + 1);
        }
        self.ptr = self.ptr.wrapping_add(increment as usize);
        #[cfg(verus_keep_ghost)]
        {
            self.start = verus_exec_expr!(Ghost(self.start@ + increment as nat));
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(self.source() =~= initial_source.skip(increment as int));
            bit_proofs::input_suffix(initial_source, increment as int);
        }
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).rewind_ready(),
        ensures final(self).cache_valid(), final(self).clean_cache(), final(self).rewind_ready(),
            final(self).original_input() == old(self).original_input(),
            final(self).count() == old(self).count() as int % 8,
            final(self).consumed() == old(self).consumed() - old(self).count() as int / 8,
            final(self).remaining() == old(self).remaining() + old(self).count() as int / 8,
            final(self).pointer().addr() == old(self).pointer().addr() as int
                - old(self).count() as int / 8,
            bit_specs::buffered_bits(final(self).word(), final(self).count())
                + bit_specs::input_bits(final(self).source())
                == bit_specs::buffered_bits(old(self).word(), old(self).count())
                    + bit_specs::input_bits(old(self).source()),
    ))]
    pub fn return_unused_bytes(&mut self) {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost before = *self;
        }
        #[cfg(verus_keep_ghost)]
        proof! { self.input_frame(); }
        let len = buffer::return_unused_bits(&mut self.bit_buffer, &mut self.bits_used);
        // Modular subtraction preserves provenance without requiring newer pointer APIs.
        let backwards = 0usize.wrapping_sub(len as usize);
        #[cfg(verus_keep_ghost)]
        vstd::layout::layout_for_type_is_valid::<u8>();
        #[cfg(verus_keep_ghost)]
        proof! {
            let address = self.ptr.addr() as int - len as int;
            let modulus = usize::MAX as int + 1;
            vstd::arithmetic::div_mod::lemma_small_mod(address as nat, modulus as nat);
            if len > 0 {
                vstd::arithmetic::div_mod::lemma_mod_add_multiples_vanish(address, modulus);
            }
        }
        self.ptr = self.ptr.wrapping_add(backwards);
        #[cfg(verus_keep_ghost)]
        {
            self.start = verus_exec_expr!(Ghost((self.start@ - len as nat) as nat));
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            self.input_frame();
            bit_proofs::input_suffix(self.original_input(), self.consumed() as int);
            bit_proofs::input_suffix(before.original_input(), before.consumed() as int);
            let head = bit_specs::buffered_bits(before.word(), before.count());
            let stream = bit_specs::input_bits(before.original_input());
            assert(stream.skip(self.consumed() as int * 8) =~=
                head.skip(before.count() as int % 8)
                    + stream.skip(before.consumed() as int * 8));
            assert(head =~= head.take(before.count() as int % 8)
                + head.skip(before.count() as int % 8));
            assert(bit_specs::buffered_bits(self.word(), self.count()).skip(self.count() as int % 8)
                =~= Seq::<bool>::empty());
            assert(bit_specs::input_bits(self.original_input()).subrange(
                8 * self.consumed() as int, 8 * self.consumed() as int)
                =~= Seq::<bool>::empty());
        }
        assert!(self.bits_used <= 32);
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).cache_valid(),
        ensures final(self).cache_valid(),
            final(self).original_input() == old(self).original_input(),
            old(self).clean_cache() ==> final(self).clean_cache(),
            final(self).remaining() <= old(self).remaining(),
            old(self).remaining() - final(self).remaining() <= 1,
            final(self).consumed() == old(self).consumed()
                + old(self).remaining() - final(self).remaining(),
            final(self).source() == old(self).source().skip(
                old(self).remaining() as int - final(self).remaining() as int),
            final(self).count() == old(self).count() as int
                + 8 * (old(self).remaining() as int - final(self).remaining() as int),
            old(self).count() <= 32 ==> final(self).count() <= 32,
            bit_specs::buffered_bits(final(self).word(), final(self).count())
                + bit_specs::input_bits(final(self).source())
                == bit_specs::buffered_bits(old(self).word(), old(self).count())
                    + bit_specs::input_bits(old(self).source()),
            result == crate::block_start_specs::outcome(
                bit_specs::buffered_bits(old(self).word(), old(self).count())
                    + bit_specs::input_bits(old(self).source())),
            final(self).pointer().addr() == old(self).pointer().addr() as int
                + old(self).remaining() - final(self).remaining(),
            match result {
                None => final(self).count() < 3 && final(self).remaining() == 0,
                Some((_, kind)) => final(self).count() >= 3 && kind < 4,
            },
    ))]
    pub(crate) fn read_block_header(&mut self) -> Option<(bool, u8)> {
        let input = self.as_slice();
        let (consumed, outcome) =
            block_start::read(&mut self.bit_buffer, &mut self.bits_used, input);
        self.advance(consumed);
        #[cfg(verus_keep_ghost)]
        proof! { bit_proofs::input_suffix(input@, consumed as int); }
        outcome
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).cache_valid(), n <= 64,
            old(self).count() as int + 8 * bit_specs::needed_bytes(old(self).count(), n) <= 64,
        ensures final(self).cache_valid(),
            final(self).pointer()@.provenance == old(self).pointer()@.provenance,
            final(self).pointer().addr() == old(self).pointer().addr() as int
                + old(self).remaining() - final(self).remaining(),
            final(self).original_input() == old(self).original_input(),
            old(self).clean_cache() ==> final(self).clean_cache(),
            final(self).remaining() <= old(self).remaining(),
            old(self).remaining() - final(self).remaining()
                == if old(self).remaining() < bit_specs::needed_bytes(old(self).count(), n) {
                    old(self).remaining()
                } else { bit_specs::needed_bytes(old(self).count(), n) },
            final(self).source() == old(self).source().skip(
                old(self).remaining() as int - final(self).remaining() as int),
            final(self).consumed() == old(self).consumed()
                + old(self).remaining() - final(self).remaining(),
            result == if old(self).remaining() >= bit_specs::needed_bytes(old(self).count(), n) {
                Ok(())
            } else { Err(ReturnCode::Ok) },
            result.is_ok() == (final(self).count() >= n),
            final(self).count() == old(self).count() as int
                + 8 * (old(self).remaining() - final(self).remaining()),
            bit_specs::buffered_bits(final(self).word(), final(self).count())
                == bit_specs::buffered_bits(old(self).word(), old(self).count())
                    + bit_specs::input_bits(old(self).source()).take(
                        8 * (old(self).remaining() as int - final(self).remaining() as int)),
    ))]
    pub fn need_bits(&mut self, n: usize) -> Result<(), ReturnCode> {
        if self.fill_bits(n) {
            Ok(())
        } else {
            Err(ReturnCode::Ok)
        }
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).cache_valid(),
        ensures final(self).cache_valid(),
            final(self).original_input() == old(self).original_input(),
            old(self).clean_cache() ==> final(self).clean_cache(),
            final(self).remaining() <= old(self).remaining(),
            old(self).remaining() - final(self).remaining() <= 4,
            final(self).consumed() == old(self).consumed()
                + old(self).remaining() - final(self).remaining(),
            final(self).source() == old(self).source().skip(
                old(self).remaining() as int - final(self).remaining() as int),
            final(self).count() == old(self).count() as int - old(self).count() as int % 8
                + 8 * (old(self).remaining() as int - final(self).remaining() as int),
            final(self).count() % 8 == 0,
            old(self).count() <= 32 ==> final(self).count() <= 32,
            bit_specs::buffered_bits(final(self).word(), final(self).count())
                + bit_specs::input_bits(final(self).source())
                == (bit_specs::buffered_bits(old(self).word(), old(self).count())
                    + bit_specs::input_bits(old(self).source())).skip(old(self).count() as int % 8),
            result == crate::stored_start_specs::outcome(
                bit_specs::buffered_bits(old(self).word(), old(self).count())
                    + bit_specs::input_bits(old(self).source()), old(self).count() as nat % 8),
            final(self).pointer().addr() == old(self).pointer().addr() as int
                + old(self).remaining() - final(self).remaining(),
            match result {
                stored_start::StoredOutcome::NeedInput => final(self).count() < 32
                    && final(self).remaining() == 0,
                stored_start::StoredOutcome::InvalidLength => final(self).count() >= 32,
                stored_start::StoredOutcome::Length(length) => final(self).count() >= 32
                    && length <= 65535,
            },
    ))]
    pub(crate) fn read_stored_length(&mut self) -> stored_start::StoredOutcome {
        let input = self.as_slice();
        let (consumed, outcome) =
            stored_start::read(&mut self.bit_buffer, &mut self.bits_used, input);
        self.advance(consumed);
        #[cfg(verus_keep_ghost)]
        proof! { bit_proofs::input_suffix(input@, consumed as int); }
        outcome
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).cache_valid(),
        ensures final(self).cache_valid(), final(self).count() < 32,
            final(self).original_input() == old(self).original_input(),
            old(self).clean_cache() ==> final(self).clean_cache(),
            final(self).remaining() <= old(self).remaining(),
            old(self).remaining() - final(self).remaining() <= 4,
            old(self).remaining() - final(self).remaining()
                == if old(self).remaining() < bit_specs::needed_bytes(old(self).count(), 32) {
                    old(self).remaining()
                } else { bit_specs::needed_bytes(old(self).count(), 32) },
            final(self).consumed() == old(self).consumed()
                + old(self).remaining() - final(self).remaining(),
            final(self).source() == old(self).source().skip(
                old(self).remaining() as int - final(self).remaining() as int),
            result == (old(self).count() as int + 8 * old(self).remaining() >= 32),
            if result {
                final(self).word() == 0 && final(self).count() == 0
                    && Some(*final(identifier)) == crate::wrapper_word_specs::identifier(
                        bit_specs::buffered_bits(old(self).word(), old(self).count())
                            + bit_specs::input_bits(old(self).source()))
                    && (old(self).count() <= 32 && old(self).count() % 8 == 0 ==>
                        old(self).count() as int
                            + 8 * (old(self).remaining() as int - final(self).remaining() as int) == 32)
                    && (bit_specs::buffered_bits(old(self).word(), old(self).count())
                        + bit_specs::input_bits(old(self).source())).skip(
                            old(self).count() as int
                                + 8 * (old(self).remaining() as int - final(self).remaining() as int))
                        == bit_specs::input_bits(final(self).source())
            } else {
                final(self).remaining() == 0 && *final(identifier) == *old(identifier)
                    && final(self).count() == old(self).count() as int + 8 * old(self).remaining()
                    && bit_specs::buffered_bits(final(self).word(), final(self).count())
                        == bit_specs::buffered_bits(old(self).word(), old(self).count())
                            + bit_specs::input_bits(old(self).source())
            },
    ))]
    pub(crate) fn read_zlib_identifier(&mut self, identifier: &mut u32) -> bool {
        let input = self.as_slice();
        let (consumed, complete) = wrapper_word::read_identifier_from_slice(
            &mut self.bit_buffer,
            &mut self.bits_used,
            input,
            identifier,
        );
        self.advance(consumed);
        #[cfg(verus_keep_ghost)]
        proof! { bit_proofs::input_suffix(input@, consumed as int); }
        complete
    }

    #[inline]
    #[allow(clippy::too_many_arguments)]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).cache_valid(), crate::header_state::is_header_mode(*old(mode)),
            lengths.len() >= 316, table.len() >= 128,
            crate::header_state::state_valid(*old(mode), (*old(nlen), *old(ndist), *old(ncode)),
                *old(len_table), *old(next), old(lengths)@, *old(have) as nat, old(table)@),
        ensures final(self).cache_valid(),
            final(self).original_input() == old(self).original_input(),
            old(self).clean_cache() ==> final(self).clean_cache(),
            final(self).remaining() <= old(self).remaining(),
            final(self).consumed() == old(self).consumed()
                + old(self).remaining() - final(self).remaining(),
            final(self).source() == old(self).source().skip(
                old(self).remaining() as int - final(self).remaining() as int),
            final(self).count() <= old(self).count() || final(self).count() <= 22,
            final(self).count() as int <= old(self).count() as int
                + 8 * (old(self).remaining() as int - final(self).remaining() as int),
            result == header_tables::HeaderResult::Tables(header_tables::InstallOutcome::Complete) ==>
                crate::payload_root_specs::ready(final(literals)@, final(len_table).bits)
                    && crate::payload_root_specs::ready(final(distances)@, final(dist_table).bits),
            result == header_tables::HeaderResult::Tables(header_tables::InstallOutcome::Complete) ==>
                crate::payload_symbol_specs::ready(final(literals)@, final(len_table).bits, true)
                    && crate::payload_symbol_specs::ready(final(distances)@, final(dist_table).bits, false),
            crate::header_tables_specs::wire_result(
                crate::header_transition_specs::metadata(*old(mode),
                    (*old(nlen), *old(ndist), *old(ncode)), *old(len_table), *old(next)),
                crate::header_transition_specs::metadata(*final(mode),
                    (*final(nlen), *final(ndist), *final(ncode)), *final(len_table), *final(next)),
                crate::header_loop_specs::state(old(lengths)@, *old(have) as nat,
                    old(self).word(), old(self).count(), 0, 0),
                crate::header_loop_specs::state(final(lengths)@, *final(have) as nat,
                    final(self).word(), final(self).count(),
                    (old(self).remaining() - final(self).remaining()) as nat,
                    (old(self).count() as int
                        + 8 * (old(self).remaining() as int - final(self).remaining() as int)
                        - final(self).count() as int) as nat),
                bit_specs::input_bits(old(self).source()), old(table)@, final(table)@,
                *old(dist_table), *final(dist_table), old(literals)@, final(literals)@,
                old(distances)@, final(distances)@, old(work)@, final(work)@, result),
            match result {
                header_tables::HeaderResult::Reading(action) =>
                    action != crate::header_state::HeaderAction::Complete
                    && crate::header_state::state_valid(*final(mode),
                        (*final(nlen), *final(ndist), *final(ncode)), *final(len_table),
                        *final(next), final(lengths)@, *final(have) as nat, final(table)@)
                    && final(literals)@ == old(literals)@
                    && final(distances)@ == old(distances)@
                    && crate::header_tables_specs::same_table(*final(dist_table), *old(dist_table))
                    && if action == crate::header_state::HeaderAction::NeedInput {
                        *final(saved_mode) == *final(mode)
                            && crate::header_state::is_header_mode(*final(mode))
                    } else {
                        *final(mode) == Mode::Bad && *final(saved_mode) == *old(saved_mode)
                    },
                header_tables::HeaderResult::Tables(outcome) =>
                    *final(saved_mode) == *old(saved_mode)
                    && exists|boundary: crate::header_tables_specs::HeaderBoundary|
                        #[trigger] crate::header_tables_specs::from_header(
                            boundary, outcome, final(lengths)@,
                            (*final(nlen), *final(ndist), *final(ncode)), *final(have) as nat,
                            final(table)@, *final(mode), *final(len_table),
                            *old(dist_table), *final(dist_table), *final(next),
                            old(literals)@, final(literals)@, old(distances)@, final(distances)@,
                            final(work)@),
            },
            final(lengths)@.len() == old(lengths)@.len(),
            forall|index: int| 19 <= index < old(lengths)@.len() && *final(have) <= index
                ==> #[trigger] final(lengths)@[index] == old(lengths)@[index],
            bit_specs::buffered_bits(final(self).word(), final(self).count())
                + bit_specs::input_bits(final(self).source())
                == (bit_specs::buffered_bits(old(self).word(), old(self).count())
                    + bit_specs::input_bits(old(self).source())).skip(
                        old(self).count() as int
                            + 8 * (old(self).remaining() as int - final(self).remaining() as int)
                            - final(self).count() as int),
    ))]
    pub(crate) fn read_header_and_tables(
        &mut self,
        mode: &mut Mode,
        saved_mode: &mut Mode,
        nlen: &mut usize,
        ndist: &mut usize,
        ncode: &mut usize,
        len_table: &mut Table,
        dist_table: &mut Table,
        next: &mut usize,
        lengths: &mut [u16],
        have: &mut usize,
        table: &mut [Code],
        literals: &mut [Code; crate::ENOUGH_LENS],
        distances: &mut [Code; crate::ENOUGH_DISTS],
        work: &mut [u16; 288],
    ) -> header_tables::HeaderResult {
        let input = self.as_slice();
        let (consumed, outcome) = header_tables::read_header_and_tables(
            mode,
            saved_mode,
            nlen,
            ndist,
            ncode,
            len_table,
            dist_table,
            next,
            &mut self.bit_buffer,
            &mut self.bits_used,
            input,
            lengths,
            have,
            table,
            literals,
            distances,
            work,
        );
        self.advance(consumed);
        #[cfg(verus_keep_ghost)]
        proof! { bit_proofs::input_suffix(input@, consumed as int); }
        outcome
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).cache_valid(),
        ensures final(self).cache_valid(),
            final(self).original_input() == old(self).original_input(),
            old(self).clean_cache() ==> final(self).clean_cache(),
            final(self).remaining() <= old(self).remaining(),
            old(self).remaining() - final(self).remaining() <= 4,
            final(self).consumed() == old(self).consumed()
                + old(self).remaining() - final(self).remaining(),
            final(self).source() == old(self).source().skip(
                old(self).remaining() as int - final(self).remaining() as int),
            result == crate::wrapper_word_specs::length_outcome(
                bit_specs::buffered_bits(old(self).word(), old(self).count())
                    + bit_specs::input_bits(old(self).source()), total, validate),
            old(self).remaining() - final(self).remaining()
                == if old(self).remaining() < bit_specs::needed_bytes(old(self).count(), 32) {
                    old(self).remaining()
                } else { bit_specs::needed_bytes(old(self).count(), 32) },
            match result {
                wrapper_word::LengthOutcome::Complete =>
                    final(self).word() == 0 && final(self).count() == 0
                    && (old(self).count() <= 32 && old(self).count() % 8 == 0 ==>
                        old(self).count() as int
                            + 8 * (old(self).remaining() as int - final(self).remaining() as int) == 32)
                    && (bit_specs::buffered_bits(old(self).word(), old(self).count())
                        + bit_specs::input_bits(old(self).source())).skip(
                            old(self).count() as int
                                + 8 * (old(self).remaining() as int - final(self).remaining() as int))
                        == bit_specs::input_bits(final(self).source()),
                _ => final(self).count() == old(self).count() as int
                    + 8 * (old(self).remaining() as int - final(self).remaining() as int)
                    && bit_specs::buffered_bits(final(self).word(), final(self).count())
                        + bit_specs::input_bits(final(self).source())
                        == bit_specs::buffered_bits(old(self).word(), old(self).count())
                            + bit_specs::input_bits(old(self).source()),
            },
            match result {
                wrapper_word::LengthOutcome::NeedInput => final(self).count() < 32
                    && final(self).remaining() == 0,
                wrapper_word::LengthOutcome::InvalidLength => final(self).count() >= 32 && validate,
                wrapper_word::LengthOutcome::Complete => true,
            },
    ))]
    pub(crate) fn read_gzip_length(
        &mut self,
        total: usize,
        validate: bool,
    ) -> wrapper_word::LengthOutcome {
        let input = self.as_slice();
        let (consumed, outcome) = wrapper_word::read_length(
            &mut self.bit_buffer,
            &mut self.bits_used,
            input,
            total,
            validate,
        );
        self.advance(consumed);
        #[cfg(verus_keep_ghost)]
        proof! { bit_proofs::input_suffix(input@, consumed as int); }
        outcome
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).cache_valid(), width <= 15, *old(length) <= 65535, *old(back) <= 15,
        ensures final(self).cache_valid(),
            final(self).original_input() == old(self).original_input(),
            old(self).clean_cache() ==> final(self).clean_cache(),
            final(self).remaining() <= old(self).remaining(),
            old(self).remaining() - final(self).remaining() <= 2,
            final(self).consumed() == old(self).consumed()
                + old(self).remaining() - final(self).remaining(),
            final(self).source() == old(self).source().skip(
                old(self).remaining() as int - final(self).remaining() as int),
            final(self).count() <= old(self).count() || final(self).count() <= 22,
            *final(length) <= 98302, *final(back) <= 30,
            result.is_err() ==> result == Err(ReturnCode::Ok),
            crate::payload_extra_specs::length_result(
                old(self).word(), old(self).count(), bit_specs::input_bits(old(self).source()), width,
                (old(self).remaining() - final(self).remaining()) as nat,
                final(self).word(), final(self).count(), *old(length), *old(back), *old(was),
                *final(length), *final(back), *final(was), result.is_ok()),
            forall|symbol: nat| #[trigger] crate::huffman_specs::length_base(symbol) == *old(length)
                && crate::huffman_specs::length_extra(symbol) == width
                && 257 <= symbol <= 285 && result.is_ok() ==>
                    crate::payload_extra_specs::length_value(symbol,
                        bit_specs::buffered_bits(old(self).word(), old(self).count())
                            + bit_specs::input_bits(old(self).source()), *final(length))
                    && 3 <= *final(length) <= 258 && *final(back) <= 20
                    && final(self).count() as int == old(self).count() as int
                        + 8 * (old(self).remaining() - final(self).remaining())
                        - crate::huffman_specs::length_extra(symbol)
                    && bit_specs::buffered_bits(final(self).word(), final(self).count())
                        + bit_specs::input_bits(final(self).source())
                        == (bit_specs::buffered_bits(old(self).word(), old(self).count())
                            + bit_specs::input_bits(old(self).source()))
                            .skip(crate::huffman_specs::length_extra(symbol) as int),
    ))]
    pub(crate) fn read_payload_length_extra(
        &mut self,
        width: usize,
        length: &mut usize,
        back: &mut usize,
        was: &mut usize,
    ) -> Result<(), ReturnCode> {
        let input = self.as_slice();
        let (consumed, complete) = payload_extra::read_length_extra(
            &mut self.bit_buffer,
            &mut self.bits_used,
            input,
            width,
            length,
            back,
            was,
        );
        self.advance(consumed);
        #[cfg(verus_keep_ghost)]
        proof! { bit_proofs::input_suffix(input@, consumed as int); }
        if complete {
            Ok(())
        } else {
            Err(ReturnCode::Ok)
        }
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).cache_valid(), crate::payload_symbol_specs::ready(table@, root, true),
        ensures final(self).cache_valid(),
            final(self).original_input() == old(self).original_input(),
            old(self).clean_cache() ==> final(self).clean_cache(),
            final(self).remaining() <= old(self).remaining(),
            old(self).remaining() - final(self).remaining() <= 2,
            final(self).consumed() == old(self).consumed()
                + old(self).remaining() - final(self).remaining(),
            final(self).source() == old(self).source().skip(
                old(self).remaining() as int - final(self).remaining() as int),
            final(self).count() <= old(self).count() || final(self).count() <= 22,
            result.is_err() ==> result == Err(ReturnCode::Ok),
            crate::payload_state_specs::literal_read(table@, root,
                old(self).word(), old(self).count(), bit_specs::input_bits(old(self).source()),
                (old(self).remaining() - final(self).remaining()) as nat,
                final(self).word(), final(self).count(), *old(length), *old(extra),
                *final(back), *final(length), *final(extra),
                match result { Ok(mode) => Some(mode), Err(_) => None }),
            old(self).count() as int + 8 * old(self).remaining() >= 15 ==> result.is_ok(),
            forall|lengths: Seq<u16>, used: nat|
                #[trigger] crate::linked_table_specs::table(crate::huffman_specs::Alphabet::LiteralLengths,
                    lengths, root as nat, used, table@) ==>
                    (forall|symbol: int| #[trigger] crate::payload_decode_specs::source_prefix(
                        lengths, symbol, bit_specs::buffered_bits(old(self).word(), old(self).count())
                            + bit_specs::input_bits(old(self).source())) ==> result.is_ok()),
            match result {
                Ok(mode) => matches!(mode, Mode::Lit | Mode::Type | Mode::Bad | Mode::LenExt),
                Err(_) => final(self).remaining() == 0 && *final(back) == 0
                    && *final(length) == *old(length) && *final(extra) == *old(extra)
                    && final(self).count() < 15,
            },
    ))]
    pub(crate) fn read_payload_literal(
        &mut self,
        table: &[Code],
        root: usize,
        back: &mut usize,
        length: &mut usize,
        extra: &mut usize,
    ) -> Result<Mode, ReturnCode> {
        let input = self.as_slice();
        let (consumed, mode) = payload_state::read_literal(
            &mut self.bit_buffer,
            &mut self.bits_used,
            input,
            table,
            root,
            back,
            length,
            extra,
        );
        self.advance(consumed);
        #[cfg(verus_keep_ghost)]
        proof! { bit_proofs::input_suffix(input@, consumed as int); }
        mode.ok_or(ReturnCode::Ok)
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).cache_valid(), crate::payload_symbol_specs::ready(table@, root, false),
            *old(back) <= 30,
        ensures final(self).cache_valid(),
            final(self).original_input() == old(self).original_input(),
            old(self).clean_cache() ==> final(self).clean_cache(),
            final(self).remaining() <= old(self).remaining(),
            old(self).remaining() - final(self).remaining() <= 2,
            final(self).consumed() == old(self).consumed()
                + old(self).remaining() - final(self).remaining(),
            final(self).source() == old(self).source().skip(
                old(self).remaining() as int - final(self).remaining() as int),
            final(self).count() <= old(self).count() || final(self).count() <= 22,
            *old(back) <= *final(back) <= *old(back) as int + 15,
            result.is_err() ==> result == Err(ReturnCode::Ok),
            crate::payload_distance_specs::result(table@, root,
                old(self).word(), old(self).count(), bit_specs::input_bits(old(self).source()),
                (old(self).remaining() - final(self).remaining()) as nat,
                final(self).word(), final(self).count(), *old(back), *old(offset), *old(extra),
                *final(back), *final(offset), *final(extra),
                match result { Ok(mode) => Some(mode), Err(_) => None }),
            old(self).count() as int + 8 * old(self).remaining() >= 15 ==> result.is_ok(),
            forall|lengths: Seq<u16>, used: nat|
                #[trigger] crate::linked_table_specs::table(crate::huffman_specs::Alphabet::Distances,
                    lengths, root as nat, used, table@) ==>
                    (forall|symbol: int| #[trigger] crate::payload_decode_specs::source_prefix(
                        lengths, symbol, bit_specs::buffered_bits(old(self).word(), old(self).count())
                            + bit_specs::input_bits(old(self).source())) ==> result.is_ok()),
            match result {
                Ok(mode) => matches!(mode, Mode::Bad | Mode::DistExt),
                Err(_) => final(self).remaining() == 0 && *final(back) == *old(back)
                    && *final(offset) == *old(offset) && *final(extra) == *old(extra)
                    && final(self).count() < 15,
            },
    ))]
    pub(crate) fn read_payload_distance(
        &mut self,
        table: &[Code],
        root: usize,
        back: &mut usize,
        offset: &mut usize,
        extra: &mut usize,
    ) -> Result<Mode, ReturnCode> {
        let input = self.as_slice();
        let (consumed, mode) = payload_distance::read_distance(
            &mut self.bit_buffer,
            &mut self.bits_used,
            input,
            table,
            root,
            back,
            offset,
            extra,
        );
        self.advance(consumed);
        #[cfg(verus_keep_ghost)]
        proof! { bit_proofs::input_suffix(input@, consumed as int); }
        mode.ok_or(ReturnCode::Ok)
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).cache_valid(), width <= 15, *old(offset) <= 65535, *old(back) <= 45,
        ensures final(self).cache_valid(),
            final(self).original_input() == old(self).original_input(),
            old(self).clean_cache() ==> final(self).clean_cache(),
            final(self).remaining() <= old(self).remaining(),
            old(self).remaining() - final(self).remaining() <= 2,
            final(self).consumed() == old(self).consumed()
                + old(self).remaining() - final(self).remaining(),
            final(self).source() == old(self).source().skip(
                old(self).remaining() as int - final(self).remaining() as int),
            final(self).count() <= old(self).count() || final(self).count() <= 22,
            *final(offset) <= 98302, *final(back) <= 60,
            result.is_err() ==> result == Err(ReturnCode::Ok),
            crate::payload_distance_extra_specs::result(
                old(self).word(), old(self).count(), bit_specs::input_bits(old(self).source()), width,
                (old(self).remaining() - final(self).remaining()) as nat,
                final(self).word(), final(self).count(), *old(offset), *old(back),
                *final(offset), *final(back), maximum, strict,
                match result { Ok(mode) => Some(mode), Err(_) => None }),
            match result {
                Ok(mode) => mode == if strict && *final(offset) > maximum { Mode::Bad } else { Mode::Match },
                Err(_) => final(self).remaining() == 0
                    && *final(offset) == *old(offset) && *final(back) == *old(back),
            },
            forall|symbol: nat| #[trigger] crate::huffman_specs::distance_base(symbol) == *old(offset)
                && crate::huffman_specs::distance_extra(symbol) == width
                && symbol <= 29 && result.is_ok() ==>
                    crate::payload_distance_extra_specs::distance_value(symbol,
                        bit_specs::buffered_bits(old(self).word(), old(self).count())
                            + bit_specs::input_bits(old(self).source()), *final(offset))
                    && 1 <= *final(offset) <= 32768
                    && *final(back) as int == *old(back) as int + crate::huffman_specs::distance_extra(symbol)
                    && final(self).count() as int == old(self).count() as int
                        + 8 * (old(self).remaining() - final(self).remaining())
                        - crate::huffman_specs::distance_extra(symbol)
                    && bit_specs::buffered_bits(final(self).word(), final(self).count())
                        + bit_specs::input_bits(final(self).source())
                        == (bit_specs::buffered_bits(old(self).word(), old(self).count())
                            + bit_specs::input_bits(old(self).source()))
                            .skip(crate::huffman_specs::distance_extra(symbol) as int),
    ))]
    pub(crate) fn read_payload_distance_extra(
        &mut self,
        width: usize,
        offset: &mut usize,
        back: &mut usize,
        maximum: usize,
        strict: bool,
    ) -> Result<Mode, ReturnCode> {
        let input = self.as_slice();
        let (consumed, mode) = payload_distance_extra::read_distance_extra(
            &mut self.bit_buffer,
            &mut self.bits_used,
            input,
            width,
            offset,
            back,
            maximum,
            strict,
        );
        self.advance(consumed);
        #[cfg(verus_keep_ghost)]
        proof! { bit_proofs::input_suffix(input@, consumed as int); }
        mode.ok_or(ReturnCode::Ok)
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).valid(), old(self).count() <= 32,
        ensures final(self).valid(), final(self).count() == 0,
            final(self).word() == old(self).word() >> old(self).count(),
            final(self).source() == old(self).source(),
            final(self).remaining() == old(self).remaining(),
            final(self).consumed() == old(self).consumed(),
            final(self).original_input() == old(self).original_input(),
            final(self).pointer() == old(self).pointer(),
            result.1 == old(self).count() as int / 8,
            result.0@.take(result.1 as int) == bit_specs::sync_bytes(old(self).word(), old(self).count()),
            old(self).cache_valid() ==> final(self).cache_valid(),
            old(self).clean_cache() ==> final(self).clean_cache(),
    ))]
    pub fn start_sync_search(&mut self) -> ([u8; 4], usize) {
        #[cfg(verus_keep_ghost)]
        proof! {
            if self.cache_valid() {
                bit_proofs::cached_consume(
                    self.word(), self.count(), self.count(), bit_specs::input_bits(self.source()));
            }
            if self.clean_cache() {
                bit_proofs::cached_consume(self.word(), self.count(), self.count(), Seq::empty());
            }
        }
        sync_buffer::drain_sync_buffer(&mut self.bit_buffer, &mut self.bits_used)
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).valid(), n < 64,
        ensures *final(self) == *old(self),
            result == old(self).word() & (((1u64 << n) - 1) as u64),
            n <= old(self).count() ==> result as nat == bit_specs::low_first_value(
                bit_specs::buffered_bits(old(self).word(), old(self).count()).take(n as int)),
    ))]
    pub fn bits(&mut self, n: usize) -> u64 {
        let result = buffer::peek_bits(self.bit_buffer, n);
        #[cfg(verus_keep_ghost)]
        proof! {
            if n <= self.bits_used {
                bit_proofs::buffered_value(self.bit_buffer, n as u8);
                assert(bit_specs::buffered_bits(self.bit_buffer, n as u8)
                    =~= bit_specs::buffered_bits(self.bit_buffer, self.bits_used).take(n as int));
            }
        }
        result
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(), n <= old(self).count(), n < 64,
        ensures final(self).valid(),
            final(self).original_input() == old(self).original_input(),
            final(self).pointer() == old(self).pointer(),
            final(self).remaining() == old(self).remaining(),
            final(self).consumed() == old(self).consumed(),
            final(self).source() == old(self).source(),
            final(self).count() == old(self).count() - n,
            bit_specs::buffered_bits(final(self).word(), final(self).count())
                == bit_specs::buffered_bits(old(self).word(), old(self).count()).skip(n as int),
            old(self).cache_valid() ==> final(self).cache_valid(),
            old(self).clean_cache() ==> final(self).clean_cache(),
    ))]
    pub fn drop_bits(&mut self, n: u8) {
        buffer::consume_bits(&mut self.bit_buffer, &mut self.bits_used, n);
    }

    /// Remove zero to seven bits as needed to go to a byte boundary.
    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(),
        ensures final(self).valid(),
            final(self).original_input() == old(self).original_input(),
            final(self).pointer() == old(self).pointer(),
            final(self).remaining() == old(self).remaining(),
            final(self).consumed() == old(self).consumed(),
            final(self).source() == old(self).source(),
            final(self).count() == old(self).count() as int - old(self).count() as int % 8,
            final(self).count() % 8 == 0,
            bit_specs::buffered_bits(final(self).word(), final(self).count())
                == bit_specs::buffered_bits(old(self).word(), old(self).count()).skip(
                    old(self).count() as int % 8),
            old(self).cache_valid() ==> final(self).cache_valid(),
            old(self).clean_cache() ==> final(self).clean_cache(),
    ))]
    pub fn next_byte_boundary(&mut self) {
        buffer::align_to_byte(&mut self.bit_buffer, &mut self.bits_used);
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(),
        ensures final(self).cache_valid(), final(self).clean_cache(),
            final(self).pointer() == old(self).pointer(),
            final(self).original_input() == old(self).original_input(),
            final(self).remaining() == old(self).remaining(),
            final(self).consumed() == old(self).consumed(),
            final(self).source() == old(self).source(),
            final(self).count() == 0, final(self).word() == 0,
    ))]
    pub fn init_bits(&mut self) {
        buffer::reset_bits(&mut self.bit_buffer, &mut self.bits_used);
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(), old(self).clean_cache(),
            old(self).count() < 64, bits < 64, old(self).count() as int + bits <= 64,
        ensures final(self).cache_valid(), final(self).clean_cache(),
            final(self).pointer() == old(self).pointer(),
            final(self).remaining() == old(self).remaining(),
            final(self).consumed() == old(self).consumed(),
            final(self).source() == old(self).source(),
            final(self).count() == old(self).count() as int + bits,
            final(self).word() as int == old(self).word() as int
                + ((value & (((1u64 << bits) - 1) as u64)) << old(self).count()) as int,
            bit_specs::buffered_bits(final(self).word(), final(self).count())
                == bit_specs::buffered_bits(old(self).word(), old(self).count())
                    + bit_specs::buffered_bits(value, bits),
    ))]
    pub fn prime(&mut self, bits: u8, value: u64) {
        buffer::prime_bits(&mut self.bit_buffer, &mut self.bits_used, bits, value);
        #[cfg(verus_keep_ghost)]
        proof! {
            reader_state_proofs::clean_cache_retarget(
                self.bit_buffer, self.bits_used, bit_specs::input_bits(self.source()));
        }
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).valid(),
            1 <= bits <= 16 && old(self).count() as int + bits <= 32 ==> old(self).clean_cache(),
        ensures final(self).valid(),
            final(self).pointer() == old(self).pointer(),
            final(self).remaining() == old(self).remaining(),
            final(self).consumed() == old(self).consumed(),
            final(self).source() == old(self).source(),
            result == (bits <= 16 && (bits <= 0 || old(self).count() as int + bits <= 32)),
            bits < 0 ==> final(self).word() == 0 && final(self).count() == 0,
            bits == 0 || !result ==>
                final(self).word() == old(self).word() && final(self).count() == old(self).count(),
            bits == 0 || !result ==> *final(self) == *old(self),
            result && bits > 0 ==> final(self).count() == old(self).count() as int + bits
                && bit_specs::buffered_bits(final(self).word(), final(self).count())
                    == bit_specs::buffered_bits(old(self).word(), old(self).count())
                        + bit_specs::buffered_bits(value as u64, bits as u8),
            old(self).cache_valid() ==> final(self).cache_valid(),
            old(self).clean_cache() || bits < 0 ==> final(self).clean_cache(),
    ))]
    pub fn prime_request(&mut self, bits: i32, value: i32) -> bool {
        let result = buffer::prime_request(&mut self.bit_buffer, &mut self.bits_used, bits, value);
        #[cfg(verus_keep_ghost)]
        proof! {
            if bits < 0 || result && bits > 0 {
                reader_state_proofs::clean_cache_retarget(
                    self.bit_buffer, self.bits_used, bit_specs::input_bits(self.source()));
            }
        }
        result
    }
}
