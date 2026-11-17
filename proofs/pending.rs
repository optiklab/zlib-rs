use crate::pending_specs::{contents, write};
use vstd::prelude::*;

verus! {

pub proof fn advance_contents(
    storage: Seq<u8>, out: int, pending: int, amount: int,
    next_out: int, next_pending: int,
)
    requires
        0 <= out, 0 <= amount <= pending, out + pending <= storage.len(),
        next_pending == pending - amount,
        next_out == if amount == pending { 0 } else { out + amount },
    ensures
        contents(storage, next_out, next_pending)
            == contents(storage, out, pending).skip(amount),
{
    assert(contents(storage, next_out, next_pending)
        =~= contents(storage, out, pending).skip(amount));
}

pub proof fn rewind_contents(
    storage: Seq<u8>, out: int, pending: int, amount: int,
    next_out: int, next_pending: int,
)
    requires
        0 <= out, 0 <= amount <= pending, out + pending <= storage.len(),
        next_pending == pending - amount,
        next_out == if amount == pending { 0 } else { out },
    ensures
        contents(storage, next_out, next_pending)
            == contents(storage, out, pending).take(pending - amount),
{
    assert(contents(storage, next_out, next_pending)
        =~= contents(storage, out, pending).take(pending - amount));
}

pub proof fn append_contents(
    storage: Seq<u8>, out: int, pending: int, bytes: Seq<u8>,
    start: int, next_pending: int,
)
    requires
        0 <= out, 0 <= pending,
        start == out + pending,
        next_pending == pending + bytes.len(),
        start + bytes.len() <= storage.len(),
    ensures
        write(storage, start, bytes).len() == storage.len(),
        contents(write(storage, start, bytes), out, next_pending)
            == contents(storage, out, pending) + bytes,
        write(storage, start, bytes).take(start) == storage.take(start),
        write(storage, start, bytes).skip(start + bytes.len())
            == storage.skip(start + bytes.len()),
{
    let updated = write(storage, start, bytes);
    assert(contents(updated, out, next_pending)
        =~= contents(storage, out, pending) + bytes);
    assert(updated.take(start) =~= storage.take(start));
    assert(updated.skip(start + bytes.len()) =~= storage.skip(start + bytes.len()));
}

}
