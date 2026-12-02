#![forbid(unsafe_code)]

#[cfg(not(verus_keep_ghost))]
use super::{
    bitreader::{buffer, BitReader},
    header_state,
    header_state::{Mode, Table},
    reset_config, Window,
};
use crate::ReturnCode;
#[cfg(verus_keep_ghost)]
use crate::{
    bit_specs,
    bitreader_owned::BitReader,
    buffer, header_state,
    header_state::{Codes, Mode, Table},
    reset_config,
    window_owned::Window,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires old(history).valid(),
    ensures result.is_ok() == reset_config::accepted(bits),
        final(history).valid(),
        final(history).capacity_spec() == old(history).capacity_spec(),
        final(history).size_spec() == old(history).size_spec(),
        final(history).pointer_spec() == old(history).pointer_spec(),
        final(history).contents() == old(history).contents(),
        final(history).storage_initialized() == old(history).storage_initialized(),
        final(history).released() == old(history).released(),
        final(history).owns_storage() == old(history).owns_storage(),
        old(history).ring_valid() ==> final(history).ring_valid(),
        match result {
            Ok(()) => *final(wrap) as int == reset_config::wrapper(bits)
                && *final(wbits) as int == reset_config::width(bits)
                && final(history).have_spec() == 0 && final(history).next_spec() == 0
                && final(history).history() == Seq::<u8>::empty() && *final(error) == None,
            Err(trace) => trace == (bits >= -15)
                && *final(wrap) == *old(wrap) && *final(wbits) == *old(wbits)
                && *final(error) == *old(error)
                && final(history).have_spec() == old(history).have_spec()
                && final(history).next_spec() == old(history).next_spec()
                && final(history).history() == old(history).history(),
        },
))]
pub(crate) fn configure_window(
    bits: i32,
    wrap: &mut u8,
    wbits: &mut u8,
    history: &mut Window<'_>,
    error: &mut Option<&'static str>,
) -> Result<(), bool> {
    match reset_config::configure(bits, wrap, wbits) {
        Err(trace) => Err(trace),
        Ok(()) => {
            window(history, error);
            Ok(())
        }
    }
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(
    requires old(window).valid(),
    ensures final(window).valid(), final(window).have_spec() == 0,
        final(window).next_spec() == 0, final(window).history() == Seq::<u8>::empty(),
        final(window).capacity_spec() == old(window).capacity_spec(),
        final(window).size_spec() == old(window).size_spec(),
        final(window).pointer_spec() == old(window).pointer_spec(),
        final(window).contents() == old(window).contents(),
        final(window).storage_initialized() == old(window).storage_initialized(),
        final(window).released() == old(window).released(),
        final(window).owns_storage() == old(window).owns_storage(),
        old(window).ring_valid() ==> final(window).ring_valid(),
        *final(error) == None,
))]
pub(crate) fn window(window: &mut Window<'_>, error: &mut Option<&'static str>) {
    window.clear();
    *error = None;
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(
    ensures *final(total_in) == 0, *final(total_out) == 0, *final(total) == 0,
        (*final(message)).addr() == 0,
))]
pub(crate) fn totals(
    total_in: &mut core::ffi::c_ulong,
    total_out: &mut core::ffi::c_ulong,
    total: &mut usize,
    message: &mut *mut core::ffi::c_char,
) {
    *total_in = 0;
    *total_out = 0;
    *total = 0;
    *message = core::ptr::null_mut();
}

#[inline]
#[allow(clippy::too_many_arguments)]
#[cfg_attr(verus_keep_ghost, verus_spec(
    ensures *final(adler) == (if wrap == 0 { *old(adler) } else { (wrap & 1) as core::ffi::c_ulong }),
        *final(mode) == Mode::Head, *final(next) == 0,
        final(len_table).codes == Codes::Fixed && final(len_table).bits == 0,
        final(dist_table).codes == Codes::Fixed && final(dist_table).bits == 0,
        *final(checksum) == 1, *final(flags) == (*old(flags) & 252u8) | 4u8,
        *final(gzip_flags) == -1, *final(dmax) == 32768,
))]
pub(crate) fn metadata(
    wrap: u8,
    adler: &mut core::ffi::c_ulong,
    mode: &mut Mode,
    next: &mut usize,
    len_table: &mut Table,
    dist_table: &mut Table,
    checksum: &mut u32,
    flags: &mut u8,
    gzip_flags: &mut i32,
    dmax: &mut usize,
) {
    #[cfg(verus_keep_ghost)]
    proof_decl! { let ghost original_flags = *flags; }
    if wrap != 0 {
        // Retain the reset convention expected by the Java compatibility tests.
        *adler = (wrap & 1) as _;
    }
    header_state::reset_header_state(mode, next, len_table, dist_table);
    *checksum = 1;
    *flags &= !1;
    *flags &= !2;
    *flags |= 4;
    #[cfg(verus_keep_ghost)]
    proof! {
        assert((original_flags & !1u8) & !2u8 | 4u8 == (original_flags & 252u8) | 4u8)
            by (bit_vector);
    }
    *gzip_flags = -1;
    *dmax = 32768;
}

#[inline]
#[allow(clippy::too_many_arguments)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == ReturnCode::Ok,
        *final(total_in) == 0, *final(total_out) == 0, *final(total) == 0,
        (*final(message)).addr() == 0,
        *final(adler) == (if wrap == 0 { *old(adler) } else { (wrap & 1) as core::ffi::c_ulong }),
        *final(mode) == Mode::Head, *final(next) == 0,
        final(len_table).codes == Codes::Fixed && final(len_table).bits == 0,
        final(dist_table).codes == Codes::Fixed && final(dist_table).bits == 0,
        *final(checksum) == 1, *final(flags) == (*old(flags) & 252u8) | 4u8,
        *final(gzip_flags) == -1, *final(dmax) == 32768,
        final(head).is_none(), *final(back) == usize::MAX,
        final(input).valid(), final(input).cache_valid(), final(input).clean_cache(),
        final(input).remaining() == 0, final(input).source() == Seq::<u8>::empty(),
        final(input).word() == 0, final(input).count() == 0,
))]
pub(crate) fn keep<H>(
    total_in: &mut core::ffi::c_ulong,
    total_out: &mut core::ffi::c_ulong,
    total: &mut usize,
    message: &mut *mut core::ffi::c_char,
    wrap: u8,
    adler: &mut core::ffi::c_ulong,
    mode: &mut Mode,
    next: &mut usize,
    len_table: &mut Table,
    dist_table: &mut Table,
    checksum: &mut u32,
    flags: &mut u8,
    gzip_flags: &mut i32,
    dmax: &mut usize,
    head: &mut Option<H>,
    input: &mut BitReader<'_>,
    back: &mut usize,
) -> ReturnCode {
    totals(total_in, total_out, total, message);
    metadata(
        wrap, adler, mode, next, len_table, dist_table, checksum, flags, gzip_flags, dmax,
    );
    *head = None;
    input.reset();
    *back = usize::MAX;
    ReturnCode::Ok
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(
    ensures *final(ptr) == *final(end), final(ptr).addr() != 0,
        *final(word) == 0, *final(count) == 0,
        bit_specs::buffered_bits(*final(word), *final(count)) == Seq::<bool>::empty(),
        forall|pending: Seq<bool>|
            #[trigger] bit_specs::cached_suffix(*final(word), *final(count), pending),
))]
pub(crate) fn reader(ptr: &mut *const u8, end: &mut *const u8, word: &mut u64, count: &mut u8) {
    let empty: &mut [u8] = &mut [];
    *ptr = empty.as_mut_ptr() as *const u8;
    *end = *ptr;
    buffer::reset_bits(word, count);
}
