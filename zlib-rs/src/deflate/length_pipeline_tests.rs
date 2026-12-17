use super::{
    heap_build, heap_construct, heap_prepare, length_complete, length_pipeline, length_reassign,
    tree_build, tree_finish, Value,
};

#[test]
fn sequential_fixed_cost_matches_stored_record_words_and_eob() {
    use super::{
        match_words, static_tables, symbol_buffer, symbol_tally, tree_sequence, StaticTreeDesc,
        TreeDesc,
    };

    let mut mixed = vec![(0u16, 0u8), (0, 144), (0, 255)];
    for offset in 0..=255 {
        for distance in [1, 2, 256, 257, 32506] {
            mixed.push((distance, offset));
        }
    }
    for records in [
        vec![(0, 65), (0, 255), (0, 0)],
        vec![(1, 0)],
        vec![(32506, 255)],
        mixed,
    ] {
        let mut literal = TreeDesc::<573>::EMPTY;
        let mut distance = TreeDesc::<61>::EMPTY;
        let mut bl = TreeDesc::<39>::EMPTY;
        literal.stat_desc = &StaticTreeDesc::L;
        distance.stat_desc = &StaticTreeDesc::D;
        bl.stat_desc = &StaticTreeDesc::BL;
        let mut bytes = vec![0; 3 * (records.len() + 1).max(128)];
        let (mut filled, mut optimal, mut fixed) = (0, 0, 0);
        let mut matches = 0;
        symbol_tally::initialize(
            &mut bytes,
            &mut filled,
            &mut literal.dyn_tree,
            &mut distance.dyn_tree,
            &mut bl.dyn_tree,
            &mut optimal,
            &mut fixed,
        );
        for &(value, byte) in &records {
            if value == 0 {
                symbol_tally::literal(&mut bytes, &mut filled, &mut literal.dyn_tree, byte);
            } else {
                symbol_tally::matched(
                    &mut bytes,
                    &mut filled,
                    &mut literal.dyn_tree,
                    &mut distance.dyn_tree,
                    &mut matches,
                    32768,
                    (value as usize, byte as usize),
                );
            }
        }
        let stored: Vec<_> = bytes[..filled]
            .chunks_exact(3)
            .map(symbol_buffer::record)
            .collect();
        assert_eq!(stored, records);
        let expected = static_tables::STATIC_LTREE[256].len() as usize
            + stored
                .iter()
                .map(|&(value, byte)| {
                    if value == 0 {
                        static_tables::STATIC_LTREE[byte as usize].len() as usize
                    } else {
                        match_words::fixed_matched(byte, value).1
                    }
                })
                .sum::<usize>();
        tree_sequence::build(
            &mut literal,
            &mut distance,
            &mut bl,
            &mut optimal,
            &mut fixed,
        );
        assert_eq!(fixed, expected);
    }
}

#[test]
fn sequential_build_matches_staged_trees_and_header() {
    use super::{tree_header, tree_scan, tree_sequence, StaticTreeDesc, TreeDesc};

    for case in 0..5 {
        let mut literal = TreeDesc::<573>::EMPTY;
        let mut distance = TreeDesc::<61>::EMPTY;
        let mut bl = TreeDesc::<39>::EMPTY;
        literal.stat_desc = &StaticTreeDesc::L;
        distance.stat_desc = &StaticTreeDesc::D;
        bl.stat_desc = &StaticTreeDesc::BL;
        literal.dyn_tree[256].a = 1;
        match case {
            0 => literal.dyn_tree[65].a = 1,
            1 => {
                literal.dyn_tree[257].a = 1;
                distance.dyn_tree[0].a = 1;
            }
            2 => {
                literal.dyn_tree[65].a = 32000;
                literal.dyn_tree[255].a = 123;
                literal.dyn_tree[285].a = 1000;
                distance.dyn_tree[29].a = 1000;
            }
            3 => {
                for node in &mut literal.dyn_tree[..286] {
                    node.a = 1;
                }
                for node in &mut distance.dyn_tree[..30] {
                    node.a = 1;
                }
            }
            _ => {
                literal.dyn_tree[65].a = u16::MAX - 1;
                distance.dyn_tree[29].a = u16::MAX - 1;
            }
        }
        let (mut expected_l, mut expected_d, mut expected_bl) =
            (literal.clone(), distance.clone(), bl.clone());
        let (mut expected_optimal, mut expected_fixed) = (0, 0);
        super::tree_desc::build(&mut expected_l, &mut expected_optimal, &mut expected_fixed);
        super::tree_desc::build(&mut expected_d, &mut expected_optimal, &mut expected_fixed);
        tree_scan::both(
            &mut expected_bl.dyn_tree,
            &mut expected_l.dyn_tree,
            &mut expected_d.dyn_tree,
            expected_l.max_code,
            expected_d.max_code,
        );
        super::tree_desc::build(&mut expected_bl, &mut expected_optimal, &mut expected_fixed);
        let expected_rank = tree_header::finish(&expected_bl.dyn_tree, &mut expected_optimal);

        let (mut optimal, mut fixed) = (0, 0);
        let rank = tree_sequence::build(
            &mut literal,
            &mut distance,
            &mut bl,
            &mut optimal,
            &mut fixed,
        );
        assert_eq!(
            (optimal, fixed, rank),
            (expected_optimal, expected_fixed, expected_rank)
        );
        assert_eq!(literal.dyn_tree, expected_l.dyn_tree);
        assert_eq!(distance.dyn_tree, expected_d.dyn_tree);
        assert_eq!(bl.dyn_tree, expected_bl.dyn_tree);
        assert_eq!(
            (literal.max_code, distance.max_code, bl.max_code),
            (
                expected_l.max_code,
                expected_d.max_code,
                expected_bl.max_code
            )
        );
        assert!((4..19).contains(&rank));
        assert!(literal.dyn_tree[256].b > 0);
    }
}

#[test]
fn descriptor_build_preserves_metadata_and_matches_raw_constructor() {
    use super::{tree_desc, StaticTreeDesc, TreeDesc, HEAP_SIZE};

    fn check<const N: usize>(stat: &'static StaticTreeDesc, frequencies: &[u16]) {
        let mut desc = TreeDesc::<N>::EMPTY;
        desc.stat_desc = stat;
        desc.dyn_tree.fill(Value::new(61, 77));
        for node in 0..stat.elems {
            desc.dyn_tree[node] = Value::new(frequencies.get(node).copied().unwrap_or(0), 99);
        }
        let mut raw = desc.dyn_tree;
        let mut heap = [0; HEAP_SIZE];
        let mut depths = [0; HEAP_SIZE];
        let (mut used, mut end, mut maximum) = (0, 0, 0);
        let (mut raw_optimal, mut raw_fixed) = (100, 100);
        tree_build::build(
            &mut raw,
            stat.elems,
            &mut heap,
            &mut depths,
            &mut used,
            &mut end,
            &mut maximum,
            stat.max_length,
            stat.extra_bits,
            stat.extra_base,
            stat.static_tree,
            &mut raw_optimal,
            &mut raw_fixed,
        );
        let (mut optimal, mut fixed) = (100, 100);
        tree_desc::build(&mut desc, &mut optimal, &mut fixed);
        assert_eq!(desc.dyn_tree, raw);
        assert_eq!(desc.max_code, maximum);
        assert_eq!((optimal, fixed), (raw_optimal, raw_fixed));
        assert!(core::ptr::eq(desc.stat_desc, stat));
    }

    let mut literal = [0; 286];
    literal[65] = 17;
    literal[256] = 1;
    literal[285] = 3;
    check::<573>(&StaticTreeDesc::L, &literal);
    check::<61>(&StaticTreeDesc::D, &[]);
    check::<61>(&StaticTreeDesc::D, &[0, 0, 11]);
    check::<39>(&StaticTreeDesc::BL, &[1, 2, 0, 3]);
}

#[test]
fn binary_archive_produces_complete_counts_and_an_exact_reassignment_flag() {
    for (leaves, maximum) in [(2, 1u16), (2, 15), (19, 7), (19, 15)] {
        let mut tree = vec![Value::new(1, 0); 2 * leaves - 1];
        let mut depths = vec![0u8; tree.len()];
        for offset in 0..leaves - 1 {
            let parent = leaves + offset;
            let left = if offset == 0 { 0 } else { parent - 1 };
            let right = offset + 1;
            tree[left].b = parent as u16;
            tree[right].b = parent as u16;
            tree[parent].a = tree[left].a + tree[right].a;
            depths[parent] = depths[left].max(depths[right]) + 1;
        }

        let root = tree.len() - 1;
        let original = tree.clone();
        let mut heap = vec![u32::MAX];
        heap.extend((leaves..tree.len()).rev().map(|node| node as u32));
        heap.extend((0..leaves).map(|node| node as u32));
        let distances: Vec<_> = (0..tree.len())
            .map(|node| {
                let mut ancestor = node;
                let mut distance = 0u16;
                while ancestor != root {
                    ancestor = original[ancestor].b as usize;
                    distance += 1;
                    assert!(distance < leaves as u16);
                }
                distance
            })
            .collect();
        let mut optimal = 17;
        let mut fixed = 23;
        let (counts, reassign) = length_pipeline::generate(
            &mut tree,
            &heap,
            &depths,
            1,
            leaves,
            leaves - 1,
            maximum,
            &vec![13; leaves],
            0,
            &vec![Value::new(0, 5); leaves],
            &mut optimal,
            &mut fixed,
        );
        assert_eq!(
            reassign,
            distances.iter().any(|distance| *distance > maximum)
        );
        for (node, &distance) in distances.iter().enumerate() {
            assert_eq!(tree[node].b, distance.min(maximum));
            assert_eq!(tree[node].a, original[node].a);
        }
        assert_eq!(
            optimal,
            17 + distances[..leaves]
                .iter()
                .map(|&distance| distance.min(maximum) as usize + 13)
                .sum::<usize>()
        );
        assert_eq!(fixed, 23 + leaves * 18);
        assert_eq!(
            counts.iter().map(|count| *count as usize).sum::<usize>(),
            leaves
        );
        assert_eq!(counts[0], 0);
        assert!(counts[maximum as usize + 1..]
            .iter()
            .all(|count| *count == 0));
        let mut slots = 1;
        for &count in &counts[1..] {
            slots = 2 * slots - count as i32;
            assert!(slots >= 0);
        }
        assert_eq!(slots, 0);
        if !reassign {
            let mut actual = [0; 16];
            for value in &tree[..leaves] {
                actual[value.b as usize] += 1;
            }
            assert_eq!(actual, counts);
        }
    }
}

#[test]
fn completed_lengths_match_symbol_histogram_frames_and_costs() {
    let fibonacci = |size| {
        let mut frequencies = vec![1u16, 1];
        while frequencies.len() < size {
            let end = frequencies.len();
            frequencies.push(frequencies[end - 1] + frequencies[end - 2]);
        }
        frequencies
    };
    for (frequencies, maximum) in [
        (vec![0; 19], 7),
        (vec![0, 0, 0, 11], 15),
        (vec![1, 0, 3, 0, 7], 15),
        (fibonacci(10), 7),
        (fibonacci(22), 15),
    ] {
        let elements = frequencies.len();
        let mut tree = vec![Value::new(61, 77); 2 * elements + 1];
        for (node, &frequency) in frequencies.iter().enumerate() {
            tree[node] = Value::new(frequency, 99);
        }
        let mut heap = vec![0; tree.len()];
        let mut depths = vec![0; tree.len()];
        let mut used = 0;
        let mut end = 0;
        let mut optimal = 100;
        let mut fixed = 100;
        let static_tree = vec![Value::new(0, 5); elements];
        let mut raw = tree.clone();
        let max_code = heap_build::build(
            &mut tree,
            elements,
            &mut heap,
            &mut depths,
            &mut used,
            &mut end,
            &mut optimal,
            &mut fixed,
            &static_tree,
        );
        let original = tree.clone();
        let initial_optimal = optimal;
        let initial_fixed = fixed;
        let counts = length_complete::generate(
            &mut tree,
            &heap,
            &depths,
            end,
            elements,
            max_code,
            maximum,
            &vec![13; elements],
            0,
            &static_tree,
            &mut optimal,
            &mut fixed,
        );
        let mut actual = [0u16; 16];
        let mut dynamic_cost = 0usize;
        let mut fixed_cost = 0usize;
        for (node, value) in tree.iter().enumerate() {
            assert_eq!(value.freq(), original[node].freq());
            if node <= max_code && value.freq() > 0 {
                assert!((1..=maximum).contains(&value.len()));
                actual[value.len() as usize] += 1;
                dynamic_cost += value.freq() as usize * (value.len() as usize + 13);
                fixed_cost += value.freq() as usize * 18;
            } else if node < elements && value.freq() == 0 {
                assert_eq!(value.len(), 0);
            } else if node > heap[end] as usize {
                assert_eq!(value.len(), original[node].len());
            }
        }
        assert_eq!(actual, counts);
        assert_eq!(optimal, initial_optimal + dynamic_cost);
        assert_eq!(fixed, initial_fixed + fixed_cost);
        let mut encoded = original;
        let mut encoded_optimal = initial_optimal;
        let mut encoded_fixed = initial_fixed;
        let encoded_counts = tree_finish::generate(
            &mut encoded,
            &heap,
            &depths,
            end,
            elements,
            max_code,
            maximum,
            &vec![13; elements],
            0,
            &static_tree,
            &mut encoded_optimal,
            &mut encoded_fixed,
        );
        assert_eq!(encoded_counts, counts);
        assert_eq!((encoded_optimal, encoded_fixed), (optimal, fixed));
        let mut raw_heap = vec![0; heap.len()];
        let mut raw_depths = vec![0; depths.len()];
        let mut raw_used = 0;
        let mut raw_end = 0;
        let mut raw_max = usize::MAX;
        let mut raw_optimal = 100;
        let mut raw_fixed = 100;
        let raw_counts = tree_build::build(
            &mut raw,
            elements,
            &mut raw_heap,
            &mut raw_depths,
            &mut raw_used,
            &mut raw_end,
            &mut raw_max,
            maximum,
            &vec![13; elements],
            0,
            &static_tree,
            &mut raw_optimal,
            &mut raw_fixed,
        );
        assert_eq!(raw_counts, counts);
        assert_eq!((raw_max, raw_used, raw_end), (max_code, used, end));
        assert_eq!((raw_optimal, raw_fixed), (optimal, fixed));
        assert_eq!(raw_heap, heap);
        assert_eq!(raw_depths, depths);
        for (combined, staged) in raw.iter().zip(&encoded) {
            assert_eq!(
                (combined.code(), combined.len()),
                (staged.code(), staged.len())
            );
        }
        for node in 0..encoded.len() {
            assert_eq!(encoded[node].len(), tree[node].len());
            if node > max_code || tree[node].len() == 0 {
                assert_eq!(encoded[node].code(), tree[node].freq());
            }
        }
        for left in 0..=max_code {
            for right in left + 1..=max_code {
                let bits = encoded[left].len().min(encoded[right].len());
                if bits > 0 {
                    let mask = (1u16 << bits) - 1;
                    assert_ne!(encoded[left].code() & mask, encoded[right].code() & mask);
                }
            }
        }
        let mut slots = 1i32;
        for count in &counts[1..] {
            slots = 2 * slots - *count as i32;
            assert!(slots >= 0);
        }
        assert_eq!(slots, 0);
    }
}
#[test]
fn actual_fifteen_bit_producers_bound_every_reassignment_product() {
    let mut fibonacci = vec![1u16, 1];
    while fibonacci.len() < 22 {
        let size = fibonacci.len();
        fibonacci.push(fibonacci[size - 1] + fibonacci[size - 2]);
    }
    let mut full_mass = fibonacci.clone();
    let total: u32 = full_mass.iter().map(|value| *value as u32).sum();
    *full_mass.last_mut().unwrap() += (u16::MAX as u32 - total) as u16;
    let mut heavy = vec![1u16; 286];
    heavy[285] = u16::MAX - 285;
    for (case, frequencies) in [fibonacci, full_mass, heavy].into_iter().enumerate() {
        let elements = frequencies.len();
        let mut tree = vec![Value::new(0, 0); 2 * elements + 1];
        for (node, &frequency) in frequencies.iter().enumerate() {
            tree[node].a = frequency;
        }
        let mut heap = vec![0; tree.len()];
        let mut depths = vec![0; tree.len()];
        let mut used = 0;
        let mut end = 0;
        let mut optimal = 100;
        let mut fixed = 100;
        let maximum_code = heap_prepare::prepare(
            &mut tree[..elements],
            elements,
            &mut heap,
            &mut depths,
            &mut used,
            &mut end,
            &mut optimal,
            &mut fixed,
            &[],
        );
        heap_construct::construct(
            &mut tree,
            &mut heap,
            &mut depths,
            &mut used,
            &mut end,
            elements,
        );
        let root = heap[end] as usize;
        let mut original_counts = [0u16; 16];
        for leaf in 0..=maximum_code {
            let mut node = leaf;
            let mut distance = 0usize;
            while node != root {
                node = tree[node].dad() as usize;
                distance += 1;
            }
            original_counts[distance.min(15)] += 1;
        }
        let (counts, reassign) = length_pipeline::generate(
            &mut tree,
            &heap,
            &depths,
            end,
            elements,
            maximum_code,
            15,
            &[],
            elements,
            &[],
            &mut optimal,
            &mut fixed,
        );
        assert_eq!(reassign, case < 2);
        assert_eq!(&counts[1..=6], &original_counts[1..=6]);
        let mut selected = heap[end + 1..]
            .iter()
            .rev()
            .copied()
            .filter(|node| *node as usize <= maximum_code);
        for bits in (1..=15).rev() {
            for _ in 0..counts[bits] {
                let node = selected.next().unwrap() as usize;
                assert!(bits as u32 * tree[node].freq() as u32 <= u16::MAX as u32);
                assert!(tree[node].len() as u32 * tree[node].freq() as u32 <= u16::MAX as u32);
            }
        }
        assert_eq!(selected.next(), None);
        if reassign {
            length_reassign::run(
                &mut tree,
                &heap,
                end + 1,
                maximum_code,
                15,
                &counts,
                &mut optimal,
            );
        }
        let mut actual = [0u16; 16];
        for node in &tree[..=maximum_code] {
            actual[node.len() as usize] += 1;
        }
        assert_eq!(actual, counts);
    }
}
