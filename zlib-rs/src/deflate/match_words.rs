#[cfg(verus_keep_ghost)]
use crate::{
    bit_specs as bits, encoder_fixed_specs as literal, encoder_match_proofs as facts,
    encoder_match_specs as mapping, encoder_match_word_proofs as packing,
    encoder_match_word_specs as model, fixed_tree_specs as fixed, huffman_specs as h,
};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::{
    match_codes, match_tables, static_tables,
    static_tree_desc::StaticTreeDesc,
    tree_parameters::{D_CODES, LITERALS, L_CODES},
    Value,
};

#[inline]
#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires 286 <= ltree.len(),
        forall|code: nat| #[trigger] mapping::length_cell(lc as int, code)
            ==> model::node_ready(ltree@[(code + 257) as int]),
    ensures model::length_fields(ltree@, lc, result.0, result.1 as nat),
))]
pub(super) const fn length(ltree: &[Value], lc: u8) -> (u64, usize) {
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost input = lc;
    }
    let mut lc = lc as usize;
    let code = match_codes::length(lc) as usize;
    let c = code + LITERALS + 1;
    assert!(c < L_CODES, "bad l_code");
    let lnode = ltree[c];
    let mut match_bits = lnode.code() as u64;
    let mut match_bits_len = lnode.len() as usize;
    let extra = StaticTreeDesc::EXTRA_LBITS[code] as usize;
    #[cfg(verus_keep_ghost)]
    proof! {
        facts::capacities();
    }
    if extra != 0 {
        lc -= match_tables::BASE_LENGTH[code] as usize;
        #[cfg(verus_keep_ghost)]
        proof! {
            packing::pack(lnode.a as u64, lnode.b as u8, lc as u64, extra as u8);
        }
        match_bits |= (lc as u64) << match_bits_len;
        match_bits_len += extra;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        let encoded = bits::buffered_bits(match_bits, match_bits_len as u8);
        let payload = (input as int + 3 - h::length_base((code + 257) as nat)) as u64;
        assert(encoded.take(lnode.b as int)
            =~= bits::buffered_bits(lnode.a as u64, lnode.b as u8));
        if extra != 0 {
            assert(encoded.skip(lnode.b as int) =~= bits::buffered_bits(payload, extra as u8));
        } else {
            assert(payload == 0);
            assert(encoded.skip(lnode.b as int) =~= Seq::<bool>::empty());
        }
        assert(model::length_fields(ltree@, input, match_bits, match_bits_len as nat));
    }
    (match_bits, match_bits_len)
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires 1 <= dist <= 32768,
    ensures model::fixed_match_fields(lc, dist, result.0, result.1 as nat), result.1 <= 31,
        result.1 == model::fixed_match_size(lc, dist),
))]
pub(super) fn fixed_matched(lc: u8, dist: u16) -> (u64, usize) {
    let precomputed = static_tables::STATIC_LTREE_ENCODINGS[lc as usize];
    let mut encoded = precomputed.code() as u64;
    let mut width = precomputed.len() as usize;
    let dtree = static_tables::STATIC_DTREE.as_slice();
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|symbol: int| 0 <= symbol < 30 implies
            #[trigger] dtree@[symbol] == Value {
                a: fixed::reverse_five(symbol as u32) as u16, b: 5,
            } by {
            assert(dtree@[symbol].a == fixed::reverse_five(symbol as u32));
            assert(dtree@[symbol].b == 5);
        }
        assert(dtree@ =~= Seq::new(30, |symbol: int| Value {
            a: fixed::reverse_five(symbol as u32) as u16, b: 5,
        }));
        assert forall|symbol: int| 0 <= symbol < 30 implies
            #[trigger] model::node_ready(dtree@[symbol]) by {
            packing::fixed_distance_ready(symbol as u32);
        }
    }
    let (distance_bits, distance_width) = distance(dtree, dist);
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost left = encoded;
        let ghost left_width = width;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        packing::append_clean(encoded, width as u8, distance_bits, distance_width as u8);
    }
    encoded |= distance_bits << width;
    width += distance_width;
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(model::match_parts(Seq::new(288, |symbol: int| literal::literal(symbol)),
            dtree@, lc, dist, encoded, width as nat,
            left, left_width as nat, distance_bits, distance_width as nat));
        packing::fixed_match_width(lc, dist, encoded, width as nat);
    }
    (encoded, width)
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires dist <= 32768,
    ensures result.1 == crate::encoder_symbol_specs::fixed_record_size((dist, lc)),
        8 <= result.1 <= 31,
        bits::cached_suffix(result.0, result.1 as u8, Seq::<bool>::empty()),
        dist == 0 ==> result.0 == literal::literal(lc as int).a as u64
            && result.1 == literal::literal(lc as int).b as nat,
        dist != 0 ==> model::fixed_match_fields(lc, dist, result.0, result.1 as nat),
))]
pub(super) fn fixed_record(lc: u8, dist: u16) -> (u64, usize) {
    #[cfg(verus_keep_ghost)]
    proof! {
        crate::encoder_symbol_proofs::fixed_record_bounds((dist, lc));
    }
    if dist == 0 {
        let node = static_tables::STATIC_LTREE[lc as usize];
        #[cfg(verus_keep_ghost)]
        proof! { packing::fixed_literal_ready(lc as int); }
        (node.code() as u64, node.len() as usize)
    } else {
        fixed_matched(lc, dist)
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires model::record_ready(ltree@, dtree@, lc, dist),
    ensures 1 <= result.1 <= 48,
        result.1 == model::record_size(ltree@, dtree@, lc, dist),
        bits::cached_suffix(result.0, result.1 as u8, Seq::<bool>::empty()),
        dist == 0 ==> result.0 == ltree@[lc as int].a as u64
            && result.1 == ltree@[lc as int].b,
        dist != 0 ==> model::match_fields(ltree@, dtree@, lc, dist, result.0, result.1 as nat),
))]
pub(super) fn dynamic_record(ltree: &[Value], dtree: &[Value], lc: u8, dist: u16) -> (u64, usize) {
    if dist == 0 {
        let node = ltree[lc as usize];
        (node.code() as u64, node.len() as usize)
    } else {
        let (word, width) = matched(ltree, dtree, lc, dist);
        #[cfg(verus_keep_ghost)]
        proof! { packing::record_match_width(ltree@, dtree@, lc, dist, word, width as nat); }
        (word, width)
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires 286 <= ltree.len(), 30 <= dtree.len(), 1 <= dist <= 32768,
        forall|code: nat| #[trigger] mapping::length_cell(lc as int, code)
            ==> model::node_ready(ltree@[(code + 257) as int]),
        forall|code: nat| #[trigger] mapping::distance_value(dist as int, code)
            ==> model::node_ready(dtree@[code as int]),
    ensures model::match_fields(ltree@, dtree@, lc, dist, result.0, result.1 as nat),
))]
pub(super) fn matched(ltree: &[Value], dtree: &[Value], lc: u8, dist: u16) -> (u64, usize) {
    let (mut match_bits, mut match_bits_len) = length(ltree, lc);
    let (dist_match_bits, dist_match_bits_len) = distance(dtree, dist);
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost left = match_bits;
        let ghost left_width = match_bits_len;
    }

    #[cfg(verus_keep_ghost)]
    proof! {
        packing::append_clean(
            match_bits, match_bits_len as u8, dist_match_bits, dist_match_bits_len as u8);
    }
    match_bits |= dist_match_bits << match_bits_len;
    match_bits_len += dist_match_bits_len;
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(model::match_parts(ltree@, dtree@, lc, dist, match_bits, match_bits_len as nat,
            left, left_width as nat, dist_match_bits, dist_match_bits_len as nat));
    }
    (match_bits, match_bits_len)
}

#[inline]
#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires 30 <= dtree.len(), 1 <= value <= 32768,
        forall|code: nat| #[trigger] mapping::distance_value(value as int, code)
            ==> model::node_ready(dtree@[code as int]),
    ensures model::distance_fields(dtree@, value, result.0, result.1 as nat),
))]
pub(super) const fn distance(dtree: &[Value], value: u16) -> (u64, usize) {
    let mut dist = value;
    dist -= 1;
    let code = match_codes::distance(dist as usize) as usize;
    assert!(code < D_CODES, "bad d_code");
    let dnode = dtree[code];
    let mut match_bits = dnode.code() as u64;
    let mut match_bits_len = dnode.len() as usize;
    let extra = StaticTreeDesc::EXTRA_DBITS[code] as usize;
    #[cfg(verus_keep_ghost)]
    proof! {
        facts::capacities();
    }
    if extra != 0 {
        dist -= match_tables::BASE_DIST[code];
        #[cfg(verus_keep_ghost)]
        proof! {
            packing::pack(dnode.a as u64, dnode.b as u8, dist as u64, extra as u8);
        }
        match_bits |= (dist as u64) << match_bits_len;
        match_bits_len += extra;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        let encoded = bits::buffered_bits(match_bits, match_bits_len as u8);
        let payload = (value as int - h::distance_base(code as nat)) as u64;
        assert(encoded.take(dnode.b as int)
            =~= bits::buffered_bits(dnode.a as u64, dnode.b as u8));
        if extra != 0 {
            assert(encoded.skip(dnode.b as int) =~= bits::buffered_bits(payload, extra as u8));
        } else {
            assert(payload == 0);
            assert(encoded.skip(dnode.b as int) =~= Seq::<bool>::empty());
        }
        assert(model::distance_fields(dtree@, value, match_bits, match_bits_len as nat));
    }
    (match_bits, match_bits_len)
}
