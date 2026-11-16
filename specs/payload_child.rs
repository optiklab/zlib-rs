use crate::{bit_specs, huffman_specs as h, linked_table_specs as linked, Code};
use vstd::prelude::*;

verus! {

pub(crate) open spec fn root_key(word: u64, root: nat) -> int {
    (word as u32 as int) % h::capacity(root)
}

pub(crate) open spec fn entry(table: Seq<Code>, link: Code, word: u64) -> Code {
    table[h::subtable_index(link, word as nat)]
}

pub(crate) open spec fn ready(table: Seq<Code>, link: Code, word: u64) -> bool {
    linked::region(link.bits as nat, table.len(), link)
        && link == table[root_key(word, link.bits as nat)]
        && forall|candidate: u64| root_key(candidate, link.bits as nat)
            == root_key(word, link.bits as nat) ==>
                1 <= (#[trigger] entry(table, link, candidate)).bits
                    && link.bits as int + entry(table, link, candidate).bits <= 15
}

pub(crate) open spec fn waiting_at(
    table: Seq<Code>, link: Code, before: u64, count: u8,
    pending: Seq<bool>, advanced: nat, word: u64,
) -> bool {
    bit_specs::filled_word(before, count, word, pending.take(8 * advanced as int))
        && count as int + 8 * advanced < link.bits as int + entry(table, link, word).bits
}

pub(crate) open spec fn waited(
    table: Seq<Code>, link: Code, before: u64, count: u8,
    pending: Seq<bool>, advanced: nat,
) -> bool {
    exists|word: u64| #[trigger] waiting_at(table, link, before, count, pending, advanced, word)
}

pub(crate) open spec fn skipped(
    table: Seq<Code>, link: Code, before: u64, count: u8,
    pending: Seq<bool>, advanced: nat,
) -> bool {
    forall|earlier: nat| earlier < advanced ==>
        #[trigger] waited(table, link, before, count, pending, earlier)
}

pub(crate) open spec fn result(
    table: Seq<Code>, link: Code, before: u64, count: u8,
    pending: Seq<bool>, advanced: nat, word: u64, final_count: u8, outcome: Option<Code>,
) -> bool {
    advanced <= pending.len() / 8
        && final_count as int == count as int + 8 * advanced && final_count <= 64
        && bit_specs::filled_word(before, count, word, pending.take(8 * advanced as int))
        && root_key(word, link.bits as nat) == root_key(before, link.bits as nat)
        && skipped(table, link, before, count, pending, advanced)
        && match outcome {
            Some(code) => code == entry(table, link, word)
                && link.bits as int + code.bits <= final_count,
            None => advanced == pending.len() / 8
                && final_count < link.bits as int + entry(table, link, word).bits,
        }
}

}
