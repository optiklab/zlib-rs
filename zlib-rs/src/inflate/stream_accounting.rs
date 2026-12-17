use super::{input_count, output_count, BitReader, Mode, Writer};
use crate::{InflateFlush, ReturnCode};
use core::ffi::c_ulong;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[allow(clippy::too_many_arguments)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires
        reader.valid(), old(writer).valid(),
        old(next_in).addr() as nat + reader.consumed() == reader.pointer().addr(),
        reader.remaining() <= u32::MAX,
        old(writer).capacity_spec() <= u32::MAX,
        old(writer).capacity_spec() - old(writer).filled_spec() <= available
            <= old(writer).capacity_spec(),
    ensures
        *final(writer) == *old(writer),
        result.0 == reader.consumed(),
        result.1 == old(writer).filled_spec() - (old(writer).capacity_spec() - available),
        result.1 <= old(writer).filled_spec(),
        *final(total_in) as nat == (*old(total_in) as nat + result.0 as nat) % (c_ulong::MAX as nat + 1),
        *final(total) as nat == (*old(total) as nat + result.1 as nat) % (usize::MAX as nat + 1),
        *final(total_out) as nat == *final(total) as nat % (c_ulong::MAX as nat + 1),
        *final(avail_in) == reader.remaining(), *final(next_in) == reader.pointer() as *mut u8,
        *final(avail_out) == old(writer).capacity_spec() - old(writer).filled_spec(),
        final(next_out)@.provenance == old(writer).pointer_spec()@.provenance,
        final(next_out).addr() == old(writer).pointer_spec().addr() + old(writer).filled_spec(),
        forall|base: nat|
            #[trigger] output_count::accounts(base, *old(total), (old(writer).capacity_spec() - available) as nat) ==>
                output_count::accounts(base, *final(total), old(writer).filled_spec() as nat),
))]
pub(super) fn settle(
    reader: &BitReader<'_>,
    writer: &mut Writer<'_>,
    available: usize,
    total: &mut usize,
    next_in: &mut *mut u8,
    avail_in: &mut u32,
    total_in: &mut c_ulong,
    next_out: &mut *mut u8,
    avail_out: &mut u32,
    total_out: &mut c_ulong,
) -> (usize, usize) {
    #[cfg(verus_keep_ghost)]
    proof! { writer.storage_len(); }
    let in_read = reader.as_ptr() as usize - *next_in as usize;
    let (next_total, out_written) =
        output_count::finish(*total, available, writer.capacity(), writer.len());
    *total_in = input_count::add(*total_in, in_read);
    *total = next_total;
    *total_out = *total as _;
    *avail_in = reader.bytes_remaining() as u32;
    *next_in = reader.as_ptr() as *mut u8;
    *avail_out = (writer.capacity() - writer.len()) as u32;
    *next_out = writer.next_out() as *mut u8;
    #[cfg(verus_keep_ghost)]
    proof! {
        assert((*total as c_ulong) as u128 == *total as u128 % ((c_ulong::MAX as u128 + 1) as u128))
            by (bit_vector);
    }
    (in_read, out_written)
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == if code == ReturnCode::Ok
        && (consumed == 0 && written == 0 || flush == InflateFlush::Finish) {
            ReturnCode::BufError
        } else { code },
        code == ReturnCode::StreamEnd ==> result == ReturnCode::StreamEnd,
        code != ReturnCode::Ok ==> result == code,
))]
pub(super) fn finish_code(
    code: ReturnCode,
    flush: InflateFlush,
    consumed: usize,
    written: usize,
) -> ReturnCode {
    if ((consumed == 0 && written == 0) || matches!(flush, InflateFlush::Finish))
        && matches!(code, ReturnCode::Ok)
    {
        ReturnCode::BufError
    } else {
        code
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == (size != 0 || written != 0
        && !matches!(mode, Mode::Bad | Mode::Mem | Mode::Sync)
        && (!matches!(mode, Mode::Check | Mode::Length | Mode::Bad | Mode::Mem | Mode::Sync)
            || !matches!(flush, InflateFlush::Finish))),
))]
pub(super) fn window_update_required(
    size: usize,
    mode: Mode,
    flush: InflateFlush,
    written: usize,
) -> bool {
    let valid_mode = !matches!(mode, Mode::Bad | Mode::Mem | Mode::Sync);
    let not_done = !matches!(
        mode,
        Mode::Check | Mode::Length | Mode::Bad | Mode::Mem | Mode::Sync
    );
    size != 0
        || (written != 0 && valid_mode && (not_done || !matches!(flush, InflateFlush::Finish)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stream_finish_policy_matches_original_enum_comparisons() {
        for code in [
            ReturnCode::Ok,
            ReturnCode::StreamEnd,
            ReturnCode::NeedDict,
            ReturnCode::ErrNo,
            ReturnCode::StreamError,
            ReturnCode::DataError,
            ReturnCode::MemError,
            ReturnCode::BufError,
            ReturnCode::VersionError,
        ] {
            for flush in [
                InflateFlush::NoFlush,
                InflateFlush::SyncFlush,
                InflateFlush::Finish,
                InflateFlush::Block,
                InflateFlush::Trees,
            ] {
                for consumed in [0, 1] {
                    for written in [0, 1] {
                        let expected = if ((consumed == 0 && written == 0)
                            || flush == InflateFlush::Finish)
                            && code == ReturnCode::Ok
                        {
                            ReturnCode::BufError
                        } else {
                            code
                        };
                        assert_eq!(finish_code(code, flush, consumed, written), expected);
                    }
                }
            }
        }
    }

    #[test]
    fn stream_accounting_preserves_owners_and_counts_only_unsettled_output() {
        let input = [11, 12, 13];
        for consumed in 0..=input.len() {
            for counted in 0..=3 {
                for initial in [0, usize::MAX - 1, usize::MAX] {
                    let mut reader = BitReader::new(&input);
                    for _ in 0..consumed {
                        reader.need_bits(8).unwrap();
                        reader.drop_bits(8);
                    }
                    let mut output = [0xa5; 7];
                    let mut writer = Writer::new(&mut output[1..6]);
                    for byte in [41, 42, 43] {
                        writer.push(byte);
                    }
                    let mut next_in = input.as_ptr() as *mut u8;
                    let mut avail_in = input.len() as u32;
                    let mut total_in = c_ulong::MAX;
                    let mut next_out = core::ptr::null_mut();
                    let mut avail_out = 5;
                    let mut total_out = 0;
                    let mut total = initial.wrapping_add(counted);
                    let expected_next_out = writer.next_out() as *mut u8;
                    assert_eq!(
                        settle(
                            &reader,
                            &mut writer,
                            5 - counted,
                            &mut total,
                            &mut next_in,
                            &mut avail_in,
                            &mut total_in,
                            &mut next_out,
                            &mut avail_out,
                            &mut total_out,
                        ),
                        (consumed, 3 - counted)
                    );
                    assert_eq!(total, initial.wrapping_add(3));
                    assert_eq!(total_out, total as c_ulong);
                    assert_eq!(total_in, c_ulong::MAX.wrapping_add(consumed as c_ulong));
                    assert_eq!(next_in, input[consumed..].as_ptr() as *mut u8);
                    assert_eq!(avail_in as usize, input.len() - consumed);
                    assert_eq!(next_out, expected_next_out);
                    assert_eq!(avail_out, 2);
                    assert_eq!(reader.as_slice(), &input[consumed..]);
                    assert_eq!(writer.filled(), &[41, 42, 43]);
                    assert_eq!(output, [0xa5, 41, 42, 43, 0xa5, 0xa5, 0xa5]);
                }
            }
        }
    }
}
