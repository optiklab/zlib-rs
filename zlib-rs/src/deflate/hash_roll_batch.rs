#[cfg(verus_keep_ghost)]
use super::hash_batch::past;
use super::tree_parameters::STD_MIN_MATCH;
#[cfg(not(verus_keep_ghost))]
use super::window::Window;
use super::{hash_chain::HashChain, hash_head::HashHead};
#[cfg(verus_keep_ghost)]
use crate::encoder_window_owned::Window;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg(verus_keep_ghost)]
verus! {
#[verifier::opaque]
// RFC mapping: DEFLATE (RFC 1951), section 4 (non-normative hash-chain search guidance).
// Internal model of rolling-hash batch insertion, including the final rolling-hash value.
pub(crate) open spec fn prefix(
    bytes: Seq<u8>, position: int, mask: usize,
    heads: Seq<u16>, links: Seq<u16>, history: u32, count: nat,
) -> (Seq<u16>, Seq<u16>, u32)
    decreases count,
{
    if count == 0 {
        (heads, links, history)
    } else {
        let before = prefix(bytes, position, mask, heads, links, history, (count - 1) as nat);
        let current = position + count - 1;
        let hash = ((before.2 << 5u32)
            ^ bytes[current + STD_MIN_MATCH - 1] as u32) & 32767u32;
        let previous = before.0[hash as int];
        if previous == current as u16 {
            (before.0, before.1, hash)
        } else {
            (before.0.update(hash as int, current as u16),
                before.1.update((current as usize & mask) as int, previous), hash)
        }
    }
}

pub(crate) proof fn prefix_split(
    bytes: Seq<u8>, position: int, mask: usize,
    heads: Seq<u16>, links: Seq<u16>, history: u32, left: nat, right: nat,
)
    ensures prefix(bytes, position, mask, heads, links, history, left + right)
        == prefix(bytes, position + left, mask,
            prefix(bytes, position, mask, heads, links, history, left).0,
            prefix(bytes, position, mask, heads, links, history, left).1,
            prefix(bytes, position, mask, heads, links, history, left).2, right),
    decreases right,
{
    reveal(prefix);
    if right > 0 {
        prefix_split(bytes, position, mask, heads, links, history, left, (right - 1) as nat);
    }
}

pub(crate) proof fn prefix_positions(
    bytes: Seq<u8>, position: int, mask: usize,
    heads: Seq<u16>, links: Seq<u16>, history: u32, count: nat,
)
    requires 0 <= position, position + count <= 65536,
        position + count + STD_MIN_MATCH - 1 <= bytes.len(),
        heads.len() == 65536, mask < links.len(),
        past(heads, position), past(links, position),
    ensures
        prefix(bytes, position, mask, heads, links, history, count).0.len() == heads.len(),
        prefix(bytes, position, mask, heads, links, history, count).1.len() == links.len(),
        past(prefix(bytes, position, mask, heads, links, history, count).0, position + count),
        past(prefix(bytes, position, mask, heads, links, history, count).1, position + count),
    decreases count,
{
    reveal(prefix);
    reveal(past);
    if count > 0 {
        prefix_positions(bytes, position, mask, heads, links, history, (count - 1) as nat);
        let before = prefix(bytes, position, mask, heads, links, history, (count - 1) as nat);
        let current = position + count - 1;
        let previous_history = before.2;
        let byte = bytes[current + STD_MIN_MATCH - 1] as u32;
        let hash = ((previous_history << 5u32) ^ byte) & 32767u32;
        assert(hash < 32768u32) by (bit_vector)
            requires hash == ((previous_history << 5u32) ^ byte) & 32767u32;
        let offset = current as usize;
        let index = offset & mask;
        assert(index <= mask) by (bit_vector)
            requires index == offset & mask;
        assert(current as u16 as int == current);
        let next = prefix(bytes, position, mask, heads, links, history, count);
        assert forall|i: int| 0 <= i < next.0.len() implies
            #[trigger] next.0[i] == 0 || (next.0[i] as int) < position + count by {
            assert(before.0[i] == 0 || (before.0[i] as int) < current);
        }
        assert forall|i: int| 0 <= i < next.1.len() implies
            #[trigger] next.1[i] == 0 || (next.1[i] as int) < position + count by {
            assert(before.1[i] == 0 || (before.1[i] as int) < current);
            assert(before.0[hash as int] == 0 || (before.0[hash as int] as int) < current);
        }
    }
}
}

#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires window.valid(), window.storage_initialized(),
        window.capacity_spec() <= 65536,
        position as int + count + STD_MIN_MATCH - 1 <= window.capacity_spec(),
        old(head).valid(), old(prev).valid(), mask < old(prev).capacity_spec(),
    ensures final(head).valid(), final(prev).valid(),
        final(head).pointer_spec() == old(head).pointer_spec(),
        final(prev).pointer_spec() == old(prev).pointer_spec(),
        final(prev).capacity_spec() == old(prev).capacity_spec(),
        final(head).released() == old(head).released(),
        final(prev).released() == old(prev).released(),
        final(head).owns_storage() == old(head).owns_storage(),
        final(prev).owns_storage() == old(prev).owns_storage(),
        count > 0 ==> *final(history) < 32768,
        (final(head).values(), final(prev).values(), *final(history)) == prefix(
            window.values(), position as int, mask,
            old(head).values(), old(prev).values(), *old(history), count as nat),
        past(old(head).values(), position as int) && past(old(prev).values(), position as int)
            ==> past(final(head).values(), position as int + count)
                && past(final(prev).values(), position as int + count),
))]
pub(super) fn insert(
    window: &Window<'_>,
    head: &mut HashHead<'_, 65536>,
    prev: &mut HashChain<'_>,
    history: &mut u32,
    position: usize,
    count: usize,
    mask: usize,
) {
    let input = &window.filled()[position + STD_MIN_MATCH - 1..][..count];
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost initial_heads = head.values();
        let ghost initial_links = prev.values();
        let ghost initial_history = *history;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        head.storage_values();
        prev.storage_values();
        assert(prefix(window.values(), position as int, mask,
            initial_heads, initial_links, initial_history, 0)
            == (initial_heads, initial_links, initial_history)) by {
            reveal(prefix);
        }
    }
    let mut i = 0;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant
            window.valid(), window.storage_initialized(),
            window.capacity_spec() <= 65536,
            window.values().len() == window.capacity_spec(),
            position as int + count + STD_MIN_MATCH - 1 <= window.capacity_spec(),
            input@ == window.values().subrange(
                position as int + STD_MIN_MATCH - 1,
                position as int + count + STD_MIN_MATCH - 1),
            input.len() == count, i <= count,
            i > 0 ==> *history < 32768,
            head.valid(), prev.valid(), mask < prev.capacity_spec(),
            head.pointer_spec() == old(head).pointer_spec(),
            prev.pointer_spec() == old(prev).pointer_spec(),
            prev.capacity_spec() == old(prev).capacity_spec(),
            head.released() == old(head).released(),
            prev.released() == old(prev).released(),
            head.owns_storage() == old(head).owns_storage(),
            prev.owns_storage() == old(prev).owns_storage(),
            head.values().len() == 65536,
            prev.values().len() == prev.capacity_spec(),
            initial_heads.len() == 65536, mask < initial_links.len(),
            (head.values(), prev.values(), *history) == prefix(
                window.values(), position as int, mask,
                initial_heads, initial_links, initial_history, i as nat),
        decreases count - i,
    ))]
    while i < count {
        let current = position + i;
        let value = input[i] as u32;
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(value == window.values()[current as int + STD_MIN_MATCH - 1] as u32);
        }
        super::hash_insert::insert_rolling(head, prev, history, current, mask, value);
        #[cfg(verus_keep_ghost)]
        proof! {
            head.storage_values();
            prev.storage_values();
            let next = prefix(
                window.values(), position as int, mask,
                initial_heads, initial_links, initial_history, (i + 1) as nat);
            assert((head.values(), prev.values(), *history) == next) by {
                reveal(prefix);
                assert(*history == next.2);
                assert(head.values() =~= next.0);
                assert(prev.values() =~= next.1);
            }
        }
        i += 1;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        if past(initial_heads, position as int) && past(initial_links, position as int) {
            prefix_positions(window.values(), position as int, mask,
                initial_heads, initial_links, initial_history, count as nat);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rolling_batch_preserves_recurrence_input_and_canaries() {
        for (bits, position, count) in [
            (8, 0, 0),
            (8, 0, 510),
            (8, 37, 2),
            (8, 509, 1),
            (8, 510, 0),
            (15, 65533, 1),
        ] {
            for initial in [0u32, 32767, u32::MAX] {
                for repeated in [false, true] {
                    let capacity = 2usize << bits;
                    let mut bytes: Vec<u8> = (0..capacity + 2)
                        .map(|i| if repeated { 0 } else { (i * 131) as u8 })
                        .collect();
                    let original = bytes.clone();
                    let mut heads = vec![37u16; 65538];
                    let mut links = vec![73u16; 258];
                    let mut expected_heads = heads.clone();
                    let mut expected_links = links.clone();
                    let mut history = initial;
                    let mut expected_history = u64::from(initial);
                    let start = position + STD_MIN_MATCH;
                    for (i, &byte) in original[start..start + count].iter().enumerate() {
                        let current = position as u16 + i as u16;
                        expected_history = ((expected_history * 32) ^ u64::from(byte)) % 32768;
                        let hash = expected_history as usize;
                        let previous = expected_heads[hash + 1];
                        if previous != current {
                            expected_heads[hash + 1] = current;
                            expected_links[(current as usize & 255) + 1] = previous;
                        }
                    }
                    {
                        let window =
                            unsafe { Window::from_raw_parts(bytes.as_mut_ptr().add(1), bits) };
                        let mut head = unsafe {
                            HashHead::<65536>::from_ptr(heads.as_mut_ptr().add(1).cast())
                        };
                        let mut prev =
                            unsafe { HashChain::from_raw_parts(links.as_mut_ptr().add(1), 256) };
                        insert(
                            &window,
                            &mut head,
                            &mut prev,
                            &mut history,
                            position,
                            count,
                            255,
                        );
                    }
                    assert_eq!(u64::from(history), expected_history);
                    assert_eq!(heads, expected_heads);
                    assert_eq!(links, expected_links);
                    assert_eq!(bytes, original);
                }
            }
        }
    }
}
