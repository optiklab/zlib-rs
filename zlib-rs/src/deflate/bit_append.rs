#[cfg(verus_keep_ghost)]
use crate::{bit_append_proofs, bit_proofs, bit_specs, reader_state_proofs};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline(always)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires *old(count) <= total < 64,
        bit_specs::cached_suffix(*old(word), *old(count), Seq::<bool>::empty()),
        bit_specs::cached_suffix(value, (total - *old(count)) as u8, Seq::<bool>::empty()),
    ensures *final(count) == total,
        *final(word) == *old(word) | (value << *old(count)),
        bit_specs::buffered_bits(*final(word), *final(count))
            == bit_specs::buffered_bits(*old(word), *old(count))
                + bit_specs::buffered_bits(value, (total - *old(count)) as u8),
        bit_specs::cached_suffix(*final(word), *final(count), Seq::<bool>::empty()),
))]
pub(super) fn append(word: &mut u64, count: &mut u8, value: u64, total: u8) {
    #[cfg(verus_keep_ghost)]
    proof! {
        let added = (total - *count) as u8;
        let pending = bit_specs::buffered_bits(value, added);
        bit_append_proofs::clean_read(value, added);
        reader_state_proofs::clean_cache_retarget(*word, *count, pending);
        assert(pending.take(added as int) == pending);
        assert(pending.skip(added as int) =~= Seq::<bool>::empty());
        bit_proofs::cached_append(*word, *count, value, added, pending);
    }
    *word |= value << *count;
    *count = total;
}
