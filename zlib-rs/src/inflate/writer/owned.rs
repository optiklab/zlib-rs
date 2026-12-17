#[cfg(not(verus_keep_ghost))]
use super::super::{
    literal_output, match_append, match_fill, match_nonoverlap, stored_copy, window::Window,
};
use crate::{cpu_features::CpuFeatures, weak_slice::WeakSliceMut};
#[cfg(verus_keep_ghost)]
use crate::{
    literal_output, literal_output_specs as output, match_append, match_copy_specs as matches,
    match_fill, match_nonoverlap, stored_copy, weak_slice::SlicePermission, window_owned::Window,
};
use core::mem::MaybeUninit;
use core::ops::Range;
#[cfg(not(verus_keep_ghost))]
use core::slice::{
    from_raw_parts as slice_ref, from_raw_parts as slice_uninit_ref,
    from_raw_parts_mut as slice_uninit_mut,
};
#[cfg(verus_keep_ghost)]
use vstd::std_specs::maybe_uninit::MaybeUninitAdditionalSpecFns;
#[cfg(verus_keep_ghost)]
use vstd::{prelude::*, raw_ptr::MemContents, raw_slice::*};

/// # Safety
///
/// `from` must be nonnull and valid for a shared slice of `N` possibly
/// uninitialized cells, including when `N` is zero.
#[inline(always)]
#[cfg_attr(verus_keep_ghost, verus_verify)]
#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires permission@.matches_range(from as *mut u8, start@, N as nat),
    ensures forall|i: int| 0 <= i < N ==>
        #[trigger] result@[i].mem_contents() == permission@.view().contents[start@ + i],
))]
pub(super) unsafe fn load_chunk<const N: usize>(
    from: *const MaybeUninit<u8>,
    #[cfg(verus_keep_ghost)] start: Ghost<nat>,
    #[cfg(verus_keep_ghost)] permission: Tracked<&PointsToSlice<u8>>,
) -> [MaybeUninit<u8>; N] {
    let bytes = unsafe {
        slice_uninit_ref(
            from,
            N,
            #[cfg(verus_keep_ghost)]
            verus_exec_expr!(Ghost(start@)),
            #[cfg(verus_keep_ghost)]
            permission,
        )
    };
    let mut chunk = [MaybeUninit::uninit(); N];
    chunk.copy_from_slice(bytes);
    chunk
}

/// # Safety
///
/// `out` must be nonnull and valid for an exclusive slice of `count` cells,
/// including when `count` is zero, and `count <= N`.
#[inline(always)]
#[cfg_attr(verus_keep_ghost, verus_verify)]
#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires count <= N,
        permission@.matches_range(out as *mut u8, start@, count as nat),
    ensures mut_ref_future(permission@).ptr() == permission@.ptr(),
        mut_ref_future(permission@).len() == permission@.len(),
        mut_ref_future(permission@).matches_range(out as *mut u8, start@, count as nat),
        forall|i: int| 0 <= i < permission@.len() ==>
            #[trigger] mut_ref_future(permission@).view().contents[i] ==
                if start@ <= i < start@ + count {
                    chunk@[i - start@].mem_contents()
                } else { permission@.view().contents[i] },
))]
pub(super) unsafe fn store_chunk_prefix<const N: usize>(
    out: *mut MaybeUninit<u8>,
    chunk: [MaybeUninit<u8>; N],
    count: usize,
    #[cfg(verus_keep_ghost)] start: Ghost<nat>,
    #[cfg(verus_keep_ghost)] permission: Tracked<&mut PointsToSlice<u8>>,
) {
    let buffer = unsafe {
        slice_uninit_mut(
            out,
            count,
            #[cfg(verus_keep_ghost)]
            verus_exec_expr!(Ghost(start@)),
            #[cfg(verus_keep_ghost)]
            permission,
        )
    };
    buffer.copy_from_slice(&chunk[..count]);
}

#[cfg(verus_keep_ghost)]
verus! {
// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (literal, match, and stored output).
// Internal permission view that selects external input or existing output as the copy source.
pub open spec fn copy_source(
    input: Option<&PointsToSlice<u8>>, output: &PointsToSlice<u8>,
) -> Seq<MemContents<u8>> {
    match input {
        Some(permission) => permission.view().contents,
        None => output.view().contents,
    }
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (literal, match, and stored output).
// Internal permission condition that the selected source covers the requested copy range.
pub open spec fn copy_source_range(
    input: Option<&PointsToSlice<u8>>, output: &PointsToSlice<u8>,
    ptr: *mut u8, start: nat, count: nat,
) -> bool {
    match input {
        Some(permission) => permission.matches_range(ptr, start, count),
        None => output.matches_range(ptr, start, count),
    }
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (literal, match, and stored output).
// Internal arithmetic bound for one fixed-width copy chunk. Copy chunk sizes are not RFC
// requirements.
pub open spec fn chunk_fits(capacity: nat, start: nat, step: nat, width: nat) -> bool {
    start + step * width + width <= capacity
}
}

/// # Safety
///
/// The source must permit shared reads of every complete `N`-cell chunk
/// starting before `length`. The destination must permit exclusive writes to
/// `length` cells. The logical source and destination ranges must not overlap.
/// `N` must be nonzero.
#[inline(always)]
#[cfg_attr(verus_keep_ghost, verus_verify)]
#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires N > 0,
        permission@.matches_range(dst as *mut u8, destination@, length as nat),
        copy_source_range(input@, permission@, src as *mut u8, source@, length as nat),
        input@.is_none() ==> source@ + length <= destination@ || destination@ + length <= source@,
        forall|step: nat| step * N < length ==>
            #[trigger] chunk_fits(copy_source(input@, permission@).len(), source@, step, N as nat),
    ensures mut_ref_future(permission@).ptr() == permission@.ptr(),
        mut_ref_future(permission@).len() == permission@.len(),
        forall|i: int| 0 <= i < permission@.len() ==>
            #[trigger] mut_ref_future(permission@).view().contents[i] ==
                if destination@ <= i < destination@ + length {
                    copy_source(input@, permission@)[source@ + i - destination@]
                } else { permission@.view().contents[i] },
))]
pub(super) unsafe fn copy_chunk_unchecked<const N: usize>(
    mut src: *const MaybeUninit<u8>,
    mut dst: *mut MaybeUninit<u8>,
    length: usize,
    #[cfg(verus_keep_ghost)] source: Ghost<nat>,
    #[cfg(verus_keep_ghost)] destination: Ghost<nat>,
    #[cfg(verus_keep_ghost)] input: Tracked<Option<&PointsToSlice<u8>>>,
    #[cfg(verus_keep_ghost)] mut permission: Tracked<&mut PointsToSlice<u8>>,
) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before = permission@.view().contents;
        let ghost original_pointer = permission@.ptr();
        let ghost released = mut_ref_future(permission@);
        let ghost original_source = src;
        let ghost original_destination = dst;
        let ghost source_before = copy_source(input@, permission@);
        let ghost mut step: nat = 0;
    }
    let mut remaining = length;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant N > 0, remaining <= length,
            mut_ref_future(permission@) == released,
            permission@.ptr() == original_pointer,
            permission@.len() == before.len(),
            permission@.matches_range(original_destination as *mut u8, destination@, length as nat),
            copy_source_range(input@, permission@, original_source as *mut u8, source@, length as nat),
            copy_source(input@, permission@).len() == source_before.len(),
            input@.is_some() ==> copy_source(input@, permission@) == source_before,
            input@.is_none() ==> source_before == before,
            input@.is_none() ==> source@ + length <= destination@ || destination@ + length <= source@,
            forall|s: nat| s * N < length ==>
                #[trigger] chunk_fits(source_before.len(), source@, s, N as nat),
            remaining > 0 ==> step * N == length - remaining,
            remaining > 0 ==> src@.provenance == original_source@.provenance,
            remaining > 0 ==> src.addr() == original_source.addr() + length - remaining,
            remaining > 0 ==> dst@.provenance == original_destination@.provenance,
            remaining > 0 ==> dst.addr() == original_destination.addr() + length - remaining,
            forall|i: int| 0 <= i < before.len() ==>
                #[trigger] permission@.view().contents[i] ==
                    if destination@ <= i < destination@ + length - remaining {
                        source_before[source@ + i - destination@]
                    } else { before[i] },
        decreases remaining,
    ))]
    while remaining > 0 {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost done = (length - remaining) as nat;
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(chunk_fits(source_before.len(), source@, step, N as nat));
            assert(copy_source_range(input@, permission@, src as *mut u8, source@ + done, N as nat));
            assert(permission@.matches_range(dst as *mut u8, destination@ + done, remaining as nat));
        }
        let chunk = unsafe {
            load_chunk::<N>(
                src,
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Ghost(source@ + done)),
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Tracked(match input.borrow() {
                    Some(p) => *p,
                    None => permission.borrow(),
                })),
            )
        };
        #[cfg(verus_keep_ghost)]
        proof! {
            assert forall|i: int| 0 <= i < N && i < remaining implies
                #[trigger] chunk@[i].mem_contents() == source_before[source@ + done + i] by {
                if input@.is_none() {
                    assert(permission@.view().contents[source@ + done + i]
                        == before[source@ + done + i]);
                }
            }
        }
        if remaining < N {
            unsafe {
                store_chunk_prefix(
                    dst,
                    chunk,
                    remaining,
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Ghost(destination@ + done)),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Tracked(permission.borrow_mut())),
                )
            };
            remaining = 0;
            continue;
        }
        unsafe {
            store_chunk_prefix(
                dst,
                chunk,
                N,
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Ghost(destination@ + done)),
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Tracked(permission.borrow_mut())),
            )
        };
        remaining -= N;
        if remaining != 0 {
            #[cfg(verus_keep_ghost)]
            proof! {
                broadcast use vstd::layout::group_layout_axioms;
                assert(N as nat * vstd::layout::size_of::<MaybeUninit<u8>>() == N as nat)
                    by (nonlinear_arith)
                    requires vstd::layout::size_of::<MaybeUninit<u8>>() == 1;
                vstd::arithmetic::div_mod::lemma_small_mod(
                    src.addr() as nat + N as nat, usize::MAX as nat + 1);
                vstd::arithmetic::div_mod::lemma_small_mod(
                    dst.addr() as nat + N as nat, usize::MAX as nat + 1);
                assert((step + 1) * N == step * N + N) by (nonlinear_arith);
                step = step + 1;
            }
            src = src.wrapping_add(N);
            dst = dst.wrapping_add(N);
        }
    }
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub struct Writer<'a> {
    pub(super) buf: WeakSliceMut<'a, MaybeUninit<u8>>,
    pub(super) filled: usize,
    #[cfg(verus_keep_ghost)]
    permission: Tracked<SlicePermission<'a>>,
}

#[cfg(verus_keep_ghost)]
verus! {
impl<'a> Writer<'a> {
    // RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (literal, match, and stored
    // output).
    // Internal output permission, capacity, and initialized-prefix invariant.
    pub closed spec fn valid(&self) -> bool {
        self.permission@.valid()
            && self.permission@.current().matches_range(self.buf.pointer() as *mut u8, 0, self.buf.length() as nat)
            && self.permission@.current().len() == self.buf.length()
            && self.filled <= self.buf.length()
            && self.permission@.current().initialized(0, self.filled as nat)
    }

    // RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (literal, match, and stored
    // output).
    // Models the initialized output bytes produced so far.
    pub closed spec fn bytes(&self) -> Seq<u8> {
        self.permission@.current().values(0, self.filled as nat)
    }

    // RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (literal, match, and stored
    // output).
    // Internal permission view of all output memory cells.
    pub closed spec fn contents(&self) -> Seq<MemContents<u8>> {
        self.permission@.current().view().contents
    }

    // RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (literal, match, and stored
    // output).
    // Internal capacity of the output buffer.
    pub closed spec fn capacity_spec(&self) -> usize { self.buf.length() }

    // RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (literal, match, and stored
    // output).
    // Internal number of produced output bytes.
    pub closed spec fn filled_spec(&self) -> usize { self.filled }

    // RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (literal, match, and stored
    // output).
    // Internal model of the output-buffer address.
    pub closed spec fn pointer_spec(&self) -> *mut u8 { self.buf.pointer() as *mut u8 }

    // RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (literal, match, and stored
    // output).
    // Internal condition that output borrowing ended and the remaining permission covers no
    // storage.
    pub closed spec fn retired(&self) -> bool {
        !self.permission@.borrowed() && self.permission@.current().len() == 0
    }

    pub proof fn storage_len(&self)
        requires self.valid(),
        ensures self.contents().len() == self.capacity_spec(),
            self.filled_spec() <= self.capacity_spec(),
            self.bytes().len() == self.filled_spec(),
    {}

    pub proof fn initialized_frame(&self)
        requires self.valid(),
        ensures
            forall|i: int| 0 <= i < self.filled_spec()
                ==> #[trigger] self.contents()[i].is_init(),
            self.bytes() == Seq::new(self.filled_spec() as nat,
                |i: int| self.contents()[i].value()),
    {}

    #[verifier::prophetic]
    // RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (literal, match, and stored
    // output).
    // Internal output permission state returned to the caller.
    pub closed spec fn released(&self) -> SliceData<u8> {
        self.permission@.released()
    }

    pub proof fn release_frame(&self)
        requires self.valid(),
        ensures has_resolved(*self) ==> self.released().contents.len() == self.capacity_spec(),
            has_resolved(*self) ==> self.released().ptr == self.pointer_spec(),
            has_resolved(*self) ==> self.released().contents == self.contents(),
            has_resolved(*self) ==> (forall|i: int| 0 <= i < self.filled_spec()
                ==> #[trigger] self.released().contents[i].is_init()),
            has_resolved(*self) ==> Seq::new(self.filled_spec() as nat,
                |i: int| self.released().contents[i].value()) == self.bytes(),
    {
        self.permission@.release_frame();
        assert(has_resolved(*self) ==> has_resolved(self.permission@));
    }
}
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl<'a> Writer<'a> {
    /// # Safety
    ///
    /// The returned writer retains only raw metadata. Its storage must not be
    /// accessed unless the writer is replaced with a new live writer first.
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(),
        ensures result.retired(),
            result.pointer_spec() == self.pointer_spec(),
            result.capacity_spec() == self.capacity_spec(),
            result.filled_spec() == self.filled_spec(),
            self.released().ptr == self.pointer_spec(),
            self.released().contents == self.contents(),
            result.capacity_spec() > 0 ==> !result.valid(),
    ))]
    #[cfg_attr(not(any(test, verus_keep_ghost)), expect(dead_code))]
    pub unsafe fn retire<'b>(self) -> Writer<'b> {
        let (ptr, capacity) = self.buf.into_raw_parts();
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let tracked empty = crate::weak_slice::empty_permission(ptr as *mut u8);
        }
        #[cfg(verus_keep_ghost)]
        proof! { self.permission.get().release(); }
        Writer {
            buf: unsafe { WeakSliceMut::from_raw_parts_mut(ptr, capacity) },
            filled: self.filled,
            #[cfg(verus_keep_ghost)]
            permission: verus_exec_expr!(Tracked(SlicePermission::Empty(empty))),
        }
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).valid(),
        ensures result == *old(self), result.valid(),
            final(self).valid(), final(self).capacity_spec() == 0,
            final(self).filled_spec() == 0,
            final(self).contents() == Seq::<MemContents<u8>>::empty(),
    ))]
    pub fn take(&mut self) -> Self {
        let mut writer = Self::new(&mut []);
        core::mem::swap(self, &mut writer);
        writer
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(), old(self).capacity_spec() == 0, writer.valid(),
        ensures *final(self) == writer,
            old(self).released().ptr == old(self).pointer_spec(),
            old(self).released().contents == Seq::<MemContents<u8>>::empty(),
    ))]
    pub fn restore(&mut self, writer: Self) {
        #[cfg(verus_keep_ghost)]
        proof! { self.release_frame(); }
        *self = writer;
    }

    /// Creates a new `Writer` from a fully initialized buffer.
    #[inline]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires buf.len() == 0,
        ensures result.valid(), result.capacity_spec() == 0, result.filled_spec() == 0,
            result.bytes() == Seq::<u8>::empty(),
            result.contents() == Seq::<MemContents<u8>>::empty(),
            result.pointer_spec().addr() != 0,
            final(buf)@ == old(buf)@,
    ))]
    pub fn new(buf: &'a mut [u8]) -> Writer<'a> {
        let ptr = buf.as_mut_ptr();
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let tracked permission = crate::weak_slice::empty_permission(ptr);
        }
        // SAFETY: The input slice supplies an exclusive, initialized, non-null,
        // aligned range for 'a. Its byte extent cannot wrap the address space.
        Writer {
            buf: unsafe {
                WeakSliceMut::from_raw_parts_mut(ptr as *mut MaybeUninit<u8>, buf.len())
            },
            filled: 0,
            #[cfg(verus_keep_ghost)]
            permission: verus_exec_expr!(Tracked(SlicePermission::Empty(permission))),
        }
    }

    /// Creates a writer with no initialized output prefix.
    ///
    /// # Safety
    ///
    /// The caller must exclusively own the live writable range for lifetime `'a`.
    #[inline]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires permission@.matches_range(ptr, 0, len as nat), permission@.len() == len,
        ensures result.valid(), result.filled_spec() == 0, result.capacity_spec() == len,
            result.pointer_spec() == ptr,
            result.bytes() == Seq::<u8>::empty(),
            result.released() == mut_ref_future(permission@)@,
            result.contents() == permission@.view().contents,
    ))]
    pub unsafe fn new_uninit(
        ptr: *mut u8,
        len: usize,
        #[cfg(verus_keep_ghost)] permission: Tracked<&'a mut PointsToSlice<u8>>,
    ) -> Writer<'a> {
        let buf = unsafe { WeakSliceMut::from_raw_parts_mut(ptr as *mut MaybeUninit<u8>, len) };
        Writer {
            buf,
            filled: 0,
            #[cfg(verus_keep_ghost)]
            permission: verus_exec_expr!(Tracked(SlicePermission::Borrowed(permission.get()))),
        }
    }

    /// # Safety
    ///
    /// The caller must exclusively own the live writable range for lifetime `'a`,
    /// with `len <= capacity` and the first `len` bytes initialized.
    #[inline]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires permission@.matches_range(ptr, 0, capacity as nat),
            permission@.len() == capacity, permission@.initialized(0, len as nat),
        ensures result.valid(), result.filled_spec() == len, result.capacity_spec() == capacity,
            result.pointer_spec() == ptr,
            result.bytes() == permission@.values(0, len as nat),
            result.released() == mut_ref_future(permission@)@,
            result.contents() == permission@.view().contents,
    ))]
    pub unsafe fn new_uninit_raw(
        ptr: *mut u8,
        len: usize,
        capacity: usize,
        #[cfg(verus_keep_ghost)] permission: Tracked<&'a mut PointsToSlice<u8>>,
    ) -> Writer<'a> {
        let buf =
            unsafe { WeakSliceMut::from_raw_parts_mut(ptr as *mut MaybeUninit<u8>, capacity) };
        Writer {
            buf,
            filled: len,
            #[cfg(verus_keep_ghost)]
            permission: verus_exec_expr!(Tracked(SlicePermission::Borrowed(permission.get()))),
        }
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == self.capacity_spec(),
    ))]
    /// Returns the total capacity of the buffer.
    pub fn capacity(&self) -> usize {
        self.buf.len()
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == self.filled_spec(),
    ))]
    /// Returns the length of the filled part of the buffer.
    pub fn len(&self) -> usize {
        self.filled
    }

    /// Pointer to where the next byte will be written.
    #[inline]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).valid(),
        ensures result@.provenance == old(self).pointer_spec()@.provenance,
            result.addr() == old(self).pointer_spec().addr() + old(self).filled_spec(),
            *final(self) == *old(self),
    ))]
    pub fn next_out(&mut self) -> *mut MaybeUninit<u8> {
        let ptr = self.buf.as_mut_ptr();
        #[cfg(verus_keep_ghost)]
        proof! {
            broadcast use vstd::layout::group_layout_axioms;
            assert(self.filled as nat * vstd::layout::size_of::<MaybeUninit<u8>>() == self.filled as nat)
                by (nonlinear_arith)
                requires vstd::layout::size_of::<MaybeUninit<u8>>() == 1;
            vstd::arithmetic::div_mod::lemma_small_mod(
                ptr.addr() as nat + self.filled as nat, usize::MAX as nat + 1);
        }
        ptr.wrapping_add(self.filled)
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.valid(),
        ensures result@ == self.bytes(), result.len() == self.filled_spec(),
    ))]
    /// Borrows the initialized output prefix for the lifetime of this borrow.
    pub fn filled(&self) -> &[u8] {
        // The native primitive and the trusted Verus wrapper perform the same raw borrow.
        unsafe {
            slice_ref(
                self.buf.as_ptr() as *const u8,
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
        requires self.valid(),
        ensures result == self.capacity_spec() - self.filled_spec(),
    ))]
    /// Returns the unused output capacity.
    pub fn remaining(&self) -> usize {
        self.capacity() - self.filled
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result <==> self.filled_spec() == self.capacity_spec(),
    ))]
    pub fn is_full(&self) -> bool {
        self.filled == self.buf.len()
    }

    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(), old(self).filled_spec() < old(self).capacity_spec(),
        ensures final(self).valid(), final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).released() == old(self).released(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).filled_spec() == old(self).filled_spec() + 1,
            final(self).bytes() == old(self).bytes().push(byte),
            final(self).contents().skip(final(self).filled_spec() as int)
                == old(self).contents().skip(final(self).filled_spec() as int),
    ))]
    pub fn push(&mut self, byte: u8) {
        let buffer = unsafe {
            slice_uninit_mut(
                self.buf.as_mut_ptr(),
                self.buf.len(),
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Ghost(0)),
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Tracked(self.permission.borrow_mut().borrow_mut())),
            )
        };
        literal_output::push(buffer, &mut self.filled, byte);
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).valid(),
        ensures final(self).valid(), final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).released() == old(self).released(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            result.0 <= left, result.0 <= input.len(),
            result.0 <= old(self).capacity_spec() - old(self).filled_spec(),
            result.0 as int == if left <= old(self).capacity_spec() - old(self).filled_spec() && left <= input.len() { left as int }
                else if old(self).capacity_spec() - old(self).filled_spec() <= input.len() {
                    old(self).capacity_spec() - old(self).filled_spec()
                } else { input.len() as int },
            result.1 == left - result.0,
            final(self).filled_spec() == old(self).filled_spec() + result.0,
            final(self).bytes() == old(self).bytes() + input@.take(result.0 as int),
            final(self).contents().skip(final(self).filled_spec() as int)
                == old(self).contents().skip(final(self).filled_spec() as int),
    ))]
    pub(crate) fn copy_stored(&mut self, input: &[u8], left: usize) -> (usize, usize) {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost initial_prefix = self.bytes();
            let ghost initial_filled = self.filled;
            let ghost initial_permission = self.permission@;
        }
        let buffer = unsafe {
            slice_uninit_mut(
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
            assert(output::initialized(buffer@, initial_filled as nat));
            assert(output::prefix(buffer@, initial_filled as nat) =~= initial_prefix);
        }
        #[cfg(verus_keep_ghost)]
        proof_decl! { let ghost initial_buffer = buffer@; }
        let result = stored_copy::transfer(buffer, &mut self.filled, input, left);
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(output::initialized(buffer@, self.filled as nat));
            assert forall|i: int| 0 <= i < self.filled implies
                #[trigger] buffer@[i].mem_contents().is_init() by {
                assert(buffer@[i].as_option().is_some());
            }
            assert forall|i: int| 0 <= i < self.filled implies
                #[trigger] buffer@[i].mem_contents().value()
                    == output::prefix(buffer@, self.filled as nat)[i] by {}
            assert forall|i: int| self.filled <= i < buffer.len() implies
                #[trigger] buffer@[i].mem_contents() == initial_buffer[i].mem_contents() by {
                assert(buffer@.skip(self.filled as int)[i - self.filled]
                    == initial_buffer.skip(self.filled as int)[i - self.filled]);
            }
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            if !initial_permission.borrowed() {
                assert(self.permission@.current()@.contents =~= initial_permission.current()@.contents);
                assert(self.permission@.current()@ == initial_permission.current()@);
            }
        }
        result
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(), window.valid(),
            range.start <= range.end <= window.have_spec(),
            range.start < range.end ==> range.end as nat + 32 <= window.capacity_spec(),
            range.end - range.start <= old(self).capacity_spec() - old(self).filled_spec(),
        ensures final(self).valid(),
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).released() == old(self).released(),
            final(self).filled_spec() == old(self).filled_spec() + range.end - range.start,
            final(self).bytes() == old(self).bytes()
                + window.prefix_bytes().subrange(range.start as int, range.end as int),
            final(self).contents().skip(final(self).filled_spec() as int)
                == old(self).contents().skip(final(self).filled_spec() as int),
    ))]
    pub fn extend_from_window(&mut self, window: &Window, range: Range<usize>) {
        self.extend_from_window_with_features::<{ CpuFeatures::NONE }>(window, range)
    }

    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(), window.valid(),
            range.start <= range.end <= window.have_spec(),
            range.start < range.end ==> range.end as nat + 32 <= window.capacity_spec(),
            range.end - range.start <= old(self).capacity_spec() - old(self).filled_spec(),
        ensures final(self).valid(),
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).released() == old(self).released(),
            final(self).filled_spec() == old(self).filled_spec() + range.end - range.start,
            final(self).bytes() == old(self).bytes()
                + window.prefix_bytes().subrange(range.start as int, range.end as int),
            final(self).contents().skip(final(self).filled_spec() as int)
                == old(self).contents().skip(final(self).filled_spec() as int),
    ))]
    pub fn extend_from_window_with_features<const FEATURES: usize>(
        &mut self,
        window: &Window,
        range: Range<usize>,
    ) {
        match FEATURES {
            #[cfg(target_arch = "x86_64")]
            CpuFeatures::AVX2 => self.extend_from_window_help::<32>(window, range),
            _ => self.extend_from_window_runtime_dispatch(window, range),
        }
    }

    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(), window.valid(),
            range.start <= range.end <= window.have_spec(),
            range.start < range.end ==> range.end as nat + 32 <= window.capacity_spec(),
            range.end - range.start <= old(self).capacity_spec() - old(self).filled_spec(),
        ensures final(self).valid(),
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).released() == old(self).released(),
            final(self).filled_spec() == old(self).filled_spec() + range.end - range.start,
            final(self).bytes() == old(self).bytes()
                + window.prefix_bytes().subrange(range.start as int, range.end as int),
            final(self).contents().skip(final(self).filled_spec() as int)
                == old(self).contents().skip(final(self).filled_spec() as int),
    ))]
    #[cfg_attr(not(target_arch = "x86_64"), inline(always))]
    fn extend_from_window_runtime_dispatch(&mut self, window: &Window, range: Range<usize>) {
        // NOTE: the dynamic check for avx512 makes avx2 slower. Measure this carefully before re-enabling
        //
        //        #[cfg(target_arch = "x86_64")]
        //        if crate::cpu_features::is_enabled_avx512() {
        //            return self.extend_from_window_help::<64>(window, range);
        //        }

        #[cfg(target_arch = "x86_64")]
        if crate::cpu_features::is_enabled_avx2_and_bmi2() {
            return self.extend_from_window_help::<32>(window, range);
        }

        #[cfg(target_arch = "x86_64")]
        if crate::cpu_features::is_enabled_sse() {
            return self.extend_from_window_help::<16>(window, range);
        }

        #[cfg(target_arch = "aarch64")]
        if crate::cpu_features::is_enabled_neon() {
            return self.extend_from_window_help::<16>(window, range);
        }

        #[cfg(all(target_arch = "loongarch64", feature = "lsx"))]
        if crate::cpu_features::is_enabled_lsx() {
            return self.extend_from_window_help::<16>(window, range);
        }

        #[cfg(all(target_arch = "powerpc64", feature = "altivec"))]
        if crate::cpu_features::is_enabled_altivec() {
            return self.extend_from_window_help::<16>(window, range);
        }

        #[cfg(target_arch = "wasm32")]
        if crate::cpu_features::is_enabled_simd128() {
            return self.extend_from_window_help::<16>(window, range);
        }

        self.extend_from_window_help::<8>(window, range)
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(), window.valid(), 0 < N <= 64,
            range.start <= range.end <= window.have_spec(),
            range.start < range.end ==> range.end as nat + N <= window.capacity_spec(),
            range.end - range.start <= old(self).capacity_spec() - old(self).filled_spec(),
        ensures final(self).valid(),
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).released() == old(self).released(),
            final(self).filled_spec() == old(self).filled_spec() + range.end - range.start,
            final(self).bytes() == old(self).bytes()
                + window.prefix_bytes().subrange(range.start as int, range.end as int),
            final(self).contents().skip(final(self).filled_spec() as int)
                == old(self).contents().skip(final(self).filled_spec() as int),
    ))]
    pub(super) fn extend_from_window_help<const N: usize>(
        &mut self,
        window: &Window,
        range: Range<usize>,
    ) {
        #[cfg(verus_keep_ghost)]
        let input = window.borrow_storage();
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost before = self.contents();
            let ghost prefix = self.bytes();
            let ghost current = self.filled;
        }
        let len = range.end - range.start;
        #[cfg(verus_keep_ghost)]
        proof! {
            broadcast use vstd::layout::group_layout_axioms;
            assert(window.capacity_spec() <= isize::MAX);
        }
        if self.remaining() >= len + N {
            let ptr = window.as_ptr();
            #[cfg(verus_keep_ghost)]
            proof! {
                broadcast use vstd::layout::group_layout_axioms;
                vstd::arithmetic::div_mod::lemma_small_mod(
                    ptr.addr() as nat + range.start as nat, usize::MAX as nat + 1);
                assert forall|step: nat| step * N < len implies
                    #[trigger] chunk_fits(input@.len(), range.start as nat, step, N as nat) by {}
            }
            let source = ptr.wrapping_add(range.start) as *const MaybeUninit<u8>;
            let destination = self.next_out();
            unsafe {
                copy_chunk_unchecked::<N>(
                    source,
                    destination,
                    len,
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Ghost(range.start as nat)),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Ghost(current as nat)),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Tracked(Some(*input.borrow()))),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Tracked(self.permission.borrow_mut().borrow_mut())),
                );
            }
            self.filled += len;
            #[cfg(verus_keep_ghost)]
            proof! {
                assert forall|i: int| 0 <= i < self.filled implies
                    #[trigger] self.contents()[i].is_init() by {
                    if i >= current {
                        assert(input@.view().contents[range.start + i - current].is_init());
                    }
                }
                assert(self.valid());
                assert(self.bytes() =~=
                    prefix + window.prefix_bytes().subrange(range.start as int, range.end as int));
                assert(self.contents().skip(self.filled as int) =~= before.skip(self.filled as int));
            }
        } else {
            self.extend_from_window_unpadded(window, range);
        }
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(), window.valid(),
            range.start <= range.end <= window.have_spec(),
            range.end - range.start <= old(self).capacity_spec() - old(self).filled_spec(),
        ensures final(self).valid(),
            final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).released() == old(self).released(),
            final(self).filled_spec() == old(self).filled_spec() + range.end - range.start,
            final(self).bytes() == old(self).bytes()
                + window.prefix_bytes().subrange(range.start as int, range.end as int),
            final(self).contents().skip(final(self).filled_spec() as int)
                == old(self).contents().skip(final(self).filled_spec() as int),
    ))]
    pub(super) fn extend_from_window_unpadded(&mut self, window: &Window, range: Range<usize>) {
        let bytes = &window.as_slice()[range];
        assert!(bytes.len() <= self.remaining());
        self.copy_stored(bytes, bytes.len());
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(),
            0 < offset_from_end <= old(self).filled_spec(),
            length <= old(self).capacity_spec() - old(self).filled_spec(),
        ensures final(self).valid(), final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).released() == old(self).released(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).filled_spec() == old(self).filled_spec() + length,
            final(self).bytes() == old(self).bytes()
                + matches::repeated(old(self).bytes(), offset_from_end as nat, length as nat),
            final(self).contents().skip(final(self).filled_spec() as int)
                == old(self).contents().skip(final(self).filled_spec() as int),
    ))]
    pub fn copy_match(&mut self, offset_from_end: usize, length: usize) {
        self.copy_match_with_features::<{ CpuFeatures::NONE }>(offset_from_end, length)
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(),
            0 < offset_from_end <= old(self).filled_spec(),
            length <= old(self).capacity_spec() - old(self).filled_spec(),
        ensures final(self).valid(), final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).released() == old(self).released(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).filled_spec() == old(self).filled_spec() + length,
            final(self).bytes() == old(self).bytes()
                + matches::repeated(old(self).bytes(), offset_from_end as nat, length as nat),
            final(self).contents().skip(final(self).filled_spec() as int)
                == old(self).contents().skip(final(self).filled_spec() as int),
    ))]
    pub fn copy_match_with_features<const FEATURES: usize>(
        &mut self,
        offset_from_end: usize,
        length: usize,
    ) {
        match FEATURES {
            #[cfg(target_arch = "x86_64")]
            CpuFeatures::AVX2 => self.copy_match_help::<32>(offset_from_end, length),
            _ => self.copy_match_runtime_dispatch(offset_from_end, length),
        }
    }

    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(),
            0 < offset_from_end <= old(self).filled_spec(),
            length <= old(self).capacity_spec() - old(self).filled_spec(),
        ensures final(self).valid(), final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).released() == old(self).released(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).filled_spec() == old(self).filled_spec() + length,
            final(self).bytes() == old(self).bytes()
                + matches::repeated(old(self).bytes(), offset_from_end as nat, length as nat),
            final(self).contents().skip(final(self).filled_spec() as int)
                == old(self).contents().skip(final(self).filled_spec() as int),
    ))]
    #[cfg_attr(not(target_arch = "x86_64"), inline(always))]
    fn copy_match_runtime_dispatch(&mut self, offset_from_end: usize, length: usize) {
        // NOTE: the dynamic check for avx512 makes avx2 slower. Measure this carefully before re-enabling
        //
        //        #[cfg(target_arch = "x86_64")]
        //        if crate::cpu_features::is_enabled_avx512() {
        //            return self.copy_match_help::<core::arch::x86_64::__m512i>(offset_from_end, length);
        //        }

        #[cfg(target_arch = "x86_64")]
        if crate::cpu_features::is_enabled_avx2_and_bmi2() {
            return self.copy_match_help::<32>(offset_from_end, length);
        }

        #[cfg(target_arch = "x86_64")]
        if crate::cpu_features::is_enabled_sse() {
            return self.copy_match_help::<16>(offset_from_end, length);
        }

        #[cfg(target_arch = "aarch64")]
        if crate::cpu_features::is_enabled_neon() {
            return self.copy_match_help::<16>(offset_from_end, length);
        }

        #[cfg(all(target_arch = "loongarch64", feature = "lsx"))]
        if crate::cpu_features::is_enabled_lsx() {
            return self.copy_match_help::<16>(offset_from_end, length);
        }

        #[cfg(all(target_arch = "powerpc64", feature = "altivec"))]
        if crate::cpu_features::is_enabled_altivec() {
            return self.copy_match_help::<16>(offset_from_end, length);
        }

        #[cfg(target_arch = "wasm32")]
        if crate::cpu_features::is_enabled_simd128() {
            return self.copy_match_help::<16>(offset_from_end, length);
        }

        self.copy_match_help::<8>(offset_from_end, length)
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(), 0 < N <= 64,
            0 < offset_from_end <= old(self).filled_spec(),
            length <= old(self).capacity_spec() - old(self).filled_spec(),
        ensures final(self).valid(), final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).released() == old(self).released(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).filled_spec() == old(self).filled_spec() + length,
            final(self).bytes() == old(self).bytes()
                + matches::repeated(old(self).bytes(), offset_from_end as nat, length as nat),
            final(self).contents().skip(final(self).filled_spec() as int)
                == old(self).contents().skip(final(self).filled_spec() as int),
    ))]
    pub(super) fn copy_match_help<const N: usize>(
        &mut self,
        offset_from_end: usize,
        length: usize,
    ) {
        if length > offset_from_end {
            self.copy_match_back(offset_from_end, length);
        } else {
            self.copy_match_nonoverlapping::<N>(offset_from_end, length);
        }
    }

    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(), 0 < N <= 64,
            0 < offset_from_end <= old(self).filled_spec(),
            length <= offset_from_end,
            length <= old(self).capacity_spec() - old(self).filled_spec(),
        ensures final(self).valid(), final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).released() == old(self).released(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).filled_spec() == old(self).filled_spec() + length,
            final(self).bytes() == old(self).bytes()
                + matches::repeated(old(self).bytes(), offset_from_end as nat, length as nat),
            final(self).contents().skip(final(self).filled_spec() as int)
                == old(self).contents().skip(final(self).filled_spec() as int),
    ))]
    fn copy_match_nonoverlapping<const N: usize>(&mut self, offset_from_end: usize, length: usize) {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost before = self.contents();
            let ghost prefix = self.bytes();
        }
        let current = self.filled;
        let capacity = self.capacity();
        let start = current.checked_sub(offset_from_end).expect("in bounds");
        #[cfg(verus_keep_ghost)]
        proof! {
            broadcast use vstd::layout::group_layout_axioms;
            assert(capacity <= isize::MAX);
        }
        if current + length + N < capacity {
            let ptr = self.buf.as_mut_ptr();
            #[cfg(verus_keep_ghost)]
            proof! {
                broadcast use vstd::layout::group_layout_axioms;
                assert(vstd::layout::size_of::<MaybeUninit<u8>>() == 1);
                assert(start as nat * vstd::layout::size_of::<MaybeUninit<u8>>() == start as nat)
                    by (nonlinear_arith)
                    requires vstd::layout::size_of::<MaybeUninit<u8>>() == 1;
                assert(current as nat * vstd::layout::size_of::<MaybeUninit<u8>>() == current as nat)
                    by (nonlinear_arith)
                    requires vstd::layout::size_of::<MaybeUninit<u8>>() == 1;
                vstd::arithmetic::div_mod::lemma_small_mod(
                    ptr.addr() as nat + start as nat, usize::MAX as nat + 1);
                vstd::arithmetic::div_mod::lemma_small_mod(
                    ptr.addr() as nat + current as nat, usize::MAX as nat + 1);
                assert forall|step: nat| step * N < length implies
                    #[trigger] chunk_fits(before.len(), start as nat, step, N as nat) by {}
            }
            let source = ptr.wrapping_add(start) as *const MaybeUninit<u8>;
            let destination = ptr.wrapping_add(current);
            #[cfg(verus_keep_ghost)]
            proof! {
                assert(source.addr() == ptr.addr() + start);
                assert(destination.addr() == ptr.addr() + current);
                assert(self.permission@.current().matches_range(source as *mut u8, start as nat, length as nat));
                assert(self.permission@.current().matches_range(destination as *mut u8, current as nat, length as nat));
            }
            // The owned range includes every padded read; the logical ranges are disjoint.
            unsafe {
                copy_chunk_unchecked::<N>(
                    source,
                    destination,
                    length,
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Ghost(start as nat)),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Ghost(current as nat)),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Tracked(None)),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Tracked(self.permission.borrow_mut().borrow_mut())),
                );
            }
        } else {
            let buf = unsafe {
                slice_uninit_mut(
                    self.buf.as_mut_ptr(),
                    capacity,
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Ghost(0)),
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Tracked(self.permission.borrow_mut().borrow_mut())),
                )
            };
            match_nonoverlap::copy_nonoverlapping(buf, start, current, length);
            #[cfg(verus_keep_ghost)]
            proof! {
                assert forall|i: int| 0 <= i < capacity implies
                    #[trigger] buf@[i].mem_contents() ==
                        if current <= i < current + length {
                            before[start + i - current]
                        } else { before[i] } by {
                    if current <= i < current + length {
                        vstd::arithmetic::div_mod::lemma_small_mod(
                            (i - current) as nat, offset_from_end as nat);
                    }
                }
            }
        }
        self.filled += length;
        #[cfg(verus_keep_ghost)]
        proof! {
            assert forall|i: int| 0 <= i < self.filled implies
                #[trigger] self.contents()[i].is_init() by {
                if i >= current {
                    assert(before[start + i - current].is_init());
                }
            }
            assert(self.valid());
            assert forall|i: int| 0 <= i < self.filled implies
                #[trigger] self.bytes()[i] ==
                    (prefix + matches::repeated(prefix, offset_from_end as nat, length as nat))[i] by {
                if i >= current {
                    vstd::arithmetic::div_mod::lemma_small_mod(
                        (i - current) as nat, offset_from_end as nat);
                }
            }
            assert(self.bytes() =~=
                prefix + matches::repeated(prefix, offset_from_end as nat, length as nat));
            assert(self.contents().skip(self.filled as int) =~= before.skip(self.filled as int));
        }
    }

    /// Unpadded match copy used by `inflateBack` and overlapping ordinary matches.
    #[inline(always)]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).valid(),
            0 < offset_from_end <= old(self).filled_spec(),
            length <= old(self).capacity_spec() - old(self).filled_spec(),
        ensures final(self).valid(), final(self).capacity_spec() == old(self).capacity_spec(),
            final(self).released() == old(self).released(),
            final(self).pointer_spec() == old(self).pointer_spec(),
            final(self).filled_spec() == old(self).filled_spec() + length,
            final(self).bytes() == old(self).bytes()
                + matches::repeated(old(self).bytes(), offset_from_end as nat, length as nat),
            final(self).contents().skip(final(self).filled_spec() as int)
                == old(self).contents().skip(final(self).filled_spec() as int),
    ))]
    pub fn copy_match_back(&mut self, offset_from_end: usize, length: usize) {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost initial_prefix = self.bytes();
            let ghost initial_filled = self.filled;
        }
        let capacity = self.buf.len();
        let len = match_append::extent(self.filled, length, capacity, 0);
        let buf = unsafe {
            slice_uninit_mut(
                self.buf.as_mut_ptr(),
                len,
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Ghost(0)),
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Tracked(self.permission.borrow_mut().borrow_mut())),
            )
        };
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(output::initialized(buf@, initial_filled as nat));
            assert(output::prefix(buf@, initial_filled as nat) =~= initial_prefix);
        }
        match offset_from_end {
            1 => match_fill::append(buf, &mut self.filled, length),
            _ => match_append::copy_forward(buf, &mut self.filled, offset_from_end, length),
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            assert forall|i: int| 0 <= i < self.filled implies
                #[trigger] buf@[i].mem_contents().is_init() by {
                assert(buf@[i].as_option().is_some());
            }
            assert forall|i: int| 0 <= i < self.filled implies
                #[trigger] buf@[i].mem_contents().value()
                    == output::prefix(buf@, self.filled as nat)[i] by {}
        }
    }
}
