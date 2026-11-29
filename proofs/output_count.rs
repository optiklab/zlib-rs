use vstd::prelude::*;

verus! {

pub proof fn append(total: nat, current: usize, written: usize, next: usize)
    requires
        current as nat == total % (usize::MAX as nat + 1),
        next as nat == (current as nat + written as nat) % (usize::MAX as nat + 1),
    ensures
        next as nat == (total + written as nat) % (usize::MAX as nat + 1),
{
    vstd::arithmetic::div_mod::lemma_add_mod_noop_right(
        written as int, total as int, usize::MAX as int + 1);
}

pub proof fn length_projection(total: nat, current: usize)
    requires current as nat == total % (usize::MAX as nat + 1),
    ensures current as nat % 4294967296 == total % 4294967296,
{
    let modulus = usize::MAX as int + 1;
    assert(modulus == 4294967296 || modulus == 18446744073709551616);
    assert(modulus == 4294967296 * (modulus / 4294967296));
    vstd::arithmetic::div_mod::lemma_mod_mod(
        total as int, 4294967296, modulus / 4294967296);
}

pub proof fn gzip_length(
    total: nat, current: usize, first: u8, second: u8, third: u8, fourth: u8,
)
    requires current as nat == total % (usize::MAX as nat + 1),
    ensures crate::wrapper_word_specs::length_matches(
        (first as nat + second as nat * 256
            + third as nat * 65536 + fourth as nat * 16777216) as u64, current)
        == (first as nat + second as nat * 256
            + third as nat * 65536 + fourth as nat * 16777216 == total % 4294967296),
{
    length_projection(total, current);
    crate::wrapper_word_proofs::rfc1952_length(first, second, third, fourth, current);
}

}
