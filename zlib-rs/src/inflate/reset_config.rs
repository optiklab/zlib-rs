#![forbid(unsafe_code)]

#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg(verus_keep_ghost)]
verus! {
// RFC mapping: zlib (RFC 1950), section 2.2; DEFLATE (RFC 1951), section 2; gzip (RFC 1952),
// section 2.3.1.
// Internal API encoding of allowed window/wrapper options. The RFCs define formats, not these
// numeric API options.
pub(crate) open spec fn accepted(bits: i32) -> bool {
    -15 <= bits <= -8 || bits == 0 || 8 <= bits <= 16
        || 24 <= bits <= 32 || 40 <= bits <= 47
}

// RFC mapping: zlib (RFC 1950), section 2.2; DEFLATE (RFC 1951), section 2; gzip (RFC 1952),
// section 2.3.1.
// Internal extraction of window bits from the API option, related to zlib CINFO and DEFLATE history
// limits.
pub(crate) open spec fn width(bits: i32) -> int {
    if bits < 0 { -(bits as int) } else { bits as int % 16 }
}

// RFC mapping: zlib (RFC 1950), section 2.2; DEFLATE (RFC 1951), section 2; gzip (RFC 1952),
// section 2.3.1.
// Internal extraction of raw, zlib, gzip, or detection mode from the API option. This encoding is
// not an RFC requirement.
pub(crate) open spec fn wrapper(bits: i32) -> int {
    if bits < 0 { 0 } else { bits as int / 16 + 5 }
}
}

/// `false` errors are the early negative-width rejection, which is not traced.
#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result.is_ok() == accepted(bits),
        match result {
            Ok(()) => *final(wrap) as int == wrapper(bits)
                && *final(wbits) as int == width(bits),
            Err(trace) => trace == (bits >= -15)
                && *final(wrap) == *old(wrap) && *final(wbits) == *old(wbits),
        },
))]
pub(crate) fn configure(bits: i32, wrap: &mut u8, wbits: &mut u8) -> Result<(), bool> {
    let mut window_bits = bits;
    let wrapping;
    if window_bits < 0 {
        wrapping = 0;
        if window_bits < -15 {
            return Err(false);
        }
        window_bits = -window_bits;
    } else {
        #[cfg(verus_keep_ghost)]
        proof! {
            assert(bits >> 4 == bits / 16) by (bit_vector) requires bits >= 0;
        }
        wrapping = (window_bits >> 4) + 5;
        if window_bits < 48 {
            window_bits &= 15;
            #[cfg(verus_keep_ghost)]
            proof! {
                assert(bits & 15 == bits % 16) by (bit_vector) requires bits >= 0;
            }
        }
    }
    if window_bits != 0 && !(8..=15).contains(&window_bits) {
        return Err(true);
    }
    *wrap = wrapping as u8;
    *wbits = window_bits as u8;
    Ok(())
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result.is_some() == (8 <= bits <= 15),
        match result {
            Some(size) => size == (1u32 << (bits as u32)) as usize && 256 <= size <= 32768,
            None => true,
        },
))]
pub(crate) fn back_window_size(bits: i32) -> Option<usize> {
    if !(8..=15).contains(&bits) {
        return None;
    }
    let shift = bits as u32;
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(256u32 <= (1u32 << shift) <= 32768u32) by (bit_vector)
            requires 8 <= shift <= 15;
    }
    Some((1u32 << shift) as usize)
}
