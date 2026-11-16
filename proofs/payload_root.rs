use crate::{
    constructor_table_specs as constructor, huffman::InflateTable, huffman_proofs,
    huffman_specs as h, linked_table_proofs, linked_table_specs as linked,
    payload_root_specs as model, root_table_specs, Code,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn selected_link(
    alphabet: h::Alphabet, lengths: Seq<u16>, root: nat, used: nat, code: Code, word: u64,
)
    requires linked::region(root, used, code),
    ensures model::selected(alphabet, lengths, root, used, code, word),
{
}

pub(crate) proof fn linked_ready(
    alphabet: h::Alphabet, lengths: Seq<u16>, root: usize, used: nat, table: Seq<Code>,
)
    requires linked::table(alphabet, lengths, root as nat, used, table),
    ensures model::ready(table, root),
{
    reveal(linked::table);
    huffman_proofs::capacity_positive(root as nat);
    huffman_proofs::capacity_monotone(root as nat, 15);
    assert(h::capacity(15) == 32768) by (compute);
    assert forall|index: int| 0 <= index < h::capacity(root as nat)
        implies 1 <= (#[trigger] table[index]).bits <= 15 by {
        let word = index as u64;
        assert(word as u32 as int == index);
        vstd::arithmetic::div_mod::lemma_small_mod(index as nat, h::capacity(root as nat) as nat);
        assert((word as u32 as int) % h::capacity(root as nat) == index);
        if linked::is_link(table[index]) {
            assert(linked::region(root as nat, used, table[index]));
        } else {
            assert(linked::leaf(alphabet, lengths, table[index], word as u32, 0));
        }
    }
}

pub(crate) proof fn direct_ready(
    alphabet: h::Alphabet, lengths: Seq<u16>, root: usize, table: Seq<Code>,
)
    requires root_table_specs::table(alphabet, lengths, root as nat, table),
    ensures model::ready(table, root),
{
    linked_table_proofs::direct_table(alphabet, lengths, root as nat, table);
    linked_ready(alphabet, lengths, root, h::capacity(root as nat) as nat, table);
}

pub(crate) proof fn constructed_ready(
    alphabet: h::Alphabet, lengths: Seq<u16>, requested: nat,
    before: Seq<Code>, table: Seq<Code>, before_work: Seq<u16>, work: Seq<u16>,
    root: usize, used: usize,
)
    requires constructor::result(alphabet, lengths, requested, before, table, before_work, work,
        InflateTable::Success { root, used }),
    ensures model::ready(table, root),
{
    reveal(constructor::result);
    if h::maximum_length(lengths) == 0 {
        assert(h::capacity(1) == 2) by (compute);
    } else {
        linked_ready(alphabet, lengths, root, used as nat, table);
    }
}

pub(crate) proof fn short_roots_finish_in_one_byte(
    table: Seq<Code>, root: usize, before: u64, pending: Seq<bool>,
    advanced: nat, word: u64, count: u8, outcome: Option<Code>,
)
    requires model::ready(table, root), pending.len() >= 8,
        forall|index: int| 0 <= index < h::capacity(root as nat)
            ==> (#[trigger] table[index]).bits <= 8,
        model::result(table, root, before, 0, pending, advanced, word, count, outcome),
    ensures advanced == 1, outcome.is_some(),
{
    huffman_proofs::capacity_positive(root as nat);
    if advanced > 1 {
        assert(model::waited(table, root, before, 0, pending, 1));
        let earlier = choose|earlier: u64|
            #[trigger] model::waiting_at(table, root, before, 0, pending, 1, earlier);
        vstd::arithmetic::div_mod::lemma_mod_bound(earlier as u32 as int, h::capacity(root as nat));
        assert(model::entry(table, root, earlier).bits <= 8);
    }
    vstd::arithmetic::div_mod::lemma_mod_bound(word as u32 as int, h::capacity(root as nat));
    assert(1 <= model::entry(table, root, word).bits <= 8);
}

}
