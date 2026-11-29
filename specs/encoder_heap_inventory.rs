use vstd::prelude::*;

verus! {

pub(crate) open spec fn nodes(original: Seq<u32>, first: nat, next: nat) -> Seq<u32> {
    original + Seq::new((next - first) as nat, |index: int| (first + index) as u32)
}

}
