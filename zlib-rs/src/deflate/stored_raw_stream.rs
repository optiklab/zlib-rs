use super::DeflateStreamView;
#[cfg(verus_keep_ghost)]
use super::{
    stored_buffered_stream::{buffered_result, join_direct_buffered},
    stored_direct_stream::{direct_batch, StoredDirectStep},
    State,
};
#[cfg(verus_keep_ghost)]
use vstd::{prelude::*, raw_slice::PointsToSlice};

#[derive(Debug)]
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(crate) enum BlockState {
    /// block not completed, need more input or more output
    NeedMore = 0,
    /// block flush performed
    BlockDone = 1,
    /// finish started, need only more output at next deflate
    FinishStarted = 2,
    /// finish done, accept no more input or output
    FinishDone = 3,
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl<'a, 'storage> DeflateStreamView<'a, 'storage> {
    /// # Safety
    ///
    /// Raw level-zero input/output and State storage must remain valid and
    /// disjoint. Pending storage must be empty and reset on entry.
    #[cfg_attr(verus_keep_ghost, verifier::spinoff_prover)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires
            old(self).state.wrap == 0, old(self).state.level == 0,
            old(self).state.bit_writer.valid(),
            old(self).state.bit_writer.bits_valid == 0,
            old(self).state.bit_writer.pending.pending_spec() == 0,
            old(self).state.bit_writer.pending.out_spec() == 0,
            5 < old(self).state.bit_writer.pending.capacity_spec(),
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
            finish && old(self).state.stored_finish_fits(old(self).avail_in, old(self).avail_out)
                ==> result == BlockState::FinishDone && old(self).avail_out - final(self).avail_out
                    == old(self).state.strstart as int - old(self).state.block_start + old(self).avail_in + 5,
            result != BlockState::BlockDone,
            (Self {
                next_in: old(self).next_in, avail_in: old(self).avail_in, total_in: old(self).total_in,
                next_out: old(self).next_out, avail_out: old(self).avail_out, total_out: old(self).total_out,
                state: old(self).state, ..*final(self)
            }) == *old(self),
            (State {
                bit_writer: old(self).state.bit_writer, window: old(self).state.window,
                matches: old(self).state.matches, strstart: old(self).state.strstart,
                insert: old(self).state.insert, block_start: old(self).state.block_start, ..*final(self).state
            }) == *old(self).state,
            final(self).state.window.valid(), final(self).state.window.storage_initialized(),
            final(self).state.window.pointer_spec() == old(self).state.window.pointer_spec(),
            final(self).state.window.capacity_spec() == old(self).state.window.capacity_spec(),
            final(self).state.window.owns_storage() == old(self).state.window.owns_storage(),
            final(self).state.window.released() == old(self).state.window.released(),
            0 <= final(self).state.block_start <= final(self).state.strstart <= final(self).state.window_size,
            final(self).state.insert <= final(self).state.w_size,
            final(self).state.insert <= final(self).state.strstart,
            final(self).state.bit_writer.valid(), final(self).state.bit_writer.bits_valid == 0,
            final(self).state.bit_writer.pending.pending_spec() > 0 ==> final(self).avail_out == 0,
            final(self).state.bit_writer.pending.pending_spec() == 0 ==> final(self).state.bit_writer.pending.out_spec() == 0,
            final(self).state.bit_writer.pending.pointer_spec() == old(self).state.bit_writer.pending.pointer_spec(),
            final(self).state.bit_writer.pending.capacity_spec() == old(self).state.bit_writer.pending.capacity_spec(),
            final(self).state.bit_writer.pending.owns_storage() == old(self).state.bit_writer.pending.owns_storage(),
            final(self).state.bit_writer.pending.released() == old(self).state.bit_writer.pending.released(),
            final(self).avail_in <= old(self).avail_in, final(self).avail_out <= old(self).avail_out,
            final(self).total_in as int + final(self).avail_in == old(self).total_in as int + old(self).avail_in,
            final(self).total_out as int + final(self).avail_out == old(self).total_out as int + old(self).avail_out,
            final(self).next_in.addr() as int + final(self).avail_in == old(self).next_in.addr() as int + old(self).avail_in,
            final(self).next_out.addr() as int + final(self).avail_out == old(self).next_out.addr() as int + old(self).avail_out,
            final(self).next_in@.provenance == old(self).next_in@.provenance,
            final(self).next_out@.provenance == old(self).next_out@.provenance,
            result != BlockState::NeedMore ==> finish && final(self).avail_in == 0
                && final(self).state.block_start == final(self).state.strstart
                && final(self).state.bit_writer.bits_used == 8,
            result == BlockState::FinishDone ==> final(self).state.bit_writer.pending.pending_spec() == 0,
            mut_ref_future(output@).ptr() == output@.ptr(),
            mut_ref_future(output@).len() == output@.len(),
            mut_ref_future(output@).initialized(destination_start@,
                (old(self).avail_out - final(self).avail_out) as nat),
            forall|i: int| 0 <= i < output@.len()
                && !(destination_start@ <= i < destination_start@ + old(self).avail_out - final(self).avail_out) ==>
                #[trigger] mut_ref_future(output@).view().contents[i] == output@.view().contents[i],
            exists|trace: Seq<StoredDirectStep>, end: int, used: nat, last: bool|
                last == (result != BlockState::NeedMore)
                && old(self).state.block_start <= end <= old(self).state.strstart
                && used <= old(self).avail_in - final(self).avail_in
                && (used > 0 ==> end == old(self).state.strstart)
                && final(self).state.window.values().subrange(
                    final(self).state.block_start as int, final(self).state.strstart as int)
                    == old(self).state.window.values().subrange(end, old(self).state.strstart as int)
                        + input@.values(source_start@ + used, (old(self).avail_in - final(self).avail_in - used) as nat)
                && #[trigger] direct_batch(trace, old(self).state.window.values(),
                    old(self).state.block_start as int, old(self).state.strstart as int,
                    input@.values(source_start@, old(self).avail_in as nat),
                    mut_ref_future(output@).values(destination_start@, (old(self).avail_out - final(self).avail_out) as nat)
                        + final(self).state.bit_writer.pending.bytes(), end, used, last),
    ))]
    #[cfg_attr(verus_keep_ghost, verifier::rlimit(40))]
    pub(super) unsafe fn deflate_stored_raw(
        &mut self,
        finish: bool,
        #[cfg(verus_keep_ghost)] source_start: Ghost<nat>,
        #[cfg(verus_keep_ghost)] destination_start: Ghost<nat>,
        #[cfg(verus_keep_ghost)] input: Tracked<&PointsToSlice<u8>>,
        #[cfg(verus_keep_ghost)] output: Tracked<&mut PointsToSlice<u8>>,
    ) -> BlockState {
        #[cfg(verus_keep_ghost)]
        verus_exec_expr!({
            hide(super::State::stored_finish_fits);
        });
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost initial = *self;
            let tracked destination = output.get();
        }
        #[cfg(verus_keep_ghost)]
        proof! { self.state.window.storage_values(); }
        let minimum = Ord::min(
            self.state.bit_writer.pending.capacity() - 5,
            self.state.w_size,
        );
        let last = unsafe {
            self.emit_stored_direct_with_history(
                minimum,
                !finish,
                finish,
                #[cfg(verus_keep_ghost)]
                source_start,
                #[cfg(verus_keep_ghost)]
                destination_start,
                #[cfg(verus_keep_ghost)]
                input,
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Tracked(&mut *destination)),
            )
        };
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost middle = *self;
            let ghost middle_output = *destination;
            let ghost direct_count = (initial.avail_out - self.avail_out) as nat;
            let ghost direct_input = (initial.avail_in - self.avail_in) as nat;
            let ghost original_input = input@.values(source_start@, initial.avail_in as nat);
            let ghost direct_wire = destination.values(destination_start@, direct_count);
            let ghost end = if direct_input > 0 { initial.state.strstart as int } else { self.state.block_start as int };
            let ghost trace = choose|trace: Seq<StoredDirectStep>| #[trigger] direct_batch(
                trace, initial.state.window.values(), initial.state.block_start as int,
                initial.state.strstart as int, original_input, direct_wire, end, direct_input, last);
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            self.state.window.storage_values();
            self.state.bit_writer.pending.release_frame();
            assert(self.state.bit_writer.pending.bytes() =~= Seq::<u8>::empty());
            assert(self.state.window.values().subrange(self.state.block_start as int, self.state.strstart as int)
                =~= initial.state.window.values().subrange(end, initial.state.strstart as int));
        }
        if last {
            self.state.bit_writer.bits_used = 8;
            #[cfg(verus_keep_ghost)]
            proof! {
                assert(direct_wire + self.state.bit_writer.pending.bytes() =~= direct_wire);
                assert(input@.values(source_start@ + direct_input, 0) =~= Seq::<u8>::empty());
                assert(initial.state.block_start <= end <= initial.state.strstart) by {
                    reveal(direct_batch);
                }
                assert(self.state.window.values().subrange(
                    self.state.block_start as int, self.state.strstart as int)
                    =~= initial.state.window.values().subrange(end, initial.state.strstart as int)
                        + input@.values(source_start@ + direct_input, 0));
                assert(direct_batch(trace, initial.state.window.values(),
                    initial.state.block_start as int, initial.state.strstart as int,
                    original_input, direct_wire + self.state.bit_writer.pending.bytes(),
                    end, direct_input, true));
            }
            return BlockState::FinishDone;
        }
        let last = unsafe {
            self.emit_stored_buffered_input(
                !finish,
                finish,
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Ghost(source_start@ + direct_input)),
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Ghost(destination_start@ + direct_count)),
                #[cfg(verus_keep_ghost)]
                input,
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Tracked(&mut *destination)),
            )
        };
        #[cfg(verus_keep_ghost)]
        proof! {
            self.state.window.storage_values();
            self.state.bit_writer.pending.release_frame();
            let written = (initial.avail_out - self.avail_out) as nat;
            let consumed = (initial.avail_in - self.avail_in) as nat;
            let prefix = destination.values(destination_start@, written);
            let suffix = destination.values(destination_start@ + direct_count, (written - direct_count) as nat);
            let buffered_wire = suffix + self.state.bit_writer.pending.bytes();
            assert forall|i: int| 0 <= i < direct_count implies
                #[trigger] destination.view().contents[destination_start@ + i]
                    == middle_output.view().contents[destination_start@ + i] by {}
            assert(prefix =~= direct_wire + suffix);
            assert(prefix + self.state.bit_writer.pending.bytes() =~= direct_wire + buffered_wire);
            crate::encoder_symbol_proofs::input_bits_concat(suffix, self.state.bit_writer.pending.bytes());
            assert(self.state.bit_writer.stream_bits() =~= crate::bit_specs::input_bits(self.state.bit_writer.pending.bytes()));
            assert(input@.values(source_start@ + direct_input, (consumed - direct_input) as nat)
                =~= original_input.subrange(direct_input as int, consumed as int));
            let queued = self.state.window.values().subrange(self.state.block_start as int, self.state.strstart as int);
            assert(buffered_result(initial.state.window.values().subrange(end, initial.state.strstart as int)
                + original_input.subrange(direct_input as int, consumed as int),
                queued, crate::bit_specs::input_bits(buffered_wire), last));
            let joined = join_direct_buffered(trace, initial.state.window.values(),
                initial.state.block_start as int, initial.state.strstart as int, original_input,
                direct_wire, end, direct_input, consumed, buffered_wire, queued, last);
            assert(input@.values(source_start@ + joined.2, (consumed - joined.2) as nat)
                =~= original_input.subrange(joined.2 as int, consumed as int));
            assert forall|i: int| 0 <= i < written implies
                #[trigger] destination.view().contents[destination_start@ + i].is_init() by {
                if i < direct_count {
                    assert(middle_output.view().contents[destination_start@ + i].is_init());
                }
            }
        }
        if last {
            self.state.bit_writer.bits_used = 8;
            BlockState::FinishStarted
        } else {
            BlockState::NeedMore
        }
    }
}
