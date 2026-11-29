use core::mem::MaybeUninit;

#[cfg(verus_keep_ghost)]
use crate::{pending_specs as pending_model, stored_block_specs as model};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures model::lengths(length as nat, result.0@, result.1@),
))]
pub(super) fn lengths(length: u16) -> ([u8; 2], [u8; 2]) {
    let first = [length as u8, (length >> 8) as u8];
    let complement = !length;
    let second = [complement as u8, (complement >> 8) as u8];
    #[cfg(verus_keep_ghost)]
    proof! {
        assert((length as u8) as int + 256 * ((length >> 8) as u8) as int == length as int
            && (complement as u8) as int + 256 * ((complement >> 8) as u8) as int
                + length as int == 65535)
            by (bit_vector) requires complement == !length;
    }
    (first, second)
}

#[cfg_attr(verus_keep_ghost, verus_spec(
    requires bytes.len() <= 65535,
        pending_model::valid(out, *old(pending), old(storage).len()),
        out as int + *old(pending) as int + 4 + bytes.len() <= old(storage).len(),
    ensures final(storage).len() == old(storage).len(),
        *final(pending) == *old(pending) + 4 + bytes.len(),
        pending_model::valid(out, *final(pending), final(storage).len()),
        forall|index: int| 0 <= index < old(storage).len()
            && (index < out as int + *old(pending) as int
                || out as int + *final(pending) as int <= index) ==>
            #[trigger] final(storage)@[index].mem_contents()
                == old(storage)@[index].mem_contents(),
        exists|wire: Seq<u8>| #[trigger] model::body(wire, bytes@)
            && crate::stored_start_specs::outcome(crate::bit_specs::input_bits(wire), 0)
                == crate::stored_start::StoredOutcome::Length(bytes.len())
            && crate::stored_length_specs::decode(
                (wire[0] as u32) | (wire[1] as u32) << 8
                    | (wire[2] as u32) << 16 | (wire[3] as u32) << 24) == Some(bytes.len())
            && pending_model::initialized_contents(
                final(storage)@, out as int + *old(pending) as int, wire)
            && (forall|prefix: Seq<u8>| prefix.len() == *old(pending)
                && pending_model::initialized_contents(old(storage)@, out as int, prefix) ==>
                #[trigger] pending_model::initialized_contents(
                    final(storage)@, out as int, prefix + wire)),
))]
pub(super) fn emit(
    storage: &mut [MaybeUninit<u8>],
    out: usize,
    pending: &mut usize,
    bytes: &[u8],
    #[cfg(feature = "ZLIB_DEBUG")] compressed: &mut usize,
    #[cfg(feature = "ZLIB_DEBUG")] sent: &mut usize,
) {
    let length = bytes.len() as u16;
    let (first, second) = lengths(length);
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost initial_storage = storage@;
        let ghost initial_pending = *pending;
    }
    super::pending_storage::extend(storage, out, pending, &first);
    super::pending_storage::extend(storage, out, pending, &second);
    #[cfg(feature = "ZLIB_DEBUG")]
    {
        *compressed += 32;
        *sent += 32;
    }
    if length > 0 {
        super::pending_storage::extend(storage, out, pending, bytes);
        #[cfg(feature = "ZLIB_DEBUG")]
        {
            *compressed += (length << 3) as usize;
            *sent += (length << 3) as usize;
        }
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        let wire = first@ + second@ + bytes@;
        assert(wire.take(2) =~= first@);
        assert(wire.subrange(2, 4) =~= second@);
        assert(wire.skip(4) =~= bytes@);
        assert(model::body(wire, bytes@));
        crate::stored_block_proofs::body_decode(wire, bytes@);
        crate::stored_start_proofs::emitted_body(wire, bytes@);
        assert(pending_model::initialized_contents(
            storage@, out as int + initial_pending as int, wire));
        assert forall|prefix: Seq<u8>| prefix.len() == initial_pending
            && pending_model::initialized_contents(initial_storage, out as int, prefix) implies
            #[trigger] pending_model::initialized_contents(storage@, out as int, prefix + wire) by {
            assert((prefix + first@) + second@ + bytes@ =~= prefix + wire);
        }
    }
}
