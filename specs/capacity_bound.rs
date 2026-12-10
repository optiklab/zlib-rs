use crate::huffman_specs as h;
use vstd::prelude::*;

verus! {

// DEFLATE RFC 1951 sections 3.2.2 and 3.2.5: Implementation-specific backing sizes for selected Huffman table configurations.
pub(crate) open spec fn tight_backing(lengths: Seq<u16>, requested: nat, extent: int) -> bool {
    (requested == 10 && lengths.len() <= 286 && extent >= 1332)
        || (requested == 9 && lengths.len() <= 30 && extent >= 592)
}

// DEFLATE RFC 1951 section 3.2.2: Table-capacity helper rounding available entries into groups, not a wire requirement.
pub(crate) open spec fn rounded(available: nat, size: int) -> int {
    (available + size - 1) / size
}

// DEFLATE RFC 1951 section 3.2.2: Table-capacity helper counting unused entries in rounded groups.
pub(crate) open spec fn slack(available: nat, size: int) -> int {
    rounded(available, size) * size - available
}

// DEFLATE RFC 1951 sections 3.2.2 and 3.2.7: Bound implementation table space for codes of at most 15 bits.
pub(crate) open spec fn upper(root: nat, depth: nat, available: nat, remaining: nat) -> Option<nat> {
    if 1 <= root < depth <= 15 {
        let size = h::capacity((depth - root) as nat);
        Some((remaining + slack(available, size) + h::capacity((15 - root) as nat)
            - size - (15 - depth)) as nat)
    } else { None }
}

}
