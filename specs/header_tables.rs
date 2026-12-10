use crate::constructor_table_specs as constructor;
use crate::header_state::{Codes, Mode, Table};
use crate::header_tables::{HeaderResult, InstallOutcome};
use crate::huffman::InflateTable;
use crate::huffman_specs::Alphabet;
use crate::Code;
use crate::{header_loop_specs as lengths, header_transition_specs as wire};
use vstd::prelude::*;

verus! {

pub(crate) struct HeaderBoundary {
    pub table: Table,
    pub next: usize,
    pub work: Seq<u16>,
}

// DEFLATE RFC 1951 sections 3.2.5 and 3.2.7: Connect completed lengths and an end-of-block code to implementation table installation.
pub(crate) open spec fn from_header(
    boundary: HeaderBoundary, outcome: InstallOutcome,
    lengths: Seq<u16>, counts: (usize, usize, usize), have: nat, header_codes: Seq<Code>,
    mode: Mode, len: Table, original_dist: Table, dist: Table, next: usize,
    original_literals: Seq<Code>, literals: Seq<Code>,
    original_distances: Seq<Code>, distances: Seq<Code>, work: Seq<u16>,
) -> bool {
    crate::header_state::state_valid(Mode::CodeLens, counts, boundary.table,
        boundary.next, lengths, have, header_codes)
        && have == counts.0 + counts.1 && lengths[256] != 0
        && result(outcome, lengths, counts.0, counts.1, mode,
            boundary.table, len, original_dist, dist, boundary.next, next,
            original_literals, literals, original_distances, distances, boundary.work, work)
}

// DEFLATE RFC 1951 section 3.2.7: Helper comparing implementation table identity and lookup width, not an encoded field.
pub(crate) open spec fn same_table(left: Table, right: Table) -> bool {
    left.codes == right.codes && left.bits == right.bits
}

// DEFLATE RFC 1951 sections 3.2.2 and 3.2.7: Model sequential payload-table construction under implementation root widths and capacity limits.
pub(crate) open spec fn complete_chain(
    lengths: Seq<u16>, nlen: usize, ndist: usize, len: Table, dist: Table, next: usize,
    original_literals: Seq<Code>, literals: Seq<Code>,
    original_distances: Seq<Code>, distances: Seq<Code>,
    original_work: Seq<u16>, work: Seq<u16>,
    literal_used: usize, distance_used: usize, literal_work: Seq<u16>,
) -> bool {
    literal_used <= 1332 && distance_used <= 592
        && next == literal_used + distance_used
        && constructor::result(Alphabet::LiteralLengths, lengths.subrange(0, nlen as int), 10,
            original_literals, literals, original_work, literal_work,
            InflateTable::Success { root: len.bits, used: literal_used })
        && constructor::result(Alphabet::Distances,
            lengths.subrange(nlen as int, (nlen + ndist) as int), 9,
            original_distances, distances, literal_work, work,
            InflateTable::Success { root: dist.bits, used: distance_used })
}

// DEFLATE RFC 1951 sections 3.2.2 and 3.2.7: Model payload-table installation outcomes and implementation state changes.
pub(crate) open spec fn result(
    outcome: InstallOutcome, lengths: Seq<u16>, nlen: usize, ndist: usize,
    mode: Mode, original_len: Table, len: Table, original_dist: Table, dist: Table,
    original_next: usize, next: usize,
    original_literals: Seq<Code>, literals: Seq<Code>,
    original_distances: Seq<Code>, distances: Seq<Code>,
    original_work: Seq<u16>, work: Seq<u16>,
) -> bool {
    let literal_lengths = lengths.subrange(0, nlen as int);
    let distance_lengths = lengths.subrange(nlen as int, (nlen + ndist) as int);
    match outcome {
        InstallOutcome::InvalidLiterals =>
            mode == Mode::Bad && same_table(len, original_len)
                && same_table(dist, original_dist) && next == original_next
                && distances == original_distances
                && constructor::result(Alphabet::LiteralLengths, literal_lengths, 10,
                    original_literals, literals, original_work, work, InflateTable::InvalidCode),
        InstallOutcome::InvalidDistances =>
            mode == Mode::Bad && len.codes == Codes::Len
                && same_table(dist, original_dist)
                && constructor::result(Alphabet::LiteralLengths, literal_lengths, 10,
                    original_literals, literals, original_work, work,
                    InflateTable::Success { root: len.bits, used: next })
                && constructor::result(Alphabet::Distances, distance_lengths, 9,
                    original_distances, distances, work, work, InflateTable::InvalidCode),
        InstallOutcome::Complete =>
            mode == Mode::Len_ && len.codes == Codes::Len && dist.codes == Codes::Dist
                && exists|literal_used: usize, distance_used: usize, literal_work: Seq<u16>|
                    #[trigger] complete_chain(lengths, nlen, ndist, len, dist, next,
                        original_literals, literals, original_distances, distances,
                        original_work, work, literal_used, distance_used, literal_work),
    }
}

// DEFLATE RFC 1951 section 3.2.7: Connect header decoding to payload-table installation at a shared implementation boundary.
pub(crate) open spec fn wire_install(
    boundary: HeaderBoundary, before_meta: wire::Metadata, after_meta: wire::Metadata,
    before: lengths::State, after: lengths::State, pending: Seq<bool>,
    before_header: Seq<Code>, header: Seq<Code>, before_dist: Table, dist: Table,
    before_literals: Seq<Code>, literals: Seq<Code>,
    before_distances: Seq<Code>, distances: Seq<Code>,
    before_work: Seq<u16>, work: Seq<u16>, outcome: InstallOutcome,
) -> bool {
    wire::native_result(before_meta,
        wire::metadata(Mode::CodeLens, after_meta.counts, boundary.table, boundary.next),
        before, after, pending, before_header, header, before_work, boundary.work,
        crate::header_state::HeaderAction::Complete)
        && from_header(boundary, outcome, after.lengths, after_meta.counts, after.have, header,
            after_meta.mode, after_meta.table, before_dist, dist, after_meta.next,
            before_literals, literals, before_distances, distances, work)
}

// DEFLATE RFC 1951 section 3.2.7: Model header reading or table installation with implementation preservation of untouched tables.
pub(crate) open spec fn wire_result(
    before_meta: wire::Metadata, after_meta: wire::Metadata,
    before: lengths::State, after: lengths::State, pending: Seq<bool>,
    before_header: Seq<Code>, header: Seq<Code>, before_dist: Table, dist: Table,
    before_literals: Seq<Code>, literals: Seq<Code>,
    before_distances: Seq<Code>, distances: Seq<Code>,
    before_work: Seq<u16>, work: Seq<u16>, outcome: HeaderResult,
) -> bool {
    match outcome {
        HeaderResult::Reading(action) =>
            wire::native_result(before_meta, after_meta, before, after, pending,
                before_header, header, before_work, work, action)
                && literals == before_literals && distances == before_distances
                && same_table(dist, before_dist),
        HeaderResult::Tables(installed) =>
            exists|boundary: HeaderBoundary| #[trigger] wire_install(boundary,
                before_meta, after_meta, before, after, pending, before_header, header,
                before_dist, dist, before_literals, literals, before_distances, distances,
                before_work, work, installed),
    }
}

}
