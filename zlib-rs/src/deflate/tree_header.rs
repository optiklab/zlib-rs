#[cfg(verus_keep_ghost)]
use crate::dynamic_header_specs as header;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::{tree_extra, Value};

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires tree.len() >= 19, *old(optimal) <= usize::MAX - 71,
    ensures 2 <= result <= 18,
        *final(optimal) == *old(optimal) + 3 * (result + 1) + 14,
        forall|position: int| result < position < 19 ==>
            #[trigger] tree@[header::wire_symbol(position as nat) as int].b == 0,
        result == 2 || tree@[header::wire_symbol(result as nat) as int].b != 0,
        forall|symbol: int| 1 <= symbol <= 15 && #[trigger] tree@[symbol].b > 0 ==>
            4 <= result && header::wire_position(symbol as nat) <= result,
))]
pub(super) fn finish(tree: &[Value], optimal: &mut usize) -> usize {
    let order = &tree_extra::ORDER;
    let mut max_blindex = 18;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant 2 <= max_blindex <= 18, order.len() == 19, tree.len() >= 19,
            *optimal == *old(optimal), *optimal <= usize::MAX - 71,
            forall|position: int| 0 <= position < 19 ==>
                #[trigger] order@[position] as nat == header::wire_symbol(position as nat)
                    && order@[position] < 19,
            forall|position: int| max_blindex < position < 19 ==>
                #[trigger] tree@[header::wire_symbol(position as nat) as int].b == 0,
        ensures max_blindex == 2 || tree@[header::wire_symbol(max_blindex as nat) as int].b != 0,
        decreases max_blindex,
    ))]
    while max_blindex >= 3 {
        let index = order[max_blindex] as usize;
        if tree[index].b != 0 {
            break;
        }
        max_blindex -= 1;
    }
    *optimal += 3 * (max_blindex + 1) + 5 + 5 + 4;
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|symbol: int| 1 <= symbol <= 15 && #[trigger] tree@[symbol].b > 0 implies
            4 <= max_blindex && header::wire_position(symbol as nat) <= max_blindex by {
            crate::dynamic_header_proofs::wire_inverse(symbol as nat);
            assert(4 <= header::wire_position(symbol as nat));
        }
    }
    max_blindex
}
