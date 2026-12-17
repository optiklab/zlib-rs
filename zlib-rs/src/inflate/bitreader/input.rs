#[cfg(not(verus_keep_ghost))]
use super::buffer;
#[cfg(verus_keep_ghost)]
use crate::{bit_specs, buffer};
#[cfg(not(verus_keep_ghost))]
use core::slice::from_raw_parts as slice_ref;
#[cfg(verus_keep_ghost)]
use vstd::{prelude::*, raw_slice::*};

#[cfg(verus_keep_ghost)]
verus! {
// RFC mapping: DEFLATE (RFC 1951), section 3.1.1 (packed input bits). No RFC pointer-permission
// requirement.
// Internal permission condition for a possibly empty initialized input byte range.
pub open spec fn readable(
    ptr: *const u8, len: usize, start: nat, permission: Option<&PointsToSlice<u8>>,
) -> bool {
    len == 0 || permission.is_some()
        && permission.unwrap().matches_range(ptr as *mut u8, start, len as nat)
        && permission.unwrap().initialized(start, len as nat)
}

// RFC mapping: DEFLATE (RFC 1951), section 3.1.1 (packed input bits). No RFC pointer-permission
// requirement.
// Models the available input bytes, with an empty sequence when no bytes remain.
pub open spec fn bytes(
    len: usize, start: nat, permission: Option<&PointsToSlice<u8>>,
) -> Seq<u8> {
    if len == 0 { Seq::empty() } else { permission.unwrap().values(start, len as nat) }
}
}

/// # Safety
///
/// Nonempty input must be initialized and readable for `'a`, with the
/// allocation and aliasing guarantees of `core::slice::from_raw_parts`.
/// Empty input may use a null pointer.
#[inline(always)]
#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires readable(ptr, len, start@, permission@),
    ensures result.len() == len, result@ == bytes(len, start@, permission@),
))]
pub(super) unsafe fn borrow<'a>(
    ptr: *const u8,
    len: usize,
    #[cfg(verus_keep_ghost)] start: Ghost<nat>,
    #[cfg(verus_keep_ghost)] permission: Tracked<Option<&'a PointsToSlice<u8>>>,
) -> &'a [u8] {
    if len == 0 {
        return &[];
    }
    unsafe {
        slice_ref(
            ptr,
            len,
            #[cfg(verus_keep_ghost)]
            start,
            #[cfg(verus_keep_ghost)]
            verus_exec_expr!(Tracked(permission.get().tracked_unwrap())),
        )
    }
}

/// # Safety
///
/// The input range must satisfy `borrow`'s requirements.
#[inline]
#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires readable(*old(ptr), len, start@, permission@),
        *old(count) <= 64, target <= 64,
        *old(count) as int + 8 * bit_specs::needed_bytes(*old(count), target) <= 64,
        bit_specs::cached_suffix(*old(word), *old(count), bit_specs::input_bits(bytes(len, start@, permission@))),
    ensures result.0 <= len,
        result.0 == if len < bit_specs::needed_bytes(*old(count), target) {
            len as int
        } else { bit_specs::needed_bytes(*old(count), target) as int },
        result.1 == (len >= bit_specs::needed_bytes(*old(count), target)),
        result.1 == (*final(count) >= target),
        *final(count) == *old(count) as int + 8 * result.0 as int,
        *final(count) <= 64,
        (*final(ptr)).addr() == (*old(ptr)).addr() as int + result.0,
        (*final(ptr))@.provenance == (*old(ptr))@.provenance,
        bit_specs::filled_word(*old(word), *old(count), *final(word),
            bit_specs::input_bits(bytes(len, start@, permission@)).take(8 * result.0 as int)),
        bit_specs::cached_suffix(*old(word), *old(count), Seq::empty()) ==>
            bit_specs::cached_suffix(*final(word), *final(count), Seq::empty()),
        bit_specs::buffered_bits(*final(word), *final(count))
            == bit_specs::buffered_bits(*old(word), *old(count))
                + bit_specs::input_bits(bytes(len, start@, permission@)).take(8 * result.0 as int),
        bit_specs::cached_suffix(*final(word), *final(count),
            bit_specs::input_bits(bytes(len, start@, permission@)).skip(8 * result.0 as int)),
))]
pub(super) unsafe fn fill(
    ptr: &mut *const u8,
    len: usize,
    word: &mut u64,
    count: &mut u8,
    target: usize,
    #[cfg(verus_keep_ghost)] start: Ghost<nat>,
    #[cfg(verus_keep_ghost)] permission: Tracked<Option<&PointsToSlice<u8>>>,
) -> (usize, bool) {
    let input = unsafe {
        borrow(
            *ptr,
            len,
            #[cfg(verus_keep_ghost)]
            start,
            #[cfg(verus_keep_ghost)]
            permission,
        )
    };
    let result = buffer::fill_from_slice(word, count, input, target);
    #[cfg(verus_keep_ghost)]
    vstd::layout::layout_for_type_is_valid::<u8>();
    #[cfg(verus_keep_ghost)]
    proof! {
        assert((*ptr).addr() as int + result.0 <= usize::MAX);
        vstd::arithmetic::div_mod::lemma_small_mod(
            (*ptr).addr() as nat + result.0 as nat, usize::MAX as nat + 1);
    }
    *ptr = ptr.wrapping_add(result.0);
    result
}
