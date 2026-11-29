use crate::encoder_window::Window;
use crate::raw_input_copy_cases::selected;
use vstd::prelude::*;
use vstd::raw_slice::PointsToSlice;

verus! {

pub fn copy_to_window_and_settle(
    window: &mut Window<'_>,
    next: &mut *mut u8,
    available: &mut u32,
    total: &mut core::ffi::c_ulong,
    offset: usize,
    size: usize,
    Ghost(source_start): Ghost<nat>,
    Tracked(input): Tracked<&PointsToSlice<u8>>,
) -> (consumed: usize)
    requires
        old(window).valid(),
        offset + selected(*old(available), size) <= old(window).capacity_spec(),
        ({
            let count = selected(*old(available), size);
            count > 0 ==> (
                input.matches_range(*old(next), source_start, count as nat)
                && input.initialized(source_start, count as nat)
                && ((*old(next)).addr() + count <= old(window).pointer_spec().addr() + offset
                    || old(window).pointer_spec().addr() + offset + count <= (*old(next)).addr())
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
        final(window).valid(),
        final(window).pointer_spec() == old(window).pointer_spec(),
        final(window).capacity_spec() == old(window).capacity_spec(),
        final(window).owns_storage() == old(window).owns_storage(),
        final(window).released() == old(window).released(),
        old(window).storage_initialized() ==> final(window).storage_initialized(),
        forall|i: int| 0 <= i < old(window).capacity_spec() ==>
            #[trigger] final(window).contents()[i] ==
                if offset <= i < offset + consumed {
                    input@.contents[source_start + i - offset]
                } else { old(window).contents()[i] },
        consumed > 0 ==> final(window).values().subrange(offset as int, offset + consumed)
            == input.values(source_start, consumed as nat),
        forall|i: int| offset <= i < offset + consumed ==>
            #[trigger] final(window).contents()[i].is_init(),
        consumed == 0 ==> *final(next) == *old(next)
            && *final(total) == *old(total) && *final(window) == *old(window),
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
    unsafe {
        window.copy_and_initialize(
            offset..offset + len, *next as *const u8, Ghost(source_start), Tracked(input));
    }
    crate::window_read::advance(next, total, len);
    len
}

}
