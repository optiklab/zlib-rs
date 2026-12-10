use super::DeflateStreamView;
#[cfg(verus_keep_ghost)]
use super::{
    stored_direct_stream::{direct_batch, StoredDirectStep},
    State,
};
#[cfg(verus_keep_ghost)]
use vstd::{prelude::*, raw_slice::PointsToSlice};

#[cfg(verus_keep_ghost)]
verus! {
#[verifier::prophetic]
// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (cross-block history and stored bytes).
// Internal transition that retains input history after direct stored output and preserves storage
// ownership and unrelated state.
pub(super) open spec fn history_after(
    before: &State, after: &State, input: &PointsToSlice<u8>, start: nat, used: u32,
) -> bool {
    let base = before.retained_start(used);
    let count = vstd::math::min(used as int, before.w_size as int);
    &&& (State {
        bit_writer: before.bit_writer, window: before.window, matches: before.matches,
        strstart: before.strstart, insert: before.insert, block_start: before.block_start,
        ..*after
    }) == *before
    &&& after.window.valid()
    &&& after.window.storage_initialized()
    &&& after.window.pointer_spec() == before.window.pointer_spec()
    &&& after.window.capacity_spec() == before.window.capacity_spec()
    &&& after.window.owns_storage() == before.window.owns_storage()
    &&& after.window.released() == before.window.released()
    &&& 0 <= after.block_start <= after.strstart <= after.window_size
    &&& after.insert <= after.w_size
    &&& after.insert <= after.strstart
    &&& if used == 0 {
        &&& after.window == before.window
        &&& after.strstart == before.strstart
        &&& after.insert == before.insert
        &&& after.matches == before.matches
        &&& before.block_start <= after.block_start
    } else {
        &&& after.block_start == after.strstart
        &&& after.strstart == base + count
        &&& after.insert == if used >= before.w_size { before.w_size as int }
            else { vstd::math::min(before.w_size as int, vstd::math::min(before.insert as int, base) + used) }
        &&& after.matches == if used >= before.w_size { 2int }
            else if before.window_size - before.strstart <= used && before.matches < 2 { before.matches + 1 }
            else { before.matches as int }
        &&& forall|i: int| 0 <= i < before.window.capacity_spec() ==>
            #[trigger] after.window.values()[i] ==
                if base <= i < after.strstart {
                    input.values((start + used - count) as nat, count as nat)[i - base]
                } else if used < before.w_size && before.window_size - before.strstart <= used && i < base {
                    before.window.values()[before.w_size + i]
                } else { before.window.values()[i] }
    }
}
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl<'a, 'storage> DeflateStreamView<'a, 'storage> {
    /// # Safety
    ///
    /// Available input/output and the initialized two-half Window must be valid
    /// and disjoint, including the consumed input retained in the Window.
    #[cfg_attr(verus_keep_ghost, verifier::spinoff_prover)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires
            minimum > 0,
            old(self).state.bit_writer.valid(),
            old(self).state.bit_writer.bits_valid == 0,
            old(self).state.bit_writer.pending.pending_spec() == 0,
            old(self).state.bit_writer.pending.out_spec() as int + 5
                <= old(self).state.bit_writer.pending.capacity_spec(),
            old(self).state.window.valid(), old(self).state.window.storage_initialized(),
            512 <= old(self).state.w_size <= 32768,
            old(self).state.window_size == 2 * old(self).state.w_size,
            old(self).state.window.capacity_spec() == old(self).state.window_size,
            0 <= old(self).state.block_start <= old(self).state.strstart <= old(self).state.window_size,
            old(self).state.insert <= old(self).state.w_size,
            old(self).state.insert <= old(self).state.strstart,
            old(self).state.strstart as int - old(self).state.block_start + old(self).avail_in <= usize::MAX,
            old(self).total_in as int + old(self).avail_in <= core::ffi::c_ulong::MAX,
            old(self).total_out as int + old(self).avail_out <= core::ffi::c_ulong::MAX,
            destination_start@ <= output@.len(),
            output@.matches_range(old(self).next_out, destination_start@, old(self).avail_out as nat),
            old(self).state.window.pointer_spec().addr() + old(self).state.window.capacity_spec() <= old(self).next_out.addr()
                || old(self).next_out.addr() + old(self).avail_out <= old(self).state.window.pointer_spec().addr(),
            old(self).avail_in > 0 ==> input@.matches_range(old(self).next_in, source_start@, old(self).avail_in as nat),
            old(self).avail_in > 0 ==> input@.initialized(source_start@, old(self).avail_in as nat),
            old(self).avail_in > 0 ==> (
                old(self).next_in.addr() + old(self).avail_in <= old(self).next_out.addr()
                || old(self).next_out.addr() + old(self).avail_out <= old(self).next_in.addr()),
            old(self).avail_in > 0 ==> (
                input@.ptr().addr() + input@.len() <= old(self).state.window.pointer_spec().addr()
                || old(self).state.window.pointer_spec().addr() + old(self).state.window.capacity_spec() <= input@.ptr().addr()),
        ensures
            mut_ref_future(old(self).state) == mut_ref_future(final(self).state),
            finish && !no_flush && old(self).state.stored_finish_fits(old(self).avail_in, old(self).avail_out)
                ==> result && old(self).avail_out - final(self).avail_out
                    == old(self).state.strstart as int - old(self).state.block_start + old(self).avail_in + 5,
            (Self {
                next_in: old(self).next_in, avail_in: old(self).avail_in, total_in: old(self).total_in,
                next_out: old(self).next_out, avail_out: old(self).avail_out, total_out: old(self).total_out,
                state: old(self).state, ..*final(self)
            }) == *old(self),
            history_after(&old(self).state, &final(self).state, input@, source_start@,
                (old(self).avail_in - final(self).avail_in) as u32),
            final(self).state.bit_writer.valid(),
            final(self).state.bit_writer.bits_valid == 0,
            final(self).state.bit_writer.pending.pending_spec() == 0,
            old(self).state.bit_writer.pending.out_spec() == 0 ==>
                final(self).state.bit_writer.pending.out_spec() == 0,
            final(self).state.bit_writer.pending.out_spec() as int + 5
                <= final(self).state.bit_writer.pending.capacity_spec(),
            final(self).state.bit_writer.pending.pointer_spec() == old(self).state.bit_writer.pending.pointer_spec(),
            final(self).state.bit_writer.pending.capacity_spec() == old(self).state.bit_writer.pending.capacity_spec(),
            final(self).state.bit_writer.pending.owns_storage() == old(self).state.bit_writer.pending.owns_storage(),
            final(self).state.bit_writer.pending.released() == old(self).state.bit_writer.pending.released(),
            final(self).avail_in <= old(self).avail_in,
            final(self).avail_out <= old(self).avail_out,
            final(self).total_in as int + final(self).avail_in == old(self).total_in as int + old(self).avail_in,
            final(self).total_out as int + final(self).avail_out == old(self).total_out as int + old(self).avail_out,
            final(self).next_in.addr() as int + final(self).avail_in == old(self).next_in.addr() as int + old(self).avail_in,
            final(self).next_out.addr() as int + final(self).avail_out == old(self).next_out.addr() as int + old(self).avail_out,
            final(self).next_in@.provenance == old(self).next_in@.provenance,
            final(self).next_out@.provenance == old(self).next_out@.provenance,
            result ==> finish && final(self).avail_in == 0
                && final(self).state.block_start == final(self).state.strstart
                && final(self).avail_out < old(self).avail_out,
            !result ==> final(self).state.stored_direct_selection(
                final(self).avail_in, final(self).avail_out, minimum, no_flush, finish).is_none(),
            mut_ref_future(output@).ptr() == output@.ptr(),
            mut_ref_future(output@).len() == output@.len(),
            mut_ref_future(output@).initialized(destination_start@,
                (old(self).avail_out - final(self).avail_out) as nat),
            forall|i: int| 0 <= i < output@.len()
                && !(destination_start@ <= i < destination_start@ + old(self).avail_out - final(self).avail_out) ==>
                #[trigger] mut_ref_future(output@).view().contents[i] == output@.view().contents[i],
            exists|trace: Seq<StoredDirectStep>, end: int|
                end == (if final(self).avail_in < old(self).avail_in { old(self).state.strstart as int }
                    else { final(self).state.block_start as int })
                && #[trigger] direct_batch(
                trace, old(self).state.window.values(), old(self).state.block_start as int, old(self).state.strstart as int,
                input@.values(source_start@, old(self).avail_in as nat),
                mut_ref_future(output@).values(destination_start@, (old(self).avail_out - final(self).avail_out) as nat),
                end, (old(self).avail_in - final(self).avail_in) as nat, result),
    ))]
    pub(super) unsafe fn emit_stored_direct_with_history(
        &mut self,
        minimum: usize,
        no_flush: bool,
        finish: bool,
        #[cfg(verus_keep_ghost)] source_start: Ghost<nat>,
        #[cfg(verus_keep_ghost)] destination_start: Ghost<nat>,
        #[cfg(verus_keep_ghost)] input: Tracked<&PointsToSlice<u8>>,
        #[cfg(verus_keep_ghost)] output: Tracked<&mut PointsToSlice<u8>>,
    ) -> bool {
        let available = self.avail_in;
        let last = unsafe {
            self.emit_stored_direct_batch(
                minimum,
                no_flush,
                finish,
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
        let used = available - self.avail_in;
        if used > 0 {
            unsafe {
                self.state.retain_stored_input(
                    self.next_in,
                    used,
                    #[cfg(verus_keep_ghost)]
                    verus_exec_expr!(Ghost(source_start@ + used as nat)),
                    #[cfg(verus_keep_ghost)]
                    input,
                )
            };
        }
        last
    }
}
