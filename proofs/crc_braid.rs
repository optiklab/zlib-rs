use crate::{crc_proofs, crc_specs as model, crc_word_proofs};
use vstd::prelude::*;

verus! {

pub proof fn weighted_prefix_step(bytes: Seq<u8>, index: int, stride: nat)
    requires 0 <= index < bytes.len() <= stride,
    ensures model::shift_bits(model::raw_update(0, bytes.take(index + 1)),
            (8 * (stride - index - 1)) as nat)
        == model::shift_bits(model::raw_update(0, bytes.take(index)),
            (8 * (stride - index)) as nat)
            ^ model::shift_bits(bytes[index] as u32, (8 * (stride - index)) as nat),
{
    crc_word_proofs::weighted_prefix_step(bytes, index);
    let padding = (8 * (stride - bytes.len())) as nat;
    let count = (8 * (bytes.len() - index)) as nat;
    let prefix = model::raw_update(0, bytes.take(index));
    let next = model::raw_update(0, bytes.take(index + 1));
    let byte = bytes[index] as u32;
    crc_proofs::shift_compose(next, (count - 8) as nat, padding);
    crc_proofs::shift_linear(model::shift_bits(prefix, count),
        model::shift_bits(byte, count), padding);
    crc_proofs::shift_compose(prefix, count, padding);
    crc_proofs::shift_compose(byte, count, padding);
}

}
