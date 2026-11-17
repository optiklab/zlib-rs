use crate::crc_word_specs as word;
use vstd::prelude::*;

verus! {

pub proof fn byte_encodings(value: u64)
    ensures word::little_endian(value, 8) == vstd::bytes::spec_u64_to_le_bytes(value),
        word::little_endian(value, 4)
            == vstd::bytes::spec_u64_to_le_bytes(value).take(4),
{
    vstd::bytes::spec_u64_to_le_bytes_to_open(value);
    assert(value >> 0 == value) by (bit_vector);
    assert forall|index: int| 0 <= index < 8 implies
        #[trigger] word::little_endian(value, 8)[index]
            == vstd::bytes::spec_u64_to_le_bytes(value)[index] by {
        let i = index as u32;
        assert((value >> ((8 * i) as u32)) as u8
            == ((value >> ((8 * i) as u32)) & 0xff) as u8)
            by (bit_vector);
    }
    assert forall|index: int| 0 <= index < 4 implies
        #[trigger] word::little_endian(value, 4)[index]
            == vstd::bytes::spec_u64_to_le_bytes(value)[index] by {
        let i = index as u32;
        assert((value >> ((8 * i) as u32)) as u8
            == ((value >> ((8 * i) as u32)) & 0xff) as u8)
            by (bit_vector) requires i < 4;
    }
    assert(word::little_endian(value, 8) =~= vstd::bytes::spec_u64_to_le_bytes(value));
    assert(word::little_endian(value, 4)
        =~= vstd::bytes::spec_u64_to_le_bytes(value).take(4));
}

}
