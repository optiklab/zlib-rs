use crate::{encoder_heap_order_specs as model, Value};
use vstd::prelude::*;

verus! {

pub(crate) proof fn replace_first_with_last(values: Seq<u32>)
    requires values.len() >= 2,
    ensures values.drop_last().update(0, values.last()).to_multiset()
        == values.to_multiset().remove(values[0]),
{
    vstd::seq_lib::to_multiset_update(values.drop_last(), 0, values.last());
    vstd::seq_lib::to_multiset_build(values.drop_last(), values.last());
    assert(values.drop_last().push(values.last()) =~= values);
}

pub(crate) proof fn prepare_remove(
    before: Seq<u32>, tree: Seq<Value>, depths: Seq<u8>, used: nat,
)
    requires used >= 2, model::valid(before, tree, depths, used),
        model::ordered_from(before, tree, depths, used, 1),
    ensures model::valid(before.update(1, before[used as int]), tree, depths, (used - 1) as nat),
        model::ordered_from(before.update(1, before[used as int]), tree, depths, (used - 1) as nat, 2),
        before.update(1, before[used as int]).subrange(1, used as int).to_multiset()
            == before.subrange(1, used as int + 1).to_multiset().remove(before[1]),
{
    reveal(model::ordered_from);
    let after = before.update(1, before[used as int]);
    assert forall|parent: int, child: int| 2 <= parent < used
        && (child == 2 * parent || child == 2 * parent + 1) && child < used implies
        #[trigger] model::slot(after, tree, depths, parent)
            <= #[trigger] model::slot(after, tree, depths, child) by {
        assert(model::slot(before, tree, depths, parent) <= model::slot(before, tree, depths, child));
    }
    let active = before.subrange(1, used as int + 1);
    replace_first_with_last(active);
    assert(after.subrange(1, used as int) =~= active.drop_last().update(0, active.last()));
}

}
