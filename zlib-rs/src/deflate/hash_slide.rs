#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline(always)]
#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires N > 0, old(table).len() % N == 0,
    ensures final(table).len() == old(table).len(),
        forall|i: int| 0 <= i < old(table).len() ==>
            #[trigger] final(table)@[i] as int == if old(table)@[i] >= wsize {
                old(table)@[i] as int - wsize
            } else { 0 },
))]
pub(super) fn generic_slide_hash_chain<const N: usize>(table: &mut [u16], wsize: u16) {
    assert!(N > 0);
    debug_assert_eq!(table.len() % N, 0);

    let mut offset = 0;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant N > 0, table.len() == old(table).len(), table.len() % N == 0,
            offset <= table.len(), offset % N == 0,
            forall|i: int| 0 <= i < offset ==> #[trigger] table@[i] as int ==
                if old(table)@[i] >= wsize { old(table)@[i] as int - wsize } else { 0 },
            forall|i: int| offset <= i < table.len() ==> #[trigger] table@[i] == old(table)@[i],
        decreases table.len() - offset,
    ))]
    while table.len() - offset >= N {
        let end = offset + N;
        {
            let chunk = &mut table[offset..end];
            let mut i = 0;
            #[cfg_attr(verus_keep_ghost, verus_spec(
                invariant N > 0, chunk.len() == N, i <= N,
                    offset + N <= old(table).len(),
                    forall|j: int| 0 <= j < i ==> #[trigger] chunk@[j] as int ==
                        if old(table)@[offset + j] >= wsize {
                            old(table)@[offset + j] as int - wsize
                        } else { 0 },
                    forall|j: int| i <= j < N ==> #[trigger] chunk@[j] == old(table)@[offset + j],
                decreases N - i,
            ))]
            while i < N {
                chunk[i] = chunk[i].saturating_sub(wsize);
                i += 1;
            }
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            vstd::arithmetic::div_mod::lemma_mod_add_multiples_vanish(offset as int, N as int);
        }
        offset = end;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        vstd::arithmetic::div_mod::lemma_sub_mod_noop(table.len() as int, offset as int, N as int);
        vstd::arithmetic::div_mod::lemma_small_mod((table.len() - offset) as nat, N as nat);
        assert(offset == table.len());
    }
}
