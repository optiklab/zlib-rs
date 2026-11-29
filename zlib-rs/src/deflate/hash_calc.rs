#![forbid(unsafe_code)]

use crate::deflate::State;

pub use super::state::HashCalcVariant;

impl HashCalcVariant {
    /// Use rolling hash for deflate_slow algorithm with level 9. It allows us to
    /// properly lookup different hash chains to speed up longest_match search.
    pub fn for_max_chain_length(max_chain_length: u16) -> Self {
        if max_chain_length > 1024 {
            HashCalcVariant::Roll
        } else {
            HashCalcVariant::Standard
        }
    }
}

pub struct StandardHashCalc;

impl StandardHashCalc {
    #[cfg(test)]
    fn hash_calc(_: u32, val: u32) -> u32 {
        super::hash_value::standard_mix(val)
    }

    pub fn update_hash(_: u32, val: u32) -> u32 {
        super::hash_value::standard_index(val)
    }

    #[inline]
    pub fn quick_insert_string(state: &mut State, string: usize) -> u16 {
        let val = super::hash_input::standard_value(&state.window, string);
        Self::quick_insert_value(state, string, val)
    }

    #[inline]
    pub fn quick_insert_value(state: &mut State, string: usize, val: u32) -> u16 {
        let w_mask = state.w_mask();
        super::hash_insert::insert_standard(&mut state.head, &mut state.prev, string, w_mask, val)
    }

    pub fn insert_string(state: &mut State, string: usize, count: usize) {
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

pub struct RollHashCalc;

impl RollHashCalc {
    #[cfg(test)]
    fn hash_calc(h: u32, val: u32) -> u32 {
        super::hash_value::rolling_mix(h, val)
    }

    pub fn update_hash(h: u32, val: u32) -> u32 {
        super::hash_value::rolling_index(h, val)
    }

    pub fn quick_insert_string(state: &mut State, string: usize) -> u16 {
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

    pub fn insert_string(state: &mut State, string: usize, count: usize) {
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
