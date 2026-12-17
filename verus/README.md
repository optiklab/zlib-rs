# Same-source Verus verification

**Start here:** Read [what the proofs cover](#what-the-proofs-cover).
To run them, go to [Run the current proof scope](#run-the-current-proof-scope).

This directory connects Verus to the production code in `zlib-rs`.
The repository contains mathematical specifications, annotated production
functions, proof lemmas, and programs that combine those functions.
It does **not** contain a proof that the entire library or public C API is correct.

## What the proofs cover

The current review scope covers two specific uses of the zlib decoder.
A separate proof covers one retry step.

| Case | Result and boundary |
|---|---|
| One final uncompressed zlib block | For payloads of 0..65535 bytes, the decoder produces the exact payload. It reports success only when the supplied Adler32 trailer matches. |
| Invalid two-byte zlib headers | With window value 15 and zlib-only configuration, the decoder rejects the modeled invalid headers, consumes two bytes, and produces no output. |
| One retry after rejection | The retry returns `DataError`, preserves the original error message, and makes no additional progress. |
| Memory recovery | The programs construct State in physical memory, recover buffer permissions, and pass the entire allocation to a release function under an explicit contract. |

These composed proofs are **x86-only**. The stored-block case uses a specific
header-call sequence, sufficient input fallbacks, and one output buffer large
enough for the payload. Memory permissions and allocator behavior are required
conditions, not facts established for arbitrary callers.

The repository also contains proofs for scalar Adler32, CRC components,
bit handling, Huffman tables, decoder transitions, encoder components, and
bounded encoder/decoder roundtrips. A component proof does not establish every
public path that can call that component.

Use the [proof report](../docs/verification-scoped-theorem.md)
for exact assumptions and results. Use the
[verification plan](../docs/verification-plan.md) for remaining work.
Independent review of the models and trusted Verus changes remains open.

## How same-source verification works

**The production function and the verified function share the same source.**
We do not replace the implementation with a second executable decoder written
only for the proof.

There are three layers:

1. **Specifications describe the required behavior.** Files in `specs` define
   mathematical byte sequences, checksums, code tables, and state transitions.
2. **Production contracts connect code to those specifications.** A `requires`
   clause states entry conditions. An `ensures` clause states the result.
   Loop invariants and decreasing measures support loop proofs.
3. **Proof lemmas establish the connections.** Files in `proofs` establish
   mathematical properties and help Verus prove the production contracts.

The [proof root](lib.rs) imports production files directly with `#[path]`.
For example, the zlib-header modules come from these files:

```rust
#[path = "../zlib-rs/src/inflate/zlib_header.rs"]
mod zlib_header;
#[path = "../proofs/zlib_header.rs"]
mod zlib_header_proofs;
#[path = "../specs/zlib_header.rs"]
mod zlib_header_specs;
```

In the production source, `#[cfg_attr(verus_keep_ghost, verus_spec(...))]`
attaches contracts to ordinary Rust functions. Code under
`#[cfg(verus_keep_ghost)]` supplies proof-only information.
Normal Rust builds exclude that information.

The [workspace](../Cargo.toml) includes the [proof package](Cargo.toml).
Its `package.metadata.verus.verify` setting enables Cargo-Verus verification.
The runtime library does not depend on `vstd`. Ordinary Cargo builds exclude
the proof root and do not require the verifier or perform formal verification.
Workspace builds can still compile the erased `vstd` dependency.

**Same source does not mean whole-library coverage.** Only imported modules,
enabled target configurations, and selected proof programs belong to a given
proof root. The default `scoped` feature imports the composed proof programs
directly. No generated root or PowerShell runner is needed.

Proof-root adapters such as [c_api.rs](c_api.rs) and [crc32.rs](crc32.rs)
support these imports. They do not prove the full C ABI or hardware dispatch.

## Find the relevant code

### Directory map

| Location | What it contains |
|---|---|
| [zlib-rs/src](../zlib-rs/src) | Production decoder, encoder, checksum, and memory-management code. Verification annotations live with the relevant functions. |
| [specs](../specs) | Mathematical definitions of formats, results, internal data, and state relations. |
| [proofs](../proofs) | Lemmas, independent properties, and connections between specifications and implementation contracts. |
| [verus/lib.rs](lib.rs) | The checked-in proof root, including the default scoped compositions. |
| [verus/experiments](experiments) | Proof programs, ownership experiments, and runners for selected combinations of production functions. |

Directory contents are not a coverage claim. Some experiments investigate a
tool limitation or a required condition rather than establish a complete result.

### Specifications and supporting proofs

| Topic | Useful starting files |
|---|---|
| Adler32 | [Specification](../specs/adler32.rs), [proofs](../proofs/adler32.rs), and [scalar implementation](../zlib-rs/src/adler32/generic.rs). |
| CRC | [Specification](../specs/crc32.rs), [proofs](../proofs/crc32.rs), and [production code](../zlib-rs/src/crc32). |
| Bits and Huffman codes | [BitReader specification](../specs/bitreader.rs), [BitReader proofs](../proofs/bitreader.rs), [Huffman specification](../specs/huffman.rs), and [canonical-interval proofs](../proofs/canonical_intervals.rs). |
| Blocks and headers | [Stored-block specification](../specs/stored_block.rs), [zlib-header specification](../specs/zlib_header.rs), and [zlib-header proofs](../proofs/zlib_header.rs). |
| Encoder data | [Payload specification](../specs/encoder_payload.rs), [payload proofs](../proofs/encoder_payload.rs), [symbol specification](../specs/encoder_symbols.rs), and [symbol proofs](../proofs/encoder_symbols.rs). |

The specifications interpret RFC 1950 for zlib, RFC 1951 for DEFLATE, and
RFC 1952 for gzip and CRC. They also describe internal representations that
the RFCs do not define. For example, an internal symbol record is not an
encoded DEFLATE byte sequence.

A proof that code agrees with a model does not establish that the model
correctly interprets the RFC. The
[reference decisions](../docs/verification-plan.md#open-interpretation-decisions)
remain part of independent review.

### Read the composed zlib proof in this order

1. Open [stored_allocator_cases.rs](experiments/stored_allocator_cases.rs).
   `allocated_zlib_headers` and `allocated_rejected_zlib_header` state the two
   entry contracts, including allocation failure and release.
2. Open [stored_state_slot_cases.rs](experiments/stored_state_slot_cases.rs).
   This connects execution to physical State storage and recovery of its owners.
3. Open [stored_decoder_state_cases.rs](experiments/stored_decoder_state_cases.rs).
   This covers header calls, payload/trailer transitions, rejection, and
   `retry_bad_zlib_stream`.
4. Open [supplied_io.rs](../zlib-rs/src/inflate/supplied_io.rs) and
   [stream.rs](../zlib-rs/src/inflate/stream.rs).
   These contain production helpers for buffers, counters, and decoder state.
5. Open [allocation_partition.rs](../zlib-rs/src/inflate/allocation_partition.rs)
   and [allocator contracts](experiments/external-allocator/contracts.rs).
   These define how the allocation is divided, recovered, and passed to release.

If prose differs from a source contract, use the contract as the exact proof statement.

## Run the current proof scope

Run `cargo verus verify` from the repository root after the one-time setup
below. The default features include the accumulated ownership, State,
streaming, and scoped zlib proof programs.

### Prerequisites

| Requirement | Configuration |
|---|---|
| Verus candidate | A compatible modified Verus/vstd checkout and build, based on `bb65579233a294e19c1fea003f22c324bc8f498a`. An unchanged upstream release is not a substitute. |
| Rust | `1.100.0-x86_64-pc-windows-msvc`, with `rustc-dev` and `llvm-tools`. |
| Targets and linker | Both `i686-pc-windows-msvc` and `x86_64-pc-windows-msvc`, with their Windows MSVC build tools. |
| Solver | Z3 4.16.0, selected with `VERUS_Z3_PATH`. |

The candidate includes dynamic slice permissions and related pointer, copy,
iterator, and feature-detection contracts. Those changes enlarge the trusted
boundary and require independent review. The
[Verus contribution document](../docs/verus-upstream-fixes.md) describes them.

The commands require an existing compatible candidate checkout and build.
This repository does not install that toolchain for you.
Keep `cargo-verus`, `verus`, and `rust_verify` from the same candidate build.
Cargo builds the matching proof libraries for the selected target from source;
it does not need a separate prebuilt x86 `vstd.vir`.

### One-time setup

1. Put the candidate's host binaries on PATH. Select its Rust compiler and
   solver. For example, in a Windows PowerShell terminal:

```powershell
$env:PATH = 'C:\tools\verus-candidate\source\target-verus\release;' + $env:PATH
$env:RUSTUP_TOOLCHAIN = '1.100.0-x86_64-pc-windows-msvc'
$env:VERUS_Z3_PATH = 'C:\tools\z3.exe'
$env:CARGO_TARGET_DIR = 'C:\verification-output\zlib-rs-target'
```

2. Copy [config.verus.example.toml](../.cargo/config.verus.example.toml) to
   `.cargo\config.toml`. Set its `vstd` path to the candidate's `source\vstd`
   directory. Merge the setting if you already have a Cargo configuration.
   The local file is ignored by Git.
3. Check `verus --version`, `cargo verus --help`, and the selected solver's
   version before running the proofs.

The source override is necessary: the manifest's upstream revision does not
contain the local trusted extensions. Without the matching override, the
scoped proof must fail rather than silently use different models.
No upstream merge is required.

Cargo updates `Cargo.lock` when applying the local patch. Keep those
local-source lockfile changes out of commits; the tracked lockfile describes
the portable upstream dependency graph for ordinary builds.

### Unrestricted proof runs

On a Windows x64 host, run these commands from the repository root:

```powershell
cargo verus verify
cargo verus verify --target i686-pc-windows-msvc
```

The first command checks the host scope. **The second command is required
for the composed zlib theorems.** Do not disable the default features.
The heavier functions carry the solver budget previously supplied by the
runner (`rlimit(40)`); no resource-budget argument is needed.

For stricter assumption checking, use this form for each target:

```powershell
cargo verus verify --fwd-verus-args-to roots --target x86_64-pc-windows-msvc -- --no-cheating
cargo verus verify --fwd-verus-args-to roots --target i686-pc-windows-msvc -- --no-cheating
```

Forward `--no-cheating` only to roots: `vstd` contains trusted specifications
and cannot be checked with that flag. This does not disable dependency
verification.

Require zero errors and a successful command exit. On a fresh build, inspect
every verification summary, including dependencies. The root must report
nonzero verified obligations; "nothing to verify" is not success.
Cargo can reuse successful
checks; use a new `CARGO_TARGET_DIR` when you need fresh results. Do not edit
source during a run. Counts are not coverage percentages.

`cargo verus verify` checks proofs; it does not execute runtime fixtures,
run mutation controls, or produce a review archive. Those are separate checks.

### Focused development is not full verification

For a faster check of one function or module, use `cargo verus focus`:

```powershell
cargo verus focus -p zlib-rs-verification --target i686-pc-windows-msvc -- --verify-module stored_stream_cases
```

Before reporting success for the selected scope, rerun unrestricted
`cargo verus verify` on both targets.
Do not disable lifetime checks or add assumptions to bypass missing proofs.

## Additional checks

### Controls and review automation

The [scoped review scripts](experiments/scoped-zlib-review) separate the
following tasks:

| Script | Purpose |
|---|---|
| [check-controls.ps1](experiments/scoped-zlib-review/check-controls.ps1) | Verify equivalent variants and require intended proof failures for incorrect variants. |
| [check-native.ps1](experiments/scoped-zlib-review/check-native.ps1) | Run related native tests on both widths and profiles, plus format and lint checks. |
| [audit.ps1](experiments/scoped-zlib-review/audit.ps1) | Compare source/tool identities, controls, native results, and predecessor evidence. |
| [package.ps1](experiments/scoped-zlib-review/package.ps1) | Create a review package from an explicit set of source and evidence files. |

A compiler error, unsupported feature, or solver timeout is not a successful
negative control. A command that selects zero tests is not a native test result.

A proof-root run alone is not complete review qualification. The existing
auditor is tied to its recorded source inventory and predecessor evidence;
it does not certify the Cargo refactor unchanged. See the
[review procedure](../docs/verification-scoped-theorem.md#produce-new-evidence).

The scripts remain for optional snapshot, runtime-fixture, mutation-control,
and archive work, not normal verification. In particular,
[verify-slice-writer.ps1](experiments/verify-slice-writer.ps1) still supports
those snapshot consumers.

The obsolete official-release runner and control script are removed.
They cannot check the current sources, which require the candidate's trusted
extensions. Their original versions remain in Git history.

[CI](../.github/workflows/verus.yml) runs native regressions, not formal proofs.
Automated scoped-proof CI still needs a way to provision the matching modified
verifier and `vstd`. A green native job is not a Verus verification result.

### Ordinary Rust checks

These commands run from the repository root and do not require Verus:

```powershell
cargo test -p zlib-rs --lib --features __internal-api --locked
cargo test -p libz-rs-sys --locked
cargo +stable fmt --all -- --check
cargo clippy -p zlib-rs --lib --tests --features __internal-api --locked -- -D warnings -A clippy::unnecessary_cast
```

`__internal-api` exposes the internal interface used by the C API crate.
The Clippy command permits existing `unnecessary_cast` warnings.
These commands do not replace platform CI, fuzzing, MSRV/package checks,
or performance qualification.

## What remains unproved

1. **Public ownership and callbacks:** establishing valid C buffers and stream
   headers, calling actual foreign allocators, and publishing raw error messages.
2. **General decoder behavior:** all compressed and malformed streams, arbitrary
   input/output schedules, dictionaries, and the remaining gzip paths.
3. **General encoder behavior:** all profiles, refill/flush decisions, and
   repeated public calls.
4. **Platform coverage:** every CPU dispatch path, hardware backend, target
   layout, and unsafe/FFI connection.
5. **Independent assurance:** agreement between the RFCs and models, and
   correctness of the trusted Verus extensions.

Passing an allocation to a contracted release function does not prove that the
operating system reclaims it. A termination proof does not establish a time or
memory limit. These results also do not establish constant-time behavior,
resistance to decompression bombs, or whole-program concurrency guarantees.

**Next:** Open the
[scoped proof assumptions](../docs/verification-scoped-theorem.md#required-memory-conditions)
before expanding the claim.
