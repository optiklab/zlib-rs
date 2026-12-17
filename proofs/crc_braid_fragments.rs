use crate::crc_specs;
use vstd::prelude::*;

verus! {

pub proof fn empty_preserves_seed(start: u32)
    ensures crc_specs::checksum_update(start, Seq::<u8>::empty()) == start,
{
    assert(!(!start) == start) by (bit_vector);
}

}
