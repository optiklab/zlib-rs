#[cfg(verus_keep_ghost)]
use crate::{
    bit_specs as bits, dynamic_header_specs as header, encoder_match_word_proofs as facts,
    huffman_specs as huffman,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[inline]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires 257 <= lcodes <= 286, 1 <= dcodes <= 30, 4 <= blcodes <= 19,
    ensures result.0 < 32, result.1 < 32, result.2 < 16,
        result.0 as int == lcodes as int - 257,
        result.1 as int == dcodes as int - 1,
        result.2 as int == blcodes as int - 4,
        bits::cached_suffix(result.0, 5, Seq::<bool>::empty()),
        bits::cached_suffix(result.1, 5, Seq::<bool>::empty()),
        bits::cached_suffix(result.2, 4, Seq::<bool>::empty()),
        header::header_counts(bits::buffered_bits(result.0, 5)
            + bits::buffered_bits(result.1, 5) + bits::buffered_bits(result.2, 4))
                == (lcodes as nat, dcodes as nat, blcodes as nat),
))]
pub(super) fn fields(lcodes: usize, dcodes: usize, blcodes: usize) -> (u64, u64, u64) {
    let literal = lcodes as u64 - 257; /* not +255 as stated in appnote.txt */
    let distance = dcodes as u64 - 1;
    let code_length = blcodes as u64 - 4; /* not -3 as stated in appnote.txt */
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(huffman::capacity(5) == 32 && huffman::capacity(4) == 16) by(compute);
        facts::numeric_extra(literal, 5);
        facts::numeric_extra(distance, 5);
        facts::numeric_extra(code_length, 4);
        let source = bits::buffered_bits(literal, 5) + bits::buffered_bits(distance, 5)
            + bits::buffered_bits(code_length, 4);
        assert(source.take(5) =~= bits::buffered_bits(literal, 5));
        assert(source.subrange(5, 10) =~= bits::buffered_bits(distance, 5));
        assert(source.subrange(10, 14) =~= bits::buffered_bits(code_length, 4));
    }
    (literal, distance, code_length)
}
