use super::State;
use crate::allocate::Allocator;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

// SAFETY: This view must retain the layout of crate::c_api::z_stream.
#[repr(C)]
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub struct InflateStreamView<'a, 'storage> {
    pub(crate) next_in: *mut crate::c_api::Bytef,
    pub(crate) avail_in: crate::c_api::uInt,
    pub(crate) total_in: crate::c_api::z_size,
    pub(crate) next_out: *mut crate::c_api::Bytef,
    pub(crate) avail_out: crate::c_api::uInt,
    pub(crate) total_out: crate::c_api::z_size,
    pub(crate) msg: *mut core::ffi::c_char,
    pub(crate) state: &'a mut State<'storage>,
    pub(crate) alloc: Allocator<'a>,
    pub(crate) data_type: core::ffi::c_int,
    pub(crate) adler: crate::c_api::z_checksum,
    pub(crate) reserved: crate::c_api::uLong,
}

/// Preserves the existing API's coupled view and storage lifetime.
pub type InflateStream<'a> = InflateStreamView<'a, 'a>;

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl InflateStreamView<'_, '_> {
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == (self.next_out.addr() != 0
            && (self.next_in.addr() != 0 || self.avail_in == 0)),
    ))]
    pub(super) fn entry_pointers_valid(&self) -> bool {
        self.next_out as usize != 0 && (self.next_in as usize != 0 || self.avail_in == 0)
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).state.bit_reader.count() < 64,
        ensures
            final(self).data_type == old(self).state.bit_reader.count() as i32
                | (if old(self).state.flags.0 & 1 != 0 { 64i32 } else { 0i32 })
                | (match old(self).state.mode {
                    super::Mode::Type => 128i32,
                    super::Mode::Len_ | super::Mode::CopyBlock => 256i32,
                    _ => 0i32,
                }),
            result == if code == crate::ReturnCode::Ok
                && (consumed == 0 && written == 0 || flush == crate::InflateFlush::Finish) {
                    crate::ReturnCode::BufError
                } else { code },
            (Self { data_type: old(self).data_type, ..*final(self) }) == *old(self),
            *final(self).state == *old(self).state,
            mut_ref_future(old(self).state) == mut_ref_future(final(self).state),
    ))]
    pub(super) fn finish_status(
        &mut self,
        code: crate::ReturnCode,
        flush: crate::InflateFlush,
        consumed: usize,
        written: usize,
    ) -> crate::ReturnCode {
        self.data_type = self.state.decoding_state();
        super::stream_accounting::finish_code(code, flush, consumed, written)
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).state.bit_reader.valid(), old(self).state.writer.valid(),
            old(self).state.writer.filled_spec() == 0,
            old(self).state.out_available == old(self).state.writer.capacity_spec(),
            old(self).next_in.addr() as nat + old(self).state.bit_reader.consumed()
                == old(self).state.bit_reader.pointer().addr(),
            old(self).state.bit_reader.remaining() <= u32::MAX,
            old(self).state.writer.capacity_spec() <= u32::MAX,
            old(self).state.window.valid(), old(self).state.window.ring_valid(),
            old(self).state.window.storage_initialized(),
        ensures
            result.0 == old(self).state.bit_reader.consumed(), result.1 == 0,
            final(self).total_in as nat == (old(self).total_in as nat + result.0 as nat)
                % (core::ffi::c_ulong::MAX as nat + 1),
            final(self).state.total == old(self).state.total,
            final(self).total_out as nat == old(self).state.total as nat
                % (core::ffi::c_ulong::MAX as nat + 1),
            final(self).next_in == old(self).state.bit_reader.pointer() as *mut u8,
            final(self).avail_in == old(self).state.bit_reader.remaining(),
            final(self).next_out.addr() == old(self).state.writer.pointer_spec().addr(),
            final(self).next_out@.provenance == old(self).state.writer.pointer_spec()@.provenance,
            final(self).avail_out == old(self).state.writer.capacity_spec(),
            final(self).adler == old(self).state.checksum as crate::c_api::z_checksum,
            (Self {
                next_in: old(self).next_in, avail_in: old(self).avail_in, total_in: old(self).total_in,
                next_out: old(self).next_out, avail_out: old(self).avail_out, total_out: old(self).total_out,
                adler: old(self).adler, state: old(self).state, ..*final(self)
            }) == *old(self),
            mut_ref_future(old(self).state) == mut_ref_future(final(self).state),
            final(self).state.same_control_payload(&State { window: final(self).state.window, ..*old(self).state }),
            final(self).state.mode == old(self).state.mode,
            final(self).state.error_message == old(self).state.error_message,
            final(self).state.window.valid(), final(self).state.window.ring_valid(),
            final(self).state.window.storage_initialized(),
            final(self).state.window.capacity_spec() == old(self).state.window.capacity_spec(),
            final(self).state.window.size_spec() == old(self).state.window.size_spec(),
            final(self).state.window.pointer_spec() == old(self).state.window.pointer_spec(),
            final(self).state.window.released() == old(self).state.window.released(),
            final(self).state.window.owns_storage() == old(self).state.window.owns_storage(),
            final(self).state.window.have_spec() == old(self).state.window.have_spec(),
            final(self).state.window.history() == old(self).state.window.history(),
            final(self).state.window.contents().skip(final(self).state.window.size_spec() as int)
                == old(self).state.window.contents().skip(old(self).state.window.size_spec() as int),
            if old(self).state.window.size_spec() == 0 { final(self).state.window == old(self).state.window }
            else { final(self).state.window.next_spec()
                == old(self).state.window.next_spec() % old(self).state.window.size_spec() },
    ))]
    pub(super) fn settle_empty_output(&mut self) -> (usize, usize) {
        #[cfg(verus_keep_ghost)]
        proof! {
            self.state.writer.storage_len();
            self.state.window.history_frame();
            vstd::arithmetic::div_mod::lemma_small_mod(self.state.total as nat, usize::MAX as nat + 1);
            assert(self.state.writer.bytes().take(0) =~= Seq::<u8>::empty());
            assert(self.state.window.history() + Seq::<u8>::empty() =~= self.state.window.history());
            assert(self.state.window.history().skip(0) =~= self.state.window.history());
        }
        let counts = super::stream_accounting::settle(
            &self.state.bit_reader,
            &mut self.state.writer,
            self.state.out_available,
            &mut self.state.total,
            &mut self.next_in,
            &mut self.avail_in,
            &mut self.total_in,
            &mut self.next_out,
            &mut self.avail_out,
            &mut self.total_out,
        );
        if self.state.window.size() != 0 {
            self.state.append_output_history(0);
        }
        self.adler = self.state.checksum as crate::c_api::z_checksum;
        counts
    }

    #[cfg(any(not(verus_keep_ghost), target_arch = "x86"))]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).state.bit_reader.valid(), old(self).state.writer.valid(),
            old(self).next_in.addr() as nat + old(self).state.bit_reader.consumed()
                == old(self).state.bit_reader.pointer().addr(),
            old(self).state.bit_reader.remaining() <= u32::MAX,
            old(self).state.writer.capacity_spec() <= u32::MAX,
            old(self).state.writer.capacity_spec() - old(self).state.writer.filled_spec()
                <= old(self).state.out_available <= old(self).state.writer.capacity_spec(),
            old(self).state.window.valid(), old(self).state.window.ring_valid(),
            old(self).state.window.storage_initialized(), old(self).state.gzip_flags == 0,
        ensures
            result.0 == old(self).state.bit_reader.consumed(),
            result.1 == old(self).state.writer.filled_spec()
                - (old(self).state.writer.capacity_spec() - old(self).state.out_available),
            result.1 <= old(self).state.writer.filled_spec(),
            final(self).total_in as nat == (old(self).total_in as nat + result.0 as nat)
                % (core::ffi::c_ulong::MAX as nat + 1),
            final(self).state.total as nat == (old(self).state.total as nat + result.1 as nat)
                % (usize::MAX as nat + 1),
            final(self).total_out as nat == final(self).state.total as nat
                % (core::ffi::c_ulong::MAX as nat + 1),
            final(self).next_in == old(self).state.bit_reader.pointer() as *mut u8,
            final(self).avail_in == old(self).state.bit_reader.remaining(),
            final(self).next_out.addr()
                == old(self).state.writer.pointer_spec().addr() + old(self).state.writer.filled_spec(),
            final(self).next_out@.provenance == old(self).state.writer.pointer_spec()@.provenance,
            final(self).avail_out == old(self).state.writer.capacity_spec() - old(self).state.writer.filled_spec(),
            final(self).adler == final(self).state.checksum as crate::c_api::z_checksum,
            (Self {
                next_in: old(self).next_in, avail_in: old(self).avail_in, total_in: old(self).total_in,
                next_out: old(self).next_out, avail_out: old(self).avail_out, total_out: old(self).total_out,
                adler: old(self).adler, state: old(self).state, ..*final(self)
            }) == *old(self),
            mut_ref_future(old(self).state) == mut_ref_future(final(self).state),
            final(self).state.same_control_payload(&State {
                total: final(self).state.total, window: final(self).state.window,
                checksum: final(self).state.checksum, ..*old(self).state
            }),
            final(self).state.mode == old(self).state.mode,
            final(self).state.error_message == old(self).state.error_message,
            final(self).state.window.valid(), final(self).state.window.ring_valid(),
            final(self).state.window.storage_initialized(),
            final(self).state.window.capacity_spec() == old(self).state.window.capacity_spec(),
            final(self).state.window.size_spec() == old(self).state.window.size_spec(),
            final(self).state.window.pointer_spec() == old(self).state.window.pointer_spec(),
            final(self).state.window.released() == old(self).state.window.released(),
            final(self).state.window.owns_storage() == old(self).state.window.owns_storage(),
            {
                let before = old(self).state;
                let after = final(self).state;
                let update = before.window.size_spec() != 0 || result.1 != 0
                    && !matches!(before.mode, super::Mode::Bad | super::Mode::Mem | super::Mode::Sync)
                    && (!matches!(before.mode, super::Mode::Check | super::Mode::Length
                            | super::Mode::Bad | super::Mode::Mem | super::Mode::Sync)
                        || !matches!(before.flush, crate::InflateFlush::Finish));
                &&& after.checksum as int == if update && before.wrap & 4 != 0 {
                    crate::specs::scalar_update(before.checksum, before.writer.bytes().take(result.1 as int))
                } else { before.checksum as int }
                &&& if update {
                    after.window.have_spec() == if result.1 >= before.window.size_spec() - before.window.have_spec() {
                        before.window.size_spec()
                    } else { (before.window.have_spec() + result.1) as usize }
                    && after.window.next_spec() as int == if result.1 >= before.window.size_spec() { 0 }
                        else { (before.window.next_spec() as int + result.1) % before.window.size_spec() as int }
                    && after.window.history() == (before.window.history() + before.writer.bytes().take(result.1 as int))
                        .skip(before.window.have_spec() as int + result.1 as int - after.window.have_spec())
                    && after.window.contents().skip(after.window.size_spec() as int)
                        == before.window.contents().skip(before.window.size_spec() as int)
                } else { after.window == before.window }
            },
    ))]
    pub(super) fn settle_adler_output(&mut self) -> (usize, usize) {
        self.state.settle_adler_output(
            &mut self.next_in,
            &mut self.avail_in,
            &mut self.total_in,
            &mut self.next_out,
            &mut self.avail_out,
            &mut self.total_out,
            &mut self.adler,
        )
    }
}
