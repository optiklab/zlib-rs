#[cfg(all(target_arch = "x86", not(verus_keep_ghost)))]
use crate::deflate::compare256;
#[cfg(not(verus_keep_ghost))]
use crate::deflate::{allocation_copy, match_prefix, window_slide};
#[cfg(all(target_arch = "x86", verus_keep_ghost))]
use crate::encoder_compare256 as compare256;
#[cfg(verus_keep_ghost)]
use crate::weak_slice::StoragePermission;
use crate::weak_slice::WeakSliceMut;
#[cfg(verus_keep_ghost)]
use crate::{allocation_copy, encoder_match_prefix_specs as model, match_prefix, window_slide};
#[cfg(not(verus_keep_ghost))]
use core::slice::{from_raw_parts as slice_ref, from_raw_parts_mut as slice_mut};
#[cfg(verus_keep_ghost)]
use vstd::{prelude::*, raw_ptr::MemContents, raw_slice::*};

#[cfg(not(verus_keep_ghost))]
#[path = "input_tail.rs"]
mod input_tail;
#[cfg(not(verus_keep_ghost))]
#[path = "raw_input.rs"]
mod raw_input;
#[cfg(not(verus_keep_ghost))]
#[path = "raw_output.rs"]
mod raw_output;

#[cfg_attr(verus_keep_ghost, verus_verify)]
#[cfg_attr(not(verus_keep_ghost), derive(Debug))]
pub struct Window<'a> {
    pub(super) buf: WeakSliceMut<'a, u8>,
    window_bits: usize,
    #[cfg(verus_keep_ghost)]
    permission: Tracked<StoragePermission<'a, u8>>,
}

#[cfg(verus_keep_ghost)]
verus! {
impl<'a> Window<'a> {
    // RFC mapping: DEFLATE (RFC 1951), sections 2 and 3.2.3 (history for backward copies).
    // Internal ownership and double-window storage invariant. The RFC bounds backward distances,
    // not this allocation layout.
    pub closed spec fn valid(&self) -> bool {
        8 <= self.window_bits <= 15
            && 512 <= self.buf.length() <= 65536
            && self.buf.length() as int == 2 * (1usize << self.window_bits) as int
            && self.permission@.current().well_formed()
            && self.permission@.current().matches_range(self.buf.pointer(), 0, self.buf.length() as nat)
            && self.permission@.current().len() == self.buf.length()
    }

    // RFC mapping: DEFLATE (RFC 1951), sections 2 and 3.2.3 (history for backward copies).
    // Internal capacity of the combined history and lookahead storage.
    pub closed spec fn capacity_spec(&self) -> usize { self.buf.length() }
    // RFC mapping: DEFLATE (RFC 1951), sections 2 and 3.2.3 (history for backward copies).
    // Internal model of the encoder-window address.
    pub closed spec fn pointer_spec(&self) -> *mut u8 { self.buf.pointer() }
    // RFC mapping: DEFLATE (RFC 1951), sections 2 and 3.2.3 (history for backward copies).
    // Internal distinction between owned and borrowed window storage.
    pub closed spec fn owns_storage(&self) -> bool { self.permission@.owned() }
    // RFC mapping: DEFLATE (RFC 1951), sections 2 and 3.2.3 (history for backward copies).
    // Internal permission view of initialized and uninitialized window cells.
    pub closed spec fn contents(&self) -> Seq<MemContents<u8>> {
        self.permission@.current().view().contents
    }
    // RFC mapping: DEFLATE (RFC 1951), sections 2 and 3.2.3 (history for backward copies).
    // Internal byte sequence for the entire encoder window.
    pub closed spec fn values(&self) -> Seq<u8> {
        self.permission@.current().values(0, self.buf.length() as nat)
    }
    // RFC mapping: DEFLATE (RFC 1951), sections 2 and 3.2.3 (history for backward copies).
    // Internal condition that all window storage has initialized values.
    pub closed spec fn storage_initialized(&self) -> bool {
        self.permission@.current().initialized(0, self.buf.length() as nat)
    }
    #[verifier::prophetic]
    // RFC mapping: DEFLATE (RFC 1951), sections 2 and 3.2.3 (history for backward copies).
    // Internal permission returned for borrowed storage on release, or no borrowed permission for
    // owned storage.
    pub closed spec fn released(&self) -> Option<SliceData<u8>> {
        self.permission@.released()
    }
    pub proof fn storage_values(&self)
        requires self.valid(), self.storage_initialized(),
        ensures self.contents().len() == self.capacity_spec(),
            self.values().len() == self.capacity_spec(),
            forall|i: int| 0 <= i < self.capacity_spec() ==>
                #[trigger] self.contents()[i] == MemContents::Init(self.values()[i]),
    {}

    pub proof fn release_frame(&self)
        requires self.valid(),
        ensures has_resolved(*self) && self.released().is_some()
                ==> self.released().unwrap().contents == self.contents(),
            has_resolved(*self) && self.released().is_some()
                ==> self.released().unwrap().ptr == self.pointer_spec(),
    {
        self.permission@.release_frame();
        assert(has_resolved(*self) ==> has_resolved(self.permission@));
    }
}
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl<'a> Window<'a> {
    /// # Safety
    ///
    /// `ptr` must own a disjoint writable allocation of this Window's capacity.
    /// This Window's complete storage must be initialized.
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(), self.storage_initialized(),
            permission@.current().matches_range(ptr, 0, self.capacity_spec() as nat),
            permission@.current().len() == self.capacity_spec(),
            self.pointer_spec().addr() + self.capacity_spec() <= ptr.addr()
                || ptr.addr() + self.capacity_spec() <= self.pointer_spec().addr(),
        ensures result.valid(), result.storage_initialized(),
            result.pointer_spec() == ptr, result.capacity_spec() == self.capacity_spec(),
            result.contents() == self.contents(), result.values() == self.values(),
            result.owns_storage() == permission@.owned(),
            result.released() == permission@.released(),
    ))]
    pub(crate) unsafe fn clone_to<'b>(
        &self,
        ptr: *mut u8,
        #[cfg(verus_keep_ghost)] mut permission: Tracked<StoragePermission<'b, u8>>,
    ) -> Window<'b> {
        #[cfg(verus_keep_ghost)]
        proof! { broadcast use vstd::layout::group_layout_axioms; }
        unsafe {
            allocation_copy::copy_initialized_region(
                self.buf.as_ptr(),
                ptr,
                self.buf.len(),
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Tracked(self.permission.borrow().borrow())),
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Tracked(permission.borrow_mut().borrow_mut())),
            );
            Window::from_raw_parts(
                ptr,
                self.window_bits,
                #[cfg(verus_keep_ghost)]
                permission,
            )
        }
    }

    /// # Safety
    ///
    /// `window_bits` must be in `8..=15`.
    /// `ptr` must exclusively own `2 * (1 << window_bits)` writable bytes for
    /// `'a`. Reading through `filled` or `filled_mut` requires initialization.
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires 8 <= window_bits <= 15,
            permission@.current().matches_range(ptr, 0, (2 * (1usize << window_bits)) as nat),
            permission@.current().len() == 2 * (1usize << window_bits),
        ensures result.valid(), result.pointer_spec() == ptr,
            result.capacity_spec() == 2 * (1usize << window_bits),
            result.contents() == permission@.current().view().contents,
            result.storage_initialized()
                == permission@.current().initialized(0, permission@.current().len()),
            result.owns_storage() == permission@.owned(),
            result.released() == permission@.released(),
            result.released().is_none() == result.owns_storage(),
    ))]
    pub unsafe fn from_raw_parts(
        ptr: *mut u8,
        window_bits: usize,
        #[cfg(verus_keep_ghost)] permission: Tracked<StoragePermission<'a, u8>>,
    ) -> Self {
        let half = 1usize << window_bits;
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(256usize <= half <= 32768usize) by (bit_vector)
                requires 8 <= window_bits <= 15, half == 1usize << window_bits;
        }
        let len = half * 2;
        let buf = unsafe { WeakSliceMut::from_raw_parts_mut(ptr, len) };
        Self {
            buf,
            window_bits,
            #[cfg(verus_keep_ghost)]
            permission,
        }
    }

    /// Consumes the Window without freeing its backing allocation.
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(), self.owns_storage(), old(output)@.is_none(),
        ensures result.0 == self.pointer_spec(), result.1 == self.capacity_spec(),
            final(output)@.is_some(),
            final(output)@.unwrap().matches_range(result.0, 0, result.1 as nat),
            final(output)@.unwrap().len() == result.1,
            final(output)@.unwrap().view().contents == self.contents(),
    ))]
    #[cfg_attr(
        not(any(test, verus_keep_ghost)),
        expect(dead_code, reason = "Awaiting native State ownership integration")
    )]
    pub fn into_owned_raw_parts(
        self,
        #[cfg(verus_keep_ghost)] output: &mut Tracked<Option<PointsToSlice<u8>>>,
    ) -> (*mut u8, usize) {
        #[cfg(verus_keep_ghost)]
        proof! {
            *output = Tracked(Some(self.permission.get().into_owned()));
        }
        self.buf.into_raw_parts()
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == self.pointer_spec() as *const u8,
    ))]
    pub fn as_ptr(&self) -> *const u8 {
        self.buf.as_ptr()
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(),
        ensures result == self.capacity_spec(),
    ))]
    pub fn capacity(&self) -> usize {
        2 * (1 << self.window_bits)
    }

    /// Returns `Some(0)` for a full eight-byte match, a longer prefix otherwise,
    /// or `None` when the chain is exhausted.
    ///
    /// # Safety
    ///
    /// The Window must be initialized and contain eight bytes at `scan`.
    /// Entries followed in the nonempty masked chain within the counter budget
    /// must not advance positions. `best < 8`, `match_offset <= limit`, and
    /// `match_offset <= *current < scan` must hold.
    #[inline]
    #[allow(clippy::too_many_arguments)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(), self.storage_initialized(),
            scan as int + 8 <= self.capacity_spec(), best < 8,
            0 < prev.len(), match_offset <= limit, match_offset <= *old(current),
            ((*old(current)) as usize) < scan,
            model::ordered_chain(prev@, *old(current), limit, model::chain_budget(*old(chain))),
        ensures (result, *final(current), *final(chain)) == model::prefix_search(
                self.values(), prev@, scan, best, match_offset, *old(current), *old(chain), limit),
            *final(current) <= *old(current),
            result.is_none() ==> *final(chain) == 0 || *final(current) <= limit,
            result.is_some() ==> match_offset <= *final(current)
                && ((*final(current)) as usize) < scan
                && model::ordered_chain(prev@, *final(current), limit, model::chain_budget(*final(chain)))
                && (*final(current) == *old(current) || *final(current) > limit)
                && model::chain_budget(*final(chain)) <= model::chain_budget(*old(chain))
                && (result.unwrap() == 0 || best < result.unwrap() < 8)
                && model::longest(
                    self.values().subrange(scan as int, scan as int + 8),
                    self.values().subrange(*final(current) as int - match_offset,
                        *final(current) as int - match_offset + 8),
                    if result.unwrap() == 0 { 8nat } else { result.unwrap() as nat }),
    ))]
    pub(crate) unsafe fn find_prefix(
        &self,
        prev: &[u16],
        scan: usize,
        best: usize,
        match_offset: u16,
        current: &mut u16,
        chain: &mut u16,
        limit: u16,
    ) -> Option<usize> {
        let mask = prev.len() - 1;
        let word = unsafe { self.read_word8(scan) };
        #[cfg_attr(verus_keep_ghost, verus_spec(
            invariant self.valid(), self.storage_initialized(),
                scan as int + 8 <= self.capacity_spec(), best < 8,
                0 < prev.len(), mask == prev.len() - 1,
                match_offset <= limit, match_offset <= *current, ((*current) as usize) < scan,
                *current <= *old(current),
                *current == *old(current) || *current > limit,
                model::chain_budget(*chain) <= model::chain_budget(*old(chain)),
                model::ordered_chain(prev@, *current, limit, model::chain_budget(*chain)),
                crate::crc_word_specs::little_endian(word, 8)
                    == self.values().subrange(scan as int, scan as int + 8),
                model::prefix_search(self.values(), prev@, scan, best,
                    match_offset, *current, *chain, limit)
                    == model::prefix_search(self.values(), prev@, scan, best,
                        match_offset, *old(current), *old(chain), limit),
            decreases model::chain_budget(*chain),
        ))]
        loop {
            #[cfg(verus_keep_ghost)]
            proof! {
                reveal_with_fuel(model::prefix_search, 1);
                reveal_with_fuel(model::ordered_chain, 1);
            }
            let candidate = *current as usize - match_offset as usize;
            match unsafe { self.match_prefix8(word, candidate) } {
                None => {
                    #[cfg(verus_keep_ghost)]
                    proof! {
                        crate::encoder_match_prefix_proofs::prefix8_longest(
                            self.values().subrange(scan as int, scan as int + 8),
                            self.values().subrange(candidate as int, candidate as int + 8), 8);
                    }
                    return Some(0);
                }
                Some(count) => {
                    #[cfg(verus_keep_ghost)]
                    proof! {
                        crate::encoder_match_prefix_proofs::prefix8_longest(
                            self.values().subrange(scan as int, scan as int + 8),
                            self.values().subrange(candidate as int, candidate as int + 8), count as nat);
                    }
                    if count > best {
                        return Some(count);
                    }
                }
            }
            if !match_prefix::next_chain(prev, mask, current, chain, limit) {
                return None;
            }
        }
    }

    /// Returns the full initialized window allocation, including lookahead.
    #[inline]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(), self.storage_initialized(),
        ensures result@ == self.values(), result.len() == self.capacity_spec(),
    ))]
    pub fn filled(&self) -> &[u8] {
        unsafe {
            slice_ref(
                self.buf.as_ptr(),
                self.buf.len(),
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Ghost(0)),
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Tracked(self.permission.borrow().borrow())),
            )
        }
    }

    /// # Safety
    ///
    /// The `len` bytes starting at `offset` must be initialized and within this Window.
    #[inline]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(), self.storage_initialized(),
            offset as int + len <= self.capacity_spec(),
        ensures result@ == self.values().subrange(offset as int, offset as int + len),
            result.len() == len,
    ))]
    pub(crate) unsafe fn read_range(&self, offset: usize, len: usize) -> &[u8] {
        let ptr = self.buf.as_ptr().wrapping_add(offset);
        #[cfg(verus_keep_ghost)]
        proof! {
            vstd::arithmetic::div_mod::lemma_small_mod(
                self.pointer_spec().addr() as nat + offset as nat, usize::MAX as nat + 1);
        }
        unsafe {
            slice_ref(
                ptr,
                len,
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Ghost(offset as nat)),
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Tracked(self.permission.borrow().borrow())),
            )
        }
    }

    /// # Safety
    ///
    /// Both 258-byte ranges must be initialized and within this Window.
    /// Their first two bytes must match, and `candidate <= scan` must hold.
    #[cfg(target_arch = "x86")]
    #[inline]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(), self.storage_initialized(), candidate <= scan,
            scan as int + 258 <= self.capacity_spec(),
            model::matching(
                self.values().subrange(scan as int, scan as int + 258),
                self.values().subrange(candidate as int, candidate as int + 258), 2),
        ensures 2 <= result <= 258,
            model::longest(
                self.values().subrange(scan as int, scan as int + 258),
                self.values().subrange(candidate as int, candidate as int + 258), result as nat),
    ))]
    pub(crate) unsafe fn match_length(&self, scan: usize, candidate: usize) -> usize {
        let left = unsafe { self.read_range(scan + 2, 256) };
        let right = unsafe { self.read_range(candidate + 2, 256) };
        let tail = compare256::compare256_slice(left, right);
        #[cfg(verus_keep_ghost)]
        proof! {
            let full_left = self.values().subrange(scan as int, scan as int + 258);
            let full_right = self.values().subrange(candidate as int, candidate as int + 258);
            assert(left@.take(256) =~= left@);
            assert(right@.take(256) =~= right@);
            assert(left@ =~= full_left.skip(2));
            assert(right@ =~= full_right.skip(2));
            crate::encoder_match_prefix_proofs::extend_matching_prefix(
                full_left, full_right, 2, tail as nat);
        }
        tail + 2
    }

    /// # Safety
    ///
    /// The eight bytes starting at `offset` must be initialized and within this Window.
    #[inline]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(), self.storage_initialized(),
            offset as int + 8 <= self.capacity_spec(),
        ensures crate::crc_word_specs::little_endian(result, 8)
            == self.values().subrange(offset as int, offset as int + 8),
    ))]
    pub(crate) unsafe fn read_word8(&self, offset: usize) -> u64 {
        let bytes = unsafe { self.read_range(offset, 8) };
        let word = [
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ];
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(word@ =~= self.values().subrange(offset as int, offset as int + 8));
        }
        match_prefix::word8(&word)
    }

    /// Returns the first differing byte, or `None` when all eight bytes match.
    ///
    /// # Safety
    ///
    /// The eight bytes starting at `offset` must be initialized and within this Window.
    #[inline]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(), self.storage_initialized(),
            offset as int + 8 <= self.capacity_spec(),
        ensures result.is_none() == (crate::crc_word_specs::little_endian(scan, 8)
                == self.values().subrange(offset as int, offset as int + 8)),
            result.is_some() ==> result.unwrap() < 8
                && model::longest(crate::crc_word_specs::little_endian(scan, 8),
                    self.values().subrange(offset as int, offset as int + 8),
                    result.unwrap() as nat),
    ))]
    pub(crate) unsafe fn match_prefix8(&self, scan: u64, offset: usize) -> Option<usize> {
        let candidate = unsafe { self.read_word8(offset) };
        let difference = scan ^ candidate;
        if difference == 0 {
            #[cfg(verus_keep_ghost)]
            proof! {
                assert(scan == candidate) by (bit_vector) requires scan ^ candidate == 0;
            }
            None
        } else {
            #[cfg(verus_keep_ghost)]
            proof! { assert(model::word_pair(difference, scan, candidate)); }
            Some(match_prefix::zero_bytes(difference))
        }
    }

    /// # Safety
    ///
    /// The Window must be initialized, `candidate <= scan`, `offset <= 251`,
    /// and the 259-byte range starting at `scan` must be within the Window.
    #[inline]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(), self.storage_initialized(),
            candidate <= scan, offset <= 251,
            scan as int + 259 <= self.capacity_spec(),
        ensures result == (
            self.values().subrange(candidate as int + offset, candidate as int + offset + 8)
                == self.values().subrange(scan as int + offset, scan as int + offset + 8)
            && self.values().subrange(candidate as int, candidate as int + 8)
                == self.values().subrange(scan as int, scan as int + 8)),
    ))]
    pub(crate) unsafe fn probe_matches(
        &self,
        scan: usize,
        candidate: usize,
        offset: usize,
    ) -> bool {
        let end = unsafe { self.read_word8(candidate + offset) };
        if unsafe { self.match_prefix8(end, scan + offset) }.is_some() {
            return false;
        }
        let start = unsafe { self.read_word8(candidate) };
        unsafe { self.match_prefix8(start, scan) }.is_none()
    }

    /// # Safety
    ///
    /// The Window must be initialized and contain 259 bytes at `scan`.
    /// Probe offsets must be at most 251. Entries followed in the nonempty
    /// masked chain within the counter budget must not advance positions.
    /// `match_offset <= limit` and `match_offset <= *current < scan` must hold.
    #[inline]
    #[allow(clippy::too_many_arguments)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(), self.storage_initialized(),
            scan as int + 259 <= self.capacity_spec(), offset <= 251,
            0 < prev.len(), match_offset <= limit, match_offset <= *old(current),
            ((*old(current)) as usize) < scan,
            model::ordered_chain(prev@, *old(current), limit, model::chain_budget(*old(chain))),
        ensures (result, *final(current), *final(chain)) == model::probe_search(
                self.values(), prev@, scan, offset, match_offset, *old(current), *old(chain), limit),
            *final(current) <= *old(current),
            !result ==> *final(chain) == 0 || *final(current) <= limit,
            result ==> model::chain_budget(*final(chain)) <= model::chain_budget(*old(chain))
                && model::ordered_chain(prev@, *final(current), limit, model::chain_budget(*final(chain)))
                && (*final(current) == *old(current) || *final(current) > limit)
                && match_offset <= *final(current) && ((*final(current)) as usize) < scan
                && self.values().subrange(*final(current) as int - match_offset + offset,
                        *final(current) as int - match_offset + offset + 8)
                    == self.values().subrange(scan as int + offset, scan as int + offset + 8)
                && self.values().subrange(*final(current) as int - match_offset,
                        *final(current) as int - match_offset + 8)
                    == self.values().subrange(scan as int, scan as int + 8),
    ))]
    pub(crate) unsafe fn find_probe(
        &self,
        prev: &[u16],
        scan: usize,
        offset: usize,
        match_offset: u16,
        current: &mut u16,
        chain: &mut u16,
        limit: u16,
    ) -> bool {
        let mask = prev.len() - 1;
        #[cfg_attr(verus_keep_ghost, verus_spec(
            invariant self.valid(), self.storage_initialized(),
                scan as int + 259 <= self.capacity_spec(), offset <= 251,
                0 < prev.len(), mask == prev.len() - 1,
                match_offset <= limit, match_offset <= *current, ((*current) as usize) < scan,
                *current <= *old(current),
                *current == *old(current) || *current > limit,
                model::chain_budget(*chain) <= model::chain_budget(*old(chain)),
                model::probe_search(self.values(), prev@, scan, offset,
                    match_offset, *current, *chain, limit)
                    == model::probe_search(self.values(), prev@, scan, offset,
                        match_offset, *old(current), *old(chain), limit),
                model::ordered_chain(prev@, *current, limit, model::chain_budget(*chain)),
            decreases model::chain_budget(*chain),
        ))]
        loop {
            #[cfg(verus_keep_ghost)]
            proof! {
                reveal_with_fuel(model::probe_search, 1);
                reveal_with_fuel(model::ordered_chain, 1);
            }
            let candidate = *current as usize - match_offset as usize;
            if unsafe { self.probe_matches(scan, candidate, offset) } {
                return true;
            }
            if !match_prefix::next_chain(prev, mask, current, chain, limit) {
                return false;
            }
        }
    }

    /// Returns the full initialized window allocation, including lookahead.
    #[inline]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).valid(), old(self).storage_initialized(),
        ensures final(self).valid(), final(self).storage_initialized(),
            result@ == old(self).values(), result.len() == old(self).capacity_spec(),
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).released() == old(self).released(),
            final(self).owns_storage() == old(self).owns_storage(),
            forall|i: int| 0 <= i < old(self).capacity_spec() ==>
                #[trigger] final(self).contents()[i] == MemContents::Init(final(result)@[i]),
    ))]
    pub fn filled_mut(&mut self) -> &mut [u8] {
        unsafe {
            slice_mut(
                self.buf.as_mut_ptr(),
                self.buf.len(),
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Ghost(0)),
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Tracked(self.permission.borrow_mut().borrow_mut())),
            )
        }
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(), old(self).storage_initialized(),
            512 <= wsize <= 32768, 2 * wsize <= old(self).capacity_spec(),
            wsize < *old(start) <= 2 * wsize,
        ensures final(self).valid(), final(self).storage_initialized(),
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).released() == old(self).released(),
            final(self).owns_storage() == old(self).owns_storage(),
            final(self).values().take(wsize as int)
                == old(self).values().subrange(wsize as int, 2 * wsize as int),
            final(self).values().skip(wsize as int) == old(self).values().skip(wsize as int),
            *final(start) == *old(start) - wsize, 0 < *final(start) <= wsize,
            *final(match_start) as int == (if *old(match_start) >= wsize {
                *old(match_start) as int - wsize
            } else { 0 }),
            *final(prev_length) == (if *old(match_start) >= wsize { *old(prev_length) } else { 0 }),
            *final(insert) == (if *old(insert) <= *final(start) { *old(insert) } else { *final(start) }),
            *final(block_start) as int == (if *old(block_start) as int - wsize >= isize::MIN as int {
                *old(block_start) as int - wsize
            } else { *old(block_start) as int - wsize + usize::MAX as int + 1 }),
            forall|input: Seq<u8>, position: nat, lookahead: nat|
                *old(start) + lookahead <= 2 * wsize
                    && #[trigger] model::rle_pending_window(
                        input, old(self).values(), *old(start) as nat, position, lookahead) ==>
                    model::rle_source_window(
                        input, final(self).values(), *final(start) as nat, position, lookahead),
            forall|input: Seq<u8>, position: nat, lookahead: nat|
                *old(start) + lookahead <= 2 * wsize
                    && #[trigger] model::window_input(
                        input, old(self).values(), *old(start) as nat, position, lookahead) ==>
                    model::window_input(
                        input, final(self).values(), *final(start) as nat, position, lookahead),
    ))]
    pub(crate) fn shift(
        &mut self,
        wsize: usize,
        match_start: &mut u16,
        prev_length: &mut u16,
        start: &mut usize,
        block_start: &mut isize,
        insert: &mut usize,
    ) {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost after;
        }
        {
            let bytes = self.filled_mut();
            window_slide::shift(
                bytes,
                wsize,
                match_start,
                prev_length,
                start,
                block_start,
                insert,
            );
            #[cfg(verus_keep_ghost)]
            proof! { after = bytes@; }
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            self.storage_values();
            assert(self.values() =~= after) by {
                assert forall|i: int| 0 <= i < self.capacity_spec() implies
                    self.values()[i] == after[i] by {
                    assert(self.contents()[i] == MemContents::Init(after[i]));
                }
            }
        }
    }
}
