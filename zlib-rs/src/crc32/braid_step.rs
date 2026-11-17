use super::word::W;

#[cfg(verus_keep_ghost)]
use crate::crc_specs;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

// A workaround for https://github.com/trifectatechfoundation/zlib-rs/issues/407.
//
// We're seeing misoptimization with rust versions that use LLVM 20, earlier LLVMs are fine, and
// LLVM 21 similarly appears to do fine. The offending feature is `+avx512vl`,  the
// "Vector Length Extension", which extends some instructions operating on 512-bit operands with
// variants that support 256-bit or 128-bit operands.
//
// The avx512vl target feature only became stable in 1.89.0: before that, we can't detect it
// statically. Therefore we use avx2 as a proxy, it is implied by avx512vl.
#[cfg_attr(all(target_arch = "x86_64", target_feature = "avx2"), inline(never))]
#[cfg_attr(not(target_arch = "x86_64"), inline(always))]
#[cfg_attr(verus_keep_ghost, verifier::loop_isolation(false))]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires N >= 1, row < W,
        forall|column: int| 0 <= column < 256 ==>
            table@[row as int]@[column] == crc_specs::shift_bits(column as u32,
                (8 * (W as int * N as int - row as int)) as nat),
    ensures forall|lane: int| 0 <= lane < N ==>
        #[trigger] final(crcs)@[lane] == old(crcs)@[lane]
            ^ crc_specs::shift_bits((old(buffer)@[lane] & 0xff) as u32,
                (8 * (W as int * N as int - row as int)) as nat),
        forall|lane: int| 0 <= lane < N ==>
            #[trigger] final(buffer)@[lane] == old(buffer)@[lane] >> 8,
))]
pub(super) fn step<const N: usize>(
    crcs: &mut [u32; N],
    buffer: &mut [usize; N],
    row: usize,
    table: &[[u32; 256]; W],
) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before_crcs = crcs@;
        let ghost before_buffer = buffer@;
    }
    let mut lane = 0;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant lane <= N,
            forall|index: int| 0 <= index < N ==>
                #[trigger] crcs@[index] == if index < lane {
                    before_crcs[index]
                        ^ crc_specs::shift_bits((before_buffer[index] & 0xff) as u32,
                            (8 * (W as int * N as int - row as int)) as nat)
                } else { before_crcs[index] },
            forall|index: int| 0 <= index < N ==>
                #[trigger] buffer@[index] == if index < lane {
                    before_buffer[index] >> 8
                } else { before_buffer[index] },
        decreases N - lane,
    ))]
    while lane < N {
        let word = buffer[lane];
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(word & 0xff < 256 && word & 0xff == word as u8 as usize)
                by (bit_vector);
        }
        crcs[lane] ^= table[row][word & 0xff];
        buffer[lane] = word >> 8;
        lane += 1;
    }
}
