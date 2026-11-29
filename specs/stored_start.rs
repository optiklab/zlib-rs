use crate::{bit_specs as bits, stored_start::StoredOutcome};
use vstd::prelude::*;

verus! {

pub(crate) open spec fn outcome(source: Seq<bool>, skip: nat) -> StoredOutcome {
    let remaining = source.skip(skip as int);
    if remaining.len() < 32 { StoredOutcome::NeedInput }
    else {
        let word = bits::low_first_value(remaining.take(32)) as u32;
        match crate::stored_length_specs::decode(word) {
            None => StoredOutcome::InvalidLength,
            Some(length) => StoredOutcome::Length(length),
        }
    }
}

}
