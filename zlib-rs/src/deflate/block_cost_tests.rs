use super::block_cost;

#[test]
fn rounding_accounts_for_header_and_partial_octets() {
    for bits in (0..=128).chain([usize::MAX - 18, usize::MAX - 11, usize::MAX - 10]) {
        let expected = (bits as u128 + 3).div_ceil(8);
        assert_eq!(block_cost::bytes(bits) as u128, expected);
    }
}

#[test]
fn selection_preserves_forced_fixed_and_stored_window_policy() {
    for (optimal, fixed, forced, expected) in [
        (9, 12, false, 9),
        (9, 12, true, 12),
        (12, 9, false, 9),
        (12, 9, true, 9),
        (9, 9, false, 9),
    ] {
        let best = block_cost::best(optimal, fixed, forced);
        assert_eq!(best, expected);
        assert!(block_cost::stored_fits((best - 4) as u32, best, true));
        assert!(!block_cost::stored_fits((best - 3) as u32, best, true));
        assert!(!block_cost::stored_fits((best - 4) as u32, best, false));
    }
}

#[test]
fn maximum_record_budget_leaves_room_for_pending_register_and_stored_header() {
    for level in 1..=9 {
        let slots = 1usize << (level + 6);
        let fixed = block_cost::bytes(31 * slots + 8);
        assert!(fixed + 9 <= 4 * slots);
        for incoming in 0..=64usize {
            let stored = (fixed - 4).min(u16::MAX as usize);
            assert!(block_cost::stored_fits(stored as u32, fixed, true));
            let written = (incoming + 3).div_ceil(8) + 4 + stored;
            assert!(written <= 4 * slots);
        }
    }
}

#[test]
fn selected_fixed_budget_covers_winners_ties_and_forced_blocks() {
    for level in 1..=9 {
        let slots = 1usize << (level + 6);
        let fixed_bits = 31 * slots + 8;
        let fixed = block_cost::bytes(fixed_bits);
        for optimal in [0, fixed - 1, fixed, fixed + 1, usize::MAX] {
            for forced in [false, true] {
                if block_cost::best(optimal, fixed, forced) != fixed {
                    continue;
                }
                for body in [0, 7, fixed_bits - 7, fixed_bits] {
                    for incoming in 0..=64usize {
                        let bits = incoming + 3 + body;
                        assert!(8 * (bits / 64) <= bits.div_ceil(8));
                        assert!(bits.div_ceil(8) < 4 * slots);
                    }
                }
            }
        }
    }
}

#[test]
fn selected_dynamic_budget_covers_framing_and_final_alignment() {
    for level in 1..=9 {
        let slots = 1usize << (level + 6);
        let fixed_bits = 31 * slots + 8;
        let fixed = block_cost::bytes(fixed_bits);
        for reduction in 0..=70 {
            let body = fixed_bits - reduction;
            let selected = block_cost::best(block_cost::bytes(body), fixed, false);
            if selected == fixed {
                continue;
            }

            for incoming in 0..=64usize {
                let bits = incoming + 3 + body;
                let flushed = 8 * (bits / 64);
                let aligned = bits.div_ceil(8);
                assert!(flushed <= aligned);
                assert!(aligned < 4 * slots);
            }
        }
    }
}
