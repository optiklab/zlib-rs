#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

use super::tree_parameters::L_CODES;

/// heap used to build the Huffman trees
///
/// The sons of heap[n] are heap[2*n] and heap[2*n+1]. heap[0] is not used.
/// The same heap array is used to build all trees.
#[cfg_attr(verus_keep_ghost, verus_verify)]
#[derive(Clone)]
pub(super) struct Heap {
    pub(super) heap: [u32; 2 * L_CODES + 1],

    /// number of elements in the heap
    pub(super) heap_len: usize,

    /// element of the largest frequency
    pub(super) heap_max: usize,

    pub(super) depth: [u8; 2 * L_CODES + 1],
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl Heap {
    #[cfg_attr(verus_keep_ghost, verus_spec(result =>
        ensures result.heap_len == 0, result.heap_max == 0,
            forall|index: int| 0 <= index < 573 ==> #[trigger] result.heap@[index] == 0
                && result.depth@[index] == 0,
    ))]
    pub(super) fn new() -> Self {
        Self {
            heap: [0; 2 * L_CODES + 1],
            heap_len: 0,
            heap_max: 0,
            depth: [0; 2 * L_CODES + 1],
        }
    }
}
