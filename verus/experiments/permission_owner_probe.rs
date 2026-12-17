#![feature(proc_macro_hygiene)]

#[path = "..\\..\\zlib-rs\\src\\weak_slice\\parts.rs"]
mod weak_slice;

mod ownership {
use crate::weak_slice::SlicePermission as Permission;
use vstd::prelude::*;
use vstd::raw_slice::{PointsToSlice, SliceData};

verus! {

struct Holder<'a> {
    permission: Tracked<Permission<'a>>,
}

impl<'a> Holder<'a> {
    // RFC mapping: zlib (RFC 1950), DEFLATE (RFC 1951), gzip (RFC 1952): no corresponding borrowing
    // requirement.
    // Internal probe: exposes the output-permission validity predicate, not a format property.
    spec fn valid(&self) -> bool { self.permission@.valid() }
    // RFC mapping: zlib (RFC 1950), DEFLATE (RFC 1951), gzip (RFC 1952): no corresponding borrowing
    // requirement.
    // Internal probe: exposes the current output slice permission state, not a format property.
    spec fn view(&self) -> SliceData<u8> { self.permission@.current()@ }
    #[verifier::prophetic]
    // RFC mapping: zlib (RFC 1950), DEFLATE (RFC 1951), gzip (RFC 1952): no corresponding borrowing
    // requirement.
    // Internal probe: exposes the slice permission state returned on release, not a format
    // property.
    spec fn released(&self) -> SliceData<u8> { self.permission@.released() }

    fn take(&mut self, ptr: *mut u8) -> (result: Self)
        requires old(self).valid(), ptr.addr() != 0,
        ensures result == *old(self), final(self).valid(),
            final(self).view().contents.len() == 0,
    {
        let tracked permission = crate::weak_slice::empty_permission(ptr);
        let mut result = Holder { permission: Tracked(Permission::Empty(permission)) };
        core::mem::swap(self, &mut result);
        result
    }

    fn restore(&mut self, holder: Self)
        requires old(self).valid(), old(self).view().contents.len() == 0, holder.valid(),
        ensures *final(self) == holder,
            old(self).released() == old(self).view(),
    {
        proof {
            self.permission@.release_frame();
        }
        *self = holder;
    }

    proof fn release_frame(&self)
        ensures has_resolved(*self) ==> self.released() == self.view(),
    {
        self.permission@.release_frame();
        assert(has_resolved(*self) ==> has_resolved(self.permission@));
    }
}

fn repeated_handoff<'a>(
    ptr: *mut u8, count: usize,
    Tracked(permission): Tracked<&'a mut PointsToSlice<u8>>,
)
    requires permission.well_formed(), ptr.addr() != 0,
    ensures final(permission)@ == old(permission)@,
{
    let ghost initial = permission@;
    let ghost released = mut_ref_future(permission)@;
    let ghost last;
    {
        let mut holder = Holder { permission: Tracked(Permission::Borrowed(permission)) };
        let mut i = 0;
        while i < count
            invariant i <= count, ptr.addr() != 0, holder.valid(), holder.view() == initial,
                holder.released() == released,
            decreases count - i,
        {
            let working = holder.take(ptr);
            holder.restore(working);
            i += 1;
        }
        proof {
            holder.release_frame();
            last = holder;
        }
    }
    assert(has_resolved(last));
    assert(released == initial);
}

}
}
