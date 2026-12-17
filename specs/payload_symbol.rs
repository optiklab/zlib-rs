use crate::{bit_specs, payload_child_specs as child, payload_root_specs as root, Code};
use vstd::prelude::*;

verus! {

// DEFLATE RFC 1951 section 3.2.2: Recognize implementation child-link flags with alphabet-specific treatment of zero.
pub(crate) open spec fn is_child(code: Code, literals: bool) -> bool {
    code.op & 0xf0 == 0 && (!literals || code.op != 0)
}

// DEFLATE RFC 1951 section 3.2.2: Require implementation root lookup and every selected child table to be ready.
pub(crate) open spec fn ready(table: Seq<Code>, width: usize, literals: bool) -> bool {
    root::ready(table, width)
        && forall|word: u64| is_child(#[trigger] root::entry(table, width, word), literals) ==>
            child::ready(table, root::entry(table, width, word), word)
}

// DEFLATE RFC 1951 sections 3.1.1 and 3.2.2: Compose implementation root and optional child lookup, including refill and suspension.
pub(crate) open spec fn path(
    table: Seq<Code>, width: usize, literals: bool, before: u64, count: u8,
    pending: Seq<bool>, root_advanced: nat, middle: u64, middle_count: u8,
    first: Option<Code>, advanced: nat, word: u64, final_count: u8,
    outcome: Option<(Code, u8)>,
) -> bool {
    root::result(table, width, before, count, pending,
        root_advanced, middle, middle_count, first)
        && match first {
            None => advanced == root_advanced && word == middle && final_count == middle_count
                && outcome == None,
            Some(link) => if is_child(link, literals) {
                root_advanced <= advanced && child::result(table, link, middle, middle_count,
                    pending.skip(8 * root_advanced as int), (advanced - root_advanced) as nat,
                    word, final_count, match outcome { Some((code, _)) => Some(code), None => None })
                    && match outcome { Some((_, dropped)) => dropped == link.bits, None => true }
            } else {
                advanced == root_advanced && word == middle && final_count == middle_count
                    && outcome == Some((link, 0u8))
            },
        }
}

// DEFLATE RFC 1951 sections 3.1.1 and 3.2.2: Model implementation symbol lookup with byte advancement but no code-bit consumption.
pub(crate) open spec fn result(
    table: Seq<Code>, width: usize, literals: bool, before: u64, count: u8,
    pending: Seq<bool>, advanced: nat, word: u64, final_count: u8,
    outcome: Option<(Code, u8)>,
) -> bool {
    advanced <= pending.len() / 8
        && final_count as int == count as int + 8 * advanced && final_count <= 64
        && bit_specs::filled_word(before, count, word, pending.take(8 * advanced as int))
        && exists|root_advanced: nat, middle: u64, middle_count: u8, first: Option<Code>|
            #[trigger] path(table, width, literals, before, count, pending,
                root_advanced, middle, middle_count, first, advanced, word, final_count, outcome)
}

}
