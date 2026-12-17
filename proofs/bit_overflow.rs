use vstd::prelude::*;

verus! {

pub proof fn partition(before: Seq<bool>, field: Seq<bool>)
    requires before.len() <= 64, 64 <= before.len() + field.len(),
    ensures (before + field).take(64)
        + field.skip(64 - before.len() as int) == before + field,
{
    assert((before + field).skip(64) =~= field.skip(64 - before.len() as int));
    assert((before + field).take(64) + (before + field).skip(64) =~= before + field);
}

}
