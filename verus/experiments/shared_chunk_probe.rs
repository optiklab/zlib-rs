use core::mem::MaybeUninit;
use vstd::prelude::*;
use vstd::raw_slice::PointsToSlice;

verus! {

fn load<const N: usize>(
    from: *const MaybeUninit<u8>,
    Ghost(start): Ghost<nat>,
    Tracked(permission): Tracked<&PointsToSlice<u8>>,
) -> [MaybeUninit<u8>; N]
    requires permission.matches_range(from as *mut u8, start, N as nat),
{
    unsafe { core::ptr::read_unaligned(from as *const [MaybeUninit<u8>; N]) }
}

}
