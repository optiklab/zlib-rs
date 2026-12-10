use core::mem::MaybeUninit;
use vstd::prelude::*;

verus! {

// RFC 1951 section 3.2.3: an overlapping match repeats the last distance bytes.
// DEFLATE RFC 1951 section 3.2.3: Model overlapping match bytes by repeating the history suffix at the given distance.
pub open spec fn repeated(history: Seq<u8>, distance: nat, length: nat) -> Seq<u8>
    recommends 0 < distance <= history.len(),
{
    Seq::new(length, |i: int| history[history.len() - distance + i % (distance as int)])
}

// DEFLATE RFC 1951 section 3.2.3: Model an overlapping match copy within implementation output storage while preserving other cells.
pub(crate) open spec fn copy(
    before: Seq<MaybeUninit<u8>>, after: Seq<MaybeUninit<u8>>,
    current: nat, distance: nat, length: nat,
) -> bool {
    0 < distance <= current <= before.len() && current + length <= before.len()
        && after.len() == before.len()
        && forall|i: int| 0 <= i < after.len() ==> #[trigger] after[i] ==
            if current <= i < current + length {
                before[current - distance + (i - current) % (distance as int)]
            } else { before[i] }
}

}
