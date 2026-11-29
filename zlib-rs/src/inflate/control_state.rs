use super::{state::Flags, type_dispatch::TypeStep, wrapper_word::LengthOutcome, Mode, State};
use crate::{InflateFlush, ReturnCode};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg(verus_keep_ghost)]
verus! {
impl State<'_> {
    pub(super) open spec fn same_control_payload(&self, before: &Self) -> bool {
        self.same_non_stored_control_context(before)
            && self.flags.0 == before.flags.0 && self.length == before.length
            && self.bit_reader == before.bit_reader && self.writer == before.writer
            && self.len_table == before.len_table && self.dist_table == before.dist_table
    }
}
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl State<'_> {
    /// Stored in the `z_stream.data_type` field.
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires self.bit_reader.count() < 64,
        ensures result == self.bit_reader.count() as i32
            | (if self.flags.0 & 1 != 0 { 64i32 } else { 0i32 })
            | (match self.mode {
                Mode::Type => 128i32,
                Mode::Len_ | Mode::CopyBlock => 256i32,
                _ => 0i32,
            }),
    ))]
    pub(super) fn decoding_state(&self) -> i32 {
        let bit_reader_bits = self.bit_reader.bits_in_buffer() as i32;
        debug_assert!(bit_reader_bits < 64);
        let last = if self.flags.contains(Flags::IS_LAST_BLOCK) {
            64
        } else {
            0
        };
        let mode = match self.mode {
            Mode::Type => 128,
            Mode::Len_ | Mode::CopyBlock => 256,
            _ => 0,
        };
        bit_reader_bits | last | mode
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(self).writer.valid(), written <= old(self).writer.filled_spec(),
            old(self).window.valid(), old(self).window.ring_valid(), old(self).window.storage_initialized(),
        ensures final(self).same_control_payload(&State { window: final(self).window, ..*old(self) }),
            final(self).mode == old(self).mode, final(self).error_message == old(self).error_message,
            final(self).window.valid(), final(self).window.ring_valid(), final(self).window.storage_initialized(),
            final(self).window.capacity_spec() == old(self).window.capacity_spec(),
            final(self).window.size_spec() == old(self).window.size_spec(),
            final(self).window.pointer_spec() == old(self).window.pointer_spec(),
            final(self).window.released() == old(self).window.released(),
            final(self).window.owns_storage() == old(self).window.owns_storage(),
            final(self).window.have_spec() == if written >= old(self).window.size_spec() - old(self).window.have_spec() {
                old(self).window.size_spec()
            } else { (old(self).window.have_spec() + written) as usize },
            final(self).window.history() == (old(self).window.history() + old(self).writer.bytes().take(written as int))
                .skip(old(self).window.have_spec() as int + written as int - final(self).window.have_spec()),
            final(self).window.contents().skip(final(self).window.size_spec() as int)
                == old(self).window.contents().skip(old(self).window.size_spec() as int),
    ))]
    pub(super) fn append_output_history(&mut self, written: usize) {
        self.window
            .append_without_checksum(&self.writer.filled()[..written]);
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == (!cfg!(feature = "__internal-fuzz-disable-checksum") && self.wrap != 0),
    ))]
    pub(super) fn checksum_required(&self) -> bool {
        !cfg!(feature = "__internal-fuzz-disable-checksum") && self.wrap != 0
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).bit_reader.cache_valid(),
        ensures final(self).same_control_payload(old(self)),
            final(self).error_message == old(self).error_message,
            if step == TypeStep::Next(Mode::Check) && old(self).wrap == 0 {
                result == TypeStep::Return(ReturnCode::StreamEnd) && final(self).mode == Mode::Done
            } else { result == step && *final(self) == *old(self) },
    ))]
    pub(super) fn finish_stored_control(&mut self, step: TypeStep) -> TypeStep {
        match step {
            TypeStep::Next(Mode::Check) if self.wrap == 0 => {
                TypeStep::Return(self.finish_stream_length())
            }
            other => other,
        }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == match self.flush {
            InflateFlush::Block | InflateFlush::Trees => None,
            _ => Some(Mode::TypeDo),
        },
    ))]
    pub(super) fn next_block_mode(&self) -> Option<Mode> {
        match self.flush {
            InflateFlush::Block | InflateFlush::Trees => None,
            InflateFlush::NoFlush | InflateFlush::SyncFlush | InflateFlush::Finish => {
                Some(Mode::TypeDo)
            }
        }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == return_code, final(self).same_control_payload(old(self)),
            final(self).mode == mode, final(self).error_message == old(self).error_message,
    ))]
    pub(super) fn publish_dispatch(&mut self, mode: Mode, return_code: ReturnCode) -> ReturnCode {
        self.mode = mode;
        return_code
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == ReturnCode::DataError, final(self).same_control_payload(old(self)),
            final(self).mode == old(self).mode, final(self).error_message == Some(msg),
    ))]
    pub(super) fn bad(&mut self, msg: &'static str) -> ReturnCode {
        #[cfg(all(feature = "std", test))]
        dbg!(msg);
        self.error_message = Some(msg);
        self.inflate_leave(ReturnCode::DataError)
    }

    // Outer inflate owns the actual exit accounting.
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == return_code, *final(self) == *old(self),
    ))]
    pub(super) fn inflate_leave(&mut self, return_code: ReturnCode) -> ReturnCode {
        return_code
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).bit_reader.cache_valid(),
        ensures
            final(self).same_non_stored_control_context(old(self)),
            final(self).flags.0 == old(self).flags.0, final(self).length == old(self).length,
            final(self).len_table == old(self).len_table, final(self).dist_table == old(self).dist_table,
            final(self).writer == old(self).writer,
            final(self).bit_reader.cache_valid(),
            old(self).bit_reader.clean_cache() ==> final(self).bit_reader.clean_cache(),
            final(self).bit_reader.original_input() == old(self).bit_reader.original_input(),
            final(self).bit_reader.remaining() <= old(self).bit_reader.remaining(),
            old(self).bit_reader.remaining() - final(self).bit_reader.remaining() <= 4,
            final(self).bit_reader.consumed() == old(self).bit_reader.consumed()
                + old(self).bit_reader.remaining() - final(self).bit_reader.remaining(),
            final(self).bit_reader.source() == old(self).bit_reader.source().skip(
                old(self).bit_reader.remaining() as int - final(self).bit_reader.remaining()),
            old(self).wrap == 0 || old(self).gzip_flags == 0 ==>
                final(self).bit_reader == old(self).bit_reader,
            {
                let outcome = if old(self).wrap != 0 && old(self).gzip_flags != 0 {
                    crate::wrapper_word_specs::length_outcome(
                        crate::bit_specs::buffered_bits(old(self).bit_reader.word(), old(self).bit_reader.count())
                            + crate::bit_specs::input_bits(old(self).bit_reader.source()),
                        old(self).total, (old(self).wrap & 4) != 0)
                } else { LengthOutcome::Complete };
                &&& result == match outcome {
                    LengthOutcome::NeedInput => ReturnCode::Ok,
                    LengthOutcome::InvalidLength => ReturnCode::DataError,
                    LengthOutcome::Complete => ReturnCode::StreamEnd,
                }
                &&& final(self).mode == match outcome {
                    LengthOutcome::NeedInput => Mode::Length,
                    LengthOutcome::InvalidLength => Mode::Bad,
                    LengthOutcome::Complete => Mode::Done,
                }
                &&& final(self).error_message == if outcome == LengthOutcome::InvalidLength {
                    Some("incorrect length check\0")
                } else { old(self).error_message }
                &&& outcome == LengthOutcome::NeedInput ==> final(self).bit_reader.count() < 32
                    && final(self).bit_reader.remaining() == 0
                &&& old(self).wrap != 0 && old(self).gzip_flags != 0
                    && outcome == LengthOutcome::Complete ==>
                        final(self).bit_reader.word() == 0 && final(self).bit_reader.count() == 0
            },
    ))]
    pub(super) fn finish_stream_length(&mut self) -> ReturnCode {
        if self.wrap != 0 && self.gzip_flags != 0 {
            match self
                .bit_reader
                .read_gzip_length(self.total, (self.wrap & 0b100) != 0)
            {
                LengthOutcome::NeedInput => {
                    return self.publish_dispatch(Mode::Length, ReturnCode::Ok);
                }
                LengthOutcome::InvalidLength => {
                    let result = self.bad("incorrect length check\0");
                    return self.publish_dispatch(Mode::Bad, result);
                }
                LengthOutcome::Complete => {}
            }
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            if self.wrap == 0 || self.gzip_flags == 0 {
                assert(self.bit_reader.source().skip(0) =~= self.bit_reader.source());
            }
        }
        self.publish_dispatch(Mode::Done, ReturnCode::StreamEnd)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inflate::writer::Writer;

    #[test]
    fn output_history_appends_only_written_prefix_and_preserves_owners() {
        use core::mem::MaybeUninit;
        for size in [1, 8] {
            for written in [0, 1, 3] {
                let mut storage = vec![0xa5; size + 66];
                let mut output = [0xa5; 7];
                let mut state = State::new(&[], Writer::new(&mut output[1..6]));
                // SAFETY: the initialized window and padding remain live and disjoint from output.
                state.window = unsafe {
                    super::super::Window::from_raw_parts(storage[1..].as_mut_ptr(), size + 64)
                };
                let history = [1, 2, 3, 4, 5, 6, 7, 8, 9];
                state.window.append_without_checksum(&history);
                for byte in [41, 42, 43] {
                    state.writer.push(byte);
                }
                state.checksum = 31;
                state.total = 23;
                state.mode = Mode::CopyBlock;
                state.append_output_history(written);
                let mut saved = [MaybeUninit::<u8>::uninit(); 8];
                let count = state.window.copy_history(&mut saved);
                let actual: Vec<_> = saved[..count]
                    .iter()
                    // SAFETY: copy_history initializes exactly the returned prefix.
                    .map(|byte| unsafe { byte.assume_init() })
                    .collect();
                let mut expected = history.to_vec();
                expected.extend_from_slice(&[41, 42, 43][..written]);
                assert_eq!(actual, expected[expected.len() - size..]);
                assert_eq!((state.checksum, state.total), (31, 23));
                assert!(matches!(state.mode, Mode::CopyBlock));
                assert_eq!(state.writer.filled(), &[41, 42, 43]);
                assert_eq!(storage[0], 0xa5);
                assert!(storage[1 + size..].iter().all(|&byte| byte == 0xa5));
                assert_eq!(output, [0xa5, 41, 42, 43, 0xa5, 0xa5, 0xa5]);
            }
        }
    }

    #[test]
    fn stream_length_publishes_resume_rejection_and_completion() {
        for (input, wrap, expected) in [
            (&[3, 0, 0][..], 5, ReturnCode::Ok),
            (&[3, 0, 0, 0, 0x5a][..], 5, ReturnCode::StreamEnd),
            (&[9, 0, 0, 0, 0x5a][..], 5, ReturnCode::DataError),
            (&[9, 0, 0, 0, 0x5a][..], 1, ReturnCode::StreamEnd),
        ] {
            let mut output = [0xa5; 3];
            let mut state = State::new(input, Writer::new(&mut output[1..2]));
            state.wrap = wrap;
            state.gzip_flags = 1;
            state.total = 3;
            state.checksum = 123;
            state.error_message = Some("previous\0");
            assert_eq!(state.finish_stream_length(), expected);
            assert!(match expected {
                ReturnCode::Ok => matches!(state.mode, Mode::Length),
                ReturnCode::DataError => matches!(state.mode, Mode::Bad),
                _ => matches!(state.mode, Mode::Done),
            });
            assert_eq!(
                state.error_message,
                if expected == ReturnCode::DataError {
                    Some("incorrect length check\0")
                } else {
                    Some("previous\0")
                }
            );
            assert_eq!(
                state.bit_reader.as_slice(),
                if input.len() < 4 {
                    &[][..]
                } else {
                    &[0x5a][..]
                }
            );
            assert_eq!(
                state.bit_reader.bits_in_buffer(),
                match expected {
                    ReturnCode::Ok => 24,
                    ReturnCode::DataError => 32,
                    _ => 0,
                }
            );
            assert_eq!(state.checksum, 123);
            assert_eq!(state.total, 3);
            assert_eq!(state.writer.len(), 0);
            assert_eq!(output, [0xa5; 3]);
        }
    }

    #[test]
    fn stream_length_raw_and_non_gzip_preserve_cached_input() {
        for (wrap, gzip_flags) in [(0, 0), (0, 1), (1, 0), (5, 0)] {
            let input = [0xff, 0x5a];
            let mut output = [0xa5];
            let mut state = State::new(&input, Writer::new(&mut output));
            state.wrap = wrap;
            state.gzip_flags = gzip_flags;
            state.bit_reader.need_bits(8).unwrap();
            state.bit_reader.drop_bits(3);
            state.error_message = Some("previous\0");
            assert_eq!(state.finish_stream_length(), ReturnCode::StreamEnd);
            assert!(matches!(state.mode, Mode::Done));
            assert_eq!(state.bit_reader.as_slice(), &[0x5a]);
            assert_eq!(
                (state.bit_reader.hold(), state.bit_reader.bits_in_buffer()),
                (31, 5)
            );
            assert_eq!(state.error_message, Some("previous\0"));
            assert_eq!(state.writer.len(), 0);
            assert_eq!(output, [0xa5]);
        }
    }
}
