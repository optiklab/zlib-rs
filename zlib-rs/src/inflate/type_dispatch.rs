use super::{header_state::Codes, Mode, State, Table};
use crate::{InflateFlush, ReturnCode};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_verify)]
#[derive(Clone, Copy)]
pub(super) enum TypeAction {
    Advance { next: Mode, last: bool },
    NeedHeader,
    YieldFixed { last: bool },
    InvalidType,
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(super) enum TypeStep {
    Next(Mode),
    Return(ReturnCode),
}

#[cfg(verus_keep_ghost)]
verus! {
// RFC mapping: DEFLATE (RFC 1951), section 3.2.3 (BFINAL and BTYPE).
// Models block-type selection and rejection of reserved BTYPE=11. Flush yields and parser modes are
// internal API behavior.
pub(super) open spec fn action(
    was_last: bool, flush: InflateFlush, header: Option<(bool, u8)>,
) -> TypeAction {
    if was_last {
        TypeAction::Advance { next: Mode::Check, last: true }
    } else {
        match header {
            None => TypeAction::NeedHeader,
            Some((last, kind)) => match kind {
                0 => TypeAction::Advance { next: Mode::Stored, last },
                1 => if flush == InflateFlush::Trees {
                    TypeAction::YieldFixed { last }
                } else { TypeAction::Advance { next: Mode::Len_, last } },
                2 => TypeAction::Advance { next: Mode::Table, last },
                _ => TypeAction::InvalidType,
            },
        }
    }
}
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl State<'_> {
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures final(self).same_control_payload(old(self)),
            final(self).error_message == if matches!(action, TypeAction::InvalidType) {
                Some("invalid block type\0")
            } else { old(self).error_message },
            match action {
                TypeAction::Advance { next, .. } => result == TypeStep::Next(next)
                    && *final(self) == *old(self),
                TypeAction::NeedHeader => result == TypeStep::Return(ReturnCode::Ok)
                    && final(self).mode == Mode::TypeDo,
                TypeAction::YieldFixed { .. } => result == TypeStep::Return(ReturnCode::Ok)
                    && final(self).mode == Mode::Len_,
                TypeAction::InvalidType => result == TypeStep::Return(ReturnCode::DataError)
                    && final(self).mode == Mode::Bad,
            },
    ))]
    pub(super) fn finish_type_action(&mut self, action: TypeAction) -> TypeStep {
        match action {
            TypeAction::Advance { next, .. } => TypeStep::Next(next),
            TypeAction::NeedHeader => {
                TypeStep::Return(self.publish_dispatch(Mode::TypeDo, ReturnCode::Ok))
            }
            TypeAction::YieldFixed { .. } => {
                let result = self.inflate_leave(ReturnCode::Ok);
                TypeStep::Return(self.publish_dispatch(Mode::Len_, result))
            }
            TypeAction::InvalidType => {
                let result = self.bad("invalid block type\0");
                TypeStep::Return(self.publish_dispatch(Mode::Bad, result))
            }
        }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(self).bit_reader.cache_valid(),
        ensures
            final(self).same_non_stored_table_context(old(self)),
            final(self).writer == old(self).writer, final(self).length == old(self).length,
            !matches!(result, TypeAction::Advance { next: Mode::Len_, .. } | TypeAction::YieldFixed { .. })
                ==> final(self).len_table == old(self).len_table && final(self).dist_table == old(self).dist_table,
            final(self).bit_reader.cache_valid(),
            old(self).bit_reader.clean_cache() ==> final(self).bit_reader.clean_cache(),
            final(self).bit_reader.original_input() == old(self).bit_reader.original_input(),
            final(self).bit_reader.pointer().addr() == old(self).bit_reader.pointer().addr() as int
                + old(self).bit_reader.remaining() - final(self).bit_reader.remaining(),
            final(self).bit_reader.remaining() <= old(self).bit_reader.remaining(),
            old(self).bit_reader.remaining() - final(self).bit_reader.remaining() <= 1,
            final(self).bit_reader.consumed() == old(self).bit_reader.consumed()
                + old(self).bit_reader.remaining() - final(self).bit_reader.remaining(),
            final(self).bit_reader.source() == old(self).bit_reader.source().skip(
                old(self).bit_reader.remaining() as int - final(self).bit_reader.remaining()),
            old(self).bit_reader.count() <= 32 ==> final(self).bit_reader.count() <= 32,
            result == action(old(self).flags.0 & 1 != 0, old(self).flush,
                crate::block_start_specs::outcome(
                    crate::bit_specs::buffered_bits(old(self).bit_reader.word(), old(self).bit_reader.count())
                        + crate::bit_specs::input_bits(old(self).bit_reader.source()))),
            old(self).flags.0 & 1 != 0 ==> final(self).same_non_stored_io(old(self))
                && final(self).bit_reader.pointer() == old(self).bit_reader.pointer()
                && final(self).bit_reader.remaining() == old(self).bit_reader.remaining()
                && final(self).bit_reader.source() == old(self).bit_reader.source()
                && final(self).bit_reader.count() == old(self).bit_reader.count() as int
                    - old(self).bit_reader.count() as int % 8
                && crate::bit_specs::buffered_bits(final(self).bit_reader.word(), final(self).bit_reader.count())
                    == crate::bit_specs::buffered_bits(old(self).bit_reader.word(), old(self).bit_reader.count())
                        .skip(old(self).bit_reader.count() as int % 8),
            old(self).flags.0 & 1 == 0 ==> {
                let header = crate::block_start_specs::outcome(
                    crate::bit_specs::buffered_bits(old(self).bit_reader.word(), old(self).bit_reader.count())
                        + crate::bit_specs::input_bits(old(self).bit_reader.source()));
                &&& final(self).flags.0 == match header {
                    None => old(self).flags.0,
                    Some((last, _)) => if last { old(self).flags.0 | 1 } else { old(self).flags.0 & !1u8 },
                }

                &&& final(self).bit_reader.count() == old(self).bit_reader.count() as int
                    + 8 * (old(self).bit_reader.remaining() as int - final(self).bit_reader.remaining())
                    - if header.is_some() { 3int } else { 0int }
                &&& crate::bit_specs::buffered_bits(final(self).bit_reader.word(), final(self).bit_reader.count())
                    + crate::bit_specs::input_bits(final(self).bit_reader.source())
                    == (crate::bit_specs::buffered_bits(old(self).bit_reader.word(), old(self).bit_reader.count())
                        + crate::bit_specs::input_bits(old(self).bit_reader.source()))
                        .skip(if header.is_some() { 3int } else { 0int })
                &&& match header {
                    Some((_, 1)) => final(self).len_table == Table { codes: Codes::Fixed, bits: 9 }
                        && final(self).dist_table == Table { codes: Codes::Fixed, bits: 5 },
                    _ => final(self).len_table == old(self).len_table
                        && final(self).dist_table == old(self).dist_table,
                }
                &&& header.is_none() ==> final(self).bit_reader.count() < 3
                    && final(self).bit_reader.remaining() == 0
            },
    ))]
    pub(super) fn advance_block_type(&mut self) -> TypeAction {
        #[cfg(verus_keep_ghost)]
        proof_decl! { let ghost initial = *self; }
        if self.align_last_block() {
            return TypeAction::Advance {
                next: Mode::Check,
                last: true,
            };
        }
        let (last, kind) = match self.read_block_header() {
            Some(header) => header,
            None => return TypeAction::NeedHeader,
        };
        self.bit_reader.drop_bits(2);
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(crate::bit_specs::buffered_bits(self.bit_reader.word(), self.bit_reader.count())
                + crate::bit_specs::input_bits(self.bit_reader.source())
                =~= (crate::bit_specs::buffered_bits(initial.bit_reader.word(), initial.bit_reader.count())
                    + crate::bit_specs::input_bits(initial.bit_reader.source())).skip(1).skip(2));
            assert((crate::bit_specs::buffered_bits(initial.bit_reader.word(), initial.bit_reader.count())
                + crate::bit_specs::input_bits(initial.bit_reader.source())).skip(1).skip(2)
                =~= (crate::bit_specs::buffered_bits(initial.bit_reader.word(), initial.bit_reader.count())
                    + crate::bit_specs::input_bits(initial.bit_reader.source())).skip(3));
        }
        match kind {
            0b00 => TypeAction::Advance {
                next: Mode::Stored,
                last,
            },
            0b01 => {
                self.len_table = Table {
                    codes: Codes::Fixed,
                    bits: 9,
                };
                self.dist_table = Table {
                    codes: Codes::Fixed,
                    bits: 5,
                };
                if matches!(self.flush, InflateFlush::Trees) {
                    TypeAction::YieldFixed { last }
                } else {
                    TypeAction::Advance {
                        next: Mode::Len_,
                        last,
                    }
                }
            }
            0b10 => TypeAction::Advance {
                next: Mode::Table,
                last,
            },
            0b11 => TypeAction::InvalidType,
            _ => unreachable!("block header type is limited to two bits"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inflate::{state::Flags, writer::Writer};

    #[test]
    fn type_dispatch_preserves_block_kinds_and_fixed_tree_yield() {
        for flush in [
            InflateFlush::NoFlush,
            InflateFlush::SyncFlush,
            InflateFlush::Finish,
            InflateFlush::Block,
            InflateFlush::Trees,
        ] {
            for tag in 0..8u8 {
                let input = [tag | 0xa0, 0x5a];
                let mut output = [0xa5; 3];
                let mut state = State::new(&input, Writer::new(&mut output[1..2]));
                state.flush = flush;
                state.flags = Flags(6);
                state.mode = Mode::TypeDo;
                state.checksum = 123;
                state.len_table = Table {
                    codes: Codes::Len,
                    bits: 7,
                };
                state.dist_table = Table {
                    codes: Codes::Dist,
                    bits: 4,
                };
                let last = tag & 1 != 0;
                let kind = tag >> 1;
                let action = state.advance_block_type();
                assert!(match (kind, action) {
                    (
                        0,
                        TypeAction::Advance {
                            next: Mode::Stored,
                            last: actual,
                        },
                    )
                    | (
                        2,
                        TypeAction::Advance {
                            next: Mode::Table,
                            last: actual,
                        },
                    ) => actual == last,
                    (
                        1,
                        TypeAction::Advance {
                            next: Mode::Len_,
                            last: actual,
                        },
                    ) => !matches!(flush, InflateFlush::Trees) && actual == last,
                    (1, TypeAction::YieldFixed { last: actual }) =>
                        matches!(flush, InflateFlush::Trees) && actual == last,
                    (3, TypeAction::InvalidType) => true,
                    _ => false,
                });
                if kind == 1 {
                    assert!(matches!(state.len_table.codes, Codes::Fixed));
                    assert!(matches!(state.dist_table.codes, Codes::Fixed));
                    assert_eq!((state.len_table.bits, state.dist_table.bits), (9, 5));
                } else {
                    assert!(matches!(state.len_table.codes, Codes::Len));
                    assert!(matches!(state.dist_table.codes, Codes::Dist));
                    assert_eq!((state.len_table.bits, state.dist_table.bits), (7, 4));
                }
                assert_eq!(state.flags.0, 6 | (tag & 1));
                assert_eq!(state.bit_reader.as_slice(), &[0x5a]);
                assert_eq!(
                    (state.bit_reader.hold(), state.bit_reader.bits_in_buffer()),
                    (20, 5)
                );
                assert_eq!(state.checksum, 123);
                assert!(matches!(state.mode, Mode::TypeDo));
                assert!(state.error_message.is_none());
                match (kind, state.finish_type_action(action)) {
                    (0, TypeStep::Next(Mode::Stored))
                    | (2, TypeStep::Next(Mode::Table))
                    | (1, TypeStep::Next(Mode::Len_)) => {
                        assert!(matches!(state.mode, Mode::TypeDo));
                        assert!(state.error_message.is_none());
                    }
                    (1, TypeStep::Return(ReturnCode::Ok)) => {
                        assert_eq!(flush, InflateFlush::Trees);
                        assert!(matches!(state.mode, Mode::Len_));
                        assert!(state.error_message.is_none());
                    }
                    (3, TypeStep::Return(ReturnCode::DataError)) => {
                        assert!(matches!(state.mode, Mode::Bad));
                        assert_eq!(state.error_message, Some("invalid block type\0"));
                    }
                    _ => panic!("type disposition must preserve the decoded branch"),
                }
                assert_eq!(state.writer.len(), 0);
                assert_eq!(output, [0xa5; 3]);
            }
        }
    }

    #[test]
    fn type_dispatch_preserves_partial_headers_and_aligns_final_cache_only() {
        for count in 0..3 {
            let mut output = [];
            let mut state = State::new(&[0xff], Writer::new(&mut output));
            state.bit_reader.need_bits(8).unwrap();
            state.bit_reader.drop_bits(8 - count);
            let action = state.advance_block_type();
            assert!(matches!(action, TypeAction::NeedHeader));
            assert!(matches!(
                state.finish_type_action(action),
                TypeStep::Return(ReturnCode::Ok)
            ));
            assert!(matches!(state.mode, Mode::TypeDo));
            assert_eq!(state.bit_reader.bits_in_buffer(), count);
            assert_eq!(state.bit_reader.hold(), (1 << count) - 1);
            assert_eq!(state.flags.0, Flags::SANE.0);
        }
        for count in 0..=32u8 {
            let mut output = [0xa5];
            let input = [0xff; 5];
            let mut state = State::new(&input, Writer::new(&mut output));
            state.flags = Flags(7);
            state.bit_reader.need_bits(count as usize).unwrap();
            let excess = state.bit_reader.bits_in_buffer() - count;
            state.bit_reader.drop_bits(excess);
            let remaining = state.bit_reader.as_slice();
            let hold = state.bit_reader.hold();
            assert!(matches!(
                state.advance_block_type(),
                TypeAction::Advance {
                    next: Mode::Check,
                    last: true
                }
            ));
            assert_eq!(state.bit_reader.as_slice(), remaining);
            assert_eq!(state.bit_reader.bits_in_buffer(), count - count % 8);
            assert_eq!(state.bit_reader.hold(), hold >> (count % 8));
            assert_eq!(state.flags.0, 7);
            assert_eq!(state.writer.len(), 0);
            assert_eq!(output, [0xa5]);
        }
    }
}
