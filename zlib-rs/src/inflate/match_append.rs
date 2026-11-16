#![forbid(unsafe_code)]

#[cfg(verus_keep_ghost)]
use crate::{
    literal_output_specs as output, match_copy_specs as model, payload_match_specs as planner,
};
use core::mem::MaybeUninit;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline(always)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires current <= capacity, length <= capacity - current, slack <= usize::MAX - capacity,
    ensures result as nat == planner::smaller(current as nat + length as nat + slack as nat, capacity as nat),
        current <= result <= capacity, length <= result - current,
))]
pub(crate) fn extent(current: usize, length: usize, capacity: usize, slack: usize) -> usize {
    core::cmp::min(current + length + slack, capacity)
}

#[inline(always)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires 0 < distance <= *old(filled) <= old(buffer).len(),
        length <= old(buffer).len() - *old(filled),
    ensures *final(filled) as int == *old(filled) as int + length,
        *final(filled) <= final(buffer).len(),
        model::copy(old(buffer)@, final(buffer)@, *old(filled) as nat, distance as nat, length as nat),
        final(buffer)@.take(*old(filled) as int) == old(buffer)@.take(*old(filled) as int),
        final(buffer)@.skip(*final(filled) as int) == old(buffer)@.skip(*final(filled) as int),
        output::prefix(final(buffer)@, *final(filled) as nat)
            == output::prefix(old(buffer)@, *old(filled) as nat)
                + model::repeated(output::prefix(old(buffer)@, *old(filled) as nat), distance as nat, length as nat),
        output::initialized(old(buffer)@, *old(filled) as nat)
            ==> output::initialized(final(buffer)@, *final(filled) as nat),
))]
pub(crate) fn copy_forward(
    buffer: &mut [MaybeUninit<u8>],
    filled: &mut usize,
    distance: usize,
    length: usize,
) {
    let current = *filled;
    *filled += length;
    super::match_copy::copy_forward(buffer, current, distance, length);
}
