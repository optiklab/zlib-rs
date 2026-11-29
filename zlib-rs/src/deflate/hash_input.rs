use super::tree_parameters::STD_MIN_MATCH;
#[cfg(not(verus_keep_ghost))]
use super::window::Window;
#[cfg(verus_keep_ghost)]
use crate::encoder_window_owned::Window;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires window.valid(), window.storage_initialized(),
        position as int + 4 <= window.capacity_spec(),
    ensures result as int ==
        window.values()[position as int] as int
        + 256 * window.values()[position as int + 1] as int
        + 65536 * window.values()[position as int + 2] as int
        + 16777216 * window.values()[position as int + 3] as int,
))]
pub(super) fn standard_value(window: &Window<'_>, position: usize) -> u32 {
    let bytes = &window.filled()[position..][..4];
    let a = bytes[0];
    let b = bytes[1];
    let c = bytes[2];
    let d = bytes[3];
    let word = (a as u32) | ((b as u32) << 8) | ((c as u32) << 16) | ((d as u32) << 24);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(word as u64 == a as u64 + 256 * b as u64 + 65536 * c as u64 + 16777216 * d as u64)
            by (bit_vector)
            requires word == (a as u32) | ((b as u32) << 8) | ((c as u32) << 16) | ((d as u32) << 24);
    }
    word
}

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires window.valid(), window.storage_initialized(),
        position as int + STD_MIN_MATCH <= window.capacity_spec(),
    ensures result == window.values()[position as int + STD_MIN_MATCH - 1] as u32,
))]
pub(super) fn rolling_value(window: &Window<'_>, position: usize) -> u32 {
    window.filled()[position + STD_MIN_MATCH - 1] as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_input_reads_exact_window_bytes_without_writes() {
        let mut bytes: Vec<u8> = (0..514).map(|i| (i * 131) as u8).collect();
        let original = bytes.clone();
        {
            let window = unsafe { Window::from_raw_parts(bytes.as_mut_ptr().add(1), 8) };
            for position in [0, 1, 255, 508] {
                let expected =
                    u32::from_le_bytes(original[position + 1..position + 5].try_into().unwrap());
                assert_eq!(standard_value(&window, position), expected);
            }
            for position in [0, 1, 255, 509] {
                assert_eq!(
                    rolling_value(&window, position),
                    u32::from(original[position + 3])
                );
            }
        }
        assert_eq!(bytes, original);
    }
}
