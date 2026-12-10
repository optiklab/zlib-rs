#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[derive(Clone, Copy)]
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(super) struct Config {
    pub good_length: u16,
    pub max_lazy: u16,
    pub nice_length: u16,
    pub max_chain: u16,
}

#[cfg(verus_keep_ghost)]
verus! {
// RFC mapping: DEFLATE (RFC 1951), section 4 (non-normative compression tuning guidance).
// Internal mapping from compression level to search thresholds. These numeric choices are not RFC
// requirements.
pub(super) open spec fn parameters(level: int) -> (u16, u16, u16, u16) {
    match level as i8 {
        0 | 1 => (0, 0, 0, 0),
        2 => (4, 4, 8, 4),
        3 => (4, 6, 16, 6),
        4 => (4, 12, 32, 24),
        5 => (8, 16, 32, 32),
        6 => (8, 16, 128, 128),
        7 => (8, 32, 128, 256),
        8 => (32, 128, 258, 1024),
        _ => (32, 258, 258, 4096),
    }
}
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl Config {
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result.good_length == good_length, result.max_lazy == max_lazy,
            result.nice_length == nice_length, result.max_chain == max_chain,
    ))]
    const fn new(good_length: u16, max_lazy: u16, nice_length: u16, max_chain: u16) -> Self {
        Self {
            good_length,
            max_lazy,
            nice_length,
            max_chain,
        }
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(
    ensures forall|level: int| 0 <= level < 10 ==>
        (#[trigger] TABLE@[level]).good_length == parameters(level).0
            && TABLE@[level].max_lazy == parameters(level).1
            && TABLE@[level].nice_length == parameters(level).2
            && TABLE@[level].max_chain == parameters(level).3,
))]
const TABLE: [Config; 10] = [
    Config::new(0, 0, 0, 0),
    Config::new(0, 0, 0, 0),
    Config::new(4, 4, 8, 4),
    Config::new(4, 6, 16, 6),
    Config::new(4, 12, 32, 24),
    Config::new(8, 16, 32, 32),
    Config::new(8, 16, 128, 128),
    Config::new(8, 32, 128, 256),
    Config::new(32, 128, 258, 1024),
    Config::new(32, 258, 258, 4096),
];

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires 0 <= level <= 9,
    ensures result.good_length == parameters(level as int).0,
        result.max_lazy == parameters(level as int).1,
        result.nice_length == parameters(level as int).2,
        result.max_chain == parameters(level as int).3,
))]
pub(super) fn get(level: i8) -> Config {
    TABLE[level as usize]
}
