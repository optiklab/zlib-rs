use crate::{
    bit_specs, constructor_table_specs as constructor, huffman::InflateTable, huffman_proofs,
    huffman_specs as h, linked_table_specs as linked, payload_child_proofs,
    payload_child_specs as child, payload_root_proofs, payload_root_specs as root,
    payload_symbol_specs as model, Code,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn linked_ready(
    alphabet: h::Alphabet, lengths: Seq<u16>, width: usize, used: nat,
    table: Seq<Code>, literals: bool,
)
    requires linked::table(alphabet, lengths, width as nat, used, table),
        alphabet == if literals { h::Alphabet::LiteralLengths } else { h::Alphabet::Distances },
    ensures model::ready(table, width, literals),
{
    payload_root_proofs::linked_ready(alphabet, lengths, width, used, table);
    assert(0u8 & 64 == 0) by (bit_vector);
    reveal(linked::table);
    huffman_proofs::capacity_positive(width as nat);
    assert forall|word: u64| model::is_child(#[trigger] root::entry(table, width, word), literals)
        implies child::ready(table, root::entry(table, width, word), word) by {
        let code = root::entry(table, width, word);
        let op = code.op;
        assert(op < 16) by (bit_vector) requires op & 0xf0 == 0;
        if code.op == 0 {
            assert(!literals);
            assert(linked::leaf(alphabet, lengths, code, word as u32, 0));
            assert(false);
        }
        vstd::arithmetic::div_mod::lemma_mod_bound(word as u32 as int, h::capacity(width as nat));
        assert(linked::region(width as nat, used, code));
        assert(code.bits as usize == width);
        payload_child_proofs::selected_link_ready(alphabet, lengths, used, table, code, word);
    }
}

pub(crate) proof fn constructed_ready(
    alphabet: h::Alphabet, lengths: Seq<u16>, requested: nat,
    before: Seq<Code>, table: Seq<Code>, before_work: Seq<u16>, work: Seq<u16>,
    width: usize, used: usize, literals: bool,
)
    requires constructor::result(alphabet, lengths, requested, before, table, before_work, work,
        InflateTable::Success { root: width, used }),
        alphabet == if literals { h::Alphabet::LiteralLengths } else { h::Alphabet::Distances },
    ensures model::ready(table, width, literals),
{
    payload_root_proofs::constructed_ready(alphabet, lengths, requested,
        before, table, before_work, work, width, used);
    reveal(constructor::result);
    if h::maximum_length(lengths) == 0 {
        assert(h::capacity(1) == 2) by (compute);
        assert forall|word: u64| model::is_child(#[trigger] root::entry(table, width, word), literals)
            implies child::ready(table, root::entry(table, width, word), word) by {
            vstd::arithmetic::div_mod::lemma_mod_bound(word as u32 as int, 2);
            assert(root::entry(table, width, word).op == 64);
            let op = root::entry(table, width, word).op;
            assert(op & 0xf0 != 0) by (bit_vector) requires op == 64;
        }
    } else {
        linked_ready(alphabet, lengths, width, used as nat, table, literals);
    }
}

pub(crate) proof fn direct_ready(
    alphabet: h::Alphabet, lengths: Seq<u16>, width: usize, table: Seq<Code>, literals: bool,
)
    requires crate::root_table_specs::table(alphabet, lengths, width as nat, table),
        alphabet == if literals { h::Alphabet::LiteralLengths } else { h::Alphabet::Distances },
    ensures model::ready(table, width, literals),
{
    crate::linked_table_proofs::direct_table(alphabet, lengths, width as nat, table);
    linked_ready(alphabet, lengths, width, h::capacity(width as nat) as nat, table, literals);
}

pub(crate) proof fn child_advance_bound(
    table: Seq<Code>, link: Code, before: u64, count: u8, pending: Seq<bool>,
    advanced: nat, word: u64, final_count: u8, outcome: Option<Code>,
)
    requires child::ready(table, link, before), link.bits <= count <= 64,
        child::result(table, link, before, count, pending, advanced, word, final_count, outcome),
        advanced > 0,
    ensures count as int + 8 * (advanced - 1) < 15,
{
    let earlier = (advanced - 1) as nat;
    assert(child::waited(table, link, before, count, pending, earlier));
    let prefix = choose|prefix: u64|
        #[trigger] child::waiting_at(table, link, before, count, pending, earlier, prefix);
    payload_child_proofs::filled_keeps_root(before, prefix, count, link.bits,
        pending.take(8 * earlier as int));
    assert(link.bits as int + child::entry(table, link, prefix).bits <= 15);
}

pub(crate) proof fn two_level_symbol_width(
    advanced: nat, word: u64, count: u8, outcome: Option<(Code, u8)>,
)
    requires model::result(seq![
        Code { bits: 1, op: 0, val: 0 },
        Code { bits: 1, op: 1, val: 2 },
        Code { bits: 1, op: 0, val: 1 },
        Code { bits: 1, op: 0, val: 2 },
    ], 1, true, 1, 2, Seq::empty(), advanced, word, count, outcome),
    ensures advanced == 0, word == 1, count == 2,
        outcome == Some((Code { bits: 1, op: 0, val: 1 }, 1u8)),
{
    let table = seq![
        Code { bits: 1, op: 0, val: 0 },
        Code { bits: 1, op: 1, val: 2 },
        Code { bits: 1, op: 0, val: 1 },
        Code { bits: 1, op: 0, val: 2 },
    ];
    crate::linked_table_proofs::three_symbol_prefixes();
    assert(h::capacity(1) == 2 && 1u8 & 0xf0 == 0) by (compute);
    crate::bit_proofs::filled_word_empty(1, 2, word);
    let (root_advanced, middle, middle_count, first) =
        choose|root_advanced: nat, middle: u64, middle_count: u8, first: Option<Code>|
            #[trigger] model::path(table, 1, true, 1, 2, Seq::empty(),
                root_advanced, middle, middle_count, first, advanced, word, count, outcome);
    assert(root_advanced == 0);
    crate::bit_proofs::filled_word_empty(1, 2, middle);
    assert(first == Some(table[1]));
    assert(child::entry(table, table[1], word) == table[2]);
}

}
