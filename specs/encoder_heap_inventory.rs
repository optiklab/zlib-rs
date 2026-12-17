use vstd::prelude::*;

verus! {

// DEFLATE, RFC 1951 section 3.2.1: internal inventory appends newly created parent indices to the original nodes.
pub(crate) open spec fn nodes(original: Seq<u32>, first: nat, next: nat) -> Seq<u32> {
    original + Seq::new((next - first) as nat, |index: int| (first + index) as u32)
}

}
