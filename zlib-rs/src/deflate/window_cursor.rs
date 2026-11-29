#[cfg(verus_keep_ghost)]
use crate::encoder_match_prefix_specs as model;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires count <= *old(lookahead), *old(start) + count <= usize::MAX,
    ensures *final(lookahead) == *old(lookahead) - count,
        *final(start) == *old(start) + count,
        *final(start) + *final(lookahead) == *old(start) + *old(lookahead),
        count > 0 ==> *final(lookahead) < *old(lookahead) && *final(start) > *old(start),
        forall|input: Seq<u8>, window: Seq<u8>, position: nat|
            #[trigger] model::window_input(input, window, *old(start) as nat, position, *old(lookahead) as nat) ==>
                model::window_input(input, window, *final(start) as nat, (position + count) as nat, *final(lookahead) as nat),
))]
pub(super) fn consume(lookahead: &mut usize, start: &mut usize, count: usize) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before_start = *start;
        let ghost before_lookahead = *lookahead;
    }
    *lookahead -= count;
    *start += count;
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|input: Seq<u8>, window: Seq<u8>, position: nat|
            #[trigger] model::window_input(input, window, before_start as nat, position, before_lookahead as nat) implies
                model::window_input(input, window, *start as nat, (position + count) as nat, *lookahead as nat) by {
            crate::encoder_match_prefix_proofs::window_consumed(
                input, window, before_start as nat, position, before_lookahead as nat, count as nat);
        }
    }
}
