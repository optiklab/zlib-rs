#[cfg(verus_keep_ghost)]
use crate::{
    encoder_length_balance_proofs as lemmas, encoder_length_balance_specs as model,
    huffman_specs as huffman,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::length_balance;

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires 1 <= maximum <= 15, old(counts)@[0] == 0,
        forall|index: int| maximum < index < 16 ==> #[trigger] old(counts)@[index] == 0,
        model::count(old(counts)@, maximum as nat) <= 288,
        model::count(old(counts)@, maximum as nat) <= huffman::capacity(maximum as nat),
        model::weight(old(counts)@, (maximum - 1) as nat, maximum as nat) <= huffman::capacity(maximum as nat),
        *old(overflow) >= 0,
        *old(overflow) == 2 * (model::weight(old(counts)@, maximum as nat, maximum as nat)
            - huffman::capacity(maximum as nat)),
    ensures result == (*old(overflow) != 0), *final(overflow) == 0,
        model::count(final(counts)@, maximum as nat) == model::count(old(counts)@, maximum as nat),
        huffman::valid_prefix(final(counts)@, 15), huffman::slots(final(counts)@, 15) == 0,
        !result ==> final(counts)@ == old(counts)@,
        maximum == 15 && model::weight(old(counts)@, 14, 15) < huffman::capacity(15) ==>
            forall|index: int| 1 <= index <= 6 ==> #[trigger] final(counts)@[index] == old(counts)@[index],
        forall|index: int| 0 <= index < 16 && (index == 0 || index > maximum) ==>
            #[trigger] final(counts)@[index] == old(counts)@[index],
))]
pub(super) fn finish(counts: &mut [u16; 16], maximum: usize, overflow: &mut i32) -> bool {
    if *overflow == 0 {
        #[cfg(verus_keep_ghost)]
        proof! {
            lemmas::complete(counts@, maximum as nat, 15);
        }
        return false;
    }
    length_balance::balance(counts, maximum, overflow);
    true
}
