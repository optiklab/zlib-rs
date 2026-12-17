use vstd::prelude::*;

verus! {

// gzip RFC 1952 sections 2.1 and 2.3.1: Recognize ID1 and ID2 in a two-byte little-endian word.
pub open spec fn magic(word: u64) -> bool {
    word as nat == 31 + 256 * 139
}

// gzip RFC 1952 sections 2.3.1 and 2.3.1.2: Reject unsupported compression methods and nonzero reserved flag bits.
pub open spec fn decode(word: u64) -> Result<(), &'static str> {
    if word as nat % 256 != 8 {
        Err("unknown compression method\0")
    } else if (word as nat / 8192) % 8 != 0 {
        Err("unknown header flags set\0")
    } else {
        Ok(())
    }
}

// RFC 1952 2.3.1: FNAME and FCOMMENT end at the first zero octet.
// gzip RFC 1952 section 2.3.1: Model a name/comment prefix through its first zero byte or the available input end.
pub open spec fn terminated_prefix(input: Seq<u8>, prefix: Seq<u8>) -> bool {
    prefix.len() <= input.len()
        && prefix == input.take(prefix.len() as int)
        && (prefix.len() == 0) == (input.len() == 0)
        && (forall|i: int| 0 <= i < prefix.len() - 1 ==> #[trigger] prefix[i] != 0)
        && (prefix.len() < input.len() ==> prefix[prefix.len() - 1] == 0)
        && (forall|i: int| 0 <= i < input.len() && #[trigger] input[i] == 0 ==>
            prefix.len() <= i + 1)
}

}
