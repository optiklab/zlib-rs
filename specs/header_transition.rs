use crate::{
    bit_specs, dynamic_start_specs, header_loop_specs as lengths, header_producer_specs,
    header_state::{self, Codes, HeaderAction, Mode, Table},
    huffman::{header_phase, DynamicHeaderOutcome, HeaderPhase, HeaderReadOutcome, HeaderStep},
    huffman_specs, Code,
};
use vstd::prelude::*;

verus! {

pub(crate) open spec fn alphabet_outcome(step: HeaderStep) -> HeaderReadOutcome {
    match step {
        HeaderStep::InvalidAlphabet { .. } => HeaderReadOutcome::InvalidAlphabet,
        HeaderStep::Lengths { root, used, outcome, .. } =>
            HeaderReadOutcome::Lengths { root, used, outcome },
        _ => HeaderReadOutcome::NeedAlphabet,
    }
}

pub(crate) open spec fn count_outcome(step: HeaderStep) -> DynamicHeaderOutcome {
    match step {
        HeaderStep::NeedCounts => DynamicHeaderOutcome::NeedCounts,
        HeaderStep::InvalidCounts { counts } => DynamicHeaderOutcome::InvalidCounts { counts },
        HeaderStep::NeedAlphabet { counts } | HeaderStep::InvalidAlphabet { counts }
        | HeaderStep::Lengths { counts, .. } =>
            DynamicHeaderOutcome::Header { counts, outcome: alphabet_outcome(step) },
    }
}

// RFC 1951 section 3.2.7 via the independent count, alphabet and symbol relations.
// The count relation retains the explicitly documented zlib compatibility profile.
pub(crate) open spec fn phase_result(
    phase: HeaderPhase, before: lengths::State, after: lengths::State,
    pending: Seq<bool>, before_table: Seq<Code>, table: Seq<Code>,
    before_work: Seq<u16>, work: Seq<u16>, step: HeaderStep,
) -> bool {
    header_phase::step_follows(phase, step)
        && match phase {
            HeaderPhase::Counts =>
                dynamic_start_specs::result(before, after, pending,
                    before_table, table, before_work, work, count_outcome(step)),
            HeaderPhase::Alphabet { counts } =>
                header_producer_specs::result(before, after, pending,
                    counts.2 as nat, counts.0 as nat + counts.1 as nat,
                    before_table, table, before_work, work, alphabet_outcome(step)),
            HeaderPhase::Lengths { counts, root, .. } =>
                table == before_table && work == before_work
                    && match step {
                        HeaderStep::Lengths { outcome, .. } =>
                            forall|alphabet: Seq<u16>|
                                #[trigger] huffman_specs::header_decoding_table(
                                    alphabet, before_table, root) ==>
                                    lengths::header_result(alphabet,
                                        bit_specs::buffered_bits(before.word, before.count) + pending,
                                        pending, counts.0 as nat + counts.1 as nat,
                                        (pending.len() / 8) as nat, before, after, outcome),
                        _ => false,
                    },
        }
}

pub(crate) struct Metadata {
    pub mode: Mode,
    pub counts: (usize, usize, usize),
    pub table: Table,
    pub next: usize,
}

pub(crate) open spec fn metadata(
    mode: Mode, counts: (usize, usize, usize), table: Table, next: usize,
) -> Metadata {
    Metadata { mode, counts, table, next }
}

pub(crate) open spec fn applied(before: Metadata, after: Metadata, step: HeaderStep) -> bool {
    match step {
        HeaderStep::NeedCounts =>
            after.mode == Mode::Table && after.counts == before.counts
                && after.table == before.table && after.next == before.next,
        HeaderStep::NeedAlphabet { counts } =>
            after.mode == Mode::LenLens && after.counts == counts
                && after.table == before.table && after.next == before.next,
        HeaderStep::InvalidCounts { counts } | HeaderStep::InvalidAlphabet { counts } =>
            after.mode == Mode::Bad && after.counts == counts
                && after.table == before.table && after.next == before.next,
        HeaderStep::Lengths { counts, root, used, outcome } =>
            after.counts == counts && after.table.codes == Codes::Codes
                && after.table.bits == root && after.next == used
                && after.mode == match outcome {
                    crate::huffman::HeaderOutcome::NeedInput
                    | crate::huffman::HeaderOutcome::Complete => Mode::CodeLens,
                    _ => Mode::Bad,
                },
    }
}

pub(crate) open spec fn native_step(
    before_meta: Metadata, after_meta: Metadata,
    before: lengths::State, after: lengths::State, pending: Seq<bool>,
    before_table: Seq<Code>, table: Seq<Code>, before_work: Seq<u16>, work: Seq<u16>,
    step: HeaderStep, action: HeaderAction,
) -> bool {
    phase_result(header_state::phase(before_meta.mode, before_meta.counts,
        before_meta.table, before_meta.next), before, after, pending,
        before_table, table, before_work, work, step)
        && applied(before_meta, after_meta, step) && action == header_state::action(step)
}

pub(crate) open spec fn native_result(
    before_meta: Metadata, after_meta: Metadata,
    before: lengths::State, after: lengths::State, pending: Seq<bool>,
    before_table: Seq<Code>, table: Seq<Code>, before_work: Seq<u16>, work: Seq<u16>,
    action: HeaderAction,
) -> bool {
    exists|step: HeaderStep| #[trigger] native_step(before_meta, after_meta, before, after,
        pending, before_table, table, before_work, work, step, action)
}

}
