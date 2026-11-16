#![forbid(unsafe_code)]

#[cfg(verus_keep_ghost)]
use crate::{literal_output_specs as output, output_copy_specs as model};
use core::mem::MaybeUninit;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline(always)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires *old(filled) <= old(buffer).len(),
        source.len() <= old(buffer).len() - *old(filled),
    ensures *final(filled) as int == *old(filled) as int + source.len(),
        *final(filled) <= final(buffer).len(),
        model::copy(old(buffer)@, final(buffer)@, *old(filled) as nat, source@),
        final(buffer).len() == old(buffer).len(),
        final(buffer)@.take(*old(filled) as int) == old(buffer)@.take(*old(filled) as int),
        final(buffer)@.skip(*final(filled) as int) == old(buffer)@.skip(*final(filled) as int),
        output::prefix(final(buffer)@, *final(filled) as nat)
            == output::prefix(old(buffer)@, *old(filled) as nat) + output::prefix(source@, source.len() as nat),
        output::initialized(old(buffer)@, *old(filled) as nat) && output::initialized(source@, source.len() as nat)
            ==> output::initialized(final(buffer)@, *final(filled) as nat),
))]
pub(crate) fn append(
    buffer: &mut [MaybeUninit<u8>],
    filled: &mut usize,
    source: &[MaybeUninit<u8>],
) {
    let current = *filled;
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before = buffer@;
    }
    super::output_copy::copy_slice(buffer, current, source);
    *filled += source.len();
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(buffer@ =~= before.take(current as int) + source@
            + before.skip(current as int + source.len() as int));
    }
}
