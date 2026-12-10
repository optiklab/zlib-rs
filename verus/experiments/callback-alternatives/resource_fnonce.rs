use vstd::{prelude::*, raw_ptr::*};

verus! {
struct Allocation {
    ptr: *mut u8,
    size: usize,
    raw: Tracked<PointsToRaw>,
    dealloc: Tracked<Dealloc>,
}

impl Allocation {
    // RFC mapping: zlib (RFC 1950), DEFLATE (RFC 1951), gzip (RFC 1952): no corresponding
    // allocator-callback requirement.
    // Internal experiment: matches raw memory and deallocation authority by address, size,
    // alignment, and pointer provenance.
    spec fn valid(&self, size: usize) -> bool {
        self.size == size
            && self.raw@.is_range(self.ptr.addr() as int, size as int)
            && self.raw@.provenance() == self.ptr@.provenance
            && self.dealloc@.addr() == self.ptr.addr()
            && self.dealloc@.size() == size
            && self.dealloc@.align() == 1
            && self.dealloc@.provenance() == self.ptr@.provenance
    }
}

fn factory(size: usize) -> (result: Allocation)
    requires 0 < size <= isize::MAX,
    ensures result.valid(size),
{
    proof {
        reveal(vstd::arithmetic::power2::is_pow2);
    }
    let (ptr, raw, dealloc) = allocate(size, 1);
    Allocation { ptr, size, raw, dealloc }
}

fn invoke<F: FnOnce(usize) -> Allocation>(f: F, size: usize) -> (result: Allocation)
    requires call_requires(f, (size,)),
        forall|output: Allocation| #[trigger] call_ensures(f, (size,), output)
            ==> output.valid(size),
    ensures result.valid(size),
{
    f(size)
}

pub fn run(size: usize)
    requires 0 < size <= isize::MAX,
{
    let allocation = invoke(factory, size);
    let tracked raw = allocation.raw.get();
    deallocate(allocation.ptr, allocation.size, 1, Tracked(raw), allocation.dealloc);
}
}
