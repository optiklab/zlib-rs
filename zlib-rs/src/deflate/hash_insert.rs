use super::{hash_chain::HashChain, hash_head::HashHead};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires old(head).valid(), old(prev).valid(), mask < old(prev).capacity_spec(),
    ensures final(head).valid(), final(prev).valid(),
        final(head).pointer_spec() == old(head).pointer_spec(),
        final(prev).pointer_spec() == old(prev).pointer_spec(),
        final(prev).capacity_spec() == old(prev).capacity_spec(),
        final(head).released() == old(head).released(),
        final(prev).released() == old(prev).released(),
        final(head).owns_storage() == old(head).owns_storage(),
        final(prev).owns_storage() == old(prev).owns_storage(),
        result == old(head).values()[((value as int * 2654435761) % 4294967296) / 65536],
        forall|i: int| 0 <= i < 65536 ==> #[trigger] final(head).values()[i] ==
            if result != position as u16 && i == ((value as int * 2654435761) % 4294967296) / 65536 {
                position as u16
            } else { old(head).values()[i] },
        forall|i: int| 0 <= i < old(prev).capacity_spec() ==> #[trigger] final(prev).values()[i] ==
            if result != position as u16 && i == (position & mask) {
                result
            } else { old(prev).values()[i] },
))]
pub(super) fn insert_standard(
    head: &mut HashHead<'_, 65536>,
    prev: &mut HashChain<'_>,
    position: usize,
    mask: usize,
    value: u32,
) -> u16 {
    let hash = super::hash_value::standard_index(value) as usize;
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(position & mask <= mask) by (bit_vector);
    }
    insert(head, prev, hash, position & mask, position as u16)
}

#[inline]
#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires old(head).valid(), old(prev).valid(), mask < old(prev).capacity_spec(),
    ensures final(head).valid(), final(prev).valid(),
        final(head).pointer_spec() == old(head).pointer_spec(),
        final(prev).pointer_spec() == old(prev).pointer_spec(),
        final(prev).capacity_spec() == old(prev).capacity_spec(),
        final(head).released() == old(head).released(),
        final(prev).released() == old(prev).released(),
        final(head).owns_storage() == old(head).owns_storage(),
        final(prev).owns_storage() == old(prev).owns_storage(),
        *final(history) == ((*old(history) << 5u32) ^ value) & 32767u32,
        *final(history) < 32768,
        result == old(head).values()[*final(history) as int],
        forall|i: int| 0 <= i < 65536 ==> #[trigger] final(head).values()[i] ==
            if result != position as u16 && i == *final(history) {
                position as u16
            } else { old(head).values()[i] },
        forall|i: int| 0 <= i < old(prev).capacity_spec() ==> #[trigger] final(prev).values()[i] ==
            if result != position as u16 && i == (position & mask) {
                result
            } else { old(prev).values()[i] },
))]
pub(super) fn insert_rolling(
    head: &mut HashHead<'_, 65536>,
    prev: &mut HashChain<'_>,
    history: &mut u32,
    position: usize,
    mask: usize,
    value: u32,
) -> u16 {
    *history = super::hash_value::rolling_index(*history, value);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(position & mask <= mask) by (bit_vector);
    }
    insert(
        head,
        prev,
        *history as usize,
        position & mask,
        position as u16,
    )
}

#[inline]
#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires old(head).valid(), old(prev).valid(),
        hash < N, index < old(prev).capacity_spec(),
    ensures final(head).valid(), final(prev).valid(),
        final(head).pointer_spec() == old(head).pointer_spec(),
        final(prev).pointer_spec() == old(prev).pointer_spec(),
        final(prev).capacity_spec() == old(prev).capacity_spec(),
        final(head).released() == old(head).released(),
        final(prev).released() == old(prev).released(),
        final(head).owns_storage() == old(head).owns_storage(),
        final(prev).owns_storage() == old(prev).owns_storage(),
        result == old(head).values()[hash as int],
        forall|i: int| 0 <= i < N ==> #[trigger] final(head).values()[i] ==
            if result != position && i == hash { position } else { old(head).values()[i] },
        forall|i: int| 0 <= i < old(prev).capacity_spec() ==> #[trigger] final(prev).values()[i] ==
            if result != position && i == index { result } else { old(prev).values()[i] },
))]
pub(super) fn insert<const N: usize>(
    head: &mut HashHead<'_, N>,
    prev: &mut HashChain<'_>,
    hash: usize,
    index: usize,
    position: u16,
) -> u16 {
    let previous = head.as_slice()[hash];
    if previous != position {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost inserted_heads;
            let ghost inserted_links;
        }
        {
            let links = prev.as_mut_slice();
            links[index] = previous;
            #[cfg(verus_keep_ghost)]
            proof! { inserted_links = links@; }
        }
        {
            let heads = head.as_mut_slice();
            heads[hash] = position;
            #[cfg(verus_keep_ghost)]
            proof! { inserted_heads = heads@; }
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            head.storage_values();
            prev.storage_values();
            assert forall|i: int| 0 <= i < N implies
                head.values()[i] == inserted_heads[i] by {
                assert(head.contents()[i] == vstd::raw_ptr::MemContents::Init(inserted_heads[i]));
            }
            assert forall|i: int| 0 <= i < prev.capacity_spec() implies
                prev.values()[i] == inserted_links[i] by {
                assert(prev.contents()[i] == vstd::raw_ptr::MemContents::Init(inserted_links[i]));
            }
            assert(head.values() =~= inserted_heads);
            assert(prev.values() =~= inserted_links);
        }
    }
    previous
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owned_tables_survive_return_batches_and_consuming_recovery() {
        use super::super::{hash_batch, hash_roll_batch, window::Window};

        type Owners = (
            Window<'static>,
            HashHead<'static, 65536>,
            HashChain<'static>,
        );

        fn allocate(bits: usize) -> Owners {
            let capacity = 1usize << bits;
            let input: Box<[u8]> = (0..2 * capacity).map(|i| (i * 73 + 17) as u8).collect();
            let heads = vec![0u16; 65536].into_boxed_slice();
            let links = vec![0u16; capacity].into_boxed_slice();
            unsafe {
                (
                    Window::from_raw_parts(Box::into_raw(input) as *mut u8, bits),
                    HashHead::from_ptr(Box::into_raw(heads) as *mut [u16; 65536]),
                    HashChain::from_raw_parts(Box::into_raw(links) as *mut u16, capacity),
                )
            }
        }

        fn resume(
            owners: &mut Owners,
            history: &mut u32,
            position: usize,
            count: usize,
            rolling: bool,
        ) {
            let mask = owners.2.len() - 1;
            if rolling {
                hash_roll_batch::insert(
                    &owners.0,
                    &mut owners.1,
                    &mut owners.2,
                    history,
                    position,
                    count,
                    mask,
                );
            } else {
                assert_eq!(
                    hash_batch::standard(
                        &owners.0,
                        &mut owners.1,
                        &mut owners.2,
                        position,
                        count,
                        mask,
                    ),
                    count
                );
            }
        }

        for bits in 8..=15 {
            for rolling in [false, true] {
                let mut owners = allocate(bits);
                let input = owners.0.filled().to_vec();
                let mut expected_heads = vec![0u16; 65536];
                let mut expected_links = vec![0u16; 1usize << bits];
                let mut expected_history = u32::MAX;
                let mut history = u32::MAX;
                let mut position = 0;
                for request in [0, 1, 16, usize::MAX, 0, 2] {
                    let count = request.min(input.len() - position - 3);
                    resume(&mut owners, &mut history, position, count, rolling);
                    for current in position..position + count {
                        let hash = if rolling {
                            expected_history =
                                ((expected_history << 5) ^ u32::from(input[current + 2])) & 32767;
                            expected_history as usize
                        } else {
                            let word =
                                u32::from_le_bytes(input[current..current + 4].try_into().unwrap());
                            (word.wrapping_mul(2654435761) >> 16) as usize
                        };
                        let previous = expected_heads[hash];
                        if previous != current as u16 {
                            expected_links[current & ((1usize << bits) - 1)] = previous;
                            expected_heads[hash] = current as u16;
                        }
                    }
                    position += count;
                    assert_eq!(owners.1.as_slice(), expected_heads);
                    assert_eq!(owners.2.as_slice(), expected_links);
                    assert_eq!(history, expected_history);
                    assert_eq!(owners.0.filled(), input);
                }
                let (window_ptr, window_len) = owners.0.into_owned_raw_parts();
                let (head_ptr, head_len) = owners.1.into_owned_raw_parts();
                let (prev_ptr, prev_len) = owners.2.into_owned_raw_parts();
                unsafe {
                    let window =
                        Box::from_raw(core::ptr::slice_from_raw_parts_mut(window_ptr, window_len));
                    let head =
                        Box::from_raw(core::ptr::slice_from_raw_parts_mut(head_ptr, head_len));
                    let prev =
                        Box::from_raw(core::ptr::slice_from_raw_parts_mut(prev_ptr, prev_len));
                    assert_eq!(&*window, input);
                    assert_eq!(&*head, expected_heads);
                    assert_eq!(&*prev, expected_links);
                }
            }
        }
    }

    #[test]
    fn rolling_insertion_preserves_history_and_storage_frames() {
        for initial in [0u32, 32767, u32::MAX] {
            for value in [0u32, 255, u32::MAX] {
                let mut heads = vec![37u16; 65538];
                let mut links = vec![73u16; 258];
                let mut history = initial;
                let hash = (((u64::from(initial) * 32) ^ u64::from(value)) % 32768) as usize;
                {
                    let mut head =
                        unsafe { HashHead::<65536>::from_ptr(heads.as_mut_ptr().add(1).cast()) };
                    let mut prev =
                        unsafe { HashChain::from_raw_parts(links.as_mut_ptr().add(1), 256) };
                    assert_eq!(
                        insert_rolling(&mut head, &mut prev, &mut history, usize::MAX, 255, value),
                        37
                    );
                }
                assert_eq!(history as usize, hash);
                for (i, &cell) in heads.iter().enumerate() {
                    assert_eq!(cell, if i == hash + 1 { u16::MAX } else { 37 });
                }
                for (i, &cell) in links.iter().enumerate() {
                    assert_eq!(cell, if i == 256 { 37 } else { 73 });
                }
            }
        }
    }

    #[test]
    fn standard_insertion_matches_wide_hash_and_preserves_neighbors() {
        for value in [0u32, 1, 65535, u32::MAX] {
            let mut heads = vec![37u16; 65538];
            let mut links = vec![73u16; 258];
            let position = usize::MAX;
            let hash = (((u64::from(value) * 2654435761) % (1u64 << 32)) / 65536) as usize;
            {
                let mut head =
                    unsafe { HashHead::<65536>::from_ptr(heads.as_mut_ptr().add(1).cast()) };
                let mut prev = unsafe { HashChain::from_raw_parts(links.as_mut_ptr().add(1), 256) };
                assert_eq!(
                    insert_standard(&mut head, &mut prev, position, 255, value),
                    37
                );
                assert_eq!(
                    insert_standard(&mut head, &mut prev, position, 255, value),
                    u16::MAX
                );
            }
            for (i, &cell) in heads.iter().enumerate() {
                assert_eq!(cell, if i == hash + 1 { u16::MAX } else { 37 });
            }
            for (i, &cell) in links.iter().enumerate() {
                assert_eq!(cell, if i == 256 { 37 } else { 73 });
            }
        }
    }

    #[test]
    fn hash_insertion_preserves_frames_and_repeated_positions() {
        let mut heads = [101u16; 258];
        let mut links = [202u16; 258];
        for (hash, index, position) in [(0, 255, 0), (255, 0, u16::MAX)] {
            let old_heads = heads;
            let old_links = links;
            {
                let mut head =
                    unsafe { HashHead::<256>::from_ptr(heads.as_mut_ptr().add(1).cast()) };
                let mut prev = unsafe { HashChain::from_raw_parts(links.as_mut_ptr().add(1), 256) };
                assert_eq!(
                    insert(&mut head, &mut prev, hash, index, position),
                    old_heads[hash + 1]
                );
                assert_eq!(head.as_slice()[hash], position);
                assert_eq!(prev.as_slice()[index], old_heads[hash + 1]);
                assert_eq!(
                    insert(&mut head, &mut prev, hash, index, position),
                    position
                );
                assert_eq!(prev.as_slice()[index], old_heads[hash + 1]);
            }
            for i in 0..258 {
                assert_eq!(
                    heads[i],
                    if i == hash + 1 {
                        position
                    } else {
                        old_heads[i]
                    }
                );
                assert_eq!(
                    links[i],
                    if i == index + 1 {
                        old_heads[hash + 1]
                    } else {
                        old_links[i]
                    }
                );
            }
        }
    }
}
