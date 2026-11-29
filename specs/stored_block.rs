use vstd::prelude::*;

verus! {

// RFC 1951 section 3.2.4: little-endian LEN, one's-complement NLEN, then LEN bytes.
pub(crate) open spec fn lengths(length: nat, first: Seq<u8>, second: Seq<u8>) -> bool {
    length <= 65535 && first.len() == 2 && second.len() == 2
        && first[0] as nat + 256 * first[1] as nat == length
        && second[0] as nat + 256 * second[1] as nat + length == 65535
}

pub(crate) open spec fn body(wire: Seq<u8>, bytes: Seq<u8>) -> bool {
    wire.len() == bytes.len() + 4
        && lengths(bytes.len(), wire.take(2), wire.subrange(2, 4))
        && wire.skip(4) == bytes
}

pub(crate) open spec fn direct_header(
    wire: Seq<u8>, incoming: Seq<bool>, last: bool, length: nat,
) -> bool {
    wire.len() >= 5
        && lengths(length, wire.subrange(wire.len() - 4, wire.len() - 2),
            wire.skip(wire.len() - 2))
        && crate::bit_specs::input_bits(wire.take(wire.len() - 4))
            == crate::bit_specs::octet_padded(incoming
                + crate::block_header_specs::bits(crate::block_header::BlockType::StoredBlock, last))
}

}
