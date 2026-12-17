use crate::{bit_specs, huffman_specs as h, linked_table_specs as linked, Code};
use vstd::prelude::*;

verus! {

// DEFLATE RFC 1951 sections 3.1.1 and 3.2.2: Extract the implementation root-table key from low-order buffered bits.
pub(crate) open spec fn root_key(word: u64, root: nat) -> int {
    (word as u32 as int) % h::capacity(root)
}

// DEFLATE RFC 1951 section 3.2.2: Select an implementation child-table entry through a root link.
pub(crate) open spec fn entry(table: Seq<Code>, link: Code, word: u64) -> Code {
    table[h::subtable_index(link, word as nat)]
}

// DEFLATE RFC 1951 sections 3.2.2 and 3.2.7: Require implementation child entries to use positive widths within the 15-bit code bound.
pub(crate) open spec fn ready(table: Seq<Code>, link: Code, word: u64) -> bool {
    linked::region(link.bits as nat, table.len(), link)
        && link == table[root_key(word, link.bits as nat)]
        && forall|candidate: u64| root_key(candidate, link.bits as nat)
            == root_key(word, link.bits as nat) ==>
                1 <= (#[trigger] entry(table, link, candidate)).bits
                    && link.bits as int + entry(table, link, candidate).bits <= 15
}

// DEFLATE RFC 1951 sections 3.1.1 and 3.2.2: Model an implementation refill that still lacks bits for the selected child code.
pub(crate) open spec fn waiting_at(
    table: Seq<Code>, link: Code, before: u64, count: u8,
    pending: Seq<bool>, advanced: nat, word: u64,
) -> bool {
    bit_specs::filled_word(before, count, word, pending.take(8 * advanced as int))
        && count as int + 8 * advanced < link.bits as int + entry(table, link, word).bits
}

// DEFLATE RFC 1951 sections 3.1.1 and 3.2.2: Require a possible implementation buffer state that still needs child-code bits.
pub(crate) open spec fn waited(
    table: Seq<Code>, link: Code, before: u64, count: u8,
    pending: Seq<bool>, advanced: nat,
) -> bool {
    exists|word: u64| #[trigger] waiting_at(table, link, before, count, pending, advanced, word)
}

// DEFLATE RFC 1951 sections 3.1.1 and 3.2.2: Require each earlier implementation refill point to lack a complete child code.
pub(crate) open spec fn skipped(
    table: Seq<Code>, link: Code, before: u64, count: u8,
    pending: Seq<bool>, advanced: nat,
) -> bool {
    forall|earlier: nat| earlier < advanced ==>
        #[trigger] waited(table, link, before, count, pending, earlier)
}

// DEFLATE RFC 1951 sections 3.1.1 and 3.2.2: Model child lookup and minimal implementation refill without consuming the selected code.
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
