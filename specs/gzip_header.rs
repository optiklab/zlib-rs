use vstd::prelude::*;

verus! {

pub open spec fn magic(word: u64) -> bool {
    word as nat == 31 + 256 * 139
}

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
