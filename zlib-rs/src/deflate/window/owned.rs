#[cfg(not(verus_keep_ghost))]
use crate::deflate::window_slide;
#[cfg(verus_keep_ghost)]
use crate::weak_slice::StoragePermission;
use crate::weak_slice::WeakSliceMut;
#[cfg(verus_keep_ghost)]
use crate::{encoder_match_prefix_specs as model, window_slide};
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
    pub closed spec fn valid(&self) -> bool {
        8 <= self.window_bits <= 15
            && 512 <= self.buf.length() <= 65536
            && self.buf.length() as int == 2 * (1usize << self.window_bits) as int
            && self.permission@.current().well_formed()
            && self.permission@.current().matches_range(self.buf.pointer(), 0, self.buf.length() as nat)
            && self.permission@.current().len() == self.buf.length()
    }

    pub closed spec fn capacity_spec(&self) -> usize { self.buf.length() }
    pub closed spec fn pointer_spec(&self) -> *mut u8 { self.buf.pointer() }
    pub closed spec fn owns_storage(&self) -> bool { self.permission@.owned() }
    pub closed spec fn contents(&self) -> Seq<MemContents<u8>> {
        self.permission@.current().view().contents
    }
    pub closed spec fn values(&self) -> Seq<u8> {
        self.permission@.current().values(0, self.buf.length() as nat)
    }
    pub closed spec fn storage_initialized(&self) -> bool {
        self.permission@.current().initialized(0, self.buf.length() as nat)
    }
    #[verifier::prophetic]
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
