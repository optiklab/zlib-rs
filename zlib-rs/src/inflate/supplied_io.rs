use super::{Mode, State, Writer};
use crate::InflateFlush;
#[cfg(verus_keep_ghost)]
use vstd::{prelude::*, raw_slice::PointsToSlice};

#[cfg_attr(verus_keep_ghost, verus_spec(
    ensures *final(mode) == if *old(mode) == Mode::Type || (*old(mode) == Mode::Head && wrap == 0) {
        Mode::TypeDo
    } else { *old(mode) },
))]
pub(super) fn prepare_mode(mode: &mut Mode, wrap: u8) {
    if matches!(*mode, Mode::Type) || (wrap == 0 && matches!(*mode, Mode::Head)) {
        *mode = Mode::TypeDo;
    }
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl<'a> State<'a> {
    /// # Safety
    ///
    /// The Window must be exclusively owned and remain live for `'b`, and no
    /// header may be borrowed. Replace both I/O views before accessing their
    /// storage; retirement preserves metadata but does not extend either loan.
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.bit_reader.valid(), self.writer.valid(),
            self.window.valid(), self.window.owns_storage(), self.head.is_none(),
        ensures result.same_non_stored_io(&State { window: result.window, ..self }),
            result.length == self.length,
            result.bit_reader.input_retired(), result.writer.retired(),
            result.bit_reader.pointer() == self.bit_reader.pointer(),
            result.bit_reader.end_pointer() == self.bit_reader.end_pointer(),
            result.bit_reader.word() == self.bit_reader.word(),
            result.bit_reader.count() == self.bit_reader.count(),
            result.bit_reader.remaining() == self.bit_reader.remaining(),
            result.bit_reader.consumed() == self.bit_reader.consumed(),
            result.bit_reader.clean_cache() == self.bit_reader.clean_cache(),
            result.writer.pointer_spec() == self.writer.pointer_spec(),
            result.writer.capacity_spec() == self.writer.capacity_spec(),
            result.writer.filled_spec() == self.writer.filled_spec(),
            self.writer.released().ptr == self.writer.pointer_spec(),
            self.writer.released().contents == self.writer.contents(),
            result.window.valid(), result.window.owns_storage(),
            result.window.pointer_spec() == self.window.pointer_spec(),
            result.window.capacity_spec() == self.window.capacity_spec(),
            result.window.size_spec() == self.window.size_spec(),
            result.window.have_spec() == self.window.have_spec(),
            result.window.next_spec() == self.window.next_spec(),
            result.window.contents() == self.window.contents(),
            result.window.history() == self.window.history(),
            result.window.ring_valid() == self.window.ring_valid(),
            result.window.storage_initialized() == self.window.storage_initialized(),
    ))]
    #[cfg_attr(not(any(test, verus_keep_ghost)), expect(dead_code))]
    pub(super) unsafe fn retire_io<'b>(self) -> State<'b> {
        State {
            bit_reader: unsafe { self.bit_reader.retire() },
            writer: unsafe { self.writer.retire() },
            window: unsafe { self.window.rebind_owned() },
            head: None,
            ..self
        }
    }

    /// # Safety
    ///
    /// Nonempty input must satisfy `supply_input`'s lifetime and allocation requirements.
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).bit_reader.count() <= 64,
            crate::reader_input::readable(ptr, len, start@, permission@),
        ensures final(self).same_non_stored_control_context(&State { flush, ..*old(self) }),
            final(self).mode == if old(self).mode == Mode::Type
                || (old(self).mode == Mode::Head && old(self).wrap == 0) {
                Mode::TypeDo
            } else { old(self).mode },
            final(self).flush == flush,
            final(self).flags.0 == old(self).flags.0,
            final(self).error_message == old(self).error_message,
            final(self).len_table == old(self).len_table, final(self).dist_table == old(self).dist_table,
            final(self).writer == old(self).writer, final(self).length == old(self).length,
            final(self).bit_reader.valid(), final(self).bit_reader.remaining() == len,
            final(self).bit_reader.consumed() == 0,
            final(self).bit_reader.original_input() == crate::reader_input::bytes(len, start@, permission@),
            final(self).bit_reader.source() == crate::reader_input::bytes(len, start@, permission@),
            final(self).bit_reader.pointer() == ptr,
            final(self).bit_reader.word() == old(self).bit_reader.word(),
            final(self).bit_reader.count() == old(self).bit_reader.count(),
            old(self).bit_reader.clean_cache() ==> final(self).bit_reader.cache_valid()
                && final(self).bit_reader.clean_cache(),
    ))]
    pub(super) unsafe fn prepare_call_input(
        &mut self,
        ptr: *const u8,
        len: usize,
        flush: InflateFlush,
        #[cfg(verus_keep_ghost)] start: Ghost<nat>,
        #[cfg(verus_keep_ghost)] permission: Tracked<Option<&'a PointsToSlice<u8>>>,
    ) {
        prepare_mode(&mut self.mode, self.wrap);
        self.flush = flush;
        // SAFETY: the caller supplies the input lifetime and readable extent.
        unsafe {
            self.supply_input(
                ptr,
                len,
                #[cfg(verus_keep_ghost)]
                start,
                #[cfg(verus_keep_ghost)]
                permission,
            );
        }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(previous =>
        requires writer.valid(),
            in_available == old(self).bit_reader.remaining(),
            out_available == writer.capacity_spec(),
        ensures final(self).same_non_stored_control_context(
                &State { in_available, out_available, ..*old(self) }),
            final(self).in_available == in_available, final(self).out_available == out_available,
            final(self).mode == old(self).mode, final(self).flags.0 == old(self).flags.0,
            final(self).error_message == old(self).error_message,
            final(self).len_table == old(self).len_table, final(self).dist_table == old(self).dist_table,
            final(self).bit_reader == old(self).bit_reader, final(self).length == old(self).length,
            previous == old(self).writer, final(self).writer == writer,
    ))]
    pub(super) fn install_call_output(
        &mut self,
        writer: Writer<'a>,
        in_available: usize,
        out_available: usize,
    ) -> Writer<'a> {
        let previous = self.replace_output(writer);
        self.in_available = in_available;
        self.out_available = out_available;
        previous
    }

    /// # Safety
    ///
    /// Nonempty input must remain initialized and readable for `'a`, with the
    /// allocation and aliasing guarantees of `core::slice::from_raw_parts`.
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).bit_reader.count() <= 64,
            crate::reader_input::readable(ptr, len, start@, permission@),
        ensures final(self).same_non_stored_io(old(self)),
            final(self).writer == old(self).writer, final(self).length == old(self).length,
            final(self).bit_reader.valid(), final(self).bit_reader.remaining() == len,
            final(self).bit_reader.consumed() == 0,
            final(self).bit_reader.original_input() == crate::reader_input::bytes(len, start@, permission@),
            final(self).bit_reader.source() == crate::reader_input::bytes(len, start@, permission@),
            final(self).bit_reader.pointer() == ptr,
            final(self).bit_reader.word() == old(self).bit_reader.word(),
            final(self).bit_reader.count() == old(self).bit_reader.count(),
            old(self).bit_reader.clean_cache() ==> final(self).bit_reader.cache_valid()
                && final(self).bit_reader.clean_cache(),
    ))]
    pub(super) unsafe fn supply_input(
        &mut self,
        ptr: *const u8,
        len: usize,
        #[cfg(verus_keep_ghost)] start: Ghost<nat>,
        #[cfg(verus_keep_ghost)] permission: Tracked<Option<&'a PointsToSlice<u8>>>,
    ) {
        // SAFETY: the caller supplies the input lifetime and readable extent.
        unsafe {
            self.bit_reader.update_slice(
                ptr,
                len,
                #[cfg(verus_keep_ghost)]
                start,
                #[cfg(verus_keep_ghost)]
                permission,
            );
        }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(previous =>
        requires writer.valid(),
        ensures final(self).same_non_stored_io(old(self)),
            final(self).bit_reader == old(self).bit_reader, final(self).length == old(self).length,
            previous == old(self).writer, final(self).writer == writer,
    ))]
    pub(super) fn replace_output(&mut self, mut writer: Writer<'a>) -> Writer<'a> {
        core::mem::swap(&mut self.writer, &mut writer);
        writer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retired_io_keeps_metadata_and_reactivates_before_access() {
        for input_len in [0, 3] {
            for (capacity, filled) in [(0, 0), (3, 0), (3, 2)] {
                let mut input = [11, 12, 13];
                let mut output = [0xa5; 5];
                let mut reader = super::super::BitReader::new(&input[..input_len]);
                reader.prime(5, 0x15);
                let input_ptr = reader.as_ptr();
                let mut writer = Writer::new(&mut output[1..1 + capacity]);
                for _ in 0..filled {
                    writer.push(0x33);
                }
                let output_ptr = writer.next_out();
                let mut active = State::new(&[], writer);
                active.bit_reader = reader;
                // SAFETY: The Window is owned and empty, there is no header, and
                // only metadata is inspected until both I/O views are replaced.
                let mut state = unsafe { active.retire_io() };
                input.fill(0x44);
                output[1..1 + capacity].fill(0x77);

                assert_eq!(state.bit_reader.as_ptr(), input_ptr);
                assert_eq!(state.bit_reader.bytes_remaining(), input_len);
                assert_eq!(
                    (state.bit_reader.hold(), state.bit_reader.bits_in_buffer()),
                    (0x15, 5)
                );
                assert_eq!(
                    (state.writer.len(), state.writer.capacity()),
                    (filled, capacity)
                );
                assert_eq!(state.writer.next_out(), output_ptr);

                let next_input = [21, 22];
                let mut next_output = [0xa5; 4];
                // SAFETY: The replacement input remains live and readable through this call.
                unsafe {
                    state.prepare_call_input(next_input.as_ptr(), 2, InflateFlush::NoFlush);
                }
                let previous = state.install_call_output(Writer::new(&mut next_output[1..3]), 2, 2);
                assert_eq!((previous.len(), previous.capacity()), (filled, capacity));
                assert_eq!(state.bit_reader.as_slice(), next_input);
                assert_eq!(state.bit_reader.hold(), 0x15);
                state.writer.push(0x99);
                assert_eq!(next_output, [0xa5, 0x99, 0xa5, 0xa5]);
                assert_eq!(input, [0x44; 3]);
                assert_eq!((output[0], output[4]), (0xa5, 0xa5));
                assert!(output[1..1 + capacity].iter().all(|byte| *byte == 0x77));
            }
        }
    }

    #[test]
    fn public_call_setup_preserves_cache_and_returns_previous_output() {
        let cached = [0x5a];
        let input = [11, 12, 13];
        for mode in [
            Mode::Head,
            Mode::Type,
            Mode::Stored,
            Mode::CopyBlock,
            Mode::Done,
            Mode::Bad,
        ] {
            for flush in [
                InflateFlush::NoFlush,
                InflateFlush::Finish,
                InflateFlush::Block,
            ] {
                for len in [0, input.len()] {
                    let mut old_output = [0xa5; 3];
                    let mut new_output = [0xa5; 5];
                    let mut state = State::new(&cached, Writer::new(&mut old_output[1..2]));
                    state.writer.push(0x33);
                    state.bit_reader.need_bits(8).unwrap();
                    state.mode = mode;
                    state.length = 7;
                    state.total = 23;
                    state.checksum = 31;
                    state.error_message = Some("previous\0");
                    // SAFETY: input and its initialized offered prefix outlive state.
                    unsafe { state.prepare_call_input(input.as_ptr(), len, flush) };
                    let previous =
                        state.install_call_output(Writer::new(&mut new_output[1..4]), len, 3);
                    assert!(matches!(
                        (mode, state.mode),
                        (Mode::Head, Mode::TypeDo)
                            | (Mode::Type, Mode::TypeDo)
                            | (Mode::Stored, Mode::Stored)
                            | (Mode::CopyBlock, Mode::CopyBlock)
                            | (Mode::Done, Mode::Done)
                            | (Mode::Bad, Mode::Bad)
                    ));
                    assert_eq!(state.flush, flush);
                    assert_eq!(state.bit_reader.as_slice(), &input[..len]);
                    assert_eq!(state.bit_reader.as_ptr(), input.as_ptr());
                    assert_eq!(
                        (state.bit_reader.hold(), state.bit_reader.bits_in_buffer()),
                        (0x5a, 8)
                    );
                    assert_eq!((state.in_available, state.out_available), (len, 3));
                    assert_eq!((state.length, state.total, state.checksum), (7, 23, 31));
                    assert_eq!(state.error_message, Some("previous\0"));
                    assert_eq!(previous.filled(), &[0x33]);
                    assert_eq!((state.writer.len(), state.writer.capacity()), (0, 3));
                    assert_eq!(old_output, [0xa5, 0x33, 0xa5]);
                    assert_eq!(new_output, [0xa5; 5]);
                }
            }
        }
    }

    #[test]
    fn public_call_setup_preserves_wrapped_head_entry() {
        for wrap in [1, 2, 4, 5, 6] {
            let mut state = State::new(&[], Writer::new(&mut []));
            state.wrap = wrap;
            // SAFETY: Empty input performs no access.
            unsafe {
                state.prepare_call_input(core::ptr::null(), 0, InflateFlush::NoFlush);
            }
            assert!(matches!(state.mode, Mode::Head));
            assert_eq!(state.wrap, wrap);
            assert_eq!(state.bit_reader.bytes_remaining(), 0);
        }
    }
}
