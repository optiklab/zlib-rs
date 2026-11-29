use vstd::prelude::*;

verus! {

pub(crate) open spec fn matching(left: Seq<u8>, right: Seq<u8>, count: nat) -> bool {
    count <= left.len() && count <= right.len()
        && forall|index: int| 0 <= index < count ==> #[trigger] left[index] == right[index]
}

pub(crate) open spec fn longest(left: Seq<u8>, right: Seq<u8>, count: nat) -> bool {
    matching(left, right, count)
        && (count == left.len() || count == right.len() || left[count as int] != right[count as int])
}

pub(crate) open spec fn word_pair(word: u64, left: u64, right: u64) -> bool {
    word == left ^ right
}

pub(crate) open spec fn rle_window(input: Seq<u8>, src: Seq<u8>, position: nat, byte: u8) -> bool {
    0 < position && position + src.len() <= input.len() && input[position as int - 1] == byte
        && src == input.subrange(position as int, (position + src.len()) as int)
}

pub(crate) open spec fn window_pair(
    input: Seq<u8>, left: Seq<u8>, right: Seq<u8>, position: nat, distance: nat,
) -> bool {
    0 < distance <= position && position + left.len() <= input.len() && right.len() == left.len()
        && left == input.subrange(position as int, (position + left.len()) as int)
        && right == input.subrange((position - distance) as int, (position - distance + right.len()) as int)
}

pub(crate) open spec fn rle_tail_window(input: Seq<u8>, tail: Seq<u8>, position: nat, byte: u8) -> bool {
    0 < position && position + 258 <= input.len() && tail.len() == 256
        && input[position as int - 1] == byte && input[position as int] == byte
        && input[position as int + 1] == byte
        && tail == input.subrange((position + 2) as int, (position + 258) as int)
}

pub(crate) open spec fn rle_probe_window(input: Seq<u8>, scan: Seq<u8>, start: nat) -> bool {
    0 < start && start + 258 <= input.len() && scan.len() == 259
        && scan == input.subrange((start - 1) as int, (start + 258) as int)
}

pub(crate) open spec fn rle_available_window(
    input: Seq<u8>, scan: Seq<u8>, start: nat, lookahead: nat,
) -> bool {
    let readable = if lookahead < 258 { lookahead } else { 258 };
    0 < start && start + lookahead <= input.len() && scan.len() == 259
        && scan.take((readable + 1) as int)
            == input.subrange((start - 1) as int, (start + readable) as int)
}

pub(crate) open spec fn rle_source_window(
    input: Seq<u8>, window: Seq<u8>, start: nat, position: nat, lookahead: nat,
) -> bool {
    let readable = if lookahead < 258 { lookahead } else { 258 };
    0 < start && start + 258 <= window.len()
        && 0 < position && position + lookahead <= input.len()
        && forall|index: int| -1 <= index < readable ==>
            #[trigger] input[position + index] == window[start + index]
}

pub(crate) open spec fn window_capacity(
    size: nat, start: nat, lookahead: nat, free: nat,
) -> bool {
    start + lookahead + free == size
}

pub(crate) open spec fn window_input(
    input: Seq<u8>, window: Seq<u8>, start: nat, position: nat, lookahead: nat,
) -> bool {
    start + lookahead <= window.len() && position + lookahead <= input.len()
        && forall|index: int| -1 <= index < lookahead
            && 0 <= start + index && 0 <= position + index ==>
                #[trigger] input[position + index] == window[start + index]
}

pub(crate) open spec fn rle_pending_window(
    input: Seq<u8>, window: Seq<u8>, start: nat, position: nat, lookahead: nat,
) -> bool {
    let readable = if lookahead < 258 { lookahead } else { 258 };
    0 < start && start + lookahead <= window.len()
        && 0 < position && position + lookahead <= input.len()
        && window.subrange((start - 1) as int, (start + readable) as int)
            == input.subrange((position - 1) as int, (position + readable) as int)
}

}
