use crate::bit_specs;
use vstd::prelude::*;

verus! {

// RFC 1951 section 3.1.1: Huffman codewords are sent most-significant bit first.
// DEFLATE, RFC 1951 section 3.1.1: emits a Huffman code from its most significant bit.
pub open spec fn bits(word: u16, length: u16) -> Seq<bool>
    recommends 1 <= length <= 15,
{
    Seq::new(length as nat, |index: int|
        bit_specs::word_bit(word as u64, (length as int - 1 - index) as nat))
}

}
