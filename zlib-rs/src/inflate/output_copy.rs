#![forbid(unsafe_code)]

#[cfg(verus_keep_ghost)]
use crate::{literal_output_specs as output, output_copy_proofs, output_copy_specs as model};
use core::mem::MaybeUninit;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline(always)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires current <= old(buffer).len(), source.len() <= old(buffer).len() - current,
    ensures model::copy(old(buffer)@, final(buffer)@, current as nat, source@),
        final(buffer).len() == old(buffer).len(),
        final(buffer)@.take(current as int) == old(buffer)@.take(current as int),
        final(buffer)@.skip(current as int + source.len() as int)
            == old(buffer)@.skip(current as int + source.len() as int),
        output::prefix(final(buffer)@, current as nat + source.len() as nat)
            == output::prefix(old(buffer)@, current as nat) + output::prefix(source@, source.len() as nat),
        output::initialized(old(buffer)@, current as nat) && output::initialized(source@, source.len() as nat)
            ==> output::initialized(final(buffer)@, current as nat + source.len() as nat),
))]
pub(crate) fn copy_slice(
    buffer: &mut [MaybeUninit<u8>],
    current: usize,
    source: &[MaybeUninit<u8>],
) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before = buffer@;
    }
    buffer[current..][..source.len()].copy_from_slice(source);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(buffer@ =~= before.take(current as int) + source@
            + before.skip(current as int + source.len() as int));
        vstd::seq_lib::lemma_concat_associative(
            before.take(current as int), source@, before.skip(current as int + source.len() as int));
        output_copy_proofs::storage_frame(before, buffer@, current as nat, source@);
        output_copy_proofs::output_bytes(before, buffer@, current as nat, source@);
    }
}
