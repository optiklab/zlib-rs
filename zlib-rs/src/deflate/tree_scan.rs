#[cfg(verus_keep_ghost)]
use crate::{
    encoder_heap_initial_proofs as frequency_lemmas, encoder_heap_initial_specs as frequency,
    encoder_scan_frequency_proofs as bounds, encoder_tree_cursor_proofs as cursor_lemmas,
    encoder_tree_cursor_specs as cursor_model, encoder_tree_run_proofs as run_lemmas,
    encoder_tree_run_specs as runs,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::{tree_cursor, tree_run, Value};

/// Repeat the previous bit length 3-6 times (2 extra bits).
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(super) const REP_3_6: usize = 16;
/// Repeat a zero length 3-10 times (3 extra bits).
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(super) const REPZ_3_10: usize = 17;
/// Repeat a zero length 11-138 times (7 extra bits).
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(super) const REPZ_11_138: usize = 18;

#[cfg_attr(verus_keep_ghost, verus_spec(
    requires 19 <= old(bl_tree).len(), frequency::frequency_sum(old(bl_tree)@, 19) == 0,
        literal_max < 286, literal_max + 1 < old(literal).len(),
        distance_max < 30, distance_max + 1 < old(distance).len(),
        forall|node: int| 0 <= node <= literal_max ==> #[trigger] old(literal)@[node].b <= 15,
        forall|node: int| 0 <= node <= distance_max ==> #[trigger] old(distance)@[node].b <= 15,
    ensures final(bl_tree).len() == old(bl_tree).len(),
        frequency::frequency_sum(final(bl_tree)@, 19) <= literal_max + distance_max + 2,
        frequency::frequency_sum(final(bl_tree)@, 19) <= 316,
        forall|node: int| 0 <= node <= literal_max && #[trigger] old(literal)@[node].b > 0 ==>
            exists|symbol: int| 1 <= symbol <= 15 && #[trigger] final(bl_tree)@[symbol].a > 0,
        exists|tokens: Seq<(nat, nat)>| #[trigger] runs::scanned(
            runs::lengths(old(literal)@, (literal_max + 1) as nat)
                + runs::lengths(old(distance)@, (distance_max + 1) as nat),
            old(bl_tree)@, final(bl_tree)@, tokens),
        exists|schedules: (Seq<int>, Seq<int>)| #[trigger] cursor_model::scanned_pair(
            runs::lengths(old(literal)@, (literal_max + 1) as nat),
            runs::lengths(old(distance)@, (distance_max + 1) as nat),
            old(bl_tree)@, final(bl_tree)@, schedules),
        forall|node: int| 0 <= node < 19 ==> #[trigger] final(bl_tree)@[node].a <= 316
            && final(bl_tree)@[node].a * 15 <= u16::MAX,
        forall|node: int| 0 <= node < old(bl_tree).len() ==>
            (#[trigger] final(bl_tree)@[node]).b == old(bl_tree)@[node].b
                && final(bl_tree)@[node].a >= old(bl_tree)@[node].a,
        forall|node: int| 19 <= node < old(bl_tree).len() ==> #[trigger] final(bl_tree)@[node].a == old(bl_tree)@[node].a,
        final(literal).len() == old(literal).len(), final(distance).len() == old(distance).len(),
        final(literal)@[literal_max as int + 1].b == u16::MAX,
        final(distance)@[distance_max as int + 1].b == u16::MAX,
        forall|node: int| 0 <= node < old(literal).len() ==> #[trigger] final(literal)@[node].a == old(literal)@[node].a,
        forall|node: int| 0 <= node < old(distance).len() ==> #[trigger] final(distance)@[node].a == old(distance)@[node].a,
        forall|node: int| 0 <= node < old(literal).len() && node != literal_max + 1 ==>
            #[trigger] final(literal)@[node].b == old(literal)@[node].b,
        forall|node: int| 0 <= node < old(distance).len() && node != distance_max + 1 ==>
            #[trigger] final(distance)@[node].b == old(distance)@[node].b,
))]
pub(super) fn both(
    bl_tree: &mut [Value],
    literal: &mut [Value],
    distance: &mut [Value],
    literal_max: usize,
    distance_max: usize,
) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before = bl_tree@;
        let ghost literal_before = literal@;
        let ghost left = runs::lengths(literal@, (literal_max + 1) as nat);
        let ghost right = runs::lengths(distance@, (distance_max + 1) as nat);
    }
    scan(bl_tree, literal, literal_max);
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost middle = bl_tree@;
        let ghost left_ends = choose|ends: Seq<int>| cursor_model::scanned(left, before, middle, ends);
        let ghost left_tokens = cursor_model::tokens(left, 0, left_ends);
    }
    scan(bl_tree, distance, distance_max);
    #[cfg(verus_keep_ghost)]
    proof! {
        let right_ends = choose|ends: Seq<int>| cursor_model::scanned(right, middle, bl_tree@, ends);
        let right_tokens = cursor_model::tokens(right, 0, right_ends);
        run_lemmas::scans_compose(left, right, before, middle, bl_tree@, left_tokens, right_tokens);
        assert(cursor_model::scanned_pair(left, right, before, bl_tree@, (left_ends, right_ends)));
        assert forall|node: int| 0 <= node <= literal_max && #[trigger] literal_before[node].b > 0 implies
            exists|symbol: int| 1 <= symbol <= 15 && #[trigger] bl_tree@[symbol].a > 0 by {
            assert(left[node] == literal_before[node].b);
            let symbol = choose|symbol: int| 1 <= symbol <= 15 && #[trigger] middle[symbol].a > 0;
            assert(bl_tree@[symbol].a >= middle[symbol].a);
        }
        assert forall|node: int| 0 <= node < 19 implies #[trigger] bl_tree@[node].a <= 316
            && bl_tree@[node].a * 15 <= u16::MAX by {
            bounds::entry_bound(bl_tree@, 19, node);
        }
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(
    requires 19 <= old(tree).len(), node < 19,
        frequency::frequency_sum(old(tree)@, 19) + amount <= u16::MAX,
    ensures final(tree).len() == old(tree).len(),
        final(tree)@[node as int].a == old(tree)@[node as int].a + amount,
        frequency::frequency_sum(final(tree)@, 19) == frequency::frequency_sum(old(tree)@, 19) + amount,
        forall|index: int| 0 <= index < old(tree).len() ==>
            (#[trigger] final(tree)@[index]).b == old(tree)@[index].b
                && final(tree)@[index].a >= old(tree)@[index].a,
        forall|index: int| 0 <= index < old(tree).len() && index != node ==>
            #[trigger] final(tree)@[index].a == old(tree)@[index].a,
))]
fn increment(tree: &mut [Value], node: usize, amount: u16) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before = tree@;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        bounds::entry_bound(tree@, 19, node as int);
    }
    tree[node].a += amount;
    #[cfg(verus_keep_ghost)]
    proof! {
        frequency_lemmas::frequency_update(before, tree@, 19, node as int);
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(
    requires 19 <= old(tree).len(), runs::valid(run),
        frequency::frequency_sum(old(tree)@, 19) + runs::tokens(run).len() <= u16::MAX,
    ensures final(tree).len() == old(tree).len(),
        frequency::frequency_sum(final(tree)@, 19)
            == frequency::frequency_sum(old(tree)@, 19) + runs::tokens(run).len(),
        forall|node: int| 0 <= node < 19 ==> #[trigger] final(tree)@[node].a
            == old(tree)@[node].a + runs::occurrences(runs::tokens(run), node as nat),
        forall|node: int| 0 <= node < old(tree).len() ==>
            (#[trigger] final(tree)@[node]).b == old(tree)@[node].b
                && final(tree)@[node].a >= old(tree)@[node].a,
        forall|node: int| 19 <= node < old(tree).len() ==> #[trigger] final(tree)@[node].a == old(tree)@[node].a,
))]
fn record(tree: &mut [Value], run: tree_run::Run) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before = tree@;
    }
    match run {
        tree_run::Run::Literals { value, count } => {
            increment(tree, value as usize, count);
            #[cfg(verus_keep_ghost)]
            proof! {
                assert forall|node: int| 0 <= node < 19 implies #[trigger] tree@[node].a
                    == before[node].a + runs::occurrences(runs::tokens(run), node as nat) by {
                    run_lemmas::literal_occurrences(value, count as nat, node as nat);
                }
            }
        }
        tree_run::Run::Previous { value, first, .. } => {
            if first {
                increment(tree, value as usize, 1);
            }
            increment(tree, REP_3_6, 1);
            #[cfg(verus_keep_ghost)]
            proof! {
                reveal_with_fuel(runs::occurrences, 3);
            }
        }
        tree_run::Run::ZeroShort { .. } => {
            increment(tree, REPZ_3_10, 1);
        }
        tree_run::Run::ZeroLong { .. } => {
            increment(tree, REPZ_11_138, 1);
        }
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        reveal_with_fuel(runs::occurrences, 3);
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(
    requires max_code < 288, max_code + 1 < old(tree).len(), 19 <= old(bl_tree).len(),
        forall|node: int| 0 <= node <= max_code ==> #[trigger] old(tree)@[node].b <= 15,
        frequency::frequency_sum(old(bl_tree)@, 19) + max_code + 1 <= u16::MAX,
    ensures final(tree).len() == old(tree).len(), final(bl_tree).len() == old(bl_tree).len(),
        final(tree)@[max_code as int + 1].b == u16::MAX,
        forall|node: int| 0 <= node < old(tree).len() ==> #[trigger] final(tree)@[node].a == old(tree)@[node].a,
        forall|node: int| 0 <= node < old(tree).len() && node != max_code + 1 ==>
            #[trigger] final(tree)@[node].b == old(tree)@[node].b,
        frequency::frequency_sum(final(bl_tree)@, 19) <= frequency::frequency_sum(old(bl_tree)@, 19) + max_code + 1,
        forall|node: int| 0 <= node <= max_code && #[trigger] old(tree)@[node].b > 0 ==>
            exists|symbol: int| 1 <= symbol <= 15 && #[trigger] final(bl_tree)@[symbol].a > 0,
        exists|tokens: Seq<(nat, nat)>| #[trigger] runs::scanned(
            runs::lengths(old(tree)@, (max_code + 1) as nat), old(bl_tree)@, final(bl_tree)@, tokens),
        exists|ends: Seq<int>| #[trigger] cursor_model::scanned(
            runs::lengths(old(tree)@, (max_code + 1) as nat), old(bl_tree)@, final(bl_tree)@, ends),
        forall|node: int| 0 <= node < old(bl_tree).len() ==>
            (#[trigger] final(bl_tree)@[node]).b == old(bl_tree)@[node].b
                && final(bl_tree)@[node].a >= old(bl_tree)@[node].a,
        forall|node: int| 19 <= node < old(bl_tree).len() ==> #[trigger] final(bl_tree)@[node].a == old(bl_tree)@[node].a,
))]
pub(super) fn scan(bl_tree: &mut [Value], tree: &mut [Value], max_code: usize) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost original = bl_tree@;
        let ghost input_tree = tree@;
        let ghost initial = frequency::frequency_sum(bl_tree@, 19);
        let ghost values = runs::lengths(tree@, (max_code + 1) as nat);
        let ghost mut emitted: Seq<(nat, nat)> = Seq::empty();
        let ghost mut ends: Seq<int> = Seq::empty();
    }
    let mut prevlen = -1isize;
    tree[max_code + 1].b = u16::MAX;
    let mut n = 0;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant n <= max_code + 1, max_code < 288, max_code + 1 < tree.len(),
            bl_tree.len() == original.len(), 19 <= bl_tree.len(),
            forall|node: int| 0 <= node <= max_code ==> #[trigger] tree@[node].b <= 15,
            values.len() == max_code + 1,
            forall|node: int| 0 <= node <= max_code ==> #[trigger] tree@[node].b == values[node],
            tree@[max_code as int + 1].b == u16::MAX,
            prevlen == if n == 0 { -1int } else { values[n as int - 1] as int },
            runs::expand(Seq::empty(), emitted) == Some(values.take(n as int)),
            cursor_model::trace(values, 0, n as int, ends),
            emitted == cursor_model::tokens(values, 0, ends),
            forall|node: int| 0 <= node < 19 ==> #[trigger] bl_tree@[node].a
                == original[node].a + runs::occurrences(emitted, node as nat),
            initial + max_code + 1 <= u16::MAX,
            frequency::frequency_sum(bl_tree@, 19) <= initial + n,
            forall|node: int| 0 <= node < original.len() ==>
                (#[trigger] bl_tree@[node]).b == original[node].b && bl_tree@[node].a >= original[node].a,
            forall|node: int| 19 <= node < original.len() ==> #[trigger] bl_tree@[node].a == original[node].a,
        decreases max_code + 1 - n,
    ))]
    while n <= max_code {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost before = bl_tree@;
            let ghost start = n as int;
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(runs::lengths(tree@, (max_code + 1) as nat) =~= values);
            assert(runs::lengths(tree@, n as nat) =~= values.take(n as int));
        }
        let run = tree_cursor::next(tree, max_code, &mut n, &mut prevlen);
        record(bl_tree, run);
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(runs::lengths(tree@, n as nat) =~= values.take(n as int));
            run_lemmas::expand_concat(Seq::empty(), emitted, runs::tokens(run));
            cursor_lemmas::append_boundary(values, 0, start, ends, n as int);
            cursor_lemmas::append_tokens(values, 0, start, ends, n as int);
            assert forall|node: int| 0 <= node < 19 implies #[trigger] bl_tree@[node].a
                == original[node].a + runs::occurrences(emitted + runs::tokens(run), node as nat) by {
                run_lemmas::occurrences_concat(emitted, runs::tokens(run), node as nat);
                assert(before[node].a == original[node].a + runs::occurrences(emitted, node as nat));
            }
            emitted = emitted + runs::tokens(run);
            ends = ends.push(n as int);
            assert forall|node: int| 0 <= node < original.len() implies
                #[trigger] bl_tree@[node].b == original[node].b && bl_tree@[node].a >= original[node].a by {
                assert(before[node].b == original[node].b && before[node].a >= original[node].a);
                assert(bl_tree@[node].b == before[node].b && bl_tree@[node].a >= before[node].a);
            }
        }
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(values.take(n as int) =~= values);
        assert(runs::scanned(values, original, bl_tree@, emitted));
        assert(cursor_model::scanned(values, original, bl_tree@, ends));
        assert forall|node: int| 0 <= node <= max_code && #[trigger] input_tree[node].b > 0 implies
            exists|symbol: int| 1 <= symbol <= 15 && #[trigger] bl_tree@[symbol].a > 0 by {
            assert(values[node] == input_tree[node].b);
            run_lemmas::positive_literal(emitted, values, node);
            let symbol = choose|symbol: nat| 1 <= symbol <= 15
                && #[trigger] runs::occurrences(emitted, symbol) > 0;
            assert(bl_tree@[symbol as int].a > 0);
        }
    }
}
