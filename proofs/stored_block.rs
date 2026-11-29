use vstd::prelude::*;

verus! {

pub(crate) proof fn decoded_length(first: Seq<u8>, second: Seq<u8>, length: nat)
    requires crate::stored_block_specs::lengths(length, first, second),
    ensures crate::stored_length_specs::decode(
        (first[0] as u32) | (first[1] as u32) << 8
            | (second[0] as u32) << 16 | (second[1] as u32) << 24) == Some(length as usize),
{
    let a = first[0];
    let b = first[1];
    let c = second[0];
    let d = second[1];
    let word = (a as u32) | (b as u32) << 8 | (c as u32) << 16 | (d as u32) << 24;
    assert(word as int % 65536 == a as int + 256 * b as int
        && word as int / 65536 == c as int + 256 * d as int)
        by (bit_vector)
        requires word == (a as u32) | (b as u32) << 8 | (c as u32) << 16 | (d as u32) << 24;
}

pub(crate) proof fn body_decode(wire: Seq<u8>, bytes: Seq<u8>)
    requires crate::stored_block_specs::body(wire, bytes),
    ensures crate::stored_length_specs::decode(
        (wire[0] as u32) | (wire[1] as u32) << 8
            | (wire[2] as u32) << 16 | (wire[3] as u32) << 24) == Some(bytes.len() as usize),
        wire.subrange(4, 4 + bytes.len() as int) == bytes,
{
    decoded_length(wire.take(2), wire.subrange(2, 4), bytes.len());
}

pub(crate) proof fn empty_frame_prefix(
    emitted: Seq<u8>, body: Seq<u8>, incoming: Seq<bool>, last: bool,
)
    requires body.len() == 4,
        crate::bit_specs::input_bits(emitted)
            == crate::bit_specs::octet_padded(incoming
                + crate::block_header_specs::bits(crate::block_header::BlockType::StoredBlock, last))
                + crate::bit_specs::input_bits(body),
    ensures emitted.len() >= 5,
        crate::bit_specs::input_bits(emitted.take(emitted.len() - 4))
            == crate::bit_specs::octet_padded(incoming
                + crate::block_header_specs::bits(crate::block_header::BlockType::StoredBlock, last)),
{
    let prefix = emitted.take(emitted.len() - 4);
    let expected = crate::bit_specs::octet_padded(incoming
        + crate::block_header_specs::bits(crate::block_header::BlockType::StoredBlock, last));
    assert(expected.len() >= 3);
    assert(crate::bit_specs::input_bits(emitted).len() == 8 * emitted.len());
    assert(crate::bit_specs::input_bits(body).len() == 32);
    assert(crate::bit_specs::input_bits(emitted)
        == expected + crate::bit_specs::input_bits(body));
    assert(8 * emitted.len() == expected.len() + 32);
    assert(emitted.len() >= 5);
    assert(prefix.len() == emitted.len() - 4);
    assert(expected.len() == 8 * prefix.len());
    assert forall|i: int| 0 <= i < expected.len() implies
        #[trigger] crate::bit_specs::input_bits(prefix)[i] == expected[i] by {
        assert(0 <= i / 8 < prefix.len());
        assert(crate::bit_specs::input_bits(emitted)[i] == expected[i]);
    }
    assert(crate::bit_specs::input_bits(prefix) =~= expected);
}

}
