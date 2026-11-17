use vstd::prelude::*;

verus! {

pub open spec fn valid(out: usize, pending: usize, capacity: usize) -> bool {
    out as int + pending as int <= capacity as int
        && (pending == 0 ==> out == 0)
}

pub open spec fn contents(storage: Seq<u8>, out: int, pending: int) -> Seq<u8> {
    storage.subrange(out, out + pending)
}

pub open spec fn write(storage: Seq<u8>, start: int, bytes: Seq<u8>) -> Seq<u8> {
    storage.take(start) + bytes + storage.skip(start + bytes.len())
}

}
