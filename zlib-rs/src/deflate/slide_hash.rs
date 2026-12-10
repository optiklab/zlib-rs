use super::hash_slide::generic_slide_hash_chain;
#[cfg(verus_keep_ghost)]
use super::{hash_calc, state::State};
#[cfg(not(verus_keep_ghost))]
use crate::deflate::State;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg(verus_keep_ghost)]
verus! {
#[verifier::prophetic]
// RFC mapping: DEFLATE (RFC 1951), section 4 (non-normative hash-chain search guidance).
// Internal sliding-window transition: subtracts the window width from retained positions and clears
// older positions.
pub(super) open spec fn hash_tables_shifted(before: &State, after: &State) -> bool {
    hash_calc::hash_storage(before, after)
        && (forall|i: int| 0 <= i < 65536 ==> #[trigger] after.head.values()[i] as int ==
            if before.head.values()[i] >= before.w_size {
                before.head.values()[i] as int - before.w_size
            } else { 0 })
        && (forall|i: int| 0 <= i < before.prev.capacity_spec() ==>
            #[trigger] after.prev.values()[i] as int ==
                if before.prev.values()[i] >= before.w_size {
                    before.prev.values()[i] as int - before.w_size
                } else { 0 })
}
}

#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires old(state).head.valid(), old(state).prev.valid(),
        512 <= old(state).w_size <= 32768,
    ensures hash_tables_shifted(old(state), final(state)),
        (State { head: old(state).head, prev: old(state).prev, ..*final(state) }) == *old(state),
))]
pub(super) fn slide_hash(state: &mut State) {
    let wsize = state.w_size as u16;
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost initial_heads = state.head.values();
        let ghost initial_links = state.prev.values();
        let ghost shifted_heads: Seq<u16>;
        let ghost shifted_links: Seq<u16>;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        state.head.storage_values();
        state.prev.storage_values();
        assert(state.prev.capacity_spec() % 32 == 0);
    }

    // The state.head and state.prev slices have a length that is a power of 2 between 8 and 16.
    // That knowledge means `chunks_exact` with a (small) power of 2 can be used without risk of
    // missing elements.
    {
        let table = state.head.as_mut_slice();
        slide_hash_chain(table, wsize);
        #[cfg(verus_keep_ghost)]
        proof! { shifted_heads = table@; }
    }
    {
        let table = state.prev.as_mut_slice();
        slide_hash_chain(table, wsize);
        #[cfg(verus_keep_ghost)]
        proof! { shifted_links = table@; }
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        state.head.storage_values();
        state.prev.storage_values();
        assert forall|i: int| 0 <= i < 65536 implies
            #[trigger] state.head.values()[i] as int ==
                if initial_heads[i] >= wsize { initial_heads[i] as int - wsize } else { 0 } by {
            assert(state.head.contents()[i] == vstd::raw_ptr::MemContents::Init(shifted_heads[i]));
            assert(shifted_heads[i] as int ==
                if initial_heads[i] >= wsize { initial_heads[i] as int - wsize } else { 0 });
        }
        assert forall|i: int| 0 <= i < state.prev.capacity_spec() implies
            #[trigger] state.prev.values()[i] as int ==
                if initial_links[i] >= wsize { initial_links[i] as int - wsize } else { 0 } by {
            assert(state.prev.contents()[i] == vstd::raw_ptr::MemContents::Init(shifted_links[i]));
            assert(shifted_links[i] as int ==
                if initial_links[i] >= wsize { initial_links[i] as int - wsize } else { 0 });
        }
    }
}

#[inline]
#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires old(state).window.valid(), old(state).window.storage_initialized(),
        old(state).head.valid(), old(state).prev.valid(),
        512 <= old(state).w_size <= 32768,
        old(state).window.capacity_spec() == 2 * old(state).w_size,
        old(state).w_size < old(state).strstart <= 2 * old(state).w_size,
    ensures hash_tables_shifted(old(state), final(state)),
        (State {
            window: old(state).window, head: old(state).head, prev: old(state).prev,
            strstart: old(state).strstart, match_start: old(state).match_start,
            prev_length: old(state).prev_length, block_start: old(state).block_start,
            insert: old(state).insert, ..*final(state)
        }) == *old(state),
        final(state).window.valid(), final(state).window.storage_initialized(),
        final(state).window.capacity_spec() == old(state).window.capacity_spec(),
        final(state).window.pointer_spec() == old(state).window.pointer_spec(),
        final(state).window.owns_storage() == old(state).window.owns_storage(),
        final(state).window.released() == old(state).window.released(),
        final(state).window.values().take(old(state).w_size as int)
            == old(state).window.values().subrange(old(state).w_size as int, 2 * old(state).w_size as int),
        final(state).window.values().skip(old(state).w_size as int)
            == old(state).window.values().skip(old(state).w_size as int),
        final(state).strstart == old(state).strstart - old(state).w_size,
        final(state).match_start as int == if old(state).match_start >= old(state).w_size {
            old(state).match_start as int - old(state).w_size
        } else { 0 },
        final(state).prev_length == if old(state).match_start >= old(state).w_size {
            old(state).prev_length
        } else { 0 },
        final(state).insert == if old(state).insert <= final(state).strstart {
            old(state).insert
        } else { final(state).strstart },
        final(state).block_start as int == if old(state).block_start as int - old(state).w_size >= isize::MIN as int {
            old(state).block_start as int - old(state).w_size
        } else { old(state).block_start as int - old(state).w_size + usize::MAX as int + 1 },
        forall|input: Seq<u8>, position: nat|
            #[trigger] crate::encoder_match_prefix_specs::full_lz_window(input,
                old(state).window.values(), old(state).strstart as nat, position, old(state).lookahead as nat)
            ==> crate::encoder_match_prefix_specs::full_lz_window(input,
                final(state).window.values(), final(state).strstart as nat, position, final(state).lookahead as nat),
))]
pub(super) fn slide_match_window(state: &mut State) {
    #[cfg(verus_keep_ghost)]
    proof! { state.window.storage_values(); }
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost window = state.window.values();
        let ghost start = state.strstart;
        let ghost lookahead = state.lookahead;
    }
    let wsize = state.w_size;
    state.window.shift(
        wsize,
        &mut state.match_start,
        &mut state.prev_length,
        &mut state.strstart,
        &mut state.block_start,
        &mut state.insert,
    );
    slide_hash(state);
    #[cfg(verus_keep_ghost)]
    proof! {
        state.window.storage_values();
        assert forall|input: Seq<u8>, position: nat|
            #[trigger] crate::encoder_match_prefix_specs::full_lz_window(
                input, window, start as nat, position, lookahead as nat)
            implies crate::encoder_match_prefix_specs::full_lz_window(
                input, state.window.values(), state.strstart as nat, position, state.lookahead as nat) by {
            crate::encoder_match_prefix_proofs::full_lz_slide(
                input, window, state.window.values(), start as nat, position,
                lookahead as nat, wsize as nat);
        }
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(
    requires old(table).len() % 32 == 0,
    ensures final(table).len() == old(table).len(),
        forall|i: int| 0 <= i < old(table).len() ==>
            #[trigger] final(table)@[i] as int ==
                if old(table)@[i] >= wsize { old(table)@[i] as int - wsize } else { 0 },
))]
fn slide_hash_chain(table: &mut [u16], wsize: u16) {
    #[cfg(target_arch = "x86_64")]
    if crate::cpu_features::is_enabled_avx2_and_bmi2() {
        // SAFETY: the avx2 and bmi2 target feature are enabled.
        return unsafe { avx2::slide_hash_chain(table, wsize) };
    }

    #[cfg(target_arch = "aarch64")]
    if crate::cpu_features::is_enabled_neon() {
        return unsafe { neon::slide_hash_chain(table, wsize) };
    }

    // FIXME: Remove lsx feature guard once MSRV is 1.89.0 or higher
    #[cfg(all(target_arch = "loongarch64", feature = "lsx"))]
    if crate::cpu_features::is_enabled_lsx() {
        return unsafe { lsx::slide_hash_chain(table, wsize) };
    }

    #[cfg(target_arch = "wasm32")]
    if crate::cpu_features::is_enabled_simd128() {
        // SAFETY: the simd128 target feature is enabled.
        return unsafe { wasm::slide_hash_chain(table, wsize) };
    }

    rust::slide_hash_chain(table, wsize);
}

mod rust {
    #[cfg(verus_keep_ghost)]
    use vstd::prelude::*;

    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires old(table).len() % 32 == 0,
        ensures final(table).len() == old(table).len(),
            forall|i: int| 0 <= i < old(table).len() ==>
                #[trigger] final(table)@[i] as int ==
                    if old(table)@[i] >= wsize { old(table)@[i] as int - wsize } else { 0 },
    ))]
    pub fn slide_hash_chain(table: &mut [u16], wsize: u16) {
        // 32 means that 4 128-bit values can be processed per iteration. That appear to be the
        // optimal amount on x86_64 (SSE) and aarch64 (NEON).
        super::generic_slide_hash_chain::<32>(table, wsize);
    }
}

#[cfg(target_arch = "x86_64")]
mod avx2 {
    /// # Safety
    ///
    /// Behavior is undefined if the `avx2` target feature is not enabled
    #[target_feature(enable = "avx2")]
    #[target_feature(enable = "bmi2")]
    #[target_feature(enable = "bmi1")]
    pub unsafe fn slide_hash_chain(table: &mut [u16], wsize: u16) {
        // 64 means that 4 256-bit values can be processed per iteration.
        // That appear to be the optimal amount for avx2.
        //
        // This vectorizes well https://godbolt.org/z/sGbdYba7K
        super::generic_slide_hash_chain::<64>(table, wsize);
    }
}

#[cfg(target_arch = "aarch64")]
mod neon {
    /// # Safety
    ///
    /// Behavior is undefined if the `neon` target feature is not enabled
    #[target_feature(enable = "neon")]
    pub unsafe fn slide_hash_chain(table: &mut [u16], wsize: u16) {
        // 32 means that 4 128-bit values can be processed per iteration. That appear to be the
        // optimal amount for neon.
        super::generic_slide_hash_chain::<32>(table, wsize);
    }
}

// FIXME: Remove lsx feature guard once MSRV is 1.89.0 or higher
#[cfg(all(target_arch = "loongarch64", feature = "lsx"))]
mod lsx {
    /// # Safety
    ///
    /// Behavior is undefined if the `lsx` target feature is not enabled.
    #[target_feature(enable = "lsx")]
    pub unsafe fn slide_hash_chain(table: &mut [u16], wsize: u16) {
        // 32 means that 4 128-bit values can be processed per iteration. That appear to be the
        // optimal amount for LSX.
        super::generic_slide_hash_chain::<32>(table, wsize);
    }
}

#[cfg(target_arch = "wasm32")]
mod wasm {
    /// # Safety
    ///
    /// Behavior is undefined if the `simd128` target feature is not enabled
    #[target_feature(enable = "simd128")]
    pub unsafe fn slide_hash_chain(table: &mut [u16], wsize: u16) {
        // 32 means that 4 128-bit values can be processed per iteration. That appear to be the
        // optimal amount on x86_64 (SSE) and aarch64 (NEON), which is what this will ultimately
        // compile down to.
        super::generic_slide_hash_chain::<32>(table, wsize);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WSIZE: u16 = 32768;

    const INPUT: [u16; 64] = [
        0, 0, 28790, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 43884, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 64412, 0, 0, 0, 0, 0, 21043, 0, 0, 0, 0, 0, 23707, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 64026, 0, 0, 20182,
    ];

    const OUTPUT: [u16; 64] = [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 11116, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 31644, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 31258, 0, 0, 0,
    ];

    #[test]
    fn test_slide_hash_rust() {
        let mut input = INPUT;

        rust::slide_hash_chain(&mut input, WSIZE);

        assert_eq!(input, OUTPUT);
    }

    #[test]
    fn state_window_slide_preserves_exact_bytes_and_cursors() {
        use crate::deflate::{DeflateConfig, DeflateStream};

        for bits in 9..=15 {
            for retained_match in [false, true] {
                let mut stream = DeflateStream::new(DeflateConfig {
                    window_bits: -bits,
                    ..Default::default()
                });
                let state = &mut stream.state;
                let width = state.w_size;
                for (i, byte) in state.window.filled_mut().iter_mut().enumerate() {
                    *byte = (i % 251) as u8;
                }
                for (i, cell) in state.head.as_mut_slice().iter_mut().enumerate() {
                    *cell = (i * 131) as u16;
                }
                for (i, cell) in state.prev.as_mut_slice().iter_mut().enumerate() {
                    *cell = (i * 257) as u16;
                }
                state.strstart = 2 * width - crate::deflate::MIN_LOOKAHEAD;
                state.match_start = if retained_match {
                    width + 17
                } else {
                    width - 1
                } as u16;
                state.prev_length = 258;
                state.block_start = if retained_match { 0 } else { isize::MIN };
                state.insert = width;
                state.lookahead = 4;
                state.ins_h = u32::MAX;
                let block_start = state.block_start;
                let input = state.window.filled().to_vec();
                let head = state.head.as_slice().to_vec();
                let prev = state.prev.as_slice().to_vec();
                let window_pointer = state.window.filled().as_ptr();
                let head_pointer = state.head.as_ptr();
                let prev_pointer = state.prev.as_ptr();

                slide_match_window(state);

                assert_eq!(state.window.filled().as_ptr(), window_pointer);
                assert_eq!(state.head.as_ptr(), head_pointer);
                assert_eq!(state.prev.as_ptr(), prev_pointer);
                assert_eq!(&state.window.filled()[..width], &input[width..]);
                assert_eq!(&state.window.filled()[width..], &input[width..]);
                assert_eq!(state.strstart, width - crate::deflate::MIN_LOOKAHEAD);
                assert_eq!(state.match_start, if retained_match { 17 } else { 0 });
                assert_eq!(state.prev_length, if retained_match { 258 } else { 0 });
                assert_eq!(state.block_start, block_start.wrapping_sub(width as isize));
                assert_eq!(state.insert, state.strstart);
                assert_eq!(state.lookahead, 4);
                assert_eq!(state.ins_h, u32::MAX);
                assert_eq!(state.head.as_slice().len(), head.len());
                assert_eq!(state.prev.as_slice().len(), prev.len());
                for (after, before) in state.head.as_slice().iter().zip(head) {
                    assert_eq!(*after, before.saturating_sub(width as u16));
                }
                for (after, before) in state.prev.as_slice().iter().zip(prev) {
                    assert_eq!(*after, before.saturating_sub(width as u16));
                }
                let _ = crate::deflate::end(&mut stream);
            }
        }
    }

    #[test]
    fn state_slide_hash_preserves_storage_and_non_hash_fields() {
        use crate::deflate::{DeflateConfig, DeflateStream};

        for bits in 9..=15 {
            let mut stream = DeflateStream::new(DeflateConfig {
                window_bits: -bits,
                ..Default::default()
            });
            let state = &mut stream.state;
            let width = state.w_size as u16;
            state.window.filled_mut().fill(0xa5);
            state.strstart = state.w_size + 17;
            state.match_start = 19;
            state.ins_h = u32::MAX;
            for (i, cell) in state.head.as_mut_slice().iter_mut().enumerate() {
                *cell = (i * 131) as u16;
            }
            for (i, cell) in state.prev.as_mut_slice().iter_mut().enumerate() {
                *cell = (i * 257) as u16;
            }
            let head = state.head.as_slice().to_vec();
            let prev = state.prev.as_slice().to_vec();
            let head_pointer = state.head.as_ptr();
            let prev_pointer = state.prev.as_ptr();
            slide_hash(state);
            assert_eq!(state.head.as_ptr(), head_pointer);
            assert_eq!(state.prev.as_ptr(), prev_pointer);
            assert_eq!(state.head.as_slice().len(), head.len());
            assert_eq!(state.prev.as_slice().len(), prev.len());
            for (after, before) in state.head.as_slice().iter().zip(head) {
                assert_eq!(*after, before.saturating_sub(width));
            }
            for (after, before) in state.prev.as_slice().iter().zip(prev) {
                assert_eq!(*after, before.saturating_sub(width));
            }
            assert_eq!(state.strstart, state.w_size + 17);
            assert_eq!(state.match_start, 19);
            assert_eq!(state.ins_h, u32::MAX);
            assert!(state.window.filled().iter().all(|byte| *byte == 0xa5));
            let _ = crate::deflate::end(&mut stream);
        }
    }

    #[test]
    #[should_panic]
    fn hash_slide_rejects_zero_chunk() {
        generic_slide_hash_chain::<0>(&mut [], 0);
    }

    #[test]
    #[cfg(not(debug_assertions))]
    fn hash_slide_preserves_incomplete_release_chunk() {
        let mut table = [7u16; 65];
        generic_slide_hash_chain::<32>(&mut table, 3);
        assert_eq!(&table[..64], &[4u16; 64]);
        assert_eq!(table[64], 7);
    }

    #[test]
    fn hash_slide_preserves_chunk_boundaries_and_saturates() {
        fn check<const N: usize>(len: usize, wsize: u16) {
            let mut storage: Vec<u16> = (0..len + 2).map(|i| (i * 131) as u16).collect();
            let original = storage.clone();
            generic_slide_hash_chain::<N>(&mut storage[1..len + 1], wsize);
            assert_eq!(storage[0], original[0]);
            assert_eq!(storage[len + 1], original[len + 1]);
            for i in 1..len + 1 {
                assert_eq!(
                    i32::from(storage[i]),
                    (i32::from(original[i]) - i32::from(wsize)).max(0)
                );
            }
        }

        for wsize in [0, 1, 255, 256, 512, 32768, u16::MAX] {
            for len in [0, 64, 512, 65536] {
                check::<32>(len, wsize);
                check::<64>(len, wsize);
            }
            check::<32>(32, wsize);
        }
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_slide_hash_avx2() {
        if crate::cpu_features::is_enabled_avx2_and_bmi2() {
            let mut input = INPUT;

            unsafe { avx2::slide_hash_chain(&mut input, WSIZE) };

            assert_eq!(input, OUTPUT);
        }
    }

    #[test]
    #[cfg(target_arch = "aarch64")]
    fn test_slide_hash_neon() {
        if crate::cpu_features::is_enabled_neon() {
            let mut input = INPUT;

            unsafe { neon::slide_hash_chain(&mut input, WSIZE) };

            assert_eq!(input, OUTPUT);
        }
    }

    // FIXME: Remove lsx feature guard once MSRV is 1.89.0 or higher
    #[test]
    #[cfg(all(target_arch = "loongarch64", feature = "lsx"))]
    fn test_slide_hash_lsx() {
        if crate::cpu_features::is_enabled_lsx() {
            let mut input = INPUT;

            unsafe { lsx::slide_hash_chain(&mut input, WSIZE) };

            assert_eq!(input, OUTPUT);
        }
    }

    #[test]
    #[cfg(target_arch = "wasm32")]
    fn test_slide_hash_wasm() {
        if crate::cpu_features::is_enabled_simd128() {
            let mut input = INPUT;

            unsafe { wasm::slide_hash_chain(&mut input, WSIZE) };

            assert_eq!(input, OUTPUT);
        }
    }

    quickcheck::quickcheck! {
        fn slide_is_rust_slide(v: Vec<u16>, wsize: u16) -> bool {
            // pad to a multiple of 64 (the biggest chunk size currently in use)
            let difference = v.len().next_multiple_of(64) - v.len();
            let mut v = v;
            v.extend(core::iter::repeat(u16::MAX).take(difference));


            let mut a = v.clone();
            let mut b = v;

            rust::slide_hash_chain(&mut a, wsize);
            slide_hash_chain(&mut b, wsize);

            a == b
        }
    }
}
