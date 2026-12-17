use crate::{bit_specs as bits, bit_writer_owned::BitWriter};
use vstd::prelude::*;

verus! {

pub(crate) fn direct_header_length(writer: &mut BitWriter<'_>, length: u16, last: bool)
    -> (result: Option<usize>)
    requires old(writer).valid(),
        old(writer).pending.out_spec() as int + old(writer).pending.pending_spec()
            + (old(writer).bits_valid as int + 10) / 8 + 4
            <= old(writer).pending.capacity_spec(),
    ensures result == Some(length as usize), final(writer).valid(),
{
    let ghost before = writer.pending.bytes();
    let ghost incoming = bits::buffered_bits(writer.bit_buffer, writer.bits_valid);
    writer.emit_stored_direct_header(length, last);
    let ghost wire = choose|wire: Seq<u8>|
        #[trigger] crate::stored_block_specs::direct_header(wire, incoming, last, length as nat)
            && writer.pending.bytes() == before + wire;
    let bytes = writer.pending.pending();
    proof {
        let first = wire.subrange(wire.len() - 4, wire.len() - 2);
        let second = wire.skip(wire.len() - 2);
        crate::stored_block_proofs::decoded_length(first, second, length as nat);
        assert(bytes@.skip(bytes.len() - 4) =~= first + second);
    }
    let start = bytes.len() - 4;
    let word = (bytes[start] as u32) | (bytes[start + 1] as u32) << 8
        | (bytes[start + 2] as u32) << 16 | (bytes[start + 3] as u32) << 24;
    crate::stored_length::decode(word)
}

}
