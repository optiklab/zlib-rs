# Verification plan: start with independent review

**Next action (about 2 minutes):** Open the
[assumptions in the Simple English proof report](verification-scoped-theorem.md#required-memory-conditions).
Read what the proofs require before planning more implementation work.

**Current position:** The agreed smaller proof result is ready for independent
review. Independent approval is still pending. The whole library is not verified.

This is a shorter reading path through [the original plan](verification-plan-and-history.md).
It reports the same project state, not new verification results. The original
keeps the detailed experiment history and evidence references.

## 1. What is done

The current result covers two specific decoder programs that call production
functions. A separate proof also covers one retry step.

| Result | What it establishes |
|---|---|
| One zlib member | A final uncompressed block with 0..65535 payload bytes produces the exact payload. The supplied Adler32 trailer determines success or checksum error. |
| Invalid zlib header | With window value 15 and zlib-only configuration, the decoder rejects the modeled invalid two-byte headers. It consumes two bytes and produces no output. |
| One retry after rejection | The retry returns `DataError`, replaces the error message, and makes no additional progress. |
| Memory recovery | The programs construct/reset State in physical memory, recover the original buffer permissions, and return the entire arena to a contracted release function. |

An **arena** is the memory block for State and Window. A **contract** states
what a function requires and what it guarantees.

### The limits matter

1. **The composed proofs are x86-only.** x64 proof results and native tests do
   not establish the same compositions on x64.
2. **The calls follow specific rules.** The stored-member proof uses bounded
   header phases and sufficient input fallbacks. One output buffer must hold
   the entire payload.
3. **Memory permissions and allocator behavior are conditions.** These proofs
   do not establish those conditions for arbitrary public C API callers.
4. **The Verus candidate has local changes.** Its trusted memory models still
   need independent review.
5. **Release does not mean proven OS reclamation.** Passing the allocation to
   the contracted release function does not prove actual foreign callback behavior.

For exact inputs, results, and assumptions, use the
[Simple English proof report](verification-scoped-theorem.md).
Do not describe this result as "zlib-rs is fully verified."

### Evidence for this result

| Check | Recorded result |
|---|---|
| x64 root and exact replay | 2690 verified, 0 errors in each. |
| x86 root and exact replay | 2874 verified, 0 errors in each. |
| Controls | 4 x64 + 28 x86. All 16 equivalent variants pass. All 16 incorrect variants fail on the intended obligation. |
| Source reconciliation | 511 inputs and 16352 control-input hashes, with source/tool identities and predecessor changes checked. |
| Native and quality checks | 13 related zlib tests in each x64/x86 debug/release combination. Format and Clippy pass. |

The receipt is
`verus\experiments\scoped-zlib-review\qualification.json`.
The source is checkpoint `931b9c0` plus one proof-only attribute on
`control_prefix_header`. The attribute isolates the solver context without
changing the contract or its `rlimit40` budget.

The first x86 attempt had 2873 verified obligations and one solver-budget error.
That attempt is not a successful result.

**Do not turn these numbers into a coverage percentage.** Counts describe
proof obligations, not the fraction of the library verified. This qualification
also does not rerun every historical control or the full native test matrix.

## 2. What to do next

**Finish the independent review before expanding the agreed scope.**
The original plan names this as the next gate, not another automatic proof campaign.

1. **Prepare the review packet.** Use the scoped proof report, qualification
   receipt, portable evidence package, and
   [candidate Verus changes](verus-upstream-fixes.md).
2. **Request review of the assumptions.** Reviewers must examine the RFC models,
   memory permissions, allocator contracts, and trusted Verus changes.
3. **Reproduce the recorded checks.** Use the
   [reproduction instructions](verification-scoped-theorem.md#produce-new-evidence).
   Equivalent controls must pass. Incorrect controls must fail for the intended reason.
4. **Record the review decision.** State the accepted scope, required conditions,
   and unresolved objections. Another successful solver run is not independent approval.

**This step is done when:** independent reviewers record their decision on the
scoped claim and its trusted assumptions. Preparation of the packet alone does
not meet that condition.

There is no supported estimate for the duration of independent review or the
remaining whole-library work. The reading estimate at the top is not a project estimate.

## 3. What remains outside the result

These are separate work packages. They are not prerequisites for *submitting*
the smaller result for review.

| Work family | Remaining connection |
|---|---|
| Public memory ownership | Establish C buffer permissions, stream-header access/clearing, actual callbacks, and raw error-message publication. |
| General decoding | Connect public entry/return to all decoder modes, arbitrary chunk boundaries, errors, and repeated calls. |
| Other formats and checksums | Extend wrappers, dictionaries, gzip, physical CRC input correspondence, and remaining checksum dispatch paths. |
| General encoding | Connect refill/flush loops, broader configurations, public scheduling, and remaining encoder profiles. |
| Platforms and assurance | Cover remaining targets/backends, unsafe/FFI boundaries, API compatibility, and independent whole-library review. |

**A callback limitation does not block every proof.** Arithmetic, data,
ownership, and streaming work can continue where it does not depend on the
unsupported callback boundary. Do not count those results as closure of that boundary.

<details>
<summary>Full roadmap: eight stages and their current limits</summary>

The stages have different sizes. Completing one stage does not mean completing
one eighth of the project.

### Foundations and decoder

| Stage | Current position | What still prevents a complete claim |
|---|---|---|
| 1. Scope and toolchain | Baseline and same-source setup established. | Independent interpretation review. |
| 2. Scalar Adler32 | The actual scalar caller, access/overflow bounds, and concatenation are qualified within their stated boundary. | Public dispatch and SIMD connections remain separate. |
| 3. CRC | Table/byte operations, cached-power generation, Rust combine/concatenation, word iteration, and typed-word braid composition have results. | Physical aligned-input correspondence through `align_to::<usize>()`, other targets, dispatch, ISA, and C ABI. |
| 4. DEFLATE decoder | Reader/State construction, stored-block schedules, resource recycling, and selected reset/configuration paths have results. | General public input ownership, standard-I/O wrapper, repeated-call dispatch, and remaining backends. |

### Wrappers, encoder, and public use

| Stage | Current position | What still prevents a complete claim |
|---|---|---|
| 5. zlib/gzip wrappers | The current scoped result covers a final stored zlib member, invalid two-byte headers, and one optional Bad-state retry. | General retries, arbitrary header schedules, public ownership, callbacks, raw messages, gzip fields, and CRC/SIMD paths. |
| 6. Encoder | Raw level-zero streaming and bounded stored/lazy roundtrips have scoped results. | General refill/flush induction, public scheduling, ownership/callback connections, and remaining profiles. |
| 7. Public/platform boundary | Selected public helpers, supplied-resource schedules, and conditional allocator contracts have results. | Complete Rust/C API ownership, published State, aliased `inflateBack`, feature-aware dispatch, and remaining backends. |
| 8. Assurance | The scoped qualification and review deliverable are complete. | Independent approval and whole-library qualification. |

### Keep the earlier results

The bounded lazy encoder/decoder roundtrip is another useful result, not a
replacement for the current zlib review:

1. It covers an **x86** client with input lengths 0..16379, levels 4..9,
   and a 32 KiB Window.
2. Actual decoder helpers finish on the decoded end-of-block marker.
   The caller does not supply a runtime decoded length.
3. The proof recovers the encoder arena and preserves both output suffixes.
4. Its scoped audit records 2677/0 x64 and 2724/0 x86 roots/replays.
   Those x64 counts do not extend the x86 client theorem to x64.
5. General streaming, public scheduling, physical external deallocation, and
   independent contract approval remain open.

The decoder reset/configuration result separately records 2680/0 x64 and
2727/0 x86. Its next connection is public entry and ownership, not a new proof
of the same State adapters.

The original
[remaining-work table](verification-plan-and-history.md#remaining-work-queue)
tracks the finer obligations. Its older narrative contains historical "next"
steps. Those paragraphs are not the current work queue.

In particular, do not restart cached-power CRC generation, linked-table
semantics, or per-call header composition merely because an older entry calls
them unfinished.

</details>

<details>
<summary>Whole-library target: what a future complete result must establish</summary>

This is the original goal, not an accepted result.
The effort starts from upstream commit `5dbef50` and uses the same production
source for execution and verification.

### Compression and decoding

1. **Compression:** for every finite byte sequence and supported configuration,
   the actual encoder produces an RFC-conforming representation of those bytes.
2. **Decoding:** for every supplied input, the actual decoder returns the
   specified bytes or typed error, with exact consumption, counters, and partial state.
3. **Completion:** valid complete streams reach `StreamEnd` when allocation
   succeeds and the caller supplies sufficient input and output.
4. **Malformed input:** decoding must not cause out-of-bounds access, undefined
   behavior, or unbounded execution without progress.
5. **Streaming:** the proof covers chunk boundaries and flush operations,
   preserves unused output and input identity, and states its input/output supply policy.

Each transition must agree with the mathematical interpretation of the RFC
bitstream. A theorem that says only "if the function succeeds, its result is
correct" is insufficient: an implementation that always fails can satisfy it.

Allocation failure, output exhaustion, truncation, dictionary negotiation,
and misuse need separate exact outcomes. Counter limits or wraparound behavior
must remain explicit.

Compression bytes need not match another encoder. Termination does not promise
a time, memory, or latency bound.

### Dependency order

1. Establish bit handling and Huffman construction before complete block decoding.
2. Establish history and overlapping-copy behavior before complete match decoding.
3. Connect block decoding to zlib headers/trailers. Develop CRC and gzip framing as their own prerequisites.
4. Connect encoder tokens to emitted bytes and an RFC roundtrip.
5. Connect these results to actual public calls, allocation, repeated calls, and every supported backend.

The work must establish caller conditions, not assume the missing connections.
Proofs of a helper do not automatically prove its callers.

</details>

<details>
<summary>Acceptance checklist: what counts as a completed proof step</summary>

Develop individual obligations with `cargo verus focus`.
Do not treat a focused success as a completed qualification.

1. **Freeze the inputs.** Record source, tool, solver, runner, and output
   identities. Keep per-function source bindings and the explicit lifetime mode.
2. **Run unrestricted verification.** Use `--no-cheating` and the declared
   resource budgets. Reproduce the result with the pinned candidate.
3. **Run semantic controls.** Equivalent edits must pass. Deliberately wrong
   edits must fail on the intended mathematical obligation.
4. **Run the native gates.** Keep regression, format, lint, platform,
   package-extraction, and MSRV checks appropriate to the changed scope.
5. **Audit the evidence.** Reconcile hashes and selected tests. Keep failed
   attempts separate and describe exactly which checks the qualification includes.

A compiler error, unsupported operation, or solver timeout is not a successful
negative control. A command that selects zero tests is not native evidence.

When a control changes both the implementation and its model, keep an
independent RFC requirement fixed. Otherwise, both can agree on the same error.
Equivalent paired changes must still pass.

For current proofs, use the
[Cargo commands](../verus/README.md#run-the-current-proof-scope) on both targets.
The optional runners in `verus\experiments\scoped-zlib-review` support the
[recorded reproduction procedure](verification-scoped-theorem.md#produce-new-evidence).
Its snapshot-specific audit does not certify the Cargo refactor unchanged.
Historical evidence paths in the original plan identify earlier records.
Do not assume that those files remain inside the checkout.

### Changes that do not close a missing proof

1. Adding an assumption or admission.
2. Replacing missing production behavior with an unproved project-owned external body.
3. Disabling termination requirements without a justified boundary.
4. Substituting a separate proof-only executable algorithm.
5. Treating an experimental trusted Verus extension as independently approved.

The candidate experiments use an explicitly enlarged trusted boundary.
Keep that fact visible. They do not silently satisfy the original production
rule against new trust.

</details>

<details>
<summary>Reference decisions and source map</summary>

### Frozen authorities

Use the May 1996 publications:

| Format | Reference |
|---|---|
| zlib | [RFC 1950, version 3.3](https://www.rfc-editor.org/rfc/rfc1950) |
| DEFLATE | [RFC 1951, version 1.3](https://www.rfc-editor.org/rfc/rfc1951) |
| gzip | [RFC 1952, version 4.3](https://www.rfc-editor.org/rfc/rfc1952) |

Byte lengths count eight-bit octets. Wire byte order is separate from host
integer representation. Later errata need an explicit interpretation decision.

RFCs do not define C pointer validity, zlib return codes, flush semantics, or
allocation callbacks. API compatibility needs its own pinned zlib authority.

### Open interpretation decisions

1. **Distance-code count:** RFC 1951 permits 1..32 lengths, while the inherited
   parser rejects counts greater than 30. The original plan records the maintainer
   position in [madler/zlib#1068](https://github.com/madler/zlib/issues/1068).
   Do not silently narrow the RFC model.
2. **Length code 284:** resolve the 227..257 range, five extra bits, and extra
   value 31 before a full extra-bit interpretation claim.
3. **Extra-bit order:** reconcile section 3.1.1 with the wording addressed by
   [erratum 7764](https://errata.rfc-editor.org/eid7764/).
4. **No-distance case:** resolve the zero-length interpretation addressed by
   [erratum 8429](https://errata.rfc-editor.org/eid8429/).

The original plan records both errata as **Reported** on 2026-11-10, not verified.
This rewrite does not update that external status.
These are review questions, not newly confirmed runtime defects.

### Checksums, bits, and history

| ID | Boundary | Required connection |
|---|---|---|
| A1 | Scalar Adler32 and combine | Byte sums to delayed reduction, packing, concatenation, and actual callers. |
| B1 | BitReader and Pending | Bit order, refill/drop, alignment, offsets, and untouched tails. |
| H1 | Huffman construction | Length counts to canonical codes, table contents, capacity, and decoding. |
| W1 | Window and Writer | Valid history distances to overlapping copies, wraparound, and exact output. |

### Blocks, encoding, and wrappers

| ID | Boundary | Required connection |
|---|---|---|
| D1 | Stored blocks | Final/type bits to alignment, LEN/NLEN, payload, and next cursor. |
| D2 | Fixed/dynamic blocks | Trees to decoded symbols, extra bits, literals, and matches. |
| E1 | Encoder | Match discovery to valid tokens, serialization, and original-input roundtrip. |
| Z1 | zlib | Header and dictionary policy to DEFLATE and the big-endian Adler trailer. |
| G1 | gzip | CRC to optional header fields, DEFLATE, trailer, size, and member policy. |

### Public calls and optimized implementations

| ID | Boundary | Required connection |
|---|---|---|
| S1 | Rust/C API | Allocation and initialization to exact public results, state, counters, memory effects, and FFI. |
| V1 | Hardware backends | Each implementation to the same model, with dispatch establishing feature and alignment conditions. |

This is a source map, not a complete configuration-aware function inventory.
Use the original
[reference decomposition](verification-plan-and-history.md#frozen-references-and-decomposition)
for production file locations and section-level RFC references.

</details>

## 4. Keep these limits visible in a review

1. A solver does not establish that a mathematical model correctly interprets RFC prose.
2. Standard-library contracts, Verus/vstd, rustc, and Z3 remain part of the trusted foundation.
3. Formal results do not replace platform CI, differential tests, conformance fixtures, fuzzing, memory/FFI review, or performance qualification.
4. These proofs do not establish resistance to decompression bombs, allocator correctness, constant-time behavior, or whole-program concurrency guarantees.
5. A suspected private-helper defect is not automatically a confirmed public-input bug. Impact needs evidence.

The results do not establish the absence of all exploitable bugs.
The review must keep the actual proved scope separate from the whole-library target.

This reading layout uses the public
[`i-have-adhd` guidance](https://github.com/ayghri/i-have-adhd/blob/cac5dd3efd9edbc241056c5059e0d7cf6da89311/skills/i-have-adhd/SKILL.md):
one next action, visible progress, short groups, and optional detail.
The full experiment history remains in the original plan.

**Next:** Open the
[scoped proof assumptions](verification-scoped-theorem.md#required-memory-conditions).
