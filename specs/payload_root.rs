use crate::{bit_specs, huffman_specs, linked_table_specs, Code};
use vstd::prelude::*;

verus! {

// DEFLATE RFC 1951 sections 3.1.1 and 3.2.2: Select an implementation root entry from low-order buffered bits.
pub(crate) open spec fn entry(table: Seq<Code>, root: usize, word: u64) -> Code {
    table[(word as u32 as int) % huffman_specs::capacity(root as nat)]
}

// DEFLATE RFC 1951 sections 3.2.2 and 3.2.7: Require implementation root-table storage and entry widths within the 15-bit code bound.
pub(crate) open spec fn ready(table: Seq<Code>, root: usize) -> bool {
    1 <= root <= 15 && huffman_specs::capacity(root as nat) <= table.len()
        && forall|index: int| 0 <= index < huffman_specs::capacity(root as nat)
            ==> 1 <= (#[trigger] table[index]).bits <= 15
}

// Each octet is requested only while the selected root cell still needs bits.
// DEFLATE RFC 1951 sections 3.1.1 and 3.2.2: Model an implementation refill point that still lacks the selected root entry's bits.
pub(crate) open spec fn waiting_at(
    table: Seq<Code>, root: usize, before: u64, count: u8,
    pending: Seq<bool>, advanced: nat, word: u64,
) -> bool {
    bit_specs::filled_word(before, count, word, pending.take(8 * advanced as int))
        && count as int + 8 * advanced < entry(table, root, word).bits
}

// DEFLATE RFC 1951 sections 3.1.1 and 3.2.2: Require every earlier implementation refill point to need more root-entry bits.
pub(crate) open spec fn skipped(
    table: Seq<Code>, root: usize, before: u64, count: u8,
    pending: Seq<bool>, advanced: nat,
) -> bool {
    forall|earlier: nat| earlier < advanced ==>
        #[trigger] waited(table, root, before, count, pending, earlier)
}

// DEFLATE RFC 1951 sections 3.1.1 and 3.2.2: Require a possible implementation buffer state that still needs root-entry bits.
pub(crate) open spec fn waited(
    table: Seq<Code>, root: usize, before: u64, count: u8,
    pending: Seq<bool>, advanced: nat,
) -> bool {
    exists|word: u64| #[trigger] waiting_at(table, root, before, count, pending, advanced, word)
}

// DEFLATE RFC 1951 sections 3.1.1 and 3.2.2: Model root lookup and minimal implementation refill without consuming the selected code.
pub(crate) open spec fn result(
    table: Seq<Code>, root: usize, before: u64, count: u8,
    pending: Seq<bool>, advanced: nat, word: u64, final_count: u8, outcome: Option<Code>,
) -> bool {
    advanced <= pending.len() / 8
        && final_count as int == count as int + 8 * advanced && final_count <= 64
        && bit_specs::filled_word(before, count, word, pending.take(8 * advanced as int))
        && skipped(table, root, before, count, pending, advanced)
        && match outcome {
            Some(code) => code == entry(table, root, word) && code.bits <= final_count,
            None => advanced == pending.len() / 8 && final_count < entry(table, root, word).bits,
        }
}

// RFC 1951 canonical-table meaning is inherited from the constructed table,
// independently of the refill loop and its root/child representation.
// DEFLATE RFC 1951 sections 3.2.2 and 3.2.5: Interpret a selected implementation root entry as a subtable link or canonical leaf.
pub(crate) open spec fn selected(
    alphabet: huffman_specs::Alphabet, lengths: Seq<u16>, root: nat, used: nat,
    code: Code, word: u64,
) -> bool {
    if linked_table_specs::is_link(code) {
        linked_table_specs::region(root, used, code)
    } else {
        linked_table_specs::leaf(alphabet, lengths, code, word as u32, 0)
    }
}

}
