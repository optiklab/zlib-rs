use crate::{gzip_header, gzip_header_proofs};
use vstd::prelude::*;

verus! {

fn check_first_terminator(input: &[u8], zero: usize)
    requires zero < input.len(), input@[zero as int] == 0,
        forall|i: int| 0 <= i < zero ==> #[trigger] input@[i] != 0,
{
    let prefix = gzip_header::string_prefix(input);
    proof { gzip_header_proofs::first_zero_prefix(input@, prefix@, zero as nat); }
    assert!(prefix.len() == zero + 1);
    assert(prefix@ == input@.take(zero as int + 1));
}

fn check_unterminated(input: &[u8])
    requires forall|i: int| 0 <= i < input.len() ==> #[trigger] input@[i] != 0,
{
    let prefix = gzip_header::string_prefix(input);
    if prefix.len() < input.len() {
        assert(prefix.len() > 0);
        assert(prefix@[prefix.len() - 1] == 0);
        assert(input@[prefix.len() - 1] != 0);
    }
    assert!(prefix.len() == input.len());
    assert(prefix@ == input@);
}

pub fn main() {
    check_first_terminator(&[0u8], 0);
    check_first_terminator(&[255u8, 1, 0, 2, 0], 2);
    check_unterminated(&[]);
    check_unterminated(&[255u8, 65, 1]);
}

}
