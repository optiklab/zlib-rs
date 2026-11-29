use crate::{bit_specs, encoder_code_specs, huffman_specs, Value};
use vstd::prelude::*;

verus! {

pub(crate) open spec fn lengths(tree: Seq<Value>, used: nat) -> Seq<u16>
    recommends used <= tree.len(),
{
    Seq::new(used, |index: int| tree[index].b)
}

#[verifier::opaque]
pub(crate) open spec fn entry(before: Seq<Value>, used: nat, index: int, node: Value) -> bool
    recommends 0 <= index < used <= before.len(),
{
    if before[index].b != 0 {
        bit_specs::buffered_bits(node.a as u64, before[index].b as u8)
                    == encoder_code_specs::bits(
                        huffman_specs::canonical_code(lengths(before, used), index) as u16,
                        before[index].b)
                    && bit_specs::cached_suffix(
                        node.a as u64, before[index].b as u8, Seq::<bool>::empty())
    } else {
        node.a == before[index].a
    }
}

pub(crate) open spec fn assigned(
    before: Seq<Value>, after: Seq<Value>, used: nat, done: nat,
) -> bool
    recommends done <= used <= before.len(),
{
    before.len() == after.len()
        && (forall|index: int| 0 <= index < before.len() ==>
            #[trigger] after[index].b == before[index].b)
        && (forall|index: int| 0 <= index < done ==>
            #[trigger] entry(before, used, index, after[index]))
        && (forall|index: int| done <= index < before.len() ==>
            #[trigger] after[index].a == before[index].a)
}

}
