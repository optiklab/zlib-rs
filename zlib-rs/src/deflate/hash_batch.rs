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
// Internal hash invariant: every nonzero link points to an earlier input position.
pub open spec fn past(values: Seq<u16>, position: int) -> bool {
    forall|i: int| 0 <= i < values.len() ==>
        #[trigger] values[i] == 0 || (values[i] as int) < position
}

// RFC mapping: DEFLATE (RFC 1951), section 4 (non-normative hash-chain search guidance).
// Internal hash input: assembles four bytes into a little-endian word. This hash is not an RFC
// requirement.
pub open spec fn word(bytes: Seq<u8>, position: int) -> int {
    bytes[position] as int + 256 * bytes[position + 1] as int
        + 65536 * bytes[position + 2] as int + 16777216 * bytes[position + 3] as int
}

#[verifier::opaque]
// RFC mapping: DEFLATE (RFC 1951), section 4 (non-normative hash-chain search guidance).
// Internal model of a batch of multiplicative-hash insertions into head and link arrays.
pub open spec fn prefix(
    bytes: Seq<u8>, position: int, mask: usize,
    heads: Seq<u16>, links: Seq<u16>, count: nat,
) -> (Seq<u16>, Seq<u16>)
    decreases count,
{
    if count == 0 {
        (heads, links)
    } else {
        let before = prefix(bytes, position, mask, heads, links, (count - 1) as nat);
        let current = position + count - 1;
        let hash = ((word(bytes, current) * 2654435761) % 4294967296) / 65536;
        let previous = before.0[hash];
        if previous == current as u16 {
            before
        } else {
            (before.0.update(hash, current as u16),
                before.1.update((current as usize & mask) as int, previous))
        }
    }
}

pub proof fn prefix_split(
    bytes: Seq<u8>, position: int, mask: usize,
    heads: Seq<u16>, links: Seq<u16>, left: nat, right: nat,
)
    ensures prefix(bytes, position, mask, heads, links, left + right)
        == prefix(bytes, position + left, mask,
            prefix(bytes, position, mask, heads, links, left).0,
            prefix(bytes, position, mask, heads, links, left).1, right),
    decreases right,
{
    reveal(prefix);
    if right > 0 {
        prefix_split(bytes, position, mask, heads, links, left, (right - 1) as nat);
    }
}

pub proof fn prefix_positions(
    bytes: Seq<u8>, position: int, mask: usize,
    heads: Seq<u16>, links: Seq<u16>, count: nat,
)
    requires 0 <= position, position + count <= 65536,
        count == 0 || position + count + 3 <= bytes.len(),
        heads.len() == 65536, mask < links.len(),
        past(heads, position), past(links, position),
    ensures
        prefix(bytes, position, mask, heads, links, count).0.len() == heads.len(),
        prefix(bytes, position, mask, heads, links, count).1.len() == links.len(),
        past(prefix(bytes, position, mask, heads, links, count).0, position + count),
        past(prefix(bytes, position, mask, heads, links, count).1, position + count),
    decreases count,
{
    reveal(prefix);
    reveal(past);
    if count > 0 {
        prefix_positions(bytes, position, mask, heads, links, (count - 1) as nat);
        let before = prefix(bytes, position, mask, heads, links, (count - 1) as nat);
        let current = position + count - 1;
        let hash = ((word(bytes, current) * 2654435761) % 4294967296) / 65536;
        let offset = current as usize;
        let index = offset & mask;
        assert(index <= mask) by (bit_vector)
            requires index == offset & mask;
        assert(0 <= hash < 65536);
        assert(current as u16 as int == current);
        let next = prefix(bytes, position, mask, heads, links, count);
        assert forall|i: int| 0 <= i < next.0.len() implies
            #[trigger] next.0[i] == 0 || (next.0[i] as int) < position + count by {
            assert(before.0[i] == 0 || (before.0[i] as int) < current);
        }
        assert forall|i: int| 0 <= i < next.1.len() implies
            #[trigger] next.1[i] == 0 || (next.1[i] as int) < position + count by {
            assert(before.1[i] == 0 || (before.1[i] as int) < current);
            assert(before.0[hash] == 0 || (before.0[hash] as int) < current);
        }
    }
}
}

#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires window.valid(), window.storage_initialized(),
        window.capacity_spec() <= 65536, position <= window.capacity_spec(),
        count <= usize::MAX - 3,
        old(head).valid(), old(prev).valid(), mask < old(prev).capacity_spec(),
    ensures result as int == if window.capacity_spec() - position >= 3 {
            vstd::math::min(count as int, window.capacity_spec() - position - 3)
        } else { 0int },
        final(head).valid(), final(prev).valid(),
        final(head).pointer_spec() == old(head).pointer_spec(),
        final(prev).pointer_spec() == old(prev).pointer_spec(),
        final(prev).capacity_spec() == old(prev).capacity_spec(),
        final(head).released() == old(head).released(),
        final(prev).released() == old(prev).released(),
        final(head).owns_storage() == old(head).owns_storage(),
        final(prev).owns_storage() == old(prev).owns_storage(),
        (final(head).values(), final(prev).values()) == prefix(
            window.values(), position as int, mask,
            old(head).values(), old(prev).values(), result as nat),
        past(old(head).values(), position as int) && past(old(prev).values(), position as int)
            ==> past(final(head).values(), position as int + result)
                && past(final(prev).values(), position as int + result),
))]
pub(super) fn standard(
    window: &Window<'_>,
    head: &mut HashHead<'_, 65536>,
    prev: &mut HashChain<'_>,
    position: usize,
    count: usize,
    mask: usize,
) -> usize {
    let available = window.filled()[position..].len();
    let length = core::cmp::min(available, count + 3);
    let total = length.saturating_sub(3);
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost initial_heads = head.values();
        let ghost initial_links = prev.values();
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        head.storage_values();
        prev.storage_values();
        assert(prefix(window.values(), position as int, mask,
            initial_heads, initial_links, 0) == (initial_heads, initial_links)) by {
            reveal(prefix);
        }
    }
    let mut i = 0;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant
            window.valid(), window.storage_initialized(),
            window.values().len() == window.capacity_spec(),
            window.capacity_spec() <= 65536, position <= window.capacity_spec(),
            total > 0 ==> position + total + 3 <= window.capacity_spec(),
            i <= total,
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
            (head.values(), prev.values()) == prefix(
                window.values(), position as int, mask, initial_heads, initial_links, i as nat),
        decreases total - i,
    ))]
    while i < total {
        let current = position + i;
        let value = super::hash_input::standard_value(window, current);
        super::hash_insert::insert_standard(head, prev, current, mask, value);
        #[cfg(verus_keep_ghost)]
        proof! {
            head.storage_values();
            prev.storage_values();
            let next = prefix(
                window.values(), position as int, mask, initial_heads, initial_links, (i + 1) as nat);
            assert((head.values(), prev.values()) == next) by {
                reveal(prefix);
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
                initial_heads, initial_links, total as nat);
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_batch_matches_window_iteration_and_collision_frames() {
        for (bits, position, count) in [
            (8, 0, 0),
            (8, 0, 512),
            (8, 37, 2),
            (8, 505, 2),
            (8, 508, 20),
            (8, 509, 20),
            (8, 512, 20),
            (15, 65531, 5),
        ] {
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
                let input = &original[position + 1..capacity + 1];
                let input = &input[..input.len().min(count + 3)];
                let mut expected_count = 0;
                for (i, bytes) in input.windows(4).enumerate() {
                    let current = position as u16 + i as u16;
                    let value = u32::from_le_bytes(bytes.try_into().unwrap());
                    let hash = ((u64::from(value) * 2654435761 % (1u64 << 32)) / 65536) as usize;
                    let previous = expected_heads[hash + 1];
                    if previous != current {
                        expected_heads[hash + 1] = current;
                        expected_links[(current as usize & 255) + 1] = previous;
                    }
                    expected_count += 1;
                }
                {
                    let window = unsafe { Window::from_raw_parts(bytes.as_mut_ptr().add(1), bits) };
                    let mut head =
                        unsafe { HashHead::<65536>::from_ptr(heads.as_mut_ptr().add(1).cast()) };
                    let mut prev =
                        unsafe { HashChain::from_raw_parts(links.as_mut_ptr().add(1), 256) };
                    assert_eq!(
                        standard(&window, &mut head, &mut prev, position, count, 255),
                        expected_count
                    );
                }
                assert_eq!(heads, expected_heads);
                assert_eq!(links, expected_links);
                assert_eq!(bytes, original);
            }
        }
    }
}
