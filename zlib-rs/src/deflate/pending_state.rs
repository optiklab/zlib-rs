#[cfg(verus_keep_ghost)]
use crate::{pending_proofs, pending_specs};
#[cfg(verus_keep_ghost)]
use core::mem::MaybeUninit;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline(always)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    ensures *final(out) == 0, *final(pending) == 0,
        forall|storage: Seq<MaybeUninit<u8>>|
            #[trigger] pending_specs::initialized_contents(
                storage, *final(out) as int, Seq::empty()),
))]
pub(super) fn reset(out: &mut usize, pending: &mut usize) {
    *pending = 0;
    *out = 0;
}

#[inline(always)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires out as int + pending as int <= capacity as int,
    ensures result as int == capacity as int - out as int - pending as int,
))]
pub(super) fn remaining(out: usize, pending: usize, capacity: usize) -> usize {
    capacity - (out + pending)
}

#[inline(always)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires amount <= *old(pending),
        *old(out) as int + *old(pending) as int <= usize::MAX as int,
    ensures
        *final(pending) as int == *old(pending) as int - amount as int,
        *final(out) as int == pending_specs::advanced_out(
            *old(out) as int, *old(pending) as int, amount as int),
        *final(out) as int + *final(pending) as int
            <= *old(out) as int + *old(pending) as int,
        *final(pending) == 0 ==> *final(out) == 0,
        forall|storage: Seq<u8>|
            *old(out) as int + *old(pending) as int <= storage.len()
            ==> #[trigger] pending_specs::contents(
                    storage, *final(out) as int, *final(pending) as int)
                == pending_specs::contents(storage, *old(out) as int, *old(pending) as int)
                    .skip(amount as int),
        forall|storage: Seq<MaybeUninit<u8>>, bytes: Seq<u8>|
            bytes.len() == *old(pending)
                && pending_specs::initialized_contents(storage, *old(out) as int, bytes)
            ==> #[trigger] pending_specs::initialized_contents(
                storage, *final(out) as int, bytes.skip(amount as int)),
))]
pub(super) fn advance(out: &mut usize, pending: &mut usize, amount: usize) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before_out = *out;
        let ghost before_pending = *pending;
    }
    *out = out.wrapping_add(amount);
    *pending -= amount;
    if *pending == 0 {
        *out = 0;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|storage: Seq<u8>|
            before_out as int + before_pending as int <= storage.len()
            implies #[trigger] pending_specs::contents(storage, *out as int, *pending as int)
                == pending_specs::contents(storage, before_out as int, before_pending as int)
                    .skip(amount as int) by {
            pending_proofs::advance_contents(storage, before_out as int, before_pending as int,
                amount as int, *out as int, *pending as int);
        }
        assert forall|storage: Seq<MaybeUninit<u8>>, bytes: Seq<u8>|
            bytes.len() == before_pending
                && pending_specs::initialized_contents(storage, before_out as int, bytes)
            implies #[trigger] pending_specs::initialized_contents(
                storage, *out as int, bytes.skip(amount as int)) by {
            pending_proofs::initialized_advance(
                storage, before_out as int, bytes, amount as int, *out as int);
        }
    }
}

#[inline(always)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires amount <= *old(pending),
    ensures
        *final(pending) as int == *old(pending) as int - amount as int,
        *final(out) == if amount == *old(pending) { 0 } else { *old(out) },
        *final(out) as int + *final(pending) as int
            <= *old(out) as int + *old(pending) as int,
        *final(pending) == 0 ==> *final(out) == 0,
        forall|storage: Seq<u8>|
            *old(out) as int + *old(pending) as int <= storage.len()
            ==> #[trigger] pending_specs::contents(
                    storage, *final(out) as int, *final(pending) as int)
                == pending_specs::contents(storage, *old(out) as int, *old(pending) as int)
                    .take(*old(pending) as int - amount as int),
        forall|storage: Seq<MaybeUninit<u8>>, bytes: Seq<u8>|
            bytes.len() == *old(pending)
                && pending_specs::initialized_contents(storage, *old(out) as int, bytes)
            ==> #[trigger] pending_specs::initialized_contents(
                storage, *final(out) as int, bytes.take(*final(pending) as int)),
))]
pub(super) fn rewind(out: &mut usize, pending: &mut usize, amount: usize) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before_out = *out;
        let ghost before_pending = *pending;
    }
    *pending -= amount;
    if *pending == 0 {
        *out = 0;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|storage: Seq<u8>|
            before_out as int + before_pending as int <= storage.len()
            implies #[trigger] pending_specs::contents(storage, *out as int, *pending as int)
                == pending_specs::contents(storage, before_out as int, before_pending as int)
                    .take(before_pending as int - amount as int) by {
            pending_proofs::rewind_contents(storage, before_out as int, before_pending as int,
                amount as int, *out as int, *pending as int);
        }
        assert forall|storage: Seq<MaybeUninit<u8>>, bytes: Seq<u8>|
            bytes.len() == before_pending
                && pending_specs::initialized_contents(storage, before_out as int, bytes)
            implies #[trigger] pending_specs::initialized_contents(
                storage, *out as int, bytes.take(*pending as int)) by {
            pending_proofs::initialized_rewind(
                storage, before_out as int, bytes, amount as int, *out as int);
        }
    }
}

#[inline(always)]
#[track_caller]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires pending_specs::valid(out, pending, capacity),
        out as int + pending as int + amount as int <= capacity as int,
    ensures result.0 as int == out as int + pending as int,
        result.1 as int == pending as int + amount as int,
        result.0 as int + amount as int <= capacity as int,
        pending_specs::valid(out, result.1, capacity),
        forall|storage: Seq<u8>, bytes: Seq<u8>|
            storage.len() == capacity && bytes.len() == amount
            ==> #[trigger] pending_specs::contents(
                    pending_specs::write(storage, result.0 as int, bytes),
                    out as int, result.1 as int)
                == pending_specs::contents(storage, out as int, pending as int) + bytes,
))]
pub(super) fn prepare_extend(
    out: usize,
    pending: usize,
    capacity: usize,
    amount: usize,
) -> (usize, usize) {
    assert!(
        remaining(out, pending, capacity) >= amount,
        "buf.len() must fit in remaining()"
    );
    let start = out + pending;
    let next_pending = pending + amount;
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|storage: Seq<u8>, bytes: Seq<u8>|
            storage.len() == capacity && bytes.len() == amount
            implies #[trigger] pending_specs::contents(
                    pending_specs::write(storage, start as int, bytes),
                    out as int, next_pending as int)
                == pending_specs::contents(storage, out as int, pending as int) + bytes by {
            pending_proofs::append_contents(storage, out as int, pending as int,
                bytes, start as int, next_pending as int);
        }
    }
    (start, next_pending)
}
