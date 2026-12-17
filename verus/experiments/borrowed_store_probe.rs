#![feature(proc_macro_hygiene)]
#![feature(cfg_eval)]

pub mod borrowed {
    use core::mem::MaybeUninit;
    #[cfg(not(verus_keep_ghost))]
    use core::slice::from_raw_parts_mut as slice_uninit_mut;
    use vstd::prelude::*;
    use vstd::raw_slice::*;
    use vstd::std_specs::maybe_uninit::MaybeUninitAdditionalSpecFns;

    #[cfg_attr(verus_keep_ghost, verus_verify)]
    #[cfg_attr(verus_keep_ghost, cfg_eval)]
    #[cfg_attr(verus_keep_ghost, verus_spec(
        requires count <= N,
            permission@.matches_range(out as *mut u8, start@, count as nat),
        ensures mut_ref_future(permission@).ptr() == permission@.ptr(),
            mut_ref_future(permission@).len() == permission@.len(),
            forall|i: int| 0 <= i < permission@.len() ==>
                #[trigger] mut_ref_future(permission@).view().contents[i] ==
                    if start@ <= i < start@ + count {
                        chunk@[i - start@].mem_contents()
                    } else { permission@.view().contents[i] },
    ))]
    pub unsafe fn store<const N: usize>(
        out: *mut MaybeUninit<u8>,
        chunk: [MaybeUninit<u8>; N],
        count: usize,
        #[cfg(verus_keep_ghost)] start: Ghost<nat>,
        #[cfg(verus_keep_ghost)] permission: Tracked<&mut PointsToSlice<u8>>,
    ) {
        let buffer = unsafe {
            slice_uninit_mut(
                out,
                count,
                #[cfg(verus_keep_ghost)]
                verus_exec_expr!(Ghost(start@)),
                #[cfg(verus_keep_ghost)]
                permission,
            )
        };
        buffer.copy_from_slice(&chunk[..count]);
    }

    verus! {
        pub fn caller<const N: usize>(
            ptr: *mut u8, chunk: [MaybeUninit<u8>; N], count: usize,
            Tracked(permission): Tracked<&mut PointsToSlice<u8>>,
        )
            requires count <= N, old(permission).matches_range(ptr, 0, N as nat),
        {
            let ghost before = permission@.contents;
            unsafe {
                store(ptr as *mut MaybeUninit<u8>, chunk, count, Ghost(0),
                    Tracked(&mut *permission));
            }
            assert forall|i: int| 0 <= i < N implies
                #[trigger] permission@.contents[i] ==
                    if i < count { chunk@[i].mem_contents() } else { before[i] } by {}
        }
    }
}
