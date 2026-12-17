use crate::{crc_proofs, crc_specs as model};
use vstd::prelude::*;

verus! {

pub proof fn weighted_prefix_step(bytes: Seq<u8>, index: int)
    requires 0 <= index < bytes.len(),
    ensures model::shift_bits(model::raw_update(0, bytes.take(index + 1)),
            (8 * (bytes.len() - index - 1)) as nat)
        == model::shift_bits(model::raw_update(0, bytes.take(index)),
            (8 * (bytes.len() - index)) as nat)
            ^ model::shift_bits(bytes[index] as u32,
                (8 * (bytes.len() - index)) as nat),
{
    crc_proofs::raw_prefix_step(0, bytes, index);
    let prefix = model::raw_update(0, bytes.take(index));
    crc_proofs::shift_compose(prefix ^ bytes[index] as u32, 8,
        (8 * (bytes.len() - index - 1)) as nat);
    crc_proofs::shift_linear(prefix, bytes[index] as u32,
        (8 * (bytes.len() - index)) as nat);
}

}
