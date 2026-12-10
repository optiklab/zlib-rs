use crate::contracts::*;
use vstd::{prelude::*, raw_ptr::*};

verus! {

pub tracked struct GlobalRelease {
    dealloc: Dealloc,
    owner: AllocatorId,
}

impl ReleaseAuthority for GlobalRelease {
    // RFC mapping: zlib (RFC 1950), DEFLATE (RFC 1951), gzip (RFC 1952): no corresponding
    // allocator-callback requirement.
    // Internal allocator fixture: release authority matches the original base, owner, size,
    // alignment, and pointer provenance.
    closed spec fn permits(&self, owner: AllocatorId, ptr: *mut u8, base: *mut u8, size: usize) -> bool {
        self.owner == owner
            && base == ptr
            && base@.provenance == ptr@.provenance
            && self.dealloc.addr() == ptr.addr()
            && self.dealloc.provenance() == ptr@.provenance
            && self.dealloc.size() == size
            && self.dealloc.align() == 1
    }
}

fn global_allocate(size: usize) -> (result: Option<Block<GlobalRelease>>)
    requires 0 < size <= isize::MAX,
    ensures result.is_some() ==> result.unwrap().valid((0, 0), size),
{
    proof { reveal(vstd::arithmetic::power2::is_pow2); }
    let (ptr, raw, dealloc) = allocate(size, 1);
    if ptr.addr() == 0 || ptr.addr() > usize::MAX - size {
        deallocate(ptr, size, 1, raw, dealloc);
        None
    } else {
        let tracked ticket = GlobalRelease { dealloc: dealloc.get(), owner: (0, 0) };
        Some(Block { ptr, base: ptr, size, raw, release: Tracked(ticket) })
    }
}

fn global_free(block: Block<GlobalRelease>)
    requires block.valid((0, 0), block.size),
{
    deallocate(block.base, block.size, 1, block.raw, Tracked(block.release.get().dealloc));
}

fn fail_allocate(size: usize) -> (result: Option<Block<GlobalRelease>>)
    ensures result.is_none(),
{
    None
}

proof fn u64_fits_alignment()
    requires vstd::layout::align_of::<u64>() > 0,
        vstd::layout::size_of::<u64>() % vstd::layout::align_of::<u64>() == 0,
    ensures 64nat % vstd::layout::align_of::<u64>() == 0,
{
    broadcast use vstd::layout::group_layout_axioms;
    let align = vstd::layout::align_of::<u64>() as int;
    vstd::arithmetic::div_mod::lemma_fundamental_div_mod(8, align);
    assert(64 == align * (8 * (8int / align))) by(nonlinear_arith)
        requires 8 == align * (8int / align);
    vstd::arithmetic::div_mod::lemma_mod_multiples_basic(8 * (8int / align), align);
}

pub fn global_roundtrip(value: u64) -> (result: u64)
    ensures result == value,
{
    vstd::layout::layout_for_type_is_valid::<u64>();
    proof { u64_fits_alignment(); }
    let layout = crate::allocation_layout::for_state_size(core::mem::size_of::<u64>());
    let (result, completed) = partition_roundtrip(
        global_allocate, global_free, Ghost((0, 0)), &layout, value);
    result
}

pub fn failed_roundtrip(value: u64) -> (result: u64)
    ensures result == value,
{
    vstd::layout::layout_for_type_is_valid::<u64>();
    proof { u64_fits_alignment(); }
    let layout = crate::allocation_layout::for_state_size(core::mem::size_of::<u64>());
    let (result, completed) = partition_roundtrip(
        fail_allocate, global_free, Ghost((0, 0)), &layout, value);
    assert!(!completed);
    result
}

pub(crate) fn successful_roundtrip(
    block: Block<GlobalRelease>, layout: &crate::allocation_layout::InflateAllocOffsets, value: u64,
) -> (result: u64)
    requires block.valid((0, 0), layout.total_size),
        layout.state_pos == 0,
        vstd::layout::size_of::<u64>() <= layout.window_pos,
        layout.window_pos % 64 == 0,
        63 + layout.window_pos + 32832 <= layout.total_size <= isize::MAX,
        64nat % vstd::layout::align_of::<u64>() == 0,
    ensures result == value,
{
    let supply = |size: usize| -> (result: Option<Block<GlobalRelease>>)
        requires size == block.size,
        ensures result.is_some(), result.unwrap().valid((0, 0), size),
    {
        Some(block)
    };
    let (result, completed) = partition_roundtrip(
        supply, global_free, Ghost((0, 0)), layout, value);
    assert!(completed);
    result
}

tracked struct PrefixRelease {
    original: *mut u8,
    prefix: PointsToRaw,
    dealloc: Dealloc,
}

impl ReleaseAuthority for PrefixRelease {
    // RFC mapping: zlib (RFC 1950), DEFLATE (RFC 1951), gzip (RFC 1952): no corresponding
    // allocator-callback requirement.
    // Internal offset-allocation fixture: release authority includes the 64-byte prefix and the
    // original allocation base.
    closed spec fn permits(&self, owner: AllocatorId, ptr: *mut u8, base: *mut u8, size: usize) -> bool {
        owner == (1, 7)
            && base == self.original
            && base@.provenance == self.original@.provenance
            && self.original.addr() + 64 == ptr.addr()
            && self.original@.provenance == ptr@.provenance
            && self.prefix.is_range(self.original.addr() as int, 64)
            && self.prefix.provenance() == ptr@.provenance
            && self.dealloc.addr() == self.original.addr()
            && self.dealloc.size() == size + 64
            && self.dealloc.align() == 1
            && self.dealloc.provenance() == ptr@.provenance
            && size + 64 <= isize::MAX
    }
}

fn prefix_allocate(size: usize) -> (result: Option<Block<PrefixRelease>>)
    requires 0 < size <= isize::MAX - 64,
    ensures result.is_some() ==> result.unwrap().valid((1, 7), size),
{
    proof { reveal(vstd::arithmetic::power2::is_pow2); }
    let total = size + 64;
    let (original, Tracked(raw), dealloc) = allocate(total, 1);
    if original.addr() == 0 || original.addr() > usize::MAX - total {
        deallocate(original, total, 1, Tracked(raw), dealloc);
        None
    } else {
        let ptr = original.wrapping_add(64);
        proof {
            broadcast use vstd::layout::group_layout_axioms, vstd::layout::align_of_u8;
            vstd::arithmetic::div_mod::lemma_small_mod(original.addr() as nat + 64, usize::MAX as nat + 1);
            assert(ptr.addr() == original.addr() + 64);
        }
        let tracked (prefix, payload) = raw.split(
            Set::range(original.addr() as int, original.addr() + 64));
        proof {
            assert(payload.dom() =~= Set::range(ptr.addr() as int, ptr.addr() + size));
        }
        let tracked ticket = PrefixRelease { original, prefix, dealloc: dealloc.get() };
        Some(Block { ptr, base: original, size, raw: Tracked(payload), release: Tracked(ticket) })
    }
}

fn prefix_free(block: Block<PrefixRelease>)
    requires block.valid((1, 7), block.size),
{
    let tracked ticket = block.release.get();
    let tracked raw = ticket.prefix.join(block.raw.get());
    proof {
        assert(raw.dom() =~= Set::range(ticket.original.addr() as int,
            ticket.original.addr() + block.size + 64));
    }
    deallocate(block.base, block.size + 64, 1, Tracked(raw), Tracked(ticket.dealloc));
}

pub fn prefix_roundtrip(value: u64) -> (result: u64)
    ensures result == value,
{
    vstd::layout::layout_for_type_is_valid::<u64>();
    proof { u64_fits_alignment(); }
    let layout = crate::allocation_layout::for_state_size(core::mem::size_of::<u64>());
    let (result, completed) = partition_roundtrip(
        prefix_allocate, prefix_free, Ghost((1, 7)), &layout, value);
    result
}

}

pub(crate) fn run_native() {
    for value in [0, 1, 37, u64::MAX] {
        assert_eq!(global_roundtrip(value), value);
        assert_eq!(failed_roundtrip(value), value);
        assert_eq!(prefix_roundtrip(value), value);
    }
}
