#[cfg(not(verus_keep_ghost))]
use crate::deflate::{huff_token, rle_token, symbol_tally, tree_tally, Value};
#[cfg(not(verus_keep_ghost))]
use crate::inflate::fill_region;
#[cfg(verus_keep_ghost)]
use crate::match_fill::fill_region;
use crate::weak_slice::WeakSliceMut;
#[cfg(verus_keep_ghost)]
use crate::{
    encoder_heap_initial_specs as frequency, encoder_history_proofs as token_history,
    encoder_history_specs as tokens, encoder_match_prefix_specs as window_model,
    encoder_symbol_specs as storage, huff_token, rle_token, symbol_tally, tree_tally,
    weak_slice::StoragePermission, Value,
};
use core::mem::MaybeUninit;
#[cfg(not(verus_keep_ghost))]
use core::slice::{
    from_raw_parts as slice_ref, from_raw_parts as slice_uninit_ref,
    from_raw_parts_mut as slice_mut, from_raw_parts_mut as slice_uninit_mut,
};
#[cfg(verus_keep_ghost)]
use vstd::{prelude::*, raw_ptr::MemContents, raw_slice::*};

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(crate) struct SymBuf<'a> {
    pub(super) buf: WeakSliceMut<'a, u8>,
    pub(super) filled: usize,
    #[cfg(verus_keep_ghost)]
    permission: Tracked<StoragePermission<'a, u8>>,
}

#[cfg(verus_keep_ghost)]
verus! {
impl<'a> SymBuf<'a> {
    // RFC mapping: DEFLATE (RFC 1951), section 3.2.5 (literal and length/distance symbols).
    // Internal ownership, initialization, and three-byte record invariant. The RFC does not
    // prescribe this storage layout.
    pub closed spec fn valid(&self) -> bool {
        3 <= self.buf.length() <= 98304 && self.buf.length() % 3 == 0
            && self.filled <= self.buf.length() && self.filled % 3 == 0
            && self.permission@.current().well_formed()
            && self.permission@.current().matches_range(self.buf.pointer(), 0, self.buf.length() as nat)
            && self.permission@.current().len() == self.buf.length()
            && self.permission@.current().initialized(0, self.filled as nat)
    }
    // RFC mapping: DEFLATE (RFC 1951), section 3.2.5 (literal and length/distance symbols).
    // Internal capacity of the symbol-record storage in bytes.
    pub closed spec fn capacity_spec(&self) -> usize { self.buf.length() }
    // RFC mapping: DEFLATE (RFC 1951), section 3.2.5 (literal and length/distance symbols).
    // Internal count of initialized symbol-record bytes in use.
    pub closed spec fn filled_spec(&self) -> usize { self.filled }
    // RFC mapping: DEFLATE (RFC 1951), section 3.2.5 (literal and length/distance symbols).
    // Internal model of the symbol-buffer address.
    pub closed spec fn pointer_spec(&self) -> *mut u8 { self.buf.pointer() }
    // RFC mapping: DEFLATE (RFC 1951), section 3.2.5 (literal and length/distance symbols).
    // Internal permission view of symbol-buffer memory cells.
    pub closed spec fn contents(&self) -> Seq<MemContents<u8>> {
        self.permission@.current().view().contents
    }
    // RFC mapping: DEFLATE (RFC 1951), section 3.2.5 (literal and length/distance symbols).
    // Internal initialized prefix that contains the buffered symbol records.
    pub closed spec fn bytes(&self) -> Seq<u8> {
        self.permission@.current().values(0, self.filled as nat)
    }
    // RFC mapping: DEFLATE (RFC 1951), section 3.2.5 (literal and length/distance symbols).
    // Internal byte sequence for the entire symbol storage.
    pub closed spec fn values(&self) -> Seq<u8> {
        self.permission@.current().values(0, self.buf.length() as nat)
    }
    // RFC mapping: DEFLATE (RFC 1951), section 3.2.5 (literal and length/distance symbols).
    // Internal condition that all symbol storage has initialized values.
    pub closed spec fn storage_initialized(&self) -> bool {
        self.permission@.current().initialized(0, self.buf.length() as nat)
    }
    // RFC mapping: DEFLATE (RFC 1951), section 3.2.5 (literal and length/distance symbols).
    // Decodes internal three-byte records into distance/value pairs, not wire-format Huffman codes.
    pub closed spec fn records(&self) -> Seq<(u16, u8)> {
        storage::records(self.values(), self.filled as nat)
    }
    // RFC mapping: DEFLATE (RFC 1951), section 3.2.5 (literal and length/distance symbols).
    // Internal distinction between owned and borrowed symbol storage.
    pub closed spec fn owns_storage(&self) -> bool { self.permission@.owned() }
    #[verifier::prophetic]
    // RFC mapping: DEFLATE (RFC 1951), section 3.2.5 (literal and length/distance symbols).
    // Internal permission returned for borrowed storage on release, or no borrowed permission for
    // owned storage.
    pub closed spec fn released(&self) -> Option<SliceData<u8>> { self.permission@.released() }

    pub(crate) proof fn storage_shape(&self)
        requires self.valid(),
        ensures self.contents().len() == self.capacity_spec(),
            self.values().len() == self.capacity_spec(),
            self.bytes().len() == self.filled_spec(),
            self.bytes() == self.values().take(self.filled_spec() as int),
            self.records() == storage::records(self.bytes(), self.filled_spec() as nat),
            self.storage_initialized() ==> forall|i: int| 0 <= i < self.capacity_spec() ==>
                #[trigger] self.contents()[i] == MemContents::Init(self.values()[i]),
            3 <= self.capacity_spec() <= 98304, self.capacity_spec() % 3 == 0,
            self.filled_spec() <= self.capacity_spec(), self.filled_spec() % 3 == 0,
    {
        assert(self.bytes() =~= self.values().take(self.filled_spec() as int));
        assert(self.records() =~= storage::records(self.bytes(), self.filled_spec() as nat));
    }

    pub proof fn release_frame(&self)
        requires self.valid(),
        ensures self.contents().len() == self.capacity_spec(),
            has_resolved(*self) && self.released().is_some()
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
impl<'a> SymBuf<'a> {
    /// # Safety
    ///
    /// `ptr` must exclusively own `lit_bufsize * 3` writable bytes for `'a`,
    /// with `lit_bufsize` in `1..=32768`. The storage need not be initialized.
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires 1 <= lit_bufsize <= 32768,
            permission@.current().matches_range(ptr, 0, (lit_bufsize * 3) as nat),
            permission@.current().len() == lit_bufsize * 3,
        ensures result.valid(), result.filled_spec() == 0,
            result.capacity_spec() == lit_bufsize * 3, result.pointer_spec() == ptr,
            result.contents() == permission@.current().view().contents,
            result.owns_storage() == permission@.owned(),
            result.released() == permission@.released(),
            result.released().is_none() == result.owns_storage(),
    ))]
    pub(crate) unsafe fn from_raw_parts(
        ptr: *mut u8,
        lit_bufsize: usize,
        #[cfg(verus_keep_ghost)] permission: Tracked<StoragePermission<'a, u8>>,
    ) -> Self {
        Self {
            buf: unsafe { WeakSliceMut::from_raw_parts_mut(ptr, lit_bufsize * 3) },
            filled: 0,
            #[cfg(verus_keep_ghost)]
            permission,
        }
    }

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
    pub(crate) fn into_owned_raw_parts(
        self,
        #[cfg(verus_keep_ghost)] output: &mut Tracked<Option<PointsToSlice<u8>>>,
    ) -> (*mut u8, usize) {
        #[cfg(verus_keep_ghost)]
        proof! { *output = Tracked(Some(self.permission.get().into_owned())); }
        self.buf.into_raw_parts()
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(),
        ensures result@ == self.bytes(), result.len() == self.filled_spec(),
    ))]
    pub(crate) fn as_bytes(&self) -> &[u8] {
        unsafe {
            slice_ref(
                self.buf.as_ptr(),
                self.filled,
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Ghost(0)),
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Tracked(self.permission.borrow().borrow())),
            )
        }
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == (self.filled_spec() == 0),
    ))]
    pub fn is_empty(&self) -> bool {
        self.filled == 0
    }

    /// # Safety
    ///
    /// `ptr` must exclusively own a writable range of this buffer's capacity
    /// for `'a`, disjoint from this buffer's storage.
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(),
            permission@.current().matches_range(ptr, 0, self.capacity_spec() as nat),
            permission@.current().len() == self.capacity_spec(),
        ensures result.valid(), result.pointer_spec() == ptr,
            result.capacity_spec() == self.capacity_spec(), result.filled_spec() == self.filled_spec(),
            result.contents() == self.contents(), result.bytes() == self.bytes(),
            result.storage_initialized() == self.storage_initialized(), result.records() == self.records(),
            result.owns_storage() == permission@.owned(),
            result.released() == permission@.released(),
            result.released().is_none() == result.owns_storage(),
    ))]
    pub(crate) unsafe fn clone_to(
        &self,
        ptr: *mut u8,
        #[cfg(verus_keep_ghost)] mut permission: Tracked<StoragePermission<'a, u8>>,
    ) -> Self {
        {
            let source = unsafe {
                slice_uninit_ref(
                    self.buf.as_ptr() as *const MaybeUninit<u8>,
                    self.buf.len(),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Ghost(0)),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Tracked(self.permission.borrow().borrow())),
                )
            };
            let destination = unsafe {
                slice_uninit_mut(
                    ptr as *mut MaybeUninit<u8>,
                    self.buf.len(),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Ghost(0)),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Tracked(permission.borrow_mut().borrow_mut())),
                )
            };
            destination.copy_from_slice(source);
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(permission@.current().view().contents == self.permission@.current().view().contents);
            assert(permission@.current().initialized(0, self.buf.length() as nat)
                == self.permission@.current().initialized(0, self.buf.length() as nat));
        }
        Self {
            buf: unsafe { WeakSliceMut::from_raw_parts_mut(ptr, self.buf.len()) },
            filled: self.filled,
            #[cfg(verus_keep_ghost)]
            permission,
        }
    }

    /// Zeroes the storage without first assuming that it is initialized.
    #[inline]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(),
        ensures final(self).valid(), final(self).storage_initialized(),
            final(self).filled_spec() == 0,
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).released() == old(self).released(),
            final(self).owns_storage() == old(self).owns_storage(),
            forall|i: int| 0 <= i < final(self).capacity_spec() ==>
                #[trigger] final(self).contents()[i] == MemContents::Init(0u8),
            storage::zero_tail(final(self).values(), 0),
            final(self).bytes() == Seq::<u8>::empty(),
            final(self).records() == Seq::<(u16, u8)>::empty(),
    ))]
    pub(crate) fn clear(&mut self) {
        {
            let bytes = unsafe {
                slice_uninit_mut(
                    self.buf.as_mut_ptr() as *mut MaybeUninit<u8>,
                    self.buf.len(),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Ghost(0)),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Tracked(self.permission.borrow_mut().borrow_mut())),
                )
            };
            fill_region(bytes, MaybeUninit::new(0));
        }
        self.filled = 0;
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).valid(), old(self).storage_initialized(),
            old(self).filled_spec() + 6 <= old(self).capacity_spec(),
            storage::zero_tail(old(self).values(), old(self).filled_spec() as nat),
            286 <= old(tree).len(), old(tree)@[256].a == 1,
            frequency::frequency_sum(old(tree)@, 286) == old(self).filled_spec() / 3 + 1,
        ensures final(self).valid(), final(self).storage_initialized(),
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).released() == old(self).released(),
            final(self).owns_storage() == old(self).owns_storage(),
            final(self).filled_spec() == old(self).filled_spec() + 3,
            final(self).filled_spec() + 3 <= final(self).capacity_spec(),
            final(self).values() == old(self).values().update(old(self).filled_spec() as int + 2, byte),
            final(self).records() == old(self).records().push((0u16, byte)),
            storage::zero_tail(final(self).values(), final(self).filled_spec() as nat),
            storage::valid_records(old(self).records()) ==> storage::valid_records(final(self).records()),
            forall|input: Seq<u8>, origin: nat, position: nat|
                #[trigger] tokens::prefix(input, origin, old(self).records(), position)
                    && position < input.len() && input[position as int] == byte ==>
                    tokens::prefix(input, origin, final(self).records(), position + 1),
            final(tree).len() == old(tree).len(), final(tree)@[256].a == 1,
            frequency::frequency_sum(final(tree)@, 286) == final(self).filled_spec() / 3 + 1,
            final(tree)@[byte as int].a == old(tree)@[byte as int].a + 1,
            forall|i: int| 0 <= i < old(tree).len() ==> #[trigger] final(tree)@[i].b == old(tree)@[i].b,
            forall|i: int| 0 <= i < old(tree).len() && i != byte ==>
                #[trigger] final(tree)@[i].a == old(tree)@[i].a,
            storage::literal_histogram(old(tree)@, old(self).records())
                ==> storage::literal_histogram(final(tree)@, final(self).records()),
            storage::length_histogram(old(tree)@, old(self).records())
                ==> storage::length_histogram(final(tree)@, final(self).records()),
            forall|distance: Seq<Value>|
                #[trigger] storage::distance_histogram(distance, old(self).records())
                    ==> storage::distance_histogram(distance, final(self).records()),
            result == (final(self).filled_spec() == final(self).capacity_spec() - 3),
            !result ==> final(self).filled_spec() + 6 <= final(self).capacity_spec(),
    ))]
    pub(crate) fn tally_lit(&mut self, tree: &mut [Value], byte: u8) -> bool {
        let bytes = unsafe {
            slice_mut(
                self.buf.as_mut_ptr(),
                self.buf.len(),
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Ghost(0)),
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Tracked(self.permission.borrow_mut().borrow_mut())),
            )
        };
        symbol_tally::literal(bytes, &mut self.filled, tree, byte)
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).valid(), old(self).storage_initialized(),
            old(self).filled_spec() + 6 <= old(self).capacity_spec(),
            storage::zero_tail(old(self).values(), old(self).filled_spec() as nat),
            286 <= old(literal).len(), 30 <= old(distance).len(), old(literal)@[256].a == 1,
            frequency::frequency_sum(old(literal)@, 286) == old(self).filled_spec() / 3 + 1,
            frequency::frequency_sum(old(distance)@, 30) <= old(self).filled_spec() / 3,
            crate::tree_parameters::MIN_LOOKAHEAD <= window_size <= 32768,
            1 <= dist, dist - 1 < window_size - crate::tree_parameters::MIN_LOOKAHEAD,
            len < 256,
        ensures final(self).valid(), final(self).storage_initialized(),
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).released() == old(self).released(),
            final(self).owns_storage() == old(self).owns_storage(),
            final(self).filled_spec() == old(self).filled_spec() + 3,
            final(self).filled_spec() + 3 <= final(self).capacity_spec(),
            final(self).values() == old(self).values().update(old(self).filled_spec() as int, (dist % 256) as u8)
                .update(old(self).filled_spec() as int + 1, (dist / 256) as u8)
                .update(old(self).filled_spec() as int + 2, len as u8),
            final(self).records() == old(self).records().push((dist as u16, len as u8)),
            storage::zero_tail(final(self).values(), final(self).filled_spec() as nat),
            storage::valid_records(old(self).records()) ==> storage::valid_records(final(self).records()),
            forall|input: Seq<u8>, origin: nat, position: nat|
                #[trigger] tokens::prefix(input, origin, old(self).records(), position)
                    && dist <= position && position + len + 3 <= input.len()
                    && input.take(position as int)
                        + crate::match_copy_specs::repeated(input.take(position as int), dist as nat, len as nat + 3)
                        == input.take((position + len + 3) as int) ==>
                    tokens::prefix(input, origin, final(self).records(), (position + len + 3) as nat),
            *final(matches) as int == if *old(matches) < 255 { *old(matches) as int + 1 } else { 255 },
            final(literal).len() == old(literal).len(), final(distance).len() == old(distance).len(),
            final(literal)@[256].a == 1,
            frequency::frequency_sum(final(literal)@, 286) == final(self).filled_spec() / 3 + 1,
            frequency::frequency_sum(final(distance)@, 30) == frequency::frequency_sum(old(distance)@, 30) + 1,
            frequency::frequency_sum(final(distance)@, 30) <= final(self).filled_spec() / 3,
            storage::literal_histogram(old(literal)@, old(self).records())
                ==> storage::literal_histogram(final(literal)@, final(self).records()),
            storage::length_histogram(old(literal)@, old(self).records())
                ==> storage::length_histogram(final(literal)@, final(self).records()),
            storage::distance_histogram(old(distance)@, old(self).records())
                ==> storage::distance_histogram(final(distance)@, final(self).records()),
            forall|i: int| 0 <= i < old(literal).len() ==> #[trigger] final(literal)@[i].b == old(literal)@[i].b,
            forall|i: int| 0 <= i < old(distance).len() ==> #[trigger] final(distance)@[i].b == old(distance)@[i].b,
            forall|i: int| 0 <= i < old(literal).len() && (i < 257 || i >= 286) ==>
                #[trigger] final(literal)@[i].a == old(literal)@[i].a,
            forall|i: int| 30 <= i < old(distance).len() ==> #[trigger] final(distance)@[i].a == old(distance)@[i].a,
            result == (final(self).filled_spec() == final(self).capacity_spec() - 3),
            !result ==> final(self).filled_spec() + 6 <= final(self).capacity_spec(),
    ))]
    pub(crate) fn tally_match(
        &mut self,
        literal: &mut [Value],
        distance: &mut [Value],
        matches: &mut u8,
        window_size: usize,
        dist: usize,
        len: usize,
    ) -> bool {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost before_records = self.records();
            let ghost before_literal = literal@;
            let ghost after_bytes;
        }
        let flush;
        {
            let bytes = unsafe {
                slice_mut(
                    self.buf.as_mut_ptr(),
                    self.buf.len(),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Ghost(0)),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Tracked(self.permission.borrow_mut().borrow_mut())),
                )
            };
            #[cfg(verus_keep_ghost)]
            proof! {
                assert(storage::records(bytes@, self.filled as nat) == before_records);
            }
            flush = symbol_tally::matched(
                bytes,
                &mut self.filled,
                literal,
                distance,
                matches,
                window_size,
                (dist, len),
            );
            #[cfg(verus_keep_ghost)]
            proof! {
                assert(storage::valid_records(before_records)
                    ==> storage::valid_records(storage::records(bytes@, self.filled as nat)));
                assert(storage::literal_histogram(before_literal, before_records)
                    ==> storage::literal_histogram(literal@, storage::records(bytes@, self.filled as nat)));
                after_bytes = bytes@;
            }
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(self.values() =~= after_bytes);
            assert(self.records() == storage::records(after_bytes, self.filled as nat));
        }
        flush
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).valid(), old(self).storage_initialized(),
            old(self).filled_spec() + 6 <= old(self).capacity_spec(),
            storage::zero_tail(old(self).values(), old(self).filled_spec() as nat),
            *old(lookahead) > 0, *old(start) + *old(lookahead) <= window.len(),
            286 <= old(tree).len(), old(tree)@[256].a == 1,
            frequency::frequency_sum(old(tree)@, 286) == old(self).filled_spec() / 3 + 1,
        ensures final(self).valid(), final(self).storage_initialized(),
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).released() == old(self).released(),
            final(self).owns_storage() == old(self).owns_storage(),
            1 <= *final(start) - *old(start) <= *old(lookahead),
            *final(lookahead) < *old(lookahead),
            *final(start) + *final(lookahead) == *old(start) + *old(lookahead),
            final(self).filled_spec() == old(self).filled_spec() + 3 * (*final(start) - *old(start)),
            final(self).filled_spec() + 3 <= final(self).capacity_spec(),
            storage::zero_tail(final(self).values(), final(self).filled_spec() as nat),
            storage::valid_records(old(self).records()) ==> storage::valid_records(final(self).records()),
            final(tree).len() == old(tree).len(), final(tree)@[256].a == 1,
            frequency::frequency_sum(final(tree)@, 286) == final(self).filled_spec() / 3 + 1,
            result == (final(self).filled_spec() == final(self).capacity_spec() - 3),
            !result ==> final(self).filled_spec() + 6 <= final(self).capacity_spec() && *final(lookahead) == 0,
            forall|input: Seq<u8>, origin: nat, position: nat|
                #[trigger] tokens::prefix(input, origin, old(self).records(), position)
                    && window_model::window_input(input, window@, *old(start) as nat, position, *old(lookahead) as nat) ==>
                    tokens::prefix(input, origin, final(self).records(), (position + *final(start) - *old(start)) as nat)
                    && window_model::window_input(input, window@, *final(start) as nat,
                        (position + *final(start) - *old(start)) as nat, *final(lookahead) as nat),
            storage::literal_histogram(old(tree)@, old(self).records())
                ==> storage::literal_histogram(final(tree)@, final(self).records()),
            storage::length_histogram(old(tree)@, old(self).records())
                ==> storage::length_histogram(final(tree)@, final(self).records()),
            forall|distance: Seq<Value>| #[trigger] storage::distance_histogram(distance, old(self).records())
                ==> storage::distance_histogram(distance, final(self).records()),
            forall|i: int| 0 <= i < old(tree).len() ==> #[trigger] final(tree)@[i].b == old(tree)@[i].b,
    ))]
    pub(crate) fn huff_batch(
        &mut self,
        window: &[u8],
        tree: &mut [Value],
        lookahead: &mut usize,
        start: &mut usize,
    ) -> bool {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost before_records = self.records();
            let ghost before_start = *start;
            let ghost before_lookahead = *lookahead;
            let ghost after_bytes;
        }
        let flush;
        {
            let bytes = unsafe {
                slice_mut(
                    self.buf.as_mut_ptr(),
                    self.buf.len(),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Ghost(0)),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Tracked(self.permission.borrow_mut().borrow_mut())),
                )
            };
            #[cfg(verus_keep_ghost)]
            proof! {
                assert(storage::records(bytes@, self.filled as nat) == before_records);
            }
            flush = huff_token::batch(window, bytes, &mut self.filled, tree, lookahead, start);
            #[cfg(verus_keep_ghost)]
            proof! {
                assert(storage::valid_records(before_records)
                    ==> storage::valid_records(storage::records(bytes@, self.filled as nat)));
                assert forall|input: Seq<u8>, origin: nat, position: nat|
                    #[trigger] tokens::prefix(input, origin, before_records, position)
                        && window_model::window_input(input, window@, before_start as nat, position, before_lookahead as nat)
                    implies tokens::prefix(input, origin, storage::records(bytes@, self.filled as nat),
                        (position + *start - before_start) as nat)
                        && window_model::window_input(input, window@, *start as nat,
                            (position + *start - before_start) as nat, *lookahead as nat) by {}
                after_bytes = bytes@;
            }
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(self.values() =~= after_bytes);
            assert(self.records() == storage::records(after_bytes, self.filled as nat));
        }
        flush
    }

    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).valid(), old(self).storage_initialized(),
            old(self).filled_spec() + 6 <= old(self).capacity_spec(),
            storage::zero_tail(old(self).values(), old(self).filled_spec() as nat),
            *old(prior) < 3, 0 < *old(lookahead),
            *old(start) + 258 <= window_size <= window.len(),
            *old(start) + *old(lookahead) <= window_size, 262 < history_size <= 32768,
            286 <= old(literal).len(), 30 <= old(distance).len(), old(literal)@[256].a == 1,
            frequency::frequency_sum(old(literal)@, 286) == old(self).filled_spec() / 3 + 1,
            frequency::frequency_sum(old(distance)@, 30) <= old(self).filled_spec() / 3,
        ensures final(self).valid(), final(self).storage_initialized(),
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).released() == old(self).released(), *final(prior) < 3,
            final(self).owns_storage() == old(self).owns_storage(),
            frequency::frequency_sum(old(distance)@, 30)
                <= frequency::frequency_sum(final(distance)@, 30),
            *final(matches) as int == if *old(matches) as int
                + frequency::frequency_sum(final(distance)@, 30)
                - frequency::frequency_sum(old(distance)@, 30) < 255 {
                *old(matches) as int + frequency::frequency_sum(final(distance)@, 30)
                    - frequency::frequency_sum(old(distance)@, 30)
            } else { 255 },
            1 <= *final(start) - *old(start) <= *old(lookahead),
            *final(lookahead) < *old(lookahead),
            *final(start) + *final(lookahead) == *old(start) + *old(lookahead),
            final(self).filled_spec() > old(self).filled_spec(),
            final(self).filled_spec() + 3 <= final(self).capacity_spec(),
            storage::zero_tail(final(self).values(), final(self).filled_spec() as nat),
            storage::valid_records(old(self).records()) ==> storage::valid_records(final(self).records()),
            final(literal).len() == old(literal).len(), final(distance).len() == old(distance).len(),
            final(literal)@[256].a == 1,
            frequency::frequency_sum(final(literal)@, 286) == final(self).filled_spec() / 3 + 1,
            frequency::frequency_sum(final(distance)@, 30) <= final(self).filled_spec() / 3,
            result == (final(self).filled_spec() == final(self).capacity_spec() - 3),
            !result ==> final(self).filled_spec() + 6 <= final(self).capacity_spec() && *final(lookahead) < 262,
            forall|input: Seq<u8>, origin: nat, position: nat|
                #[trigger] tokens::prefix(input, origin, old(self).records(), position)
                    && window_model::window_input(input, window@, *old(start) as nat, position, *old(lookahead) as nat)
                    && (*old(start) == 0 || position > 0) ==>
                    tokens::prefix(input, origin, final(self).records(), (position + *final(start) - *old(start)) as nat)
                    && window_model::window_input(input, window@, *final(start) as nat,
                        (position + *final(start) - *old(start)) as nat, *final(lookahead) as nat),
            storage::literal_histogram(old(literal)@, old(self).records())
                ==> storage::literal_histogram(final(literal)@, final(self).records()),
            storage::length_histogram(old(literal)@, old(self).records())
                ==> storage::length_histogram(final(literal)@, final(self).records()),
            storage::distance_histogram(old(distance)@, old(self).records())
                ==> storage::distance_histogram(final(distance)@, final(self).records()),
    ))]
    pub(crate) fn rle_batch(
        &mut self,
        window: &[u8],
        window_size: usize,
        history_size: usize,
        literal: &mut [Value],
        distance: &mut [Value],
        matches: &mut u8,
        lookahead: &mut usize,
        start: &mut usize,
        prior: &mut usize,
    ) -> bool {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost after_bytes;
        }
        let flush;
        {
            let bytes = unsafe {
                slice_mut(
                    self.buf.as_mut_ptr(),
                    self.buf.len(),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Ghost(0)),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Tracked(self.permission.borrow_mut().borrow_mut())),
                )
            };
            flush = rle_token::batch(
                window,
                window_size,
                history_size,
                bytes,
                &mut self.filled,
                literal,
                distance,
                matches,
                lookahead,
                start,
                prior,
            );
            #[cfg(verus_keep_ghost)]
            proof! {
                after_bytes = bytes@;
            }
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(self.values() =~= after_bytes);
            assert(self.records() == storage::records(after_bytes, self.filled as nat));
        }
        flush
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(),
            286 <= old(literal).len(), 30 <= old(distance).len(), 19 <= old(bit_lengths).len(),
        ensures final(self).valid(), final(self).storage_initialized(), final(self).filled_spec() == 0,
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).released() == old(self).released(),
            final(self).owns_storage() == old(self).owns_storage(),
            forall|i: int| 0 <= i < final(self).capacity_spec() ==>
                #[trigger] final(self).contents()[i] == MemContents::Init(0u8),
            storage::zero_tail(final(self).values(), 0),
            final(self).bytes() == Seq::<u8>::empty(),
            final(self).records() == Seq::<(u16, u8)>::empty(),
            storage::records(final(self).bytes(), 0) == Seq::<(u16, u8)>::empty(),
            storage::literal_histogram(final(literal)@, Seq::<(u16, u8)>::empty()),
            storage::length_histogram(final(literal)@, Seq::<(u16, u8)>::empty()),
            storage::distance_histogram(final(distance)@, Seq::<(u16, u8)>::empty()),
            forall|input: Seq<u8>, origin: nat| origin <= input.len() ==>
                #[trigger] tokens::prefix(input, origin, storage::records(final(self).bytes(), 0), origin),
            *final(optimal) == 0, *final(fixed) == 0, *final(matches) == 0,
            final(literal).len() == old(literal).len(),
            final(distance).len() == old(distance).len(), final(bit_lengths).len() == old(bit_lengths).len(),
            frequency::frequency_sum(final(literal)@, 286) == 1,
            frequency::frequency_sum(final(distance)@, 30) == 0,
            frequency::frequency_sum(final(bit_lengths)@, 19) == 0,
            forall|node: int| 0 <= node < 286 ==>
                #[trigger] final(literal)@[node].a == if node == 256 { 1int } else { 0int },
            forall|node: int| 0 <= node < 30 ==> #[trigger] final(distance)@[node].a == 0,
            forall|node: int| 0 <= node < 19 ==> #[trigger] final(bit_lengths)@[node].a == 0,
            forall|node: int| 0 <= node < old(literal).len() ==> #[trigger] final(literal)@[node].b == old(literal)@[node].b,
            forall|node: int| 0 <= node < old(distance).len() ==> #[trigger] final(distance)@[node].b == old(distance)@[node].b,
            forall|node: int| 0 <= node < old(bit_lengths).len() ==> #[trigger] final(bit_lengths)@[node].b == old(bit_lengths)@[node].b,
            forall|node: int| 286 <= node < old(literal).len() ==> #[trigger] final(literal)@[node].a == old(literal)@[node].a,
            forall|node: int| 30 <= node < old(distance).len() ==> #[trigger] final(distance)@[node].a == old(distance)@[node].a,
            forall|node: int| 19 <= node < old(bit_lengths).len() ==> #[trigger] final(bit_lengths)@[node].a == old(bit_lengths)@[node].a,
    ))]
    pub(crate) fn initialize_state_block(
        &mut self,
        literal: &mut [Value],
        distance: &mut [Value],
        bit_lengths: &mut [Value],
        optimal: &mut usize,
        fixed: &mut usize,
        matches: &mut u8,
    ) {
        self.initialize_block(literal, distance, bit_lengths, optimal, fixed);
        *matches = 0;
    }

    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(),
            286 <= old(literal).len(), 30 <= old(distance).len(), 19 <= old(bit_lengths).len(),
        ensures final(self).valid(), final(self).storage_initialized(), final(self).filled_spec() == 0,
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).released() == old(self).released(),
            final(self).owns_storage() == old(self).owns_storage(),
            forall|i: int| 0 <= i < final(self).capacity_spec() ==>
                #[trigger] final(self).contents()[i] == MemContents::Init(0u8),
            storage::zero_tail(final(self).values(), 0),
            final(self).bytes() == Seq::<u8>::empty(),
            final(self).records() == Seq::<(u16, u8)>::empty(),
            storage::records(final(self).bytes(), 0) == Seq::<(u16, u8)>::empty(),
            storage::literal_histogram(final(literal)@, Seq::<(u16, u8)>::empty()),
            storage::length_histogram(final(literal)@, Seq::<(u16, u8)>::empty()),
            storage::distance_histogram(final(distance)@, Seq::<(u16, u8)>::empty()),
            forall|input: Seq<u8>, origin: nat| origin <= input.len() ==>
                #[trigger] tokens::prefix(input, origin, storage::records(final(self).bytes(), 0), origin),
            *final(optimal) == 0, *final(fixed) == 0,
            final(literal).len() == old(literal).len(),
            final(distance).len() == old(distance).len(), final(bit_lengths).len() == old(bit_lengths).len(),
            frequency::frequency_sum(final(literal)@, 286) == 1,
            frequency::frequency_sum(final(distance)@, 30) == 0,
            frequency::frequency_sum(final(bit_lengths)@, 19) == 0,
            forall|node: int| 0 <= node < 286 ==>
                #[trigger] final(literal)@[node].a == if node == 256 { 1int } else { 0int },
            forall|node: int| 0 <= node < 30 ==> #[trigger] final(distance)@[node].a == 0,
            forall|node: int| 0 <= node < 19 ==> #[trigger] final(bit_lengths)@[node].a == 0,
            forall|node: int| 0 <= node < old(literal).len() ==> #[trigger] final(literal)@[node].b == old(literal)@[node].b,
            forall|node: int| 0 <= node < old(distance).len() ==> #[trigger] final(distance)@[node].b == old(distance)@[node].b,
            forall|node: int| 0 <= node < old(bit_lengths).len() ==> #[trigger] final(bit_lengths)@[node].b == old(bit_lengths)@[node].b,
            forall|node: int| 286 <= node < old(literal).len() ==> #[trigger] final(literal)@[node].a == old(literal)@[node].a,
            forall|node: int| 30 <= node < old(distance).len() ==> #[trigger] final(distance)@[node].a == old(distance)@[node].a,
            forall|node: int| 19 <= node < old(bit_lengths).len() ==> #[trigger] final(bit_lengths)@[node].a == old(bit_lengths)@[node].a,
    ))]
    pub(crate) fn initialize_block(
        &mut self,
        literal: &mut [Value],
        distance: &mut [Value],
        bit_lengths: &mut [Value],
        optimal: &mut usize,
        fixed: &mut usize,
    ) {
        tree_tally::initialize(literal, distance, bit_lengths);
        *optimal = 0;
        *fixed = 0;
        self.clear();
        #[cfg(verus_keep_ghost)]
        proof! {
            assert forall|input: Seq<u8>, origin: nat| origin <= input.len() implies
                #[trigger] tokens::prefix(input, origin, storage::records(self.bytes(), 0), origin) by {
                token_history::empty(input, origin);
            }
        }
    }
}
