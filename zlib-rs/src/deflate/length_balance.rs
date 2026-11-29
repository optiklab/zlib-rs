#[cfg(verus_keep_ghost)]
use crate::{
    encoder_length_balance_floor_proofs as floor, encoder_length_balance_proofs as lemmas,
    encoder_length_balance_specs as model, huffman_specs as huffman,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verifier::loop_isolation(false))]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires 1 <= maximum <= 15,
        model::count(old(counts)@, maximum as nat) <= 288,
        model::count(old(counts)@, maximum as nat) <= huffman::capacity(maximum as nat),
        model::weight(old(counts)@, (maximum - 1) as nat, maximum as nat) <= huffman::capacity(maximum as nat),
        *old(overflow) > 0,
        *old(overflow) == 2 * (model::weight(old(counts)@, maximum as nat, maximum as nat)
            - huffman::capacity(maximum as nat)),
    ensures *final(overflow) == *old(overflow) - 2, *final(overflow) >= 0,
        model::count(final(counts)@, maximum as nat) == model::count(old(counts)@, maximum as nat),
        model::weight(final(counts)@, maximum as nat, maximum as nat)
            == model::weight(old(counts)@, maximum as nat, maximum as nat) - 1,
        model::weight(final(counts)@, (maximum - 1) as nat, maximum as nat)
            <= model::weight(old(counts)@, (maximum - 1) as nat, maximum as nat),
        maximum == 15 && model::weight(old(counts)@, 14, 15) < huffman::capacity(15) ==>
            forall|index: int| 1 <= index <= 6 ==> #[trigger] final(counts)@[index] == old(counts)@[index],
        forall|index: int| 0 <= index < 16 && (index == 0 || index > maximum) ==>
            #[trigger] final(counts)@[index] == old(counts)@[index],
))]
pub(super) fn adjust(counts: &mut [u16; 16], maximum: usize, overflow: &mut i32) {
    #[cfg(verus_keep_ghost)]
    proof_decl! { let ghost original = counts@; }
    #[cfg(verus_keep_ghost)]
    proof! {
        lemmas::shorter_leaf(counts@, maximum as nat);
        lemmas::maximum_leaf(counts@, maximum as nat);
    }
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost witness = choose|level: nat| 1 <= level < maximum && #[trigger] counts@[level as int] > 0;
    }
    let mut bits = maximum - 1;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant 1 <= witness <= bits < maximum <= 15, counts@ == original,
            original[witness as int] > 0,
            forall|index: int| bits < index < maximum ==> #[trigger] original[index] == 0,
        decreases bits,
    ))]
    while counts[bits] == 0 {
        bits -= 1;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        lemmas::entry_bound(original, maximum as nat, (bits + 1) as nat);
        if maximum == 15 && model::weight(original, 14, 15) < huffman::capacity(15) {
            floor::literal_distance_floor(original, bits as nat);
        }
    }
    counts[bits] -= 1;
    #[cfg(verus_keep_ghost)]
    proof_decl! { let ghost lowered = counts@; }
    #[cfg(verus_keep_ghost)]
    proof! {
        lemmas::delta(original, lowered, maximum as nat, maximum as nat, bits as nat);
        assert(lowered[bits as int] as int - original[bits as int] == -1);
        assert((-1int) * huffman::capacity((maximum - bits) as nat)
            == -huffman::capacity((maximum - bits) as nat)) by (nonlinear_arith);
        assert(model::weight(lowered, maximum as nat, maximum as nat)
            == model::weight(original, maximum as nat, maximum as nat)
                - huffman::capacity((maximum - bits) as nat));
        lemmas::delta(original, lowered, (maximum - 1) as nat, maximum as nat, bits as nat);
    }
    counts[bits + 1] += 2;
    #[cfg(verus_keep_ghost)]
    proof_decl! { let ghost expanded = counts@; }
    #[cfg(verus_keep_ghost)]
    proof! {
        lemmas::delta(lowered, expanded, maximum as nat, maximum as nat, (bits + 1) as nat);
        assert(model::weight(expanded, maximum as nat, maximum as nat)
            == model::weight(lowered, maximum as nat, maximum as nat)
                + 2 * huffman::capacity((maximum - bits - 1) as nat));
        if bits + 1 < maximum {
            lemmas::delta(lowered, expanded, (maximum - 1) as nat, maximum as nat, (bits + 1) as nat);
        } else {
            lemmas::frame(lowered, expanded, (maximum - 1) as nat, maximum as nat);
        }
    }

    counts[maximum] -= 1;
    *overflow -= 2;
    #[cfg(verus_keep_ghost)]
    proof! {
        lemmas::delta(expanded, counts@, maximum as nat, maximum as nat, maximum as nat);
        assert(model::weight(counts@, maximum as nat, maximum as nat)
            == model::weight(expanded, maximum as nat, maximum as nat) - 1);
        lemmas::frame(expanded, counts@, (maximum - 1) as nat, maximum as nat);
        assert(huffman::capacity((maximum - bits) as nat)
            == 2 * huffman::capacity((maximum - bits - 1) as nat));
    }
}

#[cfg_attr(verus_keep_ghost, verifier::loop_isolation(false))]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires 1 <= maximum <= 15, old(counts)@[0] == 0,
        forall|index: int| maximum < index < 16 ==> #[trigger] old(counts)@[index] == 0,
        model::count(old(counts)@, maximum as nat) <= 288,
        model::count(old(counts)@, maximum as nat) <= huffman::capacity(maximum as nat),
        model::weight(old(counts)@, (maximum - 1) as nat, maximum as nat) <= huffman::capacity(maximum as nat),
        *old(overflow) > 0,
        *old(overflow) == 2 * (model::weight(old(counts)@, maximum as nat, maximum as nat)
            - huffman::capacity(maximum as nat)),
    ensures *final(overflow) == 0,
        model::count(final(counts)@, maximum as nat) == model::count(old(counts)@, maximum as nat),
        model::weight(final(counts)@, (maximum - 1) as nat, maximum as nat)
            <= model::weight(old(counts)@, (maximum - 1) as nat, maximum as nat),
        maximum == 15 && model::weight(old(counts)@, 14, 15) < huffman::capacity(15) ==>
            forall|index: int| 1 <= index <= 6 ==> #[trigger] final(counts)@[index] == old(counts)@[index],
        huffman::valid_prefix(final(counts)@, 15), huffman::slots(final(counts)@, 15) == 0,
        forall|index: int| 0 <= index < 16 && (index == 0 || index > maximum) ==>
            #[trigger] final(counts)@[index] == old(counts)@[index],
))]
pub(super) fn balance(counts: &mut [u16; 16], maximum: usize, overflow: &mut i32) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost original = counts@;
        let ghost leaves = model::count(original, maximum as nat);
    }
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant 1 <= maximum <= 15, *overflow > 0,
            model::count(counts@, maximum as nat) == leaves,
            leaves <= 288, leaves <= huffman::capacity(maximum as nat),
            model::weight(counts@, (maximum - 1) as nat, maximum as nat) <= huffman::capacity(maximum as nat),
            model::weight(counts@, (maximum - 1) as nat, maximum as nat)
                <= model::weight(original, (maximum - 1) as nat, maximum as nat),
            maximum == 15 && model::weight(original, 14, 15) < huffman::capacity(15) ==>
                forall|index: int| 1 <= index <= 6 ==> #[trigger] counts@[index] == original[index],
            *overflow == 2 * (model::weight(counts@, maximum as nat, maximum as nat)
                - huffman::capacity(maximum as nat)),
            forall|index: int| 0 <= index < 16 && (index == 0 || index > maximum) ==>
                #[trigger] counts@[index] == original[index],
        decreases *overflow,
    ))]
    loop {
        adjust(counts, maximum, overflow);
        if *overflow <= 0 {
            break;
        }
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        lemmas::complete(counts@, maximum as nat, 15);
    }
}
