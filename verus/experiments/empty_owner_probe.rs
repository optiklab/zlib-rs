mod capability {
    use vstd::prelude::*;

    verus! {

#[cfg(not(feature = "permission"))]
fn empty_slice_pointer() -> (ptr: *mut u8)
    ensures
        ptr.addr() != 0,
{
    let buf: &mut [u8] = &mut [];
    buf.as_mut_ptr()
}

#[cfg(feature = "permission")]
proof fn empty_permission(ptr: *mut u8) -> (tracked result: vstd::raw_slice::PointsToSlice<u8>)
    requires
        ptr.addr() != 0,
    ensures
        result.matches_range(ptr, 0, 0),
        result.len() == 0,
{
    broadcast use vstd::layout::group_layout_axioms;
    broadcast use vstd::layout::align_of_u8;

    let tracked raw = vstd::raw_ptr::PointsToRaw::empty(ptr@.provenance);
    assert(Set::<int>::range(ptr.addr() as int, ptr.addr() as int) =~= Set::<int>::empty());
    vstd::raw_slice::from_raw(raw, ptr, 0)
}

} // verus!
}
