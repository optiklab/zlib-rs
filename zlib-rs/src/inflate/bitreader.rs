#[cfg(test)]
use crate::{Code, ReturnCode};

pub(super) mod buffer;
mod input;
mod owned;
mod sync_buffer;

pub(crate) use owned::BitReader;

impl<'a> BitReader<'a> {
    #[inline]
    #[cfg(test)]
    pub fn read_header_counts(&mut self) -> Result<(usize, usize, usize), ReturnCode> {
        let input = if self.ptr == self.end {
            &[]
        } else {
            // SAFETY: the reader's construction/update invariant covers its nonempty slice.
            unsafe { core::slice::from_raw_parts(self.ptr, self.bytes_remaining()) }
        };
        let (consumed, counts) =
            super::header_lengths::read_counts(&mut self.bit_buffer, &mut self.bits_used, input);
        // SAFETY: the kernel advances no further than the supplied slice.
        self.ptr = unsafe { self.ptr.add(consumed) };
        counts.ok_or(ReturnCode::Ok)
    }

    #[cfg(test)]
    #[inline]
    pub fn read_header_lengths(
        &mut self,
        lengths: &mut [u16],
        have: &mut usize,
        target: usize,
    ) -> Result<(), ReturnCode> {
        let input = if self.ptr == self.end {
            &[]
        } else {
            // SAFETY: the reader's construction/update invariant covers its nonempty slice.
            unsafe { core::slice::from_raw_parts(self.ptr, self.bytes_remaining()) }
        };
        let (consumed, complete) = super::header_lengths::read_lengths(
            &mut self.bit_buffer,
            &mut self.bits_used,
            input,
            lengths,
            have,
            target,
        );
        // SAFETY: the kernel advances no further than the supplied slice.
        self.ptr = unsafe { self.ptr.add(consumed) };
        if complete {
            Ok(())
        } else {
            Err(ReturnCode::Ok)
        }
    }

    #[inline]
    #[cfg(test)]
    pub fn read_code_length(&mut self, table: &[Code], root: usize) -> Result<Code, ReturnCode> {
        let input = if self.ptr == self.end {
            &[]
        } else {
            // SAFETY: the reader's construction/update invariant covers its nonempty slice.
            unsafe { core::slice::from_raw_parts(self.ptr, self.bytes_remaining()) }
        };
        let (consumed, entry) = super::inftrees::read_code_length(
            &mut self.bit_buffer,
            &mut self.bits_used,
            input,
            table,
            root,
        );
        // SAFETY: the kernel advances no further than the supplied slice.
        self.ptr = unsafe { self.ptr.add(consumed) };
        entry.ok_or(ReturnCode::Ok)
    }

    #[inline]
    #[cfg(test)]
    pub fn read_repeat_extra(
        &mut self,
        code_bits: u8,
        symbol: u16,
        have: usize,
    ) -> Result<u16, ReturnCode> {
        let input = if self.ptr == self.end {
            &[]
        } else {
            // SAFETY: the reader's construction/update invariant covers its nonempty slice.
            unsafe { core::slice::from_raw_parts(self.ptr, self.bytes_remaining()) }
        };
        let (consumed, outcome) = super::header_lengths::read_repeat_extra(
            &mut self.bit_buffer,
            &mut self.bits_used,
            input,
            code_bits,
            symbol,
            have,
        );
        // SAFETY: the kernel advances no further than the supplied slice.
        self.ptr = unsafe { self.ptr.add(consumed) };
        match outcome {
            super::header_lengths::RepeatExtra::NeedInput => Err(ReturnCode::Ok),
            super::header_lengths::RepeatExtra::MissingPrevious => Err(ReturnCode::DataError),
            super::header_lengths::RepeatExtra::Value(extra) => Ok(extra),
        }
    }

    #[inline]
    #[cfg(test)]
    pub fn read_repeat_lengths(
        &mut self,
        code_bits: u8,
        symbol: u16,
        lengths: &mut [u16],
        have: &mut usize,
        total: usize,
    ) -> Result<(), ReturnCode> {
        let input = if self.ptr == self.end {
            &[]
        } else {
            // SAFETY: the reader's construction/update invariant covers its nonempty slice.
            unsafe { core::slice::from_raw_parts(self.ptr, self.bytes_remaining()) }
        };
        let (consumed, outcome) = super::header_lengths::read_repeat_lengths(
            &mut self.bit_buffer,
            &mut self.bits_used,
            input,
            code_bits,
            symbol,
            lengths,
            have,
            total,
        );
        // SAFETY: the kernel advances no further than the supplied slice.
        self.ptr = unsafe { self.ptr.add(consumed) };
        match outcome {
            None => Err(ReturnCode::Ok),
            Some(false) => Err(ReturnCode::DataError),
            Some(true) => Ok(()),
        }
    }

    #[inline]
    #[cfg(test)]
    pub fn read_length_symbol(
        &mut self,
        table: &[Code],
        root: usize,
        lengths: &mut [u16],
        have: &mut usize,
        total: usize,
    ) -> Result<(), ReturnCode> {
        let input = if self.ptr == self.end {
            &[]
        } else {
            // SAFETY: the reader's construction/update invariant covers its nonempty slice.
            unsafe { core::slice::from_raw_parts(self.ptr, self.bytes_remaining()) }
        };
        let (consumed, outcome) = super::inftrees::read_length_symbol(
            &mut self.bit_buffer,
            &mut self.bits_used,
            input,
            table,
            root,
            lengths,
            have,
            total,
        );
        // SAFETY: the kernel advances no further than the supplied slice.
        self.ptr = unsafe { self.ptr.add(consumed) };
        match outcome {
            None => Err(ReturnCode::Ok),
            Some(false) => Err(ReturnCode::DataError),
            Some(true) => Ok(()),
        }
    }

    #[inline]
    #[cfg(test)]
    pub fn read_code_length_table(
        &mut self,
        lengths: &mut [u16],
        have: &mut usize,
        target: usize,
        table: &mut [Code],
        work: &mut [u16],
    ) -> Result<super::inftrees::InflateTable, ReturnCode> {
        let input = if self.ptr == self.end {
            &[]
        } else {
            // SAFETY: the reader's construction/update invariant covers its nonempty slice.
            unsafe { core::slice::from_raw_parts(self.ptr, self.bytes_remaining()) }
        };
        let (consumed, outcome) = super::inftrees::read_code_length_table(
            &mut self.bit_buffer,
            &mut self.bits_used,
            input,
            lengths,
            have,
            target,
            table,
            work,
        );
        // SAFETY: the kernel advances no further than the supplied slice.
        self.ptr = unsafe { self.ptr.add(consumed) };
        outcome.ok_or(ReturnCode::Ok)
    }

    #[inline(always)]
    #[cfg(test)]
    pub fn pull_byte(&mut self) -> Result<u8, ReturnCode> {
        // SAFETY: bounds checking.
        if self.ptr == self.end {
            return Err(ReturnCode::Ok);
        }
        let byte = unsafe { *self.ptr };
        self.ptr = unsafe { self.ptr.add(1) };

        buffer::append_byte(&mut self.bit_buffer, &mut self.bits_used, byte);

        Ok(byte)
    }
}

#[cfg(feature = "std")]
impl std::io::Read for BitReader<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        assert_eq!(self.bits_used, 0, "bit buffer not cleared before read");

        Ok(self.read_bytes(buf))
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn wrapper_words_follow_finite_schedules_with_empty_chunks() {
        use crate::inflate::wrapper_word::LengthOutcome;
        let input = [0x12u8, 0x34, 0x56, 0x78, 0xa5];
        let schedules: &[&[usize]] = &[
            &[],
            &[0, 0, 0],
            &[0, 1, 0, 2],
            &[0, 1, 0, 3],
            &[0, 1, 0, usize::MAX],
            &[usize::MAX, usize::MAX],
        ];
        for len in 0..=input.len() {
            for chunks in schedules {
                for (total, validate) in [(0x7856_3412usize, true), (7, true), (7, false)] {
                    let mut identifier_reader = BitReader::empty();
                    let mut length_reader = BitReader::empty();
                    let mut identifier = 0xdead_beef;
                    let mut position = 0;
                    let mut complete = false;
                    for &budget in *chunks {
                        if position == len {
                            break;
                        }
                        let take = budget.min(len - position);
                        let ptr = input[position..].as_ptr();
                        unsafe {
                            identifier_reader.update_slice(ptr, take);
                            length_reader.update_slice(ptr, take);
                        }
                        complete = identifier_reader.read_zlib_identifier(&mut identifier);
                        let outcome = length_reader.read_gzip_length(total, validate);
                        position += take;
                        assert_eq!(complete, !matches!(outcome, LengthOutcome::NeedInput));
                        if complete {
                            assert_eq!(identifier, 0x1234_5678);
                            assert_eq!(
                                matches!(outcome, LengthOutcome::InvalidLength),
                                validate && total != 0x7856_3412
                            );
                            break;
                        }
                        assert_eq!(identifier, 0xdead_beef);
                    }
                    let offered = chunks
                        .iter()
                        .fold(0usize, |sum, &budget| sum.saturating_add(budget))
                        .min(len);
                    assert_eq!(complete, offered >= 4);
                    let consumed = if complete { 4 } else { offered };
                    assert_eq!(position - identifier_reader.bytes_remaining(), consumed);
                    assert_eq!(position - length_reader.bytes_remaining(), consumed);
                    if !complete {
                        assert_eq!(identifier, 0xdead_beef);
                        assert_eq!(identifier_reader.bits_in_buffer() as usize, 8 * offered);
                        assert_eq!(length_reader.bits_in_buffer() as usize, 8 * offered);
                    }
                }
            }
        }
    }

    #[test]
    fn fixed_payload_completion_uses_owned_readers_and_writer() {
        use crate::deflate::{compress_slice, DeflateConfig, Strategy};
        use crate::inflate::{header_state::Mode, inffixed_tbl, writer::Writer};

        for level in 4..=9 {
            for length in [0, 1, 2, 3, 4, 5, 257, 258, 259, 16379] {
                for period in [1, 7] {
                    let input: Vec<u8> = (0..length).map(|i| (i % period) as u8).collect();
                    let mut wire = vec![0; 4 * (length + 1) + 16];
                    let (wire, code) = compress_slice(
                        &mut wire,
                        &input,
                        DeflateConfig {
                            level,
                            window_bits: -15,
                            strategy: Strategy::Fixed,
                            ..Default::default()
                        },
                    );
                    assert_eq!(code, ReturnCode::Ok);
                    let mut reader = BitReader::new(wire);
                    assert_eq!(reader.read_block_header(), Some((true, 1)));
                    reader.drop_bits(3);
                    let mut output = vec![0xa5; length + 16];
                    let mut writer = Writer::new(&mut output);
                    loop {
                        let mut lookahead = reader;
                        let (mut probe_back, mut probe_count, mut probe_extra) = (0, 0, 0);
                        let next = lookahead
                            .read_payload_literal(
                                inffixed_tbl::fixed_literal_table(),
                                9,
                                &mut probe_back,
                                &mut probe_count,
                                &mut probe_extra,
                            )
                            .unwrap();
                        if matches!(next, Mode::Type) {
                            reader = lookahead;
                            break;
                        }
                        let (mut back, mut count, mut extra) = (0, 0, 0);
                        let mode = reader
                            .read_payload_literal(
                                inffixed_tbl::fixed_literal_table(),
                                9,
                                &mut back,
                                &mut count,
                                &mut extra,
                            )
                            .unwrap();
                        match mode {
                            Mode::Lit => writer.push(count as u8),
                            Mode::LenExt => {
                                let mut was = 0;
                                reader
                                    .read_payload_length_extra(
                                        extra, &mut count, &mut back, &mut was,
                                    )
                                    .unwrap();
                                let mut offset = 0;
                                let mode = reader
                                    .read_payload_distance(
                                        inffixed_tbl::fixed_distance_table(),
                                        5,
                                        &mut back,
                                        &mut offset,
                                        &mut extra,
                                    )
                                    .unwrap();
                                assert!(matches!(mode, Mode::DistExt));
                                let mode = reader
                                    .read_payload_distance_extra(
                                        extra,
                                        &mut offset,
                                        &mut back,
                                        32768,
                                        true,
                                    )
                                    .unwrap();
                                assert!(matches!(mode, Mode::Match));
                                assert_eq!(was, count);
                                writer.copy_match(offset, count);
                            }
                            _ => panic!("unexpected fixed payload mode"),
                        }
                        assert!(writer.len() <= length);
                    }
                    assert_eq!(reader.bytes_remaining(), 0);
                    assert!(reader.bits_in_buffer() < 8);
                    assert_eq!(writer.filled(), input);
                    assert!(output[length..].iter().all(|byte| *byte == 0xa5));
                }
            }
        }
    }

    #[cfg(feature = "std")]
    #[test]
    fn byte_reads_preserve_output_tail_and_accept_null_empty_input() {
        use std::io::Read;
        let input = [3u8, 7, 11, 19, 23];
        for capacity in 0..=input.len() + 2 {
            let mut reader = BitReader::new(&input);
            let mut out = [0xa5; 7];
            let count = reader.read(&mut out[..capacity]).unwrap();
            assert_eq!(count, capacity.min(input.len()));
            assert_eq!(&out[..count], &input[..count]);
            assert!(out[count..].iter().all(|byte| *byte == 0xa5));
            assert_eq!(reader.as_slice(), &input[count..]);
        }
        let mut reader = BitReader::empty();
        unsafe { reader.update_slice(core::ptr::null(), 0) };
        let mut out = [0xa5; 3];
        assert_eq!(reader.read(&mut out).unwrap(), 0);
        assert_eq!(out, [0xa5; 3]);
        assert!(reader.as_ptr().is_null());
    }

    #[test]
    fn advance_clamps_before_pointer_arithmetic_and_preserves_primed_bits() {
        let input = [0x12, 0x34, 0x56, 0x78];
        for start in 0..=input.len() {
            for requested in [0, 1, 4, 5, usize::MAX] {
                let mut reader = BitReader::new(&input);
                assert!(reader.prime_request(16, 0x1234));
                assert!(reader.prime_request(16, 0x5678));
                reader.advance(start);
                reader.advance(requested);
                let offset = start + requested.min(input.len() - start);
                assert_eq!(reader.as_slice(), &input[offset..]);
                assert_eq!(reader.as_ptr(), input[offset..].as_ptr());
                assert_eq!(reader.hold(), 0x5678_1234);
                assert_eq!(reader.bits_in_buffer(), 32);
            }
        }
        let mut reader = BitReader::empty();
        unsafe { reader.update_slice(core::ptr::null(), 0) };
        reader.advance(usize::MAX);
        assert!(reader.as_ptr().is_null());
        assert!(reader.as_slice().is_empty());
    }

    #[test]
    fn gzip_length_reader_preserves_original_exhaustion_error_and_success_states() {
        use crate::inflate::wrapper_word::LengthOutcome;
        let input = [0x12, 0x34, 0x56, 0x78, 0xa5, 0x5a];
        for count in 0..=64u8 {
            for word in [0, u64::MAX, 0x0123_4567_89ab_cdef] {
                for available in 0..=input.len() {
                    for validate in [false, true] {
                        let mut filled = BitReader::new(&input[..available]);
                        filled.bit_buffer = word;
                        filled.bits_used = count;
                        let ready = filled.need_bits(32).is_ok();
                        for total in [filled.hold() as u32 as usize, usize::MAX, 0] {
                            let mut checked = BitReader::new(&input[..available]);
                            checked.bit_buffer = word;
                            checked.bits_used = count;
                            let mut original = filled;
                            let expected = if !ready {
                                LengthOutcome::NeedInput
                            } else if validate && original.hold() as u32 != total as u32 {
                                LengthOutcome::InvalidLength
                            } else {
                                original.init_bits();
                                LengthOutcome::Complete
                            };
                            assert_eq!(checked.read_gzip_length(total, validate), expected);
                            assert_eq!(
                                (checked.hold(), checked.bits_in_buffer(), checked.as_ptr()),
                                (
                                    original.hold(),
                                    original.bits_in_buffer(),
                                    original.as_ptr()
                                )
                            );
                            assert_eq!(checked.bytes_remaining(), original.bytes_remaining());
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn dictionary_reader_matches_original_refill_decode_and_reset() {
        let input = [0x12, 0x34, 0x56, 0x78, 0xa5, 0x5a];
        for count in 0..=64u8 {
            for word in [0, u64::MAX, 0x0123_4567_89ab_cdef, 0xfedc_ba98_7654_3210] {
                for available in 0..=input.len() {
                    let mut original = BitReader::new(&input[..available]);
                    original.bit_buffer = word;
                    original.bits_used = count;
                    let mut checked = original;
                    let mut expected = 0xdead_beef;
                    let mut identifier = expected;
                    let complete = original.need_bits(32).is_ok();
                    if complete {
                        expected = u32::from_be((original.hold() as u32).to_le());
                        original.init_bits();
                    }
                    assert_eq!(checked.read_zlib_identifier(&mut identifier), complete);
                    assert_eq!(identifier, expected);
                    assert_eq!(
                        (checked.hold(), checked.bits_in_buffer(), checked.as_ptr()),
                        (
                            original.hold(),
                            original.bits_in_buffer(),
                            original.as_ptr()
                        )
                    );
                    assert_eq!(checked.bytes_remaining(), original.bytes_remaining());
                }
            }
        }
    }

    #[test]
    fn block_header_matches_original_all_tags_cache_and_input_budgets() {
        for count in 0..=64u8 {
            for word in [0, u64::MAX, 0x0123_4567_89ab_cdef, 0xfedc_ba98_7654_3210] {
                for tag in 0..8 {
                    let input = [tag | 0xa0, 0x5a, 0xff];
                    for available in 0..=input.len() {
                        let mut original = BitReader::new(&input[..available]);
                        original.bit_buffer = word;
                        original.bits_used = count;
                        let mut checked = original;
                        let expected = if original.need_bits(3).is_err() {
                            None
                        } else {
                            let mut parsed = original;
                            let last = parsed.bits(1) != 0;
                            parsed.drop_bits(1);
                            Some((last, parsed.bits(2) as u8))
                        };
                        assert_eq!(checked.read_block_header(), expected);
                        assert_eq!(
                            (checked.hold(), checked.bits_in_buffer(), checked.as_ptr()),
                            (
                                original.hold(),
                                original.bits_in_buffer(),
                                original.as_ptr()
                            )
                        );
                        assert_eq!(checked.bytes_remaining(), original.bytes_remaining());
                    }
                }
            }
        }
    }

    #[test]
    fn block_header_resumes_partial_bits_without_consuming_the_tag() {
        for held in 0..3 {
            for tag in 0..8u8 {
                let mask = (1u8 << held) - 1;
                let mut reader = BitReader::new(&[]);
                reader.bit_buffer = (tag & mask) as u64;
                reader.bits_used = held;
                assert_eq!(reader.read_block_header(), None);
                assert_eq!(reader.bits_in_buffer(), held);
                let input = [(tag >> held) | 0xa0, 0x5a];
                // SAFETY: input remains live and readable until this reader is dropped.
                unsafe { reader.update_slice(input.as_ptr(), input.len()) };
                assert_eq!(reader.read_block_header(), Some((tag & 1 != 0, tag >> 1)));
                assert_eq!(reader.bits_in_buffer(), held + 8);
                assert_eq!(reader.bytes_remaining(), 1);
                reader.drop_bits(1);
                reader.drop_bits(2);
                let source = (tag & mask) as u64 | ((input[0] as u64) << held);
                assert_eq!(reader.hold(), source >> 3);
                assert_eq!(reader.bits_in_buffer(), held + 5);
                assert_eq!(reader.as_slice(), &[0x5a]);
            }
        }
    }

    #[test]
    fn stored_header_matches_original_across_cache_and_input_boundaries() {
        use crate::inflate::stored_start::StoredOutcome;
        let input = [0x03, 0x00, 0xfc, 0xff, 0xa5, 0x5a];
        for count in 0..=64u8 {
            for word in [0, u64::MAX, 0xffff_0000, 0x0123_4567_89ab_cdef] {
                for available in 0..=input.len() {
                    let mut original = BitReader::new(&input[..available]);
                    original.bit_buffer = word;
                    original.bits_used = count;
                    let mut checked = original;
                    original.next_byte_boundary();
                    let expected = if original.need_bits(32).is_err() {
                        StoredOutcome::NeedInput
                    } else {
                        let hold = original.bits(32) as u32;
                        if hold as u16 != !((hold >> 16) as u16) {
                            StoredOutcome::InvalidLength
                        } else {
                            StoredOutcome::Length(hold as usize & 0xFFFF)
                        }
                    };
                    assert_eq!(checked.read_stored_length(), expected);
                    assert_eq!(
                        (
                            checked.hold(),
                            checked.bits_in_buffer(),
                            checked.as_ptr(),
                            checked.bytes_remaining()
                        ),
                        (
                            original.hold(),
                            original.bits_in_buffer(),
                            original.as_ptr(),
                            original.bytes_remaining()
                        )
                    );
                }
            }
        }
    }

    #[test]
    fn stored_header_resumes_every_split_without_consuming_payload() {
        use crate::inflate::stored_start::StoredOutcome;
        for length in [0u16, 1, 255, 256, 65535] {
            let first = length.to_le_bytes();
            let second = (!length).to_le_bytes();
            let source = [first[0], first[1], second[0], second[1], 0xa5, 0x5a];
            for split in 0..4 {
                let mut reader = BitReader::new(&source[..split]);
                assert_eq!(reader.read_stored_length(), StoredOutcome::NeedInput);
                assert_eq!(reader.bits_in_buffer(), (split * 8) as u8);
                unsafe { reader.update_slice(source[split..].as_ptr(), source.len() - split) };
                assert_eq!(
                    reader.read_stored_length(),
                    StoredOutcome::Length(length as usize)
                );
                assert_eq!(reader.bits_in_buffer(), 32);
                reader.init_bits();
                assert_eq!(reader.as_slice(), &[0xa5, 0x5a]);
            }
        }
    }

    #[test]
    fn stored_decoder_start_and_copy_resume_without_losing_payload() {
        use crate::inflate::{stored_decode, stored_start::StoredOutcome, writer::Writer};
        for invalid in [false, true] {
            let source = [0xf9, 2, 0, if invalid { 0xfc } else { 0xfd }, 0xff, 17, 42];
            for split in 1..=source.len() {
                let mut reader = BitReader::new(&source[..split]);
                assert_eq!(reader.read_block_header(), Some((true, 0)));
                reader.drop_bits(3);
                let mut result = stored_decode::start_block(&mut reader);
                let mut supplied = split;
                if matches!(result, StoredOutcome::NeedInput) {
                    assert!(split < 5);
                    assert_eq!(reader.bytes_remaining(), 0);
                    unsafe { reader.update_slice(source[split..].as_ptr(), source.len() - split) };
                    supplied = source.len();
                    result = stored_decode::start_block(&mut reader);
                }
                assert_eq!(reader.as_slice(), &source[5..supplied]);
                if invalid {
                    assert_eq!(result, StoredOutcome::InvalidLength);
                    assert_eq!(reader.bits_in_buffer(), 32);
                } else {
                    assert_eq!(result, StoredOutcome::Length(2));
                    assert_eq!(reader.bits_in_buffer(), 0);
                    let mut output = [0xcc; 5];
                    {
                        let mut writer = Writer::new(&mut output[1..3]);
                        let mut left = 2;
                        if !stored_decode::copy_block(&mut reader, &mut writer, &mut left) {
                            assert_eq!(reader.bytes_remaining(), 0);
                            assert!(supplied < source.len());
                            unsafe {
                                reader.update_slice(
                                    source[supplied..].as_ptr(),
                                    source.len() - supplied,
                                )
                            };
                            assert!(stored_decode::copy_block(
                                &mut reader,
                                &mut writer,
                                &mut left
                            ));
                        }
                        assert_eq!(left, 0);
                        assert_eq!(writer.filled(), &[17, 42]);
                    }
                    assert_eq!(output, [0xcc, 17, 42, 0xcc, 0xcc]);
                }
            }
        }
    }

    #[test]
    fn block_and_stored_headers_preserve_payload_across_input_splits() {
        use crate::inflate::stored_start::StoredOutcome;
        for invalid in [false, true] {
            let source = [
                0xf9,
                2,
                0,
                if invalid { 0xfc } else { 0xfd },
                0xff,
                0xa5,
                0x5a,
            ];
            for split in 1..=source.len() {
                let mut reader = BitReader::new(&source[..split]);
                assert_eq!(reader.read_block_header(), Some((true, 0)));
                reader.drop_bits(3);
                let mut length = reader.read_stored_length();
                if split < 5 {
                    assert_eq!(length, StoredOutcome::NeedInput);
                    // SAFETY: the source remains live for every use of the reader.
                    unsafe { reader.update_slice(source[split..].as_ptr(), source.len() - split) };
                    length = reader.read_stored_length();
                }
                assert_eq!(
                    length,
                    if invalid {
                        StoredOutcome::InvalidLength
                    } else {
                        StoredOutcome::Length(2)
                    }
                );
                reader.drop_bits(32);
                reader.return_unused_bytes();
                let end = if split < 5 { source.len() } else { split };
                assert_eq!(reader.as_slice(), &source[5..end]);
                let mut out = [0xcc; 4];
                let copied = reader.read_bytes(&mut out);
                assert_eq!(copied, end - 5);
                assert_eq!(&out[..copied], &source[5..end]);
                assert_eq!(&out[copied..], &[0xcc; 4][copied..]);
            }
        }
    }

    #[test]
    fn payload_extra_adapters_resume_without_repeating_field_updates() {
        use crate::inflate::header_state::Mode;
        let source = [0xff, 0xff, 0xff, 0xa5, 0x5a];
        for split in 0..=source.len() {
            for strict in [false, true] {
                let mut reader = BitReader::new(&source[..split]);
                let (mut length, mut back, mut was) = (227, 10, 99);
                if reader
                    .read_payload_length_extra(5, &mut length, &mut back, &mut was)
                    .is_err()
                {
                    assert_eq!((length, back, was), (227, 10, 99));
                    // SAFETY: the source remains live for every use of the reader.
                    unsafe { reader.update_slice(source.as_ptr(), source.len()) };
                    assert_eq!(
                        reader.read_payload_length_extra(5, &mut length, &mut back, &mut was),
                        Ok(())
                    );
                }
                assert_eq!((length, back, was), (258, 15, 258));
                let mut offset = 24577;
                let mut mode =
                    reader.read_payload_distance_extra(13, &mut offset, &mut back, 32767, strict);
                if mode.is_err() {
                    assert!(matches!(mode, Err(ReturnCode::Ok)));
                    assert_eq!((offset, back), (24577, 15));
                    // SAFETY: the source remains live for every use of the reader.
                    unsafe { reader.update_slice(source[split..].as_ptr(), source.len() - split) };
                    mode = reader.read_payload_distance_extra(
                        13,
                        &mut offset,
                        &mut back,
                        32767,
                        strict,
                    );
                }
                assert!(matches!(
                    (strict, mode),
                    (true, Ok(Mode::Bad)) | (false, Ok(Mode::Match))
                ));
                assert_eq!((offset, back, was), (32768, 28, 258));
                assert_eq!(reader.bits_in_buffer(), 6);
                assert_eq!(reader.bits(6), 63);
                assert_eq!(reader.as_ptr(), source.as_ptr().wrapping_add(3));
            }
        }
    }

    #[test]
    fn zlib_header_adapter_preserves_split_input_and_error_metadata() {
        for header in [0x9c78u16, 0x2078, 0x1879, 0x1c88, 0xffff] {
            let [cmf, flg] = header.to_le_bytes();
            let input = [cmf, flg, 0xa5, 0x5a];
            for split in 0..=input.len() {
                for configured in [0, 8, 15] {
                    for allowed in [false, true] {
                        let mut reader = BitReader::new(&input[..split]);
                        let mut supplied = split;
                        if reader.need_bits(16).is_err() {
                            assert_eq!(reader.bytes_remaining_including_buffer(), split);
                            assert_eq!(reader.bytes_remaining(), 0);
                            // SAFETY: input remains initialized and live throughout the test.
                            unsafe {
                                reader.update_slice(input[split..].as_ptr(), input.len() - split)
                            };
                            supplied = input.len();
                            assert_eq!(reader.need_bits(16), Ok(()));
                        }
                        assert_eq!(reader.hold(), u64::from(header));
                        assert_eq!(reader.bits_in_buffer(), 16);
                        let (mut width, mut limit, mut flags, mut checksum) =
                            (configured, 123, -1, 456);
                        let outcome = reader.start_zlib_header(
                            &mut width,
                            &mut limit,
                            &mut flags,
                            &mut checksum,
                            (allowed, 1),
                        );
                        let length = (cmf >> 4) + 8;
                        let check = allowed && u16::from_be_bytes([cmf, flg]) % 31 == 0;
                        let consumed = if check && cmf & 15 == 8 { 4 } else { 0 };
                        let expected_width = if consumed != 0 && configured == 0 {
                            length
                        } else {
                            configured
                        };
                        let expected = if !check {
                            Err("incorrect header check\0")
                        } else if cmf & 15 != 8 {
                            Err("unknown compression method\0")
                        } else if length > 15 || length > expected_width {
                            Err("invalid window size\0")
                        } else {
                            Ok(flg & 32 != 0)
                        };
                        assert_eq!(outcome, expected);
                        assert_eq!(width, expected_width);
                        assert_eq!(reader.as_ptr(), input.as_ptr().wrapping_add(2));
                        assert_eq!(reader.bytes_remaining(), supplied - 2);
                        if outcome.is_ok() {
                            assert_eq!((limit, flags, checksum), (1usize << length, 0, 1));
                            assert_eq!((reader.hold(), reader.bits_in_buffer()), (0, 0));
                            assert_eq!(reader.bytes_remaining_including_buffer(), supplied - 2);
                            // SAFETY: input remains initialized and live throughout the test.
                            unsafe { reader.update_slice(input[2..].as_ptr(), 2) };
                            let mut payload = [0; 2];
                            assert_eq!(reader.read_bytes(&mut payload), 2);
                            assert_eq!(payload, [0xa5, 0x5a]);
                        } else {
                            assert_eq!((limit, flags, checksum), (123, -1, 456));
                            assert_eq!(
                                (reader.hold(), reader.bits_in_buffer()),
                                (u64::from(header) >> consumed, 16 - consumed)
                            );
                            assert_eq!(
                                reader.bytes_remaining_including_buffer(),
                                supplied - 2 + usize::from((16 - consumed) / 8)
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn priming_requests_enforce_public_limits_without_consuming_input() {
        let input = [0xa5, 0x5a];
        for count in 0..=64 {
            let mask = match count {
                0 => 0,
                64 => u64::MAX,
                _ => (1u64 << count) - 1,
            };
            let word = 0x5a93_c6f0_8124_7bed & mask;
            for bits in [i32::MIN, -1, 0, 1, 7, 8, 15, 16, 17, i32::MAX] {
                for value in [i32::MIN, -1, 0, 1, 0x12345, i32::MAX] {
                    let mut reader = BitReader::new(&input);
                    reader.bit_buffer = word;
                    reader.bits_used = count;
                    let accepted = bits <= 0 || (bits <= 16 && i32::from(count) + bits <= 32);
                    assert_eq!(reader.prime_request(bits, value), accepted);
                    let expected = if bits < 0 {
                        (0, 0)
                    } else if bits == 0 || !accepted {
                        (word, count)
                    } else {
                        let field = value as u64 & ((1u64 << bits) - 1);
                        (word + (field << count), count + bits as u8)
                    };
                    assert_eq!((reader.hold(), reader.bits_in_buffer()), expected);
                    assert_eq!(reader.as_ptr(), input.as_ptr());
                    assert_eq!(reader.bytes_remaining(), input.len());
                }
            }
        }
        for bits in [i32::MIN, -1, 0, 17, i32::MAX] {
            let mut reader = BitReader::new(&input);
            reader.bit_buffer = u64::MAX;
            assert_eq!(reader.prime_request(bits, -1), bits <= 0);
            assert_eq!(
                (reader.hold(), reader.bits_in_buffer()),
                (if bits < 0 { 0 } else { u64::MAX }, 0)
            );
        }
    }

    #[test]
    fn priming_masks_values_and_preserves_the_existing_low_first_prefix() {
        let input = [0xa5];
        let mut reader = BitReader::new(&input);
        for (bits, value, expected_word, expected_count) in [
            (0, u64::MAX, 0, 0),
            (16, 0x12345, 0x2345, 16),
            (16, u64::MAX, 0xffff2345, 32),
            (0, u64::MAX, 0xffff2345, 32),
        ] {
            reader.prime(bits, value);
            assert_eq!(
                (reader.hold(), reader.bits_in_buffer()),
                (expected_word, expected_count)
            );
            assert_eq!(reader.as_ptr(), input.as_ptr());
            assert_eq!(reader.bytes_remaining(), input.len());
        }
        let mut full = BitReader::new(&input);
        full.prime(63, u64::MAX);
        full.prime(1, u64::MAX);
        assert_eq!((full.hold(), full.bits_in_buffer()), (u64::MAX, 64));
    }

    #[test]
    fn low_first_fields_cross_bytes_and_align_before_more_input() {
        let mut reader = BitReader::new(&[0xb6, 0x1d, 0xd2]);
        assert_eq!(reader.pull_byte(), Ok(0xb6));
        assert_eq!(reader.bits(3), 6);
        reader.drop_bits(3);
        assert_eq!(reader.bits_in_buffer(), 5);
        assert_eq!(reader.bits(7), 22);
        assert_eq!(reader.need_bits(10), Ok(()));
        assert_eq!(reader.bits(9), 438);
        reader.drop_bits(9);
        assert_eq!(reader.bits_in_buffer(), 4);
        reader.next_byte_boundary();
        assert_eq!(reader.bits_in_buffer(), 0);
        assert_eq!(reader.need_bits(8), Ok(()));
        assert_eq!(reader.bits(8), 0xd2);
        reader.drop_bits(8);
        assert_eq!(reader.need_bits(1), Err(ReturnCode::Ok));
        assert_eq!((reader.hold(), reader.bits_in_buffer()), (0, 0));
    }

    #[test]
    fn cached_lookahead_is_not_required_to_be_zero_above_available_bits() {
        let input = [1, 2, 3, 4, 5, 6, 7, 0xa5, 0x5a];
        let mut reader = BitReader::new(&input);
        // SAFETY: the input contains nine readable bytes.
        unsafe { reader.refill() };
        assert_eq!((reader.bits_in_buffer(), reader.bytes_remaining()), (56, 2));
        reader.drop_bits(56);
        assert_eq!((reader.hold(), reader.bits_in_buffer()), (0xa5, 0));
        let mut exhausted = reader;
        assert_eq!(exhausted.need_bits(24), Err(ReturnCode::Ok));
        assert_eq!(
            (exhausted.bits(16), exhausted.bits_in_buffer()),
            (0x5aa5, 16)
        );
        assert_eq!(exhausted.bytes_remaining(), 0);
        let mut field = reader;
        let mut lengths = [u16::MAX; 19];
        let mut have = 0;
        assert_eq!(
            field.read_header_lengths(&mut lengths, &mut have, 1),
            Ok(())
        );
        assert_eq!((have, lengths[16]), (1, 5));
        assert_eq!((field.hold(), field.bits_in_buffer()), (0x14, 5));
        assert_eq!(field.bytes_remaining(), 1);
        reader.next_byte_boundary();
        reader.drop_bits(0);
        assert_eq!((reader.hold(), reader.bits_in_buffer()), (0xa5, 0));
        assert_eq!(reader.bits(0), 0);
        assert_eq!(reader.pull_byte(), Ok(0xa5));
        assert_eq!((reader.bits(8), reader.bits_in_buffer()), (0xa5, 8));
        reader.drop_bits(8);
        assert_eq!(reader.pull_byte(), Ok(0x5a));
        assert_eq!(reader.bits(8), 0x5a);
    }

    #[test]
    fn full_word_is_consumed_without_a_word_sized_shift() {
        let mut reader = BitReader::new(&[0, 0, 0, 0, 0, 0, 0, 0x80]);
        assert_eq!(reader.need_bits(64), Ok(()));
        assert_eq!(reader.bits_in_buffer(), 64);
        reader.drop_bits(63);
        assert_eq!((reader.bits(1), reader.bits_in_buffer()), (1, 1));
        reader.drop_bits(1);
        assert_eq!((reader.hold(), reader.bits_in_buffer()), (0, 0));
    }

    #[test]
    fn refill_preserves_buffered_prefix_and_tracks_every_count_and_cached_suffix() {
        let input = [0xb6, 0x1d, 0xd2, 0x8f, 4, 0xa9, 0xc3, 0x75, 0x6a];
        for count in 0..64 {
            let mut reader = BitReader::new(&input);
            reader.prime(count, 0);
            // SAFETY: all nine input bytes remain readable after priming.
            unsafe { reader.refill() };
            let advanced = usize::from((63 - count) / 8);
            assert_eq!(reader.bytes_remaining(), input.len() - advanced);
            assert_eq!(
                usize::from(reader.bits_in_buffer()),
                usize::from(count) + 8 * advanced
            );
            reader.drop_bits(count);
            for byte in &input[..advanced] {
                assert_eq!(reader.bits(8), u64::from(*byte));
                reader.drop_bits(8);
            }
            assert_eq!(reader.bits_in_buffer(), 0);
            assert_eq!(reader.pull_byte(), Ok(input[advanced]));
            assert_eq!(reader.bits(8), u64::from(input[advanced]));
        }
    }

    #[test]
    fn consecutive_refills_preserve_unread_cache_across_every_consumption_boundary() {
        let input = [
            0xb6, 0x1d, 0xd2, 0x8f, 4, 0xa9, 0xc3, 0x75, 0x6a, 0xe7, 0x13, 0x92, 0xfd, 0x51, 0x38,
            0x80, 0x5b, 0xc6, 0x29, 0x7d, 0x03, 0xa4, 0xee, 0x19, 0x62, 0xd8, 0x47, 0xb1, 0x95,
            0x2c, 0x70, 0xfa,
        ];
        for remaining in 0..64 {
            for consumed in 0..64 {
                let mut reader = BitReader::new(&input);
                assert_eq!(reader.need_bits(64), Ok(()));
                let mut position = 64 - usize::from(remaining);
                if remaining == 0 {
                    reader.drop_bits(63);
                    reader.drop_bits(1);
                } else {
                    reader.drop_bits(64 - remaining);
                }
                // SAFETY: eight bytes were pulled from a 32-byte input.
                unsafe { reader.refill() };
                if consumed > reader.bits_in_buffer() {
                    continue;
                }
                reader.drop_bits(consumed);
                position += usize::from(consumed);
                // SAFETY: the previous refill advanced by at most seven bytes.
                unsafe { reader.refill() };
                let end = reader.as_ptr() as usize - input.as_ptr() as usize;
                assert_eq!(usize::from(reader.bits_in_buffer()), end * 8 - position);
                while reader.bits_in_buffer() != 0 {
                    assert_eq!(
                        reader.bits(1),
                        u64::from((input[position / 8] >> (position % 8)) & 1)
                    );
                    reader.drop_bits(1);
                    position += 1;
                }
                assert_eq!(position, end * 8);
                assert_eq!(reader.pull_byte(), Ok(input[end]));
                assert_eq!(reader.bits(8), u64::from(input[end]));
            }
        }
    }

    #[test]
    fn returning_unused_bytes_preserves_the_unread_stream_with_and_without_cached_lookahead() {
        let input = [
            0xb6, 0x1d, 0xd2, 0x8f, 4, 0xa9, 0xc3, 0x75, 0x6a, 0xe7, 0x13, 0x92, 0xfd, 0x51, 0x38,
            0x80, 0x5b, 0xc6, 0x29, 0x7d, 0x03, 0xa4, 0xee, 0x19,
        ];
        for cached in [false, true] {
            for consumed in 0..=64 {
                let mut reader = BitReader::new(&input);
                assert_eq!(reader.need_bits(64), Ok(()));
                if consumed == 64 {
                    reader.drop_bits(63);
                    reader.drop_bits(1);
                } else {
                    reader.drop_bits(consumed);
                }
                if cached && reader.bits_in_buffer() < 64 {
                    // SAFETY: only eight bytes have been advanced in the 24-byte input.
                    unsafe { reader.refill() };
                }
                let mut position = usize::from(consumed);
                reader.return_unused_bytes();
                let count = usize::from(reader.bits_in_buffer());
                assert!(count < 8);
                assert_eq!(reader.hold() >> count, 0);
                let offset = reader.as_ptr() as usize - input.as_ptr() as usize;
                assert_eq!(offset * 8, position + count);
                while position < input.len() * 8 {
                    assert_eq!(reader.need_bits(1), Ok(()));
                    assert_eq!(
                        reader.bits(1),
                        u64::from((input[position / 8] >> (position % 8)) & 1)
                    );
                    reader.drop_bits(1);
                    position += 1;
                }
                assert_eq!(reader.need_bits(1), Err(ReturnCode::Ok));
            }
        }
    }

    #[test]
    fn dynamic_table_adapter_preserves_partial_input_and_error_frames() {
        use crate::inflate::header_state::{HeaderAction, Mode, Table};
        use crate::inflate::header_tables::HeaderResult;
        for (input, action, advanced, count, final_have) in [
            (&[][..], HeaderAction::NeedInput, 0, 0, 37),
            (&[0][..], HeaderAction::NeedInput, 1, 8, 37),
            (&[0, 0][..], HeaderAction::NeedInput, 2, 2, 0),
            (&[0, 0, 0][..], HeaderAction::NeedInput, 3, 1, 3),
            (&[30, 0, 0xa5][..], HeaderAction::InvalidCounts, 2, 2, 37),
        ] {
            let mut reader = BitReader::new(input);
            let (mut mode, mut saved) = (Mode::Table, Mode::Head);
            let (mut nlen, mut ndist, mut ncode, mut next, mut have) = (0, 0, 0, 0, 37);
            let (mut len_table, mut dist_table) = (Table::default(), Table::default());
            let sentinel = Code {
                op: 16,
                bits: 3,
                val: 123,
            };
            let mut lengths = [9u16; 320];
            let mut table = [sentinel; 128];
            let mut literals = [sentinel; crate::ENOUGH_LENS];
            let mut distances = [sentinel; crate::ENOUGH_DISTS];
            let mut work = [42u16; 288];
            assert_eq!(
                reader.read_header_and_tables(
                    &mut mode,
                    &mut saved,
                    &mut nlen,
                    &mut ndist,
                    &mut ncode,
                    &mut len_table,
                    &mut dist_table,
                    &mut next,
                    &mut lengths,
                    &mut have,
                    &mut table,
                    &mut literals,
                    &mut distances,
                    &mut work,
                ),
                HeaderResult::Reading(action)
            );
            assert_eq!(reader.as_ptr(), input.as_ptr().wrapping_add(advanced));
            assert_eq!(reader.as_slice(), &input[advanced..]);
            assert_eq!(
                (reader.hold(), reader.bits_in_buffer(), have),
                (0, count, final_have)
            );
            if action == HeaderAction::NeedInput {
                assert!(matches!(mode, Mode::Table | Mode::LenLens));
                assert_eq!(saved as u8, mode as u8);
            } else {
                assert!(matches!(mode, Mode::Bad));
                assert!(matches!(saved, Mode::Head));
            }
            for (index, value) in lengths.into_iter().enumerate() {
                assert_eq!(
                    value,
                    if final_have == 3 && (16..19).contains(&index) {
                        0
                    } else {
                        9
                    }
                );
            }
            assert_eq!(table, [sentinel; 128]);
            assert_eq!(literals, [sentinel; crate::ENOUGH_LENS]);
            assert_eq!(distances, [sentinel; crate::ENOUGH_DISTS]);
            assert_eq!(work, [42; 288]);
        }
    }

    #[test]
    fn dynamic_header_fields_resume_at_each_octet_and_preserve_unwritten_lengths() {
        let input = [0xb6u8, 0x1d, 0xd2];
        let expected = [
            (16, 6),
            (17, 6),
            (18, 6),
            (0, 6),
            (8, 1),
            (7, 4),
            (9, 4),
            (6, 6),
        ];
        let mut lengths = [u16::MAX; 23];
        let mut have = 0;
        let mut reader = BitReader::new(&[]);
        for (index, byte) in input.iter().enumerate() {
            // SAFETY: this octet remains alive throughout the reader's use.
            unsafe { reader.update_slice(byte, 1) };
            let before = lengths;
            let previous_have = have;
            assert_eq!(
                reader.read_header_lengths(&mut lengths, &mut have, expected.len()),
                if index == 2 {
                    Ok(())
                } else {
                    Err(ReturnCode::Ok)
                }
            );
            for slot in 0..lengths.len() {
                let expected_value = expected[previous_have..have]
                    .iter()
                    .find(|&&(symbol, _)| symbol == slot)
                    .map_or(before[slot], |&(_, value)| value);
                assert_eq!(lengths[slot], expected_value);
            }
            assert_eq!(have, [2, 5, 8][index]);
            assert_eq!(reader.bits_in_buffer(), [2, 1, 0][index]);
            assert_eq!(reader.bytes_remaining(), 0);
        }
        for (symbol, value) in expected {
            assert_eq!(lengths[symbol], value);
        }
    }

    #[test]
    fn header_symbol_steps_preserve_source_errors_lengths_and_raw_cached_state() {
        use crate::inflate::inftrees::{inflate_table, CodeType, InflateTable};

        let mut alphabet = [0; 19];
        for symbol in [0, 5, 16] {
            alphabet[symbol] = 2;
        }
        alphabet[17] = 3;
        alphabet[18] = 3;
        let mut table = [Code::default(); 128];
        let mut work = [0; 19];
        assert_eq!(
            inflate_table(CodeType::Codes, &alphabet, &mut table, 3, &mut work),
            InflateTable::Success { root: 3, used: 8 }
        );
        // Canonical codes 00/01/10/110/111, packed in low-first wire positions.
        for (symbol, code, bits, width, base) in [
            (0u16, 0u128, 2usize, 0usize, 1usize),
            (5, 2, 2, 0, 1),
            (16, 1, 2, 2, 3),
            (17, 3, 3, 3, 3),
            (18, 7, 3, 7, 11),
        ] {
            for extra in [0usize, ((1 << width) - 1) / 2, (1 << width) - 1] {
                let target = bits + width;
                let repeats = base + extra;
                let stream = code
                    | ((extra as u128) << bits)
                    | (0xda35_b69c_27e1_f048_519a_6c3e_82d7_b405u128 << target);
                for count in 0..=64u8 {
                    for len in 0..=3usize {
                        let input = [
                            (stream >> count) as u8,
                            (stream >> (u32::from(count) + 8)) as u8,
                            (stream >> (u32::from(count) + 16)) as u8,
                        ];
                        for cached in [false, true] {
                            let held = if cached {
                                (usize::from(count) + 8 * len).min(64)
                            } else {
                                usize::from(count)
                            };
                            let word = (stream & ((1u128 << held) - 1)) as u64;
                            for have in [0usize, 2] {
                                for capacity in [1, repeats.saturating_sub(1).max(1), repeats] {
                                    let total = have + capacity;
                                    let mut lengths = [9u16; 144];
                                    lengths[..have].fill(7);
                                    let mut expected_lengths = lengths;
                                    let mut next = have;
                                    let available = usize::from(count) + 8 * len;
                                    let complete = available >= target;
                                    let missing = symbol == 16 && have == 0;
                                    let fits = complete && !missing && repeats <= capacity;
                                    let expected = if !complete {
                                        Err(ReturnCode::Ok)
                                    } else if fits {
                                        let value = if symbol < 16 {
                                            symbol
                                        } else if symbol == 16 {
                                            7
                                        } else {
                                            0
                                        };
                                        expected_lengths[have..have + repeats].fill(value);
                                        Ok(())
                                    } else {
                                        Err(ReturnCode::DataError)
                                    };
                                    let dropped = if !complete {
                                        0
                                    } else if missing {
                                        bits
                                    } else {
                                        target
                                    };
                                    let advanced = target
                                        .saturating_sub(usize::from(count))
                                        .div_ceil(8)
                                        .min(len);
                                    let incoming =
                                        (stream >> count) & ((1u128 << (8 * advanced)) - 1);
                                    let loaded = (u128::from(word) | (incoming << count)) as u64;
                                    let mut reader = BitReader::new(&input[..len]);
                                    if len == 0 {
                                        // SAFETY: empty input admits a null pointer.
                                        unsafe { reader.update_slice(core::ptr::null(), 0) };
                                    }
                                    reader.bit_buffer = word;
                                    reader.bits_used = count;
                                    assert_eq!(
                                        reader.read_length_symbol(
                                            &table,
                                            3,
                                            &mut lengths,
                                            &mut next,
                                            total
                                        ),
                                        expected
                                    );
                                    assert_eq!(lengths, expected_lengths);
                                    assert_eq!(next, have + if fits { repeats } else { 0 });
                                    assert_eq!(reader.hold(), loaded >> dropped);
                                    assert_eq!(
                                        usize::from(reader.bits_in_buffer()),
                                        usize::from(count) + 8 * advanced - dropped
                                    );
                                    assert_eq!(reader.bytes_remaining(), len - advanced);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn repeat_input_expansion_preserves_lengths_and_bits_on_every_error_boundary() {
        let input = [0xb6u8, 0x1d];
        for code_bits in [1u8, 3, 7] {
            for (symbol, width, base) in [(16, 2usize, 3usize), (17, 3, 3), (18, 7, 11)] {
                for have in [0usize, 2] {
                    for count in 0..=64u8 {
                        let available = if count == 64 {
                            0xd31a_f6c5_87b9_42e7u64
                        } else {
                            0xd31a_f6c5_87b9_42e7u64 & ((1u64 << count) - 1)
                        };
                        for len in 0..=input.len() {
                            let pending = input[..len]
                                .iter()
                                .enumerate()
                                .fold(0u64, |bits, (index, &byte)| {
                                    bits | (u64::from(byte) << (8 * index))
                                });
                            let source = u128::from(available) | (u128::from(pending) << count);
                            let extra = ((source >> code_bits) & ((1u128 << width) - 1)) as usize;
                            let repeats = base + extra;
                            for total in [have, have + repeats - 1, have + repeats] {
                                for cached in [false, true] {
                                    let word = if cached { source as u64 } else { available };
                                    let mut reader = BitReader::new(&input[..len]);
                                    if len == 0 {
                                        // SAFETY: empty input admits a null pointer.
                                        unsafe { reader.update_slice(core::ptr::null(), 0) };
                                    }
                                    reader.bit_buffer = word;
                                    reader.bits_used = count;
                                    let mut lengths = [0xa55au16; 144];
                                    if have != 0 {
                                        lengths[..have].copy_from_slice(&[5, 7]);
                                    }
                                    let mut expected_lengths = lengths;
                                    let mut next = have;
                                    let target = usize::from(code_bits) + width;
                                    let complete = usize::from(count) + 8 * len >= target;
                                    let missing = symbol == 16 && have == 0;
                                    let fits = complete && !missing && have + repeats <= total;
                                    let expected = if !complete {
                                        Err(ReturnCode::Ok)
                                    } else if fits {
                                        expected_lengths[have..have + repeats]
                                            .fill(if symbol == 16 { 7 } else { 0 });
                                        Ok(())
                                    } else {
                                        Err(ReturnCode::DataError)
                                    };
                                    assert_eq!(
                                        reader.read_repeat_lengths(
                                            code_bits,
                                            symbol,
                                            &mut lengths,
                                            &mut next,
                                            total,
                                        ),
                                        expected
                                    );
                                    assert_eq!(lengths, expected_lengths);
                                    assert_eq!(next, have + if fits { repeats } else { 0 });
                                    let advanced = target
                                        .saturating_sub(usize::from(count))
                                        .div_ceil(8)
                                        .min(len);
                                    let dropped = if !complete {
                                        0
                                    } else if missing {
                                        usize::from(code_bits)
                                    } else {
                                        target
                                    };
                                    let prefix =
                                        u128::from(pending) & ((1u128 << (8 * advanced)) - 1);
                                    let loaded = (u128::from(word) | (prefix << count)) as u64;
                                    assert_eq!(reader.hold(), loaded >> dropped);
                                    assert_eq!(
                                        usize::from(reader.bits_in_buffer()),
                                        usize::from(count) + 8 * advanced - dropped
                                    );
                                    assert_eq!(reader.bytes_remaining(), len - advanced);
                                    if !complete {
                                        let before = (reader.hold(), reader.bits_in_buffer());
                                        assert_eq!(
                                            reader.read_repeat_lengths(
                                                code_bits,
                                                symbol,
                                                &mut lengths,
                                                &mut next,
                                                total,
                                            ),
                                            Err(ReturnCode::Ok)
                                        );
                                        assert_eq!(lengths, expected_lengths);
                                        assert_eq!(next, have);
                                        assert_eq!(
                                            (reader.hold(), reader.bits_in_buffer()),
                                            before
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn repeat_extra_parsing_preserves_error_precedence_raw_state_and_cached_input() {
        let input = [0xb6u8, 0x1d, 0xd2];
        for code_bits in 1..=7u8 {
            for (symbol, width) in [(16, 2usize), (17, 3), (18, 7)] {
                for have in [0, 1] {
                    for count in 0..=64u8 {
                        let available = if count == 64 {
                            0xd31a_f6c5_87b9_42e7u64
                        } else {
                            0xd31a_f6c5_87b9_42e7u64 & ((1u64 << count) - 1)
                        };
                        for len in 0..=input.len() {
                            let pending = input[..len]
                                .iter()
                                .enumerate()
                                .fold(0u64, |bits, (index, &byte)| {
                                    bits | (u64::from(byte) << (8 * index))
                                });
                            let source = u128::from(available) | (u128::from(pending) << count);
                            for cached in [false, true] {
                                let word = if cached { source as u64 } else { available };
                                let mut reader = BitReader::new(&input[..len]);
                                if len == 0 {
                                    // SAFETY: empty input admits a null pointer.
                                    unsafe { reader.update_slice(core::ptr::null(), 0) };
                                }
                                reader.bit_buffer = word;
                                reader.bits_used = count;
                                let target = usize::from(code_bits) + width;
                                let complete = usize::from(count) + 8 * len >= target;
                                let missing_previous = complete && symbol == 16 && have == 0;
                                let expected = if !complete {
                                    Err(ReturnCode::Ok)
                                } else if missing_previous {
                                    Err(ReturnCode::DataError)
                                } else {
                                    Ok(((source >> code_bits) & ((1u128 << width) - 1)) as u16)
                                };
                                assert_eq!(
                                    reader.read_repeat_extra(code_bits, symbol, have),
                                    expected
                                );
                                let consumed = target
                                    .saturating_sub(usize::from(count))
                                    .div_ceil(8)
                                    .min(len);
                                let discarded = if !complete {
                                    0
                                } else if missing_previous {
                                    usize::from(code_bits)
                                } else {
                                    target
                                };
                                let prefix = pending & ((1u64 << (8 * consumed)) - 1);
                                let loaded =
                                    (u128::from(word) | (u128::from(prefix) << count)) as u64;
                                assert_eq!(
                                    (reader.hold(), usize::from(reader.bits_in_buffer())),
                                    (
                                        loaded >> discarded,
                                        usize::from(count) + 8 * consumed - discarded
                                    )
                                );
                                assert_eq!(reader.bytes_remaining(), len - consumed);
                                if !complete {
                                    let before = (reader.hold(), reader.bits_in_buffer());
                                    assert_eq!(
                                        reader.read_repeat_extra(code_bits, symbol, have),
                                        Err(ReturnCode::Ok)
                                    );
                                    assert_eq!((reader.hold(), reader.bits_in_buffer()), before);
                                }
                            }
                        }
                    }
                }
            }
        }
        for (symbol, expected) in [(16, 1), (17, 5), (18, 101)] {
            assert_eq!(
                BitReader::new(&[0x2d, 0x03]).read_repeat_extra(3, symbol, 1),
                Ok(expected)
            );
        }
    }

    #[test]
    fn code_length_lookup_matches_rfc_canonical_example_and_wire_order() {
        use crate::inflate::inftrees::{inflate_table, CodeType, InflateTable};

        let lengths = [3u16, 3, 3, 3, 3, 2, 4, 4];
        let mut table = [Code::default(); 16];
        let mut work = [0; 8];
        assert_eq!(
            inflate_table(CodeType::Codes, &lengths, &mut table, 4, &mut work),
            InflateTable::Success { root: 4, used: 16 }
        );
        // Literal RFC 1951 3.2.2 codes, packed with the first wire bit lowest.
        for (symbol, (word, width)) in [
            (2u64, 3u8),
            (6, 3),
            (1, 3),
            (5, 3),
            (3, 3),
            (0, 2),
            (7, 4),
            (15, 4),
        ]
        .into_iter()
        .enumerate()
        {
            let expected = Code {
                op: 0,
                bits: width,
                val: symbol as u16,
            };
            let unread = [0x5au8];
            let mut reader = BitReader::new(&unread);
            reader.bit_buffer = word;
            reader.bits_used = width;
            assert_eq!(reader.read_code_length(&table, 4), Ok(expected));
            assert_eq!((reader.hold(), reader.bits_in_buffer()), (word, width));
            assert_eq!(reader.bytes_remaining(), 1);
            for count in 0..width {
                // SAFETY: empty input admits a null pointer.
                unsafe { reader.update_slice(core::ptr::null(), 0) };
                reader.bit_buffer = word & ((1u64 << count) - 1);
                reader.bits_used = count;
                let before = reader.hold();
                assert_eq!(reader.read_code_length(&table, 4), Err(ReturnCode::Ok));
                assert_eq!((reader.hold(), reader.bits_in_buffer()), (before, count));
                assert_eq!(reader.bytes_remaining(), 0);
            }
            let encoded = [word as u8];
            let mut reader = BitReader::new(&encoded);
            assert_eq!(reader.read_code_length(&table, 4), Ok(expected));
            assert_eq!((reader.hold(), reader.bits_in_buffer()), (word, 8));
            assert_eq!(reader.bytes_remaining(), 0);
        }
    }

    #[test]
    fn lazy_code_length_lookup_preserves_short_codes_cache_input_and_raw_registers() {
        use crate::inflate::inftrees::{inflate_table, CodeType, InflateTable};

        let input = [0xb6u8, 0x1d];
        for root in 1..=7usize {
            let mut lengths = [0u16; 19];
            for (index, length) in lengths[..root].iter_mut().enumerate() {
                *length = (index + 1) as u16;
            }
            lengths[root] = root as u16;
            let mut table = [Code::default(); 128];
            let mut work = [0; 19];
            assert_eq!(
                inflate_table(CodeType::Codes, &lengths, &mut table, root, &mut work),
                InflateTable::Success {
                    root,
                    used: 1 << root
                }
            );
            for pattern in 0..(1u64 << root) {
                for count in 0..=64u8 {
                    let seed = 0xa591_3ce7_42d8_b600 | pattern;
                    let available = if count == 64 {
                        seed
                    } else {
                        seed & ((1u64 << count) - 1)
                    };
                    let prefix_length =
                        ((available.trailing_ones() as usize).min(root) + 1).min(root);
                    for len in 0..=input.len() {
                        let pending = input[..len]
                            .iter()
                            .enumerate()
                            .fold(0u64, |bits, (index, &byte)| {
                                bits | (u64::from(byte) << (8 * index))
                            });
                        let source = u128::from(available) | (u128::from(pending) << count);
                        for cached in [false, true] {
                            let word = if cached { source as u64 } else { available };
                            let mut reader = BitReader::new(&input[..len]);
                            if len == 0 {
                                // SAFETY: empty input admits a null pointer.
                                unsafe { reader.update_slice(core::ptr::null(), 0) };
                            }
                            reader.bit_buffer = word;
                            reader.bits_used = count;
                            let advanced =
                                usize::from(usize::from(count) < prefix_length && len != 0);
                            let symbol = (source as u64).trailing_ones() as usize;
                            let symbol = symbol.min(root);
                            let expected = if usize::from(count) >= prefix_length || len != 0 {
                                Ok(Code {
                                    op: 0,
                                    bits: (symbol + 1).min(root) as u8,
                                    val: symbol as u16,
                                })
                            } else {
                                Err(ReturnCode::Ok)
                            };
                            assert_eq!(reader.read_code_length(&table, root), expected);
                            let prefix = if advanced == 0 { 0 } else { pending & 255 };
                            let loaded = (u128::from(word) | (u128::from(prefix) << count)) as u64;
                            assert_eq!(
                                (reader.hold(), usize::from(reader.bits_in_buffer())),
                                (loaded, usize::from(count) + 8 * advanced)
                            );
                            assert_eq!(reader.bytes_remaining(), len - advanced);
                            let before = (
                                reader.hold(),
                                reader.bits_in_buffer(),
                                reader.bytes_remaining(),
                            );
                            assert_eq!(reader.read_code_length(&table, root), expected);
                            assert_eq!(
                                (
                                    reader.hold(),
                                    reader.bits_in_buffer(),
                                    reader.bytes_remaining()
                                ),
                                before
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn null_empty_input_preserves_buffered_state_across_input_adapters() {
        for count in 0..=64u8 {
            let word = if count == 64 {
                u64::MAX
            } else {
                (1u64 << count) - 1
            };
            let mut reader = BitReader::new(&[]);
            // SAFETY: empty input admits a null pointer.
            unsafe { reader.update_slice(core::ptr::null(), 0) };
            reader.bit_buffer = word;
            reader.bits_used = count;
            assert!(reader.as_slice().is_empty());
            for target in 0..=64usize {
                let mut filled = reader;
                assert_eq!(
                    filled.need_bits(target),
                    if usize::from(count) >= target {
                        Ok(())
                    } else {
                        Err(ReturnCode::Ok)
                    }
                );
                assert_eq!((filled.hold(), filled.bits_in_buffer()), (word, count));
                assert!(filled.as_ptr().is_null());
            }
            let mut counts = reader;
            assert_eq!(
                counts.read_header_counts(),
                if count >= 14 {
                    Ok((288, 32, 19))
                } else {
                    Err(ReturnCode::Ok)
                }
            );
            let discarded = if count >= 14 { 14 } else { 0 };
            assert_eq!(
                (counts.hold(), counts.bits_in_buffer()),
                (word >> discarded, count - discarded)
            );
            assert!(counts.as_ptr().is_null());

            let mut distance = reader;
            let (mut offset, mut back) = (24577, 35);
            let result =
                distance.read_payload_distance_extra(13, &mut offset, &mut back, 32768, true);
            if count >= 13 {
                assert!(matches!(
                    result,
                    Ok(super::super::header_state::Mode::Match)
                ));
                assert_eq!((offset, back), (32768, 48));
            } else {
                assert!(matches!(result, Err(ReturnCode::Ok)));
                assert_eq!((offset, back), (24577, 35));
            }
            let discarded = if count >= 13 { 13 } else { 0 };
            assert_eq!(
                (distance.hold(), distance.bits_in_buffer()),
                (word >> discarded, count - discarded)
            );
            assert!(distance.as_ptr().is_null());

            let mut lengths = [u16::MAX; 19];
            let mut have = 0;
            let mut fields = reader;
            assert_eq!(
                fields.read_header_lengths(&mut lengths, &mut have, 1),
                if count >= 3 {
                    Ok(())
                } else {
                    Err(ReturnCode::Ok)
                }
            );
            let discarded = if count >= 3 { 3 } else { 0 };
            assert_eq!(
                (fields.hold(), fields.bits_in_buffer()),
                (word >> discarded, count - discarded)
            );
            assert!(fields.as_ptr().is_null());

            let mut table = [Code {
                op: 0,
                bits: 0,
                val: 0,
            }; 128];
            let mut work = [u16::MAX; 19];
            lengths.fill(u16::MAX);
            have = 0;
            let mut constructed = reader;
            assert_eq!(
                constructed.read_code_length_table(
                    &mut lengths,
                    &mut have,
                    1,
                    &mut table,
                    &mut work
                ),
                if count >= 3 {
                    Ok(crate::inflate::inftrees::InflateTable::InvalidCode)
                } else {
                    Err(ReturnCode::Ok)
                }
            );
            assert_eq!(
                (constructed.hold(), constructed.bits_in_buffer()),
                (word >> discarded, count - discarded)
            );
            assert!(constructed.as_ptr().is_null());
        }
    }

    #[test]
    fn dynamic_header_counts_cover_all_counts_cache_states_and_partial_input() {
        let input = [0xb6u8, 0x1d, 0xd2];
        for initial_count in 0..=64u8 {
            let available = if initial_count == 64 {
                0xa591_3ce7_42d8_b60fu64
            } else {
                0xa591_3ce7_42d8_b60fu64 & ((1u64 << initial_count) - 1)
            };
            for len in 0..=input.len() {
                let pending = input[..len]
                    .iter()
                    .enumerate()
                    .fold(0u64, |bits, (index, &byte)| {
                        bits | (u64::from(byte) << (8 * index))
                    });
                let source = u128::from(available) | (u128::from(pending) << initial_count);
                for cached in [false, true] {
                    let initial_word = if cached { source as u64 } else { available };
                    let mut reader = BitReader::new(&input[..len]);
                    reader.bit_buffer = initial_word;
                    reader.bits_used = initial_count;
                    let complete = usize::from(initial_count) + 8 * len >= 14;
                    assert_eq!(
                        reader.read_header_counts(),
                        if complete {
                            Ok((
                                (source & 31) as usize + 257,
                                ((source >> 5) & 31) as usize + 1,
                                ((source >> 10) & 15) as usize + 4,
                            ))
                        } else {
                            Err(ReturnCode::Ok)
                        }
                    );
                    let consumed = 14usize
                        .saturating_sub(usize::from(initial_count))
                        .div_ceil(8)
                        .min(len);
                    let discarded = if complete { 14 } else { 0 };
                    let prefix = pending & ((1u64 << (8 * consumed)) - 1);
                    let loaded =
                        (u128::from(initial_word) | (u128::from(prefix) << initial_count)) as u64;
                    assert_eq!(reader.hold(), loaded >> discarded);
                    assert_eq!(
                        usize::from(reader.bits_in_buffer()),
                        usize::from(initial_count) + 8 * consumed - discarded
                    );
                    assert_eq!(reader.bytes_remaining(), len - consumed);
                    if !complete {
                        let before = (reader.hold(), reader.bits_in_buffer());
                        assert_eq!(reader.read_header_counts(), Err(ReturnCode::Ok));
                        assert_eq!((reader.hold(), reader.bits_in_buffer()), before);
                    }
                }
            }
        }
        for (input, expected) in [
            ([0xb6u8, 0x1d], (279, 14, 11)),
            ([0xff, 0xff], (288, 32, 19)),
            ([0, 0], (257, 1, 4)),
        ] {
            assert_eq!(BitReader::new(&input).read_header_counts(), Ok(expected));
        }
    }

    #[test]
    fn complete_header_reader_covers_cached_input_all_counts_and_partial_headers() {
        let input = [0xb6u8, 0x1d, 0xd2, 0x8f, 4, 0xa9, 0xc3, 0x75];
        let order = [
            16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
        ];
        for initial_count in 0..=64u8 {
            let available = if initial_count == 64 {
                0xa591_3ce7_42d8_b60fu64
            } else {
                0xa591_3ce7_42d8_b60fu64 & ((1u64 << initial_count) - 1)
            };
            for len in 0..=input.len() {
                let pending = input[..len]
                    .iter()
                    .enumerate()
                    .fold(0u64, |bits, (index, &byte)| {
                        bits | (u64::from(byte) << (8 * index))
                    });
                let source = u128::from(available) | (u128::from(pending) << initial_count);
                for cached in [false, true] {
                    let initial_word = if cached { source as u64 } else { available };
                    for target in 0..=19 {
                        for start in 0..=target {
                            let mut lengths = [u16::MAX; 23];
                            for &symbol in &order[..start] {
                                lengths[symbol] = 5;
                            }
                            let before = lengths;
                            let mut have = start;
                            let mut count = initial_count;
                            let mut word = initial_word;
                            let (consumed, complete) = super::super::header_lengths::read_lengths(
                                &mut word,
                                &mut count,
                                &input[..len],
                                &mut lengths,
                                &mut have,
                                target,
                            );
                            let required = (3 * (target - start))
                                .saturating_sub(usize::from(initial_count))
                                .div_ceil(8);
                            let fields =
                                (target - start).min((usize::from(initial_count) + 8 * len) / 3);
                            assert_eq!(consumed, required.min(len));
                            assert_eq!(complete, have == target);
                            assert_eq!(have, start + fields);
                            assert_eq!(
                                usize::from(count),
                                usize::from(initial_count) + 8 * consumed - 3 * fields
                            );
                            let prefix = if consumed == 8 {
                                pending
                            } else {
                                pending & ((1u64 << (8 * consumed)) - 1)
                            };
                            let loaded = (u128::from(initial_word)
                                | (u128::from(prefix) << initial_count))
                                as u64;
                            assert_eq!(word, loaded >> (3 * fields));
                            for slot in 0..lengths.len() {
                                let position = order.iter().position(|&symbol| symbol == slot);
                                assert_eq!(
                                    lengths[slot],
                                    match position {
                                        Some(position) if start <= position && position < have =>
                                            ((source >> (3 * (position - start))) & 7) as u16,
                                        _ => before[slot],
                                    }
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn slice_fill_preserves_partial_exhaustion_and_exact_input_accounting() {
        let input = [0xb6, 0x1d, 0xd2, 0x8f, 4, 0xa9, 0xc3, 0x75, 0x6a];
        for len in 0..=input.len() {
            for discarded in 0..=8 {
                if len == 0 && discarded != 0 {
                    continue;
                }
                let mut initial = BitReader::new(&input[..len]);
                if len != 0 {
                    assert_eq!(initial.pull_byte(), Ok(input[0]));
                    initial.drop_bits(discarded);
                }
                for target in 0..=56 {
                    let mut reader = initial;
                    let position = usize::from(discarded);
                    let loaded = usize::from(len != 0);
                    let end = len.min(loaded.max((position + target).div_ceil(8)));
                    let expected_count = end * 8 - position;
                    let expected = if expected_count >= target {
                        Ok(())
                    } else {
                        Err(ReturnCode::Ok)
                    };
                    assert_eq!(reader.need_bits(target), expected);
                    assert_eq!(reader.bytes_remaining(), len - end);
                    assert_eq!(usize::from(reader.bits_in_buffer()), expected_count);
                    for offset in position..end * 8 {
                        assert_eq!(
                            reader.bits(1),
                            u64::from((input[offset / 8] >> (offset % 8)) & 1)
                        );
                        reader.drop_bits(1);
                    }
                    assert_eq!(reader.bits_in_buffer(), 0);
                }
            }
        }
    }
}
