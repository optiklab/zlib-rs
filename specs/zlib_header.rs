use vstd::prelude::*;

verus! {

// zlib RFC 1950 section 2.2: Test the CMF/FLG divisibility-by-31 rule together with the implementation's wrapper-allowance flag.
pub open spec fn check(word: u64, allowed: bool) -> bool {
    allowed && ((word as nat % 256) * 256 + word as nat / 256) % 31 == 0
}

// zlib RFC 1950 section 2.2: Model the implementation's four-bit CM consumption after the header check and method-8 test.
pub open spec fn consumed(word: u64, allowed: bool) -> nat {
    if check(word, allowed) && word as nat % 16 == 8 { 4 } else { 0 }
}

// zlib RFC 1950 section 2.2: Decode CINFO as the window-size exponent by adding eight.
pub open spec fn length(word: u64) -> nat {
    (word as nat / 16) % 16 + 8
}

// zlib RFC 1950 section 2.2: Model implementation adoption of the header's window exponent when no window is configured.
pub open spec fn window(word: u64, configured: u8, allowed: bool) -> u8 {
    if consumed(word, allowed) == 4 && configured == 0 {
        length(word) as u8
    } else {
        configured
    }
}

// zlib RFC 1950 sections 2.2 and 2.3: Validate header check, method, and window bounds, then return the exponent and FDICT.
pub open spec fn decode(
    word: u64, configured: u8, allowed: bool,
) -> Result<(u8, bool), &'static str> {
    if !check(word, allowed) {
        Err("incorrect header check\0")
    } else if word as nat % 16 != 8 {
        Err("unknown compression method\0")
    } else if length(word) > 15 || length(word) > window(word, configured, allowed) {
        Err("invalid window size\0")
    } else {
        Ok((length(word) as u8, (word as nat / 8192) % 2 == 1))
    }
}

}
