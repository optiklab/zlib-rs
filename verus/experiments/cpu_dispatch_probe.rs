#![cfg_attr(verus_keep_ghost, feature(proc_macro_hygiene))]

#[cfg(feature = "actual")]
#[path = "../../zlib-rs/src/cpu_features.rs"]
mod cpu_features;

mod capability {
    use vstd::prelude::*;

    verus! {

    #[cfg(not(feature = "atomic"))]
    fn detect_sse() -> bool {
        std::is_x86_feature_detected!("sse")
    }

    #[cfg(feature = "atomic")]
    fn load_feature_cache(cache: &core::sync::atomic::AtomicU32) -> u32 {
        cache.load(core::sync::atomic::Ordering::Relaxed)
    }

    }
}
