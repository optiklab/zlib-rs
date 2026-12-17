use crate::{
    bit_specs as bits, dynamic_header_specs as header, encoder_header_prefix_specs as model,
    encoder_tree_run_specs as runs,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn length_fields(tree: Seq<crate::Value>, used: nat)
    requires model::short_lengths(tree), used <= 19,
    ensures model::length_fields(tree, used).len() == 3 * used,
        forall|rank: nat| rank < used ==>
            #[trigger] bits::three_bit_value(model::length_fields(tree, used).skip(3 * rank as int))
                == tree[header::wire_symbol(rank) as int].b,
    decreases used,
{
    if used > 0 {
        length_fields(tree, (used - 1) as nat);
        let before = model::length_fields(tree, (used - 1) as nat);
        let after = model::length_fields(tree, used);
        let word = tree[header::wire_symbol((used - 1) as nat) as int].b as u64;
        crate::bit_proofs::three_bit_word(word, 3);
        assert(word & 7 == word) by(bit_vector) requires word <= 7;
        assert forall|rank: nat| rank < used implies
            #[trigger] bits::three_bit_value(model::length_fields(tree, used).skip(3 * rank as int))
                == tree[header::wire_symbol(rank) as int].b by {
            if rank + 1 < used {
                assert(bits::three_bit_value(before.skip(3 * rank as int))
                    == tree[header::wire_symbol(rank) as int].b);
                assert(after.skip(3 * rank as int).take(3) =~= before.skip(3 * rank as int).take(3));
                assert(bits::three_bit_value(after.skip(3 * rank as int))
                    == bits::three_bit_value(before.skip(3 * rank as int)));
            } else {
                assert(rank == (used - 1) as nat);
                assert(after.skip(3 * rank as int) =~= bits::buffered_bits(word, 3));
            }
        }
    }
}

pub(crate) proof fn reconstruct_codebook(tree: Seq<crate::Value>, used: nat)
    requires model::short_lengths(tree), model::canonical_codes(tree), used <= 19,
        forall|rank: nat| used <= rank < 19 ==>
            #[trigger] tree[header::wire_symbol(rank) as int].b == 0,
    ensures forall|symbol: int| 0 <= symbol < 19 && tree[symbol].b > 0 ==>
        #[trigger] bits::low_first_value(bits::buffered_bits(
            tree[symbol].a as u64, tree[symbol].b as u8).reverse())
            == crate::huffman_specs::canonical_code(
                header::length_header(Seq::new(19, |index: int| 0u16), 0, used,
                    model::length_fields(tree, used), true), symbol),
{
    reconstruct_lengths(tree, used);
    let counts = choose|counts: Seq<u16>| #[trigger] crate::huffman_specs::valid_histogram(
        crate::encoder_tree_specs::lengths(tree, 19), counts)
        && crate::huffman_specs::valid_prefix(counts, 15);
    assert(runs::lengths(tree, 19) =~= crate::encoder_tree_specs::lengths(tree, 19));
    assert forall|symbol: int| 0 <= symbol < 19 && tree[symbol].b > 0 implies
        #[trigger] bits::low_first_value(bits::buffered_bits(
            tree[symbol].a as u64, tree[symbol].b as u8).reverse())
            == crate::huffman_specs::canonical_code(runs::lengths(tree, 19), symbol) by {
        crate::encoder_tree_proofs::assigned_symbol_value(tree, tree, 19, counts, symbol);
    }
}

pub(crate) proof fn reconstruct_lengths(tree: Seq<crate::Value>, used: nat)
    requires model::short_lengths(tree), used <= 19,
        forall|rank: nat| used <= rank < 19 ==>
            #[trigger] tree[header::wire_symbol(rank) as int].b == 0,
    ensures model::length_fields(tree, used).len() == 3 * used,
        header::length_header(Seq::new(19, |index: int| 0u16), 0, used,
            model::length_fields(tree, used), true) == runs::lengths(tree, 19),
{
    length_fields(tree, used);
    let before = Seq::new(19, |index: int| 0u16);
    let after = runs::lengths(tree, 19);
    let fields = model::length_fields(tree, used);
    assert forall|rank: nat| rank < 19 implies
        #[trigger] after[header::wire_symbol(rank) as int]
            == if rank < used { bits::three_bit_value(fields.skip(3 * rank as int)) }
                else { before[header::wire_symbol(rank) as int] } by {
        assert(0 <= header::wire_symbol(rank) < 19);
    }
    crate::dynamic_header_proofs::header_from_wire(before, after, 0, used, fields);
    assert(header::length_header(before, 0, used, fields, false)
        =~= header::length_header(before, 0, used, fields, true));
}

}
