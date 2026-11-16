use crate::{
    literal_output_specs as output, match_copy_proofs, match_copy_specs as model,
    output_copy_proofs, output_copy_specs,
};
use core::mem::MaybeUninit;
use vstd::arithmetic::div_mod::{
    lemma_add_mod_noop_right, lemma_mod_bound, lemma_mod_sub_multiples_vanish, lemma_small_mod,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn repeated_with_prefix(prior: Seq<u8>, history: Seq<u8>, distance: nat, count: nat)
    requires 0 < distance <= history.len(),
    ensures model::repeated(prior + history, distance, count) == model::repeated(history, distance, count),
{
    assert forall|i: int| 0 <= i < count implies
        #[trigger] model::repeated(prior + history, distance, count)[i]
            == model::repeated(history, distance, count)[i] by {
        lemma_mod_bound(i, distance as int);
    }
    assert(model::repeated(prior + history, distance, count) =~= model::repeated(history, distance, count));
}

pub(crate) proof fn repeat_split(history: Seq<u8>, distance: nat, first: nat, second: nat)
    requires 0 < distance <= history.len(),
    ensures model::repeated(history, distance, first + second)
        == model::repeated(history, distance, first)
            + model::repeated(history + model::repeated(history, distance, first), distance, second),
{
    let prefix = model::repeated(history, distance, first);
    let suffix = model::repeated(history + prefix, distance, second);
    assert forall|i: int| 0 <= i < first + second implies
        #[trigger] model::repeated(history, distance, first + second)[i] == (prefix + suffix)[i] by {
        if i >= first {
            let j = i - first;
            lemma_mod_bound(j, distance as int);
            lemma_add_mod_noop_right(first as int, j, distance as int);
            let slot = first as int + j % (distance as int);
            if slot < distance {
                lemma_small_mod(slot as nat, distance);
                assert(suffix[j] == history[history.len() - distance + slot]);
            } else {
                lemma_mod_sub_multiples_vanish(slot, distance as int);
                assert(0 <= slot - distance < first);
                assert(suffix[j] == prefix[slot - distance]);
            }
        }
    }
    assert(model::repeated(history, distance, first + second) =~= prefix + suffix);
}

pub(crate) proof fn output_segment(
    before: Seq<MaybeUninit<u8>>, after: Seq<MaybeUninit<u8>>,
    current: nat, distance: nat, copied: nat, prior: Seq<u8>, history: Seq<u8>, produced: nat,
)
    requires 0 < distance <= history.len(),
        model::copy(before, after, current, distance, copied),
        prior + output::prefix(before, current) == history + model::repeated(history, distance, produced),
    ensures prior + output::prefix(after, current + copied)
        == history + model::repeated(history, distance, produced + copied),
{
    match_copy_proofs::output_bytes(before, after, current, distance, copied);
    repeated_with_prefix(prior, output::prefix(before, current), distance, copied);
    repeat_split(history, distance, produced, copied);
    vstd::seq_lib::lemma_concat_associative(
        prior, output::prefix(before, current),
        model::repeated(output::prefix(before, current), distance, copied));
    vstd::seq_lib::lemma_concat_associative(
        history, model::repeated(history, distance, produced),
        model::repeated(history + model::repeated(history, distance, produced), distance, copied));
}

pub(crate) proof fn mark_accounting(was: usize, before: usize, after: usize, copied: usize)
    requires before <= was, after as int + copied == before,
    ensures after <= was, was as int - after == was as int - before + copied,
        copied > 0 ==> was - after > was - before,
{
}

pub(crate) proof fn window_segment(
    before: Seq<MaybeUninit<u8>>, after: Seq<MaybeUninit<u8>>, source: Seq<MaybeUninit<u8>>,
    current: nat, distance: nat, prior: Seq<u8>, history: Seq<u8>, produced: nat,
)
    requires 0 < distance <= history.len(),
        output_copy_specs::copy(before, after, current, source),
        current < distance <= current + prior.len(), source.len() <= distance - current,
        output::prefix(source, source.len())
            == prior.subrange((prior.len() + current - distance) as int,
                (prior.len() + current - distance + source.len()) as int),
        prior + output::prefix(before, current) == history + model::repeated(history, distance, produced),
    ensures prior + output::prefix(after, current + source.len())
        == history + model::repeated(history, distance, produced + source.len()),
{
    output_copy_proofs::output_bytes(before, after, current, source);
    let full = prior + output::prefix(before, current);
    let bytes = output::prefix(source, source.len());
    assert forall|i: int| 0 <= i < source.len() implies
        #[trigger] bytes[i] == model::repeated(full, distance, source.len())[i] by {
        lemma_small_mod(i as nat, distance);
        assert(full[full.len() - distance + i] == prior[prior.len() + current - distance + i]);
    }
    assert(bytes =~= model::repeated(full, distance, source.len()));
    repeat_split(history, distance, produced, source.len());
    vstd::seq_lib::lemma_concat_associative(prior, output::prefix(before, current), bytes);
    vstd::seq_lib::lemma_concat_associative(
        history, model::repeated(history, distance, produced),
        model::repeated(history + model::repeated(history, distance, produced), distance, source.len()));
}

}
