use super::code_bits;

#[test]
fn all_huffman_codewords_match_native_reversal() {
    for word in 0..=u16::MAX {
        for length in 1..=15 {
            assert_eq!(
                code_bits::reverse_code(word, length),
                word.reverse_bits() >> (16 - length),
                "word={word}, length={length}",
            );
        }
    }
}
