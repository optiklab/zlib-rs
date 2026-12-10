use super::State;
use crate::allocate::Allocator;
#[cfg(not(verus_keep_ghost))]
use crate::deflate::{output_cursor, raw_input, window_read};
#[cfg(verus_keep_ghost)]
use crate::{output_cursor, raw_input, window_read};
#[cfg(verus_keep_ghost)]
use vstd::{prelude::*, raw_slice::PointsToSlice};

// SAFETY: This struct must have the same layout as [`crate::c_api::z_stream`], so that casts and transmutations
// between the two can work without UB.
#[repr(C)]
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub struct DeflateStreamView<'a, 'storage> {
    pub(crate) next_in: *mut crate::c_api::Bytef,
    pub(crate) avail_in: crate::c_api::uInt,
    pub(crate) total_in: crate::c_api::z_size,
    pub(crate) next_out: *mut crate::c_api::Bytef,
    pub(crate) avail_out: crate::c_api::uInt,
    pub(crate) total_out: crate::c_api::z_size,
    pub(crate) msg: *const core::ffi::c_char,
    pub(crate) state: &'a mut State<'storage>,
    pub(crate) alloc: Allocator<'a>,
    pub(crate) data_type: core::ffi::c_int,
    pub(crate) adler: crate::c_api::z_checksum,
    pub(crate) reserved: crate::c_api::uLong,
}

/// Preserves the existing API's coupled view and storage lifetime.
pub type DeflateStream<'a> = DeflateStreamView<'a, 'a>;

#[derive(Debug, PartialEq, Eq)]
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(super) enum Entry {
    Error(crate::ReturnCode),
    Stored,
    Other,
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl<'a, 'storage> DeflateStreamView<'a, 'storage> {
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures *final(self) == *old(self),
            *final(self).state == *old(self).state,
            mut_ref_future(old(self).state) == mut_ref_future(final(self).state),
            result == if old(self).next_out.addr() == 0
            || (old(self).avail_in != 0 && old(self).next_in.addr() == 0)
            || (old(self).state.status == super::state::Status::Finish && flush != 4) {
            Entry::Error(crate::ReturnCode::StreamError)
        } else if old(self).avail_out == 0 {
            Entry::Error(crate::ReturnCode::BufError)
        } else if old(self).state.wrap == 0 && old(self).state.level == 0
            && old(self).state.lookahead == 0 && old(self).state.bit_writer.bits_valid == 0
            && matches!(old(self).state.status,
                super::state::Status::Init | super::state::Status::Busy | super::state::Status::Finish)
            && (flush == 0 || flush == 4) {
            Entry::Stored
        } else {
            Entry::Other
        },
    ))]
    pub(super) fn classify_entry(&mut self, flush: i8) -> Entry {
        if self.next_out as usize == 0
            || (self.avail_in != 0 && self.next_in as usize == 0)
            || (matches!(self.state.status, super::state::Status::Finish) && flush != 4)
        {
            Entry::Error(crate::ReturnCode::StreamError)
        } else if self.avail_out == 0 {
            Entry::Error(crate::ReturnCode::BufError)
        } else if self.state.wrap == 0
            && self.state.level == 0
            && self.state.lookahead == 0
            && self.state.bit_writer.bits_valid == 0
            && matches!(
                self.state.status,
                super::state::Status::Init
                    | super::state::Status::Busy
                    | super::state::Status::Finish
            )
            && matches!(flush, 0 | 4)
        {
            Entry::Stored
        } else {
            Entry::Other
        }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).state.bit_writer.pending.valid(), old(self).state.sym_buf.valid(),
            -2 <= old(self).state.wrap <= 2,
        ensures result == crate::ReturnCode::Ok,
            final(self).total_in == 0, final(self).total_out == 0,
            final(self).msg == core::ptr::null::<core::ffi::c_char>(),
            final(self).data_type == crate::c_api::Z_UNKNOWN,
            final(self).state.wrap == if old(self).state.wrap < 0 {
                -old(self).state.wrap
            } else { old(self).state.wrap as int },
            final(self).state.status == if final(self).state.wrap == 2 {
                super::state::Status::GZip
            } else { super::state::Status::Init },
            final(self).state.crc_fold == if final(self).state.wrap == 2 {
                *initial_crc
            } else { old(self).state.crc_fold },
            final(self).adler == if final(self).state.wrap == 2 {
                crate::CRC32_INITIAL_VALUE as crate::c_api::z_checksum
            } else { crate::ADLER32_INITIAL_VALUE as crate::c_api::z_checksum },
            final(self).state.last_flush == -2, final(self).state.block_initialized(),
            final(self).state.bit_writer.valid(), final(self).state.bit_writer.bits_valid == 0,
            final(self).state.bit_writer.bit_buffer == 0,
            final(self).state.bit_writer.pending.valid(),
            final(self).state.bit_writer.pending.out_spec() == 0,
            final(self).state.bit_writer.pending.pending_spec() == 0,
            final(self).state.bit_writer.pending.contents() == old(self).state.bit_writer.pending.contents(),
            final(self).state.bit_writer.pending.pointer_spec() == old(self).state.bit_writer.pending.pointer_spec(),
            final(self).state.bit_writer.pending.capacity_spec() == old(self).state.bit_writer.pending.capacity_spec(),
            final(self).state.bit_writer.pending.released() == old(self).state.bit_writer.pending.released(),
            final(self).state.bit_writer.pending.owns_storage() == old(self).state.bit_writer.pending.owns_storage(),
            final(self).state.sym_buf.pointer_spec() == old(self).state.sym_buf.pointer_spec(),
            final(self).state.sym_buf.capacity_spec() == old(self).state.sym_buf.capacity_spec(),
            final(self).state.sym_buf.owns_storage() == old(self).state.sym_buf.owns_storage(),
            final(self).state.sym_buf.released() == old(self).state.sym_buf.released(),
            (State {
                wrap: old(self).state.wrap, status: old(self).state.status,
                crc_fold: old(self).state.crc_fold, last_flush: old(self).state.last_flush,
                ..*final(self).state
            }).same_non_tree_state(old(self).state),
            (Self {
                total_in: old(self).total_in, total_out: old(self).total_out,
                msg: old(self).msg, data_type: old(self).data_type, adler: old(self).adler,
                state: old(self).state, ..*final(self)
            }) == *old(self),
            mut_ref_future(old(self).state) == mut_ref_future(final(self).state),
    ))]
    pub(super) fn reset_keep_with_crc(
        &mut self,
        initial_crc: &crate::crc32::Crc32Fold,
    ) -> crate::ReturnCode {
        self.total_in = 0;
        self.total_out = 0;
        self.msg = core::ptr::null_mut();
        self.data_type = crate::c_api::Z_UNKNOWN;

        let state = &mut self.state;
        state.bit_writer.pending.reset_keep();

        // Finishing a wrapped stream negates its wrap value.
        if state.wrap < 0 {
            state.wrap = -state.wrap;
        }
        state.status = match state.wrap {
            2 => super::state::Status::GZip,
            _ => super::state::Status::Init,
        };
        self.adler = match state.wrap {
            2 => {
                state.crc_fold = *initial_crc;
                crate::CRC32_INITIAL_VALUE as _
            }
            _ => crate::ADLER32_INITIAL_VALUE as _,
        };
        state.last_flush = -2;
        state.zng_tr_init();
        crate::ReturnCode::Ok
    }

    /// # Safety
    ///
    /// The selected initialized Window/input prefixes and writable output must
    /// be valid and disjoint. No wrapper checksum is updated.
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires
            old(self).state.window.valid(), old(self).state.window.storage_initialized(),
            0 <= old(self).state.block_start <= old(self).state.strstart <= old(self).state.window.capacity_spec(),
            old(self).state.strstart <= isize::MAX,
            left == old(self).state.strstart as int - old(self).state.block_start,
            length <= left as int + old(self).avail_in,
            length <= old(self).avail_out,
            old(self).total_out as int + length <= core::ffi::c_ulong::MAX,
            destination_start@ <= output@.len(),
            length > 0 ==> output@.matches_range(old(self).next_out, destination_start@, old(self).avail_out as nat),
            length > 0 ==> (
                old(self).state.window.pointer_spec().addr() + old(self).state.window.capacity_spec() <= old(self).next_out.addr()
                || old(self).next_out.addr() + old(self).avail_out <= old(self).state.window.pointer_spec().addr()),
            length > left ==> input@.matches_range(old(self).next_in, source_start@, old(self).avail_in as nat),
            length > left ==> input@.initialized(source_start@, old(self).avail_in as nat),
            length > left ==> (
                old(self).next_in.addr() + old(self).avail_in <= old(self).next_out.addr()
                || old(self).next_out.addr() + old(self).avail_out <= old(self).next_in.addr()),
        ensures
            (Self {
                next_in: old(self).next_in, avail_in: old(self).avail_in, total_in: old(self).total_in,
                next_out: old(self).next_out, avail_out: old(self).avail_out, total_out: old(self).total_out,
                state: old(self).state, ..*final(self)
            }) == *old(self),
            (State { block_start: old(self).state.block_start, ..*final(self).state }) == *old(self).state,
            mut_ref_future(old(self).state) == mut_ref_future(final(self).state),
            result as int == length as int - vstd::math::min(left as int, length as int),
            final(self).state.block_start == old(self).state.block_start + length - result,
            final(self).avail_in as int + result == old(self).avail_in,
            final(self).avail_out as int + length == old(self).avail_out,
            final(self).total_in == (old(self).total_in as int + result) % (core::ffi::c_ulong::MAX as int + 1),
            final(self).total_out == old(self).total_out as int + length,
            final(self).next_in.addr() == (old(self).next_in.addr() as int + result) % (usize::MAX as int + 1),
            final(self).next_out.addr() == (old(self).next_out.addr() as int + length) % (usize::MAX as int + 1),
            final(self).next_in@.provenance == old(self).next_in@.provenance,
            final(self).next_out@.provenance == old(self).next_out@.provenance,
            mut_ref_future(output@).ptr() == output@.ptr(),
            mut_ref_future(output@).len() == output@.len(),
            mut_ref_future(output@).initialized(destination_start@, length as nat),
            mut_ref_future(output@).values(destination_start@, length as nat) ==
                old(self).state.window.values().subrange(
                    old(self).state.block_start as int, old(self).state.block_start + length - result)
                    + if result > 0 { input@.values(source_start@, result as nat) } else { Seq::<u8>::empty() },
            forall|i: int| 0 <= i < output@.len() && !(destination_start@ <= i < destination_start@ + length) ==>
                #[trigger] mut_ref_future(output@).view().contents[i] == output@.view().contents[i],
    ))]
    pub(super) unsafe fn copy_stored_payload(
        &mut self,
        length: usize,
        left: usize,
        #[cfg(verus_keep_ghost)] source_start: Ghost<nat>,
        #[cfg(verus_keep_ghost)] destination_start: Ghost<nat>,
        #[cfg(verus_keep_ghost)] input: Tracked<&PointsToSlice<u8>>,
        #[cfg(verus_keep_ghost)] output: Tracked<&mut PointsToSlice<u8>>,
    ) -> usize {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let tracked destination = output.get();
            let ghost initial = *self;
        }
        #[cfg(verus_keep_ghost)]
        proof! { self.state.window.storage_values(); }
        let from_window = Ord::min(left, length);
        #[cfg(verus_keep_ghost)]
        proof! {
            vstd::arithmetic::div_mod::lemma_small_mod(
                initial.next_out.addr() as nat + from_window as nat, usize::MAX as nat + 1);
            vstd::arithmetic::div_mod::lemma_small_mod(
                initial.total_out as nat + from_window as nat, core::ffi::c_ulong::MAX as nat + 1);
        }
        if from_window > 0 {
            unsafe {
                self.copy_stored_window(
                    from_window,
                    #[cfg(verus_keep_ghost)]
                    destination_start,
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Tracked(&mut *destination)),
                )
            };
        }
        let from_input = length - from_window;
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(self.next_out.addr() == initial.next_out.addr() as int + from_window);
            assert(self.total_out == initial.total_out as int + from_window);
            assert(destination.values(destination_start@, from_window as nat)
                =~= initial.state.window.values().subrange(
                    initial.state.block_start as int, initial.state.block_start + from_window));
            vstd::arithmetic::div_mod::lemma_small_mod(
                initial.next_out.addr() as nat + length as nat, usize::MAX as nat + 1);
            vstd::arithmetic::div_mod::lemma_small_mod(
                initial.total_out as nat + length as nat, core::ffi::c_ulong::MAX as nat + 1);
        }
        if from_input > 0 {
            unsafe {
                self.copy_stored_input(
                    from_input,
                    #[cfg(verus_keep_ghost)]
                    source_start,
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Ghost(destination_start@ + from_window as nat)),
                    #[cfg(verus_keep_ghost)]
                    input,
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Tracked(&mut *destination)),
                )
            };
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            vstd::arithmetic::div_mod::lemma_small_mod(
                initial.next_in.addr() as nat, usize::MAX as nat + 1);
            vstd::arithmetic::div_mod::lemma_small_mod(
                initial.total_in as nat, core::ffi::c_ulong::MAX as nat + 1);
            assert(destination.values(destination_start@, length as nat)
                =~= initial.state.window.values().subrange(
                    initial.state.block_start as int, initial.state.block_start + from_window)
                    + if from_input > 0 { input@.values(source_start@, from_input as nat) } else { Seq::<u8>::empty() });
        }
        from_input
    }

    /// # Safety
    ///
    /// Available output must be writable and disjoint from pending storage.
    /// It must cover the stored header, including any buffered bits.
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires
            old(self).state.bit_writer.valid(),
            old(self).state.bit_writer.bits_valid == 0,
            old(self).state.bit_writer.pending.pending_spec() == 0,
            old(self).state.bit_writer.pending.out_spec() as int + 5
                <= old(self).state.bit_writer.pending.capacity_spec(),
            old(self).avail_out >= 5,
            old(self).total_out <= core::ffi::c_ulong::MAX - 5,
            destination_start@ <= output@.len(),
            output@.matches_range(old(self).next_out, destination_start@, old(self).avail_out as nat),
        ensures
            final(self).same_non_output_fields(old(self)),
            final(self).state.same_non_writer_state(&old(self).state),
            final(self).state.bit_writer.valid(),
            final(self).state.bit_writer.bits_valid == 0,
            final(self).state.bit_writer.pending.pending_spec() == 0,
            final(self).state.bit_writer.pending.out_spec() == 0,
            final(self).state.bit_writer.pending.pointer_spec() == old(self).state.bit_writer.pending.pointer_spec(),
            final(self).state.bit_writer.pending.capacity_spec() == old(self).state.bit_writer.pending.capacity_spec(),
            final(self).state.bit_writer.pending.owns_storage() == old(self).state.bit_writer.pending.owns_storage(),
            final(self).state.bit_writer.pending.released() == old(self).state.bit_writer.pending.released(),
            final(self).total_out == old(self).total_out as int + 5,
            final(self).avail_out == old(self).avail_out as int - 5,
            final(self).next_out.addr() == (old(self).next_out.addr() as int + 5) % (usize::MAX as int + 1),
            final(self).next_out@.provenance == old(self).next_out@.provenance,
            mut_ref_future(output@).ptr() == output@.ptr(),
            mut_ref_future(output@).len() == output@.len(),
            mut_ref_future(output@).initialized(destination_start@, 5),
            exists|wire: Seq<u8>| #[trigger] crate::stored_block_specs::direct_header(
                    wire, Seq::<bool>::empty(), last, length as nat)
                && wire.len() == 5
                && crate::bit_specs::input_bits(mut_ref_future(output@).values(destination_start@, 5))
                    == crate::bit_specs::input_bits(wire),
            forall|i: int| 0 <= i < output@.len() && !(destination_start@ <= i < destination_start@ + 5) ==>
                #[trigger] mut_ref_future(output@).view().contents[i] == output@.view().contents[i],
    ))]
    pub(super) unsafe fn emit_stored_header(
        &mut self,
        length: u16,
        last: bool,
        #[cfg(verus_keep_ghost)] destination_start: Ghost<nat>,
        #[cfg(verus_keep_ghost)] output: Tracked<&mut PointsToSlice<u8>>,
    ) {
        #[cfg(verus_keep_ghost)]
        proof! {
            self.state.bit_writer.pending.release_frame();
            assert(self.state.bit_writer.pending.bytes() =~= Seq::<u8>::empty());
            assert(crate::bit_specs::buffered_bits(
                self.state.bit_writer.bit_buffer, self.state.bit_writer.bits_valid) =~= Seq::<bool>::empty());
        }
        self.state.emit_stored_direct_header(length, last);
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost wire = choose|wire: Seq<u8>|
                #[trigger] crate::stored_block_specs::direct_header(
                    wire, Seq::<bool>::empty(), last, length as nat)
                    && self.state.bit_writer.pending.bytes() == Seq::<u8>::empty() + wire;
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            self.state.bit_writer.pending.release_frame();
            assert(wire.len() == 5);
            assert(self.state.bit_writer.stream_bits() =~= crate::bit_specs::input_bits(wire));
        }
        unsafe {
            self.flush_to_raw_output(
                #[cfg(verus_keep_ghost)]
                destination_start,
                #[cfg(verus_keep_ghost)]
                output,
            )
        };
        #[cfg(verus_keep_ghost)]
        proof! {
            self.state.bit_writer.pending.release_frame();
            assert(self.state.bit_writer.pending.bytes() =~= Seq::<u8>::empty());
            assert(self.state.bit_writer.stream_bits() =~= Seq::<bool>::empty());
        }
    }

    /// Buffers raw stored input, sliding retained history when needed.
    ///
    /// # Safety
    ///
    /// Available input must remain initialized and readable, disjoint from the
    /// fully initialized writable Window allocation.
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires
            old(self).state.window.valid(), old(self).state.window.storage_initialized(),
            512 <= old(self).state.w_size <= 32768,
            old(self).state.window_size == 2 * old(self).state.w_size,
            old(self).state.window.capacity_spec() == old(self).state.window_size,
            0 <= old(self).state.block_start <= old(self).state.strstart <= old(self).state.window_size,
            old(self).state.insert <= old(self).state.w_size,
            old(self).state.insert <= old(self).state.strstart,
            old(self).avail_in > 0 ==> input@.matches_range(
                old(self).next_in, source_start@, old(self).avail_in as nat),
            old(self).avail_in > 0 ==> input@.initialized(source_start@, old(self).avail_in as nat),
            old(self).avail_in > 0 ==> (
                old(self).next_in.addr() + old(self).avail_in <= old(self).state.window.pointer_spec().addr()
                || old(self).state.window.pointer_spec().addr() + old(self).state.window.capacity_spec()
                    <= old(self).next_in.addr()),
        ensures
            final(self).same_non_input_fields(old(self)),
            final(self).state.same_non_history_state(&old(self).state),
            final(self).state.window.valid(), final(self).state.window.storage_initialized(),
            final(self).state.window.pointer_spec() == old(self).state.window.pointer_spec(),
            final(self).state.window.capacity_spec() == old(self).state.window.capacity_spec(),
            final(self).state.window.owns_storage() == old(self).state.window.owns_storage(),
            final(self).state.window.released() == old(self).state.window.released(),
            0 <= final(self).state.block_start <= final(self).state.strstart <= final(self).state.window_size,
            final(self).state.insert <= final(self).state.w_size,
            final(self).state.insert <= final(self).state.strstart,
            result as int == vstd::math::min(old(self).avail_in as int,
                old(self).state.window_size as int - old(self).state.strstart
                    + if old(self).state.stored_refill_slide(old(self).avail_in) {
                        old(self).state.w_size as int
                    } else { 0int }),
            final(self).state.strstart as int == old(self).state.strstart as int + result
                - if old(self).state.stored_refill_slide(old(self).avail_in) {
                    old(self).state.w_size as int
                } else { 0int },
            final(self).state.block_start == old(self).state.block_start
                - if old(self).state.stored_refill_slide(old(self).avail_in) {
                    old(self).state.w_size as int
                } else { 0int },
            final(self).state.matches ==
                if old(self).state.stored_refill_slide(old(self).avail_in) && old(self).state.matches < 2 {
                    old(self).state.matches + 1
                } else { old(self).state.matches as int },
            final(self).state.insert == vstd::math::min(old(self).state.w_size as int,
                vstd::math::min(old(self).state.insert as int, final(self).state.strstart as int - result) + result),
            final(self).avail_in as int + result == old(self).avail_in,
            final(self).total_in == (old(self).total_in as int + result) % (core::ffi::c_ulong::MAX as int + 1),
            final(self).next_in.addr() == (old(self).next_in.addr() as int + result) % (usize::MAX as int + 1),
            final(self).next_in@.provenance == old(self).next_in@.provenance,
            final(self).state.window.values().subrange(
                final(self).state.block_start as int, final(self).state.strstart as int)
                == old(self).state.window.values().subrange(
                    old(self).state.block_start as int, old(self).state.strstart as int)
                    + if result > 0 { input@.values(source_start@, result as nat) } else { Seq::<u8>::empty() },
            forall|i: int| 0 <= i < old(self).state.window.capacity_spec() ==>
                #[trigger] final(self).state.window.values()[i] ==
                    if final(self).state.strstart as int - result <= i < final(self).state.strstart {
                        input@.values(source_start@, result as nat)[i - (final(self).state.strstart as int - result)]
                    } else if old(self).state.stored_refill_slide(old(self).avail_in)
                        && i < final(self).state.strstart as int - result {
                        old(self).state.window.values()[old(self).state.w_size + i]
                    } else { old(self).state.window.values()[i] },
    ))]
    pub(super) unsafe fn buffer_stored_input(
        &mut self,
        #[cfg(verus_keep_ghost)] source_start: Ghost<nat>,
        #[cfg(verus_keep_ghost)] input: Tracked<&PointsToSlice<u8>>,
    ) -> usize {
        #[cfg(verus_keep_ghost)]
        proof! { self.state.window.storage_values(); }
        let count = self.state.prepare_stored_refill(self.avail_in);
        #[cfg(verus_keep_ghost)]
        proof! { self.state.window.storage_values(); }
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost prepared = self.state.window;
            let ghost queued = self.state.window.values().subrange(
                self.state.block_start as int, self.state.strstart as int);
            let ghost start = self.state.strstart;
        }
        if count > 0 {
            unsafe {
                self.refill_stored_input(
                    count,
                    #[cfg(verus_keep_ghost)]
                    source_start,
                    #[cfg(verus_keep_ghost)]
                    input,
                )
            };
            #[cfg(verus_keep_ghost)]
            proof! {
                self.state.window.storage_values();
                assert forall|i: int| 0 <= i < self.state.window.capacity_spec()
                    && !(start <= i < self.state.strstart) implies
                    #[trigger] self.state.window.values()[i] == prepared.values()[i] by {
                    assert(self.state.window.contents()[i] == prepared.contents()[i]);
                    assert(prepared.contents()[i] == vstd::raw_ptr::MemContents::Init(prepared.values()[i]));
                }
                assert(self.state.window.values().subrange(
                    self.state.block_start as int, self.state.strstart as int)
                    =~= queued + input@.values(source_start@, count as nat));
            }
        } else {
            #[cfg(verus_keep_ghost)]
            proof! {
                vstd::arithmetic::div_mod::lemma_small_mod(
                    self.next_in.addr() as nat, usize::MAX as nat + 1);
                vstd::arithmetic::div_mod::lemma_small_mod(
                    self.total_in as nat, core::ffi::c_ulong::MAX as nat + 1);
            }
        }
        count
    }
}

#[cfg(verus_keep_ghost)]
verus! {
impl<'a, 'storage> DeflateStreamView<'a, 'storage> {
    #[verifier::prophetic]
    // RFC mapping: DEFLATE (RFC 1951), section 3.2 (block streams). No RFC API-field or borrowing
    // requirement.
    // Internal frame condition: preserves non-input stream fields and the future state reference.
    pub(super) open spec fn same_non_input_fields(&self, before: &Self) -> bool {
        Self {
            next_in: before.next_in, avail_in: before.avail_in,
            total_in: before.total_in, state: before.state, ..*self
        } == *before && mut_ref_future(self.state) == mut_ref_future(before.state)
    }

    #[verifier::prophetic]
    // RFC mapping: DEFLATE (RFC 1951), section 3.2 (block streams). No RFC API-field or borrowing
    // requirement.
    // Internal frame condition: preserves non-I/O stream fields and the future state reference.
    pub(super) open spec fn same_non_io_fields(&self, before: &Self) -> bool {
        Self {
            next_in: before.next_in, avail_in: before.avail_in,
            total_in: before.total_in,
            next_out: before.next_out, avail_out: before.avail_out,
            total_out: before.total_out, ..*self
        } == *before && mut_ref_future(self.state) == mut_ref_future(before.state)
    }

    #[verifier::prophetic]
    // RFC mapping: DEFLATE (RFC 1951), section 3.2 (block streams). No RFC API-field or borrowing
    // requirement.
    // Internal frame condition: preserves non-output stream fields and the future state reference.
    pub(super) open spec fn same_non_output_fields(&self, before: &Self) -> bool {
        Self {
            next_out: before.next_out, avail_out: before.avail_out,
            total_out: before.total_out, state: before.state, ..*self
        } == *before && mut_ref_future(self.state) == mut_ref_future(before.state)
    }
}
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl<'a, 'storage> DeflateStreamView<'a, 'storage> {
    /// Appends input to stored-block history without a wrapper checksum.
    ///
    /// # Safety
    ///
    /// Input must provide `count` initialized readable bytes disjoint from
    /// the writable Window range at `strstart`.
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires
            old(self).state.window.valid(),
            0 < count <= old(self).avail_in,
            old(self).state.strstart + count <= old(self).state.window.capacity_spec(),
            old(self).state.insert <= old(self).state.w_size,
            input@.matches_range(old(self).next_in, source_start@, count as nat),
            input@.initialized(source_start@, count as nat),
            old(self).next_in.addr() + count
                <= old(self).state.window.pointer_spec().addr() + old(self).state.strstart
                || old(self).state.window.pointer_spec().addr() + old(self).state.strstart + count
                    <= old(self).next_in.addr(),
        ensures
            final(self).same_non_input_fields(old(self)),
            (State {
                window: old(self).state.window, strstart: old(self).state.strstart,
                insert: old(self).state.insert, ..*final(self).state
            }) == *old(self).state,
            final(self).state.strstart == old(self).state.strstart + count,
            final(self).state.insert == old(self).state.insert
                + vstd::math::min(count as int, old(self).state.w_size - old(self).state.insert),
            final(self).state.window.valid(),
            final(self).state.window.pointer_spec() == old(self).state.window.pointer_spec(),
            final(self).state.window.capacity_spec() == old(self).state.window.capacity_spec(),
            final(self).state.window.owns_storage() == old(self).state.window.owns_storage(),
            final(self).state.window.released() == old(self).state.window.released(),
            old(self).state.window.storage_initialized() ==> final(self).state.window.storage_initialized(),
            final(self).avail_in as int + count == old(self).avail_in,
            final(self).total_in == (old(self).total_in as int + count) % (core::ffi::c_ulong::MAX as int + 1),
            final(self).next_in.addr() == (old(self).next_in.addr() as int + count) % (usize::MAX as int + 1),
            final(self).next_in@.provenance == old(self).next_in@.provenance,
            final(self).state.window.values().subrange(
                old(self).state.strstart as int, old(self).state.strstart + count)
                    == input@.values(source_start@, count as nat),
            forall|i: int| 0 <= i < old(self).state.window.capacity_spec() ==>
                #[trigger] final(self).state.window.contents()[i] ==
                    if old(self).state.strstart <= i < old(self).state.strstart + count {
                        input@.view().contents[source_start@ + i - old(self).state.strstart]
                    } else { old(self).state.window.contents()[i] },
    ))]
    pub(super) unsafe fn refill_stored_input(
        &mut self,
        count: usize,
        #[cfg(verus_keep_ghost)] source_start: Ghost<nat>,
        #[cfg(verus_keep_ghost)] input: Tracked<&PointsToSlice<u8>>,
    ) {
        self.avail_in -= count as u32;
        let start = self.state.strstart;
        unsafe {
            self.state.window.copy_and_initialize(
                start..start + count,
                self.next_in,
                #[cfg(verus_keep_ghost)]
                source_start,
                #[cfg(verus_keep_ghost)]
                input,
            )
        };
        window_read::advance(&mut self.next_in, &mut self.total_in, count);
        self.state.strstart += count;
        self.state.insert += Ord::min(count, self.state.w_size - self.state.insert);
    }

    /// # Safety
    ///
    /// The pending Window prefix must be initialized and the output must cover
    /// `count` bytes in disjoint writable storage, including a nonnull pointer.
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires
            old(self).state.window.valid(),
            0 <= old(self).state.block_start <= old(self).state.strstart,
            old(self).state.strstart <= old(self).state.window.capacity_spec(),
            old(self).state.block_start + count <= old(self).state.strstart,
            old(self).state.block_start + count <= isize::MAX,
            count <= old(self).avail_out,
            forall|i: int| old(self).state.block_start <= i < old(self).state.block_start + count ==>
                #[trigger] old(self).state.window.contents()[i].is_init(),
            output@.matches_range(old(self).next_out, destination_start@, count as nat),
            count == 0
                || old(self).state.window.pointer_spec().addr() + old(self).state.window.capacity_spec()
                    <= old(self).next_out.addr()
                || old(self).next_out.addr() + count <= old(self).state.window.pointer_spec().addr(),
        ensures
            final(self).same_non_output_fields(old(self)),
            (State { block_start: old(self).state.block_start, ..*final(self).state }) == *old(self).state,
            final(self).state.block_start == old(self).state.block_start + count,
            final(self).avail_out as int + count == old(self).avail_out,
            final(self).total_out == (old(self).total_out as int + count) % (core::ffi::c_ulong::MAX as int + 1),
            final(self).next_out.addr() == (old(self).next_out.addr() as int + count) % (usize::MAX as int + 1),
            final(self).next_out@.provenance == old(self).next_out@.provenance,
            mut_ref_future(output@).ptr() == output@.ptr(),
            mut_ref_future(output@).len() == output@.len(),
            mut_ref_future(output@).initialized(destination_start@, count as nat),
            forall|i: int| 0 <= i < output@.len() ==>
                #[trigger] mut_ref_future(output@).view().contents[i] ==
                    if destination_start@ <= i < destination_start@ + count {
                        old(self).state.window.contents()[old(self).state.block_start + i - destination_start@]
                    } else { output@.view().contents[i] },
    ))]
    pub(super) unsafe fn copy_stored_window(
        &mut self,
        count: usize,
        #[cfg(verus_keep_ghost)] destination_start: Ghost<nat>,
        #[cfg(verus_keep_ghost)] output: Tracked<&mut PointsToSlice<u8>>,
    ) {
        let start = self.state.block_start as usize;
        unsafe {
            self.state.window.copy_to_raw_output(
                start..start + count,
                &mut self.next_out,
                &mut self.total_out,
                &mut self.avail_out,
                #[cfg(verus_keep_ghost)]
                destination_start,
                #[cfg(verus_keep_ghost)]
                output,
            )
        };
        self.state.block_start += count as isize;
    }

    /// Copies stored input without updating a wrapper checksum.
    ///
    /// # Safety
    ///
    /// The selected input bytes must be initialized and readable, and the output
    /// must cover them with disjoint writable storage.
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires
            vstd::math::min(old(self).avail_in as int, size as int) <= old(self).avail_out,
            vstd::math::min(old(self).avail_in as int, size as int) > 0 ==> {
                let count = vstd::math::min(old(self).avail_in as int, size as int) as nat;
                input@.matches_range(old(self).next_in, source_start@, count)
                    && input@.initialized(source_start@, count)
                    && output@.matches_range(old(self).next_out, destination_start@, count)
                    && (old(self).next_in.addr() + count <= old(self).next_out.addr()
                        || old(self).next_out.addr() + count <= old(self).next_in.addr())
            },
        ensures
            final(self).same_non_io_fields(old(self)),
            result as int == vstd::math::min(old(self).avail_in as int, size as int),
            final(self).avail_in as int + result == old(self).avail_in,
            final(self).avail_out as int + result == old(self).avail_out,
            final(self).total_in == (old(self).total_in as int + result) % (core::ffi::c_ulong::MAX as int + 1),
            final(self).total_out == (old(self).total_out as int + result) % (core::ffi::c_ulong::MAX as int + 1),
            final(self).next_in.addr() == (old(self).next_in.addr() as int + result) % (usize::MAX as int + 1),
            final(self).next_out.addr() == (old(self).next_out.addr() as int + result) % (usize::MAX as int + 1),
            final(self).next_in@.provenance == old(self).next_in@.provenance,
            final(self).next_out@.provenance == old(self).next_out@.provenance,
            mut_ref_future(output@).ptr() == output@.ptr(),
            mut_ref_future(output@).len() == output@.len(),
            result > 0 ==> mut_ref_future(output@).initialized(destination_start@, result as nat),
            forall|i: int| 0 <= i < output@.len() ==>
                #[trigger] mut_ref_future(output@).view().contents[i] ==
                    if destination_start@ <= i < destination_start@ + result {
                        input@.view().contents[source_start@ + i - destination_start@]
                    } else { output@.view().contents[i] },
    ))]
    pub(super) unsafe fn copy_stored_input(
        &mut self,
        size: usize,
        #[cfg(verus_keep_ghost)] source_start: Ghost<nat>,
        #[cfg(verus_keep_ghost)] destination_start: Ghost<nat>,
        #[cfg(verus_keep_ghost)] input: Tracked<&PointsToSlice<u8>>,
        #[cfg(verus_keep_ghost)] output: Tracked<&mut PointsToSlice<u8>>,
    ) -> usize {
        let len = window_read::take(&mut self.avail_in, size);
        if len == 0 {
            #[cfg(verus_keep_ghost)]
            proof! {
                vstd::arithmetic::div_mod::lemma_small_mod(self.next_in.addr() as nat, usize::MAX as nat + 1);
                vstd::arithmetic::div_mod::lemma_small_mod(self.next_out.addr() as nat, usize::MAX as nat + 1);
                vstd::arithmetic::div_mod::lemma_small_mod(self.total_in as nat, core::ffi::c_ulong::MAX as nat + 1);
                vstd::arithmetic::div_mod::lemma_small_mod(self.total_out as nat, core::ffi::c_ulong::MAX as nat + 1);
            }
            return 0;
        }
        unsafe {
            raw_input::copy(
                self.next_in,
                self.next_out,
                len,
                #[cfg(verus_keep_ghost)]
                source_start,
                #[cfg(verus_keep_ghost)]
                destination_start,
                #[cfg(verus_keep_ghost)]
                input,
                #[cfg(verus_keep_ghost)]
                output,
            )
        };
        window_read::advance(&mut self.next_in, &mut self.total_in, len);
        output_cursor::advance(
            &mut self.next_out,
            &mut self.total_out,
            &mut self.avail_out,
            len,
        );
        len
    }

    /// # Safety
    ///
    /// Available output must be exclusively writable and disjoint from pending.
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).state.bit_writer.valid(),
            old(self).state.bit_writer.pending.out_spec() as int
                + old(self).state.bit_writer.pending.pending_spec()
                + old(self).state.bit_writer.bits_valid as int / 8
                    <= old(self).state.bit_writer.pending.capacity_spec(),
            start@ <= permission@.len(),
            old(self).avail_out > 0 ==> permission@.matches_range(
                old(self).next_out, start@, old(self).avail_out as nat),
            old(self).total_out as int + vstd::math::min(
                old(self).state.bit_writer.pending.pending_spec() as int
                    + old(self).state.bit_writer.bits_valid as int / 8,
                old(self).avail_out as int) <= core::ffi::c_ulong::MAX,
        ensures final(self).same_non_output_fields(old(self)),
            final(self).state.same_non_writer_state(&old(self).state),
            final(self).state.bit_writer.valid(),
            result as int == vstd::math::min(
                old(self).state.bit_writer.pending.pending_spec() as int
                    + old(self).state.bit_writer.bits_valid as int / 8,
                old(self).avail_out as int),
            final(self).state.bit_writer.bits_valid == old(self).state.bit_writer.bits_valid % 8,
            final(self).state.bit_writer.bits_used == old(self).state.bit_writer.bits_used,
            final(self).state.bit_writer.pending.pending_spec()
                == old(self).state.bit_writer.pending.pending_spec() as int
                    + old(self).state.bit_writer.bits_valid as int / 8 - result,
            final(self).state.bit_writer.pending.out_spec() ==
                if result == 0 { old(self).state.bit_writer.pending.out_spec() as int }
                else if final(self).state.bit_writer.pending.pending_spec() == 0 { 0int }
                else { old(self).state.bit_writer.pending.out_spec() as int + result },
            final(self).state.bit_writer.pending.pointer_spec() == old(self).state.bit_writer.pending.pointer_spec(),
            final(self).state.bit_writer.pending.capacity_spec() == old(self).state.bit_writer.pending.capacity_spec(),
            final(self).state.bit_writer.pending.owns_storage() == old(self).state.bit_writer.pending.owns_storage(),
            final(self).state.bit_writer.pending.released() == old(self).state.bit_writer.pending.released(),
            final(self).total_out == old(self).total_out as int + result,
            final(self).avail_out == old(self).avail_out as int - result,
            final(self).next_out.addr() == (old(self).next_out.addr() as int + result) % (usize::MAX as int + 1),
            final(self).next_out@.provenance == old(self).next_out@.provenance,
            mut_ref_future(permission@).ptr() == permission@.ptr(),
            mut_ref_future(permission@).len() == permission@.len(),
            result == 0 ==> final(self).state.bit_writer.stream_bits() == old(self).state.bit_writer.stream_bits(),
            result > 0 ==> mut_ref_future(permission@).initialized(start@, result as nat)
                && crate::bit_specs::input_bits(mut_ref_future(permission@).values(start@, result as nat))
                    + final(self).state.bit_writer.stream_bits() == old(self).state.bit_writer.stream_bits(),
            forall|i: int| 0 <= i < permission@.len() && !(start@ <= i < start@ + result) ==>
                #[trigger] mut_ref_future(permission@).view().contents[i] == permission@.view().contents[i],
    ))]
    pub(super) unsafe fn flush_to_raw_output(
        &mut self,
        #[cfg(verus_keep_ghost)] start: Ghost<nat>,
        #[cfg(verus_keep_ghost)] permission: Tracked<&mut PointsToSlice<u8>>,
    ) -> usize {
        unsafe {
            self.state.flush_to_raw_output(
                &mut self.next_out,
                &mut self.total_out,
                &mut self.avail_out,
                #[cfg(verus_keep_ghost)]
                start,
                #[cfg(verus_keep_ghost)]
                permission,
            )
        }
    }
}
