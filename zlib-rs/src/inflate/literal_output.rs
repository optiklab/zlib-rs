#![forbid(unsafe_code)]

#[cfg(verus_keep_ghost)]
use crate::{literal_output_proofs, literal_output_specs as model};
use core::mem::MaybeUninit;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::maybe_uninit::MaybeUninitAdditionalSpecFns;

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires *old(filled) < old(buffer).len(),
    ensures model::write(old(buffer)@, *old(filled) as nat, byte, final(buffer)@, *final(filled) as nat),
        final(buffer)@.take(*old(filled) as int) == old(buffer)@.take(*old(filled) as int),
        final(buffer)@.skip(*final(filled) as int) == old(buffer)@.skip(*final(filled) as int),
        model::prefix(final(buffer)@, *final(filled) as nat)
            == model::prefix(old(buffer)@, *old(filled) as nat).push(byte),
        model::initialized(old(buffer)@, *old(filled) as nat) ==>
            model::initialized(final(buffer)@, *final(filled) as nat),
))]
pub(crate) fn push(buffer: &mut [MaybeUninit<u8>], filled: &mut usize, byte: u8) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before = buffer@;
        let ghost old_filled = *filled;
    }
    buffer[*filled] = MaybeUninit::new(byte);
    *filled += 1;
    #[cfg(verus_keep_ghost)]
    proof! {
        literal_output_proofs::append(before, old_filled as nat, byte, buffer@, *filled as nat);
        literal_output_proofs::storage_frame(before, old_filled as nat, byte, buffer@, *filled as nat);
    }
}
