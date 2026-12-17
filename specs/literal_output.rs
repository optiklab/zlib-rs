use core::mem::MaybeUninit;
use vstd::prelude::*;
use vstd::std_specs::maybe_uninit::MaybeUninitAdditionalSpecFns;

verus! {

// DEFLATE RFC 1951 section 3.2.3: Output-buffer helper requiring initialized bytes in the filled prefix, not an RFC storage rule.
pub(crate) open spec fn initialized(buffer: Seq<MaybeUninit<u8>>, filled: nat) -> bool {
    filled <= buffer.len()
        && forall|i: int| 0 <= i < filled ==> #[trigger] buffer[i].as_option().is_some()
}

// DEFLATE RFC 1951 section 3.2.3: Output-buffer helper exposing filled bytes, with a model-only zero fallback for uninitialized cells.
pub(crate) open spec fn prefix(buffer: Seq<MaybeUninit<u8>>, filled: nat) -> Seq<u8>
    recommends filled <= buffer.len(),
{
    Seq::new(filled, |i: int| match buffer[i].as_option() { Some(byte) => byte, None => 0 })
}

// RFC 1951 section 3.2.3: append exactly the literal byte.
// DEFLATE RFC 1951 section 3.2.3: Append one literal byte and preserve all other implementation buffer cells.
pub(crate) open spec fn write(
    before: Seq<MaybeUninit<u8>>, filled: nat, byte: u8,
    after: Seq<MaybeUninit<u8>>, final_filled: nat,
) -> bool {
    filled < before.len() && after.len() == before.len() && final_filled == filled + 1
        && after[filled as int].as_option() == Some(byte)
        && forall|i: int| 0 <= i < before.len() && i != filled ==> #[trigger] after[i] == before[i]
}

}
