#[cfg(verus_keep_ghost)]
use crate::{
    encoder_fixed_specs as literal, encoder_heap_padding_specs as padding,
    encoder_length_encoded_cost_specs as cost, encoder_match_word_proofs as packing,
    encoder_match_word_specs as words, fixed_tree_specs as fixed,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::{static_distance, static_literal, Value};

#[cfg_attr(verus_keep_ghost, verus_spec(
    ensures STATIC_LTREE@ == Seq::new(288, |symbol: int| literal::literal(symbol)),
        cost::static_minimum(STATIC_LTREE@, 288, 7),
        forall|symbol: int| 0 <= symbol < 288 ==>
            7 <= #[trigger] STATIC_LTREE@[symbol].b <= 9,
        forall|used: nat, maximum: int| #[trigger] padding::cost(STATIC_LTREE@, used, maximum)
            == 8 * padding::count(used),
))]
pub(crate) const STATIC_LTREE: [Value; 288] = static_literal::build();

#[cfg_attr(verus_keep_ghost, verus_spec(
    ensures forall|symbol: int| 0 <= symbol < 30 ==>
            #[trigger] STATIC_DTREE@[symbol].a == fixed::reverse_five(symbol as u32)
                && STATIC_DTREE@[symbol].b == 5,
        cost::static_minimum(STATIC_DTREE@, 30, 5),
        forall|used: nat, maximum: int| #[trigger] padding::cost(STATIC_DTREE@, used, maximum)
            == 5 * padding::count(used),
))]
pub(crate) const STATIC_DTREE: [Value; 30] = static_distance::build();

#[cfg_attr(verus_keep_ghost, verus_spec(
    ensures forall|offset: int| 0 <= offset < 256 ==>
        words::length_fields(Seq::new(288, |symbol: int| literal::literal(symbol)),
            offset as u8, #[trigger] STATIC_LTREE_ENCODINGS@[offset].a as u64,
            STATIC_LTREE_ENCODINGS@[offset].b as nat),
))]
pub(crate) const STATIC_LTREE_ENCODINGS: [Value; 256] = length_encodings();

#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures forall|offset: int| 0 <= offset < 256 ==>
        words::length_fields(Seq::new(288, |symbol: int| literal::literal(symbol)),
            offset as u8, #[trigger] result@[offset].a as u64, result@[offset].b as nat),
))]
const fn length_encodings() -> [Value; 256] {
    let ltree = STATIC_LTREE;
    let mut table = [Value::new(0, 0); 256];
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|symbol: int| 0 <= symbol < 288 implies
            #[trigger] words::node_ready(ltree@[symbol]) by {
            packing::fixed_literal_ready(symbol);
        }
    }
    let mut lc = 0;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant lc <= 256,
            ltree@ == Seq::new(288, |symbol: int| literal::literal(symbol)),
            forall|symbol: int| 0 <= symbol < 288 ==>
                #[trigger] words::node_ready(ltree@[symbol]) && ltree@[symbol].b <= 9,
            forall|offset: int| 0 <= offset < lc ==>
                #[trigger] words::length_fields(ltree@, offset as u8,
                    table@[offset].a as u64, table@[offset].b as nat),
        decreases 256 - lc,
    ))]
    while lc < table.len() {
        let (code, len) = super::match_words::length(&ltree, lc as u8);
        #[cfg(verus_keep_ghost)]
        proof! {
            packing::short_length_fits(ltree@, lc as u8, code, len as nat);
        }
        assert!(code as u16 as u64 == code);
        assert!(len as u16 as usize == len);
        table[lc] = Value::new(code as u16, len as u16);
        lc += 1;
    }
    table
}
