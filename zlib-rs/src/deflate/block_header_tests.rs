use super::{BitWriter, BlockType, Pending};
use core::mem::MaybeUninit;

#[test]
fn block_headers_match_rfc_wire_tags_at_every_register_boundary() {
    for count in 0..=64u8 {
        for prefix in [0, u64::MAX, 0x0123_4567_89ab_cdef] {
            for (kind, last, tag) in [
                (BlockType::StoredBlock, false, 0u128),
                (BlockType::StoredBlock, true, 1),
                (BlockType::StaticTrees, false, 2),
                (BlockType::StaticTrees, true, 3),
                (BlockType::DynamicTrees, false, 4),
                (BlockType::DynamicTrees, true, 5),
            ] {
                let before = prefix & u64::MAX.checked_shr(64 - count as u32).unwrap_or(0);
                let expected = before as u128 + tag * (1u128 << count);
                let emitted = ((count as usize) + 3).div_ceil(8);
                let mut storage = [MaybeUninit::new(0xcd); 16];
                {
                    let pending =
                        unsafe { Pending::from_raw_parts(storage.as_mut_ptr(), storage.len()) };
                    let mut writer = BitWriter::from_pending(pending);
                    writer.pending.extend(&[0x5a]);
                    writer.bit_buffer = before;
                    writer.bits_valid = count;

                    writer.emit_tree(kind, last);
                    writer.emit_align();

                    assert_eq!(writer.pending.pending()[0], 0x5a);
                    assert_eq!(
                        &writer.pending.pending()[1..],
                        &expected.to_le_bytes()[..emitted]
                    );
                    assert_eq!(writer.bit_buffer, 0);
                    assert_eq!(writer.bits_valid, 0);
                }
                assert!(storage[emitted + 1..]
                    .iter()
                    .all(|byte| unsafe { byte.assume_init() } == 0xcd));
            }
        }
    }
}
