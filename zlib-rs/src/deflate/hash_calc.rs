#![forbid(unsafe_code)]

#[cfg(verus_keep_ghost)]
use super::state::State;
#[cfg(not(verus_keep_ghost))]
use crate::deflate::State;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg(test)]
use super::state::HashCalcVariant;

#[cfg(verus_keep_ghost)]
verus! {
// RFC mapping: DEFLATE (RFC 1951), section 4 (non-normative hash-chain search guidance).
// Internal hash input: assembles a four-byte little-endian word, not a wire-format field.
pub(super) open spec fn standard_word(window: Seq<u8>, position: usize) -> u32 {
    (window[position as int] as int
        + 256 * window[position as int + 1] as int
        + 65536 * window[position as int + 2] as int
        + 16777216 * window[position as int + 3] as int) as u32
}

#[verifier::prophetic]
// RFC mapping: DEFLATE (RFC 1951), section 4 (non-normative hash-chain search guidance).
// Internal frame condition: preserves hash-buffer addresses, capacity, ownership, and release
// state.
pub(super) open spec fn hash_storage(before: &State, after: &State) -> bool {
    after.head.valid() && after.prev.valid()
        && after.head.pointer_spec() == before.head.pointer_spec()
        && after.prev.pointer_spec() == before.prev.pointer_spec()
        && after.prev.capacity_spec() == before.prev.capacity_spec()
        && after.head.released() == before.head.released()
        && after.prev.released() == before.prev.released()
        && after.head.owns_storage() == before.head.owns_storage()
        && after.prev.owns_storage() == before.prev.owns_storage()
}

// RFC mapping: DEFLATE (RFC 1951), section 4 (non-normative hash-chain search guidance).
// Internal bound: limits four-byte hash reads to the available window storage.
pub(super) open spec fn standard_count(state: &State, position: usize, count: usize) -> nat {
    if state.window.capacity_spec() as int - position >= 3 {
        vstd::math::min(count as int, state.window.capacity_spec() as int - position - 3) as nat
    } else { 0 }
}

#[verifier::prophetic]
// RFC mapping: DEFLATE (RFC 1951), section 4 (non-normative hash-chain search guidance).
// Internal transition: inserts one multiplicative hash and preserves unrelated state and array
// entries.
pub(super) open spec fn standard_inserted(
    before: &State, after: &State, position: usize, value: u32, previous: u16,
) -> bool {
    let hash = ((value as int * 2654435761) % 4294967296) / 65536;
    State { head: before.head, prev: before.prev, ..*after } == *before
        && hash_storage(before, after)
        && previous == before.head.values()[hash]
        && (forall|i: int| 0 <= i < 65536 ==> #[trigger] after.head.values()[i] ==
            if previous != position as u16 && i == hash {
                position as u16
            } else { before.head.values()[i] })
        && (forall|i: int| 0 <= i < before.prev.capacity_spec() ==>
            #[trigger] after.prev.values()[i] ==
                if previous != position as u16
                    && i == (position & ((before.w_size - 1) as usize)) {
                    previous
                } else { before.prev.values()[i] })
}

#[verifier::prophetic]
// RFC mapping: DEFLATE (RFC 1951), section 4 (non-normative hash-chain search guidance).
// Internal transition: updates the rolling hash and inserts one head/link pair.
pub(super) open spec fn rolling_inserted(
    before: &State, after: &State, position: usize, previous: u16,
) -> bool {
    State { head: before.head, prev: before.prev, ins_h: before.ins_h, ..*after } == *before
        && hash_storage(before, after)
        && after.ins_h == ((before.ins_h << 5u32)
            ^ before.window.values()[position as int + 2] as u32) & 32767u32
        && after.ins_h < 32768
        && previous == before.head.values()[after.ins_h as int]
        && (forall|i: int| 0 <= i < 65536 ==> #[trigger] after.head.values()[i] ==
            if previous != position as u16 && i == after.ins_h {
                position as u16
            } else { before.head.values()[i] })
        && (forall|i: int| 0 <= i < before.prev.capacity_spec() ==>
            #[trigger] after.prev.values()[i] ==
                if previous != position as u16
                    && i == (position & ((before.w_size - 1) as usize)) {
                    previous
                } else { before.prev.values()[i] })
}

#[verifier::prophetic]
// RFC mapping: DEFLATE (RFC 1951), section 4 (non-normative hash-chain search guidance).
// Internal transition: relates state to a bounded batch of multiplicative-hash insertions.
pub(super) open spec fn standard_batch_inserted(
    before: &State, after: &State, position: usize, count: usize,
) -> bool {
    hash_storage(before, after)
        && State { head: before.head, prev: before.prev, ..*after } == *before
        && (after.head.values(), after.prev.values()) == super::hash_batch::prefix(
            before.window.values(), position as int, (before.w_size - 1) as usize,
            before.head.values(), before.prev.values(), standard_count(before, position, count))
        && (super::hash_batch::past(before.head.values(), position as int)
            && super::hash_batch::past(before.prev.values(), position as int) ==>
            super::hash_batch::past(after.head.values(),
                position as int + standard_count(before, position, count))
            && super::hash_batch::past(after.prev.values(),
                position as int + standard_count(before, position, count)))
}

#[verifier::prophetic]
// RFC mapping: DEFLATE (RFC 1951), section 4 (non-normative hash-chain search guidance).
// Internal transition: relates state to a batch of rolling-hash insertions.
pub(super) open spec fn rolling_batch_inserted(
    before: &State, after: &State, position: usize, count: usize,
) -> bool {
    hash_storage(before, after)
        && State { head: before.head, prev: before.prev, ins_h: before.ins_h, ..*after } == *before
        && (count > 0 ==> after.ins_h < 32768)
        && (after.head.values(), after.prev.values(), after.ins_h) == super::hash_roll_batch::prefix(
            before.window.values(), position as int, (before.w_size - 1) as usize,
            before.head.values(), before.prev.values(), before.ins_h, count as nat)
        && (super::hash_batch::past(before.head.values(), position as int)
            && super::hash_batch::past(before.prev.values(), position as int) ==>
            super::hash_batch::past(after.head.values(), position as int + count)
            && super::hash_batch::past(after.prev.values(), position as int + count))
}
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub struct StandardHashCalc;

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl StandardHashCalc {
    #[cfg(test)]
    fn hash_calc(_: u32, val: u32) -> u32 {
        super::hash_value::standard_mix(val)
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(state).head.valid(), old(state).prev.valid(),
            0 < old(state).w_size <= old(state).prev.capacity_spec(),
            old(state).window.valid(), old(state).window.storage_initialized(),
            string as int + 4 <= old(state).window.capacity_spec(),
        ensures standard_inserted(old(state), final(state), string,
            standard_word(old(state).window.values(), string), result),
    ))]
    pub(super) fn quick_insert_string(state: &mut State, string: usize) -> u16 {
        let val = super::hash_input::standard_value(&state.window, string);
        Self::quick_insert_value(state, string, val)
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(state).head.valid(), old(state).prev.valid(),
            0 < old(state).w_size <= old(state).prev.capacity_spec(),
        ensures standard_inserted(old(state), final(state), string, val, result),
    ))]
    pub(super) fn quick_insert_value(state: &mut State, string: usize, val: u32) -> u16 {
        let w_mask = state.w_mask();
        super::hash_insert::insert_standard(&mut state.head, &mut state.prev, string, w_mask, val)
    }
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl StandardHashCalc {
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(state).head.valid(), old(state).prev.valid(),
            0 < old(state).w_size <= old(state).prev.capacity_spec(),
            old(state).window.valid(), old(state).window.storage_initialized(),
            string <= old(state).window.capacity_spec() <= 65536,
            count <= usize::MAX - 3,
        ensures standard_batch_inserted(old(state), final(state), string, count),
    ))]
    pub(super) fn insert_string(state: &mut State, string: usize, count: usize) {
        let w_mask = state.w_mask();
        super::hash_batch::standard(
            &state.window,
            &mut state.head,
            &mut state.prev,
            string,
            count,
            w_mask,
        );
    }
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub struct RollHashCalc;

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl RollHashCalc {
    #[cfg(test)]
    fn hash_calc(h: u32, val: u32) -> u32 {
        super::hash_value::rolling_mix(h, val)
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        requires old(state).head.valid(), old(state).prev.valid(),
            0 < old(state).w_size <= old(state).prev.capacity_spec(),
            old(state).window.valid(), old(state).window.storage_initialized(),
            string as int + 3 <= old(state).window.capacity_spec(),
        ensures rolling_inserted(old(state), final(state), string, result),
    ))]
    pub(super) fn quick_insert_string(state: &mut State, string: usize) -> u16 {
        let val = super::hash_input::rolling_value(&state.window, string);

        let w_mask = state.w_mask();
        super::hash_insert::insert_rolling(
            &mut state.head,
            &mut state.prev,
            &mut state.ins_h,
            string,
            w_mask,
            val,
        )
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(state).head.valid(), old(state).prev.valid(),
            0 < old(state).w_size <= old(state).prev.capacity_spec(),
            old(state).window.valid(), old(state).window.storage_initialized(),
            old(state).window.capacity_spec() <= 65536,
            string as int + count + 2 <= old(state).window.capacity_spec(),
        ensures rolling_batch_inserted(old(state), final(state), string, count),
    ))]
    pub(super) fn insert_string(state: &mut State, string: usize, count: usize) {
        let w_mask = state.w_mask();
        super::hash_roll_batch::insert(
            &state.window,
            &mut state.head,
            &mut state.prev,
            &mut state.ins_h,
            string,
            count,
            w_mask,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_hash_wrappers_preserve_exact_tables_and_input() {
        use crate::deflate::{DeflateConfig, DeflateStream};

        let mut stream = DeflateStream::new(DeflateConfig {
            level: 6,
            window_bits: -9,
            ..Default::default()
        });
        for (rolling, quick) in [(false, false), (true, false), (true, true)] {
            for (position, request) in [
                (0, 0),
                (1, 4),
                (37, 1),
                (511, 4),
                (1020, 9),
                (1022, 0),
                (0, usize::MAX - 3),
            ] {
                let state = &mut stream.state;
                let count = if quick {
                    if request == 0 {
                        continue;
                    }
                    1
                } else if rolling {
                    request.min(state.window_size - position - 2)
                } else {
                    request
                };
                for (i, byte) in state.window.filled_mut().iter_mut().enumerate() {
                    *byte = (i * 131 + 17) as u8;
                }
                let input = state.window.filled().to_vec();
                state.head.as_mut_slice().fill(37);
                state.prev.as_mut_slice().fill(73);
                state.ins_h = u32::MAX;
                state.hash_calc_variant = if rolling {
                    HashCalcVariant::Roll
                } else {
                    HashCalcVariant::Standard
                };
                state.strstart = 123;
                state.lookahead = 19;
                state.match_start = 17;
                let mut heads = state.head.as_slice().to_vec();
                let mut links = state.prev.as_slice().to_vec();
                let mut history = state.ins_h;
                let found = if quick {
                    Some(state.quick_insert_string(position))
                } else {
                    state.insert_string(position, count);
                    None
                };
                let processed = if rolling {
                    count
                } else {
                    count.min((input.len() - position).saturating_sub(3))
                };
                for current in position..position + processed {
                    let hash = if rolling {
                        history = ((history << 5) ^ u32::from(input[current + 2])) & 32767;
                        history as usize
                    } else {
                        let word =
                            u32::from_le_bytes(input[current..current + 4].try_into().unwrap());
                        (word.wrapping_mul(2654435761) >> 16) as usize
                    };
                    let previous = heads[hash];
                    if let Some(found) = found {
                        assert_eq!(found, previous);
                    }
                    if previous != current as u16 {
                        heads[hash] = current as u16;
                        links[current & (state.w_size - 1)] = previous;
                    }
                }
                assert_eq!(state.head.as_slice(), heads);
                assert_eq!(state.prev.as_slice(), links);
                assert_eq!(state.ins_h, history);
                assert_eq!(state.window.filled(), input);
                assert_eq!(
                    (state.strstart, state.lookahead, state.match_start),
                    (123, 19, 17)
                );
            }
        }
        let _ = crate::deflate::end(&mut stream);
    }

    #[test]
    fn roll_hash_calc() {
        assert_eq!(RollHashCalc::hash_calc(2565, 93), 82173);
        assert_eq!(RollHashCalc::hash_calc(16637, 10), 532394);
        assert_eq!(RollHashCalc::hash_calc(8106, 100), 259364);
        assert_eq!(RollHashCalc::hash_calc(29988, 101), 959717);
        assert_eq!(RollHashCalc::hash_calc(9445, 98), 302274);
        assert_eq!(RollHashCalc::hash_calc(7362, 117), 235573);
        assert_eq!(RollHashCalc::hash_calc(6197, 103), 198343);
        assert_eq!(RollHashCalc::hash_calc(1735, 32), 55488);
        assert_eq!(RollHashCalc::hash_calc(22720, 61), 727101);
        assert_eq!(RollHashCalc::hash_calc(6205, 32), 198528);
        assert_eq!(RollHashCalc::hash_calc(3826, 117), 122421);
        assert_eq!(RollHashCalc::hash_calc(24117, 101), 771781);
    }

    #[test]
    fn standard_hash_calc() {
        assert_eq!(StandardHashCalc::hash_calc(0, 807411760), 65468);
        assert_eq!(StandardHashCalc::hash_calc(0, 540024864), 42837);
        assert_eq!(StandardHashCalc::hash_calc(0, 538980384), 33760);
        assert_eq!(StandardHashCalc::hash_calc(0, 775430176), 8925);
        assert_eq!(StandardHashCalc::hash_calc(0, 941629472), 42053);
    }
}
