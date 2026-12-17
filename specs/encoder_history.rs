use vstd::prelude::*;

verus! {

// DEFLATE, RFC 1951 sections 3.2.3 and 3.2.5: match distances cannot exceed 32768 or the available history.
// Distance zero is the internal literal marker.
pub(crate) open spec fn record_valid(history: Seq<u8>, record: (u16, u8)) -> bool {
    record.0 == 0 || (record.0 <= 32768 && record.0 <= history.len())
}

// DEFLATE, RFC 1951 sections 3.2.3 and 3.2.5: expands one literal or overlapping match with length equal to offset plus three.
pub(crate) open spec fn append(history: Seq<u8>, record: (u16, u8)) -> Seq<u8> {
    if record.0 == 0 { history.push(record.1) }
    else {
        history + crate::match_copy_specs::repeated(history, record.0 as nat, record.1 as nat + 3)
    }
}

// DEFLATE, RFC 1951 section 3.2.3: expands successive records onto the initial output history.
pub(crate) open spec fn output(history: Seq<u8>, records: Seq<(u16, u8)>) -> Seq<u8>
    decreases records.len(),
{
    if records.len() == 0 { history }
    else { append(output(history, records.drop_last()), records.last()) }
}

// DEFLATE, RFC 1951 sections 3.2.3 and 3.2.5: each record's distance is valid against the output of earlier records.
pub(crate) open spec fn valid(history: Seq<u8>, records: Seq<(u16, u8)>) -> bool
    decreases records.len(),
{
    if records.len() == 0 { true }
    else {
        valid(history, records.drop_last())
            && record_valid(output(history, records.drop_last()), records.last())
    }
}

// DEFLATE, RFC 1951 section 3.2.3: internal encoder progress requires valid records to reproduce the consumed input prefix.
pub(crate) open spec fn prefix(
    input: Seq<u8>, origin: nat, records: Seq<(u16, u8)>, position: nat,
) -> bool {
    origin <= position <= input.len() && valid(input.take(origin as int), records)
        && output(input.take(origin as int), records) == input.take(position as int)
}

}
