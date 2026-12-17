use super::constants::CRC32_LSB_POLY;

#[cfg(verus_keep_ghost)]
use crate::{crc_generator_proofs as generator, crc_proofs, crc_specs};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == crc_specs::shift_bits(crc1, 8 * len2 as nat) ^ crc2,
        forall|start: u32, first: Seq<u8>, second: Seq<u8>|
            crc1 == crc_specs::checksum_update(start, first)
                && crc2 == crc_specs::checksum_update(0, second)
                && second.len() == len2
            ==> result == crc_specs::checksum_update(start, first + second),
))]
pub const fn crc32_combine(crc1: u32, crc2: u32, len2: u64) -> u32 {
    let op = crc32_combine_gen(len2);
    #[cfg(verus_keep_ghost)]
    proof! {
        crc_proofs::monomial_product(crc1, 8 * len2 as nat);
    }
    let result = crc32_combine_op(crc1, crc2, op);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|start: u32, first: Seq<u8>, second: Seq<u8>|
            crc1 == crc_specs::checksum_update(start, first)
                && crc2 == crc_specs::checksum_update(0, second)
                && second.len() == len2
            implies result == crc_specs::checksum_update(start, first + second) by {
            generator::checksum_concat(start, first, second);
        }
    }
    result
}

#[inline(always)]
#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == crc_specs::shift_bits(crc_specs::ONE, 8 * len2 as nat),
))]
pub const fn crc32_combine_gen(len2: u64) -> u32 {
    #[cfg(verus_keep_ghost)]
    proof! {
        reveal_with_fuel(generator::power_of_two, 4);
        assert(generator::power_of_two(3) == 8) by (compute);
    }
    x2nmodp(len2, 3)
}

#[inline(always)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == crc_specs::product(op, crc1) ^ crc2,
))]
pub const fn crc32_combine_op(crc1: u32, crc2: u32, op: u32) -> u32 {
    multmodp(op, crc1) ^ crc2
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(crate) const X2N_TABLE: [u32; 32] = [
    0x40000000, 0x20000000, 0x08000000, 0x00800000, 0x00008000, 0xedb88320, 0xb1e6b092, 0xa06a2517,
    0xed627dae, 0x88d14467, 0xd7bbfe6a, 0xec447f11, 0x8e7ea170, 0x6427800e, 0x4d47bae0, 0x09fe548f,
    0x83852d0f, 0x30362f1a, 0x7b5a9cc3, 0x31fec169, 0x9fec022a, 0x6c8dedc4, 0x15d6874d, 0x5fde7a4e,
    0xbad90e37, 0x2e4e5eef, 0x4eaba214, 0xa8a472c0, 0x429a969e, 0x148d302a, 0xc40ba6d0, 0xc4e22c3c,
];

// Return a(x) multiplied by b(x) modulo p(x), where p(x) is the CRC polynomial,
// reflected. Zero is accepted, including through the public combine-op API.
#[cfg_attr(verus_keep_ghost, verifier::loop_isolation(false))]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == crc_specs::product(a, initial_b),
))]
pub(crate) const fn multmodp(a: u32, initial_b: u32) -> u32 {
    let mut b = initial_b;
    #[cfg(verus_keep_ghost)]
    proof! {
        crc_proofs::bit_identities(a);
        assert(crc_specs::remaining_mask(0) == u32::MAX) by (compute);
    }
    if a == 0 {
        #[cfg(verus_keep_ghost)]
        proof! { crc_proofs::zero_terms(a, b, 0); }
        return 0;
    }
    let mut m = 1 << 31;
    let mut p = 0;
    #[cfg(verus_keep_ghost)]
    proof! {
        crc_proofs::bit_identities(crc_specs::product(a, initial_b));
        assert(crc_specs::coefficient_mask(0) == 0x8000_0000u32) by (compute);
        assert(m == 0x8000_0000u32) by (bit_vector) requires m == 1u32 << 31;
        assert(crc_proofs::multiplication_at(a, initial_b, m, p, b, 0));
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant crc_proofs::multiplication_state(a, initial_b, m, p, b),
        decreases m,
    ))]
    while m != 0 {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost steps = choose|i: nat|
                crc_proofs::multiplication_at(a, initial_b, m, p, b, i);
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            crc_proofs::unfold_term(a, initial_b, steps);
            crc_proofs::bit_identities(crc_specs::product_terms(a, initial_b, steps + 1));
        }
        if (a & m) != 0 {
            #[cfg(verus_keep_ghost)]
            proof! {
                crc_proofs::xor_reassociate(p, b,
                    crc_specs::product_terms(a, initial_b, steps + 1));
            }
            p ^= b;
            if (a & (m - 1)) == 0 {
                #[cfg(verus_keep_ghost)]
                proof! {
                    crc_proofs::lower_mask(steps as u32);
                    crc_proofs::zero_terms(a, initial_b, steps + 1);
                    crc_proofs::bit_identities(p);
                }
                return p;
            }
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            crc_proofs::next_mask(steps as u32);
            crc_proofs::shift_step(initial_b, steps);
            assert((m >> 1) < m) by (bit_vector) requires m > 0;
            assert(crc_proofs::multiplication_at(a, initial_b, m >> 1, p,
                crc_specs::times_x(b), steps + 1));
        }
        m >>= 1;
        b = if (b & 1) != 0 {
            (b >> 1) ^ CRC32_LSB_POLY as u32
        } else {
            b >> 1
        };
    }

    #[cfg(verus_keep_ghost)]
    proof! { crc_proofs::finish_multiplication(a, initial_b, m, p, b); }
    p
}

// Return x^(n * 2^k) modulo p(x).
#[cfg_attr(verus_keep_ghost, cfg_eval)]
#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    requires initial_k <= u32::MAX - 64,
    ensures result == crc_specs::shift_bits(crc_specs::ONE,
        initial_n as nat * generator::power_of_two(initial_k as nat)),
))]
pub(crate) const fn x2nmodp(initial_n: u64, initial_k: u32) -> u32 {
    let mut n = initial_n;
    let mut k = initial_k;
    let mut p: u32 = 1 << 31; /* x^0 == 1 */
    #[cfg(verus_keep_ghost)]
    proof_decl! {
        let ghost mut steps: u32 = 0;
    }
    #[cfg(verus_keep_ghost)]
    proof! {
        assert(1u32 << 31 == crc_specs::ONE && initial_n >> 0 == initial_n) by (bit_vector);
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant initial_k <= u32::MAX - 64, steps <= 64,
            k as nat == initial_k as nat + steps as nat,
            n == initial_n >> steps,
            crc_specs::shift_bits(p, n as nat * generator::power_of_two(k as nat))
                == crc_specs::shift_bits(crc_specs::ONE,
                    initial_n as nat * generator::power_of_two(initial_k as nat)),
        decreases n,
    ))]
    while n > 0 {
        #[cfg(verus_keep_ghost)]
        proof_decl! {
            let ghost before_p = p;
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            generator::iteration_budget(initial_n, n, steps);
            generator::table_power(k);
            generator::table_index(k);
        }
        if (n & 1) != 0 {
            p = multmodp(X2N_TABLE[k as usize & 31], p);
            #[cfg(verus_keep_ghost)]
            proof! {
                crc_proofs::monomial_product(before_p, generator::power_of_two(k as nat));
            }
        }
        #[cfg(verus_keep_ghost)]
        proof! {
            generator::residual_shift(before_p, n, k, p);
            steps = (steps + 1) as u32;
        }
        n >>= 1;
        k += 1;
    }

    #[cfg(verus_keep_ghost)]
    proof! {
        assert(n == 0);
        assert(n as nat * generator::power_of_two(k as nat) == 0) by (nonlinear_arith)
            requires n == 0;
        assert(crc_specs::shift_bits(p, 0) == p);
    }
    p
}

#[cfg(test)]
mod test {
    use super::*;

    use crate::crc32::crc32;

    #[test]
    fn zero_crc_operator_is_total() {
        for first in [0, 1, 0x1234_5678, u32::MAX] {
            for second in [0, 1, 0x9abc_def0, u32::MAX] {
                assert_eq!(crc32_combine_op(first, second, 0), second);
            }
        }
    }

    #[test]
    fn identity_crc_operator() {
        for first in [0, 1, 0x1234_5678, u32::MAX] {
            for second in [0, 1, 0x9abc_def0, u32::MAX] {
                assert_eq!(crc32_combine_op(first, second, 0x8000_0000), first ^ second);
            }
        }
    }

    #[test]
    fn test_crc32_combine() {
        ::quickcheck::quickcheck(test as fn(_) -> _);

        fn test(data: Vec<u8>) -> bool {
            let Some(buf_len) = data.first().copied() else {
                return true;
            };

            let buf_size = Ord::max(buf_len, 1) as usize;

            let crc0 = 0;
            let mut crc1 = crc0;
            let mut crc2 = crc0;

            /* CRC32 */
            for chunk in data.chunks(buf_size) {
                let crc3 = crc32(crc0, chunk);
                let op = crc32_combine_gen(chunk.len() as _);
                let crc4 = crc32_combine_op(crc1, crc3, op);
                crc1 = crc32(crc1, chunk);

                assert_eq!(crc1, crc4);
            }

            crc2 = crc32(crc2, &data);

            assert_eq!(crc1, crc2);

            let combine1 = crc32_combine(crc1, crc2, data.len() as _);
            let combine2 = crc32_combine(crc1, crc1, data.len() as _);
            assert_eq!(combine1, combine2);

            // Fast CRC32 combine.
            let op = crc32_combine_gen(data.len() as _);
            let combine1 = crc32_combine_op(crc1, crc2, op);
            let combine2 = crc32_combine_op(crc2, crc1, op);
            assert_eq!(combine1, combine2);

            let combine1 = crc32_combine(crc1, crc2, data.len() as _);
            let combine2 = crc32_combine_op(crc2, crc1, op);
            assert_eq!(combine1, combine2);

            true
        }
    }
}
