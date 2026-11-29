use crate::encoder_history_specs as model;
use vstd::prelude::*;

verus! {

pub(crate) proof fn empty(input: Seq<u8>, origin: nat)
    requires origin <= input.len(),
    ensures model::prefix(input, origin, Seq::empty(), origin),
{
}

pub(crate) proof fn literal(
    input: Seq<u8>, origin: nat, records: Seq<(u16, u8)>, position: nat, byte: u8,
)
    requires model::prefix(input, origin, records, position),
        position < input.len(), input[position as int] == byte,
    ensures model::prefix(input, origin, records.push((0u16, byte)), position + 1),
{
    let next = records.push((0u16, byte));
    assert(byte ^ 0u8 == byte) by (bit_vector);
    assert(next.drop_last() =~= records);
    assert(input.take(position as int).push(byte) =~= input.take((position + 1) as int));
}

pub(crate) proof fn matched(
    input: Seq<u8>, origin: nat, records: Seq<(u16, u8)>, position: nat, distance: u16, offset: u8,
)
    requires model::prefix(input, origin, records, position),
        0 < distance <= 32768, distance <= position,
        position + offset + 3 <= input.len(),
        input.take(position as int)
            + crate::match_copy_specs::repeated(input.take(position as int), distance as nat, offset as nat + 3)
            == input.take((position + offset + 3) as int),
    ensures model::prefix(input, origin, records.push((distance, offset)), (position + offset + 3) as nat),
{
    let next = records.push((distance, offset));
    assert(next.drop_last() =~= records);
}

}
