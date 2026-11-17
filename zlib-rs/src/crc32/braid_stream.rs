use super::{braid_block, word::W, word_stream::crc32_words_inner};

#[cfg(verus_keep_ghost)]
use super::word_stream::LITTLE_ENDIAN;
#[cfg(verus_keep_ghost)]
use crate::{crc_braid_stream_proofs, crc_proofs, crc_specs, crc_word_stream_specs};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verifier::loop_isolation(false))]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires N >= 1,
        forall|row: int, column: int| 0 <= row < W && 0 <= column < 256 ==>
            table@[row]@[column] == crc_specs::shift_bits(column as u32,
                (8 * (W as int * N as int - row)) as nat),
    ensures result == crc_specs::raw_update(start,
        crc_word_stream_specs::words_bytes(words@, W as nat, LITTLE_ENDIAN)),
))]
pub(super) fn update<const N: usize>(words: &[usize], start: u32, table: &[[u32; 256]; W]) -> u32 {
    if words.len() < N {
        let result = crc32_words_inner(words, start, &[]);
        #[cfg(verus_keep_ghost)]
        proof! {
            crc_proofs::bit_identities(crc_specs::raw_update(start,
                crc_word_stream_specs::words_bytes(words@, W as nat, LITTLE_ENDIAN)));
        }
        return result;
    }

    let mut crcs = [0u32; N];
    crcs[0] = start;
    let mut offset = 0;
    #[cfg(verus_keep_ghost)]
    proof! {
        crc_braid_stream_proofs::initial_lanes(crcs@, start, W as nat);
        assert(words@.take(0) == Seq::<usize>::empty());
        assert((8 * (W as int * N as int - W as int)) as nat
            == 8 * W as nat * ((N - 1) as nat)) by (nonlinear_arith)
            requires N >= 1;
    }
    // Leave at least one full block for the final lane merge.
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant offset <= words.len() - N,
            crc_word_stream_specs::lane_terms(crcs@, N as nat, W as nat, 0)
                == crc_specs::shift_bits(crc_specs::raw_update(start,
                    crc_word_stream_specs::words_bytes(words@.take(offset as int),
                        W as nat, LITTLE_ENDIAN)), 8 * W as nat * N as nat),
        decreases words.len() - offset,
    ))]
    while words.len() - offset - N >= N {
        #[cfg(verus_keep_ghost)]
        proof_decl! { let ghost previous = crcs@; }
        braid_block::update(&mut crcs, words, offset, table);
        #[cfg(verus_keep_ghost)]
        proof! {
            let prefix = words@.take(offset as int);
            let block = words@.subrange(offset as int, offset as int + N as int);
            assert(prefix + block =~= words@.take(offset as int + N as int));
            crc_braid_stream_proofs::block_progress(
                previous, crcs@, prefix, block, start, W as nat, LITTLE_ENDIAN);
        }
        offset += N;
    }
    #[cfg(verus_keep_ghost)]
    proof_decl! { let ghost lanes = crcs@; }
    let seed = crcs[0];
    crcs[0] = 0;
    let tail = &words[offset..];
    let result = crc32_words_inner(tail, seed, &crcs);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(crcs@ == lanes.update(0, 0));
        assert(tail@ == words@.skip(offset as int));
        assert(words@.take(offset as int) + tail@ =~= words@);
        crc_braid_stream_proofs::final_merge(
            lanes, words@.take(offset as int), tail@, start, W as nat, LITTLE_ENDIAN);
    }
    result
}
