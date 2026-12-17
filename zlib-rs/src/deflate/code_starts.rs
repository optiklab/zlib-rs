#[cfg(verus_keep_ghost)]
use crate::{huffman_proofs, huffman_specs};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_verify)]
/// All Huffman codes must fit within the RFC 1951 maximum width.
pub(super) const MAX_BITS: usize = 15;

#[cfg_attr(verus_keep_ghost, verifier::loop_isolation(false))]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires counts.len() == 16, counts@[0] == 0,
        huffman_specs::valid_prefix(counts@, 15),
        huffman_specs::slots(counts@, 15) == 0,
    ensures result@[0] == 0,
        forall|level: int| 1 <= level <= 15 ==>
            result@[level] == huffman_specs::first_code(counts@, level as nat),
        forall|level: int| 1 <= level <= 15 ==>
            result@[level] as int + counts@[level] as int
                <= huffman_specs::capacity(level as nat),
        result@[15] as int + counts@[15] as int == 32768,
))]
pub(super) fn generate(counts: &[u16]) -> [u16; MAX_BITS + 1] {
    let mut next_code = [0u16; MAX_BITS + 1];
    let mut code = 0u16;
    let mut bits = 1;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant 1 <= bits <= 16,
            next_code@[0] == 0,
            code as nat == if bits == 1 { 0 }
                else { huffman_specs::first_code(counts@, (bits - 1) as nat) },
            forall|level: int| 1 <= level < bits ==>
                next_code@[level] == huffman_specs::first_code(counts@, level as nat),
        decreases 16 - bits,
    ))]
    while bits <= MAX_BITS {
        #[cfg(verus_keep_ghost)]
        proof! {
            if bits > 1 {
                huffman_proofs::code_space_partition(counts@, (bits - 1) as nat);
                huffman_proofs::u32_shift_capacity((bits - 1) as u32);
                assert((1u32 << ((bits - 1) as u32)) <= 16384) by (bit_vector)
                    requires 2 <= bits <= 15;
            }
            assert(code as int + counts@[bits as int - 1] as int <= 16384);
        }
        let sum = code + counts[bits - 1];
        code = sum << 1;
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(code as u32 == 2u32 * (sum as u32)) by (bit_vector)
                requires sum <= 16384, code == sum << 1;
            assert(code == huffman_specs::first_code(counts@, bits as nat));
        }
        next_code[bits] = code;
        bits += 1;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        huffman_proofs::code_space_partition(counts@, 15);
        huffman_proofs::u32_shift_capacity(15);
        assert(1u32 << 15u32 == 32768u32 && 1u16 << 15usize == 32768u16)
            by (bit_vector);
        assert(code as int + counts@[15] as int == 32768);
        assert forall|level: int| 1 <= level <= 15 implies
            next_code@[level] as int + counts@[level] as int
                <= huffman_specs::capacity(level as nat) by {
            huffman_proofs::code_space_partition(counts@, level as nat);
        }
    }
    assert!(
        code + counts[MAX_BITS] - 1 == (1 << MAX_BITS) - 1,
        "inconsistent bit counts"
    );
    next_code
}
