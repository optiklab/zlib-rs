use crate::wrapper_word_specs as model;
use vstd::prelude::*;

verus! {

pub proof fn four_octets(bytes: Seq<u8>)
    requires bytes.len() >= 4,
    ensures crate::bit_specs::low_first_value(crate::bit_specs::input_bits(bytes).take(32))
        == bytes[0] as nat + bytes[1] as nat * 256
            + bytes[2] as nat * 65536 + bytes[3] as nat * 16777216,
{
    let first = bytes[0];
    let second = bytes[1];
    let third = bytes[2];
    let fourth = bytes[3];
    let word = first as u64 | ((second as u64) << 8)
        | ((third as u64) << 16) | ((fourth as u64) << 24);
    let prefix = crate::bit_specs::input_bits(bytes).take(32);
    assert forall|index: int| 0 <= index < 32 implies
        #[trigger] prefix[index] == crate::bit_specs::word_bit(word, index as nat) by {
        let position = index as u64;
        let octet = if position < 8 { first } else if position < 16 { second }
            else if position < 24 { third } else { fourth };
        assert(bytes[index / 8] == octet);
        assert(((word >> position) & 1) == (((octet as u64) >> (position % 8)) & 1))
            by (bit_vector)
            requires position < 32,
                octet == if position < 8 { first } else if position < 16 { second }
                    else if position < 24 { third } else { fourth },
                word == first as u64 | ((second as u64) << 8)
                    | ((third as u64) << 16) | ((fourth as u64) << 24);
    }
    assert(prefix =~= crate::bit_specs::buffered_bits(word, 32));
    crate::bit_proofs::buffered_value(word, 32);
    assert(word == first as u64 + second as u64 * 256
            + third as u64 * 65536 + fourth as u64 * 16777216
        && word & (((1u64 << 32u8) - 1) as u64) == word)
        by (bit_vector)
        requires word == first as u64 | ((second as u64) << 8)
            | ((third as u64) << 16) | ((fourth as u64) << 24);
}

pub proof fn rfc1950_identifier_stream(bytes: Seq<u8>)
    requires bytes.len() >= 4,
    ensures model::identifier(crate::bit_specs::input_bits(bytes))
        == Some((bytes[0] as nat * 16777216 + bytes[1] as nat * 65536
            + bytes[2] as nat * 256 + bytes[3] as nat) as u32),
{
    four_octets(bytes);
    rfc1950(bytes[0], bytes[1], bytes[2], bytes[3]);
}

pub(crate) proof fn rfc1952_length_stream(bytes: Seq<u8>, total: usize, validate: bool)
    requires bytes.len() >= 4,
    ensures model::length_outcome(crate::bit_specs::input_bits(bytes), total, validate)
        == if !validate || bytes[0] as nat + bytes[1] as nat * 256
            + bytes[2] as nat * 65536 + bytes[3] as nat * 16777216
                == total as nat % 4294967296 {
            crate::wrapper_word::LengthOutcome::Complete
        } else { crate::wrapper_word::LengthOutcome::InvalidLength },
{
    four_octets(bytes);
    let value = bytes[0] as nat + bytes[1] as nat * 256
        + bytes[2] as nat * 65536 + bytes[3] as nat * 16777216;
    assert(value <= u32::MAX);
    rfc1952_length(bytes[0], bytes[1], bytes[2], bytes[3], total);
}

pub proof fn rfc1952_length(first: u8, second: u8, third: u8, fourth: u8, total: usize)
    ensures
        model::length_matches((first as nat + second as nat * 256
            + third as nat * 65536 + fourth as nat * 16777216) as u64, total)
            == (first as nat + second as nat * 256
                + third as nat * 65536 + fourth as nat * 16777216
                    == total as nat % 4294967296),
{
    let wire = first as nat + second as nat * 256
        + third as nat * 65536 + fourth as nat * 16777216;
    assert(wire <= u32::MAX);
    assert(wire % 4294967296 == wire);
}

pub proof fn rfc1950_checksum(first: u8, second: u8, third: u8, fourth: u8)
    ensures
        model::checksum_word((first as nat + second as nat * 256
            + third as nat * 65536 + fourth as nat * 16777216) as u64, 0)
            == (first as nat * 16777216 + second as nat * 65536
                + third as nat * 256 + fourth as nat) as u32,
{
    assert(first as nat + second as nat * 256
        + third as nat * 65536 + fourth as nat * 16777216 <= u32::MAX);
    rfc1950(first, second, third, fourth);
}

pub proof fn rfc1952_checksum(first: u8, second: u8, third: u8, fourth: u8, flags: i32)
    requires flags != 0,
    ensures
        model::checksum_word((first as nat + second as nat * 256
            + third as nat * 65536 + fourth as nat * 16777216) as u64, flags)
            == (first as nat + second as nat * 256
                + third as nat * 65536 + fourth as nat * 16777216) as u32,
{
    assert(first as nat + second as nat * 256
        + third as nat * 65536 + fourth as nat * 16777216 <= u32::MAX);
}

pub proof fn rfc1950(first: u8, second: u8, third: u8, fourth: u8)
    ensures
        model::decode((first as nat + second as nat * 256
            + third as nat * 65536 + fourth as nat * 16777216) as u32)
            == (first as nat * 16777216 + second as nat * 65536
                + third as nat * 256 + fourth as nat) as u32,
{
    reveal(model::decode);
    let word = first as nat + second as nat * 256
        + third as nat * 65536 + fourth as nat * 16777216;
    assert(word <= u32::MAX);
    assert(word % 256 == first);
    assert((word / 256) % 256 == second);
    assert((word / 65536) % 256 == third);
    assert(word / 16777216 == fourth);
}

pub proof fn rfc1950_identifier_field(
    first: u8, second: u8, third: u8, fourth: u8, pending: Seq<bool>,
)
    ensures
        model::decode((first as nat + second as nat * 256
            + third as nat * 65536 + fourth as nat * 16777216) as u32)
            == (first as nat * 16777216 + second as nat * 65536
                + third as nat * 256 + fourth as nat) as u32,
        (crate::bit_specs::buffered_bits(
            (first as nat + second as nat * 256
                + third as nat * 65536 + fourth as nat * 16777216) as u64,
            32,
        ) + pending).skip(32) == pending,
{
    rfc1950(first, second, third, fourth);
    crate::bit_proofs::cache_payload_frame(
        (first as nat + second as nat * 256
            + third as nat * 65536 + fourth as nat * 16777216) as u64,
        32,
        pending,
    );
}

}
