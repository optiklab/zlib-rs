use crate::{
    bit_proofs, bit_specs, huffman_lookahead, huffman_proofs, huffman_specs as h,
    linked_table_specs as linked, payload_child_specs as model, Code,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn filled_keeps_root(
    before: u64, after: u64, count: u8, root: u8, added: Seq<bool>,
)
    requires 1 <= root <= 15, root <= count <= 64,
        bit_specs::filled_word(before, count, after, added),
    ensures model::root_key(before, root as nat) == model::root_key(after, root as nat),
{
    let prefix = bit_specs::buffered_bits(before, root);
    let preserved = bit_specs::buffered_bits(after, root);
    assert(prefix =~= preserved);
    assert(prefix + Seq::empty() =~= prefix);
    assert(preserved + Seq::empty() =~= prefix);
    bit_proofs::numeric_field(before, root, root, prefix, Seq::empty());
    bit_proofs::numeric_field(after, root, root, prefix, Seq::empty());
    huffman_lookahead::peek_root_index(before, root as u32,
        before & (((1u64 << root) - 1) as u64));
    huffman_lookahead::peek_root_index(after, root as u32,
        after & (((1u64 << root) - 1) as u64));
}

pub(crate) proof fn selected_link_ready(
    alphabet: h::Alphabet, lengths: Seq<u16>, used: nat,
    table: Seq<Code>, link: Code, word: u64,
)
    requires linked::table(alphabet, lengths, link.bits as nat, used, table),
        linked::is_link(link), link == table[model::root_key(word, link.bits as nat)],
    ensures model::ready(table, link, word),
{
    reveal(linked::table);
    huffman_proofs::capacity_positive(link.bits as nat);
    vstd::arithmetic::div_mod::lemma_mod_bound(word as u32 as int, h::capacity(link.bits as nat));
    assert(linked::region(link.bits as nat, used, link));
    assert forall|candidate: u64| model::root_key(candidate, link.bits as nat)
        == model::root_key(word, link.bits as nat) implies
            1 <= (#[trigger] model::entry(table, link, candidate)).bits
                && link.bits as int + model::entry(table, link, candidate).bits <= 15 by {
        assert(link == table[model::root_key(candidate, link.bits as nat)]);
        assert(linked::leaf(alphabet, lengths, model::entry(table, link, candidate),
            candidate as u32, link.bits as nat));
    }
}

pub(crate) proof fn counted_children_finish_in_one_byte(
    table: Seq<Code>, link: Code, before: u64, count: u8, pending: Seq<bool>,
    advanced: nat, word: u64, final_count: u8, outcome: Option<Code>,
)
    requires model::ready(table, link, before), link.bits <= count, 7 <= count <= 14,
        count < link.bits as int + model::entry(table, link, before).bits,
        pending.len() >= 8,
        model::result(table, link, before, count, pending, advanced, word, final_count, outcome),
    ensures advanced == 1, outcome.is_some(),
{
    if advanced > 1 {
        assert(model::waited(table, link, before, count, pending, 1));
        let earlier = choose|earlier: u64|
            #[trigger] model::waiting_at(table, link, before, count, pending, 1, earlier);
        filled_keeps_root(before, earlier, count, link.bits, pending.take(8));
        assert(link.bits as int + model::entry(table, link, earlier).bits <= 15);
    }
    if advanced == 0 {
        assert(pending.take(0) =~= Seq::<bool>::empty());
        assert(bit_specs::filled_word(before, count, word, Seq::empty()));
        bit_proofs::filled_word_empty(before, count, word);
    }
    assert(link.bits as int + model::entry(table, link, word).bits <= 15);
}

}
