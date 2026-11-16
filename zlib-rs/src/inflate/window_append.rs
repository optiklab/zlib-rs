#![forbid(unsafe_code)]

#[cfg(verus_keep_ghost)]
use crate::{
    payload_match_specs as planner, window_copy_proofs, window_copy_specs as copy,
    window_metadata_proofs,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires size <= old(buffer).len(),
        planner::window_valid(*old(have), *old(next), size),
    ensures final(buffer).len() == old(buffer).len(),
        planner::window_valid(*final(have), *final(next), size),
        *final(have) as nat == planner::smaller(size as nat, *old(have) as nat + input.len() as nat),
        *final(next) as int == if input.len() >= size { 0 }
            else { (*old(next) as int + input.len()) % (size as int) },
        final(buffer)@.skip(size as int) == old(buffer)@.skip(size as int),
        planner::window_history(final(buffer)@.take(size as int), *final(have), *final(next))
            == (planner::window_history(old(buffer)@.take(size as int), *old(have), *old(next)) + input@)
                .skip(*old(have) as int + input.len() as int - *final(have)),
))]
pub(crate) fn append(
    buffer: &mut [u8],
    have: &mut usize,
    next: &mut usize,
    size: usize,
    input: &[u8],
) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before = buffer@;
        let ghost old_have = *have;
        let ghost old_next = *next;
    }
    if input.len() >= size {
        let pos = input.len() - size;
        let window_slice = &input[pos..];
        super::window_copy::copy_bytes(buffer, 0, window_slice);
        super::window_metadata::replace(have, next, size);
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(planner::window_history(buffer@.take(size as int), *have, *next)
                == (planner::window_history(before.take(size as int), old_have, old_next) + input@)
                    .skip(old_have as int + input.len() as int - *have)) by {
                window_copy_proofs::full_history(before, buffer@, old_have, old_next, size, input@);
            }
            assert(buffer@.skip(size as int) =~= before.skip(size as int));
        }
    } else {
        let first = super::window_metadata::split_count(size, *next, input.len());
        let (end_part, start_part) = input.split_at(first);
        super::window_copy::copy_bytes(buffer, *next, end_part);
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost middle = buffer@;
        }
        if !start_part.is_empty() {
            super::window_copy::copy_bytes(buffer, 0, start_part);
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            if start_part.len() == 0 {
                assert(copy::copy(middle, buffer@, 0, start_part@)) by {
                    reveal(copy::copy);
                    assert(middle =~= middle.take(0) + start_part@ + middle.skip(0));
                    vstd::seq_lib::lemma_concat_associative(
                        middle.take(0), start_part@, middle.skip(0));
                }
            }
            window_metadata_proofs::split_entry(old_have, old_next, size, input.len(), first);
        }
        super::window_metadata::finish(have, next, size, first, start_part.len());
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(planner::window_history(buffer@.take(size as int), *have, *next)
                == (planner::window_history(before.take(size as int), old_have, old_next) + input@)
                    .skip(old_have as int + input.len() as int - *have)) by {
                window_copy_proofs::partial_history(
                    before, middle, buffer@, old_have, old_next, size, input@, first, *have, *next,
                );
            }
            assert(middle.skip(size as int) =~= before.skip(size as int));
            assert(buffer@.skip(size as int) =~= middle.skip(size as int));
        }
    }
}

#[cfg(test)]
mod test {
    use super::append;

    #[test]
    fn appends_preserve_chronological_history_and_padding() {
        for size in [0, 1, 4, 8] {
            let mut buffer = [0xa5; 16];
            let mut have = 0;
            let mut next = 0;
            let mut history = Vec::new();
            for input in [
                &[][..],
                &[1, 2][..],
                &[3][..],
                &[4][..],
                &[][..],
                &[5, 6, 7][..],
                &[8, 9][..],
                &[10, 11, 12, 13, 14][..],
            ] {
                let old_next = next;
                append(&mut buffer, &mut have, &mut next, size, input);
                history.extend_from_slice(input);
                let retained = &history[history.len().saturating_sub(size)..];
                assert_eq!(have, retained.len());
                assert_eq!(
                    next,
                    if input.len() >= size {
                        0
                    } else {
                        (old_next + input.len()) % size
                    }
                );
                let actual: Vec<_> = (0..have)
                    .map(|i| buffer[(next + size - have + i) % size])
                    .collect();
                assert_eq!(actual, retained);
                assert!(buffer[size..].iter().all(|&byte| byte == 0xa5));
            }

            let mut buffer = [1, 2, 3, 4, 0xa5];
            let (mut have, mut next) = (4, 4);
            append(&mut buffer, &mut have, &mut next, 4, &[5]);
            assert_eq!((have, next), (4, 1));
            assert_eq!(buffer, [5, 2, 3, 4, 0xa5]);
        }
    }
}
