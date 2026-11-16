#![forbid(unsafe_code)]

#[cfg(verus_keep_ghost)]
use crate::{literal_output_specs as output, match_copy_proofs, match_copy_specs as model};
use core::mem::MaybeUninit;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline(always)]
#[cfg_attr(verus_keep_ghost, verifier::loop_isolation(false))]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires 0 < distance <= current <= old(buffer).len(),
        length <= old(buffer).len() - current,
    ensures model::copy(old(buffer)@, final(buffer)@, current as nat, distance as nat, length as nat),
        final(buffer)@.take(current as int) == old(buffer)@.take(current as int),
        final(buffer)@.skip(current as int + length as int)
            == old(buffer)@.skip(current as int + length as int),
        output::prefix(final(buffer)@, current as nat + length as nat)
            == output::prefix(old(buffer)@, current as nat)
                + model::repeated(output::prefix(old(buffer)@, current as nat), distance as nat, length as nat),
        output::initialized(old(buffer)@, current as nat) ==>
            output::initialized(final(buffer)@, current as nat + length as nat),
))]
pub(crate) fn copy_forward(
    buffer: &mut [MaybeUninit<u8>],
    current: usize,
    distance: usize,
    length: usize,
) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before = buffer@;
    }
    let mut index = 0;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant index <= length,
            model::copy(before, buffer@, current as nat, distance as nat, index as nat),
        decreases length - index,
    ))]
    while index < length {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost previous = buffer@;
        }
        buffer[current + index] = buffer[current - distance + index];
        #[cfg(verus_keep_ghost)]
        proof! {
            match_copy_proofs::step(before, previous, buffer@, current as nat, distance as nat, index as nat);
        }
        index += 1;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        match_copy_proofs::output_bytes(before, buffer@, current as nat, distance as nat, length as nat);
        match_copy_proofs::storage_frame(before, buffer@, current as nat, distance as nat, length as nat);
    }
}
