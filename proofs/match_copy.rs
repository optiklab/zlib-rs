use crate::{literal_output_specs as output, match_copy_specs as model};
use core::mem::MaybeUninit;
use vstd::arithmetic::div_mod::{lemma_mod_bound, lemma_mod_sub_multiples_vanish, lemma_small_mod};
use vstd::prelude::*;
use vstd::std_specs::maybe_uninit::MaybeUninitAdditionalSpecFns;

verus! {

pub(crate) proof fn storage_frame(
    before: Seq<MaybeUninit<u8>>, after: Seq<MaybeUninit<u8>>,
    current: nat, distance: nat, length: nat,
)
    requires model::copy(before, after, current, distance, length),
    ensures after.take(current as int) == before.take(current as int),
        after.skip((current + length) as int) == before.skip((current + length) as int),
{
    assert(after.take(current as int) =~= before.take(current as int));
    assert(after.skip((current + length) as int) =~= before.skip((current + length) as int));
}

pub(crate) proof fn source_cell(
    before: Seq<MaybeUninit<u8>>, buffer: Seq<MaybeUninit<u8>>,
    current: nat, distance: nat, produced: nat,
)
    requires model::copy(before, buffer, current, distance, produced),
        current + produced < buffer.len(),
    ensures buffer[current - distance + produced]
        == before[current - distance + (produced as int) % (distance as int)],
{
    if produced < distance {
        lemma_small_mod(produced, distance);
    } else {
        lemma_mod_sub_multiples_vanish(produced as int, distance as int);
    }
}

pub(crate) proof fn step(
    before: Seq<MaybeUninit<u8>>, previous: Seq<MaybeUninit<u8>>, after: Seq<MaybeUninit<u8>>,
    current: nat, distance: nat, produced: nat,
)
    requires model::copy(before, previous, current, distance, produced),
        current + produced < previous.len(),
        after == previous.update((current + produced) as int, previous[current - distance + produced]),
    ensures model::copy(before, after, current, distance, produced + 1),
{
    source_cell(before, previous, current, distance, produced);
    assert forall|i: int| 0 <= i < after.len() implies #[trigger] after[i] ==
        if current <= i < current + produced + 1 {
            before[current - distance + (i - current) % (distance as int)]
        } else { before[i] } by {
        if i != current + produced {
            assert(after[i] == previous[i]);
        }
    }
}

pub(crate) proof fn output_bytes(
    before: Seq<MaybeUninit<u8>>, after: Seq<MaybeUninit<u8>>,
    current: nat, distance: nat, length: nat,
)
    requires model::copy(before, after, current, distance, length),
    ensures output::prefix(after, current + length)
        == output::prefix(before, current) + model::repeated(output::prefix(before, current), distance, length),
        output::initialized(before, current) ==> output::initialized(after, current + length),
{
    assert forall|i: int| 0 <= i < current + length implies
        #[trigger] output::prefix(after, current + length)[i]
            == (output::prefix(before, current)
                + model::repeated(output::prefix(before, current), distance, length))[i] by {
        if i >= current {
            lemma_mod_bound(i - current, distance as int);
        }
    }
    assert(output::prefix(after, current + length)
        =~= output::prefix(before, current) + model::repeated(output::prefix(before, current), distance, length));
    if output::initialized(before, current) {
        assert forall|i: int| 0 <= i < current + length implies
            #[trigger] after[i].as_option().is_some() by {
            if i >= current {
                lemma_mod_bound(i - current, distance as int);
                assert(before[current - distance + (i - current) % (distance as int)].as_option().is_some());
            }
        }
    }
}

pub(crate) proof fn rfc_step(history: Seq<u8>, distance: nat, length: nat, produced: nat)
    requires 0 < distance <= history.len(), produced < length,
    ensures model::repeated(history, distance, length)[produced as int]
        == (history + model::repeated(history, distance, length).take(produced as int))
            [history.len() + produced - distance],
{
    lemma_mod_bound(produced as int, distance as int);
    if produced < distance {
        lemma_small_mod(produced, distance);
    } else {
        lemma_mod_sub_multiples_vanish(produced as int, distance as int);
    }
}

}
