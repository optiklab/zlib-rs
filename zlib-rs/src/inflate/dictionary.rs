#![forbid(unsafe_code)]

#[cfg(not(verus_keep_ghost))]
use super::{Mode, Window};
use crate::ReturnCode;
#[cfg(verus_keep_ghost)]
use crate::{header_state::Mode, window_owned::Window};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires old(window).valid(), old(window).ring_valid(), old(window).storage_initialized(),
    ensures final(window).valid(), final(window).ring_valid(), final(window).storage_initialized(),
        final(window).capacity_spec() == old(window).capacity_spec(),
        final(window).size_spec() == old(window).size_spec(),
        final(window).pointer_spec() == old(window).pointer_spec(),
        final(window).released() == old(window).released(),
        final(window).owns_storage() == old(window).owns_storage(),
        result == (if wrap != 0 && mode != Mode::Dict { ReturnCode::StreamError }
            else if mode == Mode::Dict && identifier != expected { ReturnCode::DataError }
            else { ReturnCode::Ok }),
        result != ReturnCode::Ok ==> (
            final(window).contents() == old(window).contents()
            && final(window).history() == old(window).history()
            && final(window).have_spec() == old(window).have_spec()
            && final(window).next_spec() == old(window).next_spec()
            && *final(flags) == *old(flags)),
        result == ReturnCode::Ok ==> (
            *final(flags) == *old(flags) | 2u8
            && final(window).have_spec() == (if dictionary.len() >= old(window).size_spec() - old(window).have_spec() {
                old(window).size_spec()
            } else { (old(window).have_spec() + dictionary.len()) as usize })
            && final(window).history() == (old(window).history() + dictionary@)
                .skip(old(window).have_spec() as int + dictionary.len() as int - final(window).have_spec())
            && final(window).contents().skip(final(window).size_spec() as int)
                == old(window).contents().skip(old(window).size_spec() as int)),
))]
pub(crate) fn install(
    window: &mut Window<'_>,
    flags: &mut u8,
    wrap: u8,
    mode: Mode,
    expected: u32,
    identifier: u32,
    dictionary: &[u8],
) -> ReturnCode {
    if wrap != 0 && !matches!(mode, Mode::Dict) {
        return ReturnCode::StreamError;
    }
    if matches!(mode, Mode::Dict) && identifier != expected {
        return ReturnCode::DataError;
    }
    window.append_without_checksum(dictionary);
    *flags |= 2;
    ReturnCode::Ok
}
