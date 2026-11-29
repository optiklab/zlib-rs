use crate::zlib_header_specs as model;
use vstd::prelude::*;

verus! {

pub proof fn header_payload_frame(word: u64, pending: Seq<bool>)
    ensures
        (crate::bit_specs::buffered_bits(word, 16) + pending).skip(16) == pending,
{
    crate::bit_proofs::cache_payload_frame(word, 16, pending);
}

pub proof fn rfc1950(cmf: u8, flags: u8, configured: u8, allowed: bool)
    ensures
        model::decode((cmf as nat + 256 * flags as nat) as u64, configured, allowed)
            == if !allowed || (cmf as nat * 256 + flags as nat) % 31 != 0 {
                Err("incorrect header check\0")
            } else if cmf as nat % 16 != 8 {
                Err("unknown compression method\0")
            } else if cmf as nat / 16 > 7
                || (configured != 0 && cmf as nat / 16 + 8 > configured) {
                Err("invalid window size\0")
            } else {
                Ok(((cmf as nat / 16 + 8) as u8, (flags as nat / 32) % 2 == 1))
            },
{
    let word = cmf as nat + 256 * flags as nat;
    assert(word <= u16::MAX);
    assert(word % 256 == cmf);
    assert(word / 256 == flags);
    assert(word % 16 == cmf as nat % 16);
    assert((word / 16) % 16 == cmf as nat / 16);
    assert((word / 8192) % 2 == (flags as nat / 32) % 2);
}

}
