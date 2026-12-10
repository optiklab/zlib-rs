use super::allocation_layout::{alignment_offset, InflateAllocOffsets};
#[cfg(verus_keep_ghost)]
use vstd::{prelude::*, raw_ptr::*, raw_slice::*};

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(super) struct Partition<T> {
    pub(super) state: *mut T,
    pub(super) window: *mut u8,
    #[cfg(verus_keep_ghost)]
    pub(super) permission: Tracked<PartitionPermission<T>>,
}

#[cfg(verus_keep_ghost)]
verus! {
pub(super) tracked struct PartitionPermission<T> {
    pub(super) state: PointsTo<T>,
    pub(super) window: PointsToSlice<u8>,
    pub(super) padding: PointsToRaw,
}

impl<T> PartitionPermission<T> {
    // RFC mapping: DEFLATE (RFC 1951), section 3.2 (block processing). No RFC allocation-layout
    // requirement.
    // Internal ownership invariant: state, window, and padding cover exactly one allocation with
    // common pointer provenance.
    pub(super) open spec fn covers(&self, allocation: *mut u8, size: usize) -> bool {
        self.state.ptr()@.provenance == allocation@.provenance
            && self.window.ptr()@.provenance == allocation@.provenance
            && self.padding.provenance() == allocation@.provenance
            && self.padding.dom()
                + Set::range(self.state.ptr().addr() as int,
                    self.state.ptr().addr() + vstd::layout::size_of::<T>())
                + Set::range(self.window.ptr().addr() as int,
                    self.window.ptr().addr() + self.window.len())
                == Set::range(allocation.addr() as int, allocation.addr() + size)
    }

    pub(super) proof fn reclaim(tracked self, allocation: *mut u8, size: usize)
        -> (tracked raw: PointsToRaw)
        requires self.covers(allocation, size), self.state.is_uninit(),
            self.window.well_formed(),
            forall|i: int| 0 <= i < self.window.len() ==>
                #[trigger] self.window@.contents[i].is_uninit(),
        ensures raw.is_range(allocation.addr() as int, size as int),
            raw.provenance() == allocation@.provenance,
    {
        broadcast use vstd::layout::group_layout_axioms;
        let tracked state = self.state.into_raw();
        let tracked window = self.window.into_raw();
        self.padding.join(state).join(window)
    }
}
}

/// # Safety
///
/// `allocation` must exclusively own the live `layout.total_size` byte range.
/// The layout must reserve a correctly aligned `T` followed by the padded Window.
#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires allocation.addr() != 0,
        allocation.addr() + layout.total_size <= usize::MAX,
        raw@.is_range(allocation.addr() as int, layout.total_size as int),
        raw@.provenance() == allocation@.provenance,
        layout.state_pos == 0,
        vstd::layout::size_of::<T>() <= layout.window_pos,
        layout.window_pos % 64 == 0,
        63 + layout.window_pos + 32832 <= layout.total_size <= isize::MAX,
        64nat % vstd::layout::align_of::<T>() == 0,
    ensures result.state.addr() % 64 == 0,
        result.state.addr() == allocation.addr() + (64 - allocation.addr() % 64) % 64,
        result.window.addr() == result.state.addr() + layout.window_pos,
        result.permission@.state.ptr() == result.state,
        result.permission@.state.is_uninit(),
        result.permission@.window.matches_range(result.window, 0, 32832),
        result.permission@.window.len() == 32832,
        forall|i: int| 0 <= i < 32832 ==>
            #[trigger] result.permission@.window@.contents[i].is_uninit(),
        result.permission@.covers(allocation, layout.total_size),
))]
pub(super) unsafe fn partition<T>(
    allocation: *mut u8,
    layout: &InflateAllocOffsets,
    #[cfg(verus_keep_ghost)] raw: Tracked<PointsToRaw>,
) -> Partition<T> {
    let shift = alignment_offset(allocation as usize);
    let state = allocation
        .wrapping_add(shift)
        .wrapping_add(layout.state_pos) as *mut T;
    let window = (state as *mut u8).wrapping_add(layout.window_pos);
    #[cfg(verus_keep_ghost)]
    vstd::layout::layout_for_type_is_valid::<T>();
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        broadcast use vstd::layout::group_layout_axioms,
            vstd::layout::align_of_u8,
            vstd::raw_ptr::group_raw_ptr_axioms, vstd::set_lib::range_set_properties;
        vstd::arithmetic::div_mod::lemma_small_mod(
            allocation.addr() as nat + shift as nat, usize::MAX as nat + 1);
        assert(state.addr() == allocation.addr() + shift);
        vstd::arithmetic::div_mod::lemma_small_mod(
            state.addr() as nat + layout.window_pos as nat, usize::MAX as nat + 1);
        assert(window.addr() == state.addr() + layout.window_pos);
        let ghost state_range = Set::range(state.addr() as int,
            state.addr() + vstd::layout::size_of::<T>());
        let ghost window_range = Set::range(window.addr() as int, window.addr() + 32832);
        assert(state_range.subset_of(raw@.dom())) by {
            assert forall|i: int| #[trigger] state_range.contains(i) implies raw@.dom().contains(i) by {}
        }

        let tracked (state_raw, rest) = raw.get().split(state_range);
        assert(window_range.subset_of(rest.dom())) by {
            assert forall|i: int| #[trigger] window_range.contains(i) implies rest.dom().contains(i) by {}
        }
        let tracked (window_raw, padding) = rest.split(window_range);
        let ghost align = vstd::layout::align_of::<T>() as int;
        vstd::arithmetic::div_mod::lemma_fundamental_div_mod(64, align);
        assert(64int / align > 0) by(nonlinear_arith)
            requires align > 0, 64int % align == 0, 64 == align * (64int / align);
        vstd::arithmetic::div_mod::lemma_mod_mod(state.addr() as int, align, 64int / align);
        let tracked state_permission = state_raw.into_typed::<T>(state.addr());
        let tracked window_permission = from_raw(window_raw, window, 32832);
        assert(state_permission.ptr() == state);
        let tracked permission = PartitionPermission {
            state: state_permission, window: window_permission, padding,
        };
        assert(permission.covers(allocation, layout.total_size)) by {
            assert(permission.padding.dom() + state_range + window_range =~=
                Set::range(allocation.addr() as int, allocation.addr() + layout.total_size));
        }
    }
    Partition {
        state,
        window,
        #[cfg(verus_keep_ghost)]
        permission: verus_exec_expr!(Tracked(permission)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inflate::allocation_layout::{for_state_size, WINDOW_SIZE};

    #[test]
    fn partition_preserves_typed_slot_and_all_outside_canaries() {
        let layout = for_state_size(core::mem::size_of::<u64>());
        for leading in 1..=64 {
            let mut backing = vec![0xa5u8; layout.total_size + 128];
            let allocation = unsafe { backing.as_mut_ptr().add(leading) };
            let parts = unsafe { partition::<u64>(allocation, &layout) };
            let state_start = parts.state as usize - backing.as_ptr() as usize;
            let window_start = parts.window as usize - backing.as_ptr() as usize;
            assert_eq!(parts.state as usize % 64, 0);
            assert_eq!(window_start, state_start + layout.window_pos);
            unsafe {
                parts.state.write(u64::MAX);
                core::slice::from_raw_parts_mut(parts.window, WINDOW_SIZE).fill(0);
                assert_eq!(parts.state.read(), u64::MAX);
            }
            for (index, &byte) in backing.iter().enumerate() {
                let expected = if (state_start..state_start + 8).contains(&index) {
                    0xff
                } else if (window_start..window_start + WINDOW_SIZE).contains(&index) {
                    0
                } else {
                    0xa5
                };
                assert_eq!(byte, expected);
            }
        }
    }
}
