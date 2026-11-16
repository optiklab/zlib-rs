use core::mem::MaybeUninit;
use vstd::prelude::*;

verus! {

// 5dbef501d08c31190bedf07dae5d3d3a29149831, Writer::extend and window fallback:
// copy exactly the supplied source; RFC history correspondence is a separate join.
pub(crate) open spec fn copy(
    before: Seq<MaybeUninit<u8>>, after: Seq<MaybeUninit<u8>>,
    current: nat, source: Seq<MaybeUninit<u8>>,
) -> bool {
    current + source.len() <= before.len()
        && after == before.take(current as int) + source + before.skip((current + source.len()) as int)
}

}
