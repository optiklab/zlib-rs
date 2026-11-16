#![forbid(unsafe_code)]

#[cfg(verus_keep_ghost)]
use crate::{window_copy_proofs, window_copy_specs as model};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline(always)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires start <= old(buffer).len(), source.len() <= old(buffer).len() - start,
    ensures model::copy(old(buffer)@, final(buffer)@, start as nat, source@),
        final(buffer).len() == old(buffer).len(),
        final(buffer)@.take(start as int) == old(buffer)@.take(start as int),
        final(buffer)@.subrange(start as int, start as int + source.len() as int) == source@,
        final(buffer)@.skip(start as int + source.len() as int)
            == old(buffer)@.skip(start as int + source.len() as int),
))]
pub(crate) fn copy_bytes(buffer: &mut [u8], start: usize, source: &[u8]) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before = buffer@;
    }

    buffer[start..][..source.len()].copy_from_slice(source);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(buffer@ =~= before.take(start as int) + source@
            + before.skip(start as int + source.len() as int));
        vstd::seq_lib::lemma_concat_associative(
            before.take(start as int), source@, before.skip(start as int + source.len() as int));
        window_copy_proofs::storage_frame(before, buffer@, start as nat, source@);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_and_split_copies_preserve_source_and_padding() {
        let source = [4, 5, 6, 7];
        let mut window = [0xa5; 8];
        copy_bytes(&mut window, 0, &source);
        assert_eq!(window, [4, 5, 6, 7, 0xa5, 0xa5, 0xa5, 0xa5]);
        copy_bytes(&mut window, 3, &[8]);
        copy_bytes(&mut window, 0, &[9]);
        copy_bytes(&mut window, 4, &[]);
        assert_eq!(window, [9, 5, 6, 8, 0xa5, 0xa5, 0xa5, 0xa5]);
        assert_eq!(source, [4, 5, 6, 7]);
        copy_bytes(&mut [], 0, &[]);
    }
}
