use vstd::prelude::*;
use vstd::raw_slice::PointsToSlice;

verus! {

// RFC mapping: DEFLATE (RFC 1951), section 3.2.4 (copying stored bytes).
// Internal copy bound: selects the smaller of available input and destination size, not an RFC API
// rule.
pub open spec fn selected(available: u32, size: usize) -> usize {
    if available as usize <= size { available as usize } else { size }
}

pub fn copy_and_settle_input(
    next: &mut *mut u8,
    available: &mut u32,
    total: &mut core::ffi::c_ulong,
    destination: *mut u8,
    size: usize,
    Ghost(source_start): Ghost<nat>,
    Ghost(destination_start): Ghost<nat>,
    Tracked(input): Tracked<&PointsToSlice<u8>>,
    Tracked(output): Tracked<&mut PointsToSlice<u8>>,
) -> (consumed: usize)
    requires
        ({
            let count = selected(*old(available), size);
            count > 0 ==> (
                input.matches_range(*old(next), source_start, count as nat)
                && input.initialized(source_start, count as nat)
                && old(output).matches_range(destination, destination_start, count as nat)
                && ((*old(next)).addr() + count <= destination.addr()
                    || destination.addr() + count <= (*old(next)).addr())
            )
        }),
    ensures
        consumed == selected(*old(available), size),
        consumed <= size,
        *final(available) + consumed == *old(available),
        (*final(next))@.provenance == (*old(next))@.provenance,
        (*final(next)).addr() ==
            ((*old(next)).addr() as int + consumed) % (usize::MAX as int + 1),
        *final(total) ==
            (*old(total) as int + consumed) % (core::ffi::c_ulong::MAX as int + 1),
        final(output).ptr() == old(output).ptr(),
        final(output).len() == old(output).len(),
        consumed > 0 ==> final(output).initialized(destination_start, consumed as nat),
        consumed > 0 ==> final(output).values(destination_start, consumed as nat)
            == input.values(source_start, consumed as nat),
        forall|i: int|
            0 <= i < old(output).len() ==>
                #[trigger] final(output)@.contents[i] ==
                    if destination_start <= i < destination_start + consumed {
                        input@.contents[source_start + i - destination_start]
                    } else {
                        old(output)@.contents[i]
                    },
        consumed == 0 ==> *final(next) == *old(next)
            && *final(total) == *old(total) && final(output)@ == old(output)@,
        *old(available) > 0 && size > 0 ==> *final(available) < *old(available),
{
    let len = crate::window_read::take(available, size);
    if len == 0 {
        proof {
            vstd::arithmetic::div_mod::lemma_small_mod(
                (*next).addr() as nat, usize::MAX as nat + 1);
            vstd::arithmetic::div_mod::lemma_small_mod(
                *total as nat, core::ffi::c_ulong::MAX as nat + 1);
        }
        return 0;
    }
    unsafe { crate::raw_input::copy(
        *next as *const u8,
        destination,
        len,
        Ghost(source_start),
        Ghost(destination_start),
        Tracked(input),
        Tracked(output),
    ) };
    crate::window_read::advance(next, total, len);
    assert(output.values(destination_start, len as nat) =~= input.values(source_start, len as nat));
    len
}

}
