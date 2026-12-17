#![forbid(unsafe_code)]

use core::mem::MaybeUninit;

#[cfg(verus_keep_ghost)]
use crate::literal_output_specs as output;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::maybe_uninit::MaybeUninitAdditionalSpecFns;

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result <= left, result <= free, result <= available,
        result == if left <= free && left <= available { left }
            else if free <= available { free } else { available },
        result == 0 <==> left == 0 || free == 0 || available == 0,
))]
pub(crate) fn amount(left: usize, free: usize, available: usize) -> usize {
    let count = Ord::min(left, free);
    Ord::min(count, available)
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires *old(filled) <= old(buffer).len(),
    ensures result.0 <= left, result.0 <= input.len(),
        result.0 <= old(buffer).len() - *old(filled),
        result.0 as int == if left <= old(buffer).len() - *old(filled) && left <= input.len() { left as int }
            else if old(buffer).len() - *old(filled) <= input.len() {
                old(buffer).len() - *old(filled)
            } else { input.len() as int },
        result.0 == 0 <==> left == 0 || *old(filled) == old(buffer).len() || input.len() == 0,
        result.1 as int == left as int - result.0 as int,
        result.0 > 0 ==> result.1 < left,
        *final(filled) as int == *old(filled) as int + result.0 as int,
        final(buffer).len() == old(buffer).len(),
        final(buffer)@.take(*old(filled) as int) == old(buffer)@.take(*old(filled) as int),
        final(buffer)@.skip(*final(filled) as int) == old(buffer)@.skip(*final(filled) as int),
        output::prefix(final(buffer)@, *final(filled) as nat)
            == output::prefix(old(buffer)@, *old(filled) as nat) + input@.take(result.0 as int),
        output::initialized(old(buffer)@, *old(filled) as nat) ==>
            output::initialized(final(buffer)@, *final(filled) as nat),
))]
pub(crate) fn transfer(
    buffer: &mut [MaybeUninit<u8>],
    filled: &mut usize,
    input: &[u8],
    left: usize,
) -> (usize, usize) {
    let copy = amount(left, buffer.len() - *filled, input.len());
    let remaining = append(buffer, filled, &input[..copy], left);
    (copy, remaining)
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires *old(filled) <= old(buffer).len(),
        bytes.len() <= old(buffer).len() - *old(filled), bytes.len() <= left,
    ensures result == left - bytes.len(),
        *final(filled) as int == *old(filled) as int + bytes.len(),
        *final(filled) as int + result as int == *old(filled) as int + left as int,
        final(buffer).len() == old(buffer).len(),
        final(buffer)@.take(*old(filled) as int) == old(buffer)@.take(*old(filled) as int),
        final(buffer)@.skip(*final(filled) as int) == old(buffer)@.skip(*final(filled) as int),
        forall|index: int| *old(filled) <= index < *final(filled) ==>
            #[trigger] final(buffer)@[index].as_option() == Some(bytes@[index - *old(filled) as int]),
        output::prefix(final(buffer)@, *final(filled) as nat)
            == output::prefix(old(buffer)@, *old(filled) as nat) + bytes@,
        output::initialized(old(buffer)@, *old(filled) as nat) ==>
            output::initialized(final(buffer)@, *final(filled) as nat),
))]
pub(crate) fn append(
    buffer: &mut [MaybeUninit<u8>],
    filled: &mut usize,
    bytes: &[u8],
    left: usize,
) -> usize {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost initial_buffer = buffer@;
        let ghost initial_filled = *filled;
    }
    let mut index = 0;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant index <= bytes.len(), bytes.len() <= left,
            buffer.len() == initial_buffer.len(),
            initial_filled == *old(filled), initial_buffer == old(buffer)@,
            initial_filled + bytes.len() <= buffer.len(),
            *filled as int == initial_filled as int + index,
            buffer@.take(initial_filled as int) == initial_buffer.take(initial_filled as int),
            forall|tail: int| *filled <= tail < buffer.len() ==>
                #[trigger] buffer@[tail] == initial_buffer[tail],
            forall|done: int| initial_filled <= done < *filled ==>
                #[trigger] buffer@[done].as_option() == Some(bytes@[done - initial_filled as int]),
            output::prefix(buffer@, *filled as nat)
                == output::prefix(initial_buffer, initial_filled as nat) + bytes@.take(index as int),
            output::initialized(initial_buffer, initial_filled as nat) ==>
                output::initialized(buffer@, *filled as nat),
        decreases bytes.len() - index,
    ))]
    while index < bytes.len() {
        super::literal_output::push(buffer, filled, bytes[index]);
        index += 1;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(buffer@.skip(*filled as int) =~= initial_buffer.skip(*filled as int));
    }
    left - bytes.len()
}
