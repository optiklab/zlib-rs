use core::mem::MaybeUninit;
use vstd::prelude::*;

verus! {

// DEFLATE RFC 1951 section 3.1.1: Output-buffer helper bounding pending bytes and resetting an empty buffer's offset, not a wire rule.
pub open spec fn valid(out: usize, pending: usize, capacity: usize) -> bool {
    out as int + pending as int <= capacity as int
        && (pending == 0 ==> out == 0)
}

// DEFLATE RFC 1951 section 3.1.1: Output-buffer helper selecting pending encoded bytes, independent of their format validity.
pub open spec fn contents(storage: Seq<u8>, out: int, pending: int) -> Seq<u8> {
    storage.subrange(out, out + pending)
}

// DEFLATE RFC 1951 section 3.1.1: Output-buffer helper advancing the pending offset or resetting it after complete consumption.
pub open spec fn advanced_out(out: int, pending: int, amount: int) -> int {
    if amount == pending { 0 } else { out + amount }
}

// DEFLATE RFC 1951 section 3.1.1: Output-buffer helper replacing a byte range while preserving surrounding storage.
pub open spec fn write(storage: Seq<u8>, start: int, bytes: Seq<u8>) -> Seq<u8> {
    storage.take(start) + bytes + storage.skip(start + bytes.len())
}

// DEFLATE RFC 1951 section 3.1.1: Output-buffer helper relating pending bytes to initialized storage, not a wire requirement.
pub open spec fn initialized_contents(
    storage: Seq<MaybeUninit<u8>>, out: int, bytes: Seq<u8>,
) -> bool {
    0 <= out && out + bytes.len() <= storage.len()
        && forall|index: int| 0 <= index < bytes.len() ==>
            #[trigger] storage[out + index].mem_contents()
                == vstd::raw_ptr::MemContents::Init(bytes[index])
}

}
