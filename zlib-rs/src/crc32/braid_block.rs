use super::{
    braid_step,
    word::{mix_word, W},
    word_stream::native_to_little,
};

#[cfg(verus_keep_ghost)]
use super::word_stream::LITTLE_ENDIAN;
#[cfg(verus_keep_ghost)]
use crate::{
    crc_braid_block_proofs, crc_braid_specs, crc_proofs, crc_specs, crc_word_specs,
    crc_word_stream_specs,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline(always)]
#[cfg_attr(verus_keep_ghost, verifier::loop_isolation(false))]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires N >= 1, start <= words.len(), N <= words.len() - start,
        forall|row: int, column: int| 0 <= row < W && 0 <= column < 256 ==>
            table@[row]@[column] == crc_specs::shift_bits(column as u32,
                (8 * (W as int * N as int - row)) as nat),
    ensures forall|lane: int| 0 <= lane < N ==>
        #[trigger] final(crcs)@[lane] == crc_specs::shift_bits(
            crc_specs::raw_update(old(crcs)@[lane],
                crc_word_stream_specs::native_bytes(words@[start as int + lane], W as nat, LITTLE_ENDIAN)),
            (8 * (W as int * N as int - W as int)) as nat),
))]
pub(super) fn update<const N: usize>(
    crcs: &mut [u32; N],
    words: &[usize],
    start: usize,
    table: &[[u32; 256]; W],
) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost original = crcs@;
    }
    let mut buffer = [0usize; N];
    let mut lane = 0;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant lane <= N, crcs@ == original,
            forall|index: int| 0 <= index < lane ==>
                crc_specs::raw_update(0,
                    crc_word_specs::little_endian(#[trigger] buffer@[index] as u64, W as nat))
                    == crc_specs::raw_update(original[index],
                        crc_word_stream_specs::native_bytes(words@[start as int + index],
                            W as nat, LITTLE_ENDIAN)),
        decreases N - lane,
    ))]
    while lane < N {
        let word = native_to_little(words[start + lane]);
        buffer[lane] = mix_word(word, crcs[lane], 0);
        #[cfg(verus_keep_ghost)]
        proof! { crc_proofs::bit_identities(crcs[lane as int]); }
        lane += 1;
    }
    accumulate(crcs, &mut buffer, table);
}

#[inline(always)]
#[cfg_attr(verus_keep_ghost, verifier::loop_isolation(false))]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires N >= 1,
        forall|row: int, column: int| 0 <= row < W && 0 <= column < 256 ==>
            table@[row]@[column] == crc_specs::shift_bits(column as u32,
                (8 * (W as int * N as int - row)) as nat),
    ensures forall|lane: int| 0 <= lane < N ==>
        #[trigger] final(crcs)@[lane] == crc_specs::shift_bits(
            crc_specs::raw_update(0, crc_word_specs::little_endian(old(buffer)@[lane] as u64, W as nat)),
            (8 * (W as int * N as int - W as int)) as nat),
        forall|lane: int| 0 <= lane < N ==>
            #[trigger] final(buffer)@[lane] as u64
                == crc_braid_specs::residual(old(buffer)@[lane] as u64, W as nat),
))]
pub(super) fn accumulate<const N: usize>(
    crcs: &mut [u32; N],
    buffer: &mut [usize; N],
    table: &[[u32; 256]; W],
) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost original = buffer@;
    }
    let mut lane = 0;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant lane <= N,
            forall|index: int| 0 <= index < lane ==> #[trigger] crcs@[index] == 0,
        decreases N - lane,
    ))]
    while lane < N {
        crcs[lane] = 0;
        lane += 1;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(W as nat <= W as nat * N as nat) by (nonlinear_arith) requires N >= 1;
        crc_proofs::shift_zero((8 * (W as int * N as int)) as nat);
        assert forall|index: int| 0 <= index < N implies
            #[trigger] crc_braid_specs::residual(original[index] as u64, 0) == original[index] as u64
        by {
            crc_braid_block_proofs::residual_initial(original[index] as u64);
        }
        assert forall|index: int| 0 <= index < N implies
            #[trigger] crc_word_specs::little_endian(original[index] as u64, W as nat).take(0)
                == Seq::<u8>::empty() by {}
    }
    let mut row = 0;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant row <= W,
            forall|index: int| 0 <= index < N ==>
                #[trigger] buffer@[index] as u64
                    == crc_braid_specs::residual(original[index] as u64, row as nat),
            forall|index: int| 0 <= index < N ==>
                #[trigger] crcs@[index] == crc_specs::shift_bits(
                    crc_specs::raw_update(0,
                        crc_word_specs::little_endian(original[index] as u64, W as nat).take(row as int)),
                    (8 * (W as int * N as int - row as int)) as nat),
        decreases W - row,
    ))]
    while row < W {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost previous_crcs = crcs@;
            let ghost previous_buffer = buffer@;
        }
        braid_step::step(crcs, buffer, row, table);
        #[cfg(verus_keep_ghost)]
        proof! {
            assert forall|index: int|
                #![trigger crcs@[index]]
                #![trigger buffer@[index]]
                0 <= index < N implies
                    buffer@[index] as u64
                        == crc_braid_specs::residual(original[index] as u64, row as nat + 1)
                    && crcs@[index] == crc_specs::shift_bits(
                        crc_specs::raw_update(0,
                            crc_word_specs::little_endian(original[index] as u64, W as nat).take(row as int + 1)),
                        (8 * (W as int * N as int - row as int - 1)) as nat)
            by {
                crc_braid_block_proofs::lane_step(original[index], previous_crcs[index],
                    previous_buffer[index], crcs@[index], buffer@[index],
                    W as nat, W as nat * N as nat, row as nat);
            }
        }
        row += 1;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|index: int| 0 <= index < N implies
            #[trigger] crcs@[index] == crc_specs::shift_bits(
                crc_specs::raw_update(0, crc_word_specs::little_endian(original[index] as u64, W as nat)),
                (8 * (W as int * N as int - W as int)) as nat)
        by {
            let bytes = crc_word_specs::little_endian(original[index] as u64, W as nat);
            assert(bytes.take(W as int) == bytes);
        }
    }
}
