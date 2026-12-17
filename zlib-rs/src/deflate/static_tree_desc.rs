#[cfg(verus_keep_ghost)]
use crate::{
    dynamic_header_specs as header, encoder_fixed_specs as literal,
    encoder_heap_padding_specs as padding, encoder_length_encoded_cost_specs as cost,
    encoder_symbol_specs as symbols, fixed_tree_specs as fixed, huffman_specs as huffman,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::{
    code_starts::MAX_BITS,
    static_tables, tree_extra,
    tree_parameters::{BL_CODES, D_CODES, LENGTH_CODES, LITERALS, L_CODES, MAX_BL_BITS},
    Value,
};

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(crate) struct StaticTreeDesc {
    /// static tree or NULL
    pub(crate) static_tree: &'static [Value],
    /// extra bits for each code or NULL
    pub(super) extra_bits: &'static [u8],
    /// base index for extra_bits
    pub(super) extra_base: usize,
    /// max number of elements in the tree
    pub(super) elems: usize,
    /// max bit length for the codes
    pub(super) max_length: u16,
}

impl StaticTreeDesc {
    #[cfg_attr(verus_keep_ghost, verus_spec(
        ensures Self::EMPTY.static_tree.len() == 0, Self::EMPTY.extra_bits.len() == 0,
            Self::EMPTY.extra_base == 0, Self::EMPTY.elems == 0, Self::EMPTY.max_length == 0,
    ))]
    pub(super) const EMPTY: Self = Self {
        static_tree: &[],
        extra_bits: &[],
        extra_base: 0,
        elems: 0,
        max_length: 0,
    };

    /// extra bits for each length code
    #[cfg_attr(verus_keep_ghost, verus_spec(
        ensures forall|index: int| 0 <= index < 29 ==>
            #[trigger] Self::EXTRA_LBITS@[index] as nat == huffman::length_extra((257 + index) as nat)
                && Self::EXTRA_LBITS@[index] <= 5,
    ))]
    pub(super) const EXTRA_LBITS: [u8; LENGTH_CODES] = tree_extra::length();

    /// extra bits for each distance code
    #[cfg_attr(verus_keep_ghost, verus_spec(
        ensures forall|symbol: int| 0 <= symbol < 30 ==>
            #[trigger] Self::EXTRA_DBITS@[symbol] as nat == huffman::distance_extra(symbol as nat)
                && Self::EXTRA_DBITS@[symbol] <= 13,
    ))]
    pub(super) const EXTRA_DBITS: [u8; D_CODES] = tree_extra::distance();

    /// extra bits for each bit length code
    #[cfg_attr(verus_keep_ghost, verus_spec(
        ensures forall|symbol: int| 0 <= symbol < 19 ==>
            #[trigger] Self::EXTRA_BLBITS@[symbol] as nat
                == (if symbol < 16 { 0nat } else { header::repeat_extra_width(symbol as nat) })
                && Self::EXTRA_BLBITS@[symbol] <= 7,
    ))]
    const EXTRA_BLBITS: [u8; BL_CODES] = tree_extra::code_length();

    /// The lengths of the bit length codes are sent in order of decreasing
    /// probability, to avoid transmitting the lengths for unused bit length codes.
    #[cfg_attr(verus_keep_ghost, verus_spec(
        ensures forall|position: int| 0 <= position < 19 ==>
            #[trigger] Self::BL_ORDER@[position] as nat == header::wire_symbol(position as nat)
                && Self::BL_ORDER@[position] < 19,
    ))]
    pub(super) const BL_ORDER: [u8; BL_CODES] = tree_extra::ORDER;

    #[cfg_attr(verus_keep_ghost, verus_spec(
        ensures literal_ready(&Self::L),
            symbols::fixed_literal_table(Self::L.static_tree@, Self::L.extra_bits@),
            Self::L.elems == 286, Self::L.extra_base == 257, Self::L.max_length == 15,
            Self::L.extra_bits.len() == 29,
            forall|index: int| 0 <= index < 29 ==>
                #[trigger] Self::L.extra_bits@[index] as nat == huffman::length_extra((257 + index) as nat)
                    && Self::L.extra_bits@[index] <= 5,
            Self::L.static_tree@ == Seq::new(288, |symbol: int| literal::literal(symbol)),
            cost::static_minimum(Self::L.static_tree@, 286, 7),
            cost::static_maximum(Self::L.static_tree@, Self::L.extra_bits@, 257, 286, 13),
            cost::zero_dummy_extra(Self::L.extra_bits@, 257),
            forall|symbol: int| 0 <= symbol < 288 ==>
                7 <= #[trigger] Self::L.static_tree@[symbol].b <= 9,
            forall|used: nat, maximum: int| #[trigger] padding::cost(Self::L.static_tree@, used, maximum)
                == 8 * padding::count(used),
    ))]
    pub(crate) const L: Self = Self {
        static_tree: &static_tables::STATIC_LTREE,
        extra_bits: &Self::EXTRA_LBITS,
        extra_base: LITERALS + 1,
        elems: L_CODES,
        max_length: MAX_BITS as u16,
    };

    #[cfg_attr(verus_keep_ghost, verus_spec(
        ensures distance_ready(&Self::D),
            symbols::fixed_distance_table(Self::D.static_tree@, Self::D.extra_bits@),
            Self::D.elems == 30, Self::D.extra_base == 0, Self::D.max_length == 15,
            Self::D.extra_bits.len() == 30, Self::D.static_tree.len() == 30,
            forall|symbol: int| 0 <= symbol < 30 ==>
                #[trigger] Self::D.extra_bits@[symbol] as nat == huffman::distance_extra(symbol as nat)
                    && Self::D.extra_bits@[symbol] <= 13,
            forall|symbol: int| 0 <= symbol < 30 ==>
                #[trigger] Self::D.static_tree@[symbol].a == fixed::reverse_five(symbol as u32)
                    && Self::D.static_tree@[symbol].b == 5,
            cost::static_minimum(Self::D.static_tree@, 30, 5),
            cost::static_maximum(Self::D.static_tree@, Self::D.extra_bits@, 0, 30, 18),
            cost::zero_dummy_extra(Self::D.extra_bits@, 0),
            forall|used: nat, maximum: int| #[trigger] padding::cost(Self::D.static_tree@, used, maximum)
                == 5 * padding::count(used),
    ))]
    pub(crate) const D: Self = {
        let desc = Self {
            static_tree: &static_tables::STATIC_DTREE,
            extra_bits: &Self::EXTRA_DBITS,
            extra_base: 0,
            elems: D_CODES,
            max_length: MAX_BITS as u16,
        };
        #[cfg(verus_keep_ghost)]
        proof! {
            assert forall|node: int| 0 <= node < 30 implies
                #[trigger] desc.static_tree@[node].b == 5 by {
                assert(desc.static_tree@[node].a == fixed::reverse_five(node as u32));
            }
            assert forall|node: int| 0 <= node < 30 implies
                #[trigger] desc.static_tree@[node].b <= 15 by {
                assert(desc.static_tree@[node].a == fixed::reverse_five(node as u32));
            }
            assert forall|node: int| 0 <= node < 30 implies
                #[trigger] desc.static_tree@[node].b as nat + desc.extra_bits@[node] <= 18 by {
                assert(desc.static_tree@[node].a == fixed::reverse_five(node as u32));
                assert(desc.extra_bits@[node] <= 13);
            }
            assert forall|symbol: u32| symbol < 3 implies
                #[trigger] crate::encoder_length_cost_specs::extra(desc.extra_bits@, 0, symbol) == 0 by {
                assert(desc.extra_bits@[symbol as int] as nat == huffman::distance_extra(symbol as nat));
            }
        }
        desc
    };

    #[cfg_attr(verus_keep_ghost, verus_spec(
        ensures code_lengths_ready(&Self::BL),
            Self::BL.elems == 19, Self::BL.extra_base == 0, Self::BL.max_length == 7,
            Self::BL.extra_bits.len() == 19, Self::BL.static_tree.len() == 0,
            forall|symbol: int| 0 <= symbol < 19 ==>
                #[trigger] Self::BL.extra_bits@[symbol] as nat
                    == (if symbol < 16 { 0nat } else { header::repeat_extra_width(symbol as nat) })
                    && Self::BL.extra_bits@[symbol] <= 7,
    ))]
    pub(crate) const BL: Self = Self {
        static_tree: &[],
        extra_bits: &Self::EXTRA_BLBITS,
        extra_base: 0,
        elems: BL_CODES,
        max_length: MAX_BL_BITS as u16,
    };
}

#[cfg(verus_keep_ghost)]
verus! {
    // RFC mapping: DEFLATE (RFC 1951), sections 3.2.5-3.2.7 (symbol alphabets and code-length
    // limits).
    // Internal descriptor bounds for tree construction and extra-bit tables. Does not alone
    // establish the RFC table contents.
    pub(crate) open spec fn ready(desc: &StaticTreeDesc) -> bool {
        3 <= desc.elems <= 286 && 1 <= desc.max_length <= 15
            && (desc.elems <= desc.extra_base || desc.elems - desc.extra_base <= desc.extra_bits.len())
            && (forall|index: int| 0 <= index && index + desc.extra_base < desc.elems ==>
                #[trigger] desc.extra_bits@[index] <= 13)
            && (desc.static_tree.len() == 0 || (desc.elems <= desc.static_tree.len()
                && forall|node: int| 0 <= node < desc.elems ==> #[trigger] desc.static_tree@[node].b <= 15))
    }

    // RFC mapping: DEFLATE (RFC 1951), sections 3.2.5-3.2.7 (symbol alphabets and code-length
    // limits).
    // Internal literal/length descriptor and fixed-cost bounds for the 286-symbol payload alphabet.
    pub(crate) open spec fn literal_ready(desc: &StaticTreeDesc) -> bool {
        ready(desc) && desc.elems == 286 && desc.max_length == 15
            && cost::static_minimum(desc.static_tree@, 286, 7)
            && forall|used: nat, maximum: int| #[trigger] padding::cost(desc.static_tree@, used, maximum)
                == 8 * padding::count(used)
    }

    // RFC mapping: DEFLATE (RFC 1951), sections 3.2.5-3.2.7 (symbol alphabets and code-length
    // limits).
    // Internal distance descriptor and fixed-cost bounds for the 30 usable distance symbols.
    pub(crate) open spec fn distance_ready(desc: &StaticTreeDesc) -> bool {
        ready(desc) && desc.elems == 30 && desc.max_length == 15
            && cost::static_minimum(desc.static_tree@, 30, 5)
            && forall|used: nat, maximum: int| #[trigger] padding::cost(desc.static_tree@, used, maximum)
                == 5 * padding::count(used)
    }

    // RFC mapping: DEFLATE (RFC 1951), sections 3.2.5-3.2.7 (symbol alphabets and code-length
    // limits).
    // Models the 19-symbol code-length alphabet with a maximum code length of seven under section
    // 3.2.7.
    pub(crate) open spec fn code_lengths_ready(desc: &StaticTreeDesc) -> bool {
        ready(desc) && desc.elems == 19 && desc.max_length == 7 && desc.static_tree.len() == 0
    }
}
