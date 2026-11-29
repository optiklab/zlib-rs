use crate::pending_specs::{advanced_out, contents, initialized_contents, write};
use core::mem::MaybeUninit;
use vstd::prelude::*;

verus! {

pub proof fn initialized_byte(
    storage: Seq<MaybeUninit<u8>>, out: int, bytes: Seq<u8>, index: int,
)
    requires initialized_contents(storage, out, bytes), 0 <= index < bytes.len(),
    ensures 0 <= out + index < storage.len(),
        storage[out + index].mem_contents() == vstd::raw_ptr::MemContents::Init(bytes[index]),
{
}

pub proof fn initialized_append(
    before: Seq<MaybeUninit<u8>>, after: Seq<MaybeUninit<u8>>,
    out: int, prefix: Seq<u8>, bytes: Seq<u8>, start: int,
)
    requires
        before.len() == after.len(),
        initialized_contents(before, out, prefix),
        start == out + prefix.len(),
        start + bytes.len() <= before.len(),
        forall|index: int| 0 <= index < before.len() ==>
            #[trigger] after[index].mem_contents()
                == if start <= index < start + bytes.len() {
                    vstd::raw_ptr::MemContents::Init(bytes[index - start])
                } else {
                    before[index].mem_contents()
                },
    ensures initialized_contents(after, out, prefix + bytes),
{
    assert forall|index: int| 0 <= index < (prefix + bytes).len() implies
        #[trigger] after[out + index].mem_contents()
            == vstd::raw_ptr::MemContents::Init((prefix + bytes)[index]) by {
        if index < prefix.len() {
            initialized_byte(before, out, prefix, index);
            assert((prefix + bytes)[index] == prefix[index]);
        } else {
            assert((prefix + bytes)[index] == bytes[index - prefix.len()]);
        }
    }
}

pub proof fn initialized_advance(
    storage: Seq<MaybeUninit<u8>>, out: int, bytes: Seq<u8>, amount: int,
    next_out: int,
)
    requires initialized_contents(storage, out, bytes),
        0 <= amount <= bytes.len(),
        next_out == advanced_out(out, bytes.len() as int, amount),
    ensures initialized_contents(storage, next_out, bytes.skip(amount)),
{
    assert forall|index: int| 0 <= index < bytes.skip(amount).len() implies
        #[trigger] storage[next_out + index].mem_contents()
            == vstd::raw_ptr::MemContents::Init(bytes.skip(amount)[index]) by {
        initialized_byte(storage, out, bytes, amount + index);
        assert(bytes.skip(amount)[index] == bytes[amount + index]);
    }
}

pub proof fn initialized_rewind(
    storage: Seq<MaybeUninit<u8>>, out: int, bytes: Seq<u8>, amount: int,
    next_out: int,
)
    requires initialized_contents(storage, out, bytes),
        0 <= amount <= bytes.len(),
        next_out == if amount == bytes.len() { 0 } else { out },
    ensures initialized_contents(storage, next_out, bytes.take(bytes.len() - amount)),
{
    assert forall|index: int| 0 <= index < bytes.len() - amount implies
        #[trigger] storage[next_out + index].mem_contents()
            == vstd::raw_ptr::MemContents::Init(bytes.take(bytes.len() - amount)[index]) by {
        initialized_byte(storage, out, bytes, index);
        assert(bytes.take(bytes.len() - amount)[index] == bytes[index]);
    }
}

pub proof fn initialized_join(
    before: Seq<MaybeUninit<u8>>, after: Seq<MaybeUninit<u8>>,
    out: int, prefix: Seq<u8>, bytes: Seq<u8>,
)
    requires before.len() == after.len(),
        initialized_contents(before, out, prefix),
        initialized_contents(after, out + prefix.len(), bytes),
        forall|index: int| 0 <= index < before.len()
            && (index < out + prefix.len() || out + prefix.len() + bytes.len() <= index) ==>
            #[trigger] after[index].mem_contents() == before[index].mem_contents(),
    ensures initialized_contents(after, out, prefix + bytes),
{
    let start = out + prefix.len();
    assert forall|index: int| 0 <= index < before.len() implies
        #[trigger] after[index].mem_contents()
            == if start <= index < start + bytes.len() {
                vstd::raw_ptr::MemContents::Init(bytes[index - start])
            } else { before[index].mem_contents() } by {
        if start <= index < start + bytes.len() {
            initialized_byte(after, start, bytes, index - start);
        }
    }
    initialized_append(before, after, out, prefix, bytes, start);
}

pub proof fn advance_contents(
    storage: Seq<u8>, out: int, pending: int, amount: int,
    next_out: int, next_pending: int,
)
    requires
        0 <= out, 0 <= amount <= pending, out + pending <= storage.len(),
        next_pending == pending - amount,
        next_out == advanced_out(out, pending, amount),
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
