use super::Value;

#[cfg(verus_keep_ghost)]
use crate::{
    bit_specs as bits, dynamic_header_specs as header, encoder_match_word_proofs as facts,
    encoder_tree_run_specs as runs, huffman_specs as huffman,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires runs::coded_token_ready(tree@, (symbol as nat, extra as nat)),
    ensures result.0 == tree@[symbol as int].a as u64,
        result.1 == tree@[symbol as int].b, 1 <= result.1 <= 7,
        result.2 == extra,
        result.3 as nat == if symbol < 16 { 0nat } else { header::repeat_extra_width(symbol as nat) },
        result.1 as nat + result.3 as nat == runs::coded_token_size(tree@, (symbol as nat, extra as nat)),
        1 <= result.1 as nat + result.3 as nat <= 14,
        bits::cached_suffix(result.0, result.1, Seq::<bool>::empty()),
        bits::cached_suffix(result.2, result.3, Seq::<bool>::empty()),
        bits::low_first_value(bits::buffered_bits(result.2, result.3)) == extra,
))]
pub(super) fn fields(tree: &[Value], symbol: usize, extra: u16) -> (u64, u8, u64, u8) {
    let node = tree[symbol];
    let extra_width = match symbol {
        16 => 2,
        17 => 3,
        18 => 7,
        _ => 0,
    };
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(huffman::capacity(0) == 1 && huffman::capacity(2) == 4
            && huffman::capacity(3) == 8 && huffman::capacity(7) == 128) by(compute);
        facts::numeric_extra(extra as u64, extra_width);
    }
    (
        node.code() as u64,
        node.len() as u8,
        extra as u64,
        extra_width,
    )
}
