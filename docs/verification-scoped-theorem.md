# Zlib proofs: results, conditions, and limits

## What this document covers

Verus proves results for two specific uses of the zlib decoder.
A decoder reads encoded data and produces the original bytes.
Both proofs use functions from the library, not a separate decoder.

A proof program calls library functions under specified conditions.
This document describes two proof programs and one separate retry step.
It does not state that the entire library or its public C interface is correct.

The proofs depend on memory conditions and trusted models.
A model describes the behavior that the proof assumes.
Independent approval of these models and their trusted operations remains pending.

This document describes the smaller result selected in [the verification plan](verification-plan.md).
It does not report new proofs or tests.

## Source and target

The source starts at commit
`931b9c0ffd88b742a54b71335ca6c674f5e786c9`.
It adds one attribute, `#[verifier::spinoff_prover]`, to `control_prefix_header`.
This attribute changes only how the proof tool processes that function.

A solver is a program that answers mathematical queries.
The attribute gives this function a separate solver context.
It does not change the function body, required conditions, or result.

The first full x86 attempt proved 2873 proof obligations.
A proof obligation is a statement that Verus must prove.
One obligation exceeded the solver budget, `rlimit40`.
The evidence retains that failed attempt.
The accepted results do not count it as a success.

The two proof programs apply only to `i686-pc-windows-msvc`.
The x64 results cover only the proofs enabled for x64.
They do not prove these two x86-only programs.
Tests of compiled code on both targets give additional evidence.
They do not replace the missing x64 proofs.

## T1: read one zlib member with an uncompressed block

A zlib member is one zlib data unit.
A stored block contains bytes without compression.
A final block ends the DEFLATE data in that member.
This proof covers one member with one final stored block.

The proof entry point is `allocated_zlib_headers` in
`verus\experiments\stored_allocator_cases.rs`.
A contract states required conditions and permitted results.
The entry contract gives the exact mathematical statement.

### Input and call sequence

The payload is the data that the decoder must produce.
The trailer is the checksum field after the block.
A checksum is a number calculated from data.
The suffix is the data after the zlib member.

The proof covers every combination of these values, subject to the required memory conditions:

- A payload `P`, with length `n` from 0 to 65535 bytes.
- A 32-bit trailer `C`, including values that do not match the payload checksum.
- A suffix `T`, with arbitrary contents.
- A finite slice `H` of input amounts for the header calls.

A slice describes a sequence of elements.
Each amount in `H` specifies input to offer to a header call.
The input has this form:

```text
78 01 | one final RFC1951 stored block encoding P | big-endian C | T
```

The block has valid `LEN/NLEN` fields.
These fields describe the payload length and its bitwise complement.
The exact byte format comes from `zlib_stored_wire`, `frame_bytes`, and `stored_block_specs::body`.
The proof does not cover arbitrary compressed blocks or malformed block contents.

The proof program limits each header input amount at byte offsets 2 and 7.
These offsets mark the ends of the zlib header and the stored-block header.
It reads the entries in `H` from the last index to the first.
It then supplies up to two additional header calls with sufficient input.

Buffer capacity is its maximum size in bytes.
The output uses one buffer with capacity of at least `n` bytes.
A final call supplies sufficient input for the payload and trailer.
This final call ignores the one-element payload-offer array.
That array does not cause an additional call with zero input.

These are specific rules for the call sequence.
The proof does not cover arbitrary calls that cross the header, payload, and trailer boundaries.
It does not cover every way that an application can supply input.

### Results

A memory permission records legal access to specified memory.
Pointer provenance identifies the allocation associated with a pointer.
Metadata means information about the result.

An allocation obtains a block of memory.
If allocation fails, the program returns `MemError` without metadata.
The program returns the original input and output permissions unchanged.

State is the structure that stores decoder status.
The State slot is the memory that contains that structure.
Window is the decoder buffer for previously produced bytes.
Release authority is permission to return a specific allocation.

If allocation succeeds, the program gives these results:

| Item | Result |
|---|---|
| Return value | If `C == Adler32(P)`, the result is `StreamEnd`. Otherwise, the result is `DataError`. |
| Output | The first `n` bytes contain `P`. The other cells keep their original contents and initialization state. |
| Input | The contents and permission for the entire input remain unchanged. |
| Counters and checksum | `total_in = 11 + n`, `total_out = n`, and `adler = Adler32(P)`. |
| Input position | `next_in.addr = input.addr + 11 + n` and `avail_in = len(T)`. |
| Output position | `next_out.addr = output.addr + n` and `avail_out = capacity - n`. |
| Output pointer | The returned output pointer keeps its provenance. |
| `data_type` | The value is 64 for `StreamEnd`. The value is 96 for a checksum `DataError`. |
| Memory release | The program recovers the State slot and Window. It joins the memory parts and calls the release function with matching authority. |

The counters have exact values within the stated length limit.
This is not a proof for streams of arbitrary length with counter wraparound.
For a checksum error, the program gives no guarantee about the public error-message pointer.

## T2: reject an invalid header and optionally retry once

The proof entry point is `allocated_rejected_zlib_header` in `verus\experiments\stored_allocator_cases.rs`.
The proof covers every two-byte header `(cmf, flg)` that satisfies this condition:
`zlib_header_specs::decode(cmf | (flg << 8), 15, true) == Err(error)`.
The input suffix can have arbitrary contents.
The output capacity can be zero.

The program constructs and resets a State in actual memory.
Its configuration uses window value 15 and permits only the zlib wrapper.
The Boolean value `retry` selects whether the program makes one additional call after rejection.

If allocation fails, the result is `MemError`.
The program returns no metadata or error string.
The original input and output permissions remain unchanged, as in T1.

If allocation succeeds, the result is `DataError`.
The program consumes exactly two input bytes and produces no output.
The input and all output cells keep their original contents and initialization state.

| Item | Result after allocation succeeds |
|---|---|
| Counters and checksum | `total_in = 2`, `total_out = 0`, and `adler = 1`. |
| Available space | `avail_in = len - 2` and `avail_out = capacity`. |
| Pointers | The output pointer is unchanged. The input pointer advances by two bytes and keeps its provenance. |
| `data_type` | `data_type = 16 - zlib_header_specs::consumed(word, true)`. The value is 12 or 16, according to the rejection point. |
| No retry | With `retry = false`, the returned Rust error option is `Some(error)`. |
| One retry | With `retry = true`, the returned Rust error option is `Some("repeated call with bad state\0")`. |

The retry replaces the original error message.
It offers the same remaining input and output, with their original permissions.
It uses `Finish` and makes no additional progress.
Both choices recover the memory and call the release function under its contract.

The header model distinguishes three rejection causes:

- An invalid `FCHECK` value for the header checksum.
- An unsupported compression method.
- An invalid window size.

Thus, this proof covers the stated header-rejection rules and the resulting decoder behavior.
It does not cover malformed data after a valid header.
It does not cover every decoder configuration.

## T3: the separate retry step

The function `retry_bad_zlib_stream` proves one retry step separately.
Its file is `verus\experiments\stored_decoder_state_cases.rs`.
T2 uses this step once.
There is no proof for an unlimited retry loop.

A typed stream represents decoder state and buffer permissions.
A Writer records output storage and the filled length.
The retry step accepts arbitrary readable replacement input, a valid empty Writer, and an `InflateFlush` value.

The step requires these conditions:

- The decoder mode is `Mode::Bad`.
- The wrapper value is `wrap5`.
- The gzip flags are zero or negative.
- The reader cache is clean and valid, with fewer than 64 buffered bits.
- The Window is valid and initialized.
- The counters and checksum fields are consistent.

A memory frame records the resources an operation preserves.
The step returns `DataError` and the repeated-call message.
It consumes no input bytes and writes no output bytes.
It preserves the counters, checksum, buffered word, and buffered bit count.
It also preserves the memory frames.

The step returns the previous Writer.
The new output storage remains unchanged.
If the last-block flag is set, `data_type` is the buffered bit count with a bitwise OR of 64.
Otherwise, `data_type` is the buffered bit count.

## Required memory conditions

The proofs require valid permissions for the exact input and output ranges.
An address alone gives no permission to read or write memory.
The proofs do not establish these permissions for arbitrary callers of the public C interface.

A linear permission prevents incompatible duplicate access rights.
A loan gives temporary access without transferring ownership.
The lender is the owner that supplies that access.
The proof must return access to the lender correctly.

| Area | Required condition |
|---|---|
| Input pointer | The pointer is nonnull. The length is at most `u32::MAX`. |
| Input permission | An initialized `PointsToSlice<u8>` matches the exact range and provenance. The bytes match the specified input format. |
| Output pointer | The pointer is nonnull, including at capacity zero. The owned range and its length match exactly. |
| Output capacity | The capacity is at most `u32::MAX`. T1 also requires capacity of at least `n`. |
| Output initialization | The output does not require prior initialization or zero values. An empty Writer has zero filled length, not zero-filled memory. |
| Range limits | Each original input and output range fits `isize::MAX`. Each end address fits `usize`. |
| Access rules | Valid linear permissions and shared or mutable loans control access. They also permit recovery of the original owners. |
| Concurrent access | External changes to memory must not violate the loans. |

An arena is the allocation for State and Window.
The proof divides this arena into memory ranges.
Alignment restricts the addresses at which data can start.
The layout and header sequence require these limits:

| Area | Required condition |
|---|---|
| State position | `state_pos = 0`. State fits before `window_pos`. |
| Window alignment | `window_pos % 64 = 0`. |
| Arena size | `63 + window_pos + 32832 <= total_size <= isize::MAX`. |
| State alignment | The alignment of State divides 64. |
| Header sequence | `H.len() <= usize::MAX - 2`. The calls obey the finite sequence and additional-call rules in T1. |

These header rules do not cover arbitrary input schedules.
They do not prove that every caller eventually supplies enough input.
They cover only the sequence that the proof program constructs.

## Allocation and release conditions

The caller supplies generic `FnOnce` functions for allocation and release.
These functions must satisfy `allocation_contract` and `release_contract`.
Their definitions are in `verus\experiments\external-allocator\contracts.rs`.

An extent is a memory range size.
The allocation contract requires the exact raw byte range.
It also requires matching provenance, a valid extent, and release authority.
The proof retains the allocator identity and its context identity.
It retains the original base address, extent, and authority.

The completed State contains the allocation fields.
The program uses these fields to recover and join the arena.
It passes the entire valid block and matching authority to the specified release function.

A callback is a function that another component supplies.
This result does not prove that the operating system reclaims memory.
The release contract has no such result condition.
It does not prove a connection to an actual foreign callback.
It also does not prove that a foreign callback terminates.

The allocation wrappers are ordinary generic functions with proofs.
The caller must establish their required conditions for a real allocator.
Neither a raw pointer nor `stream_alloc` establishes those conditions.

The paths retain the supplied CRC fold value and stream allocator.
A CRC fold value is state for a checksum calculation.
SIMD instructions process multiple data items at once.
This does not prove CRC or SIMD execution.
The paths do not call the actual C allocation callbacks.

The proof programs also use auxiliary Rust `Vec` allocations.
Those allocations depend on the standard-library model in Verus.
The explicit arena `MemError` branch does not cover their out-of-memory or abort behavior.

## Trusted tools and models

The result depends on Verus, its lifetime and prophecy models, and trusted `vstd` contracts.
A lifetime limits how long a reference remains valid.
A prophecy model represents later values in an earlier proof.
The result also depends on Z3, Rust proof erasure, code generation, target layout, and the native environment.
Proof erasure removes proof-only code before normal execution.

The local Verus candidate is not the unchanged upstream version.
It starts at revision `bb65579233a294e19c1fea003f22c324bc8f498a` and includes local changes.
The result records identify selected source files and executable and library hashes.
A hash is a value used to identify file contents.

These candidate operations and models require independent review for correctness:

- `PointsToSlice`, `from_raw`, `into_raw`, and `leak_contents`.
- `slice_ref`, `slice_mut`, and their uninitialized variants.
- The trusted `copy_nonoverlapping_bytes` wrapper.
- Raw and typed pointer operations and pointer arithmetic.
- The prophecy model for return of access to lenders.
- The standard-library specifications.

An intrinsic is an operation that the compiler supplies.
The byte-copy wrapper states the effect of an intrinsic.
It does not prove that the intrinsic implements that effect.

The `--no-cheating` flag rejects local proof shortcuts.
It does not prove that the trusted models are correct.
This retry result adds no primitive, axiom, or increased solver budget.
An axiom is a statement that a proof assumes.
The candidate history is in [verus-upstream-fixes.md](verus-upstream-fixes.md).

## Source guide for reviewers

Read the sources in the order in this table.
If this document differs from a contract, use the contract.
The contracts give the exact proof statements.

| Source | Purpose |
|---|---|
| `specs\stored_block.rs`, `specs\zlib_header.rs`, `specs\adler32.rs` | Define the byte format, header, and checksum models. |
| `verus\experiments\stored_allocator_cases.rs` | Define T1 and T2, allocation outcomes, and the release call. |
| `verus\experiments\stored_state_slot_cases.rs` | Cover State slot access, reset, execution, and recovery of the original memory owners. |
| `verus\experiments\stored_decoder_state_cases.rs` | Cover header calls, payload and trailer processing, rejection, and T3. |
| `zlib-rs\src\inflate\supplied_io.rs`, `zlib-rs\src\inflate\stream.rs` | Supply the production functions for input, output, counters, and memory access. |
| `zlib-rs\src\inflate\allocation_partition.rs` | Divide the arena and recover the entire allocation. |
| `verus\experiments\external-allocator\contracts.rs` | Define exact allocation and release conditions. |
| `zlib-rs\src\inflate.rs` | Contains the public decoder control flow and regression tests. The proof does not cover this entire entry point. |

The proof programs combine production functions in an experimental proof root.
A proof root selects the code for a verification.
These programs do not establish that every public `inflate` path does the same operations.

The file `verus\c_api.rs` supplies types for the proof root.
It does not prove correct access to, or conversion of, the actual C `z_stream`.
An attempt to expose the actual structure to Verus fails on its function-pointer fields.
That attempt uses annotations only and does not call those pointers.

## Recorded results

The accepted result covers the selected changes and related tests.
It does not cover every historical control or every native test.
The repository record is `verus\experiments\scoped-zlib-review\qualification.json`.

The SHA256 hash of that record is
`B9F336FFA757B8CE224480F113BC16E283B85B32F29C86CFECD42D597993B4CE`.
All four proof-root records use the same inventory of 511 inputs.
Its hash is
`D8A2FCE1BD55148B713316E63CD2283666A3C8F215A6BA4B8BA666A1764670FB`.

An exact replay uses the recorded source and tool versions.
A control is a deliberate variant of a proof.
An equivalent control must succeed.
An incorrect control must fail on the intended proof obligation.

| Evidence | Recorded result |
|---|---|
| Full x64 proof root and exact replay | Each reports 2690 proved obligations, zero errors, and runtime exit code 0. |
| Full x86 proof root and exact replay | Each reports 2874 proved obligations, zero errors, and runtime exit code 0. |
| Controls | There are 4 x64 controls and 28 x86 controls. All 16 equivalent variants succeed. |
| Incorrect controls | All 16 variants fail on exactly one intended obligation each. |
| Input comparison | The audit covers 511 fixed inputs and 16352 hashes of control inputs. |
| Version comparison | The audit covers source, tool, and runner versions. It also covers the exact four-input change from the preceding result. |
| Native tests | Each x64/x86 and debug/release combination passes 13 related zlib tests. Format and Clippy also pass. |
| Solver budget | All proofs use `rlimit40`. This result adds no trusted axiom and does not weaken contracts. |

The controls cover these behaviors:

- Reader fill and need operations.
- Rejection mode, message, and output.
- State slot and message recovery.
- Allocation errors and release.
- Retry message, status, and execution.
- Retained allocation and result behavior for a valid member.

A syntax error does not count as the required rejection.
Neither does an unsupported feature or a solver resource limit.
The counts report proof obligations, not percentages of library coverage.

### Evidence locations

The original report records evidence under this session directory:
`C:\Users\antonyarkov\.copilot\session-state\775d9d50-194e-47f8-aeb5-15976965db1c`.
The paths in this table are relative to that directory.

| Path | Contents |
|---|---|
| `files\zlib-error-retry-qualification-v2` | The accepted evidence. |
| `files\scoped-zlib-review-931b9c0.zip` | The portable review archive. |
| `files\scoped-zlib-review-931b9c0.zip.sha256` | The hash for the archive. |
| `files\scoped-zlib-review-931b9c0` | The extracted archive. |
| `files\zlib-error-retry-qualification\full-x86` | The first attempt, with 2873 proved obligations and one solver-budget error. |

After the attribute change, `control_prefix_header` passes a separate `cargo verus focus` check.
That check reports one proved obligation and zero errors.
It does not replace the full results.

## Produce new evidence

For current proof checks, use the
[Cargo verification commands](../verus/README.md#run-the-current-proof-scope)
from the repository root. Run both Windows targets. PowerShell scripts are
not required for these checks.

The procedure below describes the **recorded review snapshot**, not acceptance
of an arbitrary current checkout. Its auditor requires an exact source
inventory and predecessor record. The Cargo workspace refactor changes that
inventory. Do not report the old audit as approval of the new layout.

The runners are in `verus\experiments\scoped-zlib-review`.
The commands use the source and build of the recorded Verus candidate.
They also require the preceding result in `$prior`.
The values in the example are local paths for a review environment.

Before you start, install these tools:

- PowerShell 7.
- Rust 1.100.0 and 1.99.1.
- Both Windows MSVC Rust targets and their native build tools.

Before you start the commands, make sure that the candidate, build, solver, and preceding evidence match the recorded versions.
Use new directories for evidence.
Do not edit source files during this process.
Keep failed attempts in their directories.
For another attempt, use new destinations.

From the repository root, start the commands in this PowerShell block.
The block contains the original commands without changes.
The commands produce proofs, controls, native results, and an audit.

```powershell
$candidate = 'C:\review\verus-candidate'
$build = 'C:\review\verus-build\target-verus'
$solver = 'C:\review\z3.exe'
$evidence = 'C:\review\scoped-zlib-evidence'
$prior = 'C:\review\header-rejection-predecessor'
$nativeTarget = 'C:\review\native-target'
$runner = '.\verus\experiments\scoped-zlib-review'
foreach ($width in 'x64', 'x86') {
    $target = if ($width -eq 'x86') {
        'i686-pc-windows-msvc'
    } else { 'x86_64-pc-windows-msvc' }
    $args = @{
        VerusRoot = $candidate; BuildDirectory = $build; Solver = $solver
        Target = $target; Rlimit = 40; StoredDecoderRecycling = $true
    }
    & .\verus\experiments\verify-slice-writer.ps1 @args `
        -EvidenceDirectory "$evidence\full-$width"
    & .\verus\experiments\verify-slice-writer.ps1 @args `
        -EvidenceDirectory "$evidence\pin-$width" `
        -CandidatePin "$evidence\full-$width\results.json"
    & "$runner\check-controls.ps1" -Solver $solver `
        -AcceptanceDirectory "$evidence\full-$width" `
        -EvidenceDirectory "$evidence\controls-$width"
}
& "$runner\check-native.ps1" -EvidenceDirectory $evidence `
    -TargetDirectory $nativeTarget
& "$runner\audit.ps1" -EvidenceDirectory $evidence `
    -PriorEvidenceDirectory $prior -VerusRoot $candidate -Solver $solver
```

The auditor compares the preceding record and inventory with their recorded versions.
It examines the exact four-input change, current sources, proof-root and replay hashes, paired controls, and native records.
One of those four inputs contains the attribute for a separate solver context.

These commands produce new evidence.
The logs differ because absolute paths and durations differ.
If a new candidate build has different executable hashes, it gives new tool evidence, not an exact replay of the original binaries.

The selected candidate source hashes do not describe the entire modified verifier build.
They are not sufficient to establish that another build will produce identical binaries.
The result does not include that guarantee.

## Use the portable review archive

The `package.ps1` script copies a specified list of files into a new directory and ZIP archive.
The package contains these files:

- Four fixed proof roots.
- Selected control source copies and logs.
- Native logs.
- The preceding result record and inventory.
- Diagnostics from the failed first attempt.
- Public review documents and runners.
- Selected candidate source copies and tools with recorded hashes.

The package excludes native build caches and private reports of findings and results.
It also excludes unrelated staged files and the historical evidence tree.
The script compares every archive file with `manifest.json`.
It writes a separate SHA256 file for the archive.

The archive is a local package for review.
It is not an uploaded artifact or an independently signed record.
Result files retain their original machine paths.
The preceding evidence identifies earlier results on which this result depends.
It does not copy or redo every earlier experiment.

You can use the packaged binary without reconstructing the modified Verus source.
First, obtain the archive.
Then extract the archive to a local directory.
Install the required Rust and MSVC environment described in "Produce new evidence".
Before you start supplied executables, make sure that their hashes match the recorded values.

The next block operates on one fixed proof root from the archive.
The default `$width` is `x86`, which contains T1 and T2.
The original commands remain unchanged.

```powershell
$bundle = 'C:\review\scoped-zlib-review'
$width = 'x86' # or x64; x86 contains the composed theorem
$env:VERUS_ROOT = "$bundle\tools\$width"
$env:VERUS_Z3_PATH = "$bundle\tools\z3.exe"
$env:RUSTUP_TOOLCHAIN = '1.100.0-x86_64-pc-windows-msvc'
Remove-Item Env:\VARGO_TARGET_DIR -ErrorAction SilentlyContinue
$record = Get-Content "$bundle\evidence\full-$width\results.json" -Raw |
    ConvertFrom-Json -AsHashtable
$arguments = @($record.arguments)
$arguments[0] = "$bundle\evidence\full-$width\source\verus\lib.rs"
$arguments[[Array]::IndexOf($arguments, '-o') + 1] = "C:\review\replay-$width.exe"
& "$bundle\tools\$width\verus.exe" @arguments
if ($LASTEXITCODE -ne 0) { throw 'Verification failed' }
& "C:\review\replay-$width.exe"
if ($LASTEXITCODE -ne 0) { throw 'Runtime fixture failed' }
```

This replay covers one fixed proof root.
It does not replace the controls for both targets.
It does not replace the native tests or the audit in "Produce new evidence".

## Independent review and remaining work

The independent review must cover the proof assumptions as well as successful tool results.
If no real input satisfies its conditions, a contract can give no useful result.
The review must establish that the models and contracts describe the intended decoder behavior.

Use these review steps:

1. Make sure that the models agree with RFC1950, RFC1951, and Adler32.
2. Make sure that real inputs can satisfy the contracts.
3. Examine the ownership, provenance, and loan rules for the exact memory ranges.
4. Examine the allocator conditions and trusted candidate changes.
5. Make sure that the proof programs use the production functions as claimed.
6. Reproduce the proof roots and paired controls.
7. Make sure that the native commands do the intended tests, not empty test sets.

An acceptance statement can use this wording:

> Verus proves the stated results for two specific zlib decoder programs under the listed model and memory conditions.
> This does not prove that the entire zlib-rs library is correct.

The following work remains outside this result:

- Correct access, clearing, and layout conversion for the public C stream structure.
- Publication of the raw `msg` pointer.
- Connections to actual foreign allocation and release callbacks.
- Arbitrary malformed blocks and calls that cross processing boundaries.
- General streams with compressed blocks.
- Gzip and dictionaries.
- Remaining encoder profiles.
- Instruction-set backends and other targets.
- Concurrency and full API compatibility.

The result does not include another execution of all historical controls.
It also does not include the full matrix of native tests.
These omissions remain separate work.

## Writing method

This rewrite uses the strict guidance from
[SimpleEnglish](https://github.com/AminBlg/SimpleEnglish/blob/300432a9e4c473229a7049ab61b8ca2522d9214c/skills/simple-english/SKILL.md).
The guidance targets ASD-STE100 Issue 9.
The prose uses short sentences, consistent terms, and explanations of technical names.

The guidance summarizes, but does not replace, the official dictionary.
Full compliance requires a review against that dictionary and the writing rules.
No automated tool guarantees ASD-STE100 compliance.
The official standard is available from [ASD-STEMG](https://www.asd-ste100.org/).
