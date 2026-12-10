#[cfg(verus_keep_ghost)]
use crate::{encoder_symbol_proofs as history, encoder_symbol_specs as model};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::iter::IteratorSpecImpl;

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub struct RecordIter<'a> {
    remaining: &'a [u8],
}

#[cfg(verus_keep_ghost)]
verus! {
    pub(super) proof fn record_cost_model(record: (u16, u8))
        requires record.0 <= 32768,
        ensures RecordIter::record_cost(record) == model::fixed_record_size(record),
    {
    }

    impl RecordIter<'_> {
        // RFC mapping: DEFLATE (RFC 1951), sections 3.2.5 and 3.2.6 (symbols and fixed-code bit
        // costs).
        // Models valid literal or length/distance records in the implementation byte layout.
        pub closed spec fn valid_records(&self) -> bool {
            model::valid_records(model::records(self@, self@.len()))
        }

        // RFC mapping: DEFLATE (RFC 1951), sections 3.2.5 and 3.2.6 (symbols and fixed-code bit
        // costs).
        // Models the sum of fixed-Huffman encoded sizes for the buffered records.
        pub closed spec fn fixed_cost(&self) -> nat
            recommends self.valid_records(),
        {
            model::fixed_record_sum(model::records(self@, self@.len()))
        }

        // RFC mapping: DEFLATE (RFC 1951), sections 3.2.5 and 3.2.6 (symbols and fixed-code bit
        // costs).
        // Models the fixed-Huffman encoded size of one literal or length/distance record.
        pub closed spec fn record_cost(record: (u16, u8)) -> nat
            recommends record.0 <= 32768,
        {
            model::fixed_record_size(record)
        }
    }

    impl View for RecordIter<'_> {
        type V = Seq<u8>;
        // RFC mapping: DEFLATE (RFC 1951), sections 3.2.5 and 3.2.6 (symbols and fixed-code bit
        // costs).
        // Internal iterator view of the remaining record bytes.
        closed spec fn view(&self) -> Seq<u8> { self.remaining@ }
    }

    impl IteratorSpecImpl for RecordIter<'_> {
        // RFC mapping: DEFLATE (RFC 1951), sections 3.2.5 and 3.2.6 (symbols and fixed-code bit
        // costs).
        // Internal Verus iterator-law marker. It is not a wire-format requirement.
        open spec fn obeys_prophetic_iter_laws(&self) -> bool { true }

        #[verifier::prophetic]
        // RFC mapping: DEFLATE (RFC 1951), sections 3.2.5 and 3.2.6 (symbols and fixed-code bit
        // costs).
        // Internal iterator model of the remaining decoded symbol records.
        closed spec fn remaining(&self) -> Seq<Self::Item> {
            model::records(self@, self@.len())
        }

        #[verifier::prophetic]
        // RFC mapping: DEFLATE (RFC 1951), sections 3.2.5 and 3.2.6 (symbols and fixed-code bit
        // costs).
        // Internal iterator model: one successful item for each complete three-byte record.
        open spec fn produces(&self) -> Seq<bool> {
            Seq::new(self@.len() / 3, |_: int| true)
        }

        // RFC mapping: DEFLATE (RFC 1951), sections 3.2.5 and 3.2.6 (symbols and fixed-code bit
        // costs).
        // Internal iterator termination measure based on remaining byte count.
        open spec fn decrease(&self) -> Option<nat> { Some(self@.len()) }

        // RFC mapping: DEFLATE (RFC 1951), sections 3.2.5 and 3.2.6 (symbols and fixed-code bit
        // costs).
        // Internal indexed access to remaining symbol records, with None outside the record range.
        closed spec fn peek(&self, index: int) -> Option<Self::Item> {
            if 0 <= index < self@.len() / 3 {
                Some(model::records(self@, self@.len())[index])
            } else { None }
        }
    }
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result@ == bytes@,
        vstd::std_specs::iter::IteratorSpec::remaining(&result)
            == model::records(bytes@, bytes@.len()),
        result.valid_records() == model::valid_records(model::records(bytes@, bytes@.len())),
        result.valid_records() ==>
            result.fixed_cost() == model::fixed_record_sum(model::records(bytes@, bytes@.len())),
))]
pub(super) fn iter(bytes: &[u8]) -> RecordIter<'_> {
    RecordIter { remaining: bytes }
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl Iterator for RecordIter<'_> {
    type Item = (u16, u8);

    #[inline]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures old(self)@.len() < 3 ==> result.is_none() && final(self)@ == old(self)@,
            old(self)@.len() >= 3 ==> result.is_some()
                && final(self)@ == old(self)@.skip(3)
                && result.unwrap().0 as int == old(self)@[0] as int + 256 * old(self)@[1] as int
                && result.unwrap().1 == old(self)@[2],
            old(self).valid_records() ==> final(self).valid_records()
                && match result {
                    Some(record) => record.0 <= 32768 && 8 <= Self::record_cost(record) <= 31
                        && old(self).fixed_cost() == Self::record_cost(record) + final(self).fixed_cost(),
                    None => old(self).fixed_cost() == 0 && final(self).fixed_cost() == 0,
                },
    ))]
    fn next(&mut self) -> Option<Self::Item> {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost before = self@;
        }
        if self.remaining.len() < 3 {
            None
        } else {
            let value = record(&self.remaining[..3]);
            self.remaining = &self.remaining[3..];
            #[cfg(verus_keep_ghost)]
            proof! {
                assert(model::records(self@, self@.len())
                    =~= model::records(before, before.len()).skip(1));
                assert(Seq::new(self@.len() / 3, |_: int| true)
                    =~= Seq::new(before.len() / 3, |_: int| true).skip(1));
                if model::valid_records(model::records(before, before.len())) {
                    history::fixed_record_sum_head(model::records(before, before.len()));
                    history::fixed_record_bounds(value);
                }
            }
            Some(value)
        }
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result.0 == self@.len() / 3, result.1 == Some(result.0),
    ))]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let count = self.remaining.len() / 3;
        (count, Some(count))
    }

    #[inline]
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result == self@.len() / 3,
    ))]
    fn count(self) -> usize {
        self.remaining.len() / 3
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires bytes.len() == 3,
    ensures result.0 as int == bytes@[0] as int + 256 * bytes@[1] as int,
        result.1 == bytes@[2],
        model::records(bytes@, 3) == seq![result],
))]
pub(super) fn record(bytes: &[u8]) -> (u16, u8) {
    match *bytes {
        [dist_low, dist_high, lc] => {
            let record = (dist_low as u16 + 256 * dist_high as u16, lc);
            #[cfg(verus_keep_ghost)]
            proof! {
                assert(model::records(bytes@, 3) =~= seq![record]);
            }
            record
        }
        _ => unreachable!("chunks are exactly 3 elements wide"),
    }
}

#[inline(always)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires *old(filled) + 3 <= old(bytes).len(), *old(filled) % 3 == 0,
    ensures *final(filled) == *old(filled) + 3,
        final(bytes)@ == old(bytes)@.update(*old(filled) as int, (dist % 256) as u8)
            .update(*old(filled) as int + 1, (dist / 256) as u8)
            .update(*old(filled) as int + 2, len),
        model::records(final(bytes)@, *final(filled) as nat)
            == model::records(old(bytes)@, *old(filled) as nat).push((dist, len)),
        model::zero_tail(old(bytes)@, *old(filled) as nat)
            ==> model::zero_tail(final(bytes)@, *final(filled) as nat),
        dist <= 32768 && model::valid_records(model::records(old(bytes)@, *old(filled) as nat))
            ==> model::valid_records(model::records(final(bytes)@, *final(filled) as nat)),
))]
pub(super) fn matched(bytes: &mut [u8], filled: &mut usize, dist: u16, len: u8) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before = bytes@;
        let ghost start = *filled as nat;
    }
    let buf = &mut bytes[*filled..][..3];
    let packed = [dist as u8, (dist >> 8) as u8];
    // Copy both distance bytes together to avoid the Raptor Lake high-byte
    // register store erratum; do not replace this with separate byte stores.
    buf[..2].copy_from_slice(&packed);
    buf[2] = len;
    *filled += 3;
    #[cfg(verus_keep_ghost)]
    proof! {
        assert((dist as u8) as u16 == dist % 256 && (dist >> 8) as u8 as u16 == dist / 256)
            by(bit_vector);
        assert(bytes@ == before.update(start as int, (dist % 256) as u8)
            .update(start as int + 1, (dist / 256) as u8).update(start as int + 2, len));
        assert(start == 3 * (start / 3));
        assert(model::records(bytes@, *filled as nat)
            =~= model::records(before, start).push((dist, len)));
        history::valid_records_append(model::records(before, start), (dist, len));
    }
}

#[cfg(any(test, verus_keep_ghost))]
#[cfg_attr(verus_keep_ghost, verus_spec(
    ensures *final(filled) == 0, final(bytes).len() == old(bytes).len(),
        model::zero_tail(final(bytes)@, 0),
        model::records(final(bytes)@, 0) == Seq::<(u16, u8)>::empty(),
        model::valid_records(model::records(final(bytes)@, 0)),
))]
pub(super) fn reset(bytes: &mut [u8], filled: &mut usize) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before = bytes@;
    }
    let mut index = 0;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant index <= bytes.len(), bytes.len() == before.len(),
            forall|node: int| 0 <= node < index ==> #[trigger] bytes@[node] == 0,
            forall|node: int| index <= node < bytes.len() ==> #[trigger] bytes@[node] == before[node],
        decreases bytes.len() - index,
    ))]
    while index < bytes.len() {
        bytes[index] = 0;
        index += 1;
    }
    *filled = 0;
}

#[cfg_attr(verus_keep_ghost, verus_spec(
    requires *old(filled) + 3 <= old(bytes).len(), *old(filled) % 3 == 0,
        model::zero_tail(old(bytes)@, *old(filled) as nat),
    ensures *final(filled) == *old(filled) + 3,
        final(bytes)@ == old(bytes)@.update(*old(filled) as int + 2, byte),
        model::records(final(bytes)@, *final(filled) as nat)
            == model::records(old(bytes)@, *old(filled) as nat).push((0u16, byte)),
        model::zero_tail(final(bytes)@, *final(filled) as nat),
        model::valid_records(model::records(old(bytes)@, *old(filled) as nat))
            ==> model::valid_records(model::records(final(bytes)@, *final(filled) as nat)),
))]
pub(super) fn literal(bytes: &mut [u8], filled: &mut usize, byte: u8) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before = bytes@;
        let ghost start = *filled as nat;
    }
    bytes[*filled + 2] = byte;
    *filled += 3;
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(start == 3 * (start / 3));
        assert(model::records(bytes@, *filled as nat)
            =~= model::records(before, start).push((0u16, byte)));
        history::valid_records_append(model::records(before, start), (0u16, byte));
    }
}
