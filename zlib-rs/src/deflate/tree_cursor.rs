#[cfg(verus_keep_ghost)]
use crate::{
    encoder_tree_cursor_specs as model, encoder_tree_run_proofs as lemmas,
    encoder_tree_run_specs as runs,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::{tree_run, Value};

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires *old(cursor) <= _max_code, _max_code < 288, _max_code + 1 < tree.len(),
        tree@[_max_code as int + 1].b == u16::MAX,
        forall|node: int| 0 <= node <= _max_code ==> #[trigger] tree@[node].b <= 15,
        *old(previous) == if *old(cursor) == 0 { -1int } else { tree@[*old(cursor) as int - 1].b as int },
    ensures *old(cursor) < *final(cursor) <= _max_code + 1,
        1 <= runs::tokens(result).len() <= *final(cursor) - *old(cursor),
        *final(previous) == tree@[*final(cursor) as int - 1].b,
        model::step(runs::lengths(tree@, (_max_code + 1) as nat), *old(cursor) as int, *final(cursor) as int, result),
        runs::expand(runs::lengths(tree@, *old(cursor) as nat), runs::tokens(result))
            == Some(runs::lengths(tree@, *final(cursor) as nat)),
))]
pub(super) fn next(
    tree: &[Value],
    _max_code: usize,
    cursor: &mut usize,
    previous: &mut isize,
) -> tree_run::Run {
    let start = *cursor;
    let value = tree[start].b;
    let maximum = if value == 0 {
        138
    } else if value as isize == *previous {
        6
    } else {
        7
    };
    let mut count = 1usize;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant start <= _max_code, _max_code < 288, _max_code + 1 < tree.len(),
            value == tree@[start as int].b, value <= 15,
            tree@[_max_code as int + 1].b == u16::MAX,
            1 <= count <= maximum <= 138, start + count <= _max_code + 1,
            forall|node: int| start <= node < start + count ==> #[trigger] tree@[node].b == value,
        decreases maximum - count,
    ))]
    while count < maximum && tree[start + count].b == value {
        count += 1;
    }
    let result = tree_run::classify(value, *previous, count as u16);
    *cursor = start + count;
    *previous = value as isize;
    #[cfg(verus_keep_ghost)]
    proof! {
        let prefix = runs::lengths(tree@, start as nat);
        lemmas::group_roundtrip(prefix, value, count as nat);
        assert(prefix + Seq::new(count as nat, |index: int| value)
            =~= runs::lengths(tree@, *cursor as nat));
        assert(prefix =~= runs::lengths(tree@, (_max_code + 1) as nat).take(start as int));
    }
    result
}
