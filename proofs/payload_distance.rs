use crate::{
    header_state::Mode, huffman_specs as h, payload_decode_specs as decode,
    payload_distance_specs as model, payload_state_proofs, payload_state_specs as state,
    root_table_specs, Code,
};
use vstd::prelude::*;

verus! {

pub(crate) proof fn source_step(
    lengths: Seq<u16>, table: Seq<Code>, width: usize,
    before: u64, count: u8, pending: Seq<bool>, advanced: nat, word: u64, final_count: u8,
    code: Code, root: u8, old_back: usize, old_offset: usize, old_extra: usize,
    back: usize, offset: usize, extra: usize, mode: Mode,
)
    requires count <= 64,
        decode::decoded(h::Alphabet::Distances, lengths, table, width, false,
        before, count, pending, advanced, word, final_count, Some((code, root))),
        decode::result(table, width, false, before, count, pending,
            advanced, word, final_count, Some((code, root))),
        code != root_table_specs::invalid_hole(),
        model::advance_back(old_back, code, root, back),
        state::distance(code, old_offset, old_extra, offset, extra, mode),
    ensures model::source_relation(lengths, before, count, pending, advanced, word, final_count,
        old_back, old_offset, old_extra, back, offset, extra, mode),
{
    payload_state_proofs::decoded_distance(lengths, table, width, before, count, pending,
        advanced, word, final_count, code, root, old_offset, old_extra, offset, extra, mode);
}

}
