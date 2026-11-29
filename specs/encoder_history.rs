use vstd::prelude::*;

verus! {

pub(crate) open spec fn record_valid(history: Seq<u8>, record: (u16, u8)) -> bool {
    record.0 == 0 || (record.0 <= 32768 && record.0 <= history.len())
}

pub(crate) open spec fn append(history: Seq<u8>, record: (u16, u8)) -> Seq<u8> {
    if record.0 == 0 { history.push(record.1) }
    else {
        history + crate::match_copy_specs::repeated(history, record.0 as nat, record.1 as nat + 3)
    }
}

pub(crate) open spec fn output(history: Seq<u8>, records: Seq<(u16, u8)>) -> Seq<u8>
    decreases records.len(),
{
    if records.len() == 0 { history }
    else { append(output(history, records.drop_last()), records.last()) }
}

pub(crate) open spec fn valid(history: Seq<u8>, records: Seq<(u16, u8)>) -> bool
    decreases records.len(),
{
    if records.len() == 0 { true }
    else {
        valid(history, records.drop_last())
            && record_valid(output(history, records.drop_last()), records.last())
    }
}

pub(crate) open spec fn prefix(
    input: Seq<u8>, origin: nat, records: Seq<(u16, u8)>, position: nat,
) -> bool {
    origin <= position <= input.len() && valid(input.take(origin as int), records)
        && output(input.take(origin as int), records) == input.take(position as int)
}

}
