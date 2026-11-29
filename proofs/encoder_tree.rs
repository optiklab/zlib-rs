use crate::{
    bit_specs, encoder_code_proofs, encoder_tree_specs as model, huffman_proofs, huffman_specs,
    Value,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn zero_suffix_occurrences(lengths: Seq<u16>, used: nat, value: u16)
    requires used <= lengths.len(), value > 0,
        forall|index: int| used <= index < lengths.len() ==> #[trigger] lengths[index] == 0,
    ensures huffman_specs::occurrences(lengths, value)
        == huffman_specs::occurrences(lengths.take(used as int), value),
    decreases lengths.len() - used,
{
    if used < lengths.len() {
        zero_suffix_occurrences(lengths.drop_last(), used, value);
        assert(lengths.drop_last().take(used as int) =~= lengths.take(used as int));
    } else {
        assert(lengths.take(used as int) =~= lengths);
    }
}

pub(crate) proof fn zero_suffix_start(lengths: Seq<u16>, used: nat, depth: nat)
    requires used <= lengths.len(), 1 <= depth <= 15,
        forall|index: int| used <= index < lengths.len() ==> #[trigger] lengths[index] == 0,
    ensures huffman_specs::canonical_start(lengths, depth)
        == huffman_specs::canonical_start(lengths.take(used as int), depth),
    decreases depth,
{
    if depth > 1 {
        zero_suffix_start(lengths, used, (depth - 1) as nat);
        zero_suffix_occurrences(lengths, used, (depth - 1) as u16);
    }
}

pub(crate) proof fn assigned_zero_suffix(tree: Seq<Value>, used: nat, limit: nat)
    requires used <= limit <= tree.len(), model::assigned(tree, tree, used, used),
        forall|index: int| 0 <= index < used ==> #[trigger] tree[index].b <= 15,
        forall|index: int| used <= index < limit ==> #[trigger] tree[index].b == 0,
    ensures model::assigned(tree, tree, limit, limit),
        forall|value: u16| 1 <= value <= 15 ==>
            #[trigger] huffman_specs::occurrences(model::lengths(tree, limit), value)
                == huffman_specs::occurrences(model::lengths(tree, used), value),
{
    let full = model::lengths(tree, limit);
    let short = model::lengths(tree, used);
    assert(full.take(used as int) =~= short);
    assert forall|value: u16| 1 <= value <= 15 implies
        #[trigger] huffman_specs::occurrences(full, value)
            == huffman_specs::occurrences(short, value) by {
        zero_suffix_occurrences(full, used, value);
    }
    assert forall|index: int| 0 <= index < limit implies
        #[trigger] model::entry(tree, limit, index, tree[index]) by {
        if index < used && tree[index].b > 0 {
            assert(model::entry(tree, used, index, tree[index]));
            zero_suffix_start(full, used, tree[index].b as nat);
            assert(full.take(index) =~= short.take(index));
            assert(huffman_specs::canonical_code(full, index)
                == huffman_specs::canonical_code(short, index));
        }
        reveal(model::entry);
    }
}

pub(crate) proof fn self_assigned(before: Seq<Value>, after: Seq<Value>, used: nat)
    requires used <= before.len(), model::assigned(before, after, used, used),
    ensures model::assigned(after, after, used, used),
{
    assert(model::lengths(before, used) =~= model::lengths(after, used));
    assert forall|index: int| 0 <= index < used implies
        #[trigger] model::entry(after, used, index, after[index]) by {
        assert(model::entry(before, used, index, after[index]));
        reveal(model::entry);
    }
}

pub(crate) proof fn assignment_step(
    before: Seq<Value>, previous: Seq<Value>, after: Seq<Value>, used: nat, symbol: int,
)
    requires 0 <= symbol < used <= before.len(),
        model::assigned(before, previous, used, symbol as nat),
        after.len() == previous.len(),
        after[symbol].b == before[symbol].b,
        forall|index: int| 0 <= index < after.len() && index != symbol ==>
            #[trigger] after[index] == previous[index],
        model::entry(before, used, symbol, after[symbol]),
    ensures model::assigned(before, after, used, symbol as nat + 1),
{
    assert forall|index: int| 0 <= index < symbol + 1 implies
        #[trigger] model::entry(before, used, index, after[index]) by {
        if index < symbol {
            assert(after[index] == previous[index]);
        }
    }
}

pub(crate) proof fn assigned_symbol_value(
    before: Seq<Value>, after: Seq<Value>, used: nat, counts: Seq<u16>, symbol: int,
)
    requires 0 <= symbol < used <= before.len(),
        model::assigned(before, after, used, used),
        1 <= before[symbol].b <= 15,
        huffman_specs::valid_histogram(model::lengths(before, used), counts),
        huffman_specs::valid_prefix(counts, 15),
    ensures bit_specs::low_first_value(
        bit_specs::buffered_bits(after[symbol].a as u64, after[symbol].b as u8).reverse())
        == huffman_specs::canonical_code(model::lengths(before, used), symbol),
{
    let lengths = model::lengths(before, used);
    let length = before[symbol].b;
    huffman_proofs::canonical_code_bound(lengths, counts, symbol);
    huffman_proofs::u32_shift_capacity(length as u32);
    assert((1u32 << length) <= 32768) by (bit_vector)
        requires 1 <= length <= 15;
    assert(model::entry(before, used, symbol, after[symbol]));
    reveal(model::entry);
    encoder_code_proofs::numeric_code(
        huffman_specs::canonical_code(lengths, symbol) as u16, length);
}

}
