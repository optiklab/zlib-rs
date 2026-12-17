#![forbid(unsafe_code)]

#[cfg(verus_keep_ghost)]
use crate::{
    literal_output_specs as output, match_copy_proofs, match_copy_specs as model,
    match_nonoverlap_proofs,
};
use core::mem::MaybeUninit;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline(always)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires start < current <= old(buffer).len(),
        length <= current - start, length <= old(buffer).len() - current,
    ensures model::copy(old(buffer)@, final(buffer)@, current as nat, (current - start) as nat, length as nat),
        final(buffer)@.take(current as int) == old(buffer)@.take(current as int),
        final(buffer)@.skip(current as int + length as int)
            == old(buffer)@.skip(current as int + length as int),
        output::prefix(final(buffer)@, current as nat + length as nat)
            == output::prefix(old(buffer)@, current as nat)
                + model::repeated(output::prefix(old(buffer)@, current as nat), (current - start) as nat, length as nat),
        output::initialized(old(buffer)@, current as nat) ==>
            output::initialized(final(buffer)@, current as nat + length as nat),
))]
pub(crate) fn copy_nonoverlapping(
    buffer: &mut [MaybeUninit<u8>],
    start: usize,
    current: usize,
    length: usize,
) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before = buffer@;
    }
    buffer.copy_within(start..start + length, current);
    #[cfg(verus_keep_ghost)]
    proof! {
        match_nonoverlap_proofs::from_memmove(before, buffer@, start as nat, current as nat, length as nat);
        match_copy_proofs::output_bytes(before, buffer@, current as nat, (current - start) as nat, length as nat);
        match_copy_proofs::storage_frame(before, buffer@, current as nat, (current - start) as nat, length as nat);
    }
}
