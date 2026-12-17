use super::allocation_layout::{align_size, DeflateAllocOffsets};
use super::hash_value::HASH_SIZE;
use core::mem::MaybeUninit;
#[cfg(not(verus_keep_ghost))]
use core::ptr::write as write_value;
#[cfg(not(verus_keep_ghost))]
use core::slice::from_raw_parts_mut as slice_uninit_mut;
#[cfg(verus_keep_ghost)]
use vstd::raw_ptr::ptr_mut_write as write_value;
#[cfg(verus_keep_ghost)]
use vstd::{prelude::*, raw_ptr::*, raw_slice::*};

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(super) struct Partition<T> {
    pub(super) state: *mut T,
    pub(super) window: *mut u8,
    pub(super) prev: *mut u16,
    pub(super) head: *mut [u16; HASH_SIZE],
    pub(super) pending: *mut u8,
    pub(super) symbols: *mut u8,
    #[cfg(verus_keep_ghost)]
    pub(super) permission: Tracked<PartitionPermission<T>>,
}

#[cfg(verus_keep_ghost)]
verus! {
pub(super) tracked struct PartitionPermission<T> {
    pub(super) state: PointsTo<T>,
    pub(super) window: PointsToSlice<u8>,
    pub(super) prev: PointsToSlice<u16>,
    pub(super) head: PointsToSlice<u16>,
    pub(super) pending: PointsToSlice<u8>,
    pub(super) symbols: PointsToSlice<u8>,
    pub(super) padding: PointsToRaw,
}

impl<T> PartitionPermission<T> {
    // RFC mapping: DEFLATE (RFC 1951), section 3.2 (block processing). No RFC allocation-layout
    // requirement.
    // Internal ownership invariant: state, buffers, and padding cover exactly one allocation with
    // common pointer provenance.
    pub(super) open spec fn covers(&self, allocation: *mut u8, size: usize) -> bool {
        self.state.ptr()@.provenance == allocation@.provenance
            && self.window.ptr()@.provenance == allocation@.provenance
            && self.prev.ptr()@.provenance == allocation@.provenance
            && self.head.ptr()@.provenance == allocation@.provenance
            && self.pending.ptr()@.provenance == allocation@.provenance
            && self.symbols.ptr()@.provenance == allocation@.provenance
            && self.padding.provenance() == allocation@.provenance
            && self.padding.dom()
                + Set::range(self.state.ptr().addr() as int,
                    self.state.ptr().addr() + vstd::layout::size_of::<T>())
                + Set::range(self.window.ptr().addr() as int,
                    self.window.ptr().addr() + self.window.len())
                + Set::range(self.prev.ptr().addr() as int,
                    self.prev.ptr().addr() + 2 * self.prev.len())
                + Set::range(self.head.ptr().addr() as int,
                    self.head.ptr().addr() + 2 * self.head.len())
                + Set::range(self.pending.ptr().addr() as int,
                    self.pending.ptr().addr() + self.pending.len())
                + Set::range(self.symbols.ptr().addr() as int,
                    self.symbols.ptr().addr() + self.symbols.len())
                == Set::range(allocation.addr() as int, allocation.addr() + size)
    }

    pub(super) proof fn reclaim(tracked self, allocation: *mut u8, size: usize)
        -> (tracked raw: PointsToRaw)
        requires self.covers(allocation, size), self.state.is_uninit(),
            self.window.well_formed(), self.prev.well_formed(), self.head.well_formed(),
            self.pending.well_formed(), self.symbols.well_formed(),
            forall|i: int| 0 <= i < self.window.len() ==>
                #[trigger] self.window@.contents[i].is_uninit(),
            forall|i: int| 0 <= i < self.prev.len() ==>
                #[trigger] self.prev@.contents[i].is_uninit(),
            forall|i: int| 0 <= i < self.head.len() ==>
                #[trigger] self.head@.contents[i].is_uninit(),
            forall|i: int| 0 <= i < self.pending.len() ==>
                #[trigger] self.pending@.contents[i].is_uninit(),
            forall|i: int| 0 <= i < self.symbols.len() ==>
                #[trigger] self.symbols@.contents[i].is_uninit(),
        ensures raw.is_range(allocation.addr() as int, size as int),
            raw.provenance() == allocation@.provenance,
    {
        broadcast use vstd::layout::group_layout_axioms;
        let tracked state = self.state.into_raw();
        let tracked window = self.window.into_raw();
        let tracked prev = self.prev.into_raw();
        let tracked head = self.head.into_raw();
        let tracked pending = self.pending.into_raw();
        let tracked symbols = self.symbols.into_raw();
        self.padding.join(state).join(window).join(prev).join(head).join(pending).join(symbols)
    }
}
}

/// # Safety
///
/// The allocation must exclusively own the complete layout byte range. Its
/// ordered, disjoint regions must fit `T` and the specified buffer lengths,
/// with 64-byte alignment and space for every leading alignment gap.
#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires allocation.addr() != 0, allocation.addr() + layout.total_size <= usize::MAX,
        raw@.is_range(allocation.addr() as int, layout.total_size as int),
        raw@.provenance() == allocation@.provenance,
        1 <= w_size <= 32768, 128 <= lit_bufsize <= 32768,
        layout.state_pos == 0, vstd::layout::size_of::<T>() <= layout.window_pos,
        layout.window_pos + 2 * w_size <= layout.prev_pos,
        layout.prev_pos + 2 * w_size <= layout.head_pos,
        layout.head_pos + 2 * HASH_SIZE <= layout.pending_pos,
        layout.pending_pos + 4 * lit_bufsize <= layout.sym_buf_pos,
        layout.sym_buf_pos + 3 * lit_bufsize + 63 <= layout.total_size <= isize::MAX,
        layout.window_pos % 64 == 0, layout.prev_pos % 64 == 0,
        layout.head_pos % 64 == 0, layout.pending_pos % 64 == 0,
        layout.sym_buf_pos % 64 == 0, 64nat % vstd::layout::align_of::<T>() == 0,
    ensures result.state.addr() % 64 == 0,
        allocation.addr() <= result.state.addr() < allocation.addr() as int + 64,
        result.window.addr() == result.state.addr() + layout.window_pos,
        result.prev.addr() == result.state.addr() + layout.prev_pos,
        result.head.addr() == result.state.addr() + layout.head_pos,
        result.pending.addr() == result.state.addr() + layout.pending_pos,
        result.symbols.addr() == result.state.addr() + layout.sym_buf_pos,
        result.permission@.state.ptr() == result.state, result.permission@.state.is_uninit(),
        result.permission@.window.matches_range(result.window, 0, (2 * w_size) as nat),
        result.permission@.window.len() == 2 * w_size,
        result.permission@.prev.matches_range(result.prev, 0, w_size as nat),
        result.permission@.prev.len() == w_size,
        result.permission@.head.matches_range(result.head as *mut u16, 0, HASH_SIZE as nat),
        result.permission@.head.len() == HASH_SIZE,
        result.permission@.pending.matches_range(result.pending, 0, (4 * lit_bufsize) as nat),
        result.permission@.pending.len() == 4 * lit_bufsize,
        result.permission@.symbols.matches_range(result.symbols, 0, (3 * lit_bufsize) as nat),
        result.permission@.symbols.len() == 3 * lit_bufsize,
        result.permission@.window.well_formed(), result.permission@.prev.well_formed(),
        result.permission@.head.well_formed(), result.permission@.pending.well_formed(),
        result.permission@.symbols.well_formed(),
        forall|i: int| 0 <= i < 2 * w_size ==>
            #[trigger] result.permission@.window@.contents[i].is_uninit(),
        forall|i: int| 0 <= i < w_size ==>
            #[trigger] result.permission@.prev@.contents[i].is_uninit(),
        forall|i: int| 0 <= i < HASH_SIZE ==>
            #[trigger] result.permission@.head@.contents[i].is_uninit(),
        forall|i: int| 0 <= i < 4 * lit_bufsize ==>
            #[trigger] result.permission@.pending@.contents[i].is_uninit(),
        forall|i: int| 0 <= i < 3 * lit_bufsize ==>
            #[trigger] result.permission@.symbols@.contents[i].is_uninit(),
        result.permission@.covers(allocation, layout.total_size),
))]
pub(super) unsafe fn partition<T>(
    allocation: *mut u8,
    layout: &DeflateAllocOffsets,
    w_size: usize,
    lit_bufsize: usize,
    #[cfg(verus_keep_ghost)] raw: Tracked<PointsToRaw>,
) -> Partition<T> {
    let address = allocation as usize;
    let shift = align_size(address) - address;
    let state = allocation
        .wrapping_add(shift)
        .wrapping_add(layout.state_pos) as *mut T;
    let window = (state as *mut u8).wrapping_add(layout.window_pos);
    let prev = (state as *mut u8).wrapping_add(layout.prev_pos) as *mut u16;
    let head = (state as *mut u8).wrapping_add(layout.head_pos) as *mut [u16; HASH_SIZE];
    let pending = (state as *mut u8).wrapping_add(layout.pending_pos);
    let symbols = (state as *mut u8).wrapping_add(layout.sym_buf_pos);
    #[cfg(verus_keep_ghost)]
    vstd::layout::layout_for_type_is_valid::<T>();
    #[cfg(verus_keep_ghost)]
    vstd::layout::layout_for_type_is_valid::<u16>();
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
        vstd::arithmetic::div_mod::lemma_small_mod(
            state.addr() as nat + layout.prev_pos as nat, usize::MAX as nat + 1);
        vstd::arithmetic::div_mod::lemma_small_mod(
            state.addr() as nat + layout.head_pos as nat, usize::MAX as nat + 1);
        vstd::arithmetic::div_mod::lemma_small_mod(
            state.addr() as nat + layout.pending_pos as nat, usize::MAX as nat + 1);
        vstd::arithmetic::div_mod::lemma_small_mod(
            state.addr() as nat + layout.sym_buf_pos as nat, usize::MAX as nat + 1);
        let ghost state_range = Set::range(state.addr() as int,
            state.addr() + vstd::layout::size_of::<T>());
        let ghost window_range = Set::range(window.addr() as int, window.addr() + 2 * w_size);
        let ghost prev_range = Set::range(prev.addr() as int, prev.addr() + 2 * w_size);
        let ghost head_range = Set::range(head.addr() as int, head.addr() + 2 * HASH_SIZE);
        let ghost pending_range = Set::range(pending.addr() as int, pending.addr() + 4 * lit_bufsize);
        let ghost symbols_range = Set::range(symbols.addr() as int, symbols.addr() + 3 * lit_bufsize);
        assert(state_range.subset_of(raw@.dom())) by {
            assert forall|i: int| #[trigger] state_range.contains(i) implies raw@.dom().contains(i) by {}
        }
        let tracked (state_raw, rest) = raw.get().split(state_range);
        assert(window_range.subset_of(rest.dom())) by {
            assert forall|i: int| #[trigger] window_range.contains(i) implies rest.dom().contains(i) by {}
        }
        let tracked (window_raw, rest) = rest.split(window_range);
        assert(prev_range.subset_of(rest.dom())) by {
            assert forall|i: int| #[trigger] prev_range.contains(i) implies rest.dom().contains(i) by {}
        }
        let tracked (prev_raw, rest) = rest.split(prev_range);
        assert(head_range.subset_of(rest.dom())) by {
            assert forall|i: int| #[trigger] head_range.contains(i) implies rest.dom().contains(i) by {}
        }
        let tracked (head_raw, rest) = rest.split(head_range);
        assert(pending_range.subset_of(rest.dom())) by {
            assert forall|i: int| #[trigger] pending_range.contains(i) implies rest.dom().contains(i) by {}
        }
        let tracked (pending_raw, rest) = rest.split(pending_range);
        assert(symbols_range.subset_of(rest.dom())) by {
            assert forall|i: int| #[trigger] symbols_range.contains(i) implies rest.dom().contains(i) by {}
        }
        let tracked (symbols_raw, padding) = rest.split(symbols_range);
        let ghost align = vstd::layout::align_of::<T>() as int;
        vstd::arithmetic::div_mod::lemma_fundamental_div_mod(64, align);
        assert(64int / align > 0) by (nonlinear_arith)
            requires align > 0, 64int % align == 0, 64 == align * (64int / align);
        assert(state.addr() % 64 == 0);
        assert(align * (64int / align) == 64);
        vstd::arithmetic::div_mod::lemma_mod_mod(state.addr() as int, align, 64int / align);
        assert(state.addr() as int % align == 0);
        if vstd::layout::align_of::<u16>() > 2 {
            vstd::arithmetic::div_mod::lemma_small_mod(2, vstd::layout::align_of::<u16>());
        }
        assert(vstd::layout::align_of::<u16>() == 1 || vstd::layout::align_of::<u16>() == 2);
        let tracked state_permission = state_raw.into_typed::<T>(state.addr());
        let tracked window_permission = from_raw(window_raw, window, (2 * w_size) as usize);
        let tracked prev_permission = from_raw(prev_raw, prev, w_size);
        let tracked head_permission = from_raw(head_raw, head as *mut u16, HASH_SIZE);
        let tracked pending_permission = from_raw(pending_raw, pending, (4 * lit_bufsize) as usize);
        let tracked symbols_permission = from_raw(symbols_raw, symbols, (3 * lit_bufsize) as usize);
        assert(state_permission.ptr() == state);
        let tracked permission = PartitionPermission {
            state: state_permission, window: window_permission, prev: prev_permission,
            head: head_permission, pending: pending_permission, symbols: symbols_permission, padding,
        };
        assert(permission.covers(allocation, layout.total_size)) by {
            assert(permission.padding.dom() + state_range + window_range + prev_range
                + head_range + pending_range + symbols_range =~=
                Set::range(allocation.addr() as int, allocation.addr() + layout.total_size));
        }
    }
    #[cfg(not(verus_keep_ghost))]
    let _ = (w_size, lit_bufsize);
    Partition {
        state,
        window,
        prev,
        head,
        pending,
        symbols,
        #[cfg(verus_keep_ghost)]
        permission: verus_exec_expr!(Tracked(permission)),
    }
}

/// # Safety
///
/// `ptr` must exclusively own `len` aligned, writable cells for the call.
#[inline(always)]
#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires permission@.matches_range(ptr, 0, len as nat), permission@.len() == len,
    ensures mut_ref_future(permission@).ptr() == permission@.ptr(),
        mut_ref_future(permission@).len() == permission@.len(),
        mut_ref_future(permission@).initialized(0, len as nat),
        forall|i: int| 0 <= i < len ==>
            #[trigger] mut_ref_future(permission@).view().contents[i] == MemContents::Init(value),
))]
pub(super) unsafe fn initialize_region<T: Copy>(
    ptr: *mut T,
    len: usize,
    value: T,
    #[cfg(verus_keep_ghost)] permission: Tracked<&mut PointsToSlice<T>>,
) {
    let storage = unsafe {
        slice_uninit_mut(
            ptr as *mut MaybeUninit<T>,
            len,
            #[cfg(verus_keep_ghost)]
            verus_exec_expr!(Ghost(0)),
            #[cfg(verus_keep_ghost)]
            permission,
        )
    };
    let mut index = 0;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant storage.len() == len, index <= len,
            forall|i: int| 0 <= i < index ==>
                #[trigger] storage@[i].mem_contents() == MemContents::Init(value),
        decreases len - index,
    ))]
    while index < len {
        storage[index] = MaybeUninit::new(value);
        index += 1;
    }
}

/// # Safety
///
/// `slot` must exclusively own an aligned, writable slot for `T`.
#[inline(always)]
#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires permission@.ptr() == slot, permission@.is_uninit(),
    ensures mut_ref_future(permission@).ptr() == slot,
        mut_ref_future(permission@).opt_value() == MemContents::Init(value),
))]
pub(super) unsafe fn write_state<T>(
    slot: *mut T,
    value: T,
    #[cfg(verus_keep_ghost)] permission: Tracked<&mut PointsTo<T>>,
) {
    unsafe {
        write_value(
            slot,
            #[cfg(verus_keep_ghost)]
            permission,
            value,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::super::allocation_copy::copy_initialized_region;
    use super::*;

    #[test]
    fn initialized_copy_preserves_source_and_destination_guards() {
        for len in [0, 1, 257, 65536] {
            let source: Vec<u16> = (0..len + 2).map(|i| (i * 131 + 17) as u16).collect();
            let original = source.clone();
            let mut destination = vec![0xa55au16; len + 4];
            unsafe {
                copy_initialized_region(
                    source.as_ptr().add(1),
                    destination.as_mut_ptr().add(1),
                    len,
                );
            }
            assert_eq!(source, original);
            assert_eq!(&destination[1..len + 1], &source[1..len + 1]);
            assert_eq!(destination[0], 0xa55a);
            assert_eq!(&destination[len + 1..], &[0xa55a; 3]);
        }
        let source = [3u8, 7, 11, 19];
        let mut destination = [MaybeUninit::<u8>::uninit(); 4];
        unsafe {
            copy_initialized_region(
                source.as_ptr(),
                destination.as_mut_ptr().cast(),
                source.len(),
            );
            for (cell, expected) in destination.iter().zip(source) {
                assert_eq!(cell.assume_init(), expected);
            }
        }
    }
    use crate::deflate::allocation_layout::for_state_size;

    #[test]
    fn partition_preserves_all_regions_and_padding_canaries() {
        for (window_bits, lit_bufsize) in [(9, 128), (15, 16384)] {
            let w_size = 1 << window_bits;
            let layout = for_state_size(core::mem::size_of::<u64>(), window_bits, lit_bufsize);
            for leading in 1..=64 {
                let mut backing = vec![0xa5u8; layout.total_size + 128];
                let allocation = unsafe { backing.as_mut_ptr().add(leading) };
                let parts = unsafe { partition::<u64>(allocation, &layout, w_size, lit_bufsize) };
                let start = (allocation as usize).next_multiple_of(64);
                assert_eq!(parts.state as usize, start);
                assert_eq!(parts.window as usize, start + layout.window_pos);
                assert_eq!(parts.prev as usize, start + layout.prev_pos);
                assert_eq!(parts.head as usize, start + layout.head_pos);
                assert_eq!(parts.pending as usize, start + layout.pending_pos);
                assert_eq!(parts.symbols as usize, start + layout.sym_buf_pos);
                let base = start - backing.as_ptr() as usize;
                let mut expected = backing.clone();
                for (offset, length, byte) in [
                    (layout.state_pos, 8, 0xff),
                    (layout.window_pos, 2 * w_size, 0x11),
                    (layout.prev_pos, 2 * w_size, 0x22),
                    (layout.head_pos, 2 * HASH_SIZE, 0x33),
                    (layout.pending_pos, 4 * lit_bufsize, 0x44),
                    (layout.sym_buf_pos, 3 * lit_bufsize, 0x55),
                ] {
                    expected[base + offset..base + offset + length].fill(byte);
                }
                unsafe {
                    write_state(parts.state, u64::MAX);
                    initialize_region(parts.window, 2 * w_size, 0x11);
                    initialize_region(parts.prev, w_size, 0x2222);
                    initialize_region(parts.head as *mut u16, HASH_SIZE, 0x3333);
                    parts.pending.write_bytes(0x44, 4 * lit_bufsize);
                    parts.symbols.write_bytes(0x55, 3 * lit_bufsize);
                    assert_eq!(parts.state.read(), u64::MAX);
                }
                assert_eq!(backing, expected);
            }
        }
    }
}
