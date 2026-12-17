use core::mem::MaybeUninit;

#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline(always)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires old(storage).len() == bytes.len(),
    ensures final(storage).len() == old(storage).len(),
        forall|index: int| 0 <= index < bytes.len() ==>
            #[trigger] final(storage)@[index].mem_contents()
                == vstd::raw_ptr::MemContents::Init(bytes@[index]),
))]
fn write(storage: &mut [MaybeUninit<u8>], bytes: &[u8]) {
    let mut index = 0;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant storage.len() == bytes.len(), index <= bytes.len(),
            forall|done: int| 0 <= done < index ==>
                #[trigger] storage@[done].mem_contents()
                    == vstd::raw_ptr::MemContents::Init(bytes@[done]),
        decreases bytes.len() - index,
    ))]
    while index < bytes.len() {
        storage[index].write(bytes[index]);
        index += 1;
    }
}

#[inline(always)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires start <= old(storage).len(),
        bytes.len() <= old(storage).len() - start,
    ensures final(storage).len() == old(storage).len(),
        crate::pending_specs::initialized_contents(final(storage)@, start as int, bytes@),
        forall|index: int| 0 <= index < old(storage).len() ==>
            #[trigger] final(storage)@[index].mem_contents()
                == if start <= index < start + bytes.len() {
                    vstd::raw_ptr::MemContents::Init(bytes@[index - start])
                } else {
                    old(storage)@[index].mem_contents()
                },
        forall|out: int, prefix: Seq<u8>|
            0 <= out && start == out + prefix.len()
                && crate::pending_specs::initialized_contents(old(storage)@, out, prefix) ==>
            #[trigger] crate::pending_specs::initialized_contents(
                final(storage)@, out, prefix + bytes@),
))]
pub(super) fn append(storage: &mut [MaybeUninit<u8>], start: usize, bytes: &[u8]) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost before = storage@;
    }

    write(&mut storage[start..][..bytes.len()], bytes);

    #[cfg(verus_keep_ghost)]
    proof! {
        crate::pending_proofs::initialized_append(
            before, storage@, start as int, Seq::empty(), bytes@, start as int);
        assert forall|out: int, prefix: Seq<u8>|
            0 <= out && start == out + prefix.len()
                && crate::pending_specs::initialized_contents(before, out, prefix) implies
            #[trigger] crate::pending_specs::initialized_contents(
                storage@, out, prefix + bytes@) by {
            crate::pending_proofs::initialized_append(
                before, storage@, out, prefix, bytes@, start as int);
        }
    }
}

#[inline(always)]
#[track_caller]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires crate::pending_specs::valid(out, *old(pending), old(storage).len()),
        out as int + *old(pending) as int + bytes.len() <= old(storage).len(),
    ensures final(storage).len() == old(storage).len(),
        *final(pending) as int == *old(pending) as int + bytes.len(),
        crate::pending_specs::valid(out, *final(pending), final(storage).len()),
        crate::pending_specs::initialized_contents(
            final(storage)@, out as int + *old(pending) as int, bytes@),
        forall|index: int| 0 <= index < old(storage).len() ==>
            #[trigger] final(storage)@[index].mem_contents()
                == if out as int + *old(pending) as int <= index
                    < out as int + *old(pending) as int + bytes.len() {
                    vstd::raw_ptr::MemContents::Init(
                        bytes@[index - out as int - *old(pending) as int])
                } else {
                    old(storage)@[index].mem_contents()
                },
        forall|prefix: Seq<u8>| prefix.len() == *old(pending)
            && crate::pending_specs::initialized_contents(old(storage)@, out as int, prefix) ==>
            #[trigger] crate::pending_specs::initialized_contents(
                final(storage)@, out as int, prefix + bytes@),
))]
pub(super) fn extend(
    storage: &mut [MaybeUninit<u8>],
    out: usize,
    pending: &mut usize,
    bytes: &[u8],
) {
    let (start, next_pending) =
        super::pending_state::prepare_extend(out, *pending, storage.len(), bytes.len());
    append(storage, start, bytes);
    *pending = next_pending;
}
