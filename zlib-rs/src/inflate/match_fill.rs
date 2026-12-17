#![forbid(unsafe_code)]

#[cfg(verus_keep_ghost)]
use crate::{literal_output_specs as output, match_copy_proofs, match_copy_specs as model};
use core::mem::MaybeUninit;
#[cfg(verus_keep_ghost)]
use vstd::arithmetic::div_mod::lemma_mod_bound;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline(always)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    ensures final(buffer).len() == old(buffer).len(),
        forall|i: int| 0 <= i < final(buffer).len() ==> #[trigger] final(buffer)@[i] == element,
))]
pub(crate) fn fill_region(buffer: &mut [MaybeUninit<u8>], element: MaybeUninit<u8>) {
    // The pinned verifier does not support slice::fill; keep this loop shared with Cargo.
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost length = buffer.len();
    }
    let mut index = 0;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant buffer.len() == length, index <= buffer.len(),
            forall|i: int| 0 <= i < index ==> #[trigger] buffer@[i] == element,
        decreases buffer.len() - index,
    ))]
    while index < buffer.len() {
        buffer[index] = element;
        index += 1;
    }
}

#[inline(always)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires 0 < *old(filled) <= old(buffer).len(),
        length <= old(buffer).len() - *old(filled),
    ensures *final(filled) as int == *old(filled) as int + length,
        *final(filled) <= final(buffer).len(),
        model::copy(old(buffer)@, final(buffer)@, *old(filled) as nat, 1, length as nat),
        final(buffer)@.take(*old(filled) as int) == old(buffer)@.take(*old(filled) as int),
        final(buffer)@.skip(*final(filled) as int) == old(buffer)@.skip(*final(filled) as int),
        output::prefix(final(buffer)@, *final(filled) as nat)
            == output::prefix(old(buffer)@, *old(filled) as nat)
                + model::repeated(output::prefix(old(buffer)@, *old(filled) as nat), 1, length as nat),
        output::initialized(old(buffer)@, *old(filled) as nat)
            ==> output::initialized(final(buffer)@, *final(filled) as nat),
))]
pub(crate) fn append(buffer: &mut [MaybeUninit<u8>], filled: &mut usize, length: usize) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before = buffer@;
    }
    let current = *filled;
    *filled += length;
    let element = buffer[current - 1];
    fill_region(&mut buffer[current..][..length], element);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|i: int| 0 <= i < buffer.len() implies #[trigger] buffer@[i] ==
            if current <= i < current as int + length {
                before[current as int - 1 + (i - current) % 1]
            } else { before[i] } by {
            if current <= i < current as int + length {
                lemma_mod_bound(i - current, 1);
                assert(buffer@[i] == before[current as int - 1]);
            }
        }
        match_copy_proofs::output_bytes(before, buffer@, current as nat, 1, length as nat);
        match_copy_proofs::storage_frame(before, buffer@, current as nat, 1, length as nat);
    }
}
