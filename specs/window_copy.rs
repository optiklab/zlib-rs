use vstd::prelude::*;

verus! {

// 5dbef501d08c31190bedf07dae5d3d3a29149831, Window::extend without checksumming.
// The region copy preserves every byte outside the selected destination.
pub(crate) open spec fn copy(before: Seq<u8>, after: Seq<u8>, start: nat, source: Seq<u8>) -> bool {
    start + source.len() <= before.len()
        && after == before.take(start as int) + source + before.skip((start + source.len()) as int)
}

}
