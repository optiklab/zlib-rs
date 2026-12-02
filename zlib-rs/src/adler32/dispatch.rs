#[cfg(target_arch = "x86_64")]
use super::avx2;
#[cfg(all(feature = "avx512", target_arch = "x86_64"))]
use super::avx512;
#[cfg(not(verus_keep_ghost))]
use super::generic;
#[cfg(all(target_arch = "loongarch64", feature = "lsx"))]
use super::lsx;
#[cfg(target_arch = "aarch64")]
use super::neon;
#[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
use super::wasm;
#[cfg(verus_keep_ghost)]
use crate::generic;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(all(verus_keep_ghost, target_arch = "x86"), verus_spec(result =>
    ensures result as int == crate::specs::scalar_update(start_checksum, data@),
))]
pub fn adler32(start_checksum: u32, data: &[u8]) -> u32 {
    #[cfg(feature = "avx512")]
    #[cfg(target_arch = "x86_64")]
    if cfg!(all(target_feature = "avx512f", target_feature = "avx512bw")) {
        return avx512::adler32_avx512(start_checksum, data);
    }

    #[cfg(target_arch = "x86_64")]
    if crate::cpu_features::is_enabled_avx2_and_bmi2() {
        return avx2::adler32_avx2(start_checksum, data);
    }

    #[cfg(target_arch = "aarch64")]
    if crate::cpu_features::is_enabled_neon() {
        return self::neon::adler32_neon(start_checksum, data);
    }

    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    if crate::cpu_features::is_enabled_simd128() {
        return self::wasm::adler32_wasm(start_checksum, data);
    }

    #[cfg(all(target_arch = "loongarch64", feature = "lsx"))]
    if crate::cpu_features::is_enabled_lsx() {
        return self::lsx::adler32_lsx(start_checksum, data);
    }

    generic::adler32_rust(start_checksum, data)
}

#[cfg_attr(all(verus_keep_ghost, target_arch = "x86"), verus_spec(result =>
    requires old(dst).len() >= src.len(),
    ensures result as int == crate::specs::scalar_update(start_checksum, src@),
        final(dst)@ == src@ + old(dst)@.skip(src.len() as int),
))]
pub(crate) fn adler32_fold_copy(start_checksum: u32, dst: &mut [u8], src: &[u8]) -> u32 {
    debug_assert!(dst.len() >= src.len(), "{} < {}", dst.len(), src.len());

    // integrating the memcpy into the adler32 function did not have any benefits, and in fact was
    // a bit slower for very small chunk sizes.
    dst[..src.len()].copy_from_slice(src);
    adler32(start_checksum, src)
}
