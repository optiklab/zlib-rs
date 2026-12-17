# Verus changes required by this verification

The current zlib-rs verification setup uses seven local Verus/vstd changes:
one Cargo-Verus fix, four standard-library specification additions, and two
raw-buffer extensions. These are seven review units, not seven confirmed Verus bugs.
Trusted contracts are assumptions that Verus does not prove here.

The proposals use upstream base `bb65579233a294e19c1fea003f22c324bc8f498a`.
The commit IDs below identify the prepared review changes, not upstream acceptance.
All `source\...` paths refer to the Verus checkout.
Links to zlib-rs files identify the code that needs each capability.

## 1. Preserve Cargo verification dependencies

Cargo could reuse a successful result after the selected proof or a proof-only
source file changed. The second compiler pass removed verification dependencies
from Cargo's dependency record.

The fix carries those dependencies into the second pass. It changes cache
invalidation, not proof rules, and adds no trusted contract.

- Code: `source\rust_verify\src\cargo_verus_dep_tracker.rs` (`DepTracker::from_session`),
  `source\rust_verify\src\driver.rs`, and `source\rust_verify\src\verifier.rs`.
- Regression: `source\rust_verify_test\tests\cargo.rs`
  (`cargo_focus_invalidates_verification_inputs`).
- Review commit: `d1b77e88d`.

## 2. Specify bounded `Iterator::count`

The [symbol-record iterator](../zlib-rs/src/deflate/symbol_buffer.rs) implements
an optimized `count`. Verus needs a contract for that trait method.

The contract requires the modeled iterator laws and a remaining length that
fits in `usize`. It returns that length without claiming that counting produces
the discarded elements. Custom overrides must prove the contract.

- Code: `source\vstd\std_specs\iter.rs` (`Iterator::count`).
- Regressions: `source\rust_verify_test\tests\iterators.rs`.
- Review commit: `156e76a20`.

## 3. Specify wrapping pointer addition

The [Writer](../zlib-rs/src/inflate/writer/owned.rs) advances its output pointer
with `wrapping_add`. The added contracts cover both constant and mutable pointers.

They specify element-scaled address arithmetic, including wraparound, and
preserve provenance: the pointer's association with its originating allocation.
They grant no permission to read or write through the resulting pointer.

- Code: `source\vstd\raw_ptr.rs` (`pointer_specs!`, `spec_wrapping_add`).
- Regressions: `source\rust_verify_test\tests\raw_ptrs.rs`.
- Review commit: `a10fdaa7b`.

## 4. Specify slice-pointer shape

[Empty-buffer construction](../zlib-rs/src/weak_slice/parts.rs) needs a nonnull,
aligned pointer from an empty slice. The proposal specifies `[T]::as_ptr` and
`[T]::as_mut_ptr`, including empty slices and zero-sized element types.

The contracts establish nonnull alignment and preserve values for the mutable
call. They do not grant memory ownership, a fixed address, or stable allocation identity.

- Code: `source\vstd\std_specs\slice.rs` (`as_ptr`, `as_mut_ptr`).
- Regressions: `source\rust_verify_test\tests\slice_pointers.rs`.
- Review commit: `c567873a4`.

## 5. Allow unconstrained x86 feature detection

[CPU detection](../zlib-rs/src/cpu_features.rs) selects copy widths in the
[Writer](../zlib-rs/src/inflate/writer/owned.rs). Verus needs to accept the
`sse`, `avx2`, `bmi1`, and `bmi2` detection calls.

Each added contract returns an arbitrary boolean. It does not establish
hardware support, consistent results between calls, or permission to execute
feature-specific instructions. The internal Rust API paths depend on the compiler version.

- Code: `source\vstd\std_specs\arch.rs`, with module gates in
  `source\vstd\std_specs\mod.rs` and `source\vstd\vstd.rs`.
- Regressions: `source\rust_verify_test\tests\arch.rs`.
- Review commit: `1a9fe6b37`.

## 6. Add dynamic raw-buffer permissions

The [buffer owners](../zlib-rs/src/weak_slice/parts.rs) need to describe
variable-length storage, including initialized and uninitialized cells.
Fixed-size array permissions do not cover that representation.

`PointsToSlice<T>` records the pointer, provenance, and each cell's contents.
The extension adds three axioms: `from_raw`, `leak_contents`, and `into_raw`.
Four trusted borrow implementations cover initialized and possibly uninitialized
shared and mutable slices: `slice_ref`, `slice_mut`, `slice_uninit_ref`, and
`slice_uninit_mut`.

An axiom is an assumed rule, not a proved result. The permission representation
and borrow implementations also extend the trusted memory model.
Review allocation validity, exclusive ownership, lifetimes, initialization, and
preservation of cells outside each borrowed range.
The interface excludes zero-sized element types and requires existing raw-memory
permission. Address checks alone do not establish ownership.

- Code: `source\vstd\raw_slice.rs`, exported by `source\vstd\vstd.rs`.
- Regressions: `source\rust_verify_test\tests\raw_slices.rs`.
- Review commit: `a65444012`.

## 7. Add permission-checked raw byte copying

The [raw-input adapter](../zlib-rs/src/deflate/raw_input.rs) copies external
input without first constructing a Rust slice over it.
`copy_nonoverlapping_bytes` supplies the corresponding trusted contract.

It requires initialized, stable source bytes, exclusive destination permission,
and nonoverlapping ranges. It specifies the copied bytes and preserves every
destination cell outside the copied range. It neither creates ownership from
addresses nor proves the underlying Rust intrinsic.

This change depends on item 6.

- Code: `source\vstd\raw_slice.rs` (`copy_nonoverlapping_bytes`).
- Regressions: `source\rust_verify_test\tests\raw_slices.rs`.
- Review commit: `3b9ddf986`.

## Review boundary

Items 2-7 add trusted specifications or memory-model support.
Review items 6 and 7 first because the buffer-ownership proofs depend on those assumptions.
Passing tests or a `--no-cheating` run on the zlib-rs proof root does not prove
that the imported trusted contracts correctly model Rust.

The seven changes do not establish public C-pointer ownership, real allocator
callback behavior, or whole-library correctness. The zlib-rs proof lemmas,
solver-budget adjustments, and test runners are not additional Verus changes.
See the [scope and assumptions](verification-scoped-theorem.md) and the
[build and verification guide](../verus/README.md) for those separate concerns.
