use crate::gzip_header_specs as model;
use vstd::prelude::*;

verus! {

pub proof fn first_zero_prefix(input: Seq<u8>, prefix: Seq<u8>, zero: nat)
    requires model::terminated_prefix(input, prefix),
        zero < input.len(), input[zero as int] == 0,
        forall|i: int| 0 <= i < zero ==> #[trigger] input[i] != 0,
    ensures prefix == input.take(zero as int + 1),
        prefix.len() == zero + 1,
{
    assert(prefix.len() <= zero + 1);
    if prefix.len() <= zero {
        assert(prefix.len() > 0);
        assert(prefix[prefix.len() - 1] == 0);
        assert(input[prefix.len() - 1] != 0);
    }
}

pub proof fn extend_string_prefix(prior: Seq<u8>, input: Seq<u8>, chunk: Seq<u8>)
    requires forall|i: int| 0 <= i < prior.len() ==> #[trigger] prior[i] != 0,
        model::terminated_prefix(input, chunk),
    ensures model::terminated_prefix(prior + input, prior + chunk),
{
    assert((prior + chunk) =~= (prior + input).take(prior.len() as int + chunk.len() as int));
    assert forall|i: int| 0 <= i < (prior + chunk).len() - 1 implies
        #[trigger] (prior + chunk)[i] != 0 by {
        if i >= prior.len() { assert(chunk[i - prior.len()] != 0); }
    }
    assert forall|i: int| 0 <= i < (prior + input).len()
        && #[trigger] (prior + input)[i] == 0 implies
        (prior + chunk).len() <= i + 1 by {
        if i < prior.len() {
            assert(prior[i] != 0);
        } else {
            assert(input[i - prior.len()] == 0);
        }
    }
}

pub proof fn rfc1952(id1: u8, id2: u8, method: u8, flags: u8)
    ensures
        model::magic((id1 as nat + 256 * id2 as nat) as u64)
            == (id1 == 31 && id2 == 139),
        model::decode((method as nat + 256 * flags as nat) as u64)
            == if method != 8 {
                Err("unknown compression method\0")
            } else if flags >= 32 {
                Err("unknown header flags set\0")
            } else {
                Ok(())
            },
{
    let marker = id1 as nat + 256 * id2 as nat;
    let fields = method as nat + 256 * flags as nat;
    assert(marker <= u16::MAX && fields <= u16::MAX);
    assert(marker % 256 == id1 && marker / 256 == id2);
    assert(fields % 256 == method);
    assert((fields / 8192) % 8 == flags as nat / 32);
}

}
