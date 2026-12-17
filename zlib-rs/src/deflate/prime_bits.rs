#[cfg(verus_keep_ghost)]
use crate::{bit_proofs, bit_specs, encoder_prime_proofs, reader_state_proofs};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires *old(count) < 64, bits <= 32, *old(count) as int + bits as int <= 64,
        bit_specs::cached_suffix(*old(word), *old(count), Seq::<bool>::empty()),
    ensures *final(count) as int == *old(count) as int + bits as int,
        *final(word) == *old(word) | ((value & (((1u64 << bits) - 1) as u64)) << *old(count)),
        bit_specs::buffered_bits(*final(word), *final(count))
            == bit_specs::buffered_bits(*old(word), *old(count)) + bit_specs::buffered_bits(value, bits),
        bit_specs::cached_suffix(*final(word), *final(count), Seq::<bool>::empty()),
))]
pub(super) fn insert(word: &mut u64, count: &mut u8, value: u64, bits: u8) {
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(1u64 << bits > 0) by (bit_vector) requires bits <= 32;
        encoder_prime_proofs::masked_read(value, bits);
    }
    let masked = value & ((1u64 << bits) - 1);
    #[cfg(verus_keep_ghost)]
    proof! {
        let pending = bit_specs::buffered_bits(masked, bits);
        assert(pending.take(bits as int) == pending);
        assert(pending.skip(bits as int) =~= Seq::<bool>::empty());
        reader_state_proofs::clean_cache_retarget(*word, *count, pending);
        bit_proofs::cached_append(*word, *count, masked, bits, pending);
    }
    if *count == 0 {
        #[cfg(verus_keep_ghost)]
        proof! {
            reader_state_proofs::clean_cache_bound(*word, *count, 0);
            assert(*word == 0) by {
                assert(1u64 << 0u8 == 1u64) by (bit_vector);
            }
            assert((*word | (masked << *count)) == masked) by (bit_vector)
                requires *word == 0, *count == 0;
        }
        *word = masked;
    } else {
        *word |= masked << *count;
    }
    *count += bits;
}
