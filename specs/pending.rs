use core::mem::MaybeUninit;
use vstd::prelude::*;

verus! {

pub open spec fn valid(out: usize, pending: usize, capacity: usize) -> bool {
    out as int + pending as int <= capacity as int
        && (pending == 0 ==> out == 0)
}

pub open spec fn contents(storage: Seq<u8>, out: int, pending: int) -> Seq<u8> {
    storage.subrange(out, out + pending)
}

pub open spec fn advanced_out(out: int, pending: int, amount: int) -> int {
    if amount == pending { 0 } else { out + amount }
}

pub open spec fn write(storage: Seq<u8>, start: int, bytes: Seq<u8>) -> Seq<u8> {
    storage.take(start) + bytes + storage.skip(start + bytes.len())
}

pub open spec fn initialized_contents(
    storage: Seq<MaybeUninit<u8>>, out: int, bytes: Seq<u8>,
) -> bool {
    0 <= out && out + bytes.len() <= storage.len()
        && forall|index: int| 0 <= index < bytes.len() ==>
            #[trigger] storage[out + index].mem_contents()
                == vstd::raw_ptr::MemContents::Init(bytes[index])
}

}
