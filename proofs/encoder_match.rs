use crate::{encoder_match_specs as model, encoder_match_word_specs as words, huffman_specs as h};
use vstd::prelude::*;

verus! {

pub(crate) proof fn length_cover(offset: int, first: nat) -> (code: nat)
    requires 0 <= offset < 255, first < 28,
        h::length_base(first + 257) <= offset + 3,
    ensures model::length_cell(offset, code),
    decreases 28 - first,
{
    capacities();
    if offset + 3 < h::length_base(first + 257) + h::capacity(h::length_extra(first + 257)) {
        first
    } else {
        assert(first < 27);
        length_advance(first);
        length_cover(offset, first + 1)
    }
}

pub(crate) proof fn distance_cover(value: int, first: nat) -> (code: nat)
    requires 1 <= value <= 32768, first < 30, h::distance_base(first) <= value,
    ensures model::distance_value(value, code),
    decreases 30 - first,
{
    capacities();
    if value < h::distance_base(first) + h::capacity(h::distance_extra(first)) {
        first
    } else {
        assert(first < 29);
        distance_advance(first);
        distance_cover(value, first + 1)
    }
}

pub(crate) proof fn length_total(offset: int)
    requires 0 <= offset < 256,
    ensures model::length_cell(offset, model::length_code(offset)),
{
    if offset == 255 {
        rfc_length_endpoints();
    } else {
        let code = length_cover(offset, 0);
        assert(model::length_cell(offset, code));
    }
}

pub(crate) proof fn distance_total(value: int)
    requires 1 <= value <= 32768,
    ensures model::distance_value(value, model::distance_code(value)),
{
    let code = distance_cover(value, 0);
    assert(model::distance_value(value, code));
}

pub(crate) proof fn length_unique(offset: int, left: nat, right: nat)
    requires model::length_cell(offset, left), model::length_cell(offset, right),
    ensures left == right,
{
    if left < right {
        length_advance(left);
        length_order(left + 1, right);
        if left == 27 {
            assert(h::length_base(285) == 258) by (compute);
        }
    } else if right < left {
        length_advance(right);
        length_order(right + 1, left);
        if right == 27 {
            assert(h::length_base(285) == 258) by (compute);
        }
    }
}

pub(crate) proof fn fixed_size_endpoints()
    ensures words::fixed_match_size(0, 1) == 12,
        words::fixed_match_size(255, 1) == 13,
        words::fixed_match_size(254, 32768) == 31,
        words::fixed_match_size(255, 32768) == 26,
{
    rfc_length_endpoints();
    rfc_distance_endpoints();
    length_total(0);
    length_total(254);
    length_total(255);
    distance_total(1);
    distance_total(32768);
    length_unique(0, model::length_code(0), 0);
    length_unique(254, model::length_code(254), 27);
    length_unique(255, model::length_code(255), 28);
    distance_unique(1, model::distance_code(1), 0);
    distance_unique(32768, model::distance_code(32768), 29);
}

pub(crate) proof fn distance_unique(value: int, left: nat, right: nat)
    requires model::distance_value(value, left), model::distance_value(value, right),
    ensures left == right,
{
    if left < right {
        distance_advance(left);
        distance_order(left + 1, right);
    } else if right < left {
        distance_advance(right);
        distance_order(right + 1, left);
    }
}

pub(crate) proof fn length_advance(code: nat)
    requires code < 28,
    ensures h::length_base(code + 257) < h::length_base(code + 258),
        code < 27 ==> h::length_base(code + 258)
            == h::length_base(code + 257) + h::capacity(h::length_extra(code + 257)),
{
    capacities();
    if code < 8 {
    } else if code == 27 {
    } else if code % 4 == 0 {
    } else if code % 4 == 1 {
    } else if code % 4 == 2 {
    } else {
        assert(code % 4 == 3);
    }
}

pub(crate) proof fn length_order(left: nat, right: nat)
    requires left <= right < 29,
    ensures h::length_base(left + 257) <= h::length_base(right + 257),
    decreases right - left,
{
    if left < right {
        length_advance(left);
        length_order(left + 1, right);
    }
}

pub(crate) proof fn distance_advance(code: nat)
    requires code < 29,
    ensures h::distance_base(code) < h::distance_base(code + 1),
        h::distance_base(code + 1)
            == h::distance_base(code) + h::capacity(h::distance_extra(code)),
{
    capacities();
    if code < 4 {
    } else {
        let extra = h::distance_extra(code);
        let width = h::capacity(extra);
        crate::huffman_proofs::capacity_positive(extra);
        assert(h::capacity(extra + 1) == 2 * width);
        if code % 2 == 0 {
            assert((code + 1) % 2 == 1);
            assert(h::distance_extra(code + 1) == extra);
            assert(h::distance_base(code) == 1 + 2 * width);
            assert(h::distance_base(code + 1) == 1 + 3 * width);
        } else {
            assert(code % 2 == 1 && (code + 1) % 2 == 0);
            assert(h::distance_extra(code + 1) == extra + 1);
            assert(h::capacity(extra + 2) == 4 * width);
            assert(h::distance_base(code) == 1 + 3 * width);
            assert(h::distance_base(code + 1) == 1 + 4 * width);
        }
    }
}

pub(crate) proof fn distance_order(left: nat, right: nat)
    requires left <= right < 30,
    ensures h::distance_base(left) <= h::distance_base(right),
    decreases right - left,
{
    if left < right {
        distance_advance(left);
        distance_order(left + 1, right);
    }
}

pub(crate) proof fn rfc_length_endpoints()
    ensures model::length_cell(0, 0), !model::length_cell(1, 0),
        model::length_cell(254, 27), !model::length_cell(254, 28),
        model::length_cell(255, 28), !model::length_cell(255, 27),
{
    capacities();
}

pub(crate) proof fn rfc_distance_endpoints()
    ensures model::distance_value(1, 0), !model::distance_value(2, 0),
        model::distance_value(257, 16), !model::distance_value(257, 17),
        model::distance_value(32768, 29), !model::distance_value(32769, 29),
{
    capacities();
}

pub(crate) proof fn capacities()
    ensures h::capacity(0) == 1, h::capacity(1) == 2, h::capacity(2) == 4,
        h::capacity(3) == 8, h::capacity(4) == 16, h::capacity(5) == 32,
        h::capacity(6) == 64, h::capacity(7) == 128, h::capacity(8) == 256,
        h::capacity(9) == 512, h::capacity(10) == 1024, h::capacity(11) == 2048,
        h::capacity(12) == 4096, h::capacity(13) == 8192, h::capacity(14) == 16384,
{
    assert(h::capacity(0) == 1 && h::capacity(1) == 2 && h::capacity(2) == 4
        && h::capacity(3) == 8 && h::capacity(4) == 16 && h::capacity(5) == 32
        && h::capacity(6) == 64 && h::capacity(7) == 128 && h::capacity(8) == 256
        && h::capacity(9) == 512 && h::capacity(10) == 1024 && h::capacity(11) == 2048
        && h::capacity(12) == 4096 && h::capacity(13) == 8192 && h::capacity(14) == 16384)
        by (compute);
}

}
