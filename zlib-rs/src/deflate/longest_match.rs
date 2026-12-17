use super::state::Strategy;
#[cfg(verus_keep_ghost)]
use super::state::{Pos, State};
#[cfg(not(verus_keep_ghost))]
use crate::deflate::{Pos, State, MIN_LOOKAHEAD, STD_MAX_MATCH, STD_MIN_MATCH, WANT_MIN_MATCH};
#[cfg(verus_keep_ghost)]
use crate::encoder_match_prefix_specs as model;
#[cfg(verus_keep_ghost)]
use crate::tree_parameters::{MIN_LOOKAHEAD, STD_MAX_MATCH, STD_MIN_MATCH, WANT_MIN_MATCH};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg(verus_keep_ghost)]
verus! {
// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 4 (backward copies and non-normative match
// search).
// Internal search threshold: uses the previous match length or the minimum search baseline.
pub(super) open spec fn initial_best(state: &State) -> usize {
    if state.prev_length > 0 { state.prev_length as usize } else { 2 }
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 4 (backward copies and non-normative match
// search).
// Internal search budget: reduces the chain limit when the current match meets the good-match
// threshold.
pub(super) open spec fn initial_chain(state: &State) -> u16 {
    if initial_best(state) >= state.good_match {
        state.max_chain_length >> 2u16
    } else {
        state.max_chain_length
    }
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 4 (backward copies and non-normative match
// search).
// Internal earliest search position, with implementation-specific lookahead space.
pub(super) open spec fn initial_limit(state: &State) -> u16 {
    (if state.strstart >= state.w_size - MIN_LOOKAHEAD {
        state.strstart - (state.w_size - MIN_LOOKAHEAD)
    } else { 0 }) as u16
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 4 (backward copies and non-normative match
// search).
// Internal fast-search precondition: readable window, bounded candidate, and an ordered chain.
pub(super) open spec fn fast_entry(state: &State, current: u16) -> bool {
    state.window.valid() && state.window.storage_initialized() && state.prev.valid()
        && MIN_LOOKAHEAD <= state.w_size <= state.prev.capacity_spec()
        && state.w_size <= 32768 && state.window_size == 2 * state.w_size
        && state.window_size == state.window.capacity_spec()
        && state.strstart + MIN_LOOKAHEAD <= state.window_size
        && state.prev_length <= STD_MAX_MATCH && (current as usize) < state.strstart
        && current >= initial_limit(state)
        && model::ordered_chain(state.prev.values().take(state.w_size as int),
            current, initial_limit(state), model::chain_budget(initial_chain(state)))
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 4 (backward copies and non-normative match
// search).
// Internal slow-search precondition: adds hash-head validity and recent-link ordering to the fast-
// search conditions.
pub(super) open spec fn slow_entry(state: &State, current: u16) -> bool {
    fast_entry(state, current) && state.head.valid() && current > 0
        && model::recent_links(state.prev.values().take(state.w_size as int),
            state.strstart as nat + 1)
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 4 (backward copies and non-normative match
// search).
// Internal search baseline capped by the available input lookahead.
pub(super) open spec fn clamped_initial(state: &State) -> usize {
    if initial_best(state) <= state.lookahead { initial_best(state) } else { state.lookahead }
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 4 (backward copies and non-normative match
// search).
// Models equal input bytes at a valid backward position within the implementation search bounds.
pub(super) open spec fn found_match(state: &State, length: usize, start: u16) -> bool {
    state.current_match(length, start)
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 4 (backward copies and non-normative match
// search).
// Models the saved match for the preceding input position used by lazy matching.
pub(super) open spec fn deferred_match(state: &State) -> bool {
    state.deferred_match()
}

// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 4 (backward copies and non-normative match
// search).
// Internal choice between rolling and multiplicative hashes. The RFC does not require either
// formula.
spec fn slow_hash(rolling: bool, history: u32, byte: u8) -> u32 {
    if rolling {
        ((history << 5u32) ^ byte as u32) & 32767u32
    } else {
        (((byte as nat * 2654435761) % 4294967296) / 65536) as u32
    }
}

#[verifier::opaque]
// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 4 (backward copies and non-normative match
// search).
// Internal search model: selects the earliest candidate head over a prefix of hash probes.
spec fn slow_head_prefix(
    heads: Seq<u16>, bytes: Seq<u8>, rolling: bool, seed: u32, initial: u16, count: nat,
) -> (u16, u16, u32)
    decreases count,
{
    if count == 0 {
        (initial, 0, seed)
    } else {
        let before = slow_head_prefix(heads, bytes, rolling, seed, initial, (count - 1) as nat);
        let hash = slow_hash(rolling, before.2, bytes[count as int - 1]);
        let head = heads[hash as int];
        if head < before.0 { (head, count as u16, hash) } else { (before.0, before.1, hash) }
    }
}

#[verifier::opaque]
// RFC mapping: DEFLATE (RFC 1951), sections 3.2.3 and 4 (backward copies and non-normative match
// search).
// Internal search model: follows candidate links until the distance limit rejects a position.
spec fn slow_link_prefix(
    links: Seq<u16>, mask: usize, initial: u16, limit: u16, count: nat,
) -> Option<(u16, u16)>
    decreases count,
{
    if count == 0 {
        Some((initial, 0))
    } else {
        match slow_link_prefix(links, mask, initial, limit, (count - 1) as nat) {
            None => None,
            Some(before) => {
                let offset = count - 1;
                let pos = links[(((initial as int + offset) as usize) & mask) as int];
                if pos < before.0 {
                    if pos <= limit as int + offset { None } else { Some((pos, offset as u16)) }
                } else {
                    Some(before)
                }
            },
        }
    }
}
}

#[inline]
#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires mask < prev.len(), 3 <= length <= 258,
        current as int + length <= usize::MAX,
        limit_base as int + length <= 65535, limit_base <= current, current > 0,
    ensures result == slow_link_prefix(prev@, mask, current, limit_base, (length - 2) as nat),
        result.is_some() ==> result.unwrap().0 <= current
            && result.unwrap().1 as int <= length - 3
            && result.unwrap().0 >= limit_base as int + result.unwrap().1
            && result.unwrap().0 > result.unwrap().1,
))]
fn improved_slow_chain(
    prev: &[u16],
    mask: usize,
    current: u16,
    length: usize,
    limit_base: u16,
) -> Option<(u16, u16)> {
    let mut next_pos = current;
    let mut match_offset = 0;
    let mut i = 0;
    #[cfg(verus_keep_ghost)]
    proof! { reveal(slow_link_prefix); }
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant mask < prev.len(), 3 <= length <= 258, i <= length - 2,
            current as int + length <= usize::MAX,
            limit_base as int + length <= 65535, limit_base <= current, current > 0,
            0 < next_pos <= current, match_offset <= if i == 0 { 0int } else { i as int - 1 },
            match_offset < next_pos,
            next_pos >= limit_base as int + match_offset,
            slow_link_prefix(prev@, mask, current, limit_base, i as nat)
                == Some((next_pos, match_offset)),
        decreases length - 2 - i,
    ))]
    while i <= length - STD_MIN_MATCH {
        let index = (current as usize + i) & mask;
        #[cfg(verus_keep_ghost)]
        proof! {
            let position = (current as int + i) as usize;
            assert(index <= mask) by (bit_vector)
                requires index == position & mask;
        }
        let pos = prev[index];
        if pos < next_pos {
            if pos <= limit_base + i as u16 {
                #[cfg(verus_keep_ghost)]
                proof! {
                    reveal(slow_link_prefix);
                    assert(slow_link_prefix(prev@, mask, current, limit_base, i as nat + 1).is_none());
                    slow_link_stopped(prev@, mask, current, limit_base, i as nat + 1,
                        (length - 2) as nat);
                }
                return None;
            }
            next_pos = pos;
            match_offset = i as u16;
        }
        #[cfg(verus_keep_ghost)]
        proof! { reveal(slow_link_prefix); }
        i += 1;
    }
    Some((next_pos, match_offset))
}

#[cfg(verus_keep_ghost)]
verus! {
proof fn slow_link_stopped(links: Seq<u16>, mask: usize, initial: u16, limit: u16, start: nat, end: nat)
    requires start <= end, slow_link_prefix(links, mask, initial, limit, start).is_none(),
    ensures slow_link_prefix(links, mask, initial, limit, end).is_none(),
    decreases end - start,
{
    if end > start {
        slow_link_stopped(links, mask, initial, limit, start, (end - 1) as nat);
        reveal(slow_link_prefix);
    }
}
}

#[inline]
#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires state.head.valid(), 3 <= best <= 258, best as int + 1 <= scan.len(),
    ensures result.0 <= current, result.1 as int <= best - 2,
        ({
            let rolling = state.hash_calc_variant == super::state::HashCalcVariant::Roll;
            let seed = slow_hash(rolling, slow_hash(rolling, 0, scan@[1]), scan@[2]);
            let selected = slow_head_prefix(state.head.values(), scan@.subrange(3, best as int + 1),
                rolling, seed, current, (best - 2) as nat);
            result == (selected.0, selected.1)
        }),
))]
fn initial_slow_chain(state: &State, scan: &[u8], best: usize, current: u16) -> (u16, u16) {
    let Some(prefix) = scan.get(..best + 1) else {
        panic!("invalid scan");
    };
    let scan1 = prefix[1];
    let scan2 = prefix[2];
    let scanrest = &prefix[3..];
    let mut hash = state.update_hash(0, scan1 as u32);
    hash = state.update_hash(hash, scan2 as u32);
    let heads = state.head.as_slice();
    let mut selected = current;
    let mut match_offset = 0;
    let mut i = 0;
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost seed = hash;
        let ghost rolling = state.hash_calc_variant == super::state::HashCalcVariant::Roll;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        state.head.storage_values();
        reveal(slow_head_prefix);
    }
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant i <= scanrest.len(), scanrest.len() == best - 2, best <= 258,
            heads.len() == 65536, heads@ == state.head.values(),
            scanrest@ == scan@.subrange(3, best as int + 1),
            seed == slow_hash(rolling, slow_hash(rolling, 0, scan@[1]), scan@[2]),
            rolling == (state.hash_calc_variant == super::state::HashCalcVariant::Roll),
            selected <= current, match_offset <= i, hash < 65536,
            slow_head_prefix(heads@, scanrest@, rolling, seed, current, i as nat)
                == (selected, match_offset, hash),
        decreases scanrest.len() - i,
    ))]
    while i < scanrest.len() {
        hash = state.update_hash(hash, scanrest[i] as u32);
        let pos = heads[hash as usize];
        if pos < selected {
            match_offset = (i + 1) as u16;
            selected = pos;
        }
        #[cfg(verus_keep_ghost)]
        proof! { reveal(slow_head_prefix); }
        i += 1;
    }
    (selected, match_offset)
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
const EARLY_EXIT_TRIGGER_LEVEL: i8 = 5;

#[inline]
#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires old(state).window.valid(), old(state).window.storage_initialized(),
        old(state).head.valid(), old(state).prev.valid(),
        model::hash_window_width(old(state).w_size as nat),
        old(state).w_size == old(state).prev.capacity_spec(),
        old(state).window_size == 2 * old(state).w_size,
        old(state).window_size == old(state).window.capacity_spec(),
        old(state).strstart as int + MIN_LOOKAHEAD <= old(state).window_size,
        old(state).prev_length <= STD_MAX_MATCH,
        max_distance as int == old(state).w_size as int - MIN_LOOKAHEAD,
        old(state).lookahead >= WANT_MIN_MATCH && old(state).strstart > 0 ==>
            model::recent_links(old(state).prev.values(), old(state).strstart as nat),
        forall|i: int| 0 <= i < old(state).head.values().len() ==> #[trigger] old(state).head.values()[i] == 0
            || old(state).head.values()[i] < old(state).strstart,
    ensures result <= STD_MAX_MATCH,
        super::hash_calc::hash_storage(old(state), final(state)),
        (State { head: old(state).head, prev: old(state).prev, ins_h: old(state).ins_h,
            prev_match: old(state).prev_match, match_start: old(state).match_start,
            ..*final(state) }) == *old(state),
        final(state).prev_match == old(state).match_start,
        result >= 3 && result > old(state).prev_length ==>
            found_match(final(state), result, final(state).match_start),
        final(state).strategy == Strategy::Filtered ==> result == 2 || result > 5,
        old(state).lookahead < WANT_MIN_MATCH ==> result == 2
            && final(state).head == old(state).head && final(state).prev == old(state).prev
            && final(state).ins_h == old(state).ins_h
            && final(state).match_start == old(state).match_start,
        old(state).lookahead >= WANT_MIN_MATCH ==>
            model::recent_links(final(state).prev.values(), final(state).strstart as nat + 1),
        forall|i: int| 0 <= i < final(state).head.values().len() ==>
            #[trigger] final(state).head.values()[i] <= final(state).strstart,
))]
pub(super) fn lazy_match(state: &mut State, use_slow: bool, max_distance: usize) -> usize {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost links = state.prev.values();
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        state.head.storage_values();
        state.prev.storage_values();
    }
    let hash_head = if state.lookahead >= WANT_MIN_MATCH {
        let previous = state.quick_insert_string(state.strstart);
        #[cfg(verus_keep_ghost)]
        proof! {
            state.head.storage_values();
            state.prev.storage_values();
            assert(previous == 0 || previous < state.strstart);
            if state.strstart > 0 {
                crate::encoder_match_prefix_proofs::recent_indices(
                    state.w_size, state.strstart, state.strstart);
                let updated = links.update(
                    (state.strstart & ((state.w_size - 1) as usize)) as int, previous);
                assert(state.prev.values() =~= updated);
                crate::encoder_match_prefix_proofs::recent_link_insert(
                    links, state.strstart, previous);
            }
            assert(model::recent_links(state.prev.values(), state.strstart as nat + 1));
        }
        previous
    } else {
        0
    };

    state.prev_match = state.match_start;
    let mut length = STD_MIN_MATCH - 1;
    let distance = state.strstart as isize - hash_head as isize;
    if (1..=max_distance as isize).contains(&distance)
        && state.prev_length < state.max_lazy_match
        && hash_head != 0
    {
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(state.prev.values().take(state.w_size as int) =~= state.prev.values());
            crate::encoder_match_prefix_proofs::recent_ordered_chain(
                state.prev.values(), state.strstart as nat + 1, hash_head,
                initial_limit(state), model::chain_budget(initial_chain(state)));
        }
        let found = if use_slow {
            longest_match_slow(state, hash_head)
        } else {
            longest_match(state, hash_head)
        };
        length = found.0;
        state.match_start = found.1;
        if length <= 5 && matches!(state.strategy, Strategy::Filtered) {
            length = STD_MIN_MATCH - 1;
        }
    }
    length
}

/// Find the (length, offset) in the window of the longest match for the string
/// at offset cur_match
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires fast_entry(state, cur_match),
    ensures result.0 <= 258,
        result == (initial_best(state), state.match_start)
            || found_match(state, result.0, result.1),
        initial_best(state) <= 2 && result.0 >= 3 ==>
            0 < state.strstart - result.1 <= 32768,
        forall|input: Seq<u8>, position: nat|
            #[trigger] model::lz_window(input, state.window.values(),
                state.strstart as nat, position, state.lookahead as nat)
                && initial_best(state) <= 2 && result.0 >= 3 ==>
                    input.take(position as int)
                        + crate::match_copy_specs::repeated(input.take(position as int),
                            (state.strstart - result.1) as nat, result.0 as nat)
                        == input.take((position + result.0) as int),
))]
#[inline]
pub(super) fn longest_match(state: &State, cur_match: u16) -> (usize, u16) {
    let result = longest_match_help::<false>(state, cur_match);
    #[cfg(verus_keep_ghost)]
    proof! {
        state.window.storage_values();
        assert forall|input: Seq<u8>, position: nat|
            #[trigger] model::lz_window(input, state.window.values(),
                state.strstart as nat, position, state.lookahead as nat)
                && initial_best(state) <= 2 && result.0 >= 3 implies
                    input.take(position as int)
                        + crate::match_copy_specs::repeated(input.take(position as int),
                            (state.strstart - result.1) as nat, result.0 as nat)
                        == input.take((position + result.0) as int) by {
            crate::encoder_match_prefix_proofs::lz_window_history(
                input, state.window.values(), state.strstart as nat, result.1 as nat,
                position, state.lookahead as nat, result.0 as nat);
        }
    }
    result
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires slow_entry(state, cur_match),
    ensures result.0 <= 258,
        result == (initial_best(state), state.match_start)
            || result == (clamped_initial(state), state.match_start)
            || found_match(state, result.0, result.1),
        forall|input: Seq<u8>, position: nat|
            #[trigger] model::lz_window(input, state.window.values(),
                state.strstart as nat, position, state.lookahead as nat)
                && initial_best(state) <= 2 && result.0 >= 3 ==>
                    input.take(position as int)
                        + crate::match_copy_specs::repeated(input.take(position as int),
                            (state.strstart - result.1) as nat, result.0 as nat)
                        == input.take((position + result.0) as int),
))]
#[inline]
pub(super) fn longest_match_slow(state: &State, cur_match: u16) -> (usize, u16) {
    let result = longest_match_help::<true>(state, cur_match);
    #[cfg(verus_keep_ghost)]
    proof! {
        state.window.storage_values();
        assert forall|input: Seq<u8>, position: nat|
            #[trigger] model::lz_window(input, state.window.values(),
                state.strstart as nat, position, state.lookahead as nat)
                && initial_best(state) <= 2 && result.0 >= 3 implies
                    input.take(position as int)
                        + crate::match_copy_specs::repeated(input.take(position as int),
                            (state.strstart - result.1) as nat, result.0 as nat)
                        == input.take((position + result.0) as int) by {
            crate::encoder_match_prefix_proofs::lz_window_history(
                input, state.window.values(), state.strstart as nat, result.1 as nat,
                position, state.lookahead as nat, result.0 as nat);
        }
    }
    result
}

#[cfg_attr(verus_keep_ghost, verifier::loop_isolation(false))]
#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires fast_entry(state, cur_match), SLOW ==> slow_entry(state, cur_match),
    ensures result.0 <= 258,
        result == (initial_best(state), state.match_start)
            || (SLOW && result == (clamped_initial(state), state.match_start))
            || found_match(state, result.0, result.1),
))]
#[cfg_attr(verus_keep_ghost, verifier::rlimit(40))]
#[inline]
fn longest_match_help<const SLOW: bool>(state: &State, mut cur_match: u16) -> (usize, u16) {
    let mut match_start = state.match_start;

    let strstart = state.strstart;
    let wmask = state.w_mask();
    #[cfg(verus_keep_ghost)]
    proof! { state.window.storage_values(); }
    let window = state.window.filled();
    let scan = &window[strstart..];

    // Elide bounds checks in the loop.
    let prev = &state.prev.as_slice()[..=wmask];
    let mut limit: Pos;
    let limit_base: Pos;
    let early_exit: bool;

    let mut chain_length: u16;
    let mut best_len: usize;

    let lookahead = state.lookahead;
    let mut match_offset = 0;

    macro_rules! goto_next_in_chain {
        () => {
            #[cfg(verus_keep_ghost)]
            proof! { reveal_with_fuel(model::ordered_chain, 1); }
            if super::match_prefix::next_chain(
                prev,
                wmask,
                &mut cur_match,
                &mut chain_length,
                limit,
            ) {
                continue;
            }

            return (best_len, match_start);
        };
    }

    // The code is optimized for STD_MAX_MATCH-2 multiple of 16.
    assert_eq!(STD_MAX_MATCH, 258, "Code too clever");

    // length of the previous match (if any), hence <= STD_MAX_MATCH
    best_len = if state.prev_length > 0 {
        state.prev_length as usize
    } else {
        STD_MIN_MATCH - 1
    };

    // Calculate read offset which should only extend an extra byte to find the next best match length.
    let mut offset = super::match_prefix::probe_offset(best_len);

    // Don't waste too much time by following a chain if we already have a good match
    chain_length = state.max_chain_length;
    if best_len >= state.good_match as usize {
        chain_length >>= 2;
    }
    let nice_match = state.nice_match;

    // Stop when cur_match becomes <= limit. To simplify the code,
    // we prevent matches with the string of window index 0
    limit = strstart.saturating_sub(state.max_dist()) as Pos;

    // look for a better string offset
    if SLOW {
        limit_base = limit;

        if best_len >= STD_MIN_MATCH {
            /* We're continuing search (lazy evaluation). */
            // Find a most distant chain starting from scan with index=1 (index=0 corresponds
            // to cur_match). We cannot use s->prev[strstart+1,...] immediately, because
            // these strings are not yet inserted into the hash table.
            let selected = initial_slow_chain(state, scan, best_len, cur_match);
            cur_match = selected.0;
            match_offset = selected.1;

            /* Update offset-dependent variables */
            limit = limit_base + match_offset;
            if cur_match <= limit {
                return break_matching(state, best_len, match_start);
            }
        }

        early_exit = false;
    } else {
        // must initialize this variable
        limit_base = 0;
        early_exit = state.level < EARLY_EXIT_TRIGGER_LEVEL;
    }

    #[cfg(verus_keep_ghost)]
    proof! {
        if SLOW && cur_match > 0 {
            crate::encoder_match_prefix_proofs::recent_ordered_chain(
                prev@, strstart as nat + 1, cur_match, limit, model::chain_budget(chain_length));
        }
    }

    assert!(
        strstart <= state.window_size.saturating_sub(MIN_LOOKAHEAD),
        "need lookahead"
    );

    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant SLOW ==> state.head.valid()
                && model::recent_links(prev@, strstart as nat + 1),
            state.window.valid(), state.window.storage_initialized(), state.prev.valid(),
            state.window.values().len() == state.window.capacity_spec(),
            state.window_size == state.window.capacity_spec(),
            state.w_size <= 32768, state.window_size == 2 * state.w_size,
            strstart == state.strstart, strstart as int + MIN_LOOKAHEAD <= state.window_size,
            wmask as int + 1 == state.w_size, 0 < prev.len(),
            prev.len() == state.w_size, prev@ == state.prev.values().take(state.w_size as int),
            window@ == state.window.values(), window.len() == state.window_size,
            scan@ == window@.skip(strstart as int),
            match_offset <= 256, match_offset <= cur_match,
            !SLOW ==> match_offset == 0,
            SLOW ==> match_offset < cur_match,
            limit as int == initial_limit(state) as int + match_offset,
            limit_base == if SLOW { initial_limit(state) } else { 0 },
            (cur_match as usize) < strstart,
            cur_match >= limit,
            1 <= best_len <= 258, initial_best(state) <= best_len,
            offset as int == best_len as int
                - if best_len >= 8 { 7int } else if best_len >= 4 { 3int } else { 1int },
            model::ordered_chain(prev@, cur_match, limit, model::chain_budget(chain_length)),
            (best_len == initial_best(state) && match_start == state.match_start)
                || found_match(state, best_len, match_start),
        decreases 258 - best_len, model::chain_budget(chain_length),
    ))]
    loop {
        if cur_match as usize >= strstart {
            break;
        }

        // Skip to next match if the match length cannot increase or if the match length is
        // less than 2. Note that the checks below for insufficient lookahead only occur
        // occasionally for performance reasons.
        // Probes can extend beyond logical lookahead, but their backing bytes must still
        // be initialized. The match length is limited to lookahead, so bytes outside the
        // available input do not affect the output.

        // first, do a quick check on the start and end bytes. Go to the next item in the chain if
        // these bytes don't match.
        // SAFETY: we read up to 8 bytes in this block.
        // Candidate offsets are below strstart after accounting for match_offset.
        // the surrounding loop breaks before cur_match gets past strstart, which is bounded by
        // `window_size - 258 + 3 + 1` (`window_size - MIN_LOOKAHEAD`).
        //
        // With 262 bytes of space at the end, an 8-byte read at strstart is in-bounds.
        //
        // The end probe reads at a bounded offset from strstart:
        //
        // - >= 8: scan_end is bounded by `258 - (4 + 2 + 1)`, so an 8-byte read is in-bounds
        // - >= 4: scan_end is bounded by `258 - (2 + 1)`, so a 4-byte read is in-bounds
        // - >= 2: scan_end is bounded by `258 - 1`, so a 2-byte read is in-bounds
        let mut len = 0;
        unsafe {
            if best_len < core::mem::size_of::<u64>() {
                let Some(prefix) = state.window.find_prefix(
                    prev,
                    strstart,
                    best_len,
                    match_offset,
                    &mut cur_match,
                    &mut chain_length,
                    limit,
                ) else {
                    return (best_len, match_start);
                };
                len = prefix;
            } else if !state.window.find_probe(
                prev,
                strstart,
                offset,
                match_offset,
                &mut cur_match,
                &mut chain_length,
                limit,
            ) {
                return (best_len, match_start);
            }
        }

        #[cfg(verus_keep_ghost)]
        proof! {
            let left = state.window.values().subrange(strstart as int, strstart as int + 258);
            let right = state.window.values().subrange(cur_match as int - match_offset,
                cur_match as int - match_offset + 258);
            let short_left = state.window.values().subrange(strstart as int, strstart as int + 8);
            let short_right = state.window.values().subrange(cur_match as int - match_offset,
                cur_match as int - match_offset + 8);
            let count = if len == 0 { 2nat } else { len as nat };
            assert forall|i: int| 0 <= i < count implies
                #[trigger] left[i] == right[i] by {
                assert(short_left[i] == short_right[i]);
            }
            assert(model::matching(left, right, count));
        }

        // we know that there is at least some match. Now count how many bytes really match
        if len == 0 {
            #[cfg(target_arch = "x86")]
            {
                // SAFETY: the successful prefix probe established matching initial bytes;
                // both initialized 258-byte ranges are bounded by the scan extent.
                len = unsafe {
                    state.window.match_length(
                        strstart,
                        (cur_match as usize).wrapping_sub(match_offset as usize),
                    )
                };
            }
            #[cfg(not(target_arch = "x86"))]
            {
                len = {
                    // SAFETY: cur_match is bounded by window_size - MIN_LOOKAHEAD, where MIN_LOOKAHEAD
                    // is 258 + 3 + 1, so the candidate's 258-byte read is in-bounds.
                    let src1 = unsafe {
                        state.window.read_range(
                            (cur_match as usize)
                                .wrapping_sub(match_offset as usize)
                                .wrapping_add(2),
                            256,
                        )
                    };

                    crate::deflate::compare256::compare256_slice(&scan[2..], src1) + 2
                };
            }
        }

        assert!(strstart + len < state.window_size, "wild scan");

        if len > best_len {
            match_start = cur_match - match_offset;

            // Do not look for better matches if the current match reaches
            // or exceeds the end of the input. See also #459.
            if len >= lookahead {
                return (lookahead, match_start);
            }
            best_len = len;
            if best_len >= nice_match as usize {
                return (best_len, match_start);
            }

            offset = super::match_prefix::probe_offset(best_len);

            // Look for a better string offset
            if SLOW && len > STD_MIN_MATCH && match_start as usize + len < strstart {
                /* Go back to offset 0 */
                cur_match -= match_offset;
                let Some(selected) = improved_slow_chain(prev, wmask, cur_match, len, limit_base)
                else {
                    return break_matching(state, best_len, match_start);
                };
                /* Switch cur_match to next_pos chain */
                cur_match = selected.0;
                match_offset = selected.1;

                /* Try hash head at len-(STD_MIN_MATCH-1) position to see if we could get
                 * a better cur_match at the end of string. Using (STD_MIN_MATCH-1) lets
                 * us include one more byte into hash - the byte which will be checked
                 * in main loop now, and which allows to grow match by 1.
                 */
                let rest = &scan[len - (STD_MIN_MATCH + 1)..];
                assert!(rest.len() >= 3, "index out of bounds");
                let scan0 = rest[0];
                let scan1 = rest[1];
                let scan2 = rest[2];

                let mut hash = 0;
                hash = state.update_hash(hash, scan0 as u32);
                hash = state.update_hash(hash, scan1 as u32);
                hash = state.update_hash(hash, scan2 as u32);

                let pos = state.head.as_slice()[hash as usize];
                if pos < cur_match {
                    match_offset = (len - (STD_MIN_MATCH + 1)) as Pos;
                    if pos <= limit_base + match_offset {
                        return break_matching(state, best_len, match_start);
                    }
                    cur_match = pos;
                }

                /* Update offset-dependent variables */
                limit = limit_base + match_offset;
                #[cfg(verus_keep_ghost)]
                proof! {
                    crate::encoder_match_prefix_proofs::recent_ordered_chain(
                        prev@, strstart as nat + 1, cur_match, limit, model::chain_budget(chain_length));
                }
                continue;
            }
        } else if !SLOW && early_exit {
            // The probability of finding a match later if we here is pretty low, so for
            // performance it's best to outright stop here for the lower compression levels
            break;
        }

        goto_next_in_chain!();
    }

    (best_len, match_start)
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result.0 == if best_len <= state.lookahead { best_len } else { state.lookahead },
        result.1 == match_start,
))]
fn break_matching(state: &State, best_len: usize, match_start: u16) -> (usize, u16) {
    (Ord::min(best_len, state.lookahead), match_start)
}

#[cfg(test)]
mod tests {
    #[test]
    fn fast_search_preserves_prior_or_clips_physical_match() {
        use crate::deflate::{DeflateConfig, DeflateStream};
        let mut stream = DeflateStream::new(DeflateConfig {
            level: 6,
            window_bits: -9,
            ..Default::default()
        });
        let max_distance = stream.state.max_dist();
        for prior in [0, 7, 258] {
            for (matched, distance) in [
                (2, 1),
                (7, 7),
                (8, max_distance),
                (257, max_distance),
                (258, 1),
            ] {
                for lookahead in [0, 1, 7, 258, 300] {
                    let state = &mut stream.state;
                    let mut bytes = vec![0; state.window_size];
                    let scan = state.window_size - super::MIN_LOOKAHEAD;
                    let candidate = (scan - distance) as u16;
                    if matched < 258 {
                        bytes[scan + matched] = 1;
                    }
                    unsafe {
                        state
                            .window
                            .copy_and_initialize(0..bytes.len(), bytes.as_ptr());
                    }
                    state.prev.as_mut_slice().fill(0);
                    state.strstart = scan;
                    state.lookahead = lookahead;
                    state.prev_length = prior;
                    state.match_start = 17;
                    state.max_chain_length = 1;
                    state.good_match = 259;
                    state.nice_match = 258;
                    let best = if prior == 0 { 2 } else { prior as usize };
                    let expected = if matched > best {
                        (matched.min(lookahead), candidate)
                    } else {
                        (best, 17)
                    };
                    let result = super::longest_match(state, candidate);
                    assert_eq!(result, expected);
                    if best <= 2 && result.0 >= 3 {
                        let distance = scan - result.1 as usize;
                        assert!((1..=32768).contains(&distance));
                        let mut decoded = bytes[..scan].to_vec();
                        for _ in 0..result.0 {
                            decoded.push(decoded[decoded.len() - distance]);
                        }
                        assert_eq!(decoded, bytes[..scan + result.0]);
                    }
                }
            }
        }
        for budget in [0, 1, 2, u16::MAX] {
            for mismatch in [None, Some(6), Some(5)] {
                let state = &mut stream.state;
                let mut bytes = vec![0u8; state.window_size];
                bytes[0] = 42;
                if let Some(index) = mismatch {
                    bytes[index] = 1;
                }
                unsafe {
                    state
                        .window
                        .copy_and_initialize(0..bytes.len(), bytes.as_ptr());
                }
                state.head.clear();
                state.prev.as_mut_slice().fill(u16::MAX);
                state.bit_writer.pending.reset_keep();
                state.zng_tr_init();
                state.strstart = 2;
                state.lookahead = 258;
                state.prev_length = 2;
                state.match_start = 0;
                state.good_match = 3;
                state.max_chain_length = budget;
                state.nice_match = 258;
                assert_eq!(state.quick_insert_string(1), 0);
                let candidate = state.quick_insert_string(2);
                let _ = state.tally_lit(bytes[0]);
                let _ = state.tally_lit(bytes[1]);
                let consumed = if mismatch == Some(5) {
                    assert_eq!(candidate, 0);
                    assert_eq!(
                        state.sym_buf.iter().collect::<Vec<_>>(),
                        vec![(0, bytes[0]), (0, bytes[1])]
                    );
                    2
                } else {
                    assert_eq!(candidate, 1);
                    let (length, start) = super::longest_match(state, candidate);
                    assert_eq!(
                        (length, start),
                        (if mismatch.is_some() { 4 } else { 258 }, 1)
                    );
                    let _ = state.tally_dist(2 - start as usize, length - 3);
                    assert_eq!(
                        state.sym_buf.iter().collect::<Vec<_>>(),
                        vec![
                            (0, bytes[0]),
                            (0, bytes[1]),
                            (2 - start, (length - 3) as u8)
                        ]
                    );
                    let mut decoded = Vec::new();
                    for (distance, value) in state.sym_buf.iter() {
                        if distance == 0 {
                            decoded.push(value);
                        } else {
                            for _ in 0..value as usize + 3 {
                                decoded.push(decoded[decoded.len() - distance as usize]);
                            }
                        }
                    }
                    assert_eq!(decoded, bytes[..2 + length]);
                    2 + length
                };
                state
                    .bit_writer
                    .emit_fixed_frame(state.sym_buf.as_bytes(), true);
                state.bit_writer.emit_align();
                let encoded = state.bit_writer.pending.pending();
                assert!(encoded.len() <= 13);
                assert_eq!(encoded[0] & 7, 3);
                let mut restored = vec![0xa5; consumed + 8];
                let (decoded, result) = crate::inflate::decompress_slice(
                    &mut restored,
                    encoded,
                    crate::inflate::InflateConfig { window_bits: -15 },
                );
                assert_eq!(result, crate::ReturnCode::Ok);
                assert_eq!(decoded, &bytes[..consumed]);
                assert!(restored[consumed..].iter().all(|byte| *byte == 0xa5));
            }
        }
        let _ = crate::deflate::end(unsafe { stream.as_partially_init().as_maybe_uninit() });
    }

    #[test]
    fn improved_slow_chain_matches_reference_selection() {
        for width in [512, 1024, 2048, 4096, 8192, 16384, 32768] {
            let current = width as u16 + 1;
            for length in [3, 4, 8, 258] {
                for limit in [0, current - 1, current] {
                    for pattern in 0..3 {
                        let links: Vec<u16> = (0..width)
                            .map(|i| match pattern {
                                0 => u16::MAX,
                                1 => 0,
                                _ => current.saturating_sub(i as u16 + 1),
                            })
                            .collect();
                        let mut expected = Some((current, 0));
                        for i in 0..=length - super::STD_MIN_MATCH {
                            let before = expected.unwrap();
                            let pos = links[(current as usize + i) & (width - 1)];
                            if pos < before.0 {
                                if pos <= limit + i as u16 {
                                    expected = None;
                                    break;
                                }
                                expected = Some((pos, i as u16));
                            }
                        }
                        assert_eq!(
                            super::improved_slow_chain(&links, width - 1, current, length, limit),
                            expected
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn lazy_search_transition_preserves_fallback_filter_and_short_tails() {
        use crate::deflate::{state::HashCalcVariant, DeflateConfig, DeflateStream, Strategy};

        for window_bits in 9..=15 {
            let mut stream = DeflateStream::new(DeflateConfig {
                level: 9,
                window_bits: -window_bits,
                ..Default::default()
            });
            let scan = stream.state.w_size + 20;
            for variant in [HashCalcVariant::Standard, HashCalcVariant::Roll] {
                for use_slow in [false, true] {
                    for strategy in [Strategy::Default, Strategy::Filtered] {
                        for (position, lookahead, matched, prior, lazy) in [
                            (0, 258, 258, 2, 258),
                            (1, 258, 258, 2, 258),
                            (scan, 3, 258, 2, 258),
                            (scan, 4, 4, 2, 258),
                            (scan, 258, 5, 2, 258),
                            (scan, 258, 6, 2, 258),
                            (scan, 258, 258, 2, 258),
                            (scan, 258, 6, 6, 6),
                            (scan, 258, 5, 258, 259),
                        ] {
                            let state = &mut stream.state;
                            state.window.filled_mut().fill(0);
                            state.window.filled_mut()[position + matched] = 1;
                            state.initialize_match_state();
                            state.hash_calc_variant = variant;
                            if position > 1 {
                                state.insert_string(1, position - 1);
                            }
                            state.strstart = position;
                            state.lookahead = lookahead;
                            state.prev_length = prior;
                            state.max_lazy_match = lazy;
                            state.match_start = 17;
                            state.strategy = strategy;
                            let heads = state.head.as_slice().to_vec();
                            let links = state.prev.as_slice().to_vec();
                            let history = state.ins_h;
                            let max_distance = state.max_dist();
                            let length = super::lazy_match(state, use_slow, max_distance);
                            let expected = if position <= 1 || lookahead < 4 || prior >= lazy {
                                2
                            } else if prior == 258 {
                                258
                            } else if strategy == Strategy::Filtered && matched <= 5 {
                                2
                            } else {
                                matched
                            };
                            assert_eq!(length, expected);
                            assert_eq!(state.prev_match, 17);
                            assert_eq!(state.prev_length, prior);
                            assert_eq!((state.strstart, state.lookahead), (position, lookahead));
                            if length >= 3 && length > prior as usize {
                                let start = state.match_start as usize;
                                assert!((1..=max_distance).contains(&(position - start)));
                                assert_eq!(
                                    &state.window.filled()[start..start + length],
                                    &state.window.filled()[position..position + length]
                                );
                            }
                            if lookahead < 4 {
                                assert_eq!(state.head.as_slice(), heads);
                                assert_eq!(state.prev.as_slice(), links);
                                assert_eq!(state.ins_h, history);
                                assert_eq!(state.match_start, 17);
                            }
                            if !(prior >= 3 && length <= prior as usize) {
                                state.defer_match_input(length);
                                assert_eq!(state.prev_length as usize, length);
                                assert_eq!(
                                    (state.strstart, state.lookahead),
                                    (position + 1, lookahead - 1)
                                );
                            }
                        }
                    }
                }
            }
            let _ = crate::deflate::end(unsafe { stream.as_partially_init().as_maybe_uninit() });
        }
    }

    #[test]
    fn lazy_tokens_form_complete_fixed_frames() {
        use crate::deflate::{DeflateConfig, DeflateStream};

        for window_bits in 9..=15 {
            for level in 4..=9 {
                let mut stream = DeflateStream::new(DeflateConfig {
                    level,
                    window_bits: -window_bits,
                    ..Default::default()
                });
                let limit = (stream.state.window_size - super::MIN_LOOKAHEAD).min(16379);
                for length in [0, 1, 2, 3, 4, 5, 257, 258, 259, limit] {
                    for period in [1, 7, 251] {
                        let input: Vec<u8> = (0..length).map(|i| (i % period) as u8).collect();
                        let state = &mut stream.state;
                        state.window.filled_mut().fill(0);
                        if length > 0 {
                            unsafe {
                                state.window.copy_and_initialize(0..length, input.as_ptr());
                            }
                        }
                        state.bit_writer.pending.reset_keep();
                        state.zng_tr_init();
                        state.initialize_match_state();
                        state.lookahead = length;
                        let slow = state.max_chain_length > 1024;
                        let distance = state.max_dist();
                        while state.lookahead > 0 {
                            let found = super::lazy_match(state, slow, distance);
                            if state.prev_length >= 3 && found <= state.prev_length as usize {
                                let max_insert = state.strstart + state.lookahead - 3;
                                assert!(!state.tally_previous_match());
                                state.finish_previous_match(max_insert);
                            } else {
                                if state.match_available {
                                    assert!(!state.tally_previous_literal());
                                } else {
                                    state.match_available = true;
                                }
                                state.defer_match_input(found);
                            }
                        }
                        if state.match_available {
                            assert!(!state.tally_previous_literal());
                            state.match_available = false;
                        }
                        assert_eq!(state.strstart, length);
                        state
                            .bit_writer
                            .emit_fixed_frame(state.sym_buf.as_bytes(), true);
                        state.bit_writer.emit_align();
                        let mut wire = vec![0xa5; 4 * (length + 1) + 16];
                        let mut cursor = wire.as_mut_ptr();
                        let mut available = wire.len() as u32;
                        let mut total = 0;
                        let written = unsafe {
                            state.bit_writer.flush_to_raw_output(
                                &mut cursor,
                                &mut total,
                                &mut available,
                            )
                        };
                        assert_eq!(total as usize, written);
                        assert_eq!(available as usize + written, wire.len());
                        assert_eq!(cursor, wire.as_mut_ptr().wrapping_add(written));
                        assert!(state.bit_writer.pending.pending().is_empty());
                        assert_eq!(wire[0] & 7, 3);
                        assert!(wire[written..].iter().all(|byte| *byte == 0xa5));
                        let mut output = vec![0xa5; length + 16];
                        let (decoded, result) = crate::inflate::decompress_slice(
                            &mut output,
                            &wire[..written],
                            crate::inflate::InflateConfig {
                                window_bits: -window_bits,
                            },
                        );
                        assert_eq!(result, crate::ReturnCode::Ok);
                        assert_eq!(
                            decoded, input,
                            "level={level} window_bits={window_bits} length={length} period={period}"
                        );
                        assert!(output[length..].iter().all(|byte| *byte == 0xa5));
                    }
                }
                let _ =
                    crate::deflate::end(unsafe { stream.as_partially_init().as_maybe_uninit() });
            }
        }
    }

    #[test]
    fn previous_tokens_preserve_deferred_input_history() {
        use crate::deflate::{DeflateConfig, DeflateStream};

        for window_bits in 9..=15 {
            let mut stream = DeflateStream::new(DeflateConfig {
                level: 9,
                window_bits: -window_bits,
                ..Default::default()
            });
            for period in [1, 7] {
                for (length, lookahead) in [(3, 2), (3, 300), (258, 257), (258, 300)] {
                    for literal in [false, true] {
                        let state = &mut stream.state;
                        let input: Vec<u8> =
                            (0..state.window_size).map(|i| (i % period) as u8).collect();
                        state.window.filled_mut().copy_from_slice(&input);
                        state.zng_tr_init();
                        state.strstart = period + 2;
                        state.lookahead = lookahead;
                        state.prev_match = 1;
                        state.prev_length = length as u16;
                        let position = state.strstart - 1;
                        for &byte in &input[..position] {
                            assert!(!state.tally_lit(byte));
                        }
                        let count = if literal {
                            assert!(!state.tally_previous_literal());
                            1
                        } else {
                            assert!(!state.tally_previous_match());
                            let max_insert = state.strstart + state.lookahead - 3;
                            state.finish_previous_match(max_insert);
                            assert_eq!(state.strstart, position + length);
                            assert_eq!(state.lookahead, lookahead - (length - 1));
                            assert_eq!(state.prev_length, 0);
                            assert!(!state.match_available);
                            length
                        };
                        let mut decoded = Vec::new();
                        for (distance, value) in state.sym_buf.iter() {
                            if distance == 0 {
                                decoded.push(value);
                            } else {
                                for _ in 0..value as usize + 3 {
                                    decoded.push(decoded[decoded.len() - distance as usize]);
                                }
                            }
                        }
                        assert_eq!(decoded, input[..position + count]);
                    }
                }
            }
            let _ = crate::deflate::end(unsafe { stream.as_partially_init().as_maybe_uninit() });
        }
    }

    #[test]
    fn slow_search_preserves_lazy_fallback_and_input_history() {
        use crate::deflate::{state::HashCalcVariant, DeflateConfig, DeflateStream};

        for window_bits in 9..=15 {
            let mut stream = DeflateStream::new(DeflateConfig {
                level: 9,
                window_bits: -window_bits,
                ..Default::default()
            });
            for variant in [HashCalcVariant::Standard, HashCalcVariant::Roll] {
                let state = &mut stream.state;
                let scan = state.w_size + 20;
                let input: Vec<u8> = (0..state.window_size).map(|i| (i % 7) as u8).collect();
                state.window.filled_mut().copy_from_slice(&input);
                state.initialize_match_state();
                state.hash_calc_variant = variant;
                state.strstart = scan;
                state.insert_string(1, scan - 1);
                let candidate = state.quick_insert_string(scan);
                assert!(candidate > 0 && scan - candidate as usize <= state.max_dist());
                for best in [0, 2, 3, 7, 8, 257, 258] {
                    for lookahead in [0, 2, 3, 257, 258] {
                        for budget in [0, 1, 2, u16::MAX] {
                            state.prev_length = best;
                            state.lookahead = lookahead;
                            state.match_start = (scan - 7) as u16;
                            state.max_chain_length = budget;
                            let initial = if best == 0 { 2 } else { best as usize };
                            let (length, start) = super::longest_match_slow(state, candidate);
                            assert!(length <= 258);
                            if (length, start) == (initial, state.match_start)
                                || (length, start) == (initial.min(lookahead), state.match_start)
                            {
                                continue;
                            }
                            assert!(length <= lookahead);
                            let distance = scan - start as usize;
                            assert!((1..=state.max_dist()).contains(&distance));
                            let mut decoded = input[..scan].to_vec();
                            for _ in 0..length {
                                decoded.push(decoded[decoded.len() - distance]);
                            }
                            assert_eq!(decoded, input[..scan + length]);
                        }
                    }
                }
            }
            let _ = crate::deflate::end(unsafe { stream.as_partially_init().as_maybe_uninit() });
        }
    }

    #[test]
    fn initial_slow_chain_matches_reference_selection() {
        use crate::deflate::{state::HashCalcVariant, DeflateConfig, DeflateStream};

        let mut stream = DeflateStream::new(DeflateConfig::default());
        for variant in [HashCalcVariant::Standard, HashCalcVariant::Roll] {
            stream.state.hash_calc_variant = variant;
            for tied in [false, true] {
                for (i, head) in stream.state.head.as_mut_slice().iter_mut().enumerate() {
                    *head = if tied {
                        1
                    } else {
                        (i as u16).wrapping_mul(37).wrapping_add(11)
                    };
                }
                for best in [3, 4, 8, 257, 258] {
                    let scan: Vec<u8> = (0..=best)
                        .map(|i| (i as u8).wrapping_mul(13).wrapping_add(7))
                        .collect();
                    for current in [0, 1, 257, u16::MAX] {
                        let update = |history: u32, byte: u8| match variant {
                            HashCalcVariant::Standard => {
                                (byte as u32).wrapping_mul(2654435761) >> 16
                            }
                            HashCalcVariant::Roll => ((history << 5) ^ byte as u32) & 32767,
                        };
                        let mut hash = update(update(0, scan[1]), scan[2]);
                        let mut expected = (current, 0);
                        for (i, byte) in scan[3..].iter().enumerate() {
                            hash = update(hash, *byte);
                            let head = stream.state.head.as_slice()[hash as usize];
                            if head < expected.0 {
                                expected = (head, (i + 1) as u16);
                            }
                        }
                        assert_eq!(
                            super::initial_slow_chain(stream.state, &scan, best, current),
                            expected
                        );
                    }
                }
            }
        }
        let _ = crate::deflate::end(unsafe { stream.as_partially_init().as_maybe_uninit() });
    }

    fn check_candidate_after_window_slide(
        state: &mut crate::deflate::State<'_>,
        input: &[u8],
        scan: usize,
    ) {
        use crate::deflate::state::HashCalcVariant;

        let width = state.w_size;
        crate::deflate::slide_hash::slide_match_window(state);
        assert_eq!(state.strstart, scan - width);
        let candidate = state.prev.as_slice()[state.strstart & (width - 1)];
        check_candidate_history(state, input, scan, candidate);

        let insertion_start = state.strstart + 1;
        state.advance_match_input(8);
        let mut heads = state.head.as_slice().to_vec();
        let mut links = state.prev.as_slice().to_vec();
        let mut history = state.ins_h;
        let mut expected = 0;
        for position in insertion_start..=state.strstart {
            let hash = match state.hash_calc_variant {
                HashCalcVariant::Standard => {
                    let value = u32::from_le_bytes(
                        state.window.filled()[position..position + 4]
                            .try_into()
                            .unwrap(),
                    );
                    (value.wrapping_mul(2654435761) >> 16) as usize
                }
                HashCalcVariant::Roll => {
                    history = ((history << 5) ^ state.window.filled()[position + 2] as u32) & 32767;
                    history as usize
                }
            };
            expected = heads[hash];
            links[position & (width - 1)] = expected;
            heads[hash] = position as u16;
        }
        state.insert_string(insertion_start, 7);
        let candidate = state.quick_insert_string(state.strstart);
        assert_eq!(candidate, expected);
        assert_eq!(state.head.as_slice(), heads);
        assert_eq!(state.prev.as_slice(), links);
        assert_eq!(state.ins_h, history);
        for position in (state.strstart + 1).saturating_sub(width).max(1)..=state.strstart {
            assert!((links[position & (width - 1)] as usize) < position);
        }
        check_candidate_history(state, input, scan + 8, candidate);
    }

    fn check_candidate_history(
        state: &crate::deflate::State<'_>,
        input: &[u8],
        scan: usize,
        candidate: u16,
    ) {
        if candidate != 0 && state.strstart - candidate as usize <= state.max_dist() {
            for slow in [false, true] {
                let (length, start) = if slow {
                    super::longest_match_slow(state, candidate)
                } else {
                    super::longest_match(state, candidate)
                };
                if length >= 3 {
                    assert!(length <= 258 && length <= state.lookahead);
                    let distance = state.strstart - start as usize;
                    assert!((1..=state.max_dist()).contains(&distance));
                    let mut decoded = input[..scan].to_vec();
                    for _ in 0..length {
                        decoded.push(decoded[decoded.len() - distance]);
                    }
                    assert_eq!(decoded, input[..scan + length]);
                } else {
                    assert_eq!((length, start), (2, 0));
                }
            }
        }
    }

    #[test]
    fn rolling_batches_establish_non_offset_search_chains() {
        use crate::deflate::{state::HashCalcVariant, DeflateConfig, DeflateStream};

        for window_bits in 9..=15 {
            let mut stream = DeflateStream::new(DeflateConfig {
                level: 6,
                window_bits: -window_bits,
                ..Default::default()
            });
            let width = stream.state.w_size;
            let limit = stream.state.max_dist();
            for scan in [
                1,
                2,
                limit - 1,
                limit,
                limit + 1,
                limit + 2,
                width - 1,
                width,
                width + 1,
                2 * width - super::MIN_LOOKAHEAD,
            ] {
                for history in [0, u32::MAX] {
                    for periodic in [false, true] {
                        for budget in [0, 1, 2, u16::MAX] {
                            let state = &mut stream.state;
                            let input: Vec<u8> = (0..state.window_size)
                                .map(|i| if periodic { (i % 7) as u8 } else { 0 })
                                .collect();
                            state.window.filled_mut().copy_from_slice(&input);
                            state.initialize_match_state();
                            state.hash_calc_variant = HashCalcVariant::Roll;
                            state.ins_h = history;
                            state.prev.as_mut_slice().fill(u16::MAX);
                            state.strstart = scan;
                            state.lookahead = 258;
                            state.prev_length = 2;
                            state.match_start = 0;
                            state.good_match = 3;
                            state.max_chain_length = budget;
                            state.nice_match = 258;

                            let mut heads = vec![0u16; 65536];
                            let mut links = vec![u16::MAX; width];
                            let mut hash = history;
                            let mut expected = 0;
                            for position in 1..=scan {
                                hash = ((hash << 5) ^ input[position + 2] as u32) & 32767;
                                expected = heads[hash as usize];
                                links[position & (width - 1)] = expected;
                                heads[hash as usize] = position as u16;
                            }
                            state.insert_string(1, scan - 1);
                            let candidate = state.quick_insert_string(scan);
                            assert_eq!(candidate, expected);
                            assert_eq!(state.ins_h, hash);
                            assert_eq!(state.head.as_slice(), heads);
                            assert_eq!(state.prev.as_slice(), links);
                            if scan < width {
                                assert_eq!(links[0], u16::MAX);
                            }
                            for position in (scan + 1).saturating_sub(width).max(1)..=scan {
                                assert!((links[position & (width - 1)] as usize) < position);
                            }
                            if candidate != 0 && scan - candidate as usize <= state.max_dist() {
                                let (length, start) = super::longest_match(state, candidate);
                                if length >= 3 {
                                    assert!(length <= 258);
                                    let distance = scan - start as usize;
                                    assert!((1..=state.max_dist()).contains(&distance));
                                    let mut decoded = input[..scan].to_vec();
                                    for _ in 0..length {
                                        decoded.push(decoded[decoded.len() - distance]);
                                    }
                                    assert_eq!(decoded, input[..scan + length]);
                                } else {
                                    assert_eq!((length, start), (2, 0));
                                }
                                if !periodic && history == 0 {
                                    assert_eq!((length, start), (258, candidate));
                                }
                            }
                            assert_eq!(state.window.filled(), input);
                            if scan == 2 * width - super::MIN_LOOKAHEAD {
                                check_candidate_after_window_slide(state, &input, scan);
                            }
                        }
                    }
                }
            }
            let _ = crate::deflate::end(unsafe { stream.as_partially_init().as_maybe_uninit() });
        }
    }

    #[test]
    fn standard_batches_establish_non_offset_search_chains() {
        use crate::deflate::{DeflateConfig, DeflateStream};

        for window_bits in 9..=15 {
            let mut stream = DeflateStream::new(DeflateConfig {
                level: 6,
                window_bits: -window_bits,
                ..Default::default()
            });
            let width = stream.state.w_size;
            let limit = stream.state.max_dist();
            for scan in [
                1,
                2,
                limit - 1,
                limit,
                limit + 1,
                limit + 2,
                width - 1,
                width,
                width + 1,
                2 * width - super::MIN_LOOKAHEAD,
            ] {
                for separated in [false, true] {
                    if separated && scan < 8 {
                        continue;
                    }
                    for budget in [0, 1, 2, u16::MAX] {
                        let state = &mut stream.state;
                        let mut input = vec![u8::from(separated); state.window_size];
                        if separated {
                            input[1..5].fill(0);
                            input[scan..scan + 4].fill(0);
                        }
                        state.window.filled_mut().copy_from_slice(&input);
                        state.initialize_match_state();
                        state.prev.as_mut_slice().fill(u16::MAX);
                        state.strstart = scan;
                        state.lookahead = 258;
                        state.prev_length = 2;
                        state.match_start = 0;
                        state.good_match = 3;
                        state.max_chain_length = budget;
                        state.nice_match = 258;
                        state.insert_string(1, scan - 1);
                        let candidate = state.quick_insert_string(scan);
                        assert_eq!(candidate as usize, if separated { 1 } else { scan - 1 });
                        if scan < width {
                            assert_eq!(state.prev.as_slice()[0], u16::MAX);
                        }
                        for position in (scan + 1).saturating_sub(width).max(1)..=scan {
                            assert!(
                                (state.prev.as_slice()[position & (width - 1)] as usize) < position
                            );
                        }
                        assert!(state
                            .head
                            .as_slice()
                            .iter()
                            .all(|head| (*head as usize) <= scan));
                        if candidate != 0 && scan - candidate as usize <= state.max_dist() {
                            let (length, start) = super::longest_match(state, candidate);
                            assert_eq!(start, candidate);
                            assert_eq!(length, if separated { (scan - 1).min(258) } else { 258 });
                            let distance = scan - start as usize;
                            let mut decoded = input[..scan].to_vec();
                            for _ in 0..length {
                                decoded.push(decoded[decoded.len() - distance]);
                            }
                            assert_eq!(decoded, input[..scan + length]);
                        } else {
                            assert!(scan == 1 || (separated && scan > limit + 1));
                        }
                        assert_eq!(state.window.filled(), input);
                        if scan == 2 * width - super::MIN_LOOKAHEAD {
                            check_candidate_after_window_slide(state, &input, scan);
                        }
                    }
                }
            }
            let _ = crate::deflate::end(unsafe { stream.as_partially_init().as_maybe_uninit() });
        }
    }
}
