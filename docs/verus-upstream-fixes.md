# Local Verus changes: technical contribution record

Recorded through November 28, 2026. These are engineering notes and reproducible
evidence for a later human-authored contribution, not an upstream PR description,
soundness endorsement or claim of whole-library verification.

## Source identity and proposed split

Checkout: `Q:\src\verus`, branch `feature/permissioned-slices`, based on
`bb65579233a294e19c1fea003f22c324bc8f498a`. The November22 candidate changed five
files; the November23 cache repair adds four more. The isolated pointer-cursor
candidate adds two further files. The isolated runtime-detection candidate
adds three further files and extends the existing vstd crate gating, for
fourteen candidate files. The isolated slice-pointer candidate adds two more,
for sixteen candidate files. These changes remain uncommitted. The version
string alone does not distinguish these candidates or their imported libraries.

| Candidate | Files relative to the Verus checkout | Purpose |
|---|---|---|
| Bounded iterator count specification | `source\vstd\std_specs\iter.rs`, `source\rust_verify_test\tests\iterators.rs` | Support checked `Iterator::count` calls and overrides |
| Dynamic raw-slice permissions | `source\vstd\raw_slice.rs`, `source\vstd\vstd.rs`, `source\rust_verify_test\tests\raw_slices.rs` | Model arbitrary-length owned buffers and lifetime-bound slice borrows |
| Cargo verification dependency handoff | `source\rust_verify\src\cargo_verus_dep_tracker.rs`, `source\rust_verify\src\driver.rs`, `source\rust_verify\src\verifier.rs`, `source\rust_verify_test\tests\cargo.rs` | Preserve verification dependencies when erased compilation rewrites Cargo dep-info |
| Wrapping pointer advance specification | `source\vstd\raw_ptr.rs`, `source\rust_verify_test\tests\raw_ptrs.rs` | Specify mutable/constant pointer address arithmetic without granting access |
| Unconstrained x86 detection | `source\vstd\vstd.rs`, `source\vstd\std_specs\mod.rs`, `source\vstd\std_specs\arch.rs`, `source\rust_verify_test\tests\arch.rs` | Permit width selection without asserting hardware capabilities or cache consistency |
| Mutable slice pointer shape | `source\vstd\std_specs\slice.rs`, `source\rust_verify_test\tests\slice_pointers.rs` | Permit empty-owner construction without granting nonempty memory permission |
| Isolated raw byte-copy extension | `source\vstd\raw_slice.rs`, `source\rust_verify_test\tests\raw_slices.rs` in `Q:\src\verus-raw-copy` | Add an explicitly trusted, capability-bearing byte copy without forming a source reference; independent review pending |

Keep the count specification separate from the substantially larger trusted
memory-model proposal, pointer method specification and Cargo driver repair. The latter changes compiler
dependency tracking, not proof rules or solver implementation.
No upstream issue, discussion, commit or PR was published by this work.

## Isolated raw byte-copy candidate (November27)

The original checkout and accepted `slice-pointer-candidate` artifacts remain
unchanged. A detached worktree at `Q:\src\verus-raw-copy` starts from the same
base revision and exact sixteen-file accepted source pins. Only the two
raw-slice files above differ from that candidate. New libraries are under
`source\target-verus\raw-copy-candidate\target-verus` in the isolated worktree.
The compiler executables are staged from the accepted candidate, not rebuilt
with a relaxed frontend or verification policy.

`copy_nonoverlapping_bytes` is a byte-specific `external_body` wrapper around
the actual `core::ptr::copy_nonoverlapping`. It requires a shared initialized
source capability, an exclusively borrowed destination capability, canonical
extents and provenance, and explicit numeric nonoverlap. It preserves the
destination's base and length and specifies every destination cell: copied
source contents inside the range and the original initialization/content state
outside it. Empty copies still require the primitive's canonical nonnull
pointers. It creates no permission from an address and constructs no Rust
reference to external input.

**This is new trusted-model surface, not a proof of the intrinsic.** The source
capability entails stability during the copy. A caller allowing concurrent
external mutation does not satisfy this theorem merely by supplying a raw
pointer. Capability acquisition, allocation-model adequacy, Rust memory-model
justification and independent review remain open; the candidate is not an
automatic replacement for the accepted verifier.

Both target vstd builds pass2354/0. The suite passes20 raw-slice,18 raw-pointer
and57 iterator tests. Explicit both-width API replay checks the positive
subrange/empty-frame client2/0, five rejected access premises plus a wrong-value
assertion0/6, and the expected Rust borrow rejection. A native-only fixture
checks37 byte/frame cases in each of four target/profile combinations.
Its erased ghost placeholders are not proof evidence.

The plain native Cargo build exposed an existing unconditional import of
`MaybeUninitAdditionalSpecFns` from ghost-only `std_specs`; that import is now
gated with `verus_keep_ghost` in this isolated candidate. The first borrow
negative hit an unrelated value assertion instead of the intended borrow
error; retaining an executable read after the copy fixes the fixture. The
original failures and pre-correction sources are preserved, not reclassified.

Production stored copying now calls `deflate\raw_input.rs`, a same-source
wrapper that selects the intrinsic natively and the explicit capability API
for verification. Its composed input-copy/settlement client uses the actual
`window_read::take` and `advance`, permits null/no-access zero-input states,
and proves exact copied bytes, outside framing, min consumption and modular
input accounting. The entire five-function root passes5/0 per width under
`--no-cheating`; an equivalent count passes5/0 and three semantic mutations
fail4/1 each. This is not a proof of the caller's State or its capability ingress.

Evidence and reproducible runners:

- `verus\evidence\2026-11-27-raw-copy-candidate-development`: builds, native
  checks, development failures and the delta patch against the accepted sources.
- `verus\evidence\2026-11-27-raw-copy-api-controls`: both-width API replay.
- `verus\evidence\2026-11-27-raw-input-copy-composition`: frozen source/tool
  hashes, all sixteen candidate sources, unrestricted roots and exact diagnostic
  controls from `check-raw-input-copy.ps1`. The earlier `-first` directory
  preserves a runner exit-code bug; the corrected runner explicitly exits0
  only after every expected outcome passes.

For iterative development, use `focus-writer-owner.ps1 -RawInputCopy
-VerusRoot Q:\src\verus-raw-copy` with the isolated `-BuildDirectory`, recorded
`-Solver`, and `-Module raw_input` or `-Module raw_input_copy_cases -Function
copy_and_settle_input`. This selects a minimal independent same-source root
instead of translating unrelated owner modules. Full library-root2294/0
qualification still refers to the unchanged older candidate and frozen sources;
the five checks are neither additive coverage nor a new whole-library audit.

The subsequent Window-input extension introduces no further Verus patch.
Its independent75/0 root per width composes the actual Window copy with input
settlement and retains the same explicit source-stability premises.
The initial parent-module implementation could not access the owner's closed
specifications; trying to reveal them was correctly rejected. The method now
lives in a child module of the owner, with private fields and closed models
unchanged. The focused root includes that same source inside the owner scope;
the older candidate roots still do not include this new primitive-dependent
adapter. No visibility relaxation or extra trusted axiom remains.
`check-raw-input-copy.ps1 -WindowInput` freezes that root and checks one
equivalent and six semantic mutations per width. This is a repository proof
assembly change, not a bypass of Verus privacy.
The Window-to-output successor likewise adds no trusted API: it borrows the
existing initialized source cells, uses the same byte-copy primitive and
composes a checked modular output-cursor helper. Its77/0 root and one equivalent/
nine semantic controls per width are frozen separately under
`verus\evidence\2026-11-27-window-raw-output-composition`.
The consumed-input tail successor also needs no further Verus patch:
wrapping addition by `0usize.wrapping_sub(count)` supplies pointer retreat
through existing arithmetic contracts. Its79/0 root per width, equivalent
control and twelve semantic controls are frozen under
`verus\evidence\2026-11-27-input-tail-composition`. This proves initialized
suffix recovery and copying, not acquisition of permissions from a C pointer.

## Actual State representation (November27; not a Verus patch)

The stored-header continuation verifies the production BitWriter operation,
including empty-frame prefix, LEN/NLEN patching and physical length readback.
Unrestricted roots and exact accepted-candidate pins pass2297/0 per width;
six corrected controls,468 inputs and38 guarded native records are audited
under `verus\evidence\2026-11-27-stored-direct-header-qualified`.
An initial positive control using `length ^ 0` lacked a bit-vector bridge.
It is retained as a failed control, not a production correctness failure;
the corrected equivalent uses `length + 0`.

The subsequent actual State extraction initially encountered native SIMD data
inside `Crc32Fold`. A preserved probe distinguishes an ignored native datatype,
an unsupported transparent `__m128i` import, and successful explicit opaque data
modeling. The opaque probe passes focused and unrestricted `--no-cheating`
verification1/0 on x64. Evidence:
`verus\evidence\2026-11-27-stored-state-opaque-probe`.
The earlier missing-source command failure there is not a verifier result.

The actual State harness imports the production State, CRC-data and gzip-header
declarations. Only `Crc32Fold` has an opaque `external_type_specification` with
`external_body`; no checksum/SIMD operation contract is provided. This supports
equality framing of untouched data, not verification of the native SIMD layout,
checksum implementation, ISA capability or allocator/API ingress.
The proxy must be visible to the modeled type, and the same-source `HASH_SIZE`
constant needs verification annotation. Both initial frontend rejections were
fixed locally without changing Verus.

The actual State header and output methods and their composition focus7/0 on
x64. They preserve all non-writer State fields and compose canonical header
bits with physical output permissions and bounded output counters. The native
State retains all44 field names/types/positions and `repr(C, align(64))`.
Unrestricted State roots pass2304/0 per width in a separate successor snapshot;
its exact pins, six controls per width and40 guarded native records pass the
audit, binding472 inputs and2832 control-input hashes per width.
The2297 snapshot predates these extractions and does not verify them.

The subsequent State history method reuses the already documented raw-copy
candidate, without changing either verifier checkout. It combines actual
Window sliding, consumed-tail copying, insertion accounting and block cursor
settlement. Explicit pointwise proof steps connect a mutable slice's final view
to the canonical owner's initialized-cell view. A struct-update equality frames
every State field except the explicitly modified history fields. Combined
State/history focus passes9/0 on x86, and the isolated history method passes1/0
on x64. Full successor roots and exact raw-copy candidate pins pass2310/0 per
width, with42 guarded native records. Six controls per width and the final
audit pass, binding474 inputs and2844 control-input hashes per width.
The native receipts reference the x86 acceptance; the audit now has an explicit
`-NativeAcceptanceTarget x86` selector, retaining exact receipt/hash checks.
No new trusted operation was added for the State join.

The following actual Stream extraction also needs no verifier patch. All12
Stream fields and4 Allocator fields retain their native types/order/`repr(C)`.
An `external_type_specification` models Allocator only as opaque unchanged data:
no callback invocation, returned-resource ownership or C API acquisition is
assumed. Struct-update frames compose through the actual nested mutable State
reference. Pending flushing, direct raw copy, Window payload output and raw
refill focus4/0 on x64; combined State/history/Stream checks18/0 on x86.
Zero-copy modular identity needs ordinary `lemma_small_mod` calls; a struct
literal in an attribute postcondition needs parentheses. Neither is a Verus
defect. Native integration and guard/counter regressions pass; full successor
roots and exact pins pass2321/0 per width, with44 guarded native records.
Six controls per width and the final audit pass, binding479 inputs and2874
control-input hashes per width, separately from the audited2310 snapshot.
Later actual buffered-input composition preserves the chronological queued
prefix and exact all-cell frame after sliding/refill (combined x86 focus20/0).
Its proof needs initialized-view length facts before taking subranges and
pointwise cell/value correspondence for the unchanged prefix. The following
actual Stream header/output method reuses the established canonical-header
proof; six Stream methods focus6/0 on x64. Neither step adds trusted surface
or changes Verus, and neither is included in the frozen2321 source hashes.
The next actual direct-payload/header join similarly needs only ordinary
proof steps: bounded modular cursor identities, initialized byte-prefix
composition, legal existential triggers, and exact LEN/NLEN subrange equalities.
The existing debug-accounting method moves into the verified BitWriter module
without changing its runtime body. The composed actual block operation checks
canonical RFC bits and exact State/Stream/output frames; combined x86 focus
passes23/0. This is a block theorem, not whole-stream or allocator/API ownership.
The isolated block also focuses1/0 on x64; the BitWriter module including moved
accounting focuses24/0, and all three Stream regressions pass in both release
targets. Full successor roots pass2327/0 per width under
`verus\evidence\2026-11-27-stored-direct-stream`; exact pins, six controls per
width and44 guarded native records are audited (480 inputs,2880 reconciled
control-input hashes per width), and no new candidate patch is needed.

The subsequent production direct-loop trace also needs no verifier patch.
Isolated loop obligations need explicit equalities connecting the ghost entry
snapshot to `old(self)` and the extracted mutable output capability's future to
the original tracked argument's future. Without these, return-site framing
cannot be reconstructed from loop invariants. A separately proved trace
extension lemma and method-local `spinoff_prover` check chronological stored
frames at the unchanged rlimit40; ordinary shared-context attempts exhausted
that budget and remain recorded. Focused results are4/0 for the trace module
on x64 and26/0 for the composed State/history/Stream root on x86. These are
proof-organization changes, not additional trusted memory-model contracts.
The unrestricted successor roots and exact pins pass2330/0 per width, with44
guarded native records. Qualification continues under
`verus\evidence\2026-11-27-stored-direct-batch`: the initial State-frame
mutation reports the expected semantic failure, then exhausts resources while
seeking further errors. Its failed artifacts are preserved. Control retries
use existing first-error diagnostics for the five negatives at the unchanged
rlimit40; this neither admits a failed proof nor relaxes the semantic audit.
Both retry suites pass (equivalent2330/0, negatives2329/1), and the completed
audit reconciles2880 control-input hashes per width and44 native records.
The audit's explicit directory-prefix allowlist now includes `controls-retry`;
hash, count, scope and semantic-diagnostic validation are unchanged.
The later actual direct-loop/history composition focuses27/0 per width and
introduces no candidate changes. A separate existential endpoint avoids putting
an `if` expression inside a quantifier trigger, while preserving the original
Window/input trace across history replacement or sliding.
Subsequent buffered fallback and complete raw-driver composition also need no
Verus changes. Ordinary sequence identities handle empty output, the split
between physical output and Pending, and concatenation with the original-input
direct trace. The composed State/Stream root focuses30/0 per width. Entry
resources, stable source bytes and bounded counters remain explicit premises;
public-controller and cross-call induction are separate outstanding proofs.

The subsequent actual raw-controller proof also closes without a verifier change.
It uses structural pattern matching for executable status branches, separately
checked trace packaging, and separate Pending-drain and block/status phases to
stay within rlimit40. Explicit empty-Pending and output-cell identities frame the
final zero-byte flush. Focus passes5/0 for the controller and35/0 for the composed
State/Stream root on each width.

An optional profiling attempt failed independently: `cargo verus focus --profile`
with the absolute session `--log-dir` and method-local spinoff reached the expected
resource limit, then panicked at `rust_verify/src/verifier.rs:1714` on
`profile_file_name.exists()`. The cause is not established, no workaround was
used to accept a proof, and no Verus source was changed. The session artifact
`stored-controller-profile.log` preserves the command outcome. Ordinary focused
verification succeeds after the proof decomposition above; profiling is not a
current verification blocker.

The encoder-history base/step now qualifies2347/0 per width with exact pins,
six controls per width and44 guarded native records; its completed audit
reconciles2910 control-input hashes per width. The following stored-decoder
composition also uses ordinary proofs only: explicit sequence lengths and
byte-index arithmetic establish injectivity of low-first input bits; the existing
buffered-value lemma supplies numeric byte equality after normalizing the
eight-bit mask. Explicit zero-skip and first32-bit identities extend LEN/NLEN
decoding through trailing input. A complete-buffer executable client calls the
actual parser/cache-clear/copy routines and follows BFINAL; a remaining-frame
variant proves termination and nested suffix identities preserve output tails.
Joined encoder-history/decoder-client focus passes58/0 on both widths. These are
not Verus fixes, new trusted contracts, or a full State/public streaming theorem.

That decoder-method roundtrip now passes unrestricted roots and exact pins2362/0
per width with487 inputs and44 guarded native records. All six controls pass per
width (equivalent2362/0, five negatives2361/1); its completed audit reconciles2922
control-input hashes per width.
The following actual inflater State extraction also needs no Verus extension:
its stored mutable header reference can be framed without replacing it by a raw
pointer or weakening its ownership. An empty namespace is not a valid focus
selector; select its concrete child module or add the actual checked client.
The checked flag-update method uses the type's module visibility, since Verus
correctly rejects crate-wide contracts exposing module-private fields. Explicit
one-bit/two-bit suffix association composes the actual State header consumption.
The actual State/client focus passes9/0 on x64 and its composed root passes67/0
on both widths at rlimit40.
Its unrestricted roots and exact pins pass2372/0 per width with491 inputs and
all44 guarded native records pass. All six controls per width pass
(equivalent2372/0, five negatives2371/1); the completed audit reconciles2946
control-input hashes per width.

The following actual flag-test proof initially could not establish its existing
`count_ones() == 1` debug assertion. The supplied vstd contract already models
the primitive through `nat_count_ones`; exposing three recursive layers proves
the three supported single-bit masks. The native assertion remains intact.
This is a proof-unfolding obligation, not a missing verifier feature or a new
trusted specification.
The actual final-block guard/alignment and canonical State-frame client then
compose70/0 on both widths. Native inflater165/165, strict lint and formatting
pass; these changes are after the2372 freeze.
Actual stored-mode dispatch then composes72/0 per width with the State/frame
client, preserving yield/error/next-Mode distinctions without any Verus changes.
The NoFlush/Finish frame client and native Trees/partial-header/output-resupply
regressions keep those different scopes explicit.

That snapshot passes unrestricted roots and exact pins2377/0 per width with492
inputs and44 guarded native records. All six controls per width pass
(equivalent2377/0, five negatives2376/1); the completed audit reconciles2952
control-input hashes per width. Subsequent
State multi-frame/encoder-history composition passes76/0 per width. The actual
TypeDo dispatcher and its State-stream client then compose78/0 per width, with
20/0 State/dispatch/client focus on x64. No new Verus or trusted-model changes
were needed. Shared encoding specifications require explicit `pub(super) open`
visibility. The final guard exposes unchanged source directly, avoiding a
client-side zero-skip extensionality obligation. An initially clear BFINAL
premise is necessary when entering the actual TypeDo dispatcher.

Actual control-state/terminal methods then compose83/0 per width. Actual State
input/output resupply and its exhausted-input payload client compose86/0 per
width (State/client28/0 x64). The pinned verifier rejects `core::mem::replace`;
using already-supported `core::mem::swap` and returning the retired Writer
proves the same replacement contract without a new trusted declaration or
Verus patch. This establishes supplied-resource framing, not C API capability
acquisition or same-buffer permission recycling. Combined frozen qualification
passes with `-StoredDecoderControl`: unrestricted roots2391/0 per width,
495 inputs and verifier/runtime exits0. Exact pins2391/0 per width and all48
guarded native records pass. All six controls per width and the final audit
pass with2970 reconciled control-input hashes per width.
The subsequent stored-header resumption proof uses existing reader conservation
contracts, strengthened through actual helper layers; it needs no Verus patch.
Combined header/input/output resumption and positive-offer progress now compose
88/0 per width. The remaining schedule/fairness obligation is a zlib-rs proof
composition task, not a newly identified verifier blocker.
Finite header schedule induction subsequently composes91/0 per width. It uses
natural casts for resource offsets and calls the existing layout-validity
helper in exec mode. Zero offers are permitted; four positive offers suffice
to decide the supplied four-byte header. No verifier changes were required.
Finite payload-input scheduling then composes93/0 per width. Its first proof
attempt failed at untouched-output-tail transitivity; invoking the existing
checked Writer storage-length lemma in each iteration supplies the missing
sequence bound. This is a local proof fix, not a verifier limitation or a new
trusted contract.

Body/frame/multi-frame and encoder-history scheduling then compose100/0 per
width. The actual raw checksum-selection predicate brings this to101/0. Initial
composition failures needed explicit zero-skip, bit-prefix and nested-suffix
equalities; an exec-mode checksum query must be assigned before a proof
assertion. None requires a Verus patch. The focus manifest now recognizes the
existing checksum-disable cfg name without enabling that feature.
The native schedule test's first placement was an inner function and selected
zero tests; that run was rejected, the function moved to module scope and all
registered debug/release runs checked. All174 inflater tests per width, both
schedule regressions in release per width, lint and formatting pass.
The frozen schedule roots/pins then pass2406/0 per width with495 inputs and50
guarded native records. All six controls per width and the final audit pass,
reconciling2970 control-input hashes per width. Reversing the payload-prefix
contract fails both its producer and its body-composition caller (2404/2);
the audit records those observed semantic failures rather than treating the
second failed query as resource exhaustion.
Post-freeze output-owner scheduling and retained-output draining compose107/0
per width. `Vec<Writer>` moves and retirement require no new trusted
primitive. Capacity totals use `int`, matching the existing capacity spec;
the storage-identity predicate needs the existing prophetic annotation because
`released()` references permission futures. Source-length invariants and explicit
nested-suffix equalities discharge chronological copy composition. The native
owner/prefix/guard regression passes all four profiles and lint/format.
Combined input/output scheduling then composes111/0 per width. Its chronological
byte join uses existing checked concatenation-associativity lemmas; direct
extensional assertions alone did not discharge the two substitutions.
Storage identities and untouched-tail framing also verify without new trust.
The subsequent frame IO join passes1/0 and multi-frame induction4/0 in x64
function focus. Composing the completed encoder-history wrapper brings the
module to118/0 on both widths. Existing checked concatenation lemmas and suffix
framing suffice for accumulated `Vec::append` output owners across frames;
no candidate change or additional trusted contract is required. Native
multi-frame IO checks pass all four target/profile combinations and lint/format.
The new `-StoredDecoderIo` frozen qualification is pending; these development
counts do not extend the earlier2406 audited source snapshot. IO roots/pins
subsequently pass2423/0 per width with496 inputs and52 guarded native records;
their corrected controls and final audit now pass with2976 reconciled
control-input hashes per width.2423 is the fully audited IO milestone.
Both initial IO control suites correctly reject owner loss2422/1, but the
harness expected a loop-invariant diagnostic rather than the earlier explicit
chronological-output assertion. The corrected expectation is `assertion failed`;
no mutation, positive proof, candidate or resource-limit change is needed.
Unaccepted attempts are retained, and complete suites pass in `controls-final`.
The audit allowlist explicitly recognizes that directory prefix; no evidence
validation is bypassed.

The post2423 public exit-accounting join composes121/0 per width and the actual
State copy/accounting client passes1/0 in x64 function focus. The cast-to-C-total
proof uses an explicit `u128` modulus cast, as in the existing input-count
helper. `Writer::storage_len` exposes the already checked filled/capacity bound
needed for settlement subtraction; no bound is assumed or weakened. The
equivalent public final-return policy subsequently needs explicit variant
patterns rather than ordinary enum equality to discharge its contract. The
initial122/1 per-width failures are not accepted; accounting/policy focus4/0
on x64 and composed123/0 per width now pass without new trust. An exhaustive
native comparison against the original equality predicate covers all return
codes, flush modes and zero/nonzero progress classes. Both new regressions pass
debug/release per width, lint and formatting. Native178 inflater and
11 selected C API tests per width pass, with one pre-existing ignored C test,
plus the release accounting regression, lint and formatting.
Public call-entry wrappers then focus4/0 on x64 and compose126/0 per width with
the supplied CopyBlock resume client. Existing ghost State update expressions
frame all unaffected fields without new trusted specifications.
The actual checksum-disabled Window update and policy compose128/0 per width,
using the checked Writer slice borrow and Window append. Actual data_type
encoding passes control-module focus8/0 on x64; expanded composition passes130/0
per width. These changes enter the `-StoredDecoderCalls` frozen qualification.
No new candidate changes are needed. Native181 inflater and11 selected C API
tests per width, entry/history regressions in both profiles, lint and formatting
pass; these developments are outside2423.
Call-helper unrestricted roots and exact pins subsequently pass2435/0 per
width, with54 main plus2 control-flow guarded native records. All six controls
per width pass (equivalent2435/0, five negatives2434/1), and the final audit
reconciles2982 control-input hashes per width. This closes2435, superseded below.
The later actual stored-branch disposition extraction
focuses3/0 on x64 without a candidate change or additional trusted contract.
Production dispatch and the supplied CopyBlock client share this continuation/
return mapping; the enclosing dispatch loop is still outside the theorem.
Native182 inflater and11 selected C API tests per width, the new branch
regression in both profiles, lint and format pass.
Branch composition passes131/0 per width. Generalizing the supplied CopyBlock
client through raw BFINAL completion passes function focus3/0 on x64 and
composition132/0 on both widths. An initial exec-call-in-proof typo is resolved
with a normal exec binding; the native test uses the existing `Flags::update`.
No verifier change is needed. The actual-dispatch completion regression passes
all four target/profile combinations, lint and format.
The following finite call schedule focuses2/0 on x64 and composes134/0 per width.
It reuses the existing output-count append lemma and modular-addition lemma
for cumulative native-width counts, with no new trust or candidate change.
Its actual-dispatch repeated-call regression passes all four profiles, lint
and format. The schedule supplies final-block input and owners explicitly.
Generalizing the schedule to paired input/output offers composes135/0 per width,
using the sum of pairwise minima as its sufficient completion bound. Zero offers,
retired tails and unread-input reoffers need no new verifier support or trust.
The revised native regression passes all four profiles, lint and format.
New `-StoredDecoderCallIo` unrestricted qualification roots pass2440/0 per width
with497 inputs. All58 main plus2 control-flow guarded native records pass with
nonempty test selections. Exact pins pass2440/0 per width; all six controls pass
(equivalent2440/0, five semantic negatives2439/1). The final audit reconciles2982
control-input hashes per width. This closes2440, superseded below.
The post-freeze partial/invalid header-call join composes137/0 per width; its
Reader pointer producer focuses1/0 per width. An initial adapter focus used the
wrong module selector (`stored_decode` rather than the nested stored-stream
module); the complete parent-module checks include the adapter on both widths.
Explicit ghost outcome alternatives avoid the rejected `matches!(outcome@, ...)`
syntax. The Window geometry premise, small-modulus lemma and bitwise zero identity
close the other proof obligations without changing the verifier or trust base.
Native cached-header/accounting regressions pass all four profiles, lint and format.
Successful nonempty header completion at the exact input boundary then composes
138/0 per width. The new zero-copy payload path uses explicit Writer storage,
extent and release framing rather than assuming whole-object equality absent
from the copy contract; suffix-at-zero extensionality proves unchanged bytes.
Prior partial/invalid paths retain their original equality guarantee. Native
cached/uncached completion cases pass all four profiles, lint and format.
The canonical nonempty final-body caller reuses the existing body-encoding and
modular-addition lemmas to join header and paired payload calls: function focus
1/0 on x64 and composition139/0 per width, without new trust or verifier changes.
The body-level join passes1/0 on x64 and its combined native regression passes
all four profiles and lint/format.
The final-tag client propagates the checked Reader pointer delta through State
and Type dispatch: Reader focuses1/0 per width and tag client3/0 on x64.
Composing actual tag/header/payload call helpers passes143/0 per width for
nonempty final frames, with actual-dispatch regressions passing all four profiles
and quality checks. No verifier extension, admission or additional trust is needed.
Empty-final-body composition then passes144/0 per width; all13 stored-dispatch
regressions pass all four profiles and quality checks. The empty branch needs
the existing Writer byte-extent lemma and small-modulus identity, not a new
memory or arithmetic axiom; initial missing-lemma failures are retained.
The generalized final/nonfinal tag/body/frame caller composes145/0 per width,
and13 stored-dispatch regressions pass all four profiles, lint and format.
Nonfinal empty/completed payloads reach TypeDo starvation at the exact input
boundary instead of falsely completing the stream. A conditional data_type
specification needed explicit `i32` literal suffixes; that frontend diagnostic
is retained and needs no verifier change. New `-StoredDecoderFrames` unrestricted
roots/exact pins pass2450/0 per width with497 inputs and whole-crate markers.
All62 main plus2 control-flow guarded native records pass, with56 nonempty test
commands. All six controls per width pass (equivalent2450/0, five negatives2449/1).
The final audit reconciles2982 control-input hashes per width;2450 is now latest
fully audited. Replay selects `-NativeAcceptanceTarget x86` for the native receipts.
Post-freeze complete retired-output prefix framing passes22/0 per width for
the schedule module. The initial singleton-unfolding proof failure is resolved
with local `reveal_with_fuel(output_bytes, 2)` and existing byte-extent/concatenation
facts; no solver-limit increase or verifier patch is needed.
Multi-frame history-call induction then passes schedule focus25/0 on x64 and
full stored composition148/0 on both widths. Its monolithic loop query originally
exceeded rlimit40. The candidate rejects an `isolate_assertions` attribute probe;
that attribute was removed, not enabled by a verifier patch. Extracting the
checked `frame_wire_interval` proof lemma isolates bit/sequence reasoning and
passes at unchanged rlimit40. Explicit `nat` offsets and prefix/suffix identities
resolve earlier frontend/semantic failures. All14 native stored-dispatch tests
pass in all four profiles with lint/format. No additional trusted contract,
admission or candidate change is introduced; this remains outside frozen2450.
The successful cached-header/payload crossing contract subsequently focuses4/0
on x64 and composes148/0 on both widths;15 native stored-dispatch tests pass all
four profiles. The actual TypeDo disposition is then extracted into the checked
`finish_type_action` helper, used by production dispatch and tag/header/payload
proof clients. Type focus passes3/0 on x64 and parent composition149/0 per width.
Native188 inflater,2 release type and11 selected C API tests pass per width,
with lint/format. No additional verifier workaround, admission, trusted contract
or solver-limit change is needed; both extensions remain outside frozen2450.
The subsequent crossing body/frame/history join passes body focus1/0 on x64 and
schedule focus25/0 on both widths. Header-call copied bytes reduce the remaining
resource obligation, with resumption at the consumed pointer. Initial frontend
errors are resolved by explicit `usize`/`nat` casts, not a verifier patch. All15
stored-dispatch tests pass all four profiles and lint/format; no new trust.
Unrestricted history-call roots/exact pins then pass2454/0 on both widths;
70 guarded native records pass, with62 nonempty test commands. All six controls
per width pass (equivalent2454/0, five negatives2453/1), and the final audit
reconciles2982 control-input hashes per width.2454 is latest fully audited.
Subsequent controller review finds B14, an actual pre-existing zlib-rs Trees
continuation defect, not a Verus blocker. The original Stored/Yield contract
mirrored the wrong continuation. The helper/contract now select CopyBlock,
with function focus1/0 and189 inflater/16 release stored tests per width plus
4 C API tests in each profile/width. This correction is outside frozen2454;
it requires no candidate patch, admission or additional trusted contract.
The B14 correction composes149/0 per width. The next actual stored-controller
loop proves termination and owner/input/output framing in x64 function focus2/0,
with parent composition151/0 on both widths.
Initial ordinary source issues were macro import/scope and `final` inside a Rust
`matches!` expansion; the latter is expressed as direct mode equalities instead.
Transitive source-suffix and output-tail proofs additionally require retained
storage extents and explicit skip composition. Native189 inflater,16 traced
release stored and12 selected C API tests per width pass, with strict lint/format.
No new candidate change, trust or solver-limit adjustment is needed; RFC output
semantics/controller-call composition remained a separate obligation at151.

That functional join now composes162/0 per width, including supplied tag,
header/payload and payload clients calling the real controller. A terminating
opaque interpreter and locally revealed step lemmas specify exact bits,
continuations and diagnostics. The initial final-cache alignment proof needed
an explicit concatenation/skip identity; repeated output required checked
prefix associativity. Unfolding the recursive interpreter globally, and later
to depth3 in the payload lemma, exhausted rlimit40. Isolated semantic-step
lemmas remove that expansion without raising the limit or changing Verus.
Explicit source/remainder bit lengths also stabilize the payload client after
the diagnostic contract was strengthened. The zero-copy owner identity is
proved through the existing copy loop, not supplied by a trusted equality.
Native189 inflater,16 traced-release stored and12 selected C API tests pass
per width, plus strict lint/format. These are post2454 development results;
no new candidate patch, admission or trusted primitive is involved.

The frozen controller roots and exact-pin replays pass2467/0 per width,
with497 inputs and70 guarded native records. Both eight-control runs remain
unaccepted: the stored-Yield/B14 negative has its intended postcondition
failure plus a controller-loop resource failure at rlimit40 (2465/2).
The other seven cases have expected counts, including the continuation
negative2466/1. This is not an accepted negative or a completed audit.
A cloned negative source with per-function prover isolation reports2466/1
unrestricted on x86, with only the intended postcondition rejection at the
same rlimit40. The live controller adopts `verifier::spinoff_prover` and
focuses12/0. Fresh terminal/history qualification is now audited; no solver budget
or trust has been increased. The original failed evidence is retained.
Fresh terminal/history roots and exact pins pass2469/0 per width with497
inputs and whole-crate markers. All9 controls per width pass, including the
stored-Yield/B14 negative at2468/1, and all70 guarded native records pass.
The completed audit reconciles4473 control-input hashes per width:
`verus\evidence\2026-11-28-stored-decoder-terminal\audit.json`.
Its first attempt caught missing semantic-count increments for the added2+1
negative cases; the corrected audit preserves all frozen proof/control records.

The subsequent cross-phase frame client and finite schedule focus174/0 per
width at unchanged rlimit40. Composing the checked tag/stored/payload semantics
avoids broad recursive reveals. The cursor join needed explicit canonical
source-suffix equalities, elementary data_type bit-vector identities and
`Writer::storage_len` to establish the empty output's byte extent. No new
Verus defect, candidate patch or admission was needed. CrossPhase roots and
exact pins pass2479/0 on both widths. All11 controls per width and70 guarded
native records pass; the completed audit reconciles5467 control-input hashes
per width.2479 is latest audited:
`verus\evidence\2026-11-28-stored-decoder-cross-phase\audit.json`.

The complete-history continuation focuses176/0 per width without changing the
verifier or rlimit40. Explicit initialized source-subrange equalities and checked
sequence associativity join each frame's retired/current output to the prior
history. A depth2 reveal of the existing output-concatenation specification
handles its singleton base case; no assumption replaces that proof.
CrossPhaseHistory qualification is audited:2481/0 roots and exact pins per
width,12 controls per width and70 guarded native records. The audit
reconciles5964 control-input hashes per width.2481 is now latest audited:
`verus\evidence\2026-11-28-stored-decoder-cross-phase-history\audit.json`.

Post2481, cross-frame prefix composition passes179/0 per width and19 stored
native regressions per width. `matches!(final(state).mode, ...)` failed during
macro expansion; an equivalent explicit postcondition disjunction avoids the
reserved-keyword parsing issue without modifying Verus.
Cursor refinement initially exceeded rlimit40 even with prover isolation.
Making cursor recursion opaque and exposing a checked one-step lemma removed
the broad unfolding. Explicit empty byte/bit equalities then closed refinement.
Keeping saturation/header-budget arithmetic in a separate inductive lemma
avoids another resource failure. All these are proof-organization or syntax
workarounds, not additional verifier patches or assumptions.
The actual resumed-call and finite cross-frame schedule now compose191/0 on
both widths, with20 stored native regressions per width. The schedule initially
exceeded rlimit40: locally hiding recursive wire/payload/output/budget definitions
and exposing checked single-step equations plus concatenation associativity
closed it at the same limit. A missing natural-number cast was also corrected.
The attempted `verifier::isolate_assertions` attribute was rejected and removed;
it is not a supported workaround. No candidate edits or admissions were added.
The extension remains outside frozen2481 and is now qualified by CrossFrame.
CrossFrame roots and exact pins pass2496/0 on both widths;70 native records pass
with62 nonempty test commands. Thirteen controls per width pass
(equivalent2496/0, twelve semantic negatives2495/1); the audit reconciles6461
control-input hashes per width. This is the preceding2496 audit:
`verus\evidence\2026-11-28-stored-decoder-cross-frame\audit.json`.
Later proof-only changes widen schedule offers to `u32` (2/0 per width) and
compose the actual borrowed `Writer::new_uninit` with resumed control (1/0 per
width), including lender-future and unwritten-tail framing. These need no Verus
changes and are outside frozen2496.
The combined client passes193/0 per width. Safe lifetime shortening and terminal
State teardown then recover the output capability, composing195/0 per width;
returning the unchanged input capability also focuses1/0 on both widths.
No lifetime cast, admission or allocator ownership assumption is used.

A later empty-slice `BitReader::new` probe exposed a distinct missing API:
`core::slice::impl&%0::as_ptr` is unsupported, whereas the pinned candidate
already supplies pointer-shape-only `as_mut_ptr`. Replacing the shared method
with `slice as *const [u8] as *const u8` is rejected as an implicit pointer
dereference. Both failed approaches were removed and the reader files'
hashes then matched frozen2496. The native first attempt passed32 reader tests per
width and strict lint; this does not qualify either Verus rejection.
An isolated follow-up was built at `Q:\src\verus-shared-slice`, detached
at the same base revision with all sixteen source pins copied and hash-checked.
Only `source\vstd\std_specs\slice.rs` and
`source\rust_verify_test\tests\slice_pointers.rs` differ from the raw-copy candidate.
Shared `as_ptr` now has a specification parallel to `as_mut_ptr`, granting only
non-nullness/alignment and no allocation capability, contents or stable identity.
Five new regressions cover generic/empty/ZST pointer shape and reject nullness,
a fixed address, stable identity and fabricated nonempty memory permission.
The new libraries are under
`source\target-verus\shared-slice-candidate\target-verus`; compiler executables
are staged from the accepted raw-copy build, not rebuilt with relaxed checks.
Both vstd targets pass2354/0 and all nine slice-pointer regressions pass.
Independent model review remains pending.
The original source worktrees and accepted library pins remain unchanged.
The actual empty reader constructor now verifies1/0 per width, and its full
ownership module38/0 per width, against this candidate. Explicit modular
address/provenance facts and the existing `reset_bits` contract establish the
empty reader/cache invariant; no contents or permission are inferred from
the new pointer-shape specification. Native32 reader tests per width passed.
The actual State initializer was subsequently shared as `new_with_crc`, which
frames a supplied CRC-fold value (constructor1/0 x64). Shared raw Head entry
normalization and constructor-to-terminal capability recovery focus2/0 x64.
A nested State-field bitvector expression was unsupported; proving the
constant `4u8 & 1u8 == 0u8` separately discharges the flag condition without
another candidate patch. Native194 inflater tests per width and lint/format
pass. New unrestricted Construction roots pass2505/0 on both widths with497
source inputs, including both-width construction and recovery. Exact pins
also pass2505/0 per width and70 guarded native/quality records pass. All fifteen
controls per width match expectations (equivalent2505/0, fourteen negatives2504/1).
The final audit reconciles7455 control-input hashes per width and all62 test
commands select nonzero tests. The2505 Construction snapshot is retained under
`verus\evidence\2026-11-28-stored-decoder-construction\audit.json`, not an
independent trusted-model approval. These results are not part of frozen2496.
A subsequent completed-encoder-history-to-construction client
focuses1/0 per width without more verifier changes. Exporting the actual
controller `StreamEnd` result through the recovery chain then composes200/0
per width; these changes are outside frozen2505.
The next input-lifetime detachment client focuses2/0 per width, using the
actual empty reader constructor and priming method. An exact word-arithmetic
postcondition for `prime` focuses1/0 per width; the existing `input_frame`
lemma closes the client's empty-original-input fact. It preserves clean
cached bits with count<64 and uses no lifetime cast or further Verus patch.
The following State reconstruction separates the retained State from its
retired Writer. Returning the Writer explicitly establishes loan resolution
at the caller's scope exit, unlike implicit callee teardown in the first
attempt. The resumed-call/resource client focuses1/0 per width with an owned
empty Window and no header loan. Existing empty-input equality and Writer
bounds/initialized-frame facts close the remaining obligations. This is
checked resource composition, not a new verifier fix or public API theorem.
The subsequent repeated fixed-buffer loop focuses2/0 on x64 without a new
candidate delta or resource-limit increase. Explicit suffix-of-suffix facts
and the original output extent establish its high-water frame. Input progress
proves termination, and ghost observations record each actual output prefix;
this is not physical concatenation into the reused buffer. Including the
constructor wrapper, full stored composition passes208/0 on both widths.
The resulting frozen recycling snapshot passes2514/0 roots and exact pins
per width plus70 guarded native/quality records. All17 controls per width pass
(equivalent2514/0, sixteen negatives2513/1), and the final audit reconciles8449
hashes per width.2514 is the latest audited snapshot under
`verus\evidence\2026-11-28-stored-decoder-recycling\audit.json`.
Subsequent owned nonempty Window rebinding uses the existing
`StoragePermission::into_owned` contract, not a new verifier assumption.
It focuses1/0 per width and preserves physical contents and circular metadata.
The generalized repeated-call history extension now focuses2/0 on x64 at
rlimit40 after isolating suffix algebra and hiding only `frame_cursor`.
The candidate and its trust boundary are unchanged. Including actual nonempty
Window initialization, stored composition passes211/0 on both widths; the
Window module passes23/0 per width. The older cross-frame scheduler needed
frame-byte opacity with a locally proved initial extent after strengthening
the call contracts; no resource-limit increase was needed.
The following supplied-arena lifecycle brings stored composition to213/0 per
width. Typed State-slot write/read and whole-arena recovery use existing
contracts, with original allocation metadata preserved through decoding.
Recovering `Tracked<Option<_>>` through the established tracked `match`
pattern avoids a mode error seen with direct assignment from `get().unwrap()`;
no verifier change or new assumption was needed.

The conditional allocator-to-decoder client reuses
`external-allocator\contracts.rs` without changing its trust boundary.
Allocation failure preserves both buffer owners; success decodes, rejoins
the arena and calls the contracted release operation with the original
base/size/authority. Its subtree focuses4/0 on x64 and full stored composition
passes217/0 on both widths. Explicit byte/bit-length equalities repaired an
older frame-prefix inference failure at unchanged rlimit40; this was a
proof-robustness change, not a Verus patch. Actual C callback binding and
independent model approval remain pending.
Fresh guarded development roots pass2525/0 on both widths with499 inputs and
successful native harness execution. No verifier candidate was changed.
The earlier arena root attempts were rejected by the runner-change guard
and are not accepted receipts; the fresh allocator development receipts do
not promote the latest audited2514 snapshot.
Four frozen-source focused controls per width pass: equivalent4/0 and three
expected3/1 semantic rejections covering allocation-failure status, release
base identity and successful input accounting. Final control runners exit0;
the first helper leaked an expected negative exit despite matching all proof
outcomes. This was fixed in the session-local helper, not the verifier.

Two diagnostic-path failures were observed during this development, not fixed
or accepted as proof evidence. Adding `--profile --log-dir <absolute Windows
session directory>` to the focused timeout run panicked at
`rust_verify\src\verifier.rs:1714` (`profile_file_name.exists()`), followed by a
worker panic. Separately, redundantly hiding the already-opaque
`history_prefix_cursor` produced an undeclared `fuel%...history_prefix_cursor`
AIR variable. Removing that redundant hide and retaining only the
`frame_cursor` hide verifies the loop. Session logs
`window-history-profile.log`, `nonempty-window-recycled-stream-x64-hidden.log`
and `nonempty-window-recycled-stream-x64-frame-hidden.log` preserve these
observations. These need isolated upstream reproducers; they do not justify
changing a frozen qualification candidate while its controls run.
The following runtime-metadata-preserving I/O retirement uses the existing
canonical empty slice permission and checked borrow release, not a verifier
patch or fabricated nonempty capability. Reader/Writer/State preserve raw
metadata but deliberately lack storage-access validity until replacement.
The repeated decoder/arena/allocator composition passes218/0 on both widths;
x64 permission/Writer/Reader modules pass17/0,37/0,39/0. The failed attempt to
assert resolution of the entire prior Writer was replaced by directly checked
release and initialized-content equalities. Public-call native tests pass3
per width, with strict lint/format. The new helpers have scoped non-test
dead-code expectations because public entry/return integration is still open.
No existing runtime entry point was changed to use them.
Fresh guarded unrestricted roots pass2530/0 on both widths with499 inputs
and successful native harness execution. The verifier candidate and trust
boundary remain unchanged; these development receipts do not supersede the
fully audited2514 snapshot.
Six frozen-source focused controls per width pass: equivalent1/0, four0/1
semantic rejections covering lost metadata and dormant storage access, and
one1/1 rejection for the final-buffer cursor. Initial control setup used
`--verify-module` with `--verify-function`; the verifier correctly requires
`--verify-only-module` for that combination. Corrected final runners exit0.
This is a control-helper correction, not a verifier defect.
Probe setup initially rejected combining `--no-cheating` with `--verify-module`;
the unrestricted replay also requires the frozen target's `VERUS_ROOT`
tool-libraries directory rather than the default host vstd. Neither diagnostic
is a semantic proof result.
Subsequent canonical frame/history lemmas replace the complete-buffer State
client's manual frame loop with one production-controller call and pass163/0
parent composition per width. The first header interpretation needed the
explicit `input_bits(body).skip(0) == input_bits(body)` identity used by the
existing emitted-body lemma. Strengthening non-fixed table preservation
initially exhausted the controller-loop rlimit; stating the direct table frame
on `advance_block_type` resolves it at the same limit. These are proof
decomposition fixes, not verifier patches. No native behavior or trust changes.
The following `finish_stored_control` helper shares raw terminal completion
between the actual outer dispatcher and proof clients, leaving wrapped and
non-Check continuations unchanged. Composition passes164/0 per width and
native189 inflater/16 traced-release stored/12 C API tests pass per width,
plus quality checks. No verifier-side change or additional trust is needed.

## Repository focus-runner isolation (not a Verus patch)

On November25, concurrent `focus-writer-owner.ps1` calls with different
module/function selectors raced on `verus\target\writer-owner-dev\lib.rs`.
A Window-client check consequently reported its requested module missing
after another selector rewrote the root. This was a local harness race,
not a verifier semantic rejection or a new Verus frontend limitation.

The runner now generates a separate root and Cargo manifest for each
module/function/owner/probe/target/candidate-root selection, with an explicit
candidate-vstd path. Concurrent checks select the correct modules: the
x86 dictionary-copy method verifies1/0, and the x64 chronological-history
client verifies2/0 after its ordinary destination-frame proof is supplied.
The generated development crates are not accepted evidence snapshots;
unrestricted qualification still uses frozen sources and exact tool pins.
No candidate source or trusted contract changed for this harness repair.

The subsequent chunk-schedule, typed payload and zlib-header reader work
also adds no Verus patch or trusted primitive. It composes existing checked
leaf contracts with the permission-bearing reader. The header cache proof
needed explicit applications of the existing empty-cache lemma on success;
the initial failed cache postconditions were proof-development failures,
not a verifier limitation. These local developments do not close the native
slice-to-permission bridge or the callback/API ownership boundary. The
dynamic-table reader continuation likewise needs no trusted change; its
audited2072/0 roots/pins and six controls per width remain same-source
conditional owner proofs, not evidence that the trusted-model review is done.

Reset-keep and dictionary installation likewise add no candidate patch or
trusted contract. The dictionary successor has audited2077/0 roots/pins on
both widths, with eight controls per width. A reset equivalent-control probe
did expose a local proof-engine limitation: `assert(!0usize == usize::MAX)
by (bit_vector)` rejects `IntegerTypeBound(UnsignedMax)` rather than translating
the architecture-dependent bound. The original unassisted expression also
fails its sentinel postcondition. Diagnostics are retained under
`verus\evidence\2026-11-25-reset-keep\controls-{qualified,reviewed}-{x64,x86}`.
The corrected positive control uses `usize::MAX - 0`; production code and
the checked sentinel contract are unchanged. This workaround is not an
upstream verifier fix, a semantic-negative result, or a new soundness claim.

The encoder Window continuation also reuses the same sixteen-file candidate.
Its shared/mutable storage borrows, allocation-permission recovery and native
sliding adapter require no new trusted primitive or verifier patch. Focused
client development needed an explicit constant-shift lemma and quantified
instantiations connecting initialized `MemContents` cells to byte values.
These were missing client proofs, not frontend failures. The raw external-input
copy remains outside the checked owner: no immutable Rust slice or ownership
permission is inferred from that source pointer.

The November27 capability-bearing raw-copy probe confirms that the unchanged
candidate rejects `core::ptr::copy_nonoverlapping` on both Windows widths,
even with explicit canonical initialized-source and mutable-destination
permissions. Evidence: `verus\evidence\2026-11-27-raw-input-copy-boundary`.
This is a demonstrated missing operation contract, not a reason to infer
permissions from addresses or to materialize an external-input Rust slice.
No blanket assumed specification was added. A future contribution must
separately justify nonoverlap, initialization, provenance and source stability;
external capability acquisition remains an independent API obligation.
Meanwhile the arbitrary finite output-schedule progress proof focuses2/0 on
each width using only existing primitives and a checked recursive supply model.
Its unrestricted roots/pins pass2292/0 per width with34 guarded native records;
all ten full controls per width and the audit pass. The separate input-settlement extraction also adds
no verifier patch or trust: the actual pointer is `*mut u8`, corrected from the
const-pointer development prototype after a native integration type error.
The actual-type module/client focus3/0 and1/0 per width and native178/176 pass.

The following SymBuf initialization join likewise reuses the candidate without
new trust. Its native initialization path now uses `MaybeUninit<u8>` instead
of materializing an initialized byte slice before its first zero fill. This is
a zlib-rs initialization repair, not a Verus patch. Pointer `.cast()` was
unsupported in the new body; the equivalent existing-style `as *mut
MaybeUninit<u8>` cast verifies without an added specification. A first
idempotence proof also needed the owner's checked storage-length fact before
comparing the two initialized sequences.

The subsequent literal and match-tally owner adapters likewise need no new
trusted API or verifier change. The arbitrary literal-block client needed an
explicit extensional equality between an array's view and its mutable full
slice before passing the frequency-sum invariant to the next call. The native
code and existing frequency contract were not weakened. Match-counter
saturation, little-endian writes and mixed-token release compose through the
same borrowed storage permission. Use the existing
`slice-pointer-candidate\target-verus` build directory for these checks: the
older default build does not export the already-required `slice_uninit_ref`;
its name-resolution failure is a mismatched-tool run, not a proof rejection.
SymBuf cloning also reuses the already-reviewed local pattern from inflater
Window cloning: shared and mutable `MaybeUninit` views plus `copy_from_slice`.
It adds no trusted rule and preserves partially initialized storage without
claiming a fully initialized byte borrow.

On November26, an equivalent clone-capacity mutation (`len + 0`) exposed a
proof-stability gap in the initialization-equivalence postcondition. Explicitly
relating the destination permission's copied contents and initialization
predicate to the source before owner construction makes that exact focused
mutation pass. This adds checked proof steps only: no verifier patch,
assumption, contract weakening or native behavior change.

The owned Huffman and RLE batch joins also add no trusted delta. They call the
existing checked token kernels with a canonical mutable slice borrow, then
explicitly equate the post-borrow byte sequence with the owner's values.
This equality prevents otherwise context-sensitive trigger failures when
lifting token validity and histograms from slices back into the owner.
Allocated Window/SymBuf clients derive input correspondence from copied
storage, rather than assuming it from a raw pointer.

Exact RLE match-counter accounting subsequently composes the existing
saturating increment contract with the distance-frequency delta; it requires
no verifier change. Native generic hash sliding also uses existing arithmetic
and slice contracts. Direct nonlinear modulo queries exhausted the resource
limit; explicit `lemma_mod_add_multiples_vanish`, `lemma_sub_mod_noop` and
`lemma_small_mod` calls solve the same obligations. Its indexed chunk-borrow
implementation avoids needing a new trusted chunk-iterator specification.
These are zlib-rs proof/implementation changes, not additional upstream Verus
fixes or evidence of independently reviewed trusted-model soundness.

The typed hash-chain owner reuses `PointsToSlice<u16>` without extending that
model. Its native-only transparent layout avoids Rust's rejection of the
extra tracked field in the proof type. Typed allocation required explicit
alignment/rounded-size reasoning before `allocate`, not a new allocation
axiom. The actual surrounding State allocation and callback binding remain
separate obligations.

The fixed hash-head owner likewise adds no trusted rule. Slice `.fill(0)`
was unsupported in this proof context; the actual clear method now uses a
checked zeroing loop, and optimized x64 code generation is identical to the
original `memset`. After clearing, the allocated client's release proof needs
`storage_values()` again to expose the current sequence length from the
opaque owner invariant. The previously exposed pre-clear length does not
describe the new sequence. This is a checked client-proof step, not a change
to raw permission recovery or the original deallocation token.

Paired hash-table insertion needs explicit correspondence between the final
borrowed slice and each owner's typed cells before exporting whole-array value
frames. The repeated-insertion client also re-exposes sequence lengths after
each mutation. Hash arithmetic uses existing wrapping multiplication and
bit-vector reasoning; the rolling mask needs an explicit `1u32 << 15 == 32768`
lemma. These are local checked proof steps, not upstream verifier changes.

The later native hash-input join also needs no verifier patch. The existing
`u32::from_le_bytes` contract returns the closed `spec_u32_from_le_bytes` model,
whose arithmetic body cannot be revealed from another crate. A useful future
vstd enhancement would be a checked public arithmetic-expansion lemma; it must
not be an assumed specification. Locally, explicit four-byte shifts/ORs and
a checked bit-vector equality establish the actual reader's arithmetic contract
without changing the candidate or adding trust.

## Hash-slide target-feature boundary (unfixed)

The November27 source trace clarifies the diagnostic: the wrapper uses ordinary
`#[target_feature]`, not a literal `#[force_target_feature]` annotation.
`Q:\src\verus\source\rust_verify\src\attributes.rs:1805` classifies the parsed
`AttributeKind::TargetFeature` as unsupported and labels it
`force_target_feature`. This is an explicit safety restriction, not merely an
unrecognized spelling. The same guard rejects its suppression attribute under
`--no-cheating`; removing the rejection alone would not prove ISA safety.
The wrapper enables AVX2, BMI2 and BMI1. Its actual detector checks all three,
despite the shorter `is_enabled_avx2_and_bmi2` name
(`zlib-rs\src\cpu_features.rs:37-61`). A sound extension needs a model of those
capabilities plus the cached detector's relationship to them, and call-site
obligations for the target-feature function. The current unconstrained detector
specifications do not establish that relationship. No candidate patch was made
during this investigation.

The later hash-slide dispatch probe encountered another, still-unfixed boundary:
the local Verus frontend rejects Rust's unsafe `force_target_feature` attribute
on the actual AVX2 wrapper. The same scalar/selection proof passes2/0 on x86.
Frozen sources, candidate hashes and the exact diagnostic are retained in
`verus\evidence\2026-11-26-hash-dispatch-boundary`; the probe edits were not
retained in production. No attribute suppression or trusted specification
was added. A future upstream design must preserve target-feature call-safety
obligations and distinguish arithmetic refinement from ISA/detection validity.

## Iterator count

### Observed problem

The newer local vstd `Iterator` trait specification omitted `count`.
The complete zlib proof root could not translate the existing optimized
`RecordIter::count` implementation. This was an unsupported trait method,
not evidence that the implementation returned an incorrect count.

### Proposed contract

For `Self: Sized`, require `obeys_prophetic_iter_laws()` and
`remaining().len() <= usize::MAX`. Ensure the result equals that modeled length.
Custom implementations must prove the inherited result contract. Do not mark
an arbitrary override compatible without checking it.

Do not assert that counting produced the discarded elements. An optimized
override can compute a count without iterating or producing those values.
The finite representable-length precondition deliberately excludes overflow;
this is not a specification of overflowing or infinite iterator behavior.

### Regression cases

- `count_bounded_sources`: generic bounded iterators, slices, an empty slice,
  and a finite range verify.
- `count_requires_laws_and_bound`: removing either premise fails at the call.
- `count_does_not_imply_production`: inferring production of all values fails.
- `count_override_must_establish_count`: an empty iterator returning one fails.

All 57 tests in the iterator suite pass. This remains a new trusted
standard-library specification: reviewers should check it against the modeled
iterator laws, specialized implementations and the Rust API semantics.

## Dynamic raw-slice permissions

### Observed problem

The existing permissioned fixed-array API can borrow `[T; N]`, but cannot
describe arbitrary caller-sized C buffers: `PointsTo<[u8]>` is rejected by
`Sized`, and direct raw-slice constructors are unsupported in the proof root.
Assuming a fixed allocation extent would not solve the original ownership task.
The original probes are retained in
`..\verus\evidence\2026-11-21-ownership-capability`.

### Proposed interface

`PointsToSlice<T>` owns a pointer/provenance and a sequence of per-element
`MemContents<T>`. It supports initialized shared/mutable subranges and mutable
`MaybeUninit<T>` subranges, with exact initialization and untouched-cell frames.
Borrow lifetimes are tied to the tracked permission borrow.

The initial interface excludes zero-sized element types. It requires a
nonnull, aligned pointer even for an empty range, an `isize::MAX` byte-size
bound, a nonwrapping endpoint and matching provenance. Single-allocation,
liveness and exclusivity are inherited from `PointsToRaw`; the arithmetic
`well_formed` predicate does not establish those properties.

### Explicit trusted delta

- A sealed tracked representation and its uninterpreted view.
- Three axioms: `from_raw`, `leak_contents`, `into_raw`.
- Three external executable bodies: `slice_ref`, `slice_mut`,
  `slice_uninit_mut`.

`from_raw` consumes raw permission and grants no initialized elements.
`leak_contents` forgets values without running destructors. `into_raw`
requires all cells to be uninitialized and returns the complete byte range.
This is a proposed extension of the trusted memory model, not a proof of
Rust's raw-slice constructors. Passing tests cannot establish its soundness.

### Shared possibly-uninitialized borrowing continuation

The later `shared-candidate` adds a fourth external body, `slice_uninit_ref`.
It accepts a shared `PointsToSlice<T>` borrow and returns a lifetime-bound
`&[MaybeUninit<T>]` with exact per-cell initialization states. It retains all
range/provenance/alignment requirements and grants neither initialization nor
mutable access. This is an additional trusted delta, not a downstream
`assume_specification` for unrestricted raw reads.

The separate build directory is
`Q:\src\verus\source\target-verus\shared-candidate\target-verus`.
Both libraries build2354/0. Five additional API fixtures bring the raw-slice
suite to17; all17, the18 raw-pointer and57 iterator tests pass. The positive
fixture covers mixed initialized/uninitialized cells, overlapping shared
views, an initialized typed prefix, an empty view, copying `MaybeUninit` cells,
and returning a generic shared `T` reference without requiring `T: Copy`.
Four semantic checks reject wrong length, offset, provenance and an unjustified
`assume_init`; three Rust checks reject mutation, reclamation and escaping
lifetimes while shared borrows are live. Both-width replays pass through
`check-pointer-cursor.ps1 -SharedUninit`; the runner's existing pointer mode
also passes against the new libraries.

The actual downstream chunk loader and allocated read/write/release caller
each focus-verify1/0 using this API. Unrestricted1937/0 roots, exact pin replays
and five audited controls per target qualify under
`..\verus\evidence\2026-11-23-shared-chunk-read` (437 inputs and2185 control-input
hashes). Review this fourth body
separately, especially generic typed-value ownership, `MaybeUninit` layout,
overlapping shared views and lifetime quantification. The original production
pin and preceding pointer-candidate artifacts have not been replaced.

### Baseline regression cases and open review questions

The 12 fixtures cover positive initialization/subrange/frame behavior, empty
ranges, compatible shared borrows, invalid bounds/provenance/alignment/size,
null empty ranges, revoked initialization, overlapping mutable borrows,
shared-versus-mutable aliasing, reclaiming/reusing borrowed permissions and
escaping permission lifetimes. On each Windows width, replay yields three
positive fixtures, four semantic-negative fixtures and five Rust borrow/move
rejections. Rust compiler rejections are not SMT negative proofs.

Review allocation liveness and exclusivity, provenance preservation,
initialization/destructor ownership for non-Copy types, subrange framing,
reference lifetime quantification, `MaybeUninit` layout correspondence and
empty-range requirements. Decide separately whether and how to support ZSTs,
borrowed slice-to-permission conversion, partitioning and public C-buffer
ownership. None is established by this initial interface.

The zlib `WeakSliceMut::as_slice` returns its stored lifetime rather than a
borrow of `self`; the new short-borrow API must not be presented as a drop-in
proof of that interface.

## Wrapping pointer advance

The actual `Writer::next_out` uses raw-pointer `wrapping_add`, which the
nine-file candidate rejected as unsupported. The isolated candidate extends
the existing mutable/constant `pointer_specs!` macro. For sized `T`, the
returned address is `(address + count * size_of::<T>()) mod (usize::MAX + 1)`;
the remaining pointer data, including provenance, is unchanged. The address
expression uses mathematical integers before the final bounded cast.

This adds **two trusted standard-library contracts**, not verified executable
bodies or a new memory permission. It permits computation of an out-of-bounds
pointer but does not permit reading/writing through it. It also covers
zero-sized types, unlike the separate dynamic-slice permission prototype.
The relevant primary authority is the Rust pointer `wrapping_add` documentation:
`https://doc.rust-lang.org/std/primitive.pointer.html#method.wrapping_add`.
The matching Rust1.100.0 implementation authority is pinned to commit
`0ef1bc386059596dada8fb65b50425aab2ea637a`; its source URL/hash and the compiler
identity are recorded in the final evidence's `build-inputs` directory.
Reviewers should independently check unsigned element scaling, conversion to
signed offsets in Rust's implementation, address wrap on each pointer width,
zero-sized elements and provenance preservation. Logical pointer equality
must not be confused with runtime address comparison.

New regression cases cover both pointer mutabilities, byte and larger-element
steps, address/scaling overflow, zero offset and zero-sized types. Three
negative cases reject wrong element scaling, equating pointers with distinct
provenance, and accessing an advanced pointer with the original cell's
permission. A native fixture compares computed addresses with wrapping
integer arithmetic without dereferencing any synthetic pointer.

The18 raw-pointer tests,12 raw-slice tests and57 iterator tests pass. Both-width
no-admission API replays verify5 positive functions and reject the three
negative fixtures semantically. The native fixture also passes on both widths.
An initial redundant `global layout` declaration in one negative test was
replaced with the existing primitive-layout broadcast axioms so the replay
can run with `--no-cheating`. Earlier failed fixture/probe runs are retained,
not counted as successful evidence.

The libraries were built in the separate directory
`Q:\src\verus\source\target-verus\pointer-candidate\target-verus`; both builds
pass2354/0. The earlier nine-file candidate's artifacts were not replaced.
Use `-BuildDirectory` with the experimental focus/full runners and
`-PointerCursor` for eleven-file full-run pinning. Focus cache identities now
include the imported vstd hash as well as selector, driver and solver hashes.
API/build evidence is under `..\verus\evidence\2026-11-23-pointer-cursor`;
final pin/control qualification is ongoing under
`..\verus\evidence\2026-11-23-pointer-cursor-final`.

To reproduce the isolated library/test builds from `Q:\src\verus\source`,
first stage the existing repaired `verus.exe`, `rust_verify.exe`,
`cargo-verus.exe`, `libvstd.rlib`, `vstd.vir`, `libverus_builtin.rlib` and the
two macro DLLs into a **new** candidate `target-verus\release` directory.
Keep the existing accepted tool directory untouched. With the recorded solver:

```powershell
$root = 'Q:\src\verus\source\target-verus\pointer-candidate'
$build = Join-Path $root 'target-verus'
$env:RUSTUP_TOOLCHAIN = '1.100.0-x86_64-pc-windows-msvc'
$env:VERUS_ROOT = Join-Path $build 'release'
$env:CARGO_BUILD_BUILD_DIR = $build
$env:CARGO_BUILD_JOBS = '2'
& "$env:VERUS_ROOT\cargo-verus.exe" build --release --offline --manifest-path vstd\Cargo.toml --target-dir $build
& "$env:VERUS_ROOT\cargo-verus.exe" build --release --offline --manifest-path vstd\Cargo.toml --target-dir $build --target i686-pc-windows-msvc
$env:CARGO_BUILD_BUILD_DIR = Join-Path $root 'target-tests'
$env:VERUS_KEEP_TEST_DIR = '1'
cargo test --release --locked --offline --target-dir $env:CARGO_BUILD_BUILD_DIR -p rust_verify_test --test raw_ptrs --test raw_slices --test iterators -- --test-threads=2
```

Set both Cargo target/build directories: this checkout's Cargo configuration
specifies both, and changing only one does not isolate all outputs.
`check-pointer-cursor.ps1` replays the retained `target-tests\release\test_inputs`
fixtures with each target library and `--no-cheating`, recording source/tool/
log hashes and the intended semantic diagnostics.

## Cargo focus cache integrity

### Reproduction and cause

With one target directory, focus on a passing `good` module, then on a `bad`
module containing `assert(false)`. The unmodified driver returned success and
replayed the cached `good` output. A fresh directory correctly rejected `bad`.
Original logs and hashes are retained as `cache-{good,bad-reused,bad-fresh}.log`
and `cache-repro.json` under `..\verus\evidence\2026-11-23-writer-owner`.

The first compiler session correctly registers the driver selector environment
variables and imported proof files. The subsequent ghost-erased compilation
rewrites the same Cargo dep-info without them. Ghost-only source files can
likewise disappear from that session's source map. This is a cache-evidence
integrity defect, not an accepted proof of the failing assertion.

### Local repair and regression

Capture the verification session's environment dependencies, explicit file
dependencies and local source-map files after transitive imports and dep-info
generation. Transfer this owned snapshot into the erased compiler's
`track_state` callback. Its final dep-info retains the verification inputs as
well as the executable compilation's own dependencies. No new trusted axiom,
external body or relaxed verification option is introduced.

`cargo_focus_invalidates_verification_inputs` uses the same Cargo target for
successive module selectors, function selectors and an edit to a module behind
`cfg(verus_keep_ghost_body)`. Each intended failure must report an assertion
failure, not just an arbitrary nonzero exit. The test reproduces stale success
against the old driver and passes after rebuilding. Its fixture creates a
local-vstd manifest directly; the initial attempt using `cargo verus new`
failed because this local version has no registered toolchain manifest.
That setup failure is retained separately and is not the regression evidence.

The repaired driver also passes57 iterator and12 raw-slice tests. Logs are
`cache-regression-before-fixture-fixed.log`, `cache-regression-after.log`,
`cache-driver-{check,build,vstd-regressions}.log` in the same evidence directory.
The original executables are retained in `pre-cache-fix-tools`, with hashes.
Use a fresh target directory when adopting the repair: old cached results
lack the dependencies needed to invalidate themselves.

Fresh unrestricted replays of the identical434-input Writer root pass1908/0
on both widths with native execution. Records and a source/tool/log identity
audit are in `..\verus\evidence\2026-11-23-focus-cache-fix`. These records
snapshot all nine candidate source files. The repaired `rust_verify.exe`
SHA-256 is `44C452C6797AFDB85C514C9F3EC9BD494AE9EC1FCA4148F6F01078FC8EA9FC2F`.
The original five-file pins intentionally do not match this new tool; use
the new target-specific accepted record for `-CandidatePin`.

Reproduce the regression from `Q:\src\verus\source` after the build below:

```powershell
cargo test --release --locked -p rust_verify_test --test cargo cargo_focus_invalidates_verification_inputs -- --exact --nocapture
```

Independent upstream review should check the two-pass lifetime of dependency
tracking, direct/transitive proof imports and ghost-only files on supported
platforms. These local Windows results are not cross-platform qualification.

## Downstream changes, not Verus fixes

The length-table proof in `proofs\huffman.rs` and
`zlib-rs\src\inflate\inftrees\entries.rs` was made inductive: a four-symbol
length-base recurrence and recursive table-entry lemma replace fragile
capacity unfolding. Executable tables and public preconditions did not change.
This is proof maintenance, not an established verifier defect.

A default-resource run reached 1887/1 when `dynamic_stream::emit` exhausted
its solver budget. Recorded `--rlimit 40` discharges the obligation without
selection, admissions or weaker contracts. This is a resource setting, not a
solver correctness fix.

The downstream control runner leaked the expected negative-test exit code
after correctly classifying all cases. It now exits successfully only after
all classifications and post-run tool identities pass. This harness defect
does not belong in a Verus PR.

The November23 actual Writer extraction and proof consumer belong to zlib-rs,
not Verus. Its unrestricted roots pass1908/0 on both Windows widths with
native execution. Each target's six controls include one equivalent, three
semantic rejections and two borrow/lifetime rejections;434 source inputs and
2604 control hashes reconcile. The actual constructors/prefix/literal/stored
copy and permission recovery are checked, but C ingress, other Writer methods
and State/Window ownership are not. The focused runner salts its target
directory with selector, driver and solver identities, including during
migration away from the defective driver.

The subsequent native-used unpadded `Writer::copy_match_back` ownership join
passes1912/0 on both widths under the repaired driver. It composes existing RFC
match kernels and preserves the complete released storage frame; no trusted
API was added. Eight controls per target pass (one equivalent, five intended
semantic failures, two borrowing failures), with434 identical inputs and3472
control hashes reconciled. Native inflater tests pass129 per width. These
downstream results are retained in
`..\verus\evidence\2026-11-23-writer-match-owner`, separately from the Verus
regressions and intermediate1908/0 replay.

The actual Window ownership continuation also adds no trusted API. Its
constructor, prefix borrow, clear and checksum-free append compose the existing
slice model and circular-history kernels. The1923/0 roots and seven controls
per target are audited (436 inputs,3052 control-input hashes). Actual pointer
getters and consuming `into_raw_parts` then reach1926/0 on both widths, with
native execution and130 native inflater tests per width. Its five controls per
target pass and reconcile2180 control-input hashes. These downstream tranches are retained under
`..\verus\evidence\2026-11-23-window-owner` and
`..\verus\evidence\2026-11-23-window-release`.
The subsequent actual `set_have` contract and initialized-prefix lemma are
also downstream proofs, not new Verus assumptions. They qualify1928/0 on both
widths with four controls per target and1744 reconciled control-input hashes
under `..\verus\evidence\2026-11-23-window-set-have`.

The pointer-cursor probe in the Window-release evidence rejects raw pointer
`wrapping_add` as unsupported. The explicitly isolated extension above resolves
that capability gap. Actual `Writer::next_out` now derives its exact bounded
cursor and unchanged owner frame, with2/0 function focus and2/0 allocated-caller
focus. Its redundant same-type `.cast()` was removed instead of adding another
trusted method specification. Final unrestricted roots and target-specific
eleven-file pin replays pass1930/0 on both widths, with native execution.
Five controls per target pass, including the paired caller rejection;
the audit reconciles436 input hashes and2180 control-input hashes per width.
Final evidence is in `..\verus\evidence\2026-11-23-pointer-cursor-final`.

A separate downstream evidence-runner defect surfaced when the shared Git
executable became temporarily unavailable: proof/native runs succeeded, but
unchecked final Git queries wrote an empty revision and false clean-state
claim. Those records are retained as incomplete, and fresh setter qualification
was rerun after using a session-local portable Git. The runner now checks both
Git queries, compares pre/post revisions, rejects candidate-source/runner drift
and returns explicit success only after all checks. Five Git-state regressions
pass. This is a downstream harness repair, not a Verus compiler change.

The cursor's paired implementation/contract control also exposed a downstream
diagnostic expectation error. Its native `assert!` is translated to a panic
call with a false precondition, so the intended caller rejection is
`precondition not satisfied`, not the proof-language `assertion failed`.
Both widths rejected at `writer_owner_cases.rs`; the harness initially refused
to accept those records. The expected literal diagnostic was corrected in the
runner and independent evidence auditor without relaxing rejection checks.
The initial incomplete controls are retained separately.

The subsequent Window initialization repair is likewise downstream, not a new
Verus primitive. The actual native constructor path now calls a method that
borrows `MaybeUninit` storage and uses the existing checked fill kernel before
any full typed byte-slice borrow. The proof caller no longer supplies
initialization only in fixture setup. This demonstrates why the initialization
premise in the proposed raw-slice API must not be weakened to admit native
callers: a real missing initialization write was exposed by that premise.
See B12 in `bug-findings.md` and the separate qualification record in
`verification-results.md`:1931/0 unrestricted roots and exact pin replays on
both widths, with five audited controls per width and131 native inflater tests
per width. No additional trusted primitive was introduced. C allocator permission ingress and State induction
are still outside this checked boundary.

## Reproduction and retained evidence

The subsequent nonaliasing Window-to-Writer fallback also needs no new trusted
API. It composes the already checked Window prefix borrow and Writer stored
copy, with an explicit nontruncation capacity check. Its two-allocation caller
checks copied bytes, source/output frames and permission recovery. Focus
passes1/0 for the owner and2/0 for the caller; native tests pass133 per width.
Full qualification reaches1934/0 with exact pin replays and six audited controls
per width (437 inputs and2622 control-input hashes).
The aliased `inflateBack` path is not routed through this helper.

The following partial-chunk store uses the same dynamic slice API with a
mutable `Tracked<PointsToSlice<u8>>` container, including exact `MemContents`
updates for possibly uninitialized cells and untouched outside ranges.
The actual store and allocation/release caller each focus-verify1/0 without a
new trusted declaration. This supports a downstream correction to the plan's
unused-output frame: the final partial chunk no longer overwrites unpublished
output bytes. Unrestricted roots and exact pin replays pass1936/0 on both
widths, with five audited controls per target (437 inputs and2185 control-input
hashes). A following downstream change reuses that adapter for full-width
stores at `count = N`; it also qualifies1936/0 with exact replays and five
audited controls per width. Raw loop ownership and
dispatch are not thereby proved.

The shared padded-load capability probe is retained under
`..\verus\evidence\2026-11-23-shared-chunk-read`: the candidate rejects the
actual `core::ptr::read_unaligned` operation as unsupported. This is not a
semantic counterexample. No downstream `assume_specification` was added in
response. A shared Window cannot be represented by an exclusive mutable-slice
borrow, nor can padding be assumed initialized merely to use `slice_ref`.
The shared possibly-uninitialized borrowing continuation above supplies the
bounded alternative in a separate candidate, with its extra trust explicit.

The accepted follow-up is under
`..\verus\evidence\2026-11-22-local-blocker-fixes`.
`full-x64` and `full-x86` retain five-file source snapshots in `verus-change`,
exact verifier/vstd/macro and solver hashes, 431 frozen source inputs and logs.
`build-inputs` retains the toolchain file, both dependency locks and vstd
manifest. Preserve the candidate hashes when reconstructing the checkout.

With the recorded Z3 4.16.0 executable in `VERUS_Z3_PATH`, from
`Q:\src\verus\source`:

```powershell
cargo build --release --locked -p rust_verify -p verus -p cargo-verus
.\target-verus\release\cargo-verus.exe build --release --offline --manifest-path vstd\Cargo.toml
.\target-verus\release\cargo-verus.exe build --release --offline --manifest-path vstd\Cargo.toml --target i686-pc-windows-msvc
$env:VERUS_KEEP_TEST_DIR = '1'
cargo test --release --locked -p rust_verify_test --test iterators --test raw_slices -- --test-threads=2
```

The recorded toolchain is Rust 1.100.0, including its Windows i686 standard
library. Follow the checkout's `BUILD.md` for a clean bootstrap; these commands
describe the already bootstrapped local checkout, not a fresh-machine installer.
Use `rustfmt` for the Rust test files and `verusfmt` for vstd.

From the zlib checkout, use `verify-slice-writer.ps1 -CandidatePin` with the
target-specific `full-x64\results.json` or `full-x86\results.json`.
Specify `-VerusRoot`, the recorded `-Solver`, a new `-EvidenceDirectory`,
and `-Target i686-pc-windows-msvc` for x86. Omit `-Focused` and `-ConsumerOnly`
for unrestricted acceptance.

Observed follow-up:

| Check | Result |
|---|---|
| Matching vstd rebuild, each width |2354/0; trusted bodies are still trusted |
| Unrestricted proof root plus consumer, each width |1888/0, `--no-cheating`, native execution passes |
| Full pin-checked replay, each width |1888/0 and native execution pass |
| Selected controls, each width |One equivalent1888/0, two intended semantic rejections1887/1 |
| Native inflater table tests, each width |49 pass |
| Iterator suite / raw-slice suite |57 /12 tests pass |
| Invalid pin |Changed solver hash rejected before evidence creation |

`audit-blocker-evidence.ps1` reconciles the accepted roots and replays,
431 input identities and 1293 control-input hashes per target. The original
production Cargo pin is unchanged. Earlier failures and the focused smoke
check remain separately labeled; they are not unrestricted acceptances.

## Runtime-dispatch follow-up capability boundary

The downstream padded match and Window joins add no new trusted primitives.
The Window's new shared permission accessor is checked Rust/Verus code using
the existing owner; it does not mint another allocation permission. The
1944/0 match tranche has audited roots, exact pins and six controls per target.
The following Window tranche qualifies1948/0 roots and exact pins with six
audited controls per target after strengthening pointer arithmetic exposed by
its first paired control. The initial1946/0 roots remain retained, but their
mixed control failure is not accepted. The extra two queries are proof
stabilization, not additional production coverage or trusted declarations.

The next probe, `verus\experiments\cpu_dispatch_probe.rs`, tests operations
actually used in `zlib-rs\src\cpu_features.rs`. On both Windows widths,
`std::is_x86_feature_detected!("sse")` is rejected at the internal
`std_detect::detect::arch::x86::__is_feature_detected::sse` call. A separate
relaxed `AtomicU32::load` probe passes1/0. That is only an operation-support
check, not a feature-cache or ISA theorem.

That capability probe introduced no additional `assume_specification`. A future upstream
contribution must distinguish an unconstrained detection result used solely
to choose a byte-copy width from a feature guarantee authorizing instructions.
It must also account for the actual detection/cache implementation and
platform scope; accepting a boolean call alone cannot justify ISA safety.
Evidence and the separately retained invalid Cargo argument-order invocation
are under `verus\evidence\2026-11-23-cpu-dispatch-capability`.

### Isolated unconstrained detector candidate

The continuation adds four `assume_specification` declarations for
`std_detect::detect::__is_feature_detected::{sse,avx2,bmi1,bmi2}`. They have
no preconditions or postconditions: a call returns an arbitrary boolean.
They assert neither feature availability nor repeatability, and do not
authorize target-feature instructions. The corresponding internal Rust
crate/feature and vstd module are gated on Verus, std, and x86/x86-64.
The pinned compiler resolves these exported internal paths; this is a
compiler-version-sensitive interface, not a stable public Rust API.

The isolated build directory is
`Q:\src\verus\source\target-verus\dispatch-candidate\target-verus`.
Existing pointer/shared candidate artifacts were not replaced. Both-width
vstd builds pass2354/0. Four upstream-style regressions pass, and their
retained fixtures replay on both Windows widths with `--no-cheating`:
width selection passes1/0, while asserting AVX2, denying AVX2, and claiming
repeatability each fail0/1 with the intended assertion diagnostic.

The first test invocation accidentally omitted vstd: this harness imports
it only when the fixture references `vstd::` or explicitly requests `"vstd"`.
All four tests consequently failed on unsupported detector calls, not on
their intended obligations. The tests now explicitly request
`["vstd", "--no-cheating"]`; the failed log is retained separately as
`arch-tests.log`, not counted as negative-control evidence.
Successful tests are in `arch-tests-vstd.log`; both-width replay records
are in `api-replay\results.json`, all under
`verus\evidence\2026-11-23-cpu-dispatch-continuation`.

Use the isolated build/test recipe above with `dispatch-candidate` as the
root and `--test arch`. The replay runner accepts `-CpuDispatch`.
The original SSE capability probe now focus-verifies1/0 on both widths.
The actual native SSE/AVX2-with-BMI/cache bodies and feature constants
focus-verify5/0 on both widths. These bodies need no assumption about a
loaded cache value: every branch selects a width whose byte-copy contract
is independently valid.

The actual Writer public, explicit-feature and runtime dispatch methods
for matches and Window copies now reside in its verified owner. Their
contracts preserve bytes, initialization, count, pointer and unused tail
for every detector result. The Window contract explicitly requires up to
32 bytes of source padding for a nonempty copy; allocated callers establish
it from the existing 64-byte padded allocation. No new caller premise is
silently imposed on the still-unverified enclosing State. This is not a
theorem about CRC/Adler dispatch, SIMD instructions, other architectures,
or the aliased `inflateBack` path.

The complete std-enabled experimental root and exact fourteen-file pins
pass1959/0 on both widths with native consumer execution. Keep this
candidate separate from production qualification: independent review of
these contracts and the preceding memory-model extensions remains required.
Six full-context controls per target are audited under
`verus\evidence\2026-11-23-writer-dispatch`; four semantic mutations fail
exactly1958/1 and a paired body/contract no-op is rejected by its caller.
The checkout's cargo-make wrapper is not installed. Its four formatting
task components were executed directly and pass; see
`verus-format-components.log` in the continuation evidence directory.

The subsequent Window-clone tranche reuses this same fourteen-file tool
candidate without another trusted addition. Actual cloning uses the existing
shared/mutable uninitialized slice borrows; its initialization/contents and
metadata contract is checked, not assumed. Roots and exact pins qualify1961/0
on both widths with six audited controls each under
`verus\evidence\2026-11-23-window-clone`. This provides another client of the
proposed slice API, not an independent proof of that API's soundness.

## Mutable slice pointer shape and empty owners

The actual `WeakSliceMut::empty` obtains its pointer from `&mut []`.
The preceding candidate rejected `[T]::as_mut_ptr` as unsupported on both
Windows widths. The isolated `slice-pointer-candidate` adds one trusted
standard-library specification: the result is nonnull, aligned for `T`,
and the slice's values are unchanged. It gives no allocation permission,
element contents, fixed address, allocation identity or repeatability.
The shape contract applies to empty slices and zero-sized element types;
the separate dynamic permission API still excludes zero-sized elements.

Primary authorities are Rust's `[T]::as_mut_ptr` documentation and slice
reference validity requirements:
`https://doc.rust-lang.org/std/primitive.slice.html#method.as_mut_ptr` and
`https://doc.rust-lang.org/std/slice/fn.from_raw_parts_mut.html`.
The latter requires nonnull alignment even for zero-length slices.
Review the contract against the pinned Rust1.100.0 compiler, especially
the mutable-borrow frame. This specification is an additional trusted
boundary, not a proof of Rust reference validity.

Both-width isolated vstd builds pass2354/0. Four upstream-style tests pass:
generic pointer shape (including empty and zero-sized cases), rejection of
a null result, rejection of a fixed empty-slice address, and rejection of
nonempty ownership fabricated from an empty raw permission. Both-width
fixture replay passes2/0 for the positive case and rejects each negative
case0/1 with its intended diagnostic. Tool, fixture and log hashes reconcile.
Records are under `verus\evidence\2026-11-24-empty-owner-capability`,
including `slice-pointer-tests-final.log` and `api-replay\results.json`.
Earlier failed probes/tests are retained separately, not counted as
negative-control evidence.

Use the isolated build/test recipe above with `slice-pointer-candidate`
and `--test slice_pointers`; replay uses
`check-pointer-cursor.ps1 -SlicePointer`. The new build directory is
`Q:\src\verus\source\target-verus\slice-pointer-candidate\target-verus`.
Previous candidates and the production pin are unchanged.

The November25 persistent-reader, parser, chunk-schedule and typed payload
continuations need no further trusted extension. They carry explicit shared
`PointsToSlice` resources into the actual reader adapters. This must not be
confused with proving the native `BitReader::new(&[u8])` boundary: the current
`raw_slice::slice_ref` postcondition exposes the borrowed values, not an inverse
conversion from a Rust slice to its allocation permission. The pointer-shape
specification above likewise supplies no stable identity or ownership. A
nonempty constructor/API join still needs an explicit, reviewed resource and
aliasing bridge; equality of slice values alone is not that bridge.
The formatting replay initially lacked `verusfmt` on PATH. After installing
verusfmt0.7.4 into this session's private tools directory, all four existing
formatting task components pass; see `verus-format-components-final.log`.
The missing-tool log and installation log are retained. No global installation
or source-format rewrite was performed.

Downstream, `weak_slice::empty_permission` is a checked proof, not another
axiom. It converts `PointsToRaw::empty` with the supplied pointer's provenance
into a zero-cell permission. The `u8` alignment fact must be imported with
`broadcast use vstd::layout::align_of_u8`; directly calling that zero-argument
broadcast lemma was rejected. The corrected probe verifies1/0 on both widths.

The actual empty WeakSlice, Window and zero-capacity Writer constructors
now use that permission. The Writer contract deliberately requires an empty
input slice: this does not verify its nonempty native callers. The empty
Window/Writer caller checks initialization, append/clear, exact zero-output
stored-copy accounting and permission recovery. It consumes no nonempty
allocation and requires no fixed empty-pointer address. Focused modules
pass8/0,19/0,33/0 and5/0 respectively on both widths.
Unrestricted roots and exact sixteen-file candidate pins pass1966/0 on both
widths; see `verification-results.md` for the qualification controls.
Neither shape facts nor empty permissions solve nonempty Rust/C input
ingress, enclosing State invariants or aliased `inflateBack` ownership.

### Checked decoder Writer handoff: no additional trusted extension

The next downstream join extracts the actual decoder load/restore operations
into `Writer::take` and `Writer::restore`, used by both slow and fast paths.
`core::mem::replace` is unsupported by this candidate, but the existing
`core::mem::swap` specification in `vstd\std_specs\core.rs` suffices.
Take constructs the same empty placeholder, swaps it with the active Writer,
and proves that the returned owner is exactly the original owner. Restore
requires an empty placeholder, proves its permission's release frame, and
preserves the complete replacement owner. No new trusted declaration or
Verus source/artifact change was needed.

The two-handoff allocation/release caller composes exact bytes, output cursor,
capacity and untouched suffix, including zero remaining space. Each method
and the caller focus-verify1/0 on both widths. The first caller needed explicit
storage lengths and existing `lemma_seq_skip_of_skip` facts to compose suffix
frames; its original failed assertion is retained.

One important lifetime restriction remains. Reusing the same borrowed ghost
placeholder slot across both handoffs is rejected with E0499: the current
Writer representation ties the placeholder borrow to the owner's lifetime.
The checked caller uses two distinct zero-length slots. This is a bounded
ownership composition, not a proof of arbitrary repeated State transitions.
Changing only the selector or suppressing borrow checks would not solve it.
At the1969 snapshot, connecting a reusable State still required a justified
permission-lifetime design; an owned empty permission was only a proposed
solution. The following continuation implements and checks that design for
Writer, without claiming the enclosing State theorem.

The std-enabled roots and exact sixteen-file pins pass1969/0 on both widths.
Candidate source and artifact hashes match the preceding empty-owner tranche.
Development evidence is under
`verus\evidence\2026-11-24-writer-handoff-development`; qualification records
are under `verus\evidence\2026-11-24-writer-handoff`.

### Owned empty Writer permissions: checked downstream representation

The canonical `weak_slice::SlicePermission` is a tracked enum: either a borrowed
nonempty-or-empty permission, or an owned permission whose valid extent is zero.
Its shared/mutable borrow adapters and release-frame lemma are checked proof
bodies. This adds no trusted API, axiom, external body or verifier change.
Writer uses this representation at this snapshot; Window's continuation is
described below.

An empty Writer constructs its permission by value, so take/restore no longer
borrow an externally supplied empty slot for the Writer's entire lifetime.
Nonempty raw constructors continue to borrow the original caller permission.
Release specifications expose pointer and cell-state views: for borrowed
storage they equal that original permission's future view, while owned empty
storage has no external lender. Pointer provenance, initialized values, exact
contents and the unused-output frame are retained. The stored-copy proof
explicitly establishes unchanged empty views before applying the release frame.

The actual allocated Writer caller now verifies repeated take/restore for any
`usize` count, preserving the complete original owner and recovering the
allocation permission before deallocation. Its function/loop focus result is2/0.
The existing two-copy handoff caller no longer needs distinct empty slots.
All35 Writer checks and11 Writer-caller checks pass focused verification on
x86, as do11 WeakSlice/helper and5 Window-caller checks.

The initial isolated representation probe focus-verified8/0 on both widths.
After moving the helper into native-used source, the probe imports that same
canonical helper rather than retaining a duplicate. Its unrestricted
`--no-cheating` replay passes16/0 on each width, with source snapshots and
replay identities under
`verus\evidence\2026-11-24-owned-empty-capability\canonical-results.json`.
The full std-enabled root and exact sixteen-file pins pass1974/0 on both
widths; qualification records are under
`verus\evidence\2026-11-24-owned-empty-reuse`.

This resolves Writer's specific placeholder-reuse barrier, not arbitrary
State/Window ownership, nonempty slice ingress, allocation callbacks or full
stream induction. Native `Writer::new` on a nonempty Rust slice remains outside
its currently checked zero-capacity contract.

### Owned-empty Window and teardown continuation

The actual Window now uses the same canonical checked `SlicePermission`.
`Window::empty` owns its empty resource without borrowing an external slot;
raw construction and cloning retain their caller's borrowed permission.
Its release frame exposes the exact pointer and cell-state view, as Writer's
does. Initialization and append explicitly prove that an owned-empty
permission's view is unchanged; they cannot manufacture nonempty ownership.

The checked `Window::take` returns the complete original owner and replaces it
with a valid empty Window. Actual `inflate::end` now uses
`stream.state.window.take().into_raw_parts()` before freeing the allocation.
This proves the leaf operations used there, not the surrounding end function.
The allocated append/clear/release caller checks arbitrary-count handoffs,
preserving all metadata and storage, then recovers the original permission
for deallocation. The native regression covers zero-size history, partial and
wrapped history, repeated handoffs, pointer identity, padding and canaries.

Development used `cargo verus focus`: Window20/0, Window callers6/0 and
dependent Writer35/0. Fresh unrestricted roots and exact sixteen-file pins
pass1976/0 on both Windows widths. Candidate source and tool hashes match the
preceding1974 snapshot; there is no additional trusted API or verifier change.
All14 distinct guarded native/quality commands pass, including142 inflater
tests and eight selected C API tests per width; the existing large-stream
sync test remains ignored. Evidence is under
`verus\evidence\2026-11-24-window-owned-empty` and focused development logs
are under `verus\evidence\2026-11-24-window-owned-empty-development`.

Seven controls per target are audited, reconciling437 proof inputs and3059
control-input hashes each. The equivalent control passes; four method/caller
mutations fail1975/1, the injected nonempty-owned-empty query fails1976/1,
and a live-prefix borrow prevents taking the owner. The paired cursor
implementation/contract mutation is rejected by the repeated-handoff invariant,
not by an unrelated method failure. Native control-flow records are under
`native-control-flow-only`; `native-control-flow` contains a redundant suite run.

The initialization ownership boundary is still unproved: `inflate::init`
allocates one block, partitions State and Window subranges, stores the State
and publishes its pointer. The Window's nonempty permission remains borrowed;
this continuation does not establish an escaping owner for that allocation,
callback ownership or later reconstruction of the whole deallocation resource.
Actual State construction/transition invariants, nonempty Rust/C ingress,
`inflateBack` aliasing and stream induction remain separate obligations.

### Native allocation-layout prerequisite

`zlib-rs\src\inflate\allocation_layout.rs` is checked same-source executable
arithmetic used by the real `InflateAllocOffsets::new`, `init` and `copy`.
There is no new Verus/vstd API, axiom, external body or candidate modification.
The layout's positive rounded size is bounded by `isize::MAX`, not merely
`usize::MAX`; its State/Window ranges and leading alignment slack are proved.
Native compile-time assertions connect the real State size/alignment and Window
capacity to the generic helper. Function-selector focus passes1/0 per helper;
module-selector focus passes5/0 on both Windows widths, including all three
constant initializer checks.

The initial module check exposed an important focus limitation: successful
function selection had not checked the constant initializer obligations.
The `(1 << 15) + 64` initializer left the shift's arithmetic bound opaque to
the SMT arithmetic check. Writing the identical `32768 + 64` constant removed
that obstacle without assumptions or new trust; native compilation checks it
against `(1 << MAX_WBITS) + 64`. Development failures and final module checks
are retained under `verus\evidence\2026-11-24-allocation-layout-development`.

The Rust `std::alloc::Layout` contract requires representable rounded size.
That requirement is not a resource-ownership theorem: allocation identity,
provenance, initialized State storage, callback ownership, publication lifetime
and reconstruction of the whole deallocation capability remain separate.
No historical zlib authority pin changes. Independent trusted-model/normative
review remains required before promotion.

Primary-source cross-check on November24 (Rust1.100.0 documentation):
`https://doc.rust-lang.org/std/alloc/struct.Layout.html` requires the size
rounded to alignment to be at most `isize::MAX`;
`https://doc.rust-lang.org/std/ptr/index.html` distinguishes alignment and
allocation bounds from provenance, access validity and aliasing obligations.
Neither source licenses manufacturing permissions from numeric disjointness.

Qualification: unrestricted roots and exact pins pass1981/0 on Windows
x64/x86 with the unchanged sixteen-file candidate. Nine audited controls per
width retain all seven preceding controls and reject overlapping ranges and
missing alignment slack. Each target reconciles438 inputs and3942 control
hashes. All14 distinct guarded native/quality checks pass, including144 inflater
and eight selected C API tests per width; the existing large-stream sync test
remains ignored. Results, source/tool continuity, audit and native live-input
checks are under `verus\evidence\2026-11-24-allocation-layout`.

### Resource-backed allocation partition and callback limitation

The actual `init`/`copy` pointer partition now lives in
`inflate\allocation_partition.rs`. It consumes and splits a canonical
`PointsToRaw`, converts the exact typed slot with `into_typed`, converts the
exact padded Window range with the existing `from_raw`, and retains padding.
Its checked reclaim requires both data resources to be uninitialized and uses
the canonical `into_raw`/`join` operations to reconstruct the client range.
This adds no trusted API or candidate change.

The generic allocated caller exercises the real Window while a typed `T`
occupies the disjoint slot, then recovers exactly `T` and the original whole
client allocation permission for canonical deallocation. Module/caller focus
passes3/0 and1/0 on both widths. An unsupported `.add` call was replaced by
the already-specified `wrapping_add`, with checked non-wrapping address bounds.
Its diagnostic and source are retained in
`verus\evidence\2026-11-24-allocation-partition-development`.

The separate `allocation_callback_probe.rs` reproduces the exact native
`unsafe extern "C" fn(voidpf, uInt, uInt) -> voidpf` allocator shape. Function
selection through `cargo verus focus` rejects it because function-pointer types
are unsupported. The probe adds no assumption and is not imported by the
accepted root. Its source, runner and `callback-focus.log` are retained.
A typed allocator adapter can organize checked internal ownership, but cannot
establish the behavior/resources of arbitrary foreign callbacks without an
explicit reviewed boundary. The canonical global allocator's `Dealloc` token
is not an axiom about the zlib callback pair.

The client partition excludes the callback adapter's original-pointer header
and extra space. The native C path must recover and free that larger original
allocation; the Rust-special-case path uses the original size. The scoped
resource-backed caller does not prove either callback path, an escaping lender,
actual `State::new`, resource-aware `State` byte-copy, or `end`'s complete
release. These are the next concrete joins, not reasons to assume nonempty
ownership or silently weaken the full theorem. Independent review remains open.

Qualification under `verus\evidence\2026-11-24-allocation-partition` passes
1985/0 unrestricted roots and exact unchanged sixteen-file pins on both widths.
Twelve audited controls per target include the preceding nine plus overlapping
resource ranges, omitted padding during reclaim, and reclaim with a live Window
borrow. Counts: one equivalent, nine semantic and two borrow rejections;
439 inputs and5268 control-input hashes per target. All14 distinct guarded
native/quality commands pass (145 inflater and eight selected C API tests per
width; the existing large-stream test remains ignored). Final live-input and
candidate checks match the accepted snapshots. The1981 evidence is preserved.

### Callback support investigation: no new trusted or production delta

The follow-up investigated the function-pointer rejection in
`Q:\src\verus` and exercised existing mechanisms before concluding that the
actual allocator callback join remains blocked. No candidate file, public ABI,
production source or external-memory contract was changed. The accepted
sixteen-file candidate and1985/0 production-root snapshots remain unchanged.

Authoritative local implementation points, frozen with hashes under
`verus\evidence\2026-11-24-callback-alternatives\source-review`:

- `source\rust_verify\src\rust_to_vir_base.rs:1268-1305,1344` distinguishes
  statically identified `FnDef` values from rejected `FnPtr` types.
- `source\vir\src\ast.rs:286-307` distinguishes executable closures, known
  function definitions and specification functions.
- `source\rust_verify\src\rust_to_vir_expr.rs:2655-2738` translates executable
  non-static calls through a helper and collects an explicit `FnOnce` bound.
- `source\vstd\pervasive.rs:116-135` specifies that helper with `call_requires`
  and `call_ensures`, rather than treating its calls as mathematical purity.
- `source\rust_verify_test\tests\safe_api.rs:216-228` already retains a
  regression about exporting a private function with a nontrivial precondition
  as a function pointer; it currently expects the unsupported-type rejection.
- `source\vstd\raw_ptr.rs:876-982` supplies the existing canonical global
  allocation/deallocation capabilities, not a contract for arbitrary foreign
  allocation/free callbacks.

The standalone runner `verus\experiments\check-callback-alternatives.ps1`
accepts an existing qualified allocation-partition directory, solver and fresh
evidence directory. For example, with the established `$solver` path:

```powershell
& verus\experiments\check-callback-alternatives.ps1 `
  -AcceptanceDirectory "$PWD\verus\evidence\2026-11-24-allocation-partition\full-x64" `
  -Solver $solver -EvidenceDirectory "$PWD\verus\evidence\callback-replay-x64"
```

Use the corresponding `full-x86` directory and a different fresh output for
x86. `-Explore -SelectedCases resource-free-while-borrowed` is development-only;
final acceptance requires all21 cases. The runner freezes fixtures, command
arguments, generated sources/manifests/locks and output hashes, checks accepted
candidate/tool/solver/source identity, verifies unrestricted semantic counts
and rejects panics, resource-limit failures and missing intended diagnostics.
Both final suites pass. Detailed outcome counts and selected-function commands
are in `verification-results.md` and the evidence records.

Important distinctions established by the probes:

- Calling a known `unsafe extern "C"` item inside `unsafe` works after isolating
  the independently unsupported `c_void` pointee as `u8`. It remains an actual
  C-ABI item. Incorrect preconditions and a missing unsafe block reject.
- An explicitly contracted closure or a safe Rust callable wrapper around that
  known checked body works. Passing either an unsafe C item or safe C item
  directly to the Rust `FnOnce` wrapper fails E0277. Capturing an arbitrary C
  pointer in a closure still fails the original `FnPtr` rejection. Even safe
  Rust `fn` pointers remain unsupported; the problem is not an invitation to
  drop `unsafe` or silently change ABI.
- A Rust `FnOnce` factory can allocate through canonical vstd, return
  `PointsToRaw`/`Dealloc`, and pass both to its caller for checked consumption.
  Missing call premises, incorrect extent, duplicate transfer and live
  executable borrowing reject. This checked resource transport supplies no
  permission for an unknown C callback returning only an address.
- Native Rust runs the actual unsafe C pointer type; safe-pointer and Rust-ABI
  substitutions reject E0308. Calling `spec_fn` from executable code rejects.
  Thus neither a runtime ABI rewrite nor a ghost-only stand-in is an accepted
  alternative.

No one-branch type-acceptance patch was applied. A sound upstream extension
would need an executable pointer representation and call rule preserving ABI,
safety, signature/coercion, contract identity, API safety, modes, effects and
linear/borrow semantics, with reviewed regressions. Reusing the existing
`FnOnce` helper for C callbacks needs justification beyond removing the
`FnPtr` match arm; the checked alternatives demonstrate the missing trait/call
relationship. This is a source-grounded limitation of this candidate, not a
claim that future function-pointer support is impossible.

Even that extension would not discharge zlib's external-memory boundary.
`Allocator::allocate_layout`/`deallocate` need a reviewed resource contract
for the chosen callback pair and opaque state, exact success/failure/size
behavior, alignment/prefix storage, original-base recovery and matching free.
The canonical global `Dealloc` token cannot be manufactured for a foreign
allocator. The special Rust callback path and equality-based dispatch need
their own connection. State publication, a persistent Window lender and
resource-aware State copy remain subsequent native joins.

Primary-source corroboration checked on2026-11-24 (not new pinned zlib API
authority): `https://verus-lang.github.io/verus/guide/features.html`,
`https://verus-lang.github.io/verus/guide/reference-signature-fnonce.html`,
`https://verus-lang.github.io/verus/guide/exec_funs_as_values.html`.
The Rust Layout requirement remains separately documented at
`https://doc.rust-lang.org/std/alloc/struct.Layout.html`: representable rounded
size is a layout obligation, not ownership or liveness. Neither this local
source inspection nor the probes constitute independent trusted-model review.

### Conditional external allocator contracts: no new verifier trust

The downstream `verus\experiments\external-allocator` model now supplies
explicit premises on supported executable Rust callables. An allocation
result supplies both raw permission and a generic owner/context-specific
release authority; it is not just an address. The matching release callable
must accept that capability. The original base is distinct from the payload
pointer. A checked Rust witness retains prefix permission and rejoins it
before canonical release of the original allocation.

These are conditional contracts, not `assume_specification` declarations for
C callbacks, a replacement public ABI, or an assertion that foreign free
operations accept canonical `Dealloc`. The actual partition/reclaim helper
is used by the typed-value client. Both success and failure are checked;
unknown callback termination, physical freeing and external side effects
are outside this theorem. The fixed-prefix witness does not implement the
native adapter's actual header load/store.

Review status is agent-reviewed and executable/control-tested, **not
independently approved or linked to the C interface**. The detailed assumption
ledger is in `verification-results.md`. Both-width standalone roots pass22/0;
15 audited cases per width include three positives, ten semantic negatives and
two borrow/move negatives. The sixteen-file candidate is unchanged. Evidence
is under `verus\evidence\2026-11-24-external-allocator`.

The official `reference-signature-fnonce` guide supports the use of
`call_requires` and `call_ensures` for Rust callables. The zlib manual's allocator
interface passes opaque state to the allocation/free pair and reports
allocation failure through null. The live manual identifies itself as zlib1.4;
this cross-check does not replace the project's pinned normative authority,
prove a C-pointer-to-Rust-callable binding, or establish heap ownership.
No upstream contribution is needed for this conditional model itself.

### Independent native allocator-adapter geometry

The actual `allocate.rs` adapter now calls checked helpers in
`allocate\geometry.rs` for request extent and conditional header/alignment
placement. Their arithmetic establishes nonoverflow and containment without
claiming callback allocation, provenance, header memory permissions or
external-free effects. This requires no new verifier/vstd feature or axiom
and preserves the public ABI.

Both-width module focus passes3/0. Fresh unrestricted library roots and exact
unchanged candidate pins pass1988/0, with15 audited controls and440 inputs per
target. Sixteen guarded native/quality commands include the separate
`allocate::` selector:16 allocator tests,145 inflater tests and eight selected
C API tests pass per width, with the existing large-stream test still ignored.
Evidence and audited identities are under
`verus\evidence\2026-11-24-allocation-geometry`.

The separately audited22/0 conditional allocator model remains valid against
its unchanged seven source inputs. Neither its contracts nor this geometry
proof erase the current limitations of the actual allocator/API ownership
theorem. They demonstrate independent progress without pretending the
unsupported callback interface has been verified.

### Nonempty owned encoder Window: downstream solution, not a verifier patch

The later encoder continuation removes the local-lender requirement for that
Window without weakening the earlier borrowed/empty permission model.
`weak_slice\parts.rs` adds a separate generic `StoragePermission`: borrowed
storage has `Some(mut_ref_future(...))` as its release view, while owned storage
has `None`. Consequently, writes can preserve release identity without falsely
claiming that an owned permission's current contents are its immutable future.
The existing `SlicePermission` and its empty-only owned branch are unchanged.

The encoder Window's borrowed constructor now wraps its existing future in
`Some`; its release-frame theorem applies when that future exists. The new
owned constructor moves in the canonical permission. Consuming raw-parts
recovery moves the same resource out through an explicit output cell. The
unreachable borrowed branch of `StoragePermission::into_owned` discharges
`proof_from_false`'s existing false precondition from the checked owned-case
premise; it does not introduce an assumption or allocation axiom.

The first output-cell attempt used `Tracked<&mut Option<PointsToSlice<_>>>`.
Verus correctly rejected proof-mode mutation because `Option` is an exec-mode
place. Using `&mut Tracked<Option<PointsToSlice<_>>>` marks the destination as
tracked explicitly and verifies. The allocating client also needed explicit
byte alignment and exact pre/post-write content facts. Neither issue required
changing Verus. A native regression initially inferred an integer allocation
before a pointer cast; explicitly allocating `u8` storage corrected the test.

Storage helpers, encoder Window methods and return/resume/free clients focus
15/0,14/0 and7/0 respectively on both widths. A mutation replacing the owned
`None` with current contents rejects both mutable release stability and the
owned constructor's no-future contract. Duplicate capability transfer and
reclamation with a live view reject E0382 and E0505. Initial full roots pass2199/0.
Strict Clippy exposed that the two transfer entry points are not yet wired into
native State. Scoped non-test dead-code expectations document that intermediate
boundary; the strict command is unchanged and passes. The unaccepted original
attempt remains under `verus\evidence\2026-11-26-persistent-encoder-window`.
Corrected roots and exact pins qualify2199/0, with seven audited controls per
width and26 guarded native checks under
`verus\evidence\2026-11-26-persistent-encoder-window-corrected`.
This is scoped encoder storage ownership, not actual State publication,
decoder ownership, C callback binding or independent trusted-model approval.

The following downstream refinement consolidates both storage forms in the
existing production Window constructor instead of retaining a duplicate
owned-only runtime entry point. Its ghost parameter consumes `StoragePermission`;
its erased arguments and executable body stay unchanged. Verus correctly
rejected a public precondition referring to crate-private model accessors.
The initial crate-local constructor workaround is superseded: a later decoder
qualification exposed a native public API dependency (see below). Public native
visibility is preserved by making the ghost storage enum and contract accessors
public instead.

HashHead/HashChain reuse the generic representation, with exact consuming
recovery and ownership-kind preservation through actual insertions and batches.
Their proof-only release-frame lemmas use `self.permission@.release_frame()`;
attempting a tracked borrow through the spec-mode receiver was correctly
rejected. Return/resume/free clients and arbitrary finite batch requests now
focus-verify on both widths; the complete ownership-client module passes78/0.
Unrestricted roots/pins now qualify2208/0 with9 audited controls per width. These
are downstream proof/model adjustments, not new Verus patches or axioms.

The decoder Window now uses the same representation through its existing
constructor, clone and consuming raw-parts entry points. `StoragePermission::recover`
returns the owned canonical capability in `Some`, or returns `None` and settles
the borrowed future to the current contents. Without that explicit borrowed
postcondition, the caller's recovery frame correctly failed; adding the
postcondition and proving it from `release_frame` resolves the failure.
The output remains `&mut Tracked<Option<PointsToSlice<_>>>`, and the native
signature/body are unchanged after erasure. No new trusted operation was needed.
Storage/decoder Window/all-client focuses pass16/0,21/0 and87/0 on both widths.
This closes a standalone persistent decoder storage/clone witness, not actual
State or foreign-allocator binding. Corrected unrestricted roots/pins qualify2218/0
with eight audited controls per width and26 guarded native checks.

The first decoder qualification passed2218/0 roots/pins but failed native C API
compilation: `inflate.rs:71` publicly re-exports `Window`, and
`libz-rs-sys\src\lib.rs:726` calls `Window::from_raw_parts` for inflateBack.
Restoring public decoder constructor/clone and encoder constructor visibility,
while publicly exposing only the ghost `StoragePermission` and its `current`,
`owned`, and `released` accessors, preserves the API without weakening contracts.
Both-width C API tests pass3/0 and strict Clippy passes. The unaccepted native
failure is retained; corrected qualification uses a fresh snapshot. This is a
downstream integration fix, not a Verus defect or an upstream patch candidate.

SymBuf now reuses the same generic permission representation. Its initialization,
tally and batch contracts preserve ownership kind; clone and consuming recovery
support independently returned allocated owners. Owner/client focuses pass13/0
and93/0 on both widths, including all retained borrowed clients. A failed
frequency precondition in the new schedule needed an explicit checked equality
between the array view and the borrowed full slice. No trusted premise was added.
Native return/tally/clone/free regressions and strict lint pass; unrestricted
roots/pins qualify2225/0 with26 guarded native checks and eight audited controls
per width. Missing tally ownership rejects both a producer query and the
persistent client's ownership invariant; the audit records both failures.

A separate representation experiment imports the actual native
`zlib_rs::allocate::Allocator` using an opaque `external_type_specification`.
Moving and returning that opaque value proves identity1/0 on both widths;
returning a different allocator rejects0/1. Direct derivation/verification of
Clone still encounters unsupported function-pointer fields. Evidence is under
`verus\evidence\2026-11-26-opaque-allocator-type`, bound to the native source
snapshot and candidate tools. No callback operation, allocation result or
resource capability is assumed by this probe. It provides a possible type-level
route for future conditional State proofs, not a solution to unsafe indirect
calls, an allocator/API theorem, or a new upstream Verus fix.

The downstream Pending extraction uses the existing canonical storage operations
and pointer-offset model. `.cast` and `.add` are unsupported in the candidate;
ordinary pointer casts and `wrapping_add`, with the existing checked small-mod
lemma and allocation geometry, verify the initialized queued-range accessor.
The first borrowed deallocation client needed the release contract to expose
the storage extent as well as pointer and contents. That postcondition is proved,
not assumed. Owner/client focuses pass11/0 and100/0 per width. No upstream
verifier patch or trusted primitive was needed. Both unrestricted roots under
`verus\evidence\2026-11-26-pending-owner` hit resource limit40 in the existing
`dynamic_stream::emit` proof. Focus reproduces this; separate-prover isolation
does not resolve it. This is a downstream proof-resource issue, not evidence
of an unsupported Pending operation or a runtime defect.
Keeping the length/token sequence definitions opaque during composition resolves
the proof at the same limit40: focused1/0 and corrected roots/pins2243/0 per width.
Only ghost proof visibility changed; no verifier fix, new assumption, or runtime
change was needed.

The subsequent actual Pending send/flush/align ownership join also needs no
verifier patch. Its first focus required explicit cell-wise initialization after
the mutable storage borrow and extensional equality of two initialized views.
The finite-field client required explicit equality of a complete sequence prefix.
These are downstream proof steps, not new trusted contracts. Corrected owner and
client focuses pass14/0 and2/0 per width; unrestricted qualification is separate.

The combined BitWriter core imports without a verifier change (8/0 per width).
Borrowed recovery needed a stronger, proved Pending release frame: queued-range
bounds and initialized-cell correspondence, not merely allocation extent and
storage equality. Explicitly instantiating the cell relation then checks the
post-release shared read. Native debug counters are retained and tested, but
their arithmetic is not covered by the current non-debug formal roots.

The actual stored-frame Pending adapter also imports using the same primitives.
A redundant method-level `cfg_eval` inside the verified impl produced
`Misuse of #[verus_spec]`; removing that annotation fixes import without a
compiler change. Its two-variable output witness needs triggers covering both
body and emitted bytes. Whole-owner x86 focus additionally required an explicit
initialized-cell instantiation in the already-proved Pending release frame.
The same contract remains intact; neither a new axiom nor relaxed requirement
was used. Owner15/0 and allocated Window-to-output client1/0 pass per width.
These are downstream proof/annotation corrections, not upstream verifier fixes.

The following fixed/dynamic frame adapters also use the existing canonical
primitives. Fixed-frame development needed proof-visibility headers before
ghost locals and explicit queued-cell initialization at each mutable borrow.
Its allocated client needed the factory's actual zero-register/queued-byte
postconditions and explicit instantiation of the original-input payload witness.
All added postconditions are proved. Dynamic-frame ownership and its conditional
supplied-table client focus successfully without further tool changes.
The candidate compiler, solver and trusted primitive set remain unchanged.

The code/EOB/empty-block BitWriter continuation needed only downstream proof
adjustments: the alignment method's visibility now matches its crate-private
owner, and the empty-block proof computes the fixed EOB node `{a:0,b:7}`
explicitly. Development failures are retained in
`verus\evidence\2026-11-26-bit-writer-codes-development`; unrestricted2278/0
roots/pins and28 native checks pass, with controls/audit still pending.
Actual fixed/dynamic BitWriter wrappers subsequently focus20/0 as a module
and their allocated clients each focus1/0 per width. These wrappers preserve
the Pending witnesses without adding assumptions or changing the verifier.

The dynamic-owner contract-removal control reports the intended
`assert(state.valid())` rejection together with rlimit40 exhaustion. Focused
replay with the documented `--multiple-errors 0` option reports that rejection
without exhaustion, but unrestricted replay still exhausts40 on both widths.
This disproves additional-error reporting as a sufficient workaround for the
full root. An unchanged-source unrestricted x86 probe with rlimit120 reports
2266/1 without exhaustion. Reviewed controls explicitly use120 for that negative
case,40 elsewhere, and retain `--no-cheating` and the original mutation.
These are downstream harness settings, not a Verus patch.
Initial diagnostic-focus attempts also passed the incompatible `--no-cheating`
and `--verify-only-module` options; those command-line failures are retained and
not counted as semantic controls. The corrected focused runs use the normal
partial-verification flags; unrestricted qualification remains separate.

The subsequent complete block reset changes no trusted primitive. Its first
full roots expose an implicit concatenation argument in an existing zlib-header
consumer. Explicitly invoking the proved input-suffix lemma and asserting the
cache-prefix/remaining-source equality restores focused verification on both
widths without changing that consumer's conservation assertion or native code.
The initial placement of the lemma call outside a proof block was a downstream
typing error, corrected locally and retained in development logs.

The BitWriter literal-ownership-removal control similarly rejects the intended
caller precondition but exhausts40 in a separate dynamic-frame client on both
widths. The unchanged frozen x86 mutation, replayed unrestricted with120 and
first-error reporting, gives2277/1 without exhaustion. Evidence is retained in
`verus\evidence\2026-11-27-bit-writer-code-budget120-development`. The reviewed
runner now applies120 only to this case and the dynamic ownership-removal case;
all other controls and positive roots retain40. Fresh full control suites are
running; the diagnostic probe is not a qualified control receipt.

Two later unchanged-source x86 probes also resolve resource failures at120:
dynamic-owner wire removal gives2266/1, and fixed-wrapper ownership removal
gives2279/1. Their full40-budget attempts and successful diagnostic probes are
retained separately. The live runner/audit now names all four120-budget cases;
the analogous dynamic-wrapper wire probe also gives2279/1 at120 without
exhaustion. The frozen reviewed runner now names five calibrated cases, with
fresh dynamic/wrapper full suites running. An independent
output-frame-removal probe instead retains40 and tries `-V spinoff-all` with
first-error reporting, testing per-function solver isolation. It returns2282/2
without exhaustion, but the additional CRC combine-generator postcondition
failure prevents accepting it as a repaired control. The live dynamic client
instead tests function-local `#[verifier::spinoff_prover]` (x86 focus1/0);
the generator now explicitly computes `power_of_two(3) == 8` as a checked proof
fact, with isolated focus checks passing1/0 per width. Neither change alters a
contract, native behavior or trusted primitives. Fresh combined roots/pins
pass2287/0 per width and all30 guarded native records complete under
`verus\evidence\2026-11-27-pending-raw-output-isolated`. All8 raw-output controls
per width and the cross-width audit now pass, with461 inputs and3688 reconciled
control-input hashes per width. This is a qualified selected-control snapshot,
not a blanket claim that all historical solver failures have been fixed.
The original frozen output-frame-removal mutation separately rejects2283/1
at120 without global isolation or exhaustion. That sixth calibrated per-case
budget is now explicit in a frozen runner and the audit; fresh original-snapshot
Pending-output control suites are running, not yet accepted.

Pending output copying and post-copy accounting need no verifier or trusted
primitive changes. The slice-copy continuation passes2284/0 roots/pins on both
widths and28 guarded native checks. Its accounting successor focuses1/0 each
for owner and allocated client, with explicit nonoverflow premises. Native
debug-panic/release-wrap ordering remains unchanged. These are downstream
proof compositions, not fixes to propose upstream.

Stored-wrapper x86 ownership removal now rejects2280/1 at120 without exhaustion.
Its wire removal rejects2279/2: both the changed producer witness and the
downstream wire assertion fail. The audit checks both locations, both witness
expressions and exactly two errors. These two named cases have explicit120
budgets with first-error reporting; frozen full retries are running. The
BitWriter end-code wire control fails at40 with unrelated dynamic-client
exhaustion; its original-source120-budget diagnostic rejects2277/1 with only
the intended assertion. This ninth named120-budget case uses first-error
reporting; fresh full code suites are running under `controls-budget120-*`.

The subsequent BitWriter cache-to-output composition also needs no verifier
changes. Both-width method/client focus checks pass1/0 each. Two ordinary proof
gaps required existing checked lemmas: unchanged-pointer modular arithmetic at
the zero-output return, and Pending's exported `release_frame` extent facts in
the allocated client. No assumptions, trusted APIs or contracts were weakened.
Full qualification is running under
`verus\evidence\2026-11-27-bit-writer-output`.

The stored-wrapper full suites and audit now pass at2281/0 per width, with
eight controls,461 inputs,3688 reconciled control-input hashes per width and28
guarded native records.

The accounting total-contract removal also needs120 on its older frozen
snapshot: the original40-budget attempt includes unrelated dynamic-client
exhaustion, while the unchanged x86 replay rejects2284/1 with only its intended
assertion. The tenth named120-budget exception and first-error setting are
explicit in the runner/audit; full nine-case retries are running.

Bounded repeated-output induction subsequently focuses2/0 per width using
existing slice permissions and checked sequence/arithmetic lemmas. Its first
development build hit Windows LNK1104 on an overlong session-workspace artifact
path. Moving only the build target to `verus\target\output-schedule-dev` resolves
that issue; it is neither a failed proof nor a Verus compiler/trusted-model fix.

All nine combined-output focused controls pass, but their launch chain exposed
a harness exit-status bug: the helper retained `$LASTEXITCODE` from its final
intentionally rejected mutation. The helper now explicitly exits0 only after
checking that every expected outcome passed. Extracted-epilogue checks cover
both stale101 with valid results (exit0) and invalid results (still rejected).
The original successful receipts remain unchanged; full controls resume from
them. This is a PowerShell helper repair, not a verifier change.

## Contribution gates

The human contributor must review the code, independently justify the trusted
contracts, choose the intended upstream base and rerun its required tests.
The local `CONTRIBUTING.md` requires human-written PR descriptions and
discussion comments, disclosure of agent assistance, and human responsibility
for the changes. These technical notes are supporting material, not text to
submit as an AI-written PR description.

Whole-library zlib verification remains incomplete. Neither upstream acceptance
nor a passing imported proof root establishes complete State/Writer/Window
ownership, complete stream induction, every platform backend or the C API.
