use core::ffi::c_ulong;
use vstd::prelude::*;

verus! {

pub proof fn append(total: nat, current: c_ulong, consumed: usize, next: c_ulong)
    requires
        current as nat == total % (c_ulong::MAX as nat + 1),
        next as nat == (current as nat + consumed as nat) % (c_ulong::MAX as nat + 1),
    ensures
        next as nat == (total + consumed as nat) % (c_ulong::MAX as nat + 1),
{
    vstd::arithmetic::div_mod::lemma_add_mod_noop_right(
        consumed as int, total as int, c_ulong::MAX as int + 1);
}

pub proof fn chunking(total: nat, first: nat, second: nat)
    ensures
        ((total + first) % (c_ulong::MAX as nat + 1) + second)
                % (c_ulong::MAX as nat + 1)
            == (total + first + second) % (c_ulong::MAX as nat + 1),
{
    vstd::arithmetic::div_mod::lemma_add_mod_noop_right(
        second as int, (total + first) as int, c_ulong::MAX as int + 1);
}

}
