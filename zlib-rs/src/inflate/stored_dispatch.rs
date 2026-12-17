use super::{stored_start::StoredOutcome, type_dispatch::TypeStep, Mode, State};
#[cfg(not(verus_keep_ghost))]
use crate::traceln;
use crate::{InflateFlush, ReturnCode};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_verify)]
#[derive(Clone, Copy)]
pub(super) enum StoredAction {
    Advance(Mode),
    NeedHeader,
    InvalidLength,
    Yield,
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(super) enum StoredStep {
    Next(Mode),
    Return(ReturnCode),
}

#[cfg(verus_keep_ghost)]
verus! {
// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (block dispatch and stored bytes).
// Internal termination measure for control steps that consume no input.
pub(super) open spec fn control_rank(mode: Mode) -> nat {
    match mode {
        Mode::CopyBlock => 3,
        Mode::Type => 2,
        Mode::TypeDo => 1,
        _ => 0,
    }
}

pub(super) struct ControlResult {
    pub(super) step: TypeStep,
    pub(super) published: Mode,
    pub(super) last: bool,
    pub(super) length: nat,
    pub(super) input: Seq<bool>,
    pub(super) output: Seq<bool>,
    pub(super) error: Option<&'static str>,
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (block dispatch and stored bytes).
// Internal result constructor for a control exit with no new output.
pub(super) open spec fn control_exit(
    step: TypeStep, published: Mode, last: bool, length: nat, input: Seq<bool>,
) -> ControlResult {
    ControlResult { step, published, last, length, input, output: Seq::empty(), error: None }
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (block dispatch and stored bytes).
// Internal error result for invalid BTYPE or LEN/NLEN. The Mode::Bad state and return code are
// implementation choices.
pub(super) open spec fn control_error(
    message: &'static str, last: bool, length: nat, input: Seq<bool>,
) -> ControlResult {
    ControlResult { error: Some(message),
        ..control_exit(TypeStep::Return(ReturnCode::DataError), Mode::Bad, last, length, input) }
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (block dispatch and stored bytes).
// Internal composition helper that prepends copied bytes to a later control result.
pub(super) open spec fn with_output(prefix: Seq<bool>, result: ControlResult) -> ControlResult {
    ControlResult { output: prefix + result.output, ..result }
}

proof fn with_output_compose(prefix: Seq<bool>, middle: Seq<bool>, result: ControlResult)
    ensures with_output(prefix, with_output(middle, result)) == with_output(prefix + middle, result),
{
    assert(prefix + (middle + result.output) =~= (prefix + middle) + result.output);
}

#[verifier::opaque]
// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (block dispatch and stored bytes).
// Models BFINAL/BTYPE dispatch, stored alignment, LEN/NLEN validation, and copying. Input/output
// pauses and flush modes are internal API behavior.
pub(super) open spec fn control_run(
    mode: Mode, flush: InflateFlush, last: bool, input: Seq<bool>, length: nat, capacity: nat,
) -> ControlResult
    decreases input.len(), control_rank(mode),
{
    match mode {
        Mode::Type => if matches!(flush, InflateFlush::Block | InflateFlush::Trees) {
            control_exit(TypeStep::Return(ReturnCode::Ok), Mode::Type, last, length, input)
        } else {
            control_run(Mode::TypeDo, flush, last, input, length, capacity)
        },
        Mode::TypeDo => if last {
            control_exit(TypeStep::Next(Mode::Check), Mode::TypeDo, last, length,
                input.skip((input.len() % 8) as int))
        } else {
            match crate::block_start_specs::outcome(input) {
                None => control_exit(TypeStep::Return(ReturnCode::Ok), Mode::TypeDo, last, length, input),
                Some((next_last, kind)) => {
                    let rest = input.skip(3);
                    match kind {
                        0 => control_run(Mode::Stored, flush, next_last, rest, length, capacity),
                        1 => control_exit(
                            if flush == InflateFlush::Trees { TypeStep::Return(ReturnCode::Ok) }
                                else { TypeStep::Next(Mode::Len_) },
                            Mode::Len_, next_last, length, rest),
                        2 => control_exit(TypeStep::Next(Mode::Table), Mode::TypeDo, next_last, length, rest),
                        _ => control_error("invalid block type\0", next_last, length, rest),
                    }
                },
            }
        },
        Mode::Stored => {
            let skip = input.len() % 8;
            match crate::stored_start_specs::outcome(input, skip) {
                StoredOutcome::NeedInput => control_exit(
                    TypeStep::Return(ReturnCode::Ok), Mode::Stored, last, length, input.skip(skip as int)),
                StoredOutcome::InvalidLength => control_error(
                    "invalid stored block lengths\0", last, length, input.skip(skip as int)),
                StoredOutcome::Length(parsed) => {
                    let rest = input.skip(skip as int + 32);
                    if flush == InflateFlush::Trees {
                        control_exit(TypeStep::Return(ReturnCode::Ok), Mode::CopyBlock, last, parsed as nat, rest)
                    } else {
                        control_run(Mode::CopyBlock, flush, last, rest, parsed as nat, capacity)
                    }
                },
            }
        },
        Mode::CopyBlock => {
            let copied = vstd::math::min(length as int,
                vstd::math::min((input.len() / 8) as int, capacity as int)) as nat;
            let rest = input.skip(8 * copied as int);
            let next = if copied == length {
                control_run(Mode::Type, flush, last, rest, 0, (capacity - copied) as nat)
            } else {
                control_exit(TypeStep::Return(ReturnCode::Ok), Mode::CopyBlock, last,
                    (length - copied) as nat, rest)
            };
            with_output(input.take(8 * copied as int), next)
        },
        _ => control_exit(TypeStep::Next(mode), mode, last, length, input),
    }
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (block dispatch and stored bytes).
// Models cached bits followed by unread input bytes for block parsing.
pub(super) open spec fn control_input(state: &State<'_>) -> Seq<bool> {
    crate::bit_specs::buffered_bits(state.bit_reader.word(), state.bit_reader.count())
        + crate::bit_specs::input_bits(state.bit_reader.source())
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 3.2.4 (block dispatch and stored bytes).
// Applies the abstract block-control model to the current reader, flags, remaining length, and
// output capacity.
pub(super) open spec fn control_state(state: &State<'_>, mode: Mode) -> ControlResult {
    control_run(mode, state.flush, state.flags.0 & 1 != 0, control_input(state),
        state.length as nat, (state.writer.capacity_spec() - state.writer.filled_spec()) as nat)
}

pub(super) proof fn control_type_step(flush: InflateFlush, last: bool, input: Seq<bool>, length: nat, capacity: nat)
    ensures control_run(Mode::Type, flush, last, input, length, capacity)
        == if matches!(flush, InflateFlush::Block | InflateFlush::Trees) {
            control_exit(TypeStep::Return(ReturnCode::Ok), Mode::Type, last, length, input)
        } else { control_run(Mode::TypeDo, flush, last, input, length, capacity) },
{
    reveal(control_run);
}

pub(super) proof fn control_tag_step(
    flush: InflateFlush, last: bool, input: Seq<bool>, length: nat, capacity: nat,
    action: super::type_dispatch::TypeAction, next_last: bool, rest: Seq<bool>,
)
    requires
        action == super::type_dispatch::action(last, flush, crate::block_start_specs::outcome(input)),
        rest == input.skip(if last { (input.len() % 8) as int }
            else if crate::block_start_specs::outcome(input).is_some() { 3int } else { 0int }),
        next_last == if last { true } else {
            match crate::block_start_specs::outcome(input) { Some((value, _)) => value, _ => false }
        },
    ensures control_run(Mode::TypeDo, flush, last, input, length, capacity) == match action {
        super::type_dispatch::TypeAction::Advance { next: Mode::Stored, .. } =>
            control_run(Mode::Stored, flush, next_last, rest, length, capacity),
        super::type_dispatch::TypeAction::Advance { next, .. } =>
            control_exit(TypeStep::Next(next), if next == Mode::Len_ { Mode::Len_ } else { Mode::TypeDo },
                next_last, length, rest),
        super::type_dispatch::TypeAction::NeedHeader =>
            control_exit(TypeStep::Return(ReturnCode::Ok), Mode::TypeDo, next_last, length, rest),
        super::type_dispatch::TypeAction::YieldFixed { .. } =>
            control_exit(TypeStep::Return(ReturnCode::Ok), Mode::Len_, next_last, length, rest),
        super::type_dispatch::TypeAction::InvalidType =>
            control_error("invalid block type\0", next_last, length, rest),
    },
{
    reveal(control_run);
    assert(input.skip(0) =~= input);
}

pub(super) proof fn control_stored_step(
    mode: Mode, flush: InflateFlush, last: bool, input: Seq<bool>, length: nat, capacity: nat,
    action: StoredAction, remaining: nat, rest: Seq<bool>,
)
    requires
        matches!(mode, Mode::Stored | Mode::CopyBlock),
        mode == Mode::Stored ==> match crate::stored_start_specs::outcome(input, input.len() % 8) {
            StoredOutcome::NeedInput => action == StoredAction::NeedHeader && remaining == length
                && rest == input.skip((input.len() % 8) as int),
            StoredOutcome::InvalidLength => action == StoredAction::InvalidLength && remaining == length
                && rest == input.skip((input.len() % 8) as int),
            StoredOutcome::Length(parsed) => remaining == parsed
                && rest == input.skip((input.len() % 8) as int + 32)
                && action == if flush == InflateFlush::Trees { StoredAction::Yield }
                    else { StoredAction::Advance(Mode::CopyBlock) },
        },
        mode == Mode::CopyBlock ==> {
            let copied = vstd::math::min(length as int,
                vstd::math::min((input.len() / 8) as int, capacity as int)) as nat;
            &&& remaining == length - copied
            &&& rest == input.skip(8 * copied as int)
            &&& action == if remaining == 0 { StoredAction::Advance(Mode::Type) } else { StoredAction::Yield }
        },
    ensures {
        let copied = if mode == Mode::CopyBlock { (length - remaining) as nat } else { 0nat };
        control_run(mode, flush, last, input, length, capacity) == with_output(input.take(8 * copied as int),
            match action {
                StoredAction::Advance(next) => control_run(next, flush, last, rest, remaining, (capacity - copied) as nat),
                StoredAction::NeedHeader => control_exit(TypeStep::Return(ReturnCode::Ok), Mode::Stored, last, remaining, rest),
                StoredAction::InvalidLength => control_error("invalid stored block lengths\0", last, remaining, rest),
                StoredAction::Yield => control_exit(TypeStep::Return(ReturnCode::Ok), Mode::CopyBlock, last, remaining, rest),
            })
    },
{
    reveal(control_run);
    assert(input.take(0) =~= Seq::<bool>::empty());
}
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl State<'_> {
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires matches!(entry_mode, Mode::Type | Mode::TypeDo | Mode::Stored | Mode::CopyBlock),
            old(self).bit_reader.cache_valid(), old(self).bit_reader.clean_cache(),
            old(self).bit_reader.count() <= 32, old(self).writer.valid(),
            entry_mode == Mode::CopyBlock ==> old(self).bit_reader.count() == 0,
        ensures final(self).same_non_stored_control_context(old(self)),
            result == TypeStep::Next(Mode::Len_)
                || result == TypeStep::Return(ReturnCode::Ok) && final(self).mode == Mode::Len_
                || final(self).len_table == old(self).len_table && final(self).dist_table == old(self).dist_table,
            final(self).flags.0 & !1u8 == old(self).flags.0 & !1u8,
            final(self).bit_reader.cache_valid(), final(self).bit_reader.clean_cache(),
            final(self).bit_reader.count() <= 32,
            matches!(result, TypeStep::Return(ReturnCode::Ok)) ==> {
                &&& final(self).mode == Mode::TypeDo ==> final(self).bit_reader.count() < 3
                    && final(self).bit_reader.remaining() == 0
                &&& final(self).mode == Mode::Stored ==> final(self).bit_reader.count() < 32
                    && final(self).bit_reader.remaining() == 0
                &&& final(self).mode == Mode::CopyBlock ==> final(self).bit_reader.count() == 0
            },
            matches!(result, TypeStep::Next(Mode::Check))
                && (old(self).flags.0 & 1 == 0 || matches!(entry_mode, Mode::Stored | Mode::CopyBlock))
                ==> final(self).bit_reader.count() == 0,
            matches!(result, TypeStep::Return(ReturnCode::DataError))
                && final(self).error_message == Some("invalid stored block lengths\0")
                ==> final(self).bit_reader.count() == 32,
            final(self).bit_reader.original_input() == old(self).bit_reader.original_input(),
            final(self).bit_reader.remaining() <= old(self).bit_reader.remaining(),
            final(self).bit_reader.pointer().addr() == old(self).bit_reader.pointer().addr() as int
                + old(self).bit_reader.remaining() - final(self).bit_reader.remaining(),
            final(self).bit_reader.consumed() == old(self).bit_reader.consumed()
                + old(self).bit_reader.remaining() - final(self).bit_reader.remaining(),
            final(self).bit_reader.source() == old(self).bit_reader.source().skip(
                old(self).bit_reader.remaining() as int - final(self).bit_reader.remaining()),
            final(self).writer.valid(),
            final(self).writer.pointer_spec() == old(self).writer.pointer_spec(),
            final(self).writer.capacity_spec() == old(self).writer.capacity_spec(),
            final(self).writer.released() == old(self).writer.released(),
            final(self).writer.filled_spec() >= old(self).writer.filled_spec(),
            final(self).writer.filled_spec() == old(self).writer.filled_spec()
                ==> final(self).writer == old(self).writer,
            final(self).writer.bytes().take(old(self).writer.filled_spec() as int) == old(self).writer.bytes(),
            final(self).writer.contents().skip(final(self).writer.filled_spec() as int)
                == old(self).writer.contents().skip(final(self).writer.filled_spec() as int),
            {
                let expected = control_state(old(self), entry_mode);
                &&& result == expected.step
                &&& (final(self).flags.0 & 1 != 0) == expected.last
                &&& final(self).length == expected.length
                &&& final(self).error_message == if expected.error.is_some() {
                    expected.error
                } else { old(self).error_message }
                &&& control_input(final(self)) == expected.input
                &&& crate::bit_specs::input_bits(final(self).writer.bytes())
                    == crate::bit_specs::input_bits(old(self).writer.bytes()) + expected.output
                &&& match result {
                    TypeStep::Return(_) => final(self).mode == expected.published,
                    _ => true,
                }
            },
            match result {
                TypeStep::Next(next) => matches!(next, Mode::Check | Mode::Len_ | Mode::Table)
                    && final(self).mode == old(self).mode
                    && final(self).error_message == old(self).error_message,
                TypeStep::Return(code) => if code == ReturnCode::DataError {
                    final(self).mode == Mode::Bad
                    && (final(self).error_message == Some("invalid block type\0")
                        || final(self).error_message == Some("invalid stored block lengths\0"))
                } else {
                    code == ReturnCode::Ok
                    && (final(self).mode == Mode::Type || final(self).mode == Mode::TypeDo
                        || final(self).mode == Mode::Stored || final(self).mode == Mode::CopyBlock
                        || final(self).mode == Mode::Len_)
                    && final(self).error_message == old(self).error_message
                },
            },
    ))]
    #[cfg_attr(verus_keep_ghost, verifier::spinoff_prover)]
    #[cfg_attr(verus_keep_ghost, verifier::rlimit(40))]
    pub(super) fn dispatch_stored_modes(&mut self, entry_mode: Mode) -> TypeStep {
        let mut mode = entry_mode;
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost initial = *self;
            let ghost expected = with_output(crate::bit_specs::input_bits(self.writer.bytes()),
                control_state(self, mode));
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            self.bit_reader.input_frame();
            self.writer.storage_len();
            assert(self.bit_reader.source().skip(0) =~= self.bit_reader.source());
            assert(self.writer.bytes().take(self.writer.filled_spec() as int) =~= self.writer.bytes());
        }
        #[cfg_attr(verus_keep_ghost, verus_spec(
            invariant
                initial == *old(self),
                expected == with_output(crate::bit_specs::input_bits(initial.writer.bytes()),
                    control_state(&initial, entry_mode)),
                initial.bit_reader.source().len() == initial.bit_reader.remaining(),
                initial.writer.contents().len() == initial.writer.capacity_spec(),
                matches!(mode, Mode::Type | Mode::TypeDo | Mode::Stored | Mode::CopyBlock),
                self.same_non_stored_control_context(&initial),
                self.mode == initial.mode, self.error_message == initial.error_message,
                self.len_table == initial.len_table, self.dist_table == initial.dist_table,
                self.flags.0 & !1u8 == initial.flags.0 & !1u8,
                self.bit_reader.cache_valid(), self.bit_reader.clean_cache(), self.bit_reader.count() <= 32,
                mode == Mode::CopyBlock ==> self.bit_reader.count() == 0,
                matches!(mode, Mode::Type | Mode::TypeDo) && self.flags.0 & 1 != 0 ==>
                    self.bit_reader.count() == 0
                        || initial.flags.0 & 1 != 0 && matches!(entry_mode, Mode::Type | Mode::TypeDo),
                self.bit_reader.original_input() == initial.bit_reader.original_input(),
                self.bit_reader.remaining() <= initial.bit_reader.remaining(),
                self.bit_reader.pointer().addr() == initial.bit_reader.pointer().addr() as int
                    + initial.bit_reader.remaining() - self.bit_reader.remaining(),
                self.bit_reader.consumed() == initial.bit_reader.consumed()
                    + initial.bit_reader.remaining() - self.bit_reader.remaining(),
                self.bit_reader.source() == initial.bit_reader.source().skip(
                    initial.bit_reader.remaining() as int - self.bit_reader.remaining()),
                self.bit_reader.source().len() == self.bit_reader.remaining(),
                self.writer.valid(),
                self.writer.contents().len() == self.writer.capacity_spec(),
                self.writer.pointer_spec() == initial.writer.pointer_spec(),
                self.writer.capacity_spec() == initial.writer.capacity_spec(),
                self.writer.released() == initial.writer.released(),
                self.writer.filled_spec() >= initial.writer.filled_spec(),
                self.writer.filled_spec() == initial.writer.filled_spec() ==> self.writer == initial.writer,
                self.writer.bytes().take(initial.writer.filled_spec() as int) == initial.writer.bytes(),
                self.writer.contents().skip(self.writer.filled_spec() as int)
                    == initial.writer.contents().skip(self.writer.filled_spec() as int),
                expected == with_output(crate::bit_specs::input_bits(self.writer.bytes()), control_state(self, mode)),
            decreases self.bit_reader.remaining() as int * 8 + self.bit_reader.count() as int, control_rank(mode),
        ))]
        loop {
            #[cfg(verus_keep_ghost)]
            proof_decl! { let ghost before = *self; }
            #[cfg(verus_keep_ghost)]
            proof! {
                assert(control_input(self).len() == self.bit_reader.count() as nat + 8 * self.bit_reader.remaining() as nat);
                assert(control_input(self).len() % 8 == self.bit_reader.count() as nat % 8);
            }
            mode = match mode {
                Mode::Type => {
                    #[cfg(verus_keep_ghost)]
                    proof! {
                        control_type_step(self.flush, self.flags.0 & 1 != 0, control_input(self),
                            self.length as nat, (self.writer.capacity_spec() - self.writer.filled_spec()) as nat);
                    }
                    match self.next_block_mode() {
                        Some(next) => next,
                        None => {
                            return TypeStep::Return(
                                self.publish_dispatch(Mode::Type, ReturnCode::Ok),
                            );
                        }
                    }
                }
                Mode::TypeDo => {
                    let action = self.advance_block_type();
                    #[cfg(verus_keep_ghost)]
                    proof! {
                        self.bit_reader.input_frame();
                        assert(self.bit_reader.source() =~= initial.bit_reader.source().skip(
                            initial.bit_reader.remaining() as int - before.bit_reader.remaining())
                            .skip(before.bit_reader.remaining() as int - self.bit_reader.remaining()));
                        assert(self.bit_reader.source() =~= initial.bit_reader.source().skip(
                            initial.bit_reader.remaining() as int - self.bit_reader.remaining()));
                        if before.flags.0 & 1 == 0 {
                            if let Some((last, _)) = crate::block_start_specs::outcome(control_input(&before)) {
                                let old_flags = before.flags.0;
                                let flags = self.flags.0;
                                assert((flags & 1 != 0) == last) by (bit_vector)
                                    requires flags == if last { old_flags | 1 } else { old_flags & !1u8 };
                                assert(flags & !1u8 == old_flags & !1u8) by (bit_vector)
                                    requires flags == if last { old_flags | 1 } else { old_flags & !1u8 };
                            }
                        } else {
                            assert(control_input(self) =~= control_input(&before)
                                .skip(before.bit_reader.count() as int % 8));
                        }
                        control_tag_step(before.flush, before.flags.0 & 1 != 0, control_input(&before),
                            before.length as nat, (before.writer.capacity_spec() - before.writer.filled_spec()) as nat,
                            action, self.flags.0 & 1 != 0, control_input(self));
                    }
                    #[cfg(not(verus_keep_ghost))]
                    match action {
                        super::type_dispatch::TypeAction::NeedHeader => {}
                        super::type_dispatch::TypeAction::YieldFixed { last: _last } => {
                            traceln!("inflate:     fixed codes block (last = {_last})");
                        }
                        super::type_dispatch::TypeAction::Advance { next, last: _last } => {
                            match next {
                                Mode::Stored => {
                                    traceln!("inflate:     stored block (last = {_last})")
                                }
                                Mode::Len_ => {
                                    traceln!("inflate:     fixed codes block (last = {_last})")
                                }
                                Mode::Table => {
                                    traceln!("inflate:     dynamic codes block (last = {_last})")
                                }
                                _ => {}
                            }
                        }
                        super::type_dispatch::TypeAction::InvalidType => {
                            traceln!("inflate:     invalid block type");
                        }
                    }
                    match self.finish_type_action(action) {
                        TypeStep::Next(Mode::Stored) => {
                            #[cfg(verus_keep_ghost)]
                            proof! {
                                assert(expected == with_output(crate::bit_specs::input_bits(self.writer.bytes()),
                                    control_state(self, Mode::Stored)));
                            }
                            Mode::Stored
                        }
                        step => return step,
                    }
                }
                Mode::Stored | Mode::CopyBlock => {
                    let action = self.advance_stored(mode);
                    #[cfg(verus_keep_ghost)]
                    proof! {
                        self.bit_reader.input_frame();
                        self.writer.storage_len();
                        assert(self.bit_reader.source() =~= initial.bit_reader.source().skip(
                            initial.bit_reader.remaining() as int - before.bit_reader.remaining())
                            .skip(before.bit_reader.remaining() as int - self.bit_reader.remaining()));
                        assert(self.bit_reader.source() =~= initial.bit_reader.source().skip(
                            initial.bit_reader.remaining() as int - self.bit_reader.remaining()));
                        assert(self.writer.bytes().take(initial.writer.filled_spec() as int) =~= initial.writer.bytes());
                        assert(before.writer.contents().skip(self.writer.filled_spec() as int)
                            =~= before.writer.contents().skip(before.writer.filled_spec() as int)
                                .skip(self.writer.filled_spec() as int - before.writer.filled_spec()));
                        assert(initial.writer.contents().skip(self.writer.filled_spec() as int)
                            =~= initial.writer.contents().skip(before.writer.filled_spec() as int)
                                .skip(self.writer.filled_spec() as int - before.writer.filled_spec()));
                        assert(self.writer.contents().skip(self.writer.filled_spec() as int)
                            =~= initial.writer.contents().skip(self.writer.filled_spec() as int));
                        if mode == Mode::CopyBlock {
                            let copied = before.length as int - self.length;
                            assert(control_input(&before) =~= crate::bit_specs::input_bits(before.bit_reader.source()));
                            assert(control_input(&before).take(8 * copied)
                                =~= crate::bit_specs::input_bits(before.bit_reader.source().take(copied)));
                            assert(crate::bit_specs::input_bits(self.writer.bytes())
                                =~= crate::bit_specs::input_bits(before.writer.bytes())
                                    + control_input(&before).take(8 * copied));
                            assert(control_input(self) =~= control_input(&before).skip(8 * copied));
                        }
                        control_stored_step(mode, before.flush, before.flags.0 & 1 != 0, control_input(&before),
                            before.length as nat, (before.writer.capacity_spec() - before.writer.filled_spec()) as nat,
                            action, self.length as nat, control_input(self));
                    }
                    #[cfg(not(verus_keep_ghost))]
                    if matches!(mode, Mode::Stored)
                        && matches!(action, StoredAction::Advance(_) | StoredAction::Yield)
                    {
                        traceln!("inflate:     stored length {}", self.length);
                    }
                    match self.finish_stored_action(mode, action) {
                        StoredStep::Next(next) => {
                            #[cfg(verus_keep_ghost)]
                            proof! {
                                let copied = if mode == Mode::CopyBlock {
                                    before.length as int - self.length
                                } else { 0int };
                                assert(control_input(&before).take(0) =~= Seq::<bool>::empty());
                                with_output_compose(crate::bit_specs::input_bits(before.writer.bytes()),
                                    control_input(&before).take(8 * copied), control_state(self, next));
                                assert(expected == with_output(crate::bit_specs::input_bits(self.writer.bytes()),
                                    control_state(self, next)));
                            }
                            next
                        }
                        StoredStep::Return(code) => return TypeStep::Return(code),
                    }
                }
                _ => unreachable!("stored controller requires a block-control mode"),
            };
            #[cfg(verus_keep_ghost)]
            proof! {
                self.bit_reader.input_frame();
                self.writer.storage_len();
                assert(self.bit_reader.source() =~= initial.bit_reader.source().skip(
                    initial.bit_reader.remaining() as int - self.bit_reader.remaining()));
                assert(self.writer.bytes().take(initial.writer.filled_spec() as int) =~= initial.writer.bytes());
                assert(self.writer.contents().skip(self.writer.filled_spec() as int)
                    =~= initial.writer.contents().skip(self.writer.filled_spec() as int));
            }
        }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires matches!(mode, Mode::Stored | Mode::CopyBlock),
        ensures final(self).same_control_payload(old(self)),
            final(self).error_message == if matches!(action, StoredAction::InvalidLength) {
                Some("invalid stored block lengths\0")
            } else { old(self).error_message },
            match action {
                StoredAction::Advance(next) => result == StoredStep::Next(next)
                    && *final(self) == *old(self),
                StoredAction::NeedHeader =>
                    result == StoredStep::Return(ReturnCode::Ok) && final(self).mode == mode,
                StoredAction::Yield =>
                    result == StoredStep::Return(ReturnCode::Ok) && final(self).mode == Mode::CopyBlock,
                StoredAction::InvalidLength =>
                    result == StoredStep::Return(ReturnCode::DataError) && final(self).mode == Mode::Bad,
            },
    ))]
    pub(super) fn finish_stored_action(&mut self, mode: Mode, action: StoredAction) -> StoredStep {
        match action {
            StoredAction::NeedHeader => {
                StoredStep::Return(self.publish_dispatch(mode, ReturnCode::Ok))
            }
            StoredAction::InvalidLength => {
                let result = self.bad("invalid stored block lengths\0");
                StoredStep::Return(self.publish_dispatch(Mode::Bad, result))
            }
            StoredAction::Yield => {
                let result = self.inflate_leave(ReturnCode::Ok);
                StoredStep::Return(self.publish_dispatch(Mode::CopyBlock, result))
            }
            StoredAction::Advance(next) => StoredStep::Next(next),
        }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(action =>
        requires
            matches!(mode, Mode::Stored | Mode::CopyBlock),
            old(self).bit_reader.cache_valid(), old(self).writer.valid(),
            matches!(mode, Mode::Stored) ==> old(self).bit_reader.count() <= 32,
            matches!(mode, Mode::CopyBlock) ==> old(self).bit_reader.clean_cache()
                && old(self).bit_reader.count() == 0,
        ensures
            final(self).same_non_stored_io(old(self)),
            final(self).bit_reader.cache_valid(),
            old(self).bit_reader.clean_cache() ==> final(self).bit_reader.clean_cache(),
            final(self).bit_reader.original_input() == old(self).bit_reader.original_input(),
            final(self).bit_reader.pointer().addr() == old(self).bit_reader.pointer().addr() as int
                + old(self).bit_reader.remaining() - final(self).bit_reader.remaining(),
            final(self).bit_reader.remaining() <= old(self).bit_reader.remaining(),
            final(self).bit_reader.consumed() == old(self).bit_reader.consumed()
                + old(self).bit_reader.remaining() - final(self).bit_reader.remaining(),
            final(self).bit_reader.source() == old(self).bit_reader.source().skip(
                old(self).bit_reader.remaining() as int - final(self).bit_reader.remaining()),
            final(self).writer.valid(),
            final(self).writer.pointer_spec() == old(self).writer.pointer_spec(),
            final(self).writer.capacity_spec() == old(self).writer.capacity_spec(),
            final(self).writer.released() == old(self).writer.released(),
            final(self).writer.filled_spec() == old(self).writer.filled_spec()
                ==> final(self).writer == old(self).writer,
            final(self).writer.contents().skip(final(self).writer.filled_spec() as int)
                == old(self).writer.contents().skip(final(self).writer.filled_spec() as int),
            matches!(mode, Mode::Stored)
                && matches!(action, StoredAction::NeedHeader | StoredAction::InvalidLength) ==>
                    final(self).bit_reader.count() == old(self).bit_reader.count() as int
                        - old(self).bit_reader.count() as int % 8
                        + 8 * (old(self).bit_reader.remaining() as int - final(self).bit_reader.remaining())
                    && final(self).bit_reader.count() % 8 == 0
                    && crate::bit_specs::buffered_bits(final(self).bit_reader.word(), final(self).bit_reader.count())
                        + crate::bit_specs::input_bits(final(self).bit_reader.source())
                        == (crate::bit_specs::buffered_bits(old(self).bit_reader.word(), old(self).bit_reader.count())
                            + crate::bit_specs::input_bits(old(self).bit_reader.source()))
                            .skip(old(self).bit_reader.count() as int % 8),
            matches!(mode, Mode::Stored) ==> final(self).writer == old(self).writer
                && old(self).bit_reader.remaining() - final(self).bit_reader.remaining() <= 4
                && match crate::stored_start_specs::outcome(
                    crate::bit_specs::buffered_bits(old(self).bit_reader.word(), old(self).bit_reader.count())
                        + crate::bit_specs::input_bits(old(self).bit_reader.source()),
                    old(self).bit_reader.count() as nat % 8) {
                    StoredOutcome::NeedInput => matches!(action, StoredAction::NeedHeader)
                        && final(self).length == old(self).length
                        && final(self).bit_reader.count() < 32 && final(self).bit_reader.remaining() == 0,
                    StoredOutcome::InvalidLength => matches!(action, StoredAction::InvalidLength)
                        && final(self).length == old(self).length && final(self).bit_reader.count() == 32,
                    StoredOutcome::Length(length) => final(self).length == length && length <= 65535
                        && (if matches!(old(self).flush, InflateFlush::Trees) {
                            matches!(action, StoredAction::Yield)
                        } else { matches!(action, StoredAction::Advance(Mode::CopyBlock)) })
                        && final(self).bit_reader.word() == 0 && final(self).bit_reader.count() == 0
                        && final(self).bit_reader.clean_cache()
                        && crate::bit_specs::input_bits(final(self).bit_reader.source())
                            == (crate::bit_specs::buffered_bits(old(self).bit_reader.word(), old(self).bit_reader.count())
                                + crate::bit_specs::input_bits(old(self).bit_reader.source()))
                                .skip(old(self).bit_reader.count() as int % 8 + 32),
                },
            matches!(mode, Mode::CopyBlock) ==> final(self).length <= old(self).length
                && final(self).bit_reader.clean_cache() && final(self).bit_reader.count() == 0
                && final(self).bit_reader.pointer().addr() == old(self).bit_reader.pointer().addr() as int
                    + old(self).length - final(self).length
                && old(self).bit_reader.remaining() - final(self).bit_reader.remaining()
                    == old(self).length - final(self).length
                && old(self).length as int - final(self).length == vstd::math::min(old(self).length as int,
                    vstd::math::min(old(self).bit_reader.remaining() as int,
                        old(self).writer.capacity_spec() as int - old(self).writer.filled_spec()))
                && final(self).writer.filled_spec() == old(self).writer.filled_spec()
                    + old(self).length - final(self).length
                && final(self).writer.bytes() == old(self).writer.bytes()
                    + old(self).bit_reader.source().take(old(self).length as int - final(self).length)
                && (if final(self).length == 0 {
                    matches!(action, StoredAction::Advance(Mode::Type))
                } else {
                    matches!(action, StoredAction::Yield)
                        && (final(self).writer.filled_spec() == final(self).writer.capacity_spec()
                            || final(self).bit_reader.remaining() == 0)
                }),
    ))]
    pub(super) fn advance_stored(&mut self, mode: Mode) -> StoredAction {
        match mode {
            Mode::Stored => match self.start_stored_block() {
                StoredOutcome::NeedInput => StoredAction::NeedHeader,
                StoredOutcome::InvalidLength => StoredAction::InvalidLength,
                StoredOutcome::Length(_) => {
                    if matches!(self.flush, InflateFlush::Trees) {
                        StoredAction::Yield
                    } else {
                        StoredAction::Advance(Mode::CopyBlock)
                    }
                }
            },
            Mode::CopyBlock => {
                if self.copy_stored_block() {
                    StoredAction::Advance(Mode::Type)
                } else {
                    StoredAction::Yield
                }
            }
            _ => unreachable!("stored dispatch requires a stored-block mode"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inflate::writer::Writer;

    #[test]
    fn stored_tree_yield_resumes_payload_without_reparsing_header() {
        for last in [false, true] {
            for payload in [&[][..], &[41, 42, 43][..]] {
                let length = payload.len();
                let mut input = vec![u8::from(last), length as u8, 0, !(length as u8), 0xff];
                input.extend_from_slice(payload);
                if !last {
                    input.extend_from_slice(&[1, 0, 0, 0xff, 0xff]);
                }
                let mut output = [0xa5; 5];
                let mut state = State::new(&input, Writer::new(&mut output[1..4]));
                state.mode = Mode::TypeDo;
                state.wrap = 0;
                state.flush = InflateFlush::Trees;
                assert_eq!(state.dispatch(), ReturnCode::Ok);
                assert!(matches!(state.mode, Mode::CopyBlock));
                assert_eq!(state.decoding_state(), if last { 320 } else { 256 });
                assert_eq!(state.length, length);
                assert_eq!(state.bit_reader.as_slice(), &input[5..]);
                assert_eq!(state.writer.len(), 0);

                state.flush = InflateFlush::NoFlush;
                assert_eq!(state.dispatch(), ReturnCode::StreamEnd);
                assert!(matches!(state.mode, Mode::Done));
                assert_eq!(state.writer.filled(), payload);
                assert!(state.bit_reader.as_slice().is_empty());
                assert_eq!(output[0], 0xa5);
                assert!(output[1 + length..].iter().all(|byte| *byte == 0xa5));
            }
        }
    }

    #[test]
    fn stored_header_calls_preserve_cached_prefix_and_account_only_new_input() {
        use super::super::{state::Flags, stream_accounting};
        use core::ffi::c_ulong;

        for (cached, input, expected_read, bits, invalid, parsed) in [
            (&[][..], &[][..], 0, 0, false, None),
            (&[][..], &[3, 0, 0xfc][..], 3, 24, false, None),
            (&[3][..], &[][..], 0, 8, false, None),
            (&[3][..], &[0][..], 1, 16, false, None),
            (&[][..], &[3, 0, 0, 0, 0xfe][..], 4, 32, true, None),
            (&[3][..], &[0, 0, 0, 0xfe][..], 3, 32, true, None),
            (&[][..], &[3, 0, 0xfc, 0xff][..], 4, 0, false, Some(3)),
            (&[3][..], &[0, 0xfc, 0xff][..], 3, 0, false, Some(3)),
            (&[][..], &[0, 0, 0xff, 0xff][..], 4, 0, false, Some(0)),
            (&[0][..], &[0, 0xff, 0xff][..], 3, 0, false, Some(0)),
        ] {
            for flush in [
                InflateFlush::NoFlush,
                InflateFlush::Finish,
                InflateFlush::Trees,
            ] {
                if parsed.is_some() && flush == InflateFlush::Trees {
                    continue;
                }
                for last in [false, true] {
                    let mut old_output = [0xa5; 3];
                    let mut output = [0xa5; 6];
                    let mut state = State::new(cached, Writer::new(&mut old_output[1..2]));
                    state.writer.push(0x33);
                    if !cached.is_empty() {
                        state.bit_reader.need_bits(8).unwrap();
                    }
                    state.mode = Mode::Stored;
                    state.flags.update(Flags::IS_LAST_BLOCK, last);
                    state.wrap = 0;
                    state.length = 99;
                    state.total = 23;
                    state.checksum = 31;
                    // SAFETY: the initialized input remains readable through this call.
                    unsafe { state.prepare_call_input(input.as_ptr(), input.len(), flush) };
                    let previous =
                        state.install_call_output(Writer::new(&mut output[1..5]), input.len(), 4);
                    let code = state.dispatch();
                    let mut next_in = input.as_ptr() as *mut u8;
                    let mut avail_in = input.len() as u32;
                    let mut total_in = c_ulong::MAX;
                    let mut next_out = core::ptr::null_mut();
                    let mut avail_out = 4;
                    let mut total_out = 0;
                    let (read, written) = stream_accounting::settle(
                        &state.bit_reader,
                        &mut state.writer,
                        state.out_available,
                        &mut state.total,
                        &mut next_in,
                        &mut avail_in,
                        &mut total_in,
                        &mut next_out,
                        &mut avail_out,
                        &mut total_out,
                    );
                    assert!(!stream_accounting::window_update_required(
                        state.window.size(),
                        state.mode,
                        flush,
                        written,
                    ));
                    assert_eq!(
                        stream_accounting::finish_code(code, flush, read, written),
                        if invalid {
                            ReturnCode::DataError
                        } else if parsed == Some(0) && last {
                            ReturnCode::StreamEnd
                        } else if read == 0 || flush == InflateFlush::Finish {
                            ReturnCode::BufError
                        } else {
                            ReturnCode::Ok
                        }
                    );
                    assert_eq!((read, written), (expected_read, 0));
                    assert_eq!(total_in, c_ulong::MAX.wrapping_add(read as c_ulong));
                    assert_eq!(
                        (state.total, total_out, state.checksum, state.length),
                        (23, 23, 31, parsed.unwrap_or(99))
                    );
                    assert_eq!(
                        state.decoding_state(),
                        bits | if last { 64 } else { 0 }
                            | if parsed.is_some_and(|length| length > 0) {
                                256
                            } else {
                                0
                            }
                    );
                    assert!(if invalid {
                        matches!(state.mode, Mode::Bad)
                    } else if parsed == Some(0) {
                        if last {
                            matches!(state.mode, Mode::Done)
                        } else {
                            matches!(state.mode, Mode::TypeDo)
                        }
                    } else if parsed.is_some() {
                        matches!(state.mode, Mode::CopyBlock)
                    } else {
                        matches!(state.mode, Mode::Stored)
                    });
                    assert_eq!(
                        state.error_message,
                        if invalid {
                            Some("invalid stored block lengths\0")
                        } else {
                            None
                        }
                    );
                    assert_eq!(state.bit_reader.as_slice(), &input[read..]);
                    assert_eq!(next_in, input[read..].as_ptr() as *mut u8);
                    assert_eq!((avail_in, avail_out), ((input.len() - read) as u32, 4));
                    assert_eq!(state.writer.filled(), &[]);
                    assert_eq!(previous.filled(), &[0x33]);
                    assert_eq!(old_output, [0xa5, 0x33, 0xa5]);
                    assert_eq!(output, [0xa5; 6]);
                }
            }
        }
    }

    #[test]
    fn stored_header_payload_calls_count_only_new_header_and_copied_payload() {
        use super::super::{state::Flags, stream_accounting};
        use core::ffi::c_ulong;

        let payload = [41, 42, 43];
        for length in [0, payload.len()] {
            let header = [length as u8, 0, !(length as u8), 0xff];
            for cached in 0..=4 {
                let mut input = header[cached..].to_vec();
                input.extend_from_slice(&payload[..length]);
                input.push(0xfe);
                for last in [false, true] {
                    for offered_payload in 0..=length + usize::from(last) {
                        for capacity in 0..=length + 1 {
                            for flush in [InflateFlush::NoFlush, InflateFlush::Finish] {
                                let copied = length.min(offered_payload).min(capacity);
                                let offered = 4 - cached + offered_payload;
                                let expected_read = 4 - cached + copied;
                                let mut original = [0xa5; 3];
                                let mut output = [0xa5; 6];
                                let mut state =
                                    State::new(&header[..cached], Writer::new(&mut original[1..2]));
                                state.writer.push(0x33);
                                if cached > 0 {
                                    state.bit_reader.need_bits(8 * cached).unwrap();
                                }
                                state.mode = Mode::Stored;
                                state.flags.update(Flags::IS_LAST_BLOCK, last);
                                state.wrap = 0;
                                state.length = 99;
                                state.total = usize::MAX - 1;
                                // SAFETY: cached header and new input remain readable throughout this call.
                                unsafe { state.prepare_call_input(input.as_ptr(), offered, flush) };
                                let previous = state.install_call_output(
                                    Writer::new(&mut output[1..1 + capacity]),
                                    offered,
                                    capacity,
                                );
                                let code = state.dispatch();
                                let mut next_in = input.as_ptr() as *mut u8;
                                let mut avail_in = offered as u32;
                                let mut total_in = c_ulong::MAX - 1;
                                let mut next_out = core::ptr::null_mut();
                                let mut avail_out = capacity as u32;
                                let mut total_out = 0;
                                let (read, written) = stream_accounting::settle(
                                    &state.bit_reader,
                                    &mut state.writer,
                                    state.out_available,
                                    &mut state.total,
                                    &mut next_in,
                                    &mut avail_in,
                                    &mut total_in,
                                    &mut next_out,
                                    &mut avail_out,
                                    &mut total_out,
                                );
                                if stream_accounting::window_update_required(
                                    state.window.size(),
                                    state.mode,
                                    flush,
                                    written,
                                ) {
                                    state.append_output_history(written);
                                }
                                assert_eq!((read, written), (expected_read, copied));
                                assert_eq!(
                                    stream_accounting::finish_code(code, flush, read, written),
                                    if copied == length && last {
                                        ReturnCode::StreamEnd
                                    } else if read == 0 || flush == InflateFlush::Finish {
                                        ReturnCode::BufError
                                    } else {
                                        ReturnCode::Ok
                                    }
                                );
                                assert!(if copied < length {
                                    matches!(state.mode, Mode::CopyBlock)
                                } else if last {
                                    matches!(state.mode, Mode::Done)
                                } else {
                                    matches!(state.mode, Mode::TypeDo)
                                });
                                assert_eq!(state.length, length - copied);
                                assert_eq!(
                                    state.decoding_state(),
                                    (if last { 64 } else { 0 })
                                        | (if copied < length { 256 } else { 0 })
                                );
                                assert_eq!(state.bit_reader.as_slice(), &input[read..offered]);
                                assert_eq!(next_in, input[read..].as_ptr() as *mut u8);
                                assert_eq!(
                                    (avail_in as usize, avail_out as usize),
                                    (offered - read, capacity - written)
                                );
                                assert_eq!(
                                    total_in,
                                    (c_ulong::MAX - 1).wrapping_add(read as c_ulong)
                                );
                                assert_eq!(state.total, (usize::MAX - 1).wrapping_add(copied));
                                assert_eq!(total_out, state.total as c_ulong);
                                assert_eq!(previous.filled(), &[0x33]);
                                assert_eq!(state.writer.filled(), &payload[..copied]);
                                assert_eq!(original, [0xa5, 0x33, 0xa5]);
                                assert_eq!(output[0], 0xa5);
                                assert!(output[1 + copied..].iter().all(|byte| *byte == 0xa5));
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn stored_history_calls_preserve_multiframe_output_and_modular_totals() {
        use super::super::stream_accounting;
        use core::ffi::c_ulong;

        for (tag_offer, header_offer, header_capacity) in [
            (1, 0, 0),
            (1, 1, 0),
            (1, 1, 1),
            (1, 3, 1),
            (1, 3, 3),
            (2, 1, 0),
            (3, 3, 1),
            (4, 3, 3),
        ] {
            for payloads in [
                vec![vec![], vec![], vec![]],
                vec![vec![], vec![41, 42], vec![], vec![43]],
                vec![vec![41, 42], vec![]],
            ] {
                let accepted: Vec<u8> = payloads.concat();
                let mut input = Vec::new();
                let mut calls = Vec::new();
                for (index, payload) in payloads.iter().enumerate() {
                    let last = index + 1 == payloads.len();
                    let length = payload.len();
                    input.extend_from_slice(&[
                        u8::from(last),
                        length as u8,
                        0,
                        !(length as u8),
                        0xff,
                    ]);
                    input.extend_from_slice(payload);
                    calls.push((
                        tag_offer,
                        0,
                        tag_offer,
                        0,
                        false,
                        Mode::Stored,
                        8 * (tag_offer - 1),
                    ));
                    let completed_mode = if last { Mode::Done } else { Mode::TypeDo };
                    let offered_payload = length.min(header_offer);
                    let copied = offered_payload.min(header_capacity);
                    calls.push((
                        5 - tag_offer + offered_payload,
                        header_capacity,
                        5 - tag_offer + copied,
                        copied,
                        last && copied == length,
                        if copied == length {
                            completed_mode
                        } else {
                            Mode::CopyBlock
                        },
                        0,
                    ));
                    if copied < length {
                        calls.push((0, 1, 0, 0, false, Mode::CopyBlock, 0));
                        calls.push((length - copied, 0, 0, 0, false, Mode::CopyBlock, 0));
                        for byte in copied..length {
                            let complete = byte + 1 == length;
                            calls.push((
                                1,
                                1,
                                1,
                                1,
                                last && complete,
                                if complete {
                                    completed_mode
                                } else {
                                    Mode::CopyBlock
                                },
                                0,
                            ));
                        }
                    }
                }
                for flush in [InflateFlush::NoFlush, InflateFlush::Finish] {
                    let mut original = [0xa5; 3];
                    let mut storage = vec![[0xa5; 5]; calls.len()];
                    let mut expected = storage.clone();
                    let outputs: Vec<_> = storage
                        .iter_mut()
                        .zip(&calls)
                        .map(|(slot, call)| Writer::new(&mut slot[1..1 + call.1]))
                        .collect();
                    let mut state = State::new(&[], Writer::new(&mut original[1..2]));
                    state.writer.push(0x33);
                    state.mode = Mode::Type;
                    state.wrap = 0;
                    state.total = usize::MAX - 1;
                    let mut total_in = c_ulong::MAX - 3;
                    let mut total_out = 0;
                    let mut consumed = 0;
                    let mut retired = Vec::new();
                    for (
                        index,
                        (
                            output,
                            &(offer, capacity, expected_read, expected_written, done, mode, cached),
                        ),
                    ) in outputs.into_iter().zip(&calls).enumerate()
                    {
                        let offered = &input[consumed..consumed + offer];
                        // SAFETY: all reoffered ranges remain initialized and live throughout the calls.
                        unsafe { state.prepare_call_input(offered.as_ptr(), offer, flush) };
                        retired.push(state.install_call_output(output, offer, capacity));
                        let code = state.dispatch();
                        let mut next_in = offered.as_ptr() as *mut u8;
                        let mut avail_in = offer as u32;
                        let mut next_out = core::ptr::null_mut();
                        let mut avail_out = capacity as u32;
                        let (read, written) = stream_accounting::settle(
                            &state.bit_reader,
                            &mut state.writer,
                            state.out_available,
                            &mut state.total,
                            &mut next_in,
                            &mut avail_in,
                            &mut total_in,
                            &mut next_out,
                            &mut avail_out,
                            &mut total_out,
                        );
                        assert_eq!((read, written), (expected_read, expected_written));
                        expected[index][1..1 + written]
                            .copy_from_slice(&input[consumed + read - written..consumed + read]);
                        consumed += read;
                        assert_eq!(next_in, input[consumed..].as_ptr() as *mut u8);
                        assert_eq!(
                            (avail_in as usize, avail_out as usize),
                            (offer - read, capacity - written)
                        );
                        if stream_accounting::window_update_required(
                            state.window.size(),
                            state.mode,
                            flush,
                            written,
                        ) {
                            state.append_output_history(written);
                        }
                        assert_eq!(
                            stream_accounting::finish_code(code, flush, read, written),
                            if done {
                                ReturnCode::StreamEnd
                            } else if read == 0 || flush == InflateFlush::Finish {
                                ReturnCode::BufError
                            } else {
                                ReturnCode::Ok
                            }
                        );
                        assert!(matches!(
                            (state.mode, mode),
                            (Mode::Stored, Mode::Stored)
                                | (Mode::CopyBlock, Mode::CopyBlock)
                                | (Mode::TypeDo, Mode::TypeDo)
                                | (Mode::Done, Mode::Done)
                        ));
                        assert_eq!(usize::from(state.bit_reader.bits_in_buffer()), cached);
                    }
                    assert!(matches!(state.mode, Mode::Done));
                    assert_eq!((consumed, state.length), (input.len(), 0));
                    assert_eq!(
                        total_in,
                        (c_ulong::MAX - 3).wrapping_add(input.len() as c_ulong)
                    );
                    assert_eq!(state.total, (usize::MAX - 1).wrapping_add(accepted.len()));
                    assert_eq!(total_out, state.total as c_ulong);
                    assert_eq!(retired[0].filled(), &[0x33]);
                    let mut decoded = Vec::new();
                    for writer in &retired[1..] {
                        decoded.extend_from_slice(writer.filled());
                    }
                    decoded.extend_from_slice(state.writer.filled());
                    assert_eq!(decoded, accepted);
                    assert_eq!(original, [0xa5, 0x33, 0xa5]);
                    assert_eq!(storage, expected);
                }
            }
        }
    }

    #[test]
    fn stored_cross_frame_resupply_preserves_prefix_and_completion() {
        use super::super::stream_accounting;
        use core::ffi::c_ulong;

        let schedules: &[&[(usize, usize)]] = &[
            &[
                (8, 0),
                (0, 1),
                (2, 1),
                (255, 0),
                (255, 1),
                (0, 0),
                (255, 255),
            ],
            &[(255, 1), (1, 0), (0, 2), (255, 1), (255, 255)],
            &[(1, 0), (1, 0), (255, 0), (2, 1), (255, 255)],
            &[(255, 255)],
        ];
        for payloads in [
            vec![vec![], vec![], vec![]],
            vec![vec![], vec![41, 42, 43], vec![]],
            vec![vec![41], vec![], vec![42, 43]],
        ] {
            let accepted = payloads.concat();
            let mut input = Vec::new();
            for (index, payload) in payloads.iter().enumerate() {
                let length = payload.len() as u8;
                input.extend_from_slice(&[
                    u8::from(index + 1 == payloads.len()),
                    length,
                    0,
                    !length,
                    0xff,
                ]);
                input.extend_from_slice(payload);
            }
            for schedule in schedules {
                for flush in [InflateFlush::NoFlush, InflateFlush::Finish] {
                    let mut original = [0xa5; 3];
                    let mut storage = [[0xa5; 257]; 7];
                    let outputs: Vec<_> = storage
                        .iter_mut()
                        .zip(schedule.iter())
                        .map(|(slot, &(_, capacity))| Writer::new(&mut slot[1..1 + capacity]))
                        .collect();
                    let mut state = State::new(&[], Writer::new(&mut original[1..2]));
                    state.writer.push(0x33);
                    state.mode = Mode::Type;
                    state.wrap = 0;
                    state.total = usize::MAX - 1;
                    let mut total_in = c_ulong::MAX - 1;
                    let mut total_out = 0;
                    let mut consumed = 0;
                    let mut produced = 0;
                    let mut retired = Vec::new();
                    let mut writes = [0; 7];
                    for (index, (output, &(offer, capacity))) in
                        outputs.into_iter().zip(schedule.iter()).enumerate()
                    {
                        let offer = offer.min(input.len() - consumed);
                        let complete = offer == input.len() - consumed
                            && capacity >= accepted.len() - produced;
                        let next = input[consumed..].as_ptr();
                        // SAFETY: every offer is bounded by the live encoded history.
                        unsafe { state.prepare_call_input(next, offer, flush) };
                        retired.push(state.install_call_output(output, offer, capacity));
                        let code = state.dispatch();
                        let mut next_in = next as *mut u8;
                        let mut avail_in = offer as u32;
                        let mut next_out = core::ptr::null_mut();
                        let mut avail_out = capacity as u32;
                        let (read, written) = stream_accounting::settle(
                            &state.bit_reader,
                            &mut state.writer,
                            state.out_available,
                            &mut state.total,
                            &mut next_in,
                            &mut avail_in,
                            &mut total_in,
                            &mut next_out,
                            &mut avail_out,
                            &mut total_out,
                        );
                        if stream_accounting::window_update_required(
                            state.window.size(),
                            state.mode,
                            flush,
                            written,
                        ) {
                            state.append_output_history(written);
                        }
                        assert!(written <= read && read <= offer);
                        assert!(read == offer || written == capacity);
                        assert_eq!(
                            state.writer.filled(),
                            &accepted[produced..produced + written]
                        );
                        consumed += read;
                        produced += written;
                        writes[index] = written;
                        assert_eq!(next_in, input[consumed..].as_ptr() as *mut u8);
                        assert_eq!(
                            (avail_in as usize, avail_out as usize),
                            (offer - read, capacity - written)
                        );
                        assert_eq!(
                            stream_accounting::finish_code(code, flush, read, written),
                            if complete {
                                ReturnCode::StreamEnd
                            } else if read == 0 || flush == InflateFlush::Finish {
                                ReturnCode::BufError
                            } else {
                                ReturnCode::Ok
                            }
                        );
                        assert_eq!(state.bit_reader.bits_in_buffer() % 8, 0);
                        assert!(state.bit_reader.bits_in_buffer() <= 24);
                        if complete {
                            assert!(matches!(state.mode, Mode::Done));
                            break;
                        }
                    }
                    assert_eq!(
                        (consumed, produced, state.length),
                        (input.len(), accepted.len(), 0)
                    );
                    assert_eq!(
                        total_in,
                        (c_ulong::MAX - 1).wrapping_add(input.len() as c_ulong)
                    );
                    assert_eq!(state.total, (usize::MAX - 1).wrapping_add(accepted.len()));
                    assert_eq!(total_out, state.total as c_ulong);
                    assert_eq!(retired[0].filled(), &[0x33]);
                    let mut decoded = Vec::new();
                    for writer in &retired[1..] {
                        decoded.extend_from_slice(writer.filled());
                    }
                    decoded.extend_from_slice(state.writer.filled());
                    assert_eq!(decoded, accepted);
                    assert_eq!(original, [0xa5, 0x33, 0xa5]);
                    for (slot, written) in storage.iter().zip(writes) {
                        assert_eq!(slot[0], 0xa5);
                        assert!(slot[1 + written..].iter().all(|byte| *byte == 0xa5));
                    }
                }
            }
        }
    }

    #[test]
    fn stored_history_prefix_calls_cross_multiple_frame_boundaries() {
        use super::super::stream_accounting;
        use core::ffi::c_ulong;

        for payloads in [
            vec![vec![], vec![], vec![]],
            vec![vec![], vec![41, 42], vec![]],
            vec![vec![41], vec![], vec![42, 43]],
        ] {
            let accepted = payloads.concat();
            let mut input = Vec::new();
            for (index, payload) in payloads.iter().enumerate() {
                let length = payload.len() as u8;
                input.extend_from_slice(&[
                    u8::from(index + 1 == payloads.len()),
                    length,
                    0,
                    !length,
                    0xff,
                ]);
                input.extend_from_slice(payload);
            }
            for offered in 0..=input.len() {
                for capacity in 0..=accepted.len() + 1 {
                    for flush in [InflateFlush::NoFlush, InflateFlush::Finish] {
                        let mut original = [0xa5; 3];
                        let mut output = [0xa5; 6];
                        let mut state = State::new(&[], Writer::new(&mut original[1..2]));
                        state.writer.push(0x33);
                        state.mode = Mode::Type;
                        state.wrap = 0;
                        state.total = usize::MAX - 1;
                        // SAFETY: the bounded prefix borrows input that remains initialized and live.
                        unsafe { state.prepare_call_input(input.as_ptr(), offered, flush) };
                        let previous = state.install_call_output(
                            Writer::new(&mut output[1..1 + capacity]),
                            offered,
                            capacity,
                        );
                        let code = state.dispatch();
                        let mut next_in = input.as_ptr() as *mut u8;
                        let mut avail_in = offered as u32;
                        let mut total_in = c_ulong::MAX - 1;
                        let mut next_out = core::ptr::null_mut();
                        let mut avail_out = capacity as u32;
                        let mut total_out = 0;
                        let (read, written) = stream_accounting::settle(
                            &state.bit_reader,
                            &mut state.writer,
                            state.out_available,
                            &mut state.total,
                            &mut next_in,
                            &mut avail_in,
                            &mut total_in,
                            &mut next_out,
                            &mut avail_out,
                            &mut total_out,
                        );
                        if stream_accounting::window_update_required(
                            state.window.size(),
                            state.mode,
                            flush,
                            written,
                        ) {
                            state.append_output_history(written);
                        }
                        let complete = offered == input.len() && capacity >= accepted.len();
                        assert_eq!(
                            stream_accounting::finish_code(code, flush, read, written),
                            if complete {
                                ReturnCode::StreamEnd
                            } else if read == 0 || flush == InflateFlush::Finish {
                                ReturnCode::BufError
                            } else {
                                ReturnCode::Ok
                            }
                        );
                        assert!(written <= read && read <= offered);
                        assert_eq!(state.writer.filled(), &accepted[..written]);
                        if complete {
                            assert!(matches!(state.mode, Mode::Done));
                            assert_eq!((read, written), (input.len(), accepted.len()));
                        } else {
                            assert!(matches!(
                                state.mode,
                                Mode::TypeDo | Mode::Stored | Mode::CopyBlock
                            ));
                        }
                        assert_eq!(next_in, input[read..].as_ptr() as *mut u8);
                        assert_eq!(
                            (avail_in as usize, avail_out as usize),
                            (offered - read, capacity - written)
                        );
                        assert_eq!(total_in, (c_ulong::MAX - 1).wrapping_add(read as c_ulong));
                        assert_eq!(state.total, (usize::MAX - 1).wrapping_add(written));
                        assert_eq!(total_out, state.total as c_ulong);
                        assert_eq!(previous.filled(), &[0x33]);
                        assert_eq!(original, [0xa5, 0x33, 0xa5]);
                        assert_eq!(output[0], 0xa5);
                        assert!(output[1 + written..].iter().all(|byte| *byte == 0xa5));
                    }
                }
            }
        }
    }

    #[test]
    fn stored_frame_prefix_calls_cross_tag_header_and_payload() {
        use super::super::{state::Flags, stream_accounting};
        use core::ffi::c_ulong;

        for payload in [&[][..], &[41][..], &[41, 42, 43][..]] {
            for last in [false, true] {
                let length = payload.len() as u8;
                let mut input = vec![u8::from(last), length, 0, !length, 0xff];
                input.extend_from_slice(payload);
                for offered in 0..=input.len() {
                    for capacity in 0..=payload.len() + 1 {
                        for flush in [InflateFlush::NoFlush, InflateFlush::Finish] {
                            let copied = offered.saturating_sub(5).min(capacity);
                            let expected_read = offered.min(5) + copied;
                            let complete = offered >= 5 && copied == payload.len();
                            let cached = if (1..5).contains(&offered) {
                                8 * (offered - 1)
                            } else {
                                0
                            };
                            let mut original = [0xa5; 3];
                            let mut output = [0xa5; 6];
                            let mut state = State::new(&[], Writer::new(&mut original[1..2]));
                            state.writer.push(0x33);
                            state.mode = Mode::Type;
                            state.wrap = 0;
                            state.length = 99;
                            state.total = usize::MAX - 1;
                            // SAFETY: the complete input outlives every offered prefix.
                            unsafe { state.prepare_call_input(input.as_ptr(), offered, flush) };
                            let previous = state.install_call_output(
                                Writer::new(&mut output[1..1 + capacity]),
                                offered,
                                capacity,
                            );
                            let code = state.dispatch();
                            let mut next_in = input.as_ptr() as *mut u8;
                            let mut avail_in = offered as u32;
                            let mut total_in = c_ulong::MAX - 1;
                            let mut next_out = core::ptr::null_mut();
                            let mut avail_out = capacity as u32;
                            let mut total_out = 0;
                            let (read, written) = stream_accounting::settle(
                                &state.bit_reader,
                                &mut state.writer,
                                state.out_available,
                                &mut state.total,
                                &mut next_in,
                                &mut avail_in,
                                &mut total_in,
                                &mut next_out,
                                &mut avail_out,
                                &mut total_out,
                            );
                            if stream_accounting::window_update_required(
                                state.window.size(),
                                state.mode,
                                flush,
                                written,
                            ) {
                                state.append_output_history(written);
                            }
                            assert_eq!((read, written), (expected_read, copied));
                            assert_eq!(
                                stream_accounting::finish_code(code, flush, read, written),
                                if complete && last {
                                    ReturnCode::StreamEnd
                                } else if offered == 0 || flush == InflateFlush::Finish {
                                    ReturnCode::BufError
                                } else {
                                    ReturnCode::Ok
                                }
                            );
                            assert!(if offered == 0 {
                                matches!(state.mode, Mode::TypeDo)
                            } else if offered < 5 {
                                matches!(state.mode, Mode::Stored)
                            } else if !complete {
                                matches!(state.mode, Mode::CopyBlock)
                            } else if last {
                                matches!(state.mode, Mode::Done)
                            } else {
                                matches!(state.mode, Mode::TypeDo)
                            });
                            assert_eq!(
                                state.length,
                                if offered < 5 {
                                    99
                                } else {
                                    payload.len() - copied
                                }
                            );
                            assert_eq!(
                                state.flags.contains(Flags::IS_LAST_BLOCK),
                                offered > 0 && last
                            );
                            assert_eq!(usize::from(state.bit_reader.bits_in_buffer()), cached);
                            assert_eq!(
                                state.decoding_state(),
                                cached as i32
                                    | if offered > 0 && last { 64 } else { 0 }
                                    | if offered >= 5 && !complete { 256 } else { 0 }
                            );
                            assert_eq!(state.bit_reader.as_slice(), &input[read..offered]);
                            assert_eq!(next_in, input[read..].as_ptr() as *mut u8);
                            assert_eq!(
                                (avail_in as usize, avail_out as usize),
                                (offered - read, capacity - written)
                            );
                            assert_eq!(total_in, (c_ulong::MAX - 1).wrapping_add(read as c_ulong));
                            assert_eq!(state.total, (usize::MAX - 1).wrapping_add(copied));
                            assert_eq!(total_out, state.total as c_ulong);
                            assert_eq!(previous.filled(), &[0x33]);
                            assert_eq!(state.writer.filled(), &payload[..copied]);
                            assert_eq!(original, [0xa5, 0x33, 0xa5]);
                            assert_eq!(output[0], 0xa5);
                            assert!(output[1 + copied..].iter().all(|byte| *byte == 0xa5));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn stored_cross_phase_schedules_resume_cached_headers_and_unread_payload() {
        use super::super::stream_accounting;
        use core::ffi::c_ulong;

        let schedules: &[&[(usize, usize)]] = &[
            &[(0, 1), (3, 0), (0, 0), (4, 1), (2, 0), (3, 2), (255, 255)],
            &[(255, 0), (0, 4), (1, 1), (255, 255)],
            &[(1, 0), (1, 0), (1, 0), (1, 0), (1, 0), (255, 255)],
            &[(255, 255)],
            &[(0, 0), (255, 255)],
        ];
        for payload in [&[][..], &[41, 42, 43][..]] {
            for last in [false, true] {
                let length = payload.len() as u8;
                let mut input = vec![u8::from(last), length, 0, !length, 0xff];
                input.extend_from_slice(payload);
                for schedule in schedules {
                    for flush in [InflateFlush::NoFlush, InflateFlush::Finish] {
                        let mut original = [0xa5; 3];
                        let mut storage = [[0xa5; 257]; 7];
                        let outputs: Vec<_> = storage
                            .iter_mut()
                            .zip(schedule.iter())
                            .map(|(slot, &(_, capacity))| Writer::new(&mut slot[1..1 + capacity]))
                            .collect();
                        let mut state = State::new(&[], Writer::new(&mut original[1..2]));
                        state.writer.push(0x33);
                        state.mode = Mode::Type;
                        state.wrap = 0;
                        state.total = usize::MAX - 1;
                        let mut total_in = c_ulong::MAX - 1;
                        let mut total_out = 0;
                        let mut consumed = 0;
                        let mut retired = Vec::new();
                        let mut writes = [0; 7];
                        for (index, (output, &(offer, capacity))) in
                            outputs.into_iter().zip(schedule.iter()).enumerate()
                        {
                            let offer = offer.min(input.len() - consumed);
                            let header = 5usize.saturating_sub(consumed);
                            let expected_write = offer.saturating_sub(header).min(capacity);
                            let expected_read = offer.min(header) + expected_write;
                            let next = input[consumed..].as_ptr();
                            // SAFETY: the retained input covers the entire bounded offer.
                            unsafe { state.prepare_call_input(next, offer, flush) };
                            retired.push(state.install_call_output(output, offer, capacity));
                            let code = state.dispatch();
                            let mut next_in = next as *mut u8;
                            let mut avail_in = offer as u32;
                            let mut next_out = core::ptr::null_mut();
                            let mut avail_out = capacity as u32;
                            let (read, written) = stream_accounting::settle(
                                &state.bit_reader,
                                &mut state.writer,
                                state.out_available,
                                &mut state.total,
                                &mut next_in,
                                &mut avail_in,
                                &mut total_in,
                                &mut next_out,
                                &mut avail_out,
                                &mut total_out,
                            );
                            assert_eq!((read, written), (expected_read, expected_write));
                            consumed += read;
                            writes[index] = written;
                            if stream_accounting::window_update_required(
                                state.window.size(),
                                state.mode,
                                flush,
                                written,
                            ) {
                                state.append_output_history(written);
                            }
                            assert_eq!(next_in, input[consumed..].as_ptr() as *mut u8);
                            assert_eq!(avail_in as usize, offer - read);
                            assert_eq!(avail_out as usize, capacity - written);
                            assert_eq!(
                                stream_accounting::finish_code(code, flush, read, written),
                                if consumed == input.len() && last {
                                    ReturnCode::StreamEnd
                                } else if read == 0 || flush == InflateFlush::Finish {
                                    ReturnCode::BufError
                                } else {
                                    ReturnCode::Ok
                                }
                            );
                            if consumed == input.len() {
                                break;
                            }
                        }
                        assert_eq!((consumed, state.length), (input.len(), 0));
                        assert!(if last {
                            matches!(state.mode, Mode::Done)
                        } else {
                            matches!(state.mode, Mode::TypeDo)
                        });
                        assert_eq!(state.bit_reader.bits_in_buffer(), 0);
                        assert_eq!(
                            total_in,
                            (c_ulong::MAX - 1).wrapping_add(input.len() as c_ulong)
                        );
                        assert_eq!(state.total, (usize::MAX - 1).wrapping_add(payload.len()));
                        assert_eq!(total_out, state.total as c_ulong);
                        assert_eq!(retired[0].filled(), &[0x33]);
                        let mut decoded = Vec::new();
                        for writer in &retired[1..] {
                            decoded.extend_from_slice(writer.filled());
                        }
                        decoded.extend_from_slice(state.writer.filled());
                        assert_eq!(decoded, payload);
                        assert_eq!(original, [0xa5, 0x33, 0xa5]);
                        for (slot, written) in storage.iter().zip(writes) {
                            assert_eq!(slot[0], 0xa5);
                            assert!(slot[1 + written..].iter().all(|byte| *byte == 0xa5));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn stored_frame_calls_account_tag_header_and_fragmented_payload() {
        use super::super::{state::Flags, stream_accounting};
        use core::ffi::c_ulong;

        for last in [false, true] {
            for payload in [&[][..], &[41, 42, 43][..]] {
                let length = payload.len() as u8;
                let mut input = vec![u8::from(last), length, 0, !length, 0xff];
                input.extend_from_slice(payload);
                let call_count = if payload.is_empty() { 2 } else { 6 };
                for flush in [InflateFlush::NoFlush, InflateFlush::Finish] {
                    let mut original = [0xa5; 3];
                    let mut storage = [[0xa5; 6]; 6];
                    let outputs: Vec<_> = storage[..call_count]
                        .iter_mut()
                        .zip([0, 2, 1, 1, 0, 4])
                        .map(|(slot, capacity)| Writer::new(&mut slot[1..1 + capacity]))
                        .collect();
                    let mut state = State::new(&[], Writer::new(&mut original[1..2]));
                    state.writer.push(0x33);
                    state.mode = Mode::Type;
                    state.wrap = 0;
                    state.total = usize::MAX - 1;
                    let mut total_in = c_ulong::MAX - 3;
                    let mut total_out = 0;
                    let mut consumed = 0;
                    let mut retired = Vec::new();
                    for (index, (output, offer)) in
                        outputs.into_iter().zip([1, 4, 0, 2, 2, 2]).enumerate()
                    {
                        let capacity = output.capacity();
                        let offered = &input[consumed..consumed + offer];
                        // SAFETY: every offer borrows initialized input that outlives the calls.
                        unsafe { state.prepare_call_input(offered.as_ptr(), offered.len(), flush) };
                        retired.push(state.install_call_output(output, offered.len(), capacity));
                        let code = state.dispatch();
                        let mut next_in = offered.as_ptr() as *mut u8;
                        let mut avail_in = offered.len() as u32;
                        let mut next_out = core::ptr::null_mut();
                        let mut avail_out = capacity as u32;
                        let (read, written) = stream_accounting::settle(
                            &state.bit_reader,
                            &mut state.writer,
                            state.out_available,
                            &mut state.total,
                            &mut next_in,
                            &mut avail_in,
                            &mut total_in,
                            &mut next_out,
                            &mut avail_out,
                            &mut total_out,
                        );
                        consumed += read;
                        assert_eq!(next_in, input[consumed..].as_ptr() as *mut u8);
                        assert_eq!(avail_in as usize, offer - read);
                        assert_eq!(avail_out as usize, capacity - written);
                        if stream_accounting::window_update_required(
                            state.window.size(),
                            state.mode,
                            flush,
                            written,
                        ) {
                            state.append_output_history(written);
                        }
                        assert_eq!(
                            stream_accounting::finish_code(code, flush, read, written),
                            if index + 1 == call_count && last {
                                ReturnCode::StreamEnd
                            } else if read == 0 || flush == InflateFlush::Finish {
                                ReturnCode::BufError
                            } else {
                                ReturnCode::Ok
                            }
                        );
                        assert_eq!(state.flags.contains(Flags::IS_LAST_BLOCK), last);
                        assert_eq!(state.bit_reader.bits_in_buffer(), 0);
                        assert_eq!(
                            state.decoding_state(),
                            (if last { 64 } else { 0 })
                                | (if index == 0 || index + 1 == call_count {
                                    0
                                } else {
                                    256
                                })
                        );
                        assert_eq!(
                            (read, written),
                            [(1, 0), (4, 0), (0, 0), (1, 1), (0, 0), (2, 2)][index]
                        );
                    }
                    assert!(if last {
                        matches!(state.mode, Mode::Done)
                    } else {
                        matches!(state.mode, Mode::TypeDo)
                    });
                    assert_eq!((consumed, state.length), (input.len(), 0));
                    assert_eq!(
                        total_in,
                        (c_ulong::MAX - 3).wrapping_add(input.len() as c_ulong)
                    );
                    assert_eq!(state.total, (usize::MAX - 1).wrapping_add(payload.len()));
                    assert_eq!(total_out, state.total as c_ulong);
                    assert_eq!(retired[0].filled(), &[0x33]);
                    let mut decoded = Vec::new();
                    for writer in &retired[1..] {
                        decoded.extend_from_slice(writer.filled());
                    }
                    decoded.extend_from_slice(state.writer.filled());
                    assert_eq!(decoded, input[5..]);
                    assert_eq!(original, [0xa5, 0x33, 0xa5]);
                    assert_eq!(
                        storage,
                        if payload.is_empty() {
                            [[0xa5; 6]; 6]
                        } else {
                            [
                                [0xa5; 6],
                                [0xa5; 6],
                                [0xa5; 6],
                                [0xa5, 41, 0xa5, 0xa5, 0xa5, 0xa5],
                                [0xa5; 6],
                                [0xa5, 42, 43, 0xa5, 0xa5, 0xa5],
                            ]
                        }
                    );
                }
            }
        }
    }

    #[test]
    fn stored_public_calls_preserve_output_order_and_count_each_byte_once() {
        use super::super::{state::Flags, stream_accounting};
        use core::ffi::c_ulong;

        let input = [41, 42, 43];
        for length in [0, input.len()] {
            for flush in [InflateFlush::NoFlush, InflateFlush::Finish] {
                let mut old_output = [0xa5; 3];
                let mut storage = [[0xa5; 5]; 5];
                let mut outputs: Vec<_> = storage
                    .iter_mut()
                    .zip([3, 0, 2, 1, 0].into_iter().zip([3, 1, 0, 1, 0]))
                    .map(|(slot, (capacity, offered))| {
                        (Writer::new(&mut slot[1..1 + capacity]), offered)
                    })
                    .collect();
                let mut state = State::new(&[], Writer::new(&mut old_output[1..2]));
                state.writer.push(0x33);
                state.mode = Mode::CopyBlock;
                state.flags.update(Flags::IS_LAST_BLOCK, true);
                state.wrap = 0;
                state.length = length;
                state.total = usize::MAX - 1;
                let mut total_in = c_ulong::MAX;
                let mut total_out = 0;
                let mut consumed = 0;
                let mut retired = Vec::new();
                while let Some((output, offered)) = outputs.pop() {
                    let capacity = output.capacity();
                    let offered = offered.min(length - consumed);
                    let remaining = &input[consumed..consumed + offered];
                    // SAFETY: the initialized remaining input outlives every supplied call.
                    unsafe { state.prepare_call_input(remaining.as_ptr(), remaining.len(), flush) };
                    retired.push(state.install_call_output(output, remaining.len(), capacity));
                    let code = state.dispatch();
                    let mut next_in = remaining.as_ptr() as *mut u8;
                    let mut avail_in = remaining.len() as u32;
                    let mut next_out = core::ptr::null_mut();
                    let mut avail_out = capacity as u32;
                    let (read, written) = stream_accounting::settle(
                        &state.bit_reader,
                        &mut state.writer,
                        state.out_available,
                        &mut state.total,
                        &mut next_in,
                        &mut avail_in,
                        &mut total_in,
                        &mut next_out,
                        &mut avail_out,
                        &mut total_out,
                    );
                    assert_eq!(read, written);
                    consumed += read;
                    assert_eq!(avail_in as usize, offered - read);
                    if stream_accounting::window_update_required(
                        state.window.size(),
                        state.mode,
                        flush,
                        written,
                    ) {
                        state.append_output_history(written);
                    }
                    let code = stream_accounting::finish_code(code, flush, read, written);
                    if code == ReturnCode::StreamEnd {
                        break;
                    }
                    assert_eq!(
                        code,
                        if read == 0 || flush == InflateFlush::Finish {
                            ReturnCode::BufError
                        } else {
                            ReturnCode::Ok
                        }
                    );
                }
                assert!(matches!(state.mode, Mode::Done));
                assert_eq!((consumed, state.length), (length, 0));
                assert_eq!(total_in, c_ulong::MAX.wrapping_add(length as c_ulong));
                assert_eq!(state.total, (usize::MAX - 1).wrapping_add(length));
                assert_eq!(total_out, state.total as c_ulong);
                assert_eq!(retired[0].filled(), &[0x33]);
                let mut actual = Vec::new();
                for writer in &retired[1..] {
                    actual.extend_from_slice(writer.filled());
                }
                actual.extend_from_slice(state.writer.filled());
                assert_eq!(actual, input[..length]);
                assert_eq!(
                    (retired.len(), outputs.len()),
                    if length == 0 { (1, 4) } else { (5, 0) }
                );
                assert_eq!(old_output, [0xa5, 0x33, 0xa5]);
                assert_eq!(
                    storage,
                    if length == 0 {
                        [[0xa5; 5]; 5]
                    } else {
                        [
                            [0xa5, 42, 43, 0xa5, 0xa5],
                            [0xa5; 5],
                            [0xa5; 5],
                            [0xa5, 41, 0xa5, 0xa5, 0xa5],
                            [0xa5; 5],
                        ]
                    }
                );
            }
        }
    }

    #[test]
    fn stored_public_call_distinguishes_final_completion_and_buffer_exhaustion() {
        use super::super::{state::Flags, stream_accounting};
        use core::ffi::c_ulong;

        let input = [41, 42, 43, 0xfe];
        for last in [false, true] {
            for pending in [0, 3] {
                for offered in [0, 1, 3, 4] {
                    for capacity in [0, 1, 3, 5] {
                        for flush in [InflateFlush::NoFlush, InflateFlush::Finish] {
                            let copied = pending.min(offered).min(capacity);
                            if !last && copied == pending && offered != pending {
                                continue;
                            }
                            let mut old_output = [0xa5; 3];
                            let mut output = [0xa5; 7];
                            let mut state = State::new(&[], Writer::new(&mut old_output[1..2]));
                            state.writer.push(0x33);
                            state.mode = Mode::CopyBlock;
                            state.flags.update(Flags::IS_LAST_BLOCK, last);
                            state.wrap = 0;
                            state.length = pending;
                            state.total = usize::MAX - 1;
                            state.checksum = 31;
                            // SAFETY: the offered initialized prefix remains live through this call.
                            unsafe { state.prepare_call_input(input.as_ptr(), offered, flush) };
                            let previous = state.install_call_output(
                                Writer::new(&mut output[1..1 + capacity]),
                                offered,
                                capacity,
                            );
                            let code = state.dispatch();
                            let mut next_in = input.as_ptr() as *mut u8;
                            let mut avail_in = offered as u32;
                            let mut total_in = c_ulong::MAX;
                            let mut next_out = core::ptr::null_mut();
                            let mut avail_out = capacity as u32;
                            let mut total_out = 0;
                            let (consumed, written) = stream_accounting::settle(
                                &state.bit_reader,
                                &mut state.writer,
                                state.out_available,
                                &mut state.total,
                                &mut next_in,
                                &mut avail_in,
                                &mut total_in,
                                &mut next_out,
                                &mut avail_out,
                                &mut total_out,
                            );
                            if stream_accounting::window_update_required(
                                state.window.size(),
                                state.mode,
                                flush,
                                written,
                            ) {
                                state.append_output_history(written);
                            }
                            let code =
                                stream_accounting::finish_code(code, flush, consumed, written);
                            assert_eq!(
                                code,
                                if copied == pending && last {
                                    ReturnCode::StreamEnd
                                } else if copied == 0 || flush == InflateFlush::Finish {
                                    ReturnCode::BufError
                                } else {
                                    ReturnCode::Ok
                                }
                            );
                            assert_eq!((consumed, written), (copied, copied));
                            assert_eq!(state.length, pending - copied);
                            assert_eq!(
                                state.decoding_state(),
                                (if last { 64 } else { 0 })
                                    | (if copied == pending { 0 } else { 256 })
                            );
                            assert!(if copied < pending {
                                matches!(state.mode, Mode::CopyBlock)
                            } else if last {
                                matches!(state.mode, Mode::Done)
                            } else {
                                matches!(state.mode, Mode::TypeDo)
                            });
                            assert_eq!(state.bit_reader.as_slice(), &input[copied..offered]);
                            assert_eq!(next_in, input[copied..].as_ptr() as *mut u8);
                            assert_eq!(next_out, state.writer.next_out() as *mut u8);
                            assert_eq!(
                                (avail_in, avail_out),
                                ((offered - copied) as u32, (capacity - copied) as u32)
                            );
                            assert_eq!(total_in, c_ulong::MAX.wrapping_add(copied as c_ulong));
                            assert_eq!(state.total, (usize::MAX - 1).wrapping_add(copied));
                            assert_eq!(total_out, state.total as c_ulong);
                            assert_eq!(state.checksum, 31);
                            assert_eq!(previous.filled(), &[0x33]);
                            assert_eq!(state.writer.filled(), &input[..copied]);
                            assert_eq!(old_output, [0xa5, 0x33, 0xa5]);
                            assert_eq!(output[0], 0xa5);
                            assert!(output[1 + copied..].iter().all(|byte| *byte == 0xa5));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn stored_action_publication_preserves_payload_and_exact_exit_state() {
        let input = [11, 12, 13];
        for mode in [Mode::Stored, Mode::CopyBlock] {
            for action in [
                StoredAction::NeedHeader,
                StoredAction::InvalidLength,
                StoredAction::Yield,
                StoredAction::Advance(Mode::CopyBlock),
                StoredAction::Advance(Mode::Type),
            ] {
                let mut output = [0xa5; 4];
                let mut state = State::new(&input, Writer::new(&mut output[1..3]));
                state.writer.push(0x33);
                state.mode = Mode::TypeDo;
                state.length = 7;
                state.total = 23;
                state.checksum = 31;
                state.error_message = Some("previous\0");
                let result = state.finish_stored_action(mode, action);
                match action {
                    StoredAction::Advance(next) => {
                        assert!(matches!(
                            (result, next),
                            (StoredStep::Next(Mode::Type), Mode::Type)
                                | (StoredStep::Next(Mode::CopyBlock), Mode::CopyBlock)
                        ));
                        assert!(matches!(state.mode, Mode::TypeDo));
                        assert_eq!(state.error_message, Some("previous\0"));
                    }
                    StoredAction::InvalidLength => {
                        assert!(matches!(result, StoredStep::Return(ReturnCode::DataError)));
                        assert!(matches!(state.mode, Mode::Bad));
                        assert_eq!(state.error_message, Some("invalid stored block lengths\0"));
                    }
                    StoredAction::NeedHeader => {
                        assert!(matches!(result, StoredStep::Return(ReturnCode::Ok)));
                        assert!(matches!(
                            (mode, state.mode),
                            (Mode::Stored, Mode::Stored) | (Mode::CopyBlock, Mode::CopyBlock)
                        ));
                        assert_eq!(state.error_message, Some("previous\0"));
                    }
                    StoredAction::Yield => {
                        assert!(matches!(result, StoredStep::Return(ReturnCode::Ok)));
                        assert!(matches!(state.mode, Mode::CopyBlock));
                        assert_eq!(state.error_message, Some("previous\0"));
                    }
                }
                assert_eq!((state.length, state.total, state.checksum), (7, 23, 31));
                assert_eq!(state.bit_reader.as_slice(), input);
                assert_eq!(state.writer.filled(), &[0x33]);
                assert_eq!(output, [0xa5, 0x33, 0xa5, 0xa5]);
            }
        }
    }

    #[test]
    fn stored_dispatch_preserves_tree_yield_and_payload_resume() {
        for flush in [InflateFlush::NoFlush, InflateFlush::Trees] {
            let input = [3, 0, 0xfc, 0xff, 41];
            let rest = [42, 43];
            let mut first = [0xa5; 4];
            let mut second = [0xa5; 3];
            let mut state = State::new(&input, Writer::new(&mut first[1..3]));
            state.flush = flush;
            state.mode = Mode::Stored;
            state.checksum = 123;

            let action = state.advance_stored(Mode::Stored);
            assert!(match flush {
                InflateFlush::Trees => matches!(action, StoredAction::Yield),
                _ => matches!(action, StoredAction::Advance(Mode::CopyBlock)),
            });
            assert_eq!(state.bit_reader.as_slice(), &[41]);
            assert_eq!(state.length, 3);
            assert_eq!(state.writer.len(), 0);

            assert!(matches!(
                state.advance_stored(Mode::CopyBlock),
                StoredAction::Yield
            ));
            assert_eq!(state.writer.filled(), &[41]);
            assert!(state.bit_reader.as_slice().is_empty());
            assert_eq!(state.length, 2);
            assert!(matches!(
                state.advance_stored(Mode::CopyBlock),
                StoredAction::Yield
            ));
            // SAFETY: rest remains live and readable for the resumed decoder.
            unsafe { state.supply_input(rest.as_ptr(), rest.len()) };
            assert!(matches!(
                state.advance_stored(Mode::CopyBlock),
                StoredAction::Yield
            ));
            assert_eq!(state.writer.filled(), &[41, 42]);
            assert_eq!(state.bit_reader.as_slice(), &[43]);
            assert_eq!(state.length, 1);
            assert!(matches!(
                state.advance_stored(Mode::CopyBlock),
                StoredAction::Yield
            ));
            assert_eq!(state.bit_reader.as_slice(), &[43]);

            let previous = state.replace_output(Writer::new(&mut second[1..2]));
            assert_eq!(previous.filled(), &[41, 42]);
            assert!(matches!(
                state.advance_stored(Mode::CopyBlock),
                StoredAction::Advance(Mode::Type)
            ));
            assert_eq!(state.length, 0);
            assert!(state.bit_reader.as_slice().is_empty());
            assert_eq!(state.checksum, 123);
            assert!(matches!(state.mode, Mode::Stored));
            assert_eq!(first, [0xa5, 41, 42, 0xa5]);
            assert_eq!(second, [0xa5, 43, 0xa5]);
        }
    }

    #[test]
    fn stored_dispatch_distinguishes_incomplete_and_invalid_headers() {
        for (input, invalid) in [
            (&[][..], false),
            (&[3, 0, 0xfc][..], false),
            (&[3, 0, 0, 0][..], true),
        ] {
            let mut output = [0xa5; 4];
            let mut state = State::new(input, Writer::new(&mut output));
            state.length = 99;
            let action = state.advance_stored(Mode::Stored);
            assert!(if invalid {
                matches!(action, StoredAction::InvalidLength)
            } else {
                matches!(action, StoredAction::NeedHeader)
            });
            assert_eq!(state.length, 99);
            assert_eq!(state.writer.len(), 0);
            assert!(state.bit_reader.as_slice().is_empty());
            assert_eq!(output, [0xa5; 4]);
        }
    }

    #[test]
    fn stored_header_resupply_keeps_partial_length_across_empty_offers() {
        for invalid in [false, true] {
            for cut in 0..4 {
                let input = [3, 0, if invalid { 0 } else { 0xfc }, 0xff, 41, 42, 43];
                let mut output = [0xa5; 5];
                let mut state = State::new(&input[..cut], Writer::new(&mut output[1..4]));
                state.mode = Mode::Stored;
                state.length = 99;
                assert!(matches!(
                    state.advance_stored(Mode::Stored),
                    StoredAction::NeedHeader
                ));
                let held = state.bit_reader.hold();
                assert_eq!(state.bit_reader.bits_in_buffer() as usize, 8 * cut);
                assert_eq!(state.length, 99);
                // SAFETY: this empty offer consumes no memory and input remains live.
                unsafe { state.supply_input(input.as_ptr(), 0) };
                assert!(matches!(
                    state.advance_stored(Mode::Stored),
                    StoredAction::NeedHeader
                ));
                assert_eq!(state.bit_reader.hold(), held);
                assert_eq!(state.bit_reader.bits_in_buffer() as usize, 8 * cut);
                let rest = &input[cut..];
                // SAFETY: rest remains initialized and readable throughout resumption.
                unsafe { state.supply_input(rest.as_ptr(), rest.len()) };
                let action = state.advance_stored(Mode::Stored);
                assert_eq!(state.bit_reader.as_slice(), &[41, 42, 43]);
                if invalid {
                    assert!(matches!(action, StoredAction::InvalidLength));
                    assert_eq!(state.length, 99);
                    assert_eq!(state.bit_reader.bits_in_buffer(), 32);
                    assert_eq!(state.writer.len(), 0);
                    assert_eq!(output, [0xa5; 5]);
                } else {
                    assert!(matches!(action, StoredAction::Advance(Mode::CopyBlock)));
                    assert_eq!(state.length, 3);
                    assert_eq!(state.bit_reader.bits_in_buffer(), 0);
                    assert!(matches!(
                        state.advance_stored(Mode::CopyBlock),
                        StoredAction::Advance(Mode::Type)
                    ));
                    assert_eq!(state.writer.filled(), &[41, 42, 43]);
                    assert_eq!(output, [0xa5, 41, 42, 43, 0xa5]);
                }
            }
        }
    }

    #[test]
    fn stored_io_schedules_preserve_combined_prefix_and_owners() {
        let payload = [41, 42, 43];
        let header = [3, 0, 0xfc, 0xff];
        let capacities = [1, 1, 0, 1];
        for offers in [vec![], vec![0, 0], vec![0, 2, 0], vec![0, 1, 0, 2]] {
            for initial_space in [0, 1, 3] {
                let mut first = vec![0xa5; initial_space + 3];
                let mut buffers: Vec<Vec<u8>> = capacities
                    .iter()
                    .map(|&capacity| vec![0xa5; capacity + 2])
                    .collect();
                let mut offered = 0;
                {
                    let mut outputs: Vec<_> = buffers
                        .iter_mut()
                        .map(|buffer| {
                            let end = buffer.len() - 1;
                            Writer::new(&mut buffer[1..end])
                        })
                        .collect();
                    let mut state = State::new(&[], Writer::new(&mut first[1..2 + initial_space]));
                    state.writer.push(0x33);
                    state.mode = Mode::Stored;
                    state.flush = InflateFlush::NoFlush;
                    let mut header_offered = 0;
                    for amount in [0, 1, 0, 1, 1, 1] {
                        let input = &header[header_offered..header_offered + amount];
                        // SAFETY: every header offer remains live and initialized.
                        unsafe { state.supply_input(input.as_ptr(), input.len()) };
                        header_offered += amount;
                        let next = match state.advance_stored(Mode::Stored) {
                            StoredAction::NeedHeader => Mode::Stored,
                            StoredAction::Advance(next) => next,
                            _ => panic!("valid stored header must not fail"),
                        };
                        state.publish_dispatch(next, crate::ReturnCode::Ok);
                    }
                    assert_eq!(state.length, payload.len());
                    assert_eq!(state.writer.filled(), &[0x33]);
                    assert!(matches!(state.mode, Mode::CopyBlock));
                    let mut retired = Vec::new();
                    for &offer in &offers {
                        if offered == payload.len() {
                            break;
                        }
                        let amount = core::cmp::min(offer, payload.len() - offered);
                        let input = &payload[offered..offered + amount];
                        // SAFETY: every offer is a live initialized subrange of payload.
                        unsafe { state.supply_input(input.as_ptr(), input.len()) };
                        let next = match state.advance_stored(Mode::CopyBlock) {
                            StoredAction::Yield => Mode::CopyBlock,
                            StoredAction::Advance(next) => next,
                            _ => panic!("stored payload copying must not fail"),
                        };
                        state.publish_dispatch(next, crate::ReturnCode::Ok);
                        while state.length > 0 && state.bit_reader.bytes_remaining() > 0 {
                            let previous = state.replace_output(outputs.pop().unwrap());
                            let next = match state.advance_stored(Mode::CopyBlock) {
                                StoredAction::Yield => Mode::CopyBlock,
                                StoredAction::Advance(next) => next,
                                _ => panic!("stored payload copying must not fail"),
                            };
                            state.publish_dispatch(next, crate::ReturnCode::Ok);
                            retired.push(previous);
                        }
                        offered += amount;
                        assert!(state.bit_reader.as_slice().is_empty());
                        assert_eq!(state.length, payload.len() - offered);
                        assert_eq!(
                            offered + state.writer.capacity() - state.writer.len()
                                + outputs.iter().map(Writer::capacity).sum::<usize>(),
                            initial_space + capacities.iter().sum::<usize>()
                        );
                    }
                    let mut decoded = Vec::new();
                    for writer in &retired {
                        decoded.extend_from_slice(writer.filled());
                        assert_eq!(writer.len(), writer.capacity());
                    }
                    decoded.extend_from_slice(state.writer.filled());
                    assert_eq!(decoded[0], 0x33);
                    assert_eq!(&decoded[1..], &payload[..offered]);
                    assert_eq!(retired.len() + outputs.len(), capacities.len());
                    assert!(if state.length == 0 {
                        matches!(state.mode, Mode::Type)
                    } else {
                        matches!(state.mode, Mode::CopyBlock)
                    });
                }
                let mut copied = core::cmp::min(initial_space, offered);
                let mut expected_first = vec![0xa5; first.len()];
                expected_first[1] = 0x33;
                expected_first[2..2 + copied].copy_from_slice(&payload[..copied]);
                assert_eq!(first, expected_first);
                for (buffer, &capacity) in buffers.iter().zip(&capacities).rev() {
                    let amount = core::cmp::min(capacity, offered - copied);
                    let mut expected = vec![0xa5; buffer.len()];
                    expected[1..1 + amount].copy_from_slice(&payload[copied..copied + amount]);
                    assert_eq!(*buffer, expected);
                    copied += amount;
                }
                assert_eq!(copied, offered);
            }
        }
    }

    #[test]
    fn stored_output_schedules_preserve_retired_owners_and_input_tail() {
        for length in [0, 3, 511] {
            for capacities in [vec![], vec![0, 0], vec![1, 0, 2], vec![0, 2], vec![512]] {
                let mut input: Vec<u8> = (0..length).map(|i| (i % 251) as u8).collect();
                input.extend_from_slice(&[0x5a, 0x6b]);
                for available in [0, length / 2, input.len()] {
                    let input = &input[..available];
                    for initial_space in [0, 1, 8] {
                        let mut first = vec![0xa5; initial_space + 3];
                        let mut expected_first = first.clone();
                        expected_first[1] = 0x33;
                        let mut buffers: Vec<Vec<u8>> = capacities
                            .iter()
                            .map(|&capacity| vec![0xa5; capacity + 2])
                            .collect();
                        let mut expected = buffers.clone();
                        let mut copied =
                            core::cmp::min(initial_space, core::cmp::min(length, input.len()));
                        expected_first[2..2 + copied].copy_from_slice(&input[..copied]);
                        for (buffer, &capacity) in expected.iter_mut().zip(&capacities).rev() {
                            let amount = core::cmp::min(
                                capacity,
                                core::cmp::min(length, input.len()) - copied,
                            );
                            buffer[1..1 + amount].copy_from_slice(&input[copied..copied + amount]);
                            copied += amount;
                        }
                        {
                            let mut outputs: Vec<_> = buffers
                                .iter_mut()
                                .map(|buffer| {
                                    let end = buffer.len() - 1;
                                    Writer::new(&mut buffer[1..end])
                                })
                                .collect();
                            let mut state =
                                State::new(input, Writer::new(&mut first[1..2 + initial_space]));
                            state.writer.push(0x33);
                            state.length = length;
                            state.mode = Mode::CopyBlock;
                            state.checksum = 123;
                            let mut retired = Vec::new();
                            let next = match state.advance_stored(Mode::CopyBlock) {
                                StoredAction::Yield => Mode::CopyBlock,
                                StoredAction::Advance(next) => next,
                                _ => panic!("stored payload copying must not fail"),
                            };
                            state.publish_dispatch(next, crate::ReturnCode::Ok);
                            while !outputs.is_empty()
                                && state.length > 0
                                && state.bit_reader.bytes_remaining() > 0
                            {
                                let previous = state.replace_output(outputs.pop().unwrap());
                                let next = match state.advance_stored(Mode::CopyBlock) {
                                    StoredAction::Yield => Mode::CopyBlock,
                                    StoredAction::Advance(next) => next,
                                    _ => panic!("stored payload copying must not fail"),
                                };
                                state.publish_dispatch(next, crate::ReturnCode::Ok);
                                retired.push(previous);
                            }
                            let mut decoded = Vec::new();
                            for writer in &retired {
                                decoded.extend_from_slice(writer.filled());
                                assert_eq!(writer.len(), writer.capacity());
                            }
                            decoded.extend_from_slice(state.writer.filled());
                            assert_eq!(decoded[0], 0x33);
                            assert_eq!(&decoded[1..], &input[..copied]);
                            assert_eq!(
                                copied + state.writer.capacity() - state.writer.len()
                                    + outputs.iter().map(Writer::capacity).sum::<usize>(),
                                initial_space + capacities.iter().sum::<usize>()
                            );
                            assert_eq!(retired.len() + outputs.len(), capacities.len());
                            assert_eq!(state.bit_reader.as_slice(), &input[copied..]);
                            assert_eq!(state.length, length - copied);
                            assert_eq!(state.checksum, 123);
                            assert!(if state.length == 0 {
                                matches!(state.mode, Mode::Type)
                            } else {
                                matches!(state.mode, Mode::CopyBlock)
                            });
                        }
                        assert_eq!(buffers, expected);
                        assert_eq!(first, expected_first);
                    }
                }
            }
        }
    }

    #[test]
    fn stored_stream_io_schedules_preserve_terminal_and_owners() {
        let capacities = [8, 1, 0, 1];
        for payloads in [
            vec![vec![]],
            vec![vec![], vec![41, 42, 43], vec![44]],
            vec![vec![], vec![41, 42, 43], vec![44], vec![]],
        ] {
            let mut input = Vec::new();
            let mut expected = Vec::new();
            for (index, payload) in payloads.iter().enumerate() {
                let length = payload.len() as u16;
                input.push(u8::from(index + 1 == payloads.len()));
                input.extend_from_slice(&length.to_le_bytes());
                input.extend_from_slice(&(!length).to_le_bytes());
                input.extend_from_slice(payload);
                expected.extend_from_slice(payload);
            }
            for flush in [InflateFlush::NoFlush, InflateFlush::Finish] {
                for offers in [[0, 1, 0, 1, 1], [0, 3, 0, 1, 1]] {
                    for initial_space in [0, 1, 4] {
                        let mut first = vec![0xa5; initial_space + 3];
                        let mut buffers: Vec<Vec<u8>> = capacities
                            .iter()
                            .map(|&capacity| vec![0xa5; capacity + 2])
                            .collect();
                        {
                            let mut outputs: Vec<_> = buffers
                                .iter_mut()
                                .map(|buffer| {
                                    let end = buffer.len() - 1;
                                    Writer::new(&mut buffer[1..end])
                                })
                                .collect();
                            let mut state =
                                State::new(&[], Writer::new(&mut first[1..2 + initial_space]));
                            state.writer.push(0x33);
                            state.mode = Mode::TypeDo;
                            state.flush = flush;
                            state.wrap = 0;
                            state.checksum = 123;
                            let mut retired = Vec::new();
                            let mut used = 0;
                            let mut frames = 0;
                            loop {
                                assert!(matches!(state.next_block_mode(), Some(Mode::TypeDo)));
                                state.publish_dispatch(Mode::TypeDo, crate::ReturnCode::Ok);
                                let chunk = &input[used..used + 1];
                                // SAFETY: all offers borrow live, initialized input subranges.
                                unsafe { state.supply_input(chunk.as_ptr(), chunk.len()) };
                                used += 1;
                                let last = match state.advance_block_type() {
                                    super::super::type_dispatch::TypeAction::Advance {
                                        next: Mode::Stored,
                                        last,
                                    } => last,
                                    _ => panic!("expected stored block"),
                                };
                                state.publish_dispatch(Mode::Stored, crate::ReturnCode::Ok);
                                assert!(matches!(
                                    state.advance_stored(Mode::Stored),
                                    StoredAction::NeedHeader
                                ));
                                for amount in [0, 1, 0, 1, 1, 1] {
                                    let chunk = &input[used..used + amount];
                                    // SAFETY: chunk remains live and initialized.
                                    unsafe { state.supply_input(chunk.as_ptr(), chunk.len()) };
                                    used += amount;
                                    let next = match state.advance_stored(Mode::Stored) {
                                        StoredAction::NeedHeader => Mode::Stored,
                                        StoredAction::Advance(next) => next,
                                        _ => panic!("valid stored header must not fail"),
                                    };
                                    state.publish_dispatch(next, crate::ReturnCode::Ok);
                                }
                                for offer in offers {
                                    let amount = core::cmp::min(offer, state.length);
                                    let chunk = &input[used..used + amount];
                                    // SAFETY: chunk remains live and initialized.
                                    unsafe { state.supply_input(chunk.as_ptr(), chunk.len()) };
                                    used += amount;
                                    let next = match state.advance_stored(Mode::CopyBlock) {
                                        StoredAction::Yield => Mode::CopyBlock,
                                        StoredAction::Advance(next) => next,
                                        _ => panic!("stored payload copying must not fail"),
                                    };
                                    state.publish_dispatch(next, crate::ReturnCode::Ok);
                                    while state.length > 0 && state.bit_reader.bytes_remaining() > 0
                                    {
                                        retired.push(state.replace_output(outputs.pop().unwrap()));
                                        let next = match state.advance_stored(Mode::CopyBlock) {
                                            StoredAction::Yield => Mode::CopyBlock,
                                            StoredAction::Advance(next) => next,
                                            _ => panic!("stored payload copying must not fail"),
                                        };
                                        state.publish_dispatch(next, crate::ReturnCode::Ok);
                                    }
                                    assert!(state.bit_reader.as_slice().is_empty());
                                    if state.length == 0 {
                                        break;
                                    }
                                }
                                assert_eq!(state.length, 0);
                                assert!(matches!(state.mode, Mode::Type));
                                assert_eq!(state.bit_reader.bits_in_buffer(), 0);
                                frames += 1;
                                if last {
                                    break;
                                }
                            }
                            assert_eq!(frames, payloads.len());
                            assert_eq!(used, input.len());
                            assert!(matches!(
                                state.advance_block_type(),
                                super::super::type_dispatch::TypeAction::Advance {
                                    next: Mode::Check,
                                    last: true
                                }
                            ));
                            assert!(!state.checksum_required());
                            state.publish_dispatch(Mode::Length, crate::ReturnCode::Ok);
                            assert_eq!(state.finish_stream_length(), crate::ReturnCode::StreamEnd);
                            assert!(matches!(state.mode, Mode::Done));
                            assert_eq!(state.checksum, 123);
                            let mut decoded = Vec::new();
                            for writer in &retired {
                                decoded.extend_from_slice(writer.filled());
                                assert_eq!(writer.len(), writer.capacity());
                            }
                            decoded.extend_from_slice(state.writer.filled());
                            assert_eq!(decoded[0], 0x33);
                            assert_eq!(&decoded[1..], expected);
                            assert_eq!(retired.len() + outputs.len(), capacities.len());
                            assert_eq!(
                                expected.len() + state.writer.capacity() - state.writer.len()
                                    + outputs.iter().map(Writer::capacity).sum::<usize>(),
                                initial_space + capacities.iter().sum::<usize>()
                            );
                        }
                        let mut copied = core::cmp::min(initial_space, expected.len());
                        let mut expected_first = vec![0xa5; first.len()];
                        expected_first[1] = 0x33;
                        expected_first[2..2 + copied].copy_from_slice(&expected[..copied]);
                        assert_eq!(first, expected_first);
                        for (buffer, &capacity) in buffers.iter().zip(&capacities).rev() {
                            let amount = core::cmp::min(capacity, expected.len() - copied);
                            let mut expected_buffer = vec![0xa5; buffer.len()];
                            expected_buffer[1..1 + amount]
                                .copy_from_slice(&expected[copied..copied + amount]);
                            assert_eq!(*buffer, expected_buffer);
                            copied += amount;
                        }
                        assert_eq!(copied, expected.len());
                    }
                }
            }
        }
    }

    #[test]
    fn stored_frame_input_schedules_preserve_terminal_and_guards() {
        let input = [
            0, 0, 0, 0xff, 0xff, 0, 3, 0, 0xfc, 0xff, 41, 42, 43, 1, 1, 0, 0xfe, 0xff, 44,
        ];
        for flush in [InflateFlush::NoFlush, InflateFlush::Finish] {
            let mut output = [0xa5; 6];
            let mut state = State::new(&[], Writer::new(&mut output[1..5]));
            state.mode = Mode::TypeDo;
            state.flush = flush;
            state.wrap = 0;
            state.checksum = 123;
            let mut used = 0;
            let mut frames = 0;
            loop {
                assert!(matches!(state.next_block_mode(), Some(Mode::TypeDo)));
                state.publish_dispatch(Mode::TypeDo, crate::ReturnCode::Ok);
                let chunk = &input[used..used + 1];
                // SAFETY: input and all offered subranges remain live throughout this loop.
                unsafe { state.supply_input(chunk.as_ptr(), chunk.len()) };
                let last = match state.advance_block_type() {
                    super::super::type_dispatch::TypeAction::Advance {
                        next: Mode::Stored,
                        last,
                    } => last,
                    _ => panic!("expected stored block"),
                };
                used += 1;
                state.publish_dispatch(Mode::Stored, crate::ReturnCode::Ok);
                assert!(matches!(
                    state.advance_stored(Mode::Stored),
                    StoredAction::NeedHeader
                ));
                assert_eq!(state.bit_reader.bits_in_buffer(), 0);
                for amount in [0, 1, 0, 1, 1, 1] {
                    let chunk = &input[used..used + amount];
                    // SAFETY: chunk is an initialized subrange of input.
                    unsafe { state.supply_input(chunk.as_ptr(), chunk.len()) };
                    used += amount;
                    let next = match state.advance_stored(Mode::Stored) {
                        StoredAction::NeedHeader => Mode::Stored,
                        StoredAction::Advance(next) => next,
                        _ => panic!("valid stored header must not fail"),
                    };
                    state.publish_dispatch(next, crate::ReturnCode::Ok);
                }
                for offer in [0, 1, 0, 1, 1] {
                    let amount = core::cmp::min(offer, state.length);
                    let chunk = &input[used..used + amount];
                    // SAFETY: chunk is an initialized subrange of input.
                    unsafe { state.supply_input(chunk.as_ptr(), chunk.len()) };
                    used += amount;
                    let next = match state.advance_stored(Mode::CopyBlock) {
                        StoredAction::Yield => Mode::CopyBlock,
                        StoredAction::Advance(next) => next,
                        _ => panic!("stored payload copying must not fail"),
                    };
                    state.publish_dispatch(next, crate::ReturnCode::Ok);
                    if state.length == 0 {
                        break;
                    }
                }
                assert_eq!(state.length, 0);
                assert!(matches!(state.mode, Mode::Type));
                assert!(state.bit_reader.as_slice().is_empty());
                frames += 1;
                if last {
                    break;
                }
            }
            assert_eq!(frames, 3);
            assert_eq!(used, input.len());
            assert!(matches!(
                state.advance_block_type(),
                super::super::type_dispatch::TypeAction::Advance {
                    next: Mode::Check,
                    last: true
                }
            ));
            assert!(!state.checksum_required());
            state.publish_dispatch(Mode::Length, crate::ReturnCode::Ok);
            assert_eq!(state.finish_stream_length(), crate::ReturnCode::StreamEnd);
            assert!(matches!(state.mode, Mode::Done));
            assert_eq!(state.writer.filled(), &[41, 42, 43, 44]);
            assert_eq!(state.checksum, 123);
            assert_eq!(output, [0xa5, 41, 42, 43, 44, 0xa5]);
        }
    }

    #[test]
    fn stored_body_input_schedules_preserve_prefix_and_guards() {
        for length in [0u16, 3, 511, u16::MAX] {
            let payload: Vec<u8> = (0..length).map(|i| i.wrapping_mul(17) as u8).collect();
            let mut input = Vec::from(length.to_le_bytes());
            input.extend_from_slice(&(!length).to_le_bytes());
            input.extend_from_slice(&payload);
            for offers in [vec![], vec![0, 0], vec![0, 2, 0, 1], [0, 255].repeat(258)] {
                let mut output = vec![0xa5; payload.len() + 2];
                let mut state = State::new(&[], Writer::new(&mut output[1..=payload.len()]));
                state.mode = Mode::Stored;
                state.flush = InflateFlush::NoFlush;
                state.checksum = 123;
                let mut offered = 0;
                for amount in [0, 1, 0, 2, 1] {
                    let chunk = &input[offered..offered + amount];
                    // SAFETY: input remains initialized and live throughout the schedule.
                    unsafe { state.supply_input(chunk.as_ptr(), chunk.len()) };
                    offered += amount;
                    let next = match state.advance_stored(Mode::Stored) {
                        StoredAction::NeedHeader => Mode::Stored,
                        StoredAction::Advance(next) => next,
                        _ => panic!("valid stored header must not fail"),
                    };
                    state.publish_dispatch(next, crate::ReturnCode::Ok);
                    assert!(state.bit_reader.as_slice().is_empty());
                }
                assert!(matches!(state.mode, Mode::CopyBlock));
                assert_eq!(state.length, payload.len());
                let mut copied = 0;
                for offer in core::iter::once(0).chain(offers) {
                    let amount = core::cmp::min(offer as usize, payload.len() - copied);
                    let chunk = &input[4 + copied..4 + copied + amount];
                    // SAFETY: chunk is a live, initialized subrange of input.
                    unsafe { state.supply_input(chunk.as_ptr(), chunk.len()) };
                    let next = match state.advance_stored(Mode::CopyBlock) {
                        StoredAction::Yield => Mode::CopyBlock,
                        StoredAction::Advance(next) => next,
                        _ => panic!("stored payload copying must not fail"),
                    };
                    state.publish_dispatch(next, crate::ReturnCode::Ok);
                    copied += amount;
                    assert_eq!(state.writer.filled(), &payload[..copied]);
                    assert_eq!(state.length, payload.len() - copied);
                    assert_eq!(state.bit_reader.bits_in_buffer(), 0);
                    assert!(state.bit_reader.as_slice().is_empty());
                    assert_eq!(state.checksum, 123);
                    if copied == payload.len() {
                        assert!(matches!(state.mode, Mode::Type));
                        break;
                    }
                    assert!(matches!(state.mode, Mode::CopyBlock));
                }
                assert_eq!(output[0], 0xa5);
                assert_eq!(&output[1..1 + copied], &payload[..copied]);
                assert!(output[1 + copied..].iter().all(|&byte| byte == 0xa5));
            }
        }
    }
}
