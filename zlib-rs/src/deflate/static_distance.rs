#[cfg(verus_keep_ghost)]
use crate::{
    encoder_heap_padding_specs as padding, encoder_length_encoded_cost_specs as cost,
    fixed_tree_specs as fixed,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::Value;

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result.a == code, result.b == 5,
))]
const fn entry(code: u16) -> Value {
    Value { a: code, b: 5 }
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures forall|symbol: int| 0 <= symbol < 30 ==>
            #[trigger] result@[symbol].a == fixed::reverse_five(symbol as u32)
                && result@[symbol].b == 5,
        cost::static_minimum(result@, 30, 5),
        forall|used: nat, maximum: int| #[trigger] padding::cost(result@, used, maximum)
            == 5 * padding::count(used),
))]
pub(super) const fn build() -> [Value; 30] {
    let table = [
        entry(0),
        entry(16),
        entry(8),
        entry(24),
        entry(4),
        entry(20),
        entry(12),
        entry(28),
        entry(2),
        entry(18),
        entry(10),
        entry(26),
        entry(6),
        entry(22),
        entry(14),
        entry(30),
        entry(1),
        entry(17),
        entry(9),
        entry(25),
        entry(5),
        entry(21),
        entry(13),
        entry(29),
        entry(3),
        entry(19),
        entry(11),
        entry(27),
        entry(7),
        entry(23),
    ];
    #[cfg(verus_keep_ghost)]
    proof! {
        let produced = table@;
        assert(produced[0].a == fixed::reverse_five(0)) by(compute);
        assert(produced[1].a == fixed::reverse_five(1)) by(compute);
        assert(produced[2].a == fixed::reverse_five(2)) by(compute);
        assert(produced[3].a == fixed::reverse_five(3)) by(compute);
        assert(produced[4].a == fixed::reverse_five(4)) by(compute);
        assert(produced[5].a == fixed::reverse_five(5)) by(compute);
        assert(produced[6].a == fixed::reverse_five(6)) by(compute);
        assert(produced[7].a == fixed::reverse_five(7)) by(compute);
        assert(produced[8].a == fixed::reverse_five(8)) by(compute);
        assert(produced[9].a == fixed::reverse_five(9)) by(compute);
        assert(produced[10].a == fixed::reverse_five(10)) by(compute);
        assert(produced[11].a == fixed::reverse_five(11)) by(compute);
        assert(produced[12].a == fixed::reverse_five(12)) by(compute);
        assert(produced[13].a == fixed::reverse_five(13)) by(compute);
        assert(produced[14].a == fixed::reverse_five(14)) by(compute);
        assert(produced[15].a == fixed::reverse_five(15)) by(compute);
        assert(produced[16].a == fixed::reverse_five(16)) by(compute);
        assert(produced[17].a == fixed::reverse_five(17)) by(compute);
        assert(produced[18].a == fixed::reverse_five(18)) by(compute);
        assert(produced[19].a == fixed::reverse_five(19)) by(compute);
        assert(produced[20].a == fixed::reverse_five(20)) by(compute);
        assert(produced[21].a == fixed::reverse_five(21)) by(compute);
        assert(produced[22].a == fixed::reverse_five(22)) by(compute);
        assert(produced[23].a == fixed::reverse_five(23)) by(compute);
        assert(produced[24].a == fixed::reverse_five(24)) by(compute);
        assert(produced[25].a == fixed::reverse_five(25)) by(compute);
        assert(produced[26].a == fixed::reverse_five(26)) by(compute);
        assert(produced[27].a == fixed::reverse_five(27)) by(compute);
        assert(produced[28].a == fixed::reverse_five(28)) by(compute);
        assert(produced[29].a == fixed::reverse_five(29)) by(compute);
        assert forall|symbol: int| 0 <= symbol < 30 implies
            #[trigger] table@[symbol].a == fixed::reverse_five(symbol as u32)
                && table@[symbol].b == 5 by {
        }
    }
    table
}
