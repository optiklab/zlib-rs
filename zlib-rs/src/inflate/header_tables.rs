#![forbid(unsafe_code)]

#[cfg(not(verus_keep_ghost))]
use super::{
    header_state::{read_header_state, Codes, HeaderAction, Mode, Table},
    inftrees::{inflate_completed_distance_table, inflate_completed_literal_table, InflateTable},
};
#[cfg(verus_keep_ghost)]
use crate::{
    bit_specs, constructor_table_specs as constructor, dynamic_header_specs, header_loop_specs,
    header_state,
    header_state::{read_header_state, Codes, HeaderAction, Mode, Table},
    header_tables_specs as model, header_transition_specs as wire,
    huffman::{inflate_completed_distance_table, inflate_completed_literal_table, InflateTable},
    table_preparation_specs,
};
use crate::{Code, ENOUGH_DISTS, ENOUGH_LENS};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_verify)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InstallOutcome {
    InvalidLiterals,
    InvalidDistances,
    Complete,
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HeaderResult {
    Reading(HeaderAction),
    Tables(InstallOutcome),
}

impl HeaderResult {
    #[inline]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures match self {
            HeaderResult::Reading(action) => match action {
                HeaderAction::NeedInput | HeaderAction::Complete => result == None,
                HeaderAction::InvalidCounts => result == Some("too many length or distance symbols\0"),
                HeaderAction::InvalidAlphabet => result == Some("invalid code lengths set\0"),
                HeaderAction::InvalidRepeat => result == Some("invalid bit length repeat\0"),
                HeaderAction::MissingEob => result == Some("invalid code -- missing end-of-block\0"),
            },
            HeaderResult::Tables(outcome) => match outcome {
                InstallOutcome::InvalidLiterals => result == Some("invalid literal/lengths set\0"),
                InstallOutcome::InvalidDistances => result == Some("invalid distances set\0"),
                InstallOutcome::Complete => result == None,
            },
        },
    ))]
    pub(crate) fn error_message(self) -> Option<&'static str> {
        match self {
            Self::Reading(action) => action.error_message(),
            Self::Tables(outcome) => outcome.error_message(),
        }
    }
}

impl InstallOutcome {
    #[inline]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures match self {
            InstallOutcome::InvalidLiterals => result == Some("invalid literal/lengths set\0"),
            InstallOutcome::InvalidDistances => result == Some("invalid distances set\0"),
            InstallOutcome::Complete => result == None,
        },
    ))]
    pub(crate) fn error_message(self) -> Option<&'static str> {
        match self {
            Self::InvalidLiterals => Some("invalid literal/lengths set\0"),
            Self::InvalidDistances => Some("invalid distances set\0"),
            Self::Complete => None,
        }
    }
}

#[inline]
#[allow(clippy::too_many_arguments)]
#[cfg_attr(verus_keep_ghost, verus_spec(outcome =>
    requires *old(mode) == Mode::CodeLens,
        header_state::state_valid(*old(mode), (nlen, ndist, ncode), *old(len_table),
            *old(next), lengths@, have as nat, header_codes@),
        have == nlen + ndist, lengths@[256] != 0,
    ensures model::result(outcome, lengths@, nlen, ndist, *final(mode),
        *old(len_table), *final(len_table), *old(dist_table), *final(dist_table),
        *old(next), *final(next), old(literals)@, final(literals)@,
        old(distances)@, final(distances)@, old(work)@, final(work)@),
        outcome == InstallOutcome::Complete ==> *final(next) <= ENOUGH_LENS + ENOUGH_DISTS,
        outcome == InstallOutcome::Complete ==>
            crate::payload_root_specs::ready(final(literals)@, final(len_table).bits)
                && crate::payload_root_specs::ready(final(distances)@, final(dist_table).bits),
        outcome == InstallOutcome::Complete ==>
            crate::payload_symbol_specs::ready(final(literals)@, final(len_table).bits, true)
                && crate::payload_symbol_specs::ready(final(distances)@, final(dist_table).bits, false),
))]
pub(crate) fn install_header_tables(
    lengths: &[u16],
    nlen: usize,
    ndist: usize,
    ncode: usize,
    have: usize,
    header_codes: &[Code],
    mode: &mut Mode,
    len_table: &mut Table,
    dist_table: &mut Table,
    next: &mut usize,
    literals: &mut [Code; ENOUGH_LENS],
    distances: &mut [Code; ENOUGH_DISTS],
    work: &mut [u16; 288],
) -> InstallOutcome {
    #[cfg(not(verus_keep_ghost))]
    let _ = (ncode, have, header_codes);
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost original_literals = literals@;
        let ghost original_distances = distances@;
        let ghost original_work = work@;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(dynamic_header_specs::decoded_prefix(lengths@, (nlen + ndist) as nat));
    }
    let literal_result = inflate_completed_literal_table(lengths, nlen, ndist, literals, work);
    let InflateTable::Success {
        root: literal_root,
        used: literal_used,
    } = literal_result
    else {
        *mode = Mode::Bad;
        return InstallOutcome::InvalidLiterals;
    };
    len_table.codes = Codes::Len;
    len_table.bits = literal_root;
    *next = literal_used;
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost literal_work = work@;
    }
    let distance_result = inflate_completed_distance_table(lengths, nlen, ndist, distances, work);
    let InflateTable::Success {
        root: distance_root,
        used: distance_used,
    } = distance_result
    else {
        #[cfg(verus_keep_ghost)]
        proof! {
            reveal(constructor::result);
            assert(work@ == literal_work);
        }
        *mode = Mode::Bad;
        return InstallOutcome::InvalidDistances;
    };
    #[cfg(verus_keep_ghost)]
    proof! {
        reveal(constructor::result);
        reveal(table_preparation_specs::root_capacity_allowed);
        assert(literal_used <= ENOUGH_LENS);
        assert(distance_used <= ENOUGH_DISTS);
        crate::payload_symbol_proofs::constructed_ready(
            crate::huffman_specs::Alphabet::LiteralLengths, lengths@.subrange(0, nlen as int), 10,
            original_literals, literals@, original_work, literal_work, literal_root, literal_used, true);
        crate::payload_symbol_proofs::constructed_ready(
            crate::huffman_specs::Alphabet::Distances,
            lengths@.subrange(nlen as int, (nlen + ndist) as int), 9,
            original_distances, distances@, literal_work, work@, distance_root, distance_used, false);
    }
    dist_table.bits = distance_root;
    dist_table.codes = Codes::Dist;
    *next += distance_used;
    *mode = Mode::Len_;
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(model::complete_chain(lengths@, nlen, ndist, *len_table, *dist_table, *next,
            original_literals, literals@, original_distances, distances@,
            original_work, work@, literal_used, distance_used, literal_work));
    }
    InstallOutcome::Complete
}

#[inline]
#[allow(clippy::too_many_arguments)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires header_state::is_header_mode(*old(mode)), lengths.len() >= 316,
        header_codes.len() >= 128, *old(count) <= 64,
        header_state::state_valid(*old(mode), (*old(nlen), *old(ndist), *old(ncode)),
            *old(len_table), *old(next), old(lengths)@, *old(have) as nat, old(header_codes)@),
        bit_specs::cached_suffix(*old(word), *old(count), bit_specs::input_bits(input@)),
    ensures result.0 <= input.len(), *final(count) <= 64,
        *final(count) <= *old(count) || *final(count) <= 22,
        result.1 == HeaderResult::Tables(InstallOutcome::Complete) ==>
            crate::payload_root_specs::ready(final(literals)@, final(len_table).bits)
                && crate::payload_root_specs::ready(final(distances)@, final(dist_table).bits),
        result.1 == HeaderResult::Tables(InstallOutcome::Complete) ==>
            crate::payload_symbol_specs::ready(final(literals)@, final(len_table).bits, true)
                && crate::payload_symbol_specs::ready(final(distances)@, final(dist_table).bits, false),
        model::wire_result(
            wire::metadata(*old(mode), (*old(nlen), *old(ndist), *old(ncode)), *old(len_table), *old(next)),
            wire::metadata(*final(mode), (*final(nlen), *final(ndist), *final(ncode)), *final(len_table), *final(next)),
            header_loop_specs::state(old(lengths)@, *old(have) as nat, *old(word), *old(count), 0, 0),
            header_loop_specs::state(final(lengths)@, *final(have) as nat, *final(word), *final(count),
                result.0 as nat,
                (*old(count) as int + 8 * result.0 as int - *final(count) as int) as nat),
            bit_specs::input_bits(input@), old(header_codes)@, final(header_codes)@,
            *old(dist_table), *final(dist_table), old(literals)@, final(literals)@,
            old(distances)@, final(distances)@, old(work)@, final(work)@, result.1),
        match result.1 {
            HeaderResult::Reading(action) =>
                action != HeaderAction::Complete
                && header_state::state_valid(*final(mode),
                    (*final(nlen), *final(ndist), *final(ncode)), *final(len_table),
                    *final(next), final(lengths)@, *final(have) as nat, final(header_codes)@)
                && final(literals)@ == old(literals)@
                && final(distances)@ == old(distances)@
                && model::same_table(*final(dist_table), *old(dist_table))
                && if action == HeaderAction::NeedInput {
                    *final(saved_mode) == *final(mode) && header_state::is_header_mode(*final(mode))
                } else {
                    *final(mode) == Mode::Bad && *final(saved_mode) == *old(saved_mode)
                },
            HeaderResult::Tables(outcome) =>
                *final(saved_mode) == *old(saved_mode)
                && exists|boundary: model::HeaderBoundary| #[trigger] model::from_header(
                    boundary, outcome, final(lengths)@,
                    (*final(nlen), *final(ndist), *final(ncode)), *final(have) as nat,
                    final(header_codes)@, *final(mode), *final(len_table),
                    *old(dist_table), *final(dist_table), *final(next),
                    old(literals)@, final(literals)@, old(distances)@, final(distances)@,
                    final(work)@),
        },
        *final(count) as int <= *old(count) as int + 8 * result.0 as int,
        final(lengths)@.len() == old(lengths)@.len(),
        forall|index: int| 19 <= index < old(lengths)@.len() && *final(have) <= index
            ==> #[trigger] final(lengths)@[index] == old(lengths)@[index],
        bit_specs::cached_suffix(*old(word), *old(count), Seq::empty()) ==>
            bit_specs::cached_suffix(*final(word), *final(count), Seq::empty()),
        bit_specs::cached_suffix(*final(word), *final(count),
            bit_specs::input_bits(input@).skip(8 * result.0 as int)),
        bit_specs::buffered_bits(*final(word), *final(count))
            + bit_specs::input_bits(input@).skip(8 * result.0 as int)
                == (bit_specs::buffered_bits(*old(word), *old(count)) + bit_specs::input_bits(input@))
                    .skip(*old(count) as int + 8 * result.0 as int - *final(count) as int),
))]
pub(crate) fn read_header_and_tables(
    mode: &mut Mode,
    saved_mode: &mut Mode,
    nlen: &mut usize,
    ndist: &mut usize,
    ncode: &mut usize,
    len_table: &mut Table,
    dist_table: &mut Table,
    next: &mut usize,
    word: &mut u64,
    count: &mut u8,
    input: &[u8],
    lengths: &mut [u16],
    have: &mut usize,
    header_codes: &mut [Code],
    literals: &mut [Code; ENOUGH_LENS],
    distances: &mut [Code; ENOUGH_DISTS],
    work: &mut [u16; 288],
) -> (usize, HeaderResult) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before_meta = wire::metadata(*mode, (*nlen, *ndist, *ncode), *len_table, *next);
        let ghost before = header_loop_specs::state(lengths@, *have as nat, *word, *count, 0, 0);
        let ghost before_header = header_codes@;
        let ghost before_work = work@;
    }
    let workspace = &mut work[..];
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(workspace@ =~= before_work);
    }
    let (advanced, action) = read_header_state(
        mode,
        saved_mode,
        nlen,
        ndist,
        ncode,
        len_table,
        next,
        word,
        count,
        input,
        lengths,
        have,
        header_codes,
        workspace,
    );
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost parsed_work = workspace@;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(work@ =~= parsed_work);
        assert(wire::native_result(before_meta,
            wire::metadata(*mode, (*nlen, *ndist, *ncode), *len_table, *next), before,
            header_loop_specs::state(lengths@, *have as nat, *word, *count, advanced as nat,
                (before.count as int + 8 * advanced as int - *count as int) as nat),
            bit_specs::input_bits(input@), before_header, header_codes@, before_work, work@, action));
    }
    if !matches!(action, HeaderAction::Complete) {
        return (advanced, HeaderResult::Reading(action));
    }
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost boundary = model::HeaderBoundary { table: *len_table, next: *next, work: work@ };
        let ghost original_literals = literals@;
        let ghost original_distances = distances@;
        let ghost original_dist = *dist_table;
    }
    let outcome = install_header_tables(
        lengths,
        *nlen,
        *ndist,
        *ncode,
        *have,
        header_codes,
        mode,
        len_table,
        dist_table,
        next,
        literals,
        distances,
        work,
    );
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(model::from_header(boundary, outcome, lengths@, (*nlen, *ndist, *ncode),
            *have as nat, header_codes@, *mode, *len_table, original_dist, *dist_table, *next,
            original_literals, literals@, original_distances, distances@, work@));
        assert(model::wire_install(boundary, before_meta,
            wire::metadata(*mode, (*nlen, *ndist, *ncode), *len_table, *next), before,
            header_loop_specs::state(lengths@, *have as nat, *word, *count, advanced as nat,
                (before.count as int + 8 * advanced as int - *count as int) as nat),
            bit_specs::input_bits(input@), before_header, header_codes@, original_dist, *dist_table,
            original_literals, literals@, original_distances, distances@,
            before_work, work@, outcome));
    }
    (advanced, HeaderResult::Tables(outcome))
}
