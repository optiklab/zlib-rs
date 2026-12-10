use crate::{allocation_layout::InflateAllocOffsets, allocation_partition::partition};
use vstd::{prelude::*, raw_ptr::*};

verus! {

// Logical allocator identity and opaque-context identity, not pointer addresses.
pub type AllocatorId = (int, int);

pub trait ReleaseAuthority {
    // RFC mapping: zlib (RFC 1950), DEFLATE (RFC 1951), gzip (RFC 1952): no corresponding
    // allocator-callback requirement.
    // Internal abstract release-authority predicate. It is an allocator contract, not a wire-format
    // specification.
    spec fn permits(&self, owner: AllocatorId, ptr: *mut u8, base: *mut u8, size: usize) -> bool;
}

pub struct Block<R: ReleaseAuthority> {
    pub ptr: *mut u8,
    pub base: *mut u8,
    pub size: usize,
    pub raw: Tracked<PointsToRaw>,
    pub release: Tracked<R>,
}

impl<R: ReleaseAuthority> Block<R> {
    // RFC mapping: zlib (RFC 1950), DEFLATE (RFC 1951), gzip (RFC 1952): no corresponding
    // allocator-callback requirement.
    // Internal allocated-block invariant: address bounds, raw permission, and matching release
    // authority.
    pub open spec fn valid(&self, owner: AllocatorId, size: usize) -> bool {
        self.size == size
            && 0 < size <= isize::MAX
            && self.ptr.addr() != 0
            && self.ptr.addr() + size <= usize::MAX
            && self.raw@.is_range(self.ptr.addr() as int, size as int)
            && self.raw@.provenance() == self.ptr@.provenance
            && self.release@.permits(owner, self.ptr, self.base, size)
    }
}

// RFC mapping: zlib (RFC 1950), DEFLATE (RFC 1951), gzip (RFC 1952): no corresponding allocator-
// callback requirement.
// Internal callback contract: a successful allocation returns a block valid for the requested owner
// and size.
pub open spec fn allocation_contract<R: ReleaseAuthority, A: FnOnce(usize) -> Option<Block<R>>>(
    allocate: A, owner: AllocatorId, size: usize,
) -> bool {
    call_requires(allocate, (size,))
        && forall|output: Option<Block<R>>| #[trigger] call_ensures(allocate, (size,), output)
            ==> output.is_some() ==> output.unwrap().valid(owner, size)
}

// RFC mapping: zlib (RFC 1950), DEFLATE (RFC 1951), gzip (RFC 1952): no corresponding allocator-
// callback requirement.
// Internal callback contract: the release callback accepts every block valid for its owner.
pub open spec fn release_contract<R: ReleaseAuthority, F: FnOnce(Block<R>)>(
    free: F, owner: AllocatorId,
) -> bool {
    forall|block: Block<R>| block.valid(owner, block.size)
        ==> #[trigger] call_requires(free, (block,))
}

pub fn acquire<R: ReleaseAuthority, A: FnOnce(usize) -> Option<Block<R>>>(
    allocate: A, size: usize, owner: Ghost<AllocatorId>,
) -> (result: Option<Block<R>>)
    requires 0 < size <= isize::MAX, allocation_contract(allocate, owner@, size),
    ensures result.is_some() ==> result.unwrap().valid(owner@, size),
        call_ensures(allocate, (size,), result),
{
    allocate(size)
}

pub fn release<R: ReleaseAuthority, F: FnOnce(Block<R>)>(
    free: F, block: Block<R>, owner: Ghost<AllocatorId>,
)
    requires block.valid(owner@, block.size), release_contract(free, owner@),
{
    free(block);
}

pub(crate) fn partition_roundtrip<T, R: ReleaseAuthority, A: FnOnce(usize) -> Option<Block<R>>, F: FnOnce(Block<R>)>(
    allocate: A, free: F, owner: Ghost<AllocatorId>, layout: &InflateAllocOffsets, value: T,
) -> (result: (T, bool))
    requires allocation_contract(allocate, owner@, layout.total_size),
        release_contract(free, owner@),
        layout.state_pos == 0,
        vstd::layout::size_of::<T>() <= layout.window_pos,
        layout.window_pos % 64 == 0,
        63 + layout.window_pos + 32832 <= layout.total_size <= isize::MAX,
        64nat % vstd::layout::align_of::<T>() == 0,
    ensures result.0 == value,
        (forall|output: Option<Block<R>>| #[trigger] call_ensures(allocate, (layout.total_size,), output)
            ==> output.is_some()) ==> result.1,
        (forall|output: Option<Block<R>>| #[trigger] call_ensures(allocate, (layout.total_size,), output)
            ==> output.is_none()) ==> !result.1,
{
    let allocation = acquire(allocate, layout.total_size, owner);
    match allocation {
        None => (value, false),
        Some(block) => {
            let parts = unsafe { partition::<T>(block.ptr, layout, block.raw) };
            let tracked mut permission = parts.permission.get();
            ptr_mut_write(parts.state, Tracked(&mut permission.state), value);
            let value = ptr_mut_read(parts.state, Tracked(&mut permission.state));
            let tracked raw = permission.reclaim(block.ptr, block.size);
            let reclaimed = Block {
                ptr: block.ptr, base: block.base, size: block.size,
                raw: Tracked(raw), release: block.release,
            };
            release(free, reclaimed, owner);
            (value, true)
        },
    }
}

}
