use vstd::prelude::*;

struct NativeBaggage {
    #[cfg(target_arch = "x86_64")]
    register: core::arch::x86_64::__m128i,
    #[cfg(target_arch = "x86")]
    register: core::arch::x86::__m128i,
}

verus! {

#[verifier::external_type_specification]
#[verifier::external_body]
struct ExNativeBaggage(NativeBaggage);

struct Projection {
    unused: NativeBaggage,
    position: usize,
}

fn advance(state: &mut Projection)
    requires old(state).position < usize::MAX,
    ensures final(state).position == old(state).position + 1,
        final(state).unused == old(state).unused,
{
    state.position += 1;
}

}
