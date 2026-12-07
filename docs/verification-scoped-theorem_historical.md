# Scoped zlib theorem: independent-review entry point

## Claim and status

This deliverable is a **conditional, same-source verification of two bounded
zlib decoder clients**, not verification of the whole library or the public C
API. It consolidates the shorter milestone selected in
`verification-plan.md`. Independent approval of the models and trusted
primitives has not occurred.

The source baseline is commit
`931b9c0ffd88b742a54b71335ca6c674f5e786c9`, plus one proof-only change:
`#[verifier::spinoff_prover]` on `control_prefix_header`. This isolates solver
context; its body, premises and conclusion are unchanged. The initial
unrestricted x86 run verified 2873 obligations but exceeded rlimit40 on that
lemma. Its failure is retained, not counted as successful qualification.

The composed clients below are gated to **`i686-pc-windows-msvc`**. An x64
root checks the enabled x64 proof set; it does not prove these x86-only
compositions. Native checks on both widths are supporting evidence, not a
substitute for the missing x64 composition.

## T1: one final stored zlib member

Entry point: `allocated_zlib_headers` in
`verus\experiments\stored_allocator_cases.rs`.

For every payload `P` of length `n` in **0..65535**, every 32-bit trailer `C`,
arbitrary suffix `T`, finite header-offer slice `H`, and resources satisfying
the premises below, the client processes:

```text
78 01 | one final RFC1951 stored block encoding P | big-endian C | T
```

The block has valid LEN/NLEN and the wire representation specified by
`zlib_stored_wire`, `frame_bytes` and `stored_block_specs::body`. This is not a
quantification over arbitrary compressed or malformed block bodies.

The implementation clips header offers at offsets 2 and 7 (the zlib and
stored-header boundaries), consumes the offer slice in reverse index order,
and supplies up to two sufficient header fallbacks. It then uses a single
output buffer with capacity at least `n` and a sufficient payload/trailer
fallback. The one-element payload-offer array is ignored by that final
fallback; it does not introduce another zero-input call. The theorem is not
about arbitrary caller schedules crossing those phase boundaries.

On allocation failure, it returns `MemError`, no metadata, and the original
input/output capabilities unchanged. On allocation success:

| Observable | Guarantee |
|---|---|
| Return | `StreamEnd` iff `C == Adler32(P)`; otherwise `DataError` |
| Output | First `n` bytes initialized and equal to `P`; remaining cells retain their original contents/initialization state |
| Input | Entire input capability and contents unchanged |
| Accounting | `total_in = 11 + n`, `total_out = n`, `adler = Adler32(P)` |
| Remaining I/O | `next_in.addr = input.addr + 11 + n`, `avail_in = len(T)`; `next_out.addr = output.addr + n`, `avail_out = capacity - n` |
| Output provenance | Preserved by the returned output pointer |
| `data_type` | 64 on `StreamEnd`, 96 on checksum `DataError` |
| Resource lifecycle | Physical State slot and Window recovered, arena reassembled, complete block and matching authority passed to contracted release |

These are exact bounded counters, not an arbitrary-length modular streaming
theorem. The client does not export a public error-message pointer guarantee
for checksum failure.

## T2: rejected two-byte header, optionally followed by one retry

Entry point: `allocated_rejected_zlib_header` in the same file.

For every pair `(cmf, flg)` such that
`zlib_header_specs::decode(cmf | (flg << 8), 15, true) == Err(error)`,
every input suffix, output capacity including zero, and Boolean `retry`,
the client constructs/resets a physical State with window15/zlib-only
configuration and rejects the header.

Allocation failure has the same unchanged-I/O/`MemError` result as T1, with
no metadata or error string. After allocation success:

* The result is `DataError`, with exactly two bytes consumed and no output.
  Input and all output cells retain their original contents/initialization.
* `total_in = 2`, `total_out = 0`, `adler = 1`, `avail_in = len - 2`,
  `avail_out = capacity`; output pointer is unchanged. Input advances by two
  with its original provenance.
* `data_type = 16 - zlib_header_specs::consumed(word, true)`, i.e. 12 or 16
  according to the point of header rejection.
* With `retry = false`, the returned Rust error option is `Some(error)`.
  With `retry = true`, it is `Some("repeated call with bad state\0")`.
  The original error message is **replaced**, not retained.
* The optional retry offers the same canonical remaining input and output,
  uses `Finish`, and makes no additional progress. Resource recovery and
  contracted release follow both branches.

The model distinguishes bad FCHECK, unsupported compression method, and
invalid window size. This result is not a theorem about malformed data after
a valid header.

### T3: the reusable Bad-state step

`retry_bad_zlib_stream` in
`verus\experiments\stored_decoder_state_cases.rs` separately verifies one
typed-stream step with arbitrary readable replacement input, a valid empty
Writer, and an `InflateFlush` value. It requires `Mode::Bad`, wrap5,
nonpositive gzip flags, a clean valid reader cache with fewer than 64 bits,
valid initialized Window, and consistent counter/checksum fields.

It returns `DataError` and the repeated-call message, consumes/writes zero
bytes, preserves counters/checksum/buffered word/count and resource frames,
returns the prior Writer, and retains the new output unchanged. `data_type`
is the buffered count OR 64 when the last-block flag is set.
T2 instantiates this step once; no unbounded retry-loop theorem is claimed.

## Premises and trusted boundary

| Boundary | Required premise or limitation |
|---|---|
| Canonical input | Nonnull pointer, length at most `u32::MAX`, initialized `PointsToSlice<u8>` matching the exact range and provenance; bytes equal the stipulated wire |
| Canonical output | Nonnull pointer even at capacity zero, exact owned range/length, capacity at most `u32::MAX`; T1 additionally requires capacity at least `n` |
| Initialization | Output need not be preinitialized or zero-valued. An empty Writer means zero **filled length**, not zero-filled memory |
| Aliasing/lifetimes | Valid linear permissions and shared/mutable loans establish legal access and lender recovery. Canonical extents fit `isize::MAX` and their end addresses fit `usize`. An address alone grants no permission; external concurrent mutation cannot violate the loans |
| Layout | `state_pos = 0`; State fits before `window_pos`; `window_pos % 64 = 0`; `63 + window_pos + 32832 <= total_size <= isize::MAX`; State alignment divides 64 |
| Header schedule | `H.len() <= usize::MAX - 2`; the constructed finite schedule/fallback policy above, not arbitrary streaming fairness |
| Allocation | Supplied generic `FnOnce` callables satisfy `allocation_contract` and `release_contract`; the block has exact canonical raw bytes, matching provenance, valid extent and release authority |
| Release identity | Logical allocator/context identity plus original base, extent and authority are retained; completed State allocation fields drive arena reclamation |
| Release meaning | The complete valid block is passed to the matching callable. The contract has **no postcondition proving OS reclamation**, and does not prove a foreign callback binding or callback termination |
| Framed values | Supplied CRC fold and stream allocator are carried through the relevant paths. This does not prove CRC/SIMD execution or invoke the actual C allocation callbacks |
| Internal allocation | Auxiliary Rust `Vec` allocations in proof clients follow the verifier's standard-library model. Their OOM/abort behavior is not covered by the explicit arena `MemError` branch |
| Toolchain | Conditional on Verus, its lifetime/prophecy model and trusted `vstd` contracts, Z3, Rust erasure/code generation, target layout and the native environment |

The allocator contracts are ordinary checked generic wrappers in
`verus\experiments\external-allocator\contracts.rs`. Satisfying their
preconditions for a real allocator is an external obligation, not a fact
derived from a raw pointer or `stream_alloc`.

The local candidate Verus is **not stock upstream Verus**. Its base revision is
`bb65579233a294e19c1fea003f22c324bc8f498a`; its worktree is modified.
Root receipts pin the selected candidate sources and executable/library hashes.
Candidate `PointsToSlice`, `from_raw`, `into_raw`, `leak_contents`,
`slice_ref`/`slice_mut` and uninitialized variants, the trusted
`copy_nonoverlapping_bytes` wrapper, raw/typed pointer operations,
prophetic lender resolution, pointer arithmetic and standard-library
specifications require independent soundness review. The byte-copy wrapper
specifies the intrinsic's effect; it does not verify the intrinsic.
`--no-cheating` rejects
local proof shortcuts; it does not prove those trusted foundations sound.
No new primitive, axiom, or increased solver budget was introduced for this
retry qualification. See `verus-upstream-fixes.md` for the candidate history.

## Proof map

Read these in order; contracts are the authoritative statement if this prose
and code disagree.

| Source | Role |
|---|---|
| `specs\stored_block.rs`, `specs\zlib_header.rs`, `specs\adler32.rs` | Wire/header/checksum models |
| `verus\experiments\stored_allocator_cases.rs` | T1/T2 entry contracts, allocation branches and release call |
| `verus\experiments\stored_state_slot_cases.rs` | Actual slot write/borrow/read, reset, execution and canonical owner recovery |
| `verus\experiments\stored_decoder_state_cases.rs` | Header scheduling, payload/trailer joins, rejection and T3 |
| `zlib-rs\src\inflate\supplied_io.rs`, `zlib-rs\src\inflate\stream.rs` | Same-source I/O, accounting and resource helpers |
| `zlib-rs\src\inflate\allocation_partition.rs` | Partition and complete arena recovery |
| `verus\experiments\external-allocator\contracts.rs` | Exact allocation/release obligations |
| `zlib-rs\src\inflate.rs` | Native dispatcher and regression tests; not a wholly verified public entry point |

The clients compose verified native helpers in an experimental proof root.
They do not prove that every public `inflate` dispatch path is equivalent to
that client. In particular, `verus\c_api.rs` is a proof-root type facade, not
proof that the actual C `z_stream` has been acquired/reinterpreted correctly.
Annotation-only structural verification of the actual header currently fails
on its function-pointer fields.

## Qualification and reproduction

The focused-delta qualification is accepted. Repository receipt:
`verus\experiments\scoped-zlib-review\qualification.json`, SHA256
`B9F336FFA757B8CE224480F113BC16E283B85B32F29C86CFECD42D597993B4CE`.
The 511-input inventory hash shared by all four roots is
`D8A2FCE1BD55148B713316E63CD2283666A3C8F215A6BA4B8BA666A1764670FB`.

| Evidence | Accepted result |
|---|---|
| Unrestricted x64 root and exact replay | 2690 verified, 0 errors each, runtime exit0 |
| Unrestricted x86 root and exact replay | 2874 verified, 0 errors each, runtime exit0 |
| Semantic controls | 4 x64 + 28 x86; 16 equivalents pass, 16 mutations each fail exactly one intended obligation |
| Reconciliation | 511 frozen inputs; 16352 control-input hashes; source/tool/runner pins and exact four-input predecessor delta checked |
| Native support | 13 related zlib tests in each of x64/x86 debug/release; format and Clippy pass |
| Budget | rlimit40 throughout; no new trusted axiom or contract weakening |

Controls exercise reader fill/need, rejection mode/message/output, physical
slot/message recovery, allocation failure/release, retry message/status/
execution, and retained valid-member allocation/result behavior. Syntax,
unsupported-feature and resource-limit errors do not count as semantic
rejections. Verification counts are obligations, not coverage percentages.

Full evidence is under the session's
`files\zlib-error-retry-qualification-v2`. The portable handoff is
`files\scoped-zlib-review-931b9c0.zip`, with adjacent `.zip.sha256`.
These names refer to
`C:\Users\antonyarkov\.copilot\session-state\775d9d50-194e-47f8-aeb5-15976965db1c`.
The unpacked `files\scoped-zlib-review-931b9c0` directory is also retained.
The preserved first attempt is
`files\zlib-error-retry-qualification\full-x86`: 2873 verified, one rlimit
failure. `control_prefix_header` subsequently passes a focused
`cargo verus focus` check (1 verified, 0 errors).

Repository runners are in `verus\experiments\scoped-zlib-review`.
From the repository root, with the pinned candidate source/build available,
PowerShell 7, Rust 1.100.0 and 1.99.1, both Windows MSVC Rust targets and their
native build tools, use fresh evidence directories:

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

The auditor pins the predecessor receipt and inventory, verifies the exact
four-input delta, live sources, root/replay hashes, paired controls and native
records. The additional context-isolation attribute is in one of those four
inputs. Do not edit source while qualification runs. Preserve failed
directories and use fresh destinations for retries.

These commands produce new evidence, not byte-identical logs: absolute paths
and timings differ. A candidate rebuilt with different executable hashes is
new toolchain evidence, not the original exact binary replay. The recorded
selected candidate source hashes alone are not a complete reproducible-build
attestation of the modified verifier.

### Portable evidence bundle

`package.ps1` copies an explicit allowlist into a new directory and ZIP:
four frozen roots, all selected control snapshots/logs, native logs, the
predecessor receipt/inventory, failed-first-attempt diagnostics, public review
documents, runners, selected candidate source snapshots and hash-pinned tools.
It excludes native build caches, private finding/results reports, unrelated
staged files and the historical evidence tree. It verifies every archived
payload against `manifest.json` and writes an archive SHA256 sidecar.

The bundle is a local review handoff, not an uploaded artifact or an
independently signed attestation. Recorded result files retain original
machine paths. The predecessor material pins inherited authority; it is not
a copy or rerun of every older experiment.

After obtaining/extracting the bundle and installing the required Rust/MSVC
environment, a reviewer can run the exact pinned binary on a bundled frozen
root without reconstructing the modified Verus source checkout:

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

Inspect hashes before running supplied executables. This direct replay checks
one frozen root; it does not replace the two-width control/native audit above.

## Independent-review decision

Reviewers should independently check model agreement with RFC1950/RFC1951 and
Adler32, contract nonvacuity, canonical ownership/provenance and loan rules,
the allocator obligations, trusted candidate changes, and correspondence of
the proof clients to the native helpers. Reproduce the roots and paired
semantic controls, and confirm the native selection is nonempty.

Acceptance should say **"conditional scoped zlib clients verified under the
listed models and resource premises"**, not "zlib-rs is fully verified".
Remaining whole-library work is deliberately deferred: public C-header
acquisition/clearing and layout conversion, raw `msg` publication, actual
foreign callback binding, arbitrary malformed blocks and cross-phase
schedules, general compressed-block streams, gzip/dictionaries, remaining
encoder profiles, ISA backends, other targets, concurrency and full API
compatibility. The cumulative historical control sweep and full native
matrix are not part of this focused qualification.
