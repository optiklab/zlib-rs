#[cfg(verus_keep_ghost)]
use crate::{dynamic_header_specs as header, huffman_specs as huffman};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_spec(
    ensures forall|position: int| 0 <= position < 19 ==>
        #[trigger] ORDER@[position] as nat == header::wire_symbol(position as nat)
            && ORDER@[position] < 19,
))]
pub(super) const ORDER: [u8; 19] = wire_order();

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures forall|index: int| 0 <= index < 29 ==>
        #[trigger] result@[index] as nat == huffman::length_extra((257 + index) as nat)
            && result@[index] <= 5,
))]
pub(super) const fn length() -> [u8; 29] {
    let table = [
        0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
    ];
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|index: int| 0 <= index < 29 implies
            #[trigger] table@[index] as nat == huffman::length_extra((257 + index) as nat)
                && table@[index] <= 5 by {
        }
    }
    table
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures forall|symbol: int| 0 <= symbol < 30 ==>
        #[trigger] result@[symbol] as nat == huffman::distance_extra(symbol as nat)
            && result@[symbol] <= 13,
))]
pub(super) const fn distance() -> [u8; 30] {
    let table = [
        0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12,
        13, 13,
    ];
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|symbol: int| 0 <= symbol < 30 implies
            #[trigger] table@[symbol] as nat == huffman::distance_extra(symbol as nat)
                && table@[symbol] <= 13 by {
        }
    }
    table
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures forall|symbol: int| 0 <= symbol < 19 ==>
        #[trigger] result@[symbol] as nat
            == (if symbol < 16 { 0nat } else { header::repeat_extra_width(symbol as nat) })
            && result@[symbol] <= 7,
))]
pub(super) const fn code_length() -> [u8; 19] {
    let table = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 3, 7];
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|symbol: int| 0 <= symbol < 19 implies
            #[trigger] table@[symbol] as nat
                == (if symbol < 16 { 0nat } else { header::repeat_extra_width(symbol as nat) })
                && table@[symbol] <= 7 by {
        }
    }
    table
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures forall|position: int| 0 <= position < 19 ==>
        #[trigger] result@[position] as nat == header::wire_symbol(position as nat)
            && result@[position] < 19,
))]
pub(super) const fn wire_order() -> [u8; 19] {
    let table = [
        16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
    ];
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|position: int| 0 <= position < 19 implies
            #[trigger] table@[position] as nat == header::wire_symbol(position as nat)
                && table@[position] < 19 by {
        }
    }
    table
}
