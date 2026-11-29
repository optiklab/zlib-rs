use vstd::prelude::*;

verus! {

// RFC 1951 section 3.2.4: the upper half must complement the lower half.
pub(crate) open spec fn decode(word: u32) -> Option<usize> {
    let length = word as nat % 65536;
    let complement = word as nat / 65536;
    if length + complement == 65535 { Some(length as usize) } else { None }
}

}
