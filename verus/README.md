# Same-source Verus verification

Start with **[the scoped theorem and assumptions](../docs/verification-scoped-theorem.md)**
for the agreed independent-review deliverable: conditional x86 final-stored
zlib members, malformed-header rejection, and one optional Bad-state retry.
Whole-library verification and independent trusted-model approval remain open.

Bad-state resupply now qualifies unrestricted roots/exact replays2690/0 x64
and2874/0 x86,511 inputs,4/28 controls (sixteen equivalent/negative pairs),
16352 hashes and six native/quality records. Four commands each pass thirteen
related zlib tests across both widths/debug-release; format and Clippy pass.
Receipt and portable review runners: `experiments\scoped-zlib-review`.
Full evidence: `files\zlib-error-retry-qualification-v2`.
An initial x86 root failed2873/1 on an existing header lemma's rlimit40.
spinoff_prover isolates its context without changing the contract or budget;
the failed run is retained. The source is931b9c0 plus that proof-only attribute.
This is not a cumulative control/full-native sweep, public C ownership theorem,
or proof of OS reclamation by foreign callbacks.

Preceding malformed-zlib-header focused-delta integration joins physical State construction/reset,
exact two-byte rejection accounting and canonical buffer/arena recovery to
the existing contracted allocator. Roots/exact replays pass2690/0 x64 and2871/0
x86; live-source reconciliation accepts511 inputs,4/18 controls (eleven
equivalent/negative pairs),11242 hashes and six guarded native/quality records.
Four commands each pass twelve related zlib tests on both widths/debug-release,
including exhaustive invalid-header checks; format and Clippy also pass.
Receipt:
`files\zlib-header-rejection-development-v2\header-rejection-focused-delta-audit.json`.
This is a focused delta, not the cumulative controls or full native matrix.
This is still a supplied-resource theorem, not public C-header or
foreign callback ownership. Annotation-only verification of the actual
`z_stream` currently rejects its function-pointer fields even when no callback
is invoked; `docs\verus-upstream-fixes.md` records that separate limitation.

Preceding focused-delta integration additionally uses the completed State's
preserved allocation base/extent for arena reclamation and contracted release.
Roots/exact replays pass2690/0 x64 and2859/0 x86; live-source reconciliation
accepts511 inputs,10/16 controls, thirteen equivalent/negative pairs,13286 hashes
and34 native records/thirty-two nonempty commands. Receipt:
`files\zlib-state-metadata-development-v2\zlib-state-metadata-focused-delta-audit.json`.
The inherited cumulative x86 sweep remains deferred. Actual C-header acquisition/
clearing, callback binding, broader profiles/platforms and independent approval
remain open.

Preceding focused-delta integration uses the partitioned physical State slot throughout reset,
finite header scheduling and payload/trailer execution, then recovers all
canonical buffer owners and the complete raw arena for contracted release.
The State-slot module focuses4/0, allocator composition1/0, and four native
header regressions pass on each width, including State-address stability.
No new trust or resource-budget increase is used. V2 roots/exact replays pass
2690/0 x64 and2859/0 x86; reconciliation accepts511 inputs,10/12 controls,
eleven equivalent/negative pairs,11242 hashes and34 native records/thirty-two
nonempty commands. Receipt:
`files\zlib-state-slot-development-v2\zlib-state-slot-focused-delta-audit.json`.
The first roots found a snapshot-copy omission, now fixed. The preceding
stack-local backing roots/exact pins pass2690/2855; its superseded, unfinished
x86 control sweep is preserved without a full audit. The current qualification
uses an explicitly labeled focused-delta control group with full roots/native
matrices; the inherited cumulative x86 sweep is deferred, not claimed as rerun.
The last cumulative-control milestone remains the empty-member audit below.
Actual C-header/callback binding, broader profiles/platforms and independent
approval remain open.

Preceding full-control audit extends constructed header schedules and lender teardown
to empty final stored members. Header transitions focus10/0 and constructed
clients13/0; native empty-message tests pass on both widths. Empty headers enter
Check with checksum1/data_type64, preserving the prior nonempty behavior.
Roots/exact pins pass2690/0 x64 and2854/0 x86, with510 inputs,10/100 controls,
fifty-five equivalent/negative pairs,56100 hashes and34 native records/thirty-two
nonempty commands. Receipt:
`files\zlib-empty-member-development\zlib-empty-member-use-case-audit.json`.

Preceding scoped general schedule teardown focuses1/0: all used/unused supplied output
lenders and the Window lender resolve after State/Writer consumption, preserving
exact payload/suffixes and initialized padding. Returned ghost snapshots are
historical, not live capabilities. Three header native regressions pass on each
width. Roots/exact replays pass2690/0 x64 and2854/0 x86; reconciliation accepts
510 inputs,10/96 controls, fifty-three equivalent/negative pairs,54060 hashes
and34 native records/thirty-two nonempty commands. Receipt:
`files\zlib-header-release-development\zlib-header-release-use-case-audit.json`.

Preceding scoped audit extends header construction to two distinct payload output
owners and canonical four-owner recovery. Focus1/0 and both-width native tests
pass, with exact payload portions at the observed split and preserved suffixes.
The first output is insufficient; the final output can hold the whole payload.
Roots/exact replays pass2690/0 x64 and2853/0 x86; reconciliation accepts510 inputs,
10/90 controls, fifty equivalent/negative pairs,51000 hashes and34 native records/
thirty-two nonempty commands. Receipt:
`files\zlib-header-outputs-development\zlib-header-outputs-use-case-audit.json`.

Preceding scoped audit adds canonical input/output/Window recovery after finite
phase-bounded headers and one sufficient payload/trailer call. Writer-vector
retirement2/0, empty resources2/0 and bounded recovery1/0 pass focused checks.
The Window initialization frame passes1/0 on each width, and native post-end
buffer checks pass. The first x86 root failed2850/1 when a broader history_frame
postcondition exhausted the existing schedule loop's rlimit40. A dedicated
initialization lemma restores the accepted history_frame contract and the
affected schedule focuses2/0. Fresh v2 roots/exact replays pass2690/0 x64 and
2852/0 x86; reconciliation accepts510 inputs,10/84 controls,forty-seven
equivalents/forty-seven semantic negatives,47940 hashes and34 guarded native
records/thirty-two nonempty test commands. Receipt:
`files\zlib-header-recovery-development-v2\zlib-header-recovery-use-case-audit.json`.
This completes the bounded borrowed-resource client, not public C allocation/
free callbacks or recovery of arbitrary physical output-owner collections.

Preceding scoped audit: constructed x86 phase-bounded header and
payload/trailer schedules qualify unrestricted roots/exact pins at2689/0 x64 and
2846/0 x86,510 inputs,10/76 controls,43860 control-input hashes and34 guarded
native records/thirty-two nonempty test commands. Receipt: session
`files\zlib-header-schedule-development\zlib-header-schedule-use-case-audit.json`.
Forty-three equivalents pass and forty-three semantic negatives reject.
Header offers are clipped at wrapper/stored-header boundaries, with
two sufficient header fallbacks and a sufficient final payload fallback.
Nonempty final stored members complete with exact bytes/metadata and retained
resources from actual State/Window construction/reset. Native matrices and
complete reconciliation pass. This remains a supplied-resource theorem, not
raw API/allocator acquisition, complete teardown or whole-library verification.

Preceding **scoped** audit: empty exits and two-byte zlib header resupply at2689/0
x64 and2836/0 x86 roots/exact pins,510 inputs,10/66 controls,38760 control-input
hashes and34 guarded native records/thirty-two nonempty test commands. Receipt:
session `files\zlib-header-development\zlib-header-use-case-audit.json`.
Same-source empty-output settlement preserves CRC, checksum/accounting, Writer
and Window resources. Public inflate uses it only for x86 non-Adler empty exits;
x64 SIMD behavior is unchanged. The typed x86 RFC1950 transition proves zero
input, cached one-byte prefixes and completion into TypeDo with exact metadata.
Thirty-eight equivalent/negative pairs and both-width/profile native checks
pass. Finite header scheduling and header-to-payload composition are not yet
proved; raw ABI/allocator acquisition, complete teardown/message publication,
other profiles, CRC/SIMD and independent approval remain open.

Preceding **scoped** audit: constructed x86 payload/trailer I/O schedules at2688/0
x64 and2830/0 x86 roots/exact pins,510 inputs,8/60 controls,34680 control-input
hashes and30 guarded native records/twenty-eight nonempty test commands. Receipt:
session `files\zlib-constructed-streaming-development\zlib-constructed-streaming-use-case-audit.json`.
Actual State/Window initialization, reset and header/prefix decoding establish
the finite cross-phase schedule invariant without a supplied-ready-State
premise. Exact whole payload, checksum/metadata, retired/unused output suffixes,
offered input tail and Window padding/release authority survive. A sufficient
final fallback remains required. Physical input/Window loans and empty Writers
are supplied; raw ABI/allocator acquisition, complete teardown, header
fragmentation, message publication, other profiles, CRC/SIMD and independent
approval remain open.

Preceding **scoped** audit: x86 payload/trailer I/O schedules at2688/0 x64 and2827/0
x86 roots/exact pins,510 inputs,8/58 controls,33660 control-input hashes and30
guarded native records/twenty-eight nonempty test commands. Receipt: session
`files\zlib-streaming-development\zlib-streaming-use-case-audit.json`.
Finite prefix offers may now complete payload, retain0..3 checksum bytes,
resupply partial/zero input and finish early; no payload byte is reserved.
Exact bytes/checksum/accounting/status, retired/unused Writers and untouched
output suffixes survive. A sufficient final fallback guarantees completion,
with termination by schedule length. Early completion publishes the offered
trailing-input prefix, not unoffered bytes. This theorem starts from supplied
CopyBlock or Check State with a live initialized Window and physical resources.
Header fragmentation, public dispatcher/ABI/allocator acquisition, complete
teardown, raw message publication, other profiles, CRC/SIMD and independent
approval remain open.

Preceding **scoped** audit: x86 payload input/output prefix schedules at2688/0 x64
and2815/0 x86 roots/exact pins,510 inputs,8/50 controls,29580 control-input
hashes and26 guarded native records/twenty-four nonempty test commands. Receipt:
session `files\zlib-io-prefixes-development\zlib-io-prefixes-use-case-audit.json`.
The partial step covers zero or insufficient input/output with exact copying,
checksum/history, metadata and preserved suffixes. The finite prefix protocol
clips input to leave one payload byte, then supplies complete remaining input
and sufficient final output. It proves completion and returns all prior
Writers from established CopyBlock State. Constructed finite-output cases
remain included. Arbitrary streaming/header fragmentation, public ABI/allocator
acquisition, complete teardown, raw message publication, other profiles,
CRC/SIMD and independent approval remain open.

Preceding **scoped** audit: constructed x86 finite output schedules at2688/0 x64
and2809/0 x86 roots/exact pins,510 inputs,8/44 controls,26520 control-input
hashes and22 guarded native records/twenty nonempty test commands. Receipt:
session `files\zlib-constructed-schedule-development\zlib-constructed-schedule-use-case-audit.json`.
Actual State/Window construction, initialization, reset and header/prefix
decoding remove the ready-State premise from finite output scheduling.
Explicit input/Window loans and empty Writer resources are still supplied.
Completed State and every retired/unused Writer return with exact whole
payload, trailer outcome, counters/cursors/checksum/status, preserved suffixes
and Window padding/release authority. This is not raw API/allocator acquisition,
complete teardown, arbitrary input fragmentation, message publication,
other profiles, CRC/SIMD or independent approval.

Preceding **scoped** audit: finite x86 typed-stream output schedules at2688/0 x64
and2806/0 x86 roots/exact pins,510 inputs,8/42 controls,25500 control-input
hashes and22 guarded native records/twenty nonempty test commands. Receipt:
session `files\zlib-schedule-development\zlib-schedule-use-case-audit.json`.
Given an established CopyBlock State and finite sufficient-capacity output
list, repeated Finish calls complete the remaining stored member, even with
intermediate zero-capacity offers. Exact incremental checksums/bytes/totals,
terminal metadata and termination are proved. Retired/unused Writers return,
with final output suffixes and Window storage/padding/ownership preserved.
The constructed two-call case remains included. Arbitrary input fragmentation,
public dispatcher/ABI acquisition, raw message publication, other profiles,
CRC/SIMD and independent approval remain open.

Preceding **scoped** audit: constructed x86 output exhaustion/resupply at2688/0
x64 and2800/0 x86 roots/exact pins,510 inputs,8/36 controls,22440 control-input
hashes and22 guarded native records/twenty nonempty test commands. Receipt:
session `files\zlib-output-development\zlib-output-use-case-audit.json`.
Two Finish calls cover insufficient first output, including zero capacity,
followed by a distinct sufficient buffer. Actual typed stream fields carry
exact prefix Adler/history, final bytes/status/accounting and retained tails
for stored payloads1..65535 and arbitrary checksum. Construction and teardown
recover one input, two output and one initialized Window permission.
Output suffixes and Window padding survive; no duplicate settlement occurs.
General schedules, raw message publication, public dispatcher/ABI acquisition,
other profiles, CRC/SIMD and independent approval remain open. This is a
supplied-resource composition, not whole-library verification.

Preceding **scoped** audit: constructed x86 typed-stream zlib member at2687/0 x64
and2784/0 x86 roots/exact pins,510 inputs,6/28 controls,17340 control-input
hashes and18 guarded native records/sixteen nonempty test commands. Receipt:
session `files\zlib-typed-development\zlib-typed-use-case-audit.json`.
Actual State/typed-view construction and native-used entry, Adler and status
methods compose a bounded stored member with exact bytes, checksum and stream
metadata, recovering both physical I/O owners and preserving unused output.
The supplied allocator is an opaque value, not an assumed successful callback.
State error text is checked; the raw message pointer is framed, not published.
Public dispatcher/ABI acquisition, raw C-string publication, general schedules,
other profiles, CRC/SIMD and independent approval remain open.

Preceding **scoped** audit: actual decoder stream field binding at2686/0 x64 and
2776/0 x86 roots/exact pins,510 inputs,4/22 controls,13260 control-input hashes
and18 guarded native records/sixteen nonempty test commands. Receipt: session
`files\inflate-stream-development\inflate-stream-use-case-audit.json`.
Actual public `inflate` delegates pointer-entry policy and x86 Adler exit to
checked `InflateStreamView` methods. The public alias and C layout are retained.
Counters, cursors, availability and checksum publication bind to actual stream
fields; unrelated fields, the State loan and Window resource frames survive.
The constructed two-Finish stored-member/five-owner proof remains qualified.
Non-null checks do not establish ownership. Raw C-header/allocator acquisition,
complete dispatcher/general schedules, other profiles, CRC/SIMD and independent
approval remain open. Evidence applies only to its frozen source hashes.

Preceding **scoped** audit: constructed x86 two-call zlib stored member at2685/0
x64 and2774/0 x86 roots/exact pins,509 inputs,2/18 controls,10180 control-input
hashes and18 guarded native records/sixteen nonempty test commands. Receipt:
session `files\zlib-split-development\zlib-split-use-case-audit.json`.
Actual State/Window construction and initialization support a first Finish
call with0..3 trailer bytes and completion on resupply. Exact bytes, scalar
Adler, return/error states, metadata and no duplicate accounting are proved
for stored payloads0..65535 and arbitrary checksum/tail. All five physical
permissions are recovered, with unchanged second output and initialized
Window padding preserved. The public dispatcher/C ABI, general schedules,
other profiles, SIMD/CRC and independent approval remain outside this scope.

Preceding **scoped** audit: constructed x86 zlib stored-member ownership at2685/0
x64 and2760/0 x86 roots/exact pins,509 inputs,2/12 controls,7126 control-input
hashes and18 guarded native records/sixteen nonempty test commands. Receipt:
session `files\zlib-constructed-development\zlib-constructed-use-case-audit.json`.
Actual State construction, reset and input installation establish readiness
from physical permissions, not a supplied ready State or Writer. The complete
bounded member composition returns both owners with exact decoded bytes,
checksum, metadata and preserved suffixes for arbitrary checksum/trailing
input. This does not establish enclosing public dispatch, C ABI/header/allocator
acquisition, general streaming, SIMD/CRC or independent model approval.

Preceding **scoped** audit: complete bounded x86 zlib stored member at2685/0 x64
and2758/0 x86 roots/exact pins,509 inputs,2/10 controls,6108 control-input
hashes and18 guarded native records/sixteen nonempty test commands. Receipt:
session `files\zlib-stored-development\zlib-stored-use-case-audit.json`.
Actual native-used header, payload, trailer and public-exit helpers compose
every final stored payload of length0..65535 with sufficient output, arbitrary
checksum and trailing input. From supplied State/I/O resources, the proof
establishes exact success/error outcomes, RFC Adler, bytes, all public metadata,
unconsumed input and untouched output suffix/owners. This is not construction
or C ABI acquisition of those resources, enclosing public dispatch, general
chunking, SIMD/CRC qualification or independent model approval.

Preceding **scoped** audit: actual x86 public Adler exit accounting at2685/0 x64
and2745/0 x86 roots/exact pins,509 inputs,2/8 controls,5090 control-input
hashes and14 guarded native records/twelve nonempty test commands. Receipt:
session `files\adler-exit-development\adler-exit-use-case-audit.json`.
The native-used State helper composes checkpoint-aware settlement, wrapping
counters and exact input/output metadata with history/checksum updates and
final public checksum publication. Reader/Writer, unrelated State, Window
ownership and unused storage are framed. Supplied metadata field loans and
dispatch-exit resource invariants remain premises. This is not public ABI
acquisition, whole-stream induction, CRC/SIMD qualification or independent
model approval.

Preceding **scoped** audit: actual x86 history-to-public-checksum binding at2685/0
x64 and2744/0 x86 roots/exact pins,509 inputs,2/8 controls,5090 control-input
hashes and14 guarded native records/twelve nonempty test commands. Receipt:
session `files\adler-publication-development\adler-publication-use-case-audit.json`.
The native-used State helper checks initialized-prefix checksum updates,
Window policy/history/cursors/padding/ownership and publication of the final
checksum through a supplied mutable field loan. Validation-disabled behavior
is preserved; no-checksum cursor frames are checked on both widths. This is
not C-header/loan acquisition, CRC/SIMD dispatch or whole-stream induction.
Evidence applies only to its frozen source hashes.

Preceding **scoped** audit: actual x86 terminal State transition at2685/0 x64
and2743/0 x86 roots/exact pins,509 inputs,2/12 controls,7126 control-input
hashes and14 guarded native records/twelve nonempty test commands. Receipt:
session `files\zlib-terminal-development\zlib-terminal-use-case-audit.json`.
Actual owned input acquisition replaces the supplied-ready-word premise.
Exact incomplete, checksum-rejected and successful outcomes include input
consumption, accounting, reader state and mode/error publication. x64
checksum dispatch, whole-stream induction and public API ownership/publication
remain separate. Evidence applies to its frozen source hashes.

Preceding **scoped** audit: actual State zlib wrapper adapters at2685/0 x64
and2740/0 x86 roots/exact pins,509 inputs,8/18 controls,13234 control-input
hashes and14 guarded native records/twelve nonempty test commands.
Header/identifier/dictionary resume is checked on both widths; written-prefix
history/checksum and buffered Adler trailer finalization additionally on x86.
Receipt: session `files\state-wrapper-v2\state-wrapper-use-case-audit.json`.
An initial rlimit40 failure was resolved with isolated checksum/history proof
blocks. No limit increase, weaker contract or new trusted primitive was used.
Trailer input readiness, public scheduling/cross-call induction and ABI
ownership remain separate obligations.

Preceding **scoped** audit: actual x86 output/Window Adler composition at2682/0
x64 and2735/0 x86 roots/exact pins,509 inputs, two/sixteen controls,
9162 control-input hashes and22 guarded native records/twenty nonempty test
commands. The x86 proof joins actual fold-copy and initialized Writer bytes
to checksum calculation, and physical Window history/padding/ownership to
the checksum of all appended bytes. Scalar concatenation is also checked on
x64. Receipt: session
`files\output-adler-development\output-adler-use-case-audit.json`.
CRC compatibility is native-tested; SIMD/CRC proofs, enclosing public exit
accounting, whole-wrapper scheduling and ABI ownership remain separate.

Preceding **scoped** audit: actual decoder State dictionary installation at2681/0
x64 and2730/0 x86 roots/exact pins,509 inputs, six/ten controls,
8144 control-input hashes and ten guarded native records/eight nonempty test
commands. Supplied-identifier installation is checked on both widths. On
**x86**, the actual public Rust Adler dispatcher and native-used State
checksum calculation are also checked, removing the supplied-identifier
premise for that State entry. Receipt: session
`files\decoder-state-dictionary-development\state-dictionary-use-case-audit.json`.
All native dispatcher branches remain unchanged; x86 has no SIMD branch.
SIMD checksum dispatch, public stream/C ABI ownership and whole-wrapper
scheduling remain outside this scope.

Preceding **scoped** audit: actual decoder State reset/configuration at2680/0
x64 and2727/0 x86 roots/exact pins,508 inputs, six controls per width,
6096 control-input hashes and14 guarded native records/twelve nonempty test
commands. Native-used field wiring preserves untouched owners/storage and
exact reset/rejection outcomes. Receipt:
session `files\decoder-state-reset-development\state-reset-use-case-audit.json`.
Public stream/ABI acquisition and general scheduling remain open.

Latest **roundtrip scoped** audit:2677/0 x64 and2724/0 x86 roots/exact pins,508 inputs,
eleven/fourteen controls,12700 reconciled control-input hashes and ten guarded
native records with eight nonempty test commands. The audited physical lazy
roundtrip is **x86**, input0..16379, levels4..9 and a32KiB Window: actual
encoder output feeds the owned decoder helpers, with complete encoder-arena
recovery and both output suffixes preserved. Actual decoded EOB controls
completion; no runtime decoded-length argument is supplied. Receipt: session
`files\eob-decoder-development\eob-completion-use-case-audit.json`.
It complements the2656/2702 lazy-arena and2566 stored-roundtrip scopes.
Public scheduling/ABI ownership, generic streaming, physical callback effects
and independent contract approval remain open.

Latest audited experimental library-root tranche: **2514/0 on Windows x64 and x86**,
with exact shared-slice candidate pins,497 inputs,17 controls per target and70 guarded
native/quality records under `evidence\2026-11-28-stored-decoder-recycling`.
The audit reconciles8449 control-input hashes per width; equivalent2514/0 and
sixteen semantic negatives2513/1 pass. All62 test commands select nonzero tests.
The snapshot includes B14's repair, the production controller's exact bit-level
semantics, canonical whole-history decoding and shared raw terminal completion,
alongside finite frame/history call schedules and paired cross-frame
resupply across complete encoder histories under an explicit sufficient budget,
full-u32 offers, actual empty reader/State construction with a supplied CRC-fold
value, raw Head normalization, retained-State capability recovery and repeated
output-buffer reuse with exact output observations and explicit progress premises.
The preceding2505 and2496 snapshots remain intact. Whole-library verification remains open.

The November30 **bounded supplied-state Finish roundtrip** now passes an
unrestricted **2531/0 on Windows x64**, with499 source inputs and successful
native harness execution under `evidence\2026-11-30-bounded-finish-roundtrip`.
Its checked client executes the actual raw level-zero controller, then
constructs and runs the stored decoder, for arbitrary inputs of length0..65535.
Sufficient wire/output capacity guarantees completion and exact original bytes;
successful encoding or a completed ghost history is not an entry premise.
Buffer capabilities, a valid initial encoder State and bounded counters are
explicit premises. This is a complete function-call use case at that boundary,
not a proof of encoder initialization, public C ABI ownership, arbitrary
streaming schedules or independent trusted-model approval. See the bounded
milestone in `..\docs\verification-plan.md` for the precise scope.
The exact-pinned replay also passes2531/0. The bounded-use-case audit binds
499 source inputs, five focused controls (one equivalent and four expected
semantic rejections),2495 control-input hashes and68 guarded native/quality
records, including60 nonempty test commands. Native boundary regressions pass
on both widths; this new formal use-case qualification covers x64 only.
See `evidence\2026-11-30-bounded-finish-roundtrip\bounded-use-case-audit.json`.
This narrower audit does not replace the two-width2514 full-tranche audit.

The following constructed-client development removes the supplied valid encoder
State premise for this bounded case. It uses actual owner/State constructors,
actual tree-reset helpers and scoped borrowed backing capabilities, then returns
all five encoder buffers alongside wire/decoded permissions. State/helpers/client
focus checks pass17/0,7/0 and2/0 respectively. Both unrestricted roots and both
exact-pinned replays pass **2539/0**, with499 inputs and runtime exit0.
`evidence\2026-11-30-constructed-finish-roundtrip\constructed-use-case-audit.json`
reconciles seven focused controls per width,6986 control-input hashes and68
guarded native/quality records (60 nonempty test commands).
This still assumes supplied initialized storage where required and does not
establish public allocation, full reset/init, teardown or C-ABI ownership.
It is a two-width scoped use-case audit, not the full-tranche control audit.
See the constructed milestone in `..\docs\verification-plan.md`.

The subsequent **complete match reset/configuration** snapshot qualifies
**2546/0 on both Windows widths**, including exact-pinned replays, with500
source inputs and runtime exit0. The constructed roundtrip now calls the
production-used full `lm_init` sequence and recovers zeroed hash-head contents.
The scalar table/lookup are checked for all ten levels, including precise
rolling-hash selection; native function-pointer dispatch remains outside that
proof. State-subtree/client focus passes25/0 and2/0.
`evidence\2026-11-30-reset-configuration\reset-use-case-audit.json`
reconciles twelve focused controls per width,12000 control-input hashes and68
guarded native/quality records (60 nonempty test commands). Native tune/reset/
reuse regression covers all ten levels. This adds no trusted primitive and
does not establish public reset-keep accounting/checksum setup, allocation/
publication, initialization/teardown, general streaming or independent approval.

The next **encoder reset-keep** join qualifies **2550/0 on both Windows widths**,
including exact-pinned replays, with501 inputs and runtime exit0. The constructed
raw client now runs production-used reset-keep accounting/wrapper setup before
full match initialization. The checked helper preserves I/O descriptors and
search/history resources; it copies a supplied opaque CRC value only for gzip.
The native wrapper supplies its constant constructor value, whose construction/
checksum/SIMD meaning remains outside the proof. Helper/client focus passes1/0
and2/0; an explicit sign branch avoids assuming a missing `i8::abs` specification.
`evidence\2026-11-30-encoder-reset-keep\reset-keep-use-case-audit.json`
reconciles fourteen controls per width,14028 control-input hashes and68 native/
quality records (60 nonempty test commands). Native reset-keep retention checks
cover raw, zlib and gzip. Allocation/partition/publication/ABI ownership, broader
profiles/streaming and independent approval remain open.

New encoder-arena **development** focuses pass on both widths: geometry7/0,
partition/reclaim/typed initialization/State write6/0, connected roundtrip1/0.
The native allocation paths use the checked helpers. The connected client
starts from one raw arena and recovers its entire domain/provenance after the
bounded raw roundtrip, including padding. The encoder State still executes
locally; in-place State borrowing/return is not proved. Direct slot-borrow
attempts hit Rust lifetime conflicts from the coupled Stream/State lifetime,
not an established verifier or native memory-safety bug. Native encoder tests
pass204 on x64 and202 on x86; strict lint/format pass. No new trust is added;
the latest scoped frozen audit remains2550/0. Guarded development roots pass
2564/0 per width with503 inputs and runtime0; ten frozen controls per width
pass under `evidence\2026-11-30-encoder-arena-development`.
The later explicit allocator/release composition focuses1/0 on both widths:
exact allocation-failure frames or successful roundtrip and transfer of the
recovered original arena to the release callable. Numeric allocation freshness
is explicit. This is not a proof of physical C callbacks or external free
effects, and the added client is not part of the2564 snapshot.
Its fresh guarded roots pass2565/0 on both widths with503 inputs and runtime0;
four focused controls per width pass under
`evidence\2026-11-30-encoder-contracted-allocation-development`.
These receipts are not a new complete pinned/control/native audit.

The later in-place State client focuses2/0 on both widths. A separated
`DeflateStreamView` call/storage lifetime resolves the earlier readback
conflict while the existing one-lifetime `DeflateStream` alias remains.
The client now runs through the actual State slot and recovers that slot,
all buffers and padding using the completed State's metadata. Native encoder
suites pass205 x64/203 x86, including in-place boundary/canary checks; strict
lint/format pass. Fresh roots and exact candidate-pin replays qualify
**2566/0 on both widths** with503 inputs, runtime0 and rlimit40. The completed
scoped audit reconciles64 focused controls (eight equivalents,56 semantic
rejections),32192 control-input hashes and68 guarded native records:
`evidence\2026-11-30-encoder-in-place-development\in-place-use-case-audit.json`.
This is the latest scoped audit, despite its historical directory suffix;
2514 remains the full-tranche audit. Public C-header/loan/callback ownership
and whole-library verification remain open.

The next live entry-selection join moves the actual public encoder validation
and raw stored dispatch predicates into one verified, nonmutating classifier.
Classifier and bounded roundtrip consumer each focus1/0 per width; native
206/204 and strict lint/format pass. Guarded development roots pass2567/0 on
both widths with503 inputs, runtime0 and rlimit40; six frozen controls per width
pass under `evidence\2026-11-30-encoder-entry-isolated-development`.
Spinoff isolation resolves an existing header lemma's rlimit exhaustion in the
first root attempts; its missing-transition control still rejects semantically.
This is newer than the2566 scoped audit, not another complete pinned/native
audit, and does not verify C-header casts, callbacks or the entire public function.

The next copy continuation uses a checked generic initialized-copy loop and
three owner clones in the actual encoder copy path, alongside existing Pending/
symbol clones and a checked State-copy constructor. No trusted memcpy is added;
TreeDesc field copying has an explicit equality proof. Native encoder208/206
and strict lint/format pass. Guarded roots first qualify2574/0 on both widths.
The composed copied-State slot write/read and whole-arena reclamation client
then qualifies **2575/0**, with504 inputs, runtime0 and rlimit40. Its recorded
contents/metadata are historical observations, not retained ownership after
reclaim. Seventeen controls per width pass (three equivalents/fourteen negatives)
under `evidence\2026-11-30-encoder-cloned-arena-development`.

Explicit callable allocator/release composition qualifies **2576/0 on both
Windows widths**, with504 inputs, runtime0 and rlimit40. It proves exact
allocation-failure or successful copied-observation/release outcomes. Four
controls per width pass under
`evidence\2026-11-30-encoder-allocated-copy-development`.
The copy clients currently use fixed arena geometry; public escaping copied
State/C-header loans, gzip-header aliasing, physical callback/free effects and
general streaming remain open. These are development qualifications;2566
remains the latest scoped audit and2514 the full-tranche audit.

The later geometry continuation removes that fixed-size premise while
retaining all copy/reclamation guarantees. Both clients focus1/0 per width;
fresh roots still qualify2576/0 with504 inputs, runtime0 and rlimit40.
Four geometry controls and ten native copy/resume configuration combinations
pass per width; strict lint/format pass. See
`evidence\2026-11-30-encoder-copy-geometry-development`.
These stronger existing proofs add no counted checks and do not close public
ownership or general compression/streaming.

The subsequent retained-copy capability keeps the actual heap State, its five
owners and padding live across a return; a separate retirement operation
recovers the complete arena and exact historical State. The composed copy/
allocator clients use this interface. Module/client focus passes2/0 and1/0
per width; guarded roots qualify2578/0 with505 inputs, runtime0 and rlimit40.
Seven controls per width pass under
`evidence\2026-11-30-encoder-live-copy-registered-development`.
Public copied C-header/I/O loans and physical callback effects remain open.

Actual reset through the retained State loan and arbitrary-count reset/
retirement now qualify2581/0 on both widths (505 inputs, runtime0, rlimit40).
Focus passes3/0; six controls per width pass. Zero resets preserve the exact
State and positive counts establish initial raw stored State, with full arena
recovery in either case. Native tests cover two copied-State reset/recompression
cycles across ten geometry/level combinations; strict lint/format pass.
See `evidence\2026-11-30-encoder-live-copy-reset-development`.

The retained-copy reset/encode/decode/retire client now qualifies2582/0 on both
widths (505 inputs, runtime0, rlimit40). For arbitrary input lengths0..65535,
explicit separated capabilities and sufficient wire/output budgets, it
guarantees `StreamEnd`, exact original bytes/counts, unchanged suffixes and
full arena recovery. Reset/roundtrip focus passes4/0 and five controls per
width pass. Native encoder suites pass209/207, including copied/reset
exact-budget0/1/65535 cases at minimum/maximum geometry; strict lint/format pass.
See `evidence\2026-11-30-encoder-live-copy-roundtrip-development`.
These are development roots; the latest scoped audit remains2566/0 and
full-tranche audit2514/0. Public C-header/I/O/callback integration stays open.

Contracted allocation/copy/reset/roundtrip/release now qualifies2583/0 on both
widths (505 inputs, runtime0, rlimit40). Allocation failure preserves buffers
and zero counts; successful allocation guarantees the bounded exact roundtrip
and supplies the recovered arena with original base/authority to release.
Source owners/layout and separated I/O remain premises. Copy-frame/client
focus checks pass1/0 each per width; six controls per width pass, as do three
native copy tests per width and strict lint/format.
See `evidence\2026-11-30-encoder-allocated-copy-roundtrip-development`.
The callable allocator model is not an actual C-ABI binding; scoped/full-tranche
audit boundaries remain2566/2514.

The native-used physical LZ Window word reader now qualifies2584/0 on both
widths (505 inputs, runtime0, rlimit40). Focus1/0 and four controls per width
pass; native encoder tests pass210/208 debug-accounting and211/209 release,
with strict lint/format. The proof covers exact little-endian bytes at a
permissioned initialized Window offset, not complete longest-match search
or its caller bounds/SIMD dispatch.
See `evidence\2026-11-30-encoder-window-word-development`.

The shared Window range lender and remaining native longest-match read
integration qualify2585/0 on both widths (505 inputs, runtime0, rlimit40).
Reader focus passes2/0; six controls per width pass. Native encoder tests
pass210/208 debug-accounting and211/209 release with strict lint/format.
See `evidence\2026-11-30-encoder-window-range-development`.
The physical readers require initialized in-range resources; full LZ
caller/chain invariants and comparison dispatch remain open.

The native LZ chain-counter transition now qualifies2586/0 on both widths
(505 inputs, runtime0, rlimit40). Explicit wrapping fixes an overflow-checking
panic while preserving release behavior. Focus1/0 and four controls per width
pass; native encoder tests pass211/209 debug-accounting and212/210 release
with strict lint/format. See `evidence\2026-11-30-encoder-chain-budget-development`.
The proof covers one exact continuing/exhausted transition, not complete LZ
search or a zero-work interpretation of a zero tuning counter.

The bounded probe-offset and physical prefix composition qualifies2589/0 on
both widths (505 inputs, runtime0, rlimit40). Offset focus1/0 and physical
prefix focus2/0 pass, as do eight controls per width. Native encoder suites
pass211/209 debug-accounting and212/210 release with strict lint/format.
See `evidence\2026-11-30-encoder-lz-probe-development`.
The checked helpers establish probe extent and exact initialized-byte prefix
semantics, not complete longest-match caller/loop invariants. The scoped2566
and full-tranche2514 audits remain unchanged.

The native paired end/start probe qualifies2590/0 on both widths (505 inputs,
runtime0, rlimit40), with focus1/0 and five semantic controls per width.
Native encoder suites pass212/210 debug-accounting and213/211 release with
strict lint/format, covering all mismatch combinations, aliasing and the
allocation end. See `evidence\2026-11-30-encoder-paired-probe-development`.
The proof composes physical equalities and range bounds, not the complete
search/caller theorem. Existing scoped2566/full-tranche2514 audits stand.

Native masked chain traversal qualifies2593/0 on both widths (505 inputs,
runtime0, rlimit40), joining exact table lookup, counter transition, strict
limit and exhausted-position preservation. Focus3/0 and five controls per
width pass; native encoder suites pass213/211 debug-accounting and214/212
release with strict lint/format. See
`evidence\2026-11-30-encoder-chain-traversal-development`, accepted controls
`traversal-controls-final-{x64,x86}`. Whole-search caller/table invariants and
the earlier audit boundaries remain open or unchanged respectively.

The native paired-probe search loop qualifies2596/0 on both widths (505
inputs, runtime0, rlimit40), with search focus2/0, model termination1/0 and
six controls per width. Its result and final position/counter match the
finite first-match specification exactly. Native encoder suites pass214/212
debug-accounting and215/213 release with strict lint/format.
See `evidence\2026-11-30-encoder-probe-search-development`.
Initialized Window and chain-order premises are explicit. The proof does not
establish those premises from complete State producers, the remaining search
loops, history semantics or ISA dispatch; scoped2566/full-tranche2514 stand.

Reachable-chain refinement qualifies2598/0 on both widths (505 inputs,
runtime0, rlimit40), with search2/0, model1/0 and self-cycle lemma1/0 focus
checks. Eight controls each pass; targeted native regression passes1/0 per
width in debug/release with strict lint/format. See
`evidence\2026-11-30-encoder-reachable-chain-development`, accepted controls
`reachable-controls-final-{x64,x86}`. Unused stale table entries are no longer
constrained. The native search and exact result contract are unchanged;
actual State producers must still establish the reachable-chain predicate.

Quick-prefix search qualifies2602/0 on both widths (505 inputs, runtime0,
rlimit40), with native loop focus2/0 per width. The canonical prefix lemma
and recursive model each focus1/0 on x64 and are included in both roots.
Six controls per width pass; native encoder suites pass215/213
debug-accounting and216/214 release, with strict lint/format. See
`evidence\2026-11-30-encoder-prefix-search-development`,
`prefix-controls-{x64,x86}`. Exact first-prefix/final-state semantics preserve
the full-eight-byte zero sentinel. Actual caller chain coherence, outer LZ
search/history and ISA dispatch remain open; scoped2566/full-tranche2514
audit boundaries are unchanged.

Scalar-entry development qualifies2602/0 x64 and2603/0 x86 (505 inputs,
runtime0, rlimit40). The native x86 entry focuses1/0 and exact-length scalar
slice kernel focuses2/0 per width. Three kernel controls per width plus four
x86 entry controls pass; native encoder suites pass217/215 debug-accounting
and218/216 release, with strict lint/format. See
`evidence\2026-11-30-encoder-scalar-entry-development`,
`scalar-controls-{x64,x86}`. Checked x86 slicing removes its raw array-cast
boundary; other platforms retain their existing dispatch. SIMD and the
enclosing LZ/API theorem remain open, with existing audit boundaries unchanged.

Physical-tail development qualifies2603/0 x64 and2605/0 x86 (505 inputs,
runtime0, rlimit40). Actual x86 Window matching focuses1/0; prefix-extension
lemma focus1/0 x64 is included in both roots. Two lemma controls x64 and
eight lemma/helper controls x86 pass; native encoder suites pass217/216
debug-accounting and218/217 release, with strict lint/format. See
`evidence\2026-11-30-encoder-physical-tail-development`,
`tail-controls-{x64,x86}`. The x86 caller now uses verified physical
258-byte matching after a known two-byte prefix, including overlapping
ranges. State-established chain/history coherence and the enclosing LZ
theorem remain open; scoped2566/full-tranche2514 audits are unchanged.

Actual State search configuration qualifies2606/0 x64 and2608/0 x86
(505 inputs, runtime0, rlimit40). Native mask, distance-bound and hash-update
methods each focus1/0 per width, with seven semantic controls per width.
Native encoder suites pass217/216 debug-accounting and218/217 release;
strict lint/format pass. See
`evidence\2026-11-30-encoder-state-search-development`,
`state-controls-{x64,x86}`. Actual State source assembly now includes those
methods; the complete outer search, reachable-chain production and logical
history theorem remain open, with scoped2566/full-tranche2514 unchanged.

The actual non-offset outer search qualifies2606/0 x64 and2613/0 x86
(505 inputs, runtime0, rlimit40), with x86 module4/0 and constructed actual-State
client1/0. Six x64 and eight x86 semantic controls pass in
`evidence\2026-11-30-encoder-fast-search-development`.
Native encoder suites pass218/217 debug-accounting and219/218 release;
strict lint/format pass. Its explicit `!SLOW` contract proves termination and
unchanged-prior-or-clipped-physical-match semantics, not general caller entry,
slow-offset search or complete codec correctness. The following legal-distance
and logical RFC-history join qualifies2607/0 x64 and2614/0 x86 (505 inputs,
runtime0, rlimit40), with four x64/eight x86 controls and unchanged native counts.
See `evidence\2026-11-30-encoder-fast-history-development`.
It composes physical matches with explicit logical prefix correspondence;
general hash-produced entry and all token/codec callers remain open.
Scoped2566/full-tranche2514 audits remain unchanged.

The next actual standard hash entry methods focus2/0 x64; a constructed x86
client focuses3/0 and derives search readiness from real initialization and two
insertions for any `u16` budget. Native producer regressions pass with stale
links and zero/full budgets. Its roots pass2609/0 x64 and2619/0 x86, with four
x64/seven x86 accepted controls (`hash-controls-v3-x64` and
`hash-controls-final-subset-x86`). Shifted-read, removed-head-guard and direct
history mutations remain unqualified resource-limit attempts, not accepted
negatives. General wrapped/slid hash history and full mutation coverage remain open.
The next actual State match-tally source join passes State25/0 x64 and an
x86 physical-token history client1/0, with native gates passing. Its guarded
roots qualify2610/0 x64 and2621/0 x86 with five/eight focused controls under
`evidence\2026-11-30-encoder-state-match-tally-development`. A two-byte
preceding history is supplied, not encoded by that client.
Actual State literal tally then closes that preceding-history gap: two actual
literal records followed by any usable searched match reconstruct a prefix
from empty history. State/client focuses pass27/0 x64 and1/0 x86; guarded
roots pass2612/0 x64 and2624/0 x86 under
`evidence\2026-11-30-encoder-state-literal-tally-development`. Native gates
pass, with four x64/eight x86 focused controls under `literal-controls-v2-*`;
the earlier ambiguous-selector attempt remains rejected. This does not yet establish physical wire emission, full input
consumption or a public encoder theorem.
The subsequent physical fixed-frame client now focuses1/0 x86, joining real
hash-produced tokens to real fixed-frame emission/alignment and the independent
RFC payload model. A16-byte Pending capacity suffices for at most13 output
bytes; allocation ownership and the untouched suffix are retained. The actual
alignment suffix frame focuses1/0 x64. Native emitted-wire/inflater cases and
encoder suites pass. Guarded roots qualify2612/0 x64 and2625/0 x86, with three/
seven focused controls under
`evidence\2026-11-30-encoder-produced-fixed-wire-development`.
It proves encoding of the represented prefix, not full Window consumption,
public compression-loop correctness or formal execution of the actual inflater.
The next actual standard batch and rolling State wrappers focus5/0 together
with the two quick standard methods on both widths. Exact table/history/
ownership frames and native boundary regressions pass. Guarded roots qualify
2615/0 x64 and2628/0 x86 with seven focused controls per width under
`evidence\2026-11-30-encoder-hash-batches-development`.
The subsequent unwrapped512-entry chain induction focuses3/0 per lemma on x64
and3/0 for an actual batch-produced search client on x86. Native boundary/
stale-link cases pass. Guarded development roots pass2621/0 x64 and2637/0 x86
under `evidence\2026-11-30-encoder-unwrapped-chain-development`, with four/
seven frozen controls in `chain-controls-v4-*`. Earlier resource-limited and
diagnostic-mismatch attempts remain retained and unqualified.
The actual State hash dispatch now has checked variant-specific contracts:
base/stream State assemblies focus29/0 x64, and both dispatched producer
clients focus3/0 x86. Native suites and strict lint/format pass; guarded roots
qualify2623/0 x64 and2639/0 x86, with seven controls per width under
`evidence\2026-11-30-encoder-state-hash-dispatch-development`.
This is not ISA dispatch verification.
The subsequent rolling-chain lemma focuses4/0 x64, and the combined actual
dispatched producer/search client focuses3/0 x86 for either hash variant with
arbitrary initial history. Standard/rolling native chain cases pass on both
widths in debug/release, with strict lint/format. Guarded roots qualify2627/0
x64 and2643/0 x86 with two/five controls in
`evidence\2026-11-30-encoder-rolling-chain-development\rolling-controls-v3-*`;
the earlier failed equivalent-control attempts remain preserved.
Slow-offset level-nine callers are not covered by this
non-offset supplied-State composition.
The next generalization covers all seven encoder window widths512..32768
before first wrap, with a shared mask proof and exact link-array lengths.
Focuses pass3/0 mask,1/0 standard,2/0 rolling,1/0 chain on x64 and1/0 actual
producer/search on x86. Native all-width boundary cases pass in debug/release
on both widths, with strict lint/format. Guarded roots qualify2624/0 x64 and
2638/0 x86 (505 inputs, runtime0, rlimit40), with six/eight frozen controls under
`evidence\2026-11-30-encoder-window-widths-development`.
All505 current source hashes match each accepted snapshot with its original
root binding checked. General wrapped/slid chain entry, slow-offset search
and public codec composition remain open.
The next live continuation covers masked-slot reuse through the final
initialized pre-slide scan. It preserves backward links only for retained
logical positions and uses the legal-distance guard to keep search in that
range. Five lemma focuses pass3/0,1/0,1/0,2/0,1/0 on x64 and the actual
producer/search passes1/0 x86. Native wrapped-boundary cases and lint/format
pass; guarded roots qualify2628/0 x64 and2642/0 x86 (505 inputs, runtime0,
rlimit40), with six/eight frozen controls under
`evidence\2026-11-30-encoder-wrapped-chain-development`.
All505 current source hashes match each accepted snapshot with its original
root binding checked. Physical sliding and
slow-offset search remain open.
The December1 actual scalar State hash-slide join focuses3/0 x86, preserving
exact saturation, ownership and all non-hash fields. Pure masked-index
rebasing/retained-link lemmas focus3/0 and1/0 x64, and an actual x86 sliding
client focuses1/0. Native sliding tests pass6/5 debug and7/6 release on x64/x86,
with strict lint/format. Guarded development roots qualify2632/0 x64 and2650/0
x86 (505 inputs, runtime0, rlimit40), with three/seven frozen-source controls
passing under `evidence\2026-12-01-encoder-scalar-hash-slide-development`.
These do not replace the scoped2566/full-tranche2514 audits. Physical Window/
cursor shifting, resumed insertion and x64 ISA dispatch are not covered.

The next actual physical Window/hash helper focuses4/0 x86, including exact
Window bytes/ownership, cursor and match metadata, insertion clipping and
wrapping block-start arithmetic. Its retained-chain/LZ client focuses1/0 x86;
the logical-history lemma focuses1/0 x64. Full native encoder tests pass223/222
debug and224/223 release on x64/x86; both standard/rolling post-slide
reconstruction regressions and strict lint/format pass. Guarded development
roots qualify2633/0 x64 and2653/0 x86 (505 inputs, runtime0, rlimit40), with
four/nine frozen-source controls passing under
`evidence\2026-12-01-encoder-window-slide-development`.
Resumed insertion, complete `fill_window`, x64 ISA and public ownership remain
open.

The next resumed-insertion induction focuses3/0 x64 for standard/rolling hashes
with nonempty prior heads and retained links. Actual State batch insertion and
physical-slide/resume/search clients each focus1/0 x86, preserving ownership
and reconstructing returned matches from the original logical input. Native
table/history reference checks and match reconstruction pass on both widths
in debug/release, with strict lint/format. Guarded development roots
qualify2636/0 x64 and2658/0 x86 (505 inputs, runtime0, rlimit40), with four/ten
frozen-source controls passing under
`evidence\2026-12-01-encoder-resumed-chain-development`.
The focused driver accepts optional `-TargetDirectory` for a caller-selected
build cache; the default remains its selection-hashed repository target.

Actual initial/improved slow offset-selection helpers jointly focus9/0 x86;
the checked match module passes13/0. Their exact recursive contracts preserve
hash history, selected offsets, ties and early stopping. A reusable recent-link
chain proof passes3/0 x64 and the actual resumed producer supplies its premise
(1/0 x86). Native encoder suites pass225/224 debug and226/225 release on x64/x86,
including reference-selection regressions, with strict lint/format.
Guarded roots qualify2639/0 x64 and2670/0 x86 (505 inputs, runtime0, rlimit40);
three/nine frozen-source controls pass under
`evidence\2026-12-01-encoder-slow-selectors-development`. At that snapshot
`longest_match_help` still requires `!SLOW`.

The following full-loop composition proves both actual modes with
offset-dependent chain invariants and lexicographic termination (module14/0
x86). The slow wrapper exports fresh-match RFC history; both fresh-batch and
physical-slide/resume producers accept either search mode (1/0 each x86).
Lazy fallback/clamping remains explicit. Native suites pass226/225 debug and
227/226 release on x64/x86, with strict lint/format. Guarded development roots
qualify2639/0 x64 and2671/0 x86 (505 inputs, runtime0, rlimit40), with three/nine
frozen-source controls under `evidence\2026-12-01-encoder-slow-search-development`.
Outer lazy-token/cursor induction, full input/profiles, public ownership and
other ISA paths remain open.

An in-progress cursor join covers full lookahead rather than only258 search
bytes. Its projection/advance/slide lemmas focus3/0 x64 and the native-used
State cursor helper focuses1/0 x86; encoder regressions and lint/format pass.
The actual physical slide and advancement/slide/resumed-search client each
focus1/0 x86. Guarded development roots qualify2643/0 x64 and2676/0 x86
(505 inputs, runtime0, rlimit40), with four/nine frozen-source controls under
`evidence\2026-12-01-encoder-full-history-development`.

The following resource-backed refill client composes actual Window copying,
input settlement and lookahead extension while preserving full original-input
history, ownership and unused bytes (1/0 per width; append lemma1/0 x64).
Raw-copy/Window clients are now included in the full stored-stream root.
Guarded development roots qualify2647/0 x64 and2680/0 x86 (507 inputs,
runtime0, rlimit40), with six frozen-source controls each under
`evidence\2026-12-01-encoder-refill-history-development`; the complete
`fill_window` caller and lazy-token induction remain separate.

Previous-position literal/match history lemmas focus2/0 x64 and native-used
State tally methods focus2/0 x86. They preserve token/histogram/ownership
frames and keep carried-match byte equality explicit. Encoder suites and the
new deferred-token reconstruction regression pass on both widths/profiles;
strict lint/format pass. Guarded development roots qualify2651/0 x64 and
2684/0 x86 (507 inputs, runtime0, rlimit40), with four/nine controls under
`evidence\2026-12-01-encoder-lazy-token-development`.

The following actual search/deferral/tally/cursor composition focuses1/0 x86.
It preserves full history and token-prefix progression with positive
consumption; equivalent emitted-position tally contracts recheck2/0.
Its explicit match/literal choice is not the complete lazy decision loop.
Guarded development roots qualify2651/0 x64 and2685/0 x86 (507 inputs,
runtime0, rlimit40), with four/eight controls under
`evidence\2026-12-01-encoder-searched-token-development`.

Actual slow post-match consumption now uses checked `finish_previous_match`
(1/0 x86), preserving clipped standard/rolling insertion, exact cursor/history
and reset flags. The composed search/token client now uses it (1/0 x86).
Native227/226 debug and228/227 release suites, expanded clipping regressions
and strict lint/format pass. Guarded development roots qualify2652/0 x64
and2686/0 x86 (507 inputs, runtime0, rlimit40), with four/ten controls under
`evidence\2026-12-01-encoder-lazy-consume-development`.

A retained-frontier client focuses1/0 x86: current-position insertion and
lookahead>=4 yield at most two missing positions after clipped consumption;
remaining lookahead>=2 gives complete retained links up to the cursor.
Short-tail/refill entry remains open; the following snapshot includes this client.

The native lazy insertion/search/filter transition focuses1/0 x86, with
shared recent-link proofs7/0 x64 and retained adapters14/0 x86. It derives
search entry from incoming past heads/recent links and handles start-zero
and short tails; only better lengths>=3 establish a new physical match.
Native suites pass228/227 debug and229/228 release, with strict lint/format.
Guarded development roots qualify2655/0 x64 and2691/0 x86 (507 inputs,
runtime0, rlimit40), with three/fifteen controls under
`evidence\2026-12-01-encoder-lazy-search-development`.

The following native deferral focuses1/0 on both widths. Its generalized
nonflushing step and terminating finite token loop focus3/0 x86, including
zero-start, empty input, short tails and final pending literals. They preserve
carried matching, check the actual lazy comparison and join token emission to
positive cursor movement and conditional retained chains. Explicit padding
and token capacity exclude refill/sliding/flush. Guarded roots pass2656/0 x64
and2695/0 x86 (507 inputs, runtime0, rlimit40); six x64 and thirteen x86
controls pass after the retained diagnostic-expectation correction.
Evidence: `evidence\2026-12-01-encoder-lazy-loop-development`.
This is native-helper composition, not the public slow-stream function;
these new edits are not covered by the preceding guarded snapshot.

The following initialized slow-profile token client and count induction
focus4/0 x86; actual fixed-frame emission/alignment focuses1/0. For any
prepared Window prefix within explicit padding, token and pending capacities,
levels4..9 and all seven widths produce a final fixed RFC payload equal to
that prefix, preserving pending ownership and untouched suffix. Native
roundtrip regression passes on both widths in debug/release; strict lint/format
pass. Guarded roots pass2656/0 x64 and2697/0 x86 (507 inputs, runtime0,
rlimit40) under `evidence\2026-12-01-encoder-lazy-wire-development`;
dedicated controls are batched with the subsequent input/output composition.

Actual input copy/accounting and raw-output delivery now compose with the
initialized producer, with the full lazy group focusing7/0 x86. The theorem
binds RFC output to original caller-input bytes, fully drains pending bytes,
initializes output and preserves its untouched complement. The expanded
native regression passes both widths in debug/release; strict lint/format pass.
Guarded roots pass2656/0 x64 and2699/0 x86 (507 inputs, runtime0, rlimit40)
in session `files\encoder-lazy-output-development` on C: to avoid low free
space on Q:. Two x64 and thirteen x86 controls pass with
the shifted-source RFC-postcondition diagnostic corrected. The original
failed expectation is retained.
Actual flush scheduling, public allocation/API binding and formal decoder
composition are not claimed.

Complete buffer/allocation frames then focus7/0 x86. Actual arena partition,
initialization, bounded lazy input0..16379, levels4..9, 32KiB Window, fixed RFC
wire, State write/read and full raw-arena recovery focus2/0; contracted
allocation/release composition focuses1/0. The native exact-boundary regression
passes both widths/profiles, with strict lint/format. Guarded roots pass2656/0
x64 and2702/0 x86 (507 inputs, runtime0, rlimit40) in session
`files\encoder-lazy-arena-development`; live bindings are checked. All two x64
and eight x86 controls pass after retained mutation frontend/diagnostic
corrections. Exact pins and the scoped audit pass, reconciling5070 control-input
hashes and70 guarded native records/62 nonempty test commands.
Existing release contracts check callback authority/range, not physical
deallocation by arbitrary C callbacks. Public ABI/loan binding and independent
contract approval remain open.

Post-audit focused development now excludes insufficient-input results when a
complete canonical payload code is present, and bounds incomplete symbols to
fewer than15 buffered bits. Shared lemmas focus2/0, native symbol reading2/0,
read/consume1/0, literal/distance readers1/0 each and owned BitReader payload
methods4/0 on both widths. All20 native payload tests pass per width/profile
in debug/release; strict lint/format pass. This does not yet prove the complete
payload/State loop or a formal lazy-wire decoder roundtrip.

The following focused extension proves finite fixed-payload completion using
actual owned-reader and Writer helpers (6/0 per width), plus an x86 physical
lazy encoder-output-to-decoder-input join (1/0). The bounded client reconstructs
input0..16379 at levels4..9 with a32KiB Window, preserves output suffixes and
returns the encoder arena. It requires the expected decoded length and is not
the public scheduling loop. All21 native payload tests pass per width/profile.
Unrestricted508-input roots pass2676/0 x64 and2723/0 x86 with runtime0.
All ten guarded native records and both exact pins pass. Initial composite
record-corruption controls exceeded rlimit40 and are retained as failures,
not semantic evidence. The corresponding actual native helper mutations
reject semantically, alongside payload-loop/EOB/header and physical-join
controls. The new scoped audit reconciles all21 controls (seven equivalents,
fourteen rejections),10668 control-input hashes and the root/pin/native records.
See session `files\fixed-decoder-development\fixed-completion-use-case-audit.json`.
The2514 full-tranche audit is not replaced.

Post-audit focused development removes the runtime decoded-length argument:
the fixed decoder now terminates on actual EOB mode, using a read-only copy of
the reader for lookahead and the existing actual record decoder for output.
A shared record-prefix lemma excludes EOB for nonempty records (1/0 BOTH).
Decoder module focus passes6/0 x64; changed loop/frame/physical join pass
2/0,1/0,1/0 x86. Native boundary regressions pass both widths/debug+release
and established lint/format. Unrestricted508-input roots pass2677/0 x64 and
2724/0 x86 with runtime0; all ten guarded native records and both exact pins
also pass. Updated controls pass11/14 cases. They pair equivalent/short input
lengths rather than pointer wrapping: the zero-offset wrapping probe also
failed readability, so the earlier offset-one rejection is not independent
evidence of shifted-pointer discrimination. This remains an experimental
helper composition, not the public State scheduler. The new scoped audit
reconciles nine equivalents/sixteen semantic rejections,12700 control-input
hashes and all root/pin/native receipts:
session `files\eob-decoder-development\eob-completion-use-case-audit.json`.

The next live extension adds native-used actual State reset/configuration
adapters, preserving untouched writer/work/allocation fields and the distinct
reset-keep versus cleared-Window outcomes. Window ownership mode is retained.
State module focus passes10/0 and reset helpers7/0 on both widths; all11
native reset regressions pass per width/debug+release with established
lint/format. Unrestricted508-input roots pass2680/0 x64 and2727/0 x86 with
runtime0; all14 guarded native records pass. Both exact pins and six controls
per width pass. The scoped audit reconciles four equivalents/eight semantic
rejections and6096 control-input hashes:
session `files\decoder-state-reset-development\state-reset-use-case-audit.json`.
Public InflateStream/C ABI ownership and scheduler composition remain outside
this field-wiring proof.

Previous guarded **development** roots: **2530/0 on both Windows widths**,
with499 source inputs and successful native harness execution under
`evidence\2026-11-28-retained-io-development`. They add conditional allocator
composition, initialized Window/arena recovery, exact final-buffer bytes and
metadata-preserving I/O retirement. They do not replace the audited2514 snapshot
or establish enclosing public API ownership.
Six frozen-source focused controls per width also pass, including rejection
of reads/writes through retired views and incorrect retained/final cursors.
See `evidence\2026-11-28-retained-io-development\focused-controls-final-{x64,x86}`.

Earlier stored-dispatch tranche: **2377/0 on Windows x64 and x86**
with exact raw-copy candidate pins,6 controls per target and492 source inputs under
`evidence\2026-11-27-stored-dispatch`. Forty-four guarded
native/quality commands include16 allocator,165 inflater and16 selected C API
tests per width,199 encoder tests on x64 and197 on x86 (also replayed with debug
accounting), plus release-mode inflateBack configuration, hash-slide,
output-accounting, BitWriter-output, schedule, input-settlement and direct-header
regressions, full-library checks for the State/data extraction and release
stored-history/Stream regressions. Controls reconcile2952 source hashes per width.

A separate conditional raw-input copy/accounting root now passes5/0 on both
widths, with one equivalent and three semantic controls, under
`evidence\2026-11-27-raw-input-copy-composition`. It uses the isolated
`Q:\src\verus-raw-copy` trusted-model candidate; independent review and State/API
joins remain open. `focus-writer-owner.ps1 -RawInputCopy` selects its minimal
root. These overlapping counts are not added to the2377 audited library root.
The buffered Window successor qualifies75/0 per width, including dependencies,
with one equivalent and six semantic controls under
`evidence\2026-11-27-window-raw-input-composition`; use
`check-raw-input-copy.ps1 -WindowInput` for its frozen qualification or
`focus-writer-owner.ps1 -RawInputCopy -Module encoder_window` for development.
State/stream joins remain open.
The Window-to-output successor qualifies77/0 per width with one equivalent and
nine semantic controls under `evidence\2026-11-27-window-raw-output-composition`;
`check-raw-input-copy.ps1 -WindowOutput` selects that independent root.
It proves modular stored-payload output accounting, not the remaining
Pending/State/whole-stream joins.
The consumed-input history-tail successor qualifies79/0 per width, with one
equivalent and twelve semantic controls, under
`evidence\2026-11-27-input-tail-composition`.
`check-raw-input-copy.ps1 -InputTail` selects this root. Both actual stored
history branches use the checked suffix-recovery/copy method; no further
trusted API was added. Driver/State and end-to-end induction remain open.

The actual State header/output successor qualifies2304/0 unrestricted roots per
width, with exact pins, six controls and40 guarded native records under
`evidence\2026-11-27-stored-state-output`. Development uses
`focus-writer-owner.ps1 -Module stored_state_cases`; full qualification uses
`verify-slice-writer.ps1 -StoredState`. It frames all non-writer State fields and
joins canonical stored headers to physical output. Opaque untouched CRC data
does not supply a SIMD/checksum contract. Actual State initialization, payload/
history transitions, driver loops and repeated stream entry remain open.
The subsequent actual State sliding/direct-copy history method now has focused
all-byte/state-frame proofs and native boundary regressions. Use
`focus-writer-owner.ps1 -Module stored_history_cases` with the isolated raw-copy
candidate; `verify-slice-writer.ps1 -StoredHistory` selects its full successor
root. Its roots/exact pins pass2310/0 per width and42 guarded native records pass;
all six controls per width and the audit pass under
`evidence\2026-11-27-stored-state-history`. Its native receipts select the x86
acceptance explicitly with `audit-blocker-evidence.ps1 -NativeAcceptanceTarget x86`.

Post-snapshot development joins actual State block selection/buffered emission
and four actual Stream operations: pending flush, direct raw copy, Window
payload output and raw refill. Use `focus-writer-owner.ps1 -Module
stored_stream_cases` with the raw-copy candidate (18/0 combined x86), or
`-Module stored_stream_cases::stream` (4/0 x64). Full successor qualification
uses `verify-slice-writer.ps1 -StoredStream`; unrestricted roots pass2321/0
per width under `evidence\2026-11-27-stored-stream-transitions`, with exact
pins,44 guarded native records, six controls per width and the completed audit.
The allocator proxy frames
unchanged callback data only. Driver loops, entry/return resources, actual
stored decoding and whole-stream/RFC induction remain open.
Later live-source development joins actual buffered sliding/refill with exact
queued-prefix preservation and full Window framing (combined x86 focus20/0),
then actual Stream header serialization/physical output (Stream focus6/0 x64).
Native encoder192/190 and the new sliding-boundary regression pass. These
changes are not covered by the frozen2321 snapshot.
The further actual direct-block composition joins header, Window/input payload,
physical output and accounting into a canonical stored-block relation.
Combined x86 focus passes23/0; native encoder193/191 and strict lint pass.
The isolated block focuses1/0 on x64; three Stream release regressions pass per
width. `verify-slice-writer.ps1 -StoredDirectStream` selects the new unrestricted
roots, passing2327/0 per width under `evidence\2026-11-27-stored-direct-stream`;
exact pins, six controls per width and44 guarded native records are audited.
This remains a conditional single-block result, not a stream/entry-return proof.
Post-freeze development extracts the production raw direct loop with a
chronological canonical-block trace, FIFO source intervals, output guards,
bounded accounting, final-selection correctness and an output-decreasing
termination measure. The trace module focuses4/0 on x64; the composed Stream
root focuses26/0 on x86. Native encoder194/192, four release Stream regressions
per width and strict lint pass. Method-local solver isolation retains rlimit40.
The new loop is outside the frozen2327 hashes. Its unrestricted roots pass2330/0
per width under `evidence\2026-11-27-stored-direct-batch`, using
`verify-slice-writer.ps1 -StoredDirectBatch`; exact pins and44 guarded native
records pass. Control retries use first-error diagnostics at unchanged rlimit40;
the original mixed semantic/resource-limit attempts remain unaccepted.
Both retries pass (equivalent2330/0, five negatives2329/1 per width). The audit
passes with `-ControlDirectoryPrefix controls-retry -ControlsUseInitialAcceptance
-StoredDirectBatch`, reconciling2880 control-input hashes per width.
The subsequent actual direct-loop/history composition focuses27/0 per width
with exact chronological wire, retained Window contents and metadata frames.
Native encoder195/193, five release Stream regressions per width and strict
lint pass. This live-source join is outside the frozen2330 snapshot.
Later buffered fallback proves physical output plus its Pending suffix and the
remaining unencoded Window queue. A sequence lemma joins it to the direct trace,
and the production raw level-zero `NoFlush`/`Finish` driver now composes both
branches and their status results. The actual State/Stream focus passes30/0 per
width; native encoder197/195, seven release Stream regressions per width and
strict lint pass, including fragmented public-API roundtrips through inflate.
Unrestricted roots pass2334/0 on both widths with483 frozen inputs.
Exact pins pass2334/0 per width and all44 guarded native/quality records pass;
both six-case control suites and the final audit pass under
`evidence\2026-11-27-stored-raw-driver`
with `-StoredRawStream`. This remains a resource-conditional per-call driver
theorem, not public-controller, repeated-entry or decoder/fair-supply verification.

Later actual raw-controller pending drain, status, rejection and return handling
is checked against a repeatable State predicate and chronological Pending/new-wire
relation. Controller focus5/0 and composed focus35/0 per width pass at rlimit40;
native encoder199/197, nine release Stream regressions per width and strict lint
pass. This is post2334 development. Common public validation/error-message handling,
resource ingress, repeated-call history and decoder/fair-supply proofs remain.

The conditional empty-State history base and a checked client invoking the actual
controller now preserve global accepted/encoded/queued input and canonical
emitted/Pending wire, including drains after Finish. The StreamEnd client theorem
has no queued/pending suffix. Composed focus43/0 per width passes.
Unrestricted roots and exact pins pass2347/0 per width with485 frozen inputs.
All six controls per width and44 guarded native records pass; the final audit
reconciles2910 control-input hashes per width under
`evidence\2026-11-27-stored-controller-history` with `-StoredControllerHistory`.
Actual State/resource acquisition, common public validation/message handling,
environment resupply, decoder composition and fair-supply progress remain open.

Post-freeze actual stored-header/cache-reset and payload-copy routines now compose
with a complete-buffer executable decoder-method client. It follows BFINAL,
terminates across canonical frames, preserves next-input/output tails, and joins
completed encoder history to exact reconstruction of accepted input. Composed
focus passes58/0 per width at rlimit40; native inflater165/165, two release decoder
regressions per width, formatting and strict lint pass. Unrestricted roots and
exact pins pass2362/0 per width with487 inputs; all44 guarded native records pass.
All six controls per width pass (equivalent2362/0, five negatives2361/1);
the completed audit reconciles2922 control-input hashes per width under
`evidence\2026-11-27-stored-roundtrip` with `-StoredRoundtrip`. This conditional
client is not the actual enclosing inflate State/public controller or arbitrary
fragmented-call/resupply/fair-supply proof.

The post2362 State extraction now frames real stored-start/copy and block-header
operations, including BFINAL and the borrowed gzip header. Its canonical-frame
client calls those actual methods without claiming the enclosing Mode dispatcher.
Composed focus passes67/0 per width at rlimit40 (State/client focus9/0 on x64).
Full native libraries410/407 (one x86 ignore),16 selected C API tests per width,
no-std, formatting and strict lint pass. The later header extraction passes all165
inflater tests per width and strict lint.
Its unrestricted roots pass2372/0 per width with491 inputs under
`evidence\2026-11-27-stored-decoder-state` with `-StoredDecoderState`.
Exact pins pass2372/0 per width and all44 guarded native records pass. All six
controls per width pass (equivalent2372/0, five negatives2371/1). The completed
audit reconciles2946 control-input hashes per width.

Post2372 actual BFINAL guard/alignment also joins the State frame client:
composed focus70/0 per width and native inflater165/165, strict lint and formatting
pass. It preserves following input and unrelated State/output; the remaining
Mode/return/resource-resupply composition is still open.

The actual Stored/CopyBlock dispatcher and its NoFlush/Finish State-frame client
now compose72/0 per width (State/dispatch/client focus14/0 on x64). They preserve
partial/invalid header distinctions, Trees/output yields and next-Mode choices.
All165 existing inflater tests per width and two new dispatcher regressions in
both debug/release per width pass; strict lint and formatting pass. These changes
remain outside the2372 frozen snapshot; enclosing controller/resource joins remain.

The dispatcher snapshot now passes unrestricted roots and exact pins2377/0 per
width with492 inputs and44 native records under
`evidence\2026-11-27-stored-dispatch`. All six controls per width pass
(equivalent2377/0, five negatives2376/1); the completed audit reconciles2952
control-input hashes per width.
Subsequent complete-buffer State stream/history composition passes76/0 per
width. The actual TypeDo dispatcher then joins that client, including final
Check transition, all block kinds and fixed-table/Trees behavior, composing78/0
per width (State/dispatch/client20/0 on x64). The client requires an initially
clear BFINAL flag and supplied complete input/output. Native inflater167/167,
two new debug/release TypeDo regressions per width, strict lint and formatting
pass. These changes are outside2377; enclosing mode commits/returns, raw terminal
steps and formal cross-call resource/suspension policy remain open.

Actual return/error framing, Mode publication, Type flush policy and Length
termination now compose83/0 per width. The raw completed-history client returns
StreamEnd with published Done. Actual input resupply/output-owner replacement
and an exhausted-input payload-resumption client then compose86/0 per width
(State/client28/0 x64), preserving cached bits, retired output ownership and exact
minimum-budget progress. Native inflater171/171, release resupply regressions
and quality gates pass. Public capability acquisition, same-buffer recycling and
arbitrary fragmented-call/fair-supply induction remain open. A new
`-StoredDecoderControl` frozen qualification is complete under
`evidence\2026-11-27-stored-decoder-control`: unrestricted roots2391/0 per width,
495 inputs and verifier/runtime exits0. Exact pins2391/0 per width and all48
native records pass. All six controls per width and the final audit pass,
reconciling2970 control-input hashes per width;2391 is now latest audited.
Post-freeze stored-header conservation/resupply composes87/0 on both widths.
A byte-split/empty-offer valid/invalid-header regression passes in
debug/release per width, with lint/format. Arbitrary scheduling remains open.
Output-only resumption and positive-offer progress then compose88/0 per width
(the new function alone passes1/0 each). Zero offers may stall; scheduler
fairness is not assumed to be proved.
Finite header schedule induction now composes91/0 per width, preserving exact
cached prefixes and deciding LEN/NLEN after four positive offers, with arbitrary
zero offers permitted. This remains a supplied-capability phase theorem rather
than a complete public streaming theorem.
Finite payload-input scheduling then composes93/0 per width, retaining a
sufficiently large Writer and preserving exact output prefix/tail and ownership.
It permits zero offers and completes after at least the initial payload length
in positive offers. Body/frame/multi-frame and completed encoder-history clients
then compose100/0 per width, reconstructing accepted input through finite
per-phase schedules. The unchanged native checksum-selection predicate brings
the composed focus to101/0 per width. Native inflater174/174 tests per width,
two scheduling regressions in both profiles/widths, lint and formatting pass.
Qualification with `-StoredDecoderSchedules` has roots/pins2406/0 per width,
495 inputs and50 passing guarded native records. All six controls per width
and the final audit pass, reconciling2970 control-input hashes per width;
2406 is the audited input-schedule milestone.
The post-freeze output-owner schedule and retained-output drain compose107/0
per width, preserving retired/unused owners, exact input/output chronology and
residual capacity. They allow zero output and absent/partial input; sufficient
total capacity guarantees draining the available payload. The new native
regression passes debug/release on both widths, lint and formatting.
Simultaneous payload input/output scheduling then composes111/0 per width,
including owner identities, output tails, chronological bytes and residual
capacity. The body-level header/payload resource join passes1/0 in x64 function
focus; its combined native regression passes all four profiles and lint/format.
The frame, multi-frame IO induction and completed encoder-history wrapper then
compose118/0 per width. The conditional raw stored roundtrip now covers finite
phase-separated input offers and output-owner replacement, exact accepted bytes
across retired/current Writers, unused owners, untouched tails, capacity
conservation and Done/StreamEnd. Native multi-frame IO checks pass all four
profiles and lint/format. New `-StoredDecoderIo` roots/pins pass2423/0 per width,
with496 inputs and52 guarded native records. All corrected controls and the final
audit pass, reconciling2976 control-input hashes per width;2423 is the IO milestone.
Public cross-phase scheduling, resource acquisition
and the enclosing production controller/accounting remain open.
The post2423 actual public counter/pointer settlement helper composes121/0 per
width; the State stored-copy/accounting client passes1/0 in x64 function focus.
It preserves owners and derives exact copy deltas and native-width totals.
The enclosing caller still must establish reader-origin, ownership and
checkpoint premises. The equivalent extracted final-return policy uses explicit
variant patterns; expanded focus passes123/0 per width and the exhaustive
native comparison preserves the original predicate. Both new regressions pass
all four profiles and lint/format. These changes are outside the frozen2423 source.
Actual public call-entry setup and supplied CopyBlock resume composition then
pass126/0 per width; native Window-update policy and checksum-disabled history
composition pass128/0 per width. The client includes exact output/counters,
typed partial-progress results, returned owners and bounded Window history under
explicit valid supplied-resource premises. Actual data_type encoding passes
control-module focus8/0 on x64; expanded composition passes130/0 per width. Native181
inflater and11 selected C API tests per width plus new entry/history regressions
and quality checks pass. These joins do not establish public resource acquisition
or the enclosing dispatcher, and were developed after2423.
New `-StoredDecoderCalls` roots/pins pass2435/0 per width and54 main plus2
control-flow guarded native records pass. All six controls per width pass
(equivalent2435/0, five negatives2434/1); the final audit reconciles2982 control-
input hashes per width. This closes2435, superseded below. The later actual Stored/CopyBlock branch
disposition is shared by production dispatch and the supplied CopyBlock client;
module focus passes3/0 on x64, with182 inflater and11 selected C API tests per
width, the branch regression in both profiles, lint and format passing.
Branch composition passes131/0 per width; extending the supplied CopyBlock
call through raw BFINAL completion raises composition to132/0 per width.
The actual-dispatch completion regression passes both profiles per width,
including empty completion, exhausted input/output, native modular totals and
guards. These later changes remain outside the frozen call-helper qualification.
Finite output resupply through the supplied call client subsequently composes
134/0 per width, including zero-capacity calls, exact chronological output,
unused owners and cumulative modular counts. Its repeated actual-dispatch
regression passes both profiles per width, lint and format. It starts from
supplied BFINAL CopyBlock State and offers the full remaining payload each call;
arbitrary input offers and nonfinal call transitions are not claimed.
The next generalization covers finite paired input/output offers, including
zeros, under a sufficient sum of pairwise offer/capacity minima. It preserves
retired tails and reoffers unconsumed input from the next unread position.
Composition passes135/0 per width; the updated native regression passes all four
profiles, lint and format. Header-crossing/nonfinal calls and public capability
acquisition remain open. New `-StoredDecoderCallIo` unrestricted roots pass2440/0
per width with497 inputs; all58 main plus2 control-flow guarded native records
pass with nonempty test selections. Exact pins pass2440/0 per width; all six controls
pass (equivalent2440/0, five negatives2439/1), and the final audit reconciles2982
control-input hashes per width. This closes2440, superseded below.
Post-freeze partial/invalid stored-header calls compose137/0 per width.
The same-source Reader pointer producer focuses1/0 per width, and native
cached-header/invalid-tail/accounting regressions pass all four profiles,
lint and format. Window geometry and input/output capabilities are supplied;
successful header-to-payload transitions remain a subsequent join.
That next join handles nonempty successful headers ending at the offered input
boundary under NoFlush/Finish; composition passes138/0 per width and the expanded
native regression passes all four profiles, lint and format. Empty successful
blocks and header-crossing input offers are not included.
The canonical nonempty final-body header-plus-payload caller then composes139/0
per width, preserving exact bytes, output owners/tails and native-width totals
including the header input. It starts with supplied Stored State/BFINAL and
backing permissions; block-tag ingress and the enclosing dispatcher are not proved.
The subsequent final-tag caller removes the BFINAL premise by reading the actual
canonical tag: Reader producer focuses1/0 per width and tag client3/0 on x64.
Its complete nonempty tag/header/paired-payload composition passes143/0 per width,
with exact modular accounting, decoded output and owner/tail preservation.
The actual-dispatch regression passes all four target/profile combinations,
strict lint and formatting. These developments remain outside frozen2440;
public capability acquisition and the enclosing dispatcher are still open.
Empty final bodies are subsequently included at144/0 per width: the header call
reaches StreamEnd without a payload call, and all unused output owners remain.
All13 stored-dispatch regressions pass all four profiles, lint and formatting.
Generalized final/nonfinal tag/body/frame callers then compose145/0 per width.
Nonfinal completion at an exact block boundary yields TypeDo starvation, while
final completion yields Done; both empty and nonempty bodies preserve the
output owners/tails and modular counts. All13 expanded native regressions pass
all four profiles and quality checks. Use `-Module stored_stream_cases` for
focused composition, with narrower tag/header/CopyBlock and schedule function
selectors for development. New `-StoredDecoderFrames` unrestricted roots/exact pins
pass2450/0 per width with497 inputs and whole-crate markers under
`evidence\2026-11-28-stored-decoder-frame-calls`. All62 main plus2 control-flow
guarded native records pass, with56 nonempty test commands. All six controls per
width pass (equivalent2450/0, five negatives2449/1), and the final audit reconciles
2982 control-input hashes per width.2450 is now latest fully audited. Replay adds
`-NativeAcceptanceTarget x86` to select the native receipts. Multi-frame call induction, cross-phase chunks, public
acquisition and the enclosing dispatcher remain open.
After freezing2450, body/frame contracts also expose the whole retired-output
prefix, including the empty header Writer. Schedule-module focus passes22/0
per width; this induction prerequisite is outside frozen2450 and changes no
runtime behavior or trusted contracts.
The completed-history caller subsequently composes finite phase-separated frame
calls, proving reconstruction of accepted encoder input, Done, exact cumulative
modular input/output totals, valid retired Writers and exact unused output
prefixes. Schedule focus passes25/0 on x64; full stored composition passes148/0
on both widths. A checked wire-interval lemma keeps the loop within rlimit40.
All14 stored-dispatch regressions pass all four profiles and quality checks.
This is post2450 development; actual enclosing dispatch, arbitrary cross-phase
chunks, public capability ingress/recycling and global indexed owner/tail framing
remain open.
Successful cached-header calls now cross into payload while counting only newly
consumed bytes, preserving output tails and allowing final input tails. Nonfinal
offers remain bounded at their body end. Parent focus passes148/0 per width;
all15 stored-dispatch tests pass all four profiles and quality checks. Production
TypeDo dispatch and proof clients subsequently share checked `finish_type_action`
for continuation/starvation/fixed-tree yield/invalid-type publication. Parent
composition passes149/0 per width;188 inflater,2 release type and11 selected C API
tests pass per width, with lint/format. Both extensions remain outside frozen2450.
Header/payload crossing subsequently composes through body/frame/history calls:
remaining paired capacity excludes already copied bytes, resumption reoffers
unconsumed input, and completed bodies leave later outputs unused. Body focus1/0
on x64 and schedule focus25/0 per width pass; all15 stored-dispatch regressions
pass four profiles and quality checks. Tag boundaries and arbitrary partial-header
schedules remain open in this call-level composition.
New history-call roots and exact pins pass2454/0 per width,497 inputs and70
guarded native/quality records. Six controls per width and the final audit pass,
reconciling2982 control-input hashes per width;2454 is latest fully audited.
Replay uses `-StoredDecoderHistory -ControlDirectoryPrefix controls
-ControlsUseInitialAcceptance -NativeAcceptanceTarget x86`.

The subsequent cross-phase frame composition passes174/0 per width. Supplied
calls now preserve a canonical frame cursor across arbitrary tag/header/payload
splits and output starvation. A finite paired schedule proves exact payload,
output owners/tails and public totals, and completion under
`sum(min(input_offer, output_capacity)) >= frame_wire_length`. This sufficient
budget is conservative; pairs are consumed from the end of the vectors.
Both widths pass18 traced-release stored regressions. Completed qualification uses
`-StoredDecoderCrossPhase` under `evidence\2026-11-28-stored-decoder-cross-phase`;
roots and exact pins pass2479/0 per width. All11 controls per width and70
guarded native records pass; the audit reconciles5467 control-input hashes per
width.2479 is now latest audited. Cross-frame arbitrary calls and public resource ingress
are not covered by this new within-frame join.

The subsequent complete-history composition passes176/0 per width. It joins
arbitrary within-frame paired schedules to the actual encoder-history relation,
preserving exact accepted bytes, retired/unused output resources and modular
totals through raw Done. Expanded multi-frame regressions pass within the18
stored tests per width. Offers remain capped at frame boundaries.
`-StoredDecoderCrossPhaseHistory` qualification is audited under
`evidence\2026-11-28-stored-decoder-cross-phase-history`:2481/0 roots and exact
pins per width,12 controls per width,70 guarded native records and5964
reconciled control-input hashes per width.2481 is latest audited.

Post-audit development proves initial calls spanning arbitrary prefixes of
multiple frames: composition179/0 per width and19 stored native tests per
width. Checked cached-header/payload normalization and exact cursor/progress/
suffix lemmas now support actual resumed calls and `supplied_cross_frame_calls`.
Full stored composition passes191/0 per width, with20 stored native regressions
per width. Finite paired offers/output capacities may cross frame boundaries,
with byte-sized offers and sufficient budget `sum(min(offer, capacity)) >= wire_length`; exact decoded
bytes, raw completion, modular counters and output-owner framing are preserved.
This newer source is not covered by frozen2481; `-StoredDecoderCrossFrame`
qualification is now audited. Public capability acquisition/recycling remains open.
CrossFrame unrestricted roots/exact pins pass2496/0 per width;70 guarded native
records pass with62 nonempty test selections. Thirteen controls per width pass
and the audit reconciles6461 hashes per width; this is the preceding2496 audit.
Post-freeze development widens offers to the full `u32`
range (schedule2/0 per width) and joins actual borrowed output construction to
resumed control (1/0 per width). These changes are outside frozen2496.
The two extensions compose193/0 per width. Terminal State teardown and output
capability recovery then compose195/0 per width; recovery of the unchanged
input capability also passes1/0 on both widths. These clients do not
establish retained-State recycling or C allocator acquisition. The separate
empty-slice constructor gap is addressed in an isolated shared-slice candidate:
shared `as_ptr` gains only non-null/aligned pointer shape, no contents,
permission or stable identity. Both vstd builds pass2354/0 and nine pointer
regressions pass; independent model approval remains pending. Current live
development uses `Q:\src\verus-shared-slice` and its
`source\target-verus\shared-slice-candidate\target-verus` build.
The actual empty reader constructor focuses1/0 and the reader module38/0 per
width. Actual State initialization frames a supplied CRC-fold value (1/0 x64);
shared raw Head normalization then connects construction to terminal input/
output recovery (2/0 x64), removing the supplied-State premise. Native194
inflater tests per width, lint and formatting pass. The new
`-StoredDecoderConstruction` roots and exact pins pass2505/0 per width with497
source inputs, and70 guarded native/quality records pass. Fifteen controls per
width match expectations and the final audit reconciles7455 hashes per width;
The2505 Construction snapshot is retained. All62 test commands select nonzero tests.
A post-freeze proof-only client derives physical wire equality from completed
encoder history and composes construction/recovery (1/0 per width), without a
supplied decoder State. The recovery chain also exports the actual returned
`StreamEnd`; full stored composition passes200/0 per width. These changes
are outside frozen2505.
The following detached-reader client focuses2/0 per width and its strengthened
actual priming contract1/0 per width. It preserves cached word/count while
removing the input loan under clean-cache/count<64 premises, without a
lifetime cast. State reconstruction then returns its retired Writer separately
to settle the loan in the caller's scope. The resumed-call client focuses1/0
per width, retaining State while recovering both input/output capabilities,
with exact bytes, cursor, return code and counters. Owned-empty-Window and
no-header premises remain. A fixed-buffer reuse loop then focuses2/0 on x64,
proving termination and exact logical output observations while preserving
the physical suffix beyond its high-water mark. All remaining input and
nonzero output capacity provide its progress policy. Including the constructor
wrapper, full stored composition passes208/0 on both widths; public heap/API
integration remains open.

The recycling snapshot now has2514/0 unrestricted roots and exact pins per
width, plus70 passing native/quality records (62 nonempty test commands).
All17 controls per width pass (equivalent2514/0, sixteen negatives2513/1), and
the final audit reconciles8449 hashes per width.2514 is the latest audited snapshot.
Subsequent live `Window::rebind_owned`
focuses1/0 per width and preserves nonempty storage, history and metadata.
The Window module composes23/0 on both widths; generalized State/call clients pass on
x64. The repeated-call nonempty-history extension focuses2/0 on x64 after
isolating suffix algebra and hiding `frame_cursor`, without raising rlimit40.
Including actual nonempty initialization, full stored composition passes211/0
on both widths. These live extensions are outside the frozen2514 snapshot.
The subsequent owned-arena client composes213/0 per width, including actual
partitioning and State-slot write/read before and after decoding, followed by
whole-arena recovery using the original base/size retained in completed State.
It requires supplied arena ownership and valid layout; it does not bind C
allocator callbacks or prove public buffer-loan retirement.
The next conditional allocator client composes217/0 on both widths: the
existing Rust callable contracts now bracket arena initialization, repeated
decoding and full reclamation. Allocation failure returns `MemError` without
changing buffer owners; success observes exactly the accepted bytes and
passes original allocator base/size/authority to the release callback.
Guaranteed successful allocation implies `StreamEnd`. This is post2514
development, with no new trust or library runtime changes; actual C callback
binding, independent model approval and public retained-I/O retirement remain
open.
Fresh guarded development roots pass2525/0 per width with499 inputs and
successful native harness execution under
`verus\evidence\2026-11-28-stored-allocator-development`; these are not a new
full pinned/control/native audit. The audited headline remains2514/0.
Four focused controls per width pass on frozen copies: equivalent4/0 and
three3/1 rejections for false allocation success, wrong release base and
lost input totals. See `focused-controls-final-{x64,x86}\results.json`
beneath the development evidence directory.
The next live continuation proves the final reused output prefix is the
accepted-payload suffix of length `last_written`. Metadata-preserving
Reader/Writer/State retirement then composes218/0 on both widths: access
permissions are released while raw pointers, cached bits and output cursors
remain intact, and the next call reactivates I/O through checked replacement.
The native public-call setup tests pass3 per width with lint/format. These
helpers are not yet integrated into the enclosing public API; dormant views
must never be used for storage access before replacement. This is live work
beyond the frozen2525 development receipts, not a new audited headline.
A later correction fixes pre-existing B14: Stored/Yield
after a Trees header must publish CopyBlock, not Stored. The corrected helper
focuses1/0, and native189 inflater/16 release stored plus4 C API tests per
profile/width pass. This fix is not included in the frozen2454 receipts.
Its parent composition passes149/0 per width. The next production shared
Type/TypeDo/Stored/CopyBlock loop focuses2/0 on x64 for termination and exact
reader/output-owner framing; parent composition passes151/0 on both widths.
Native189 inflater,16 traced-release stored and12
selected C API tests pass per width, plus lint/format. The subsequent functional
join passes162/0 per width: the actual loop refines a terminating bit-level
interpreter with exact output/remainder, BFINAL, remaining length, exit and
diagnostic. Supplied tag, header/payload and payload calls now invoke that loop,
so existing frame/history schedules compose through production control flow.
Explicit cache exits, flag framing and zero-copy owner identity retain their
previous physical accounting/resource contracts. No trust or solver-limit
increase was needed. This development join is outside2454 and is not
independent normative/model approval.
Frozen controller roots and exact-pin replays pass2467/0 per width,497 inputs
and70 guarded native records. Both eight-control runs are unaccepted: the
stored-Yield/B14 negative also exhausts the controller-loop rlimit40 (2465/2).
The other seven cases have expected counts. An isolated x86 prover-context
probe rejects only the intended defect2466/1 at unchanged rlimit40. The live
controller uses per-function isolation and focuses12/0. Fresh terminal/history
roots and exact pins pass2469/0 per width with497 inputs. All9 controls per
width and70 guarded native records pass; the completed audit reconciles4473
control-input hashes per width.2469 is now latest fully audited. Replay uses
`-StoredDecoderTerminal -ControlDirectoryPrefix controls
-ControlsUseInitialAcceptance -NativeAcceptanceTarget x86`.
The subsequent complete-buffer history join passes163/0 per width. Canonical
frame/history induction lets the State stream client use one real controller
call for all frames, preserving exact accepted bytes, arbitrary retained input
tails and non-fixed table descriptors. This contract/proof-only continuation
is outside the2467 frozen snapshot.
Sharing raw terminal completion between the outer dispatcher and these clients
then passes164/0 per width, with189 inflater,16 traced-release stored and12
selected C API tests per width plus quality checks. Wrapped/non-Check exits
are unchanged. This later join is also outside frozen2467.
Finite phase-separated input/output schedules are checked with supplied
capabilities and sufficient aggregate output. Arbitrary public cross-phase
chunks, complete outer dispatch/accounting induction and ownership acquisition
remain open.

The encoder's actual Window constructor and accessors now carry canonical
storage permissions in verification builds. Their allocated client proves
exact writes, interior frames and scoped permission recovery; the preceding
2092/0 owner snapshot has8 audited controls per width. The native fill_window
sliding adapter now preserves ownership, exact bytes and metadata, and generic
input/RLE history relations. Its allocated client recovers the slid contents
and deallocates with the original capability. SymBuf initialization now carries
the same canonical ownership, clears uninitialized storage through `MaybeUninit`,
and exposes only its initialized prefix. Literal-write ownership and an arbitrary
bounded literal-block client are audited at2106/0. Match tally is audited at2108/0.
Clone ownership qualifies2110/0 after explicit proof steps address a failed
equivalent control. Owned Huffman and RLE batch adapters and their composed
Window/SymBuf clients qualify2114/0 and2117/0, respectively, each with six
audited controls per width. Exact RLE match-counter accounting is now also
audited at2117/0, with its own six controls per width and arbitrary initial
counter client. The unchanged check count does not mean unchanged source.
Native generic hash sliding subsequently qualifies2120/0 roots/pins on both
widths with26 guarded native/quality checks and5 audited controls per width.
The following typed `State.prev` owner and allocated hash-slide/release client
qualify2129/0 roots/pins on both widths with26 guarded native checks and6
audited controls per width.
The fixed `State.head` owner, checked clear and allocated release client then
qualify2139/0 with26 guarded native checks and6 audited controls per width.
Its audit uses `-HashHead -ControlsUseInitialAcceptance`, because the mutation
receipts reference the initial accepted full roots rather than their pin replays.
The paired head/previous-link insertion adapter and repeated-insertion client
qualify2141/0 with6 controls per width. Native hash arithmetic and its conditional
owned-insertion client then qualify2154/0 with5 controls per width.
That arithmetic audit uses `-HashValue -ControlDirectoryPrefix controls-corrected`;
the initial wrong-factor control exhausted the resource limit, while a concrete
input1 corruption gives an actual semantic rejection.
An actual hash-dispatch probe passes2/0 on x86 but hits Verus's unsupported
unsafe `force_target_feature` attribute on x64. Frozen diagnostic evidence is
under `evidence\2026-11-26-hash-dispatch-boundary`; probe edits were removed,
without suppressing the attribute or adding trust.
Actual standard/rolling insertion producers subsequently qualify2158/0, and
their physical Window input readers qualify2161/0, each with5 controls per
width and26 guarded native checks. The latter audit uses
`-HashInput -ControlsUseInitialAcceptance -ControlDirectoryPrefix controls-corrected`.
Its original missing-contract control rejected correctly, but needed the
runtime-assertion panic diagnostic rather than a proof-assertion diagnostic.
Both actual batch loops and arbitrary two-batch composition clients now pass
focused proofs and2171/0 unrestricted roots/pins. The rolling snapshot has5
audited controls per width. The standard-only counter mutations exposed solver
resource exhaustion; locally revealing opaque recurrence models resolves the
focused count-control failure. The strengthened eight-control joint qualification
passes under `evidence\2026-11-26-hash-batches-final`: two equivalents and six
semantic rejections per width, with3672 control-input hashes per width.
The allocated three-owner batch/recovery client then passes2176/0 unrestricted
roots and exact pins, plus26 guarded native checks. Its six-control qualification
passes under `evidence\2026-11-26-hash-batch-release`: two equivalents, three
semantic rejections and one borrow rejection, with2754 control-input hashes
per width. Its audit corrects a source-location matcher, not the frozen controls.
Both batch contracts now additionally preserve zero-or-earlier table positions,
propagated through split calls and the allocated client. This ghost-only
continuation qualifies2183/0 roots/pins, six controls per width and26 guarded
native checks under `evidence\2026-11-26-hash-history`. Its audit reconciles459
inputs and2754 control-input hashes per width.
The actual encoder Window now additionally supports owned nonempty canonical
storage and consuming recovery. A client returns it from allocation, resumes
arbitrary finite write sequences and frees with the original capability.
Storage/Window/client focuses pass15/0,14/0 and7/0 on both widths. Initial
2199/0 roots pass, but strict Clippy required explicitly recording the two
not-yet-wired native State entry points with scoped non-test dead-code
expectations. Corrected roots/pins qualify2199/0 with seven controls per width
and26 guarded native checks under
`evidence\2026-11-26-persistent-encoder-window-corrected`. The audit reconciles
459 inputs and3213 control-input hashes per width; the original failed native
attempt is retained.
This does not yet prove the actual combined State or C interface.
The following qualified continuation uses that same ownership model in
the existing production Window constructor and both typed hash table owners.
It removes the duplicate owned Window constructor, preserves ownership kind
through actual insertion/batches, and checks return/resume/free across arbitrary
finite batch request lists. All affected module focuses, the78/0 ownership-client
focus and native lifecycle regressions pass on both widths. Full roots/pins
qualify2208/0 with9 controls per width,4131 reconciled control-input hashes per
width and26 guarded native checks under
`evidence\2026-11-26-persistent-tables-corrected`.
The witness retains three separate canonical allocations and does not
bind external callbacks or publish the native combined State.
The decoder Window now also supports owned storage through its existing native
constructor/clone/recovery entry points. Checked recovery settles borrowed
futures or moves out the owned permission. Arbitrary chunk/take/restore clients
retain chronological history and padding, then clone and free independent
allocations. Storage/Window/all-client focuses pass16/0,21/0 and87/0 on both
widths; native lifecycle regressions and strict lint pass. The original2218/0
roots/pins under `evidence\2026-11-26-persistent-decoder-window` are unaccepted:
native C API compilation found that narrowing the public Window constructor
broke libz-rs-sys. Restoring public native APIs and exposing only their ghost
contract model fixes that regression; C API tests pass on both widths.
Corrected qualification is audited under
`evidence\2026-11-26-persistent-decoder-window-corrected`.
Its corrected roots/pins now pass2218/0 on both widths and all26 guarded native
checks pass; eight controls and3672 control-input hashes per width are audited.
That audit uses `-PersistentDecoder -ControlsUseInitialAcceptance
-ControlDirectoryPrefix controls`, preserving the existing frozen receipt paths.
The actual SymBuf now also supports persistent owned storage and independent
clone/recovery. All producer contracts preserve ownership kind. Allocating
literal-schedule clients preserve exact records and histograms, free the source
before using its clone, and recover the original deallocation authorities.
Owner/client focuses pass13/0 and93/0 on both widths; native lifetime tests and
strict lint pass. Unrestricted roots/pins pass2225/0 with26 guarded native checks
under `evidence\2026-11-26-persistent-symbols`. Eight controls per width are
audited, with3672 reconciled control-input hashes per width. Missing tally
ownership rejects both producer and client queries; the other semantic mutations
reject one query each. The audit requires the intended diagnostics and locations.
Persistent encoder State, raw external-input copying, general LZ-search and
complete streaming remain open. These tranches add no trusted primitive.
The next Pending owner tranche checks the actual constructor, initialized read,
reset/advance/rewind/extend, clone and consuming capability recovery. Allocated
queue schedules preserve exact cursor/bytes; borrowed recovery preserves extent
as well as contents and pointer. Owner/client focuses pass11/0 and100/0 on both
widths, with six native Pending tests per width and strict lint passing.
Both roots under `evidence\2026-11-26-pending-owner` hit resource limit40 in
`dynamic_stream::emit`. Opaque sequence representations resolve it without
changing contracts or limit40. Corrected roots/pins pass2243/0 per width under
`evidence\2026-11-26-pending-owner-corrected`; all26 native checks and nine controls
per width pass. Its audit reconciles460 inputs and4140 control-input hashes per width.
The following send/flush/align ownership join
focus-checks14/0 for the owner and2/0 for a finite-field schedule on both widths;
seven Pending tests per width and strict lint pass. Roots/pins pass2248/0 per
width with26 guarded native checks under `evidence\2026-11-26-pending-bits`;
all eight controls pass per width and the audit reconciles3680 control-input hashes.
Header/payload/frame methods
and the combined BitWriter/State are not yet joined.
The following combined BitWriter core (constructor/send/flush/align/recovery)
passes2261/0 roots/pins per width and28 guarded native checks under
`evidence\2026-11-26-bit-writer-owner`; all nine controls per width and the audit pass.
The audit reconciles4149 control-input hashes per width. It includes persistent
allocated and borrowed-lender clients, not the remaining BitWriter methods or State.
The subsequent stored-frame owner and actual Window-to-output client pass2263/0
unrestricted roots/pins per width and28 guarded native checks under
`evidence\2026-11-26-stored-frame-owner`; all eight controls per width and the audit pass. The following fixed-frame
adapter and actual input-to-symbol-to-wire client pass2265/0 unrestricted roots/pins
per width and28 guarded native checks; all eight controls per width and the audit
pass (461 inputs/3688 control-input hashes per width). Dynamic-frame ownership
passes2267/0 roots/pins and28 native checks. Its initial ownership-removal control
has a genuine assertion rejection plus resource exhaustion. First-error
reporting alone does not fix unrestricted replay; an unchanged-source x86
probe at rlimit120 rejects2266/1 without exhaustion. The final budget120 suites
and2267/0 audit pass eight controls per width, with461 inputs and3688 reconciled
control-input hashes per width. The ownership and wire negatives each use their
calibrated120 budget; other cases retain40. Actual BitWriter
code/EOB/empty-block methods pass2278/0 unrestricted roots/pins per width and28
guarded native checks; all eight controls per width and the2278/0 audit now
pass, with461 inputs and3688 control-input hashes per width. Actual fixed/dynamic
BitWriter frame wrappers now focus20/0 as a module, with each allocated frame
client1/0 per width and native173/171; their separate roots/pins pass2280/0 per
width with28 guarded native checks under `evidence\2026-11-26-bit-writer-frames`.
All eight reviewed wrapper controls per width and the2280/0 audit now pass,
with461 inputs and3688 reconciled control-input hashes per width.
The stored-block State helper also now uses a canonical BitWriter wrapper;
module/client focus21/0 and1/0 per width, native173/171 and lint/format pass.
Its unrestricted roots/pins pass2281/0 per width with28 guarded native checks
under `evidence\2026-11-26-bit-writer-stored`. The eight reviewed controls per
width and cross-width audit now pass, with3688 reconciled control-input hashes
per width; the wire negative requires both producer and client rejections.
The actual complete block reset now also resets the match counter within a
checked owner operation. Owner and allocated recovery client each focus1/0 per
width, with native173/171 and lint/format passing. Initial full roots exposed an
implicit zlib-header consumer bitstream argument; its explicit proved bridge
now focuses1/0 per width. Corrected roots/pins pass2282/0 per width with28
guarded native checks under
`evidence\2026-11-26-state-block-reset\qualified-{x64,x86}`.
All six controls and the audit pass per width, reconciling2766 control-input
hashes. This does not accept the separate resource-limited serializer controls.
Actual Pending output copying now initializes
exactly the bounded prefix of a `MaybeUninit<u8>` slice and frames its suffix.
Owner and allocated copy/drain/free client each focus1/0 per width; native174/172,
format/lint and four strict output-frame modes pass. Roots/pins pass2284/0 per
width with28 guarded native checks under `evidence\2026-11-26-pending-output`.
Use `-NativeControlFlowDirectory native-control-flow-corrected` for its audit:
the initial control-flow invocation repeated the default checks and is retained.
All eight focused mutation cases pass. Both reviewed unrestricted suites and
the audit now pass, reconciling461 inputs and3688 control-input hashes per width.
Actual post-copy accounting/drain composition is now in development.
Owner and allocated handoff each focus1/0 per width; roots/pins pass2285/0 per
width with30 guarded native checks under
`evidence\2026-11-27-pending-output-accounting`. Nine focused mutations pass;
full controls hit unrelated dynamic-client exhaustion at missing total contract.
The calibrated reviewed suites and2285/0 audit now pass nine controls per width,
with461 inputs and4149 reconciled control-input hashes per width. The original
resource-limited attempts remain unaccepted.
The actual raw slice/copy/account/drain
operation now also focuses1/0 per width with an independent allocation-recovery
client1/0. It requires a canonical mutable output capability and preserves all
untouched output cells. Four shifted-canary/overflow-order native modes and
format/lint pass. Original and query-isolated roots/pins pass2287/0 per width
with30 guarded native records. All8 raw-output controls per width and the
cross-width audit pass under `evidence\2026-11-27-pending-raw-output-isolated`.
The actual outer BitWriter cache/length/zero-return/copy/account/drain path now
also focuses1/0 per width, with allocated/recovery client1/0 and exact emitted
plus retained bitstream conservation. Native encoder176/174, release boundary
regressions on both widths, format and strict lint pass.
`-BitWriterOutput` selects its new qualification profile: nine controls per
width and32 guarded native records under `evidence\2026-11-27-bit-writer-output`.
All nine controls per width and the2289/0 audit pass, with4149 reconciled
control-input hashes per width.
The subsequent repeated-output client focuses2/0 per width for up to4096 offers,
preserving cumulative output-prefix plus retained-stream bits, accounting and
recoverable ownership. Both native target/profile pairs pass its schedule and
boundary regressions. `-BitWriterOutputSchedules` selects the next profile under
`evidence\2026-11-27-bit-writer-output-schedules`: eight controls per width and34
guarded native records pass, along with2291/0 roots/pins per width. All eight
focused controls, both full suites and the2291/0 audit pass, with3688 reconciled
control-input hashes per width.
The following `-BitWriterOutputProgress` profile removes the4096-offer bound
and proves written bytes equal the minimum of queued bytes and total supplied
offers. Sufficient supply drains every queued whole byte, retaining fewer than
eight cache bits. Focus passes2/0 per width; native regressions include4097
zero-output calls before sufficient supply, and pass in both debug/release targets.
Ten controls and34 guarded native records are required under
`evidence\2026-11-27-bit-writer-output-progress`; roots/pins pass2292/0 per
width, all34 guarded native records pass and all ten focused controls pass.
All ten unrestricted controls per width and the2292/0 audit pass, with4610
reconciled control-input hashes per width.
The initialized-source capability probe confirms unsupported raw
`core::ptr::copy_nonoverlapping` on both widths. Its evidence is under
`evidence\2026-11-27-raw-input-copy-boundary`; no new assumed contract or
external-input Rust slice was introduced.
The actual post-copy/post-checksum pointer and wrapping total update now uses
`window_read::advance`; it preserves native update order and grants no input
memory capability. Its module/client focus3/0 and1/0 per width, native178/176,
release regressions and quality checks pass. `-InputAccounting` selects six
controls and36 guarded native records under `evidence\2026-11-27-input-accounting`.
Unrestricted roots and exact pins pass2294/0 per width, all36 guarded native
records pass and all six focused controls pass. Both six-case unrestricted
suites and the2294/0 audit pass, with2766 reconciled control-input hashes per width.
External C capability acquisition and enclosing State/accounting premises remain unproved;
latest audited is2294/0. The prioritized next theorem is the conditional raw
stored-stream path described in `..\docs\verification-plan.md`; wrappers,
general LZ, SIMD and other profiles are deferred, not declared verified.
The subsequent direct stored-copy counter fix passes native179/177 and four
boundary modes, but is not part of the frozen2294 snapshot.
One existing large-stream C API test remains ignored per width. The actual
adapter geometry, reset/configuration fragments and chronological dictionary
extraction, physical input borrow/fill, gzip string-prefix and bounded header
storage helpers and the persistent reader's selected methods are proved under
explicit permission/cache premises; enclosing State/reset, the slice constructor,
the standard-I/O wrapper and callback/header ownership are not.
The wide-refill/advance continuation proves bitstream conservation through
arbitrary repeated refills and clamps advancement before pointer arithmetic.
Retained-input rewind, sync draining and framed byte reads now verify too.
Rewind requires exact correspondence with consumed initialized input; it is
derived for a resource-backed repeated-refill client, not all State returns.
Block/stored headers, zlib identifiers and gzip lengths now use that same owner;
their exact outcomes, partial state and bounded input consumption are checked.
Identifier and gzip-length clients now traverse arbitrary finite chunk-budget
schedules, including empty chunks, oversized requests and finite starvation.
They prove the exact offered-prefix outcome and four-byte consumption on
completion, retaining the full-input result under sufficient supply. A checked
lemma subsumes the previous positive-budget premise. This is not a theorem
for all public-call schedules or infinite-schedule fairness.
The typed literal/distance and extra-field adapters now preserve the same
resource-backed input frame, exact suspension status and metadata, using the
actual shared `ReturnCode` enum. Zlib-header and dynamic-table successors
are now audited too: header outcomes preserve exact metadata, and the actual
dynamic-table reader exports the wire relation and payload-table readiness
to a resource-backed literal-reader client. These are conditional owner-method
proofs, not an actual State/public-call streaming theorem.
The subsequent reset-keep helper composes checked resets, header detachment
and the back sentinel. Dictionary installation now checks exact outcomes for
a supplied checksum identifier, rejection frames and successful retained
history/padding. Its resource-backed scalar-Adler client checks acceptance
and rejection against the scalar checksum specification. The native checksum
dispatch is unchanged and remains unproved; checksum equality is not a
collision-free dictionary-identity theorem. No new trusted primitive was added.
The next checked configuration helper rejects invalid inflateBack widths
before shifting, fixing a reproduced Rust-entry panic. Its exact8..15
acceptance and256..32768 size calculation are verified; the existing C guard,
callback boundary and aliased back-stream ownership remain separate.
This follows the2048/0 retained-input snapshot with9 audited controls per width
under `evidence\2026-11-25-reader-retained`. See `..\docs\verification-results.md`.

Conditional allocator contracts are checked separately under
`experiments\external-allocator`:22/0 standalone on both widths, with15 audited
cases per target (three positives, ten semantic and two borrow/move rejections).
They require explicit resources and owner/context-specific release authority;
they do not grant ownership from a returned address or bind arbitrary C callbacks.
See `evidence\2026-11-24-external-allocator\audit.json` and the review/assumption
ledger in `..\docs\verification-results.md`. Independent review remains pending.
Unsupported callbacks limit the current allocator/API theorem, not unrelated
verification work; these standalone counts are not added to library-root counts.

The preceding Window ownership tranche includes checksum-free append, exact
history/padding frames, consuming release, cloning, empty construction and take;
native inflater tests at that snapshot pass142 per width. The empty-owner tranche also
checks zero-capacity Writer creation, exact zero-output accounting and release.
Its exact sixteen-file pins and six controls per width are audited under
`evidence\2026-11-24-empty-owner` (437 inputs/2622 control-input hashes).
The isolated slice-pointer shape specification grants no nonempty permission;
nonempty Writer ingress, actual State/API composition and independent
trusted-model review remain open. See `..\docs\verification-results.md`.
The following actual slow/fast decoder Writer handoff uses checked take/restore
operations without changing the trusted candidate. Its1969/0 roots, exact pins
and six controls per width are audited under `evidence\2026-11-24-writer-handoff`.
That two-handoff snapshot used distinct empty ghost slots because reusing one
slot was rejected. The following checked `SlicePermission` representation
owns empty permissions by value while retaining borrowed external storage.
Actual Writer take/restore now verifies for any `usize` repetition count,
without external empty slots. Its1974/0 roots and exact pins have seven audited
controls per width under `evidence\2026-11-24-owned-empty-reuse`
(437 inputs/3059 control-input hashes). This adds no trust and does not prove
the enclosing State or nonempty Rust/C ingress. Supplementary mark/sync/prime
C API tests pass on both widths; the
pre-existing greater-than8GiB sync test remains ignored.

The latest Window continuation uses the same canonical owned-empty permission
and checks arbitrary-count handoffs and allocation-permission recovery.
Actual `inflate::end` uses checked take/release leaves; the enclosing function
is not yet proved. Its1976/0 roots and exact sixteen-file pins have seven
audited controls per width under `evidence\2026-11-24-window-owned-empty`
(437 inputs/3059 control-input hashes), with unchanged candidate source/tool
hashes. Fourteen distinct guarded native/quality commands pass; control-flow
records are in `native-control-flow-only`. Nonempty Window storage still
borrows its caller's permission: ownership of a published State/Window
allocation and the complete State/API theorem remain open.

The preceding1923/0 Window snapshot has seven audited controls per
width (one equivalent, four semantic rejections, two borrowing rejections),
436 input hashes and3052 control-input hashes reconciled. The1926/0 release
snapshot has five audited controls per width and2180 reconciled control hashes.
The prefix-setter proof passes15/0 owner and1/0 caller focus checks; its1928/0
roots have four audited controls per width and1744 reconciled hashes in
`evidence\2026-11-23-window-set-have`. The isolated pointer-cursor candidate
qualifies1930/0 on both widths, including exact eleven-file pin replays and five
audited controls per width (436 inputs and2180 reconciled control-input hashes),
under `evidence\2026-11-23-pointer-cursor-final`.
The next native Window initialization repair qualifies1931/0 with pin replays
and five audited controls per target under `evidence\2026-11-23-window-initialize`
(436 inputs and2180 control-input hashes per width).
It replaces proof-fixture-only initialization with the actual method called
before publishing native State;131 native inflater tests pass per width.
These results do not promote the trusted
extension or establish the whole-library theorem.

The nonaliasing Window-to-Writer fallback continuation uses the checked
`copy_stored` owner contract with an explicit full-capacity check. Focus passes
1/0 for the actual helper and2/0 for its two-allocation caller;133 native
inflater tests pass per target. Unrestricted roots and exact pin replays pass
1934/0 under `evidence\2026-11-23-window-writer`; all six controls per target
are audited (437 inputs and2622 control-input hashes).
The superseded `output_copy` and
`output_append` kernels are retained as test/proof support, not current
production bindings (current registry379 production/761 required identities).
At that snapshot, the padded and aliased paths remained open.

A public-API probe then exposed a mismatch with the plan's strict unused-output
frame: padded writes changed five bytes beyond the returned prefix, within
the supplied buffer. Partial chunks now store only their logical bytes;
the strict probe passes in debug/release on both widths. Actual partial-store
and allocated-caller focus checks pass1/0 each,134 native inflater tests and
three C API match tests pass per width. Unrestricted roots and exact pin replays
pass1936/0 under `evidence\2026-11-23-padded-output-frame`; five controls per
target are audited (437 inputs and2185 control-input hashes). The following
full-width-store continuation reuses the same checked adapter at `count = N`;
it also qualifies1936/0 with the same five audited controls under
`evidence\2026-11-23-full-width-store`. No new trusted primitive was added
for either store change, and the frame target was not weakened.

The next shared-load join uses a separate `shared-candidate` library build
with one additional trusted borrow, `slice_uninit_ref`. Both-width libraries
build2354/0;17 raw-slice,18 raw-pointer and57 iterator fixtures pass, as do
both-width API replays. The actual loader and allocated caller each
focus-verify1/0;135 native inflater and three C API tests pass per width.
Unrestricted roots and exact pin replays pass1937/0 with five audited controls
per target (437 inputs and2185 control-input hashes) under
`evidence\2026-11-23-shared-chunk-read`. The actual raw-loop continuation
qualifies1942/0 with exact pin replays and six audited controls per width
(437 inputs and2622 control-input hashes) under
`evidence\2026-11-23-raw-chunk-loop`.
The following native match-owner join passes23/0 owner and2/0 allocated-caller
focus checks,136 native inflater tests per width and1944/0 unrestricted roots.
Exact pins and six controls per target are audited under
`evidence\2026-11-23-padded-match-owner` (437 inputs/2622 control-input hashes).
The padded Window-to-Writer helper then passes1/0 focus, with17/0 Window owner,
3/0 allocated caller,137 native inflater tests per width, and1946/0 roots/pins.
Its checked shared-permission accessor adds no trust. Its paired control also
exposed an unrelated brittle pointer proof; that mixed failure is not accepted.
Explicit scaling/address equalities pass3/0 under the mutation and26/0
for the Writer owner. Fresh unrestricted roots and exact pins qualify1948/0,
with six audited controls per target (437 inputs/2622 control-input hashes),
under `evidence\2026-11-23-padded-window-final`. Ten final native/quality commands
guard437 proof inputs and21 additional frozen native harness files.
The subsequent isolated detector candidate resolves the unsupported SSE
call with four unconstrained boolean contracts, not feature/ISA guarantees.
The actual cached CPU functions/constants focus-verify5/0 on both widths.
Native Writer match/Window dispatch, exact byte/frame contracts and allocated
callers qualify1959/0 with fourteen-file exact pins and six audited controls
per target (437 inputs/2622 control-input hashes), under
`evidence\2026-11-23-writer-dispatch`. Twelve hash-guarded native/quality runs
include137 inflater and three C API tests per width, no-std builds and four
strict frame runs. Complete State/other dispatch joins
and independent review of the additional trusted contracts remain open. See
`docs\verification-results.md` for the older unpadded tranche's supplementary
log-retention correction; its frozen roots/controls are unaffected.

Window cloning subsequently qualifies1961/0 on both widths with exact pins
and six audited controls each (437 inputs/2622 control-input hashes), under
`evidence\2026-11-23-window-clone`. It preserves storage initialization,
padding and metadata while keeping source and destination permissions separate.
Owner/caller focus checks pass18/0 and1/0 on both widths;139 native inflater
tests per width and all12 source-guarded native/quality commands pass.
The existing shared uninitialized borrow is reused without adding trust.
Empty-owner construction, actual State/API ownership and full stream induction
remain unjoined.

Latest original-pin qualified kernel snapshot (2026-11-21): **1882 verified,0 errors,
381 production bindings,759 required proof identities,413 registered inputs**,
on both Windows x64 and x86. All6 selected full-context controls per target
pass (1 equivalent and5 intended semantic rejections); each target's2478
case-input hashes reconcile. Records are under
`evidence\2026-11-21-output-settlement-{x64,x86}-*`.
The preceding wrapper-reader snapshot qualified1876/0 with38 selected controls;
the output-counter snapshot qualified1880/0 with12 controls on each width.
This includes actual wrapper-field readers, modular input/output accounting
and the native-used trailer/return settlement producers. Their ledger proves
no recount with an unchanged writer after checkpoint, conditional on the
documented capacity/accounted-prefix premises; full State establishment remains open.
It is not whole-library verification:
State/ownership, complete streaming and encoder correspondence, public/API/
platform joins and independent human review remain open.
The subsequent ownership capability probes identify a concrete pinned-tool
boundary: raw-slice constructors and direct raw dereferencing are unsupported;
the official permissioned fixed-array control passes, but dynamic
`PointsTo<[u8]>` fails its `Sized` requirement. The probes do not count as
production coverage and add no trust declarations. Replay records are under
`evidence\2026-11-21-ownership-capability`; the production1882 snapshot is unchanged.
The November22 candidate in `Q:\src\verus` adds an experimental trusted dynamic
slice API. The follow-up bounded `Iterator::count` specification and inductive
length-table proof resolve the initial unrestricted failures. The complete proof
root plus experimental consumer now passes **1888/0 on both widths**, with
`--no-cheating`, recorded `--rlimit 40` and native execution. Each target's
selected controls accept the equivalent range condition and reject incorrect
length-base/count results. The57 iterator tests and12 slice fixtures pass;
the latter also replay against both target libraries.
The original production pin is unchanged. Initial failures remain in
`evidence\2026-11-22-permissioned-slices`; follow-up source/tool identities,
full-root results and controls are in `evidence\2026-11-22-local-blocker-fixes`.
`experiments\verify-slice-writer.ps1 -CandidatePin` checks an accepted
target-specific `full-x64\results.json` or `full-x86\results.json` before replay.
This is experimental acceptance, not whole-library verification or production
promotion: independent review of the new trusted specifications, actual owner
integration, full stream/API/platform joins and final qualification remain open.
The November23 continuation proves the actual extracted Writer constructors,
prefix borrow, literal push and stored copy using lifetime-bound permissions,
including an allocated two-chunk caller and permission recovery. Experimental
unrestricted acceptance is **1908/0 on both widths**, with native execution.
Each target passes six controls: one equivalent, three semantic rejections
and two Rust borrowing/lifetime rejections. Audits reconcile434 source inputs
and2604 control-input hashes per target; native inflater tests pass128 each.
Records are under `evidence\2026-11-23-writer-owner`.
The subsequent1912/0 match-owner snapshot above supersedes this1908/0
experimental continuation, not the original-pin qualification.

Use `experiments\focus-writer-owner.ps1` for `cargo verus focus` development;
`-Module writer_owner_cases -Function copy_in_two_chunks` verifies only that
caller (2/0). Function focus uses `--verify-only-module`. The local driver
repairs a reproduced cache invalidation defect between verification and
ghost-erased compilation. Never reuse pre-fix caches as evidence: the harness
includes selector/driver/solver hashes in its target-directory identity.
Module/function changes and ghost-only source edits are regression-tested.
For the isolated pointer-cursor candidate, supply
`-BuildDirectory Q:\src\verus\source\target-verus\pointer-candidate\target-verus`;
the focus cache also includes the imported vstd hash. Full experimental replay
uses the same build directory and `-PointerCursor` to pin all eleven candidate
source files. Earlier nine-file pins do not identify this extension.
Actual C ingress, State/Window ownership, the remaining Writer methods,
complete streaming/API/platform composition and independent trust review remain
open. See `..\docs\verus-upstream-fixes.md` for the technical contribution record.

See `..\docs\verification-results.md` for the current result; the chronological
entries below describe earlier, separately qualified snapshots.

This isolated, non-publishable package imports **actual production modules**
from `..\zlib-rs\src\adler32`, `..\zlib-rs\src\crc32`, and selected
`..\zlib-rs\src\inflate` and `..\zlib-rs\src\deflate` kernels.
Cargo and Verus use the same executable bodies;
only contracts, ghost snapshots and proof blocks are cfg-erased in normal
Rust builds. The runtime package has no Verus/vstd dependency and its declared
Rust 1.75 MSRV is unchanged. Reproduction requires a repository checkout,
not the published runtime crate alone.

Qualified1470/0 with226 bindings: actual symbol storage reset/literal
append and frequency tally producers pass joint12/0, including the composed
`symbol_tally::literal` called by State through SymBuf. It preserves the
record-count/frequency-mass ledger and derives headroom from buffer capacity,
with exact storage/tree frames and flush/reserved-slot facts. Fourteen preceding
focused controls pass5 equivalents11/0 and9 rejections10/1; five new composition
controls pass1 equivalent12/0 and4 rejections11/1. Eleven full controls pass4
equivalents1470/0,6 incorrect1469/1 and1 paired1468/2. All318 identities,
3498 case hashes and190 unchanged independent proof hashes across2 pairs reconcile;
three genuine records are retained under `evidence\2026-11-17-encoder-symbols-*`.
Native91 encoder tests both configurations, four
release storage tests, reference comparisons and lint pass. At that snapshot,
the raw match store remained unproved; the subsequent typed-store qualification
below closes that operation without assuming unsupported pointer operations.
Owner/iterator correspondence and enclosing State induction remain open.

The subsequent frequency-derived constructor-cost continuation passes23/0 in
the live root. Actual length completion, canonical finishing and raw-frequency
tree construction compose normalized encoded costs and padded mass. The latter
exports a net optimal-cost increase of at least the input frequency mass, plus
upper bounds, without changing executable statements or strengthening entry
premises. Targeted native constructor tests and lint pass; nine focused controls
pass across the cost and minimum-length scopes. Actual constructors also export
a minimum-static-length fixed-cost lower bound including exact dummy debit.
This continuation now qualifies1482/0 with226 bindings and320 inputs. Nine
full controls pass3 equivalents1482/0,4 incorrect1481/1 and2 incorrect1479/3;
2880 case hashes and192 unchanged independent proof hashes reconcile.
It does not yet close concrete static-table specialization or enclosing
State/caller budgets.

The actual encoder fixed-table constant constructors subsequently pass27/0
with the independent literal wire theorem: exact288/30 cells, clean stored
codes, RFC MSB-first Huffman correspondence, minimum lengths7/5 and dummy
debits8/5. Native encoder/debug-counter and reference checks plus Clippy pass.
Twelve focused controls pass3 equivalents27/0 and9 rejections26/1. Fresh
unrestricted acceptance qualifies1509/0 with248 bindings:12 full controls
pass3 equivalents1509/0 and9 rejections1508/1. All325 source identities,
3900 case hashes and194 unchanged independent proof hashes reconcile.
Three genuine records are retained under `evidence\2026-11-17-encoder-static-tables-*`.
This does not close the sequential-tree caller or State budget induction.

Next, actual `tree_extra` producers, the shared execution-mode `ORDER`
initializer and `tree_header::finish` pass7/0. The header consumer discharges
wire-order premises from that initializer and proves exact trimming/cost
accounting. Nine focused controls pass2 equivalents7/0 and7 rejections6/1;
native92 encoder/debug-counter tests, release boundary regressions, references
and lint/formats pass. Fresh unrestricted acceptance qualifies1516/0 with254
bindings: nine full controls pass2 equivalents1516/0 and7 rejections1515/1;
327 identities and2943 case hashes reconcile. Genuine records are retained
under `evidence\2026-11-17-encoder-tree-metadata-*`. The total helper's
original rank2 fallback is preserved; the real-tree minimum-four-code fact
and State headroom remain enclosing caller obligations.

Subsequent contracts preserve positive-frequency symbols through actual tree
construction and export configured maximum lengths. An expansion induction
connects positive lengths to positive BL literal frequencies in the actual
scanner; the header consumer then exports its minimum retained rank.
Constructor and scan scopes pass14/0 and19/0; the combined control scope
passes35/0. Nine focused controls pass4 equivalents and5 intended rejections.
Native92 debug-counter encoder tests, three release constructor tests and
lint/formats pass. Fresh unrestricted acceptance qualifies1518/0 with254 bindings;
nine full controls pass4 equivalents and5 intended rejections. All327 identities,
2943 case hashes and194 unchanged independent proof hashes across2 paired controls
reconcile. Records are under `evidence\2026-11-17-encoder-tree-domain-*`.
Enclosing State composition remains open.

The next same-source continuation imports actual fixed encoder constants,
shared tree parameters and `StaticTreeDesc` initializers. Fixed constants and
factories pass25/0; descriptor/constant/parameter/metadata scope passes22/0.
The pinned constant proxy needs `cfg_eval` on the annotated literal factory
before erasing loop annotations for Rust CTFE. Exact associated-constant
bindings use observed `static_tree_desc::impl&%0::*` identities. Native encoder,
release constructor/reference and lint/format checks pass. Ten focused controls
pass2 equivalents22/0 and8 incorrect21/1. Fresh unrestricted qualification reaches
1535/0 with271 bindings:2 equivalents1535/0 and8 incorrect1534/1,330 identities
and3300 case hashes reconciled. Records are under
`evidence\2026-11-17-encoder-static-descriptors-*`. No State-level completion is claimed.

The subsequent actual `tree_desc::build` and initialization factories pass20/0
with the final-tree canonical/histogram bridge. Native93 encoder/debug-counter
tests, four release constructor tests, three release references and quality
checks pass. Eight focused controls pass2 equivalents20/0,5 incorrect19/1 and
1 incorrect18/2. Full qualification reaches1542/0 with275 bindings: two
equivalents1542/0, five incorrect1541/1 and one incorrect1540/2, with332 identities
and2656 case hashes reconciled. Genuine records are retained under
`evidence\2026-11-17-encoder-descriptor-build-*`.
An initial unrestricted acceptance passes1542/0 with275 bindings. Full controls
were replayed after correcting the harness's classification of the exact known
missing-Clone-spec warning; the retained maximum-width mutation has the intended
failed precondition1541/1, not a translation failure. Other unsupported diagnostics
remain disqualifying. No warning or coverage gap is suppressed.
`TreeDesc::EMPTY` remains a Rust-only generic constant alias of the verified
const factory: the pinned verifier rejects its self-referential exec-constant
contract. It is not a production binding. Derived non-Copy Clone specifications
are also unavailable; warnings remain unsuppressed. No admission or external-body
adapter replaces either missing proof, and State/copy composition stays open.

The next native-used `tree_sequence::build` composes actual L/D/BL construction
from raw frequencies and zero counters; focus12/0 proves intermediate funding,
scanner bounds, headroom, final canonical/histogram properties and header
rank4..18. The shared unchanged native `trace!` macro preserves debug printing;
formal runs select the ordinary non-debug profile, not verified printing.
Native94 encoder/debug-counter tests, five release constructor tests, three
release references and quality gates pass. Eight focused controls pass2
equivalents12/0,5 incorrect11/1 and1 incorrect10/2. Fresh full qualification
at3c6f/7b02 reaches1546/0 with276 bindings: two equivalents1546/0, five
incorrect1545/1 and one incorrect1544/2;335 identities and2680 case hashes
reconcile, with genuine acceptance/control/source records retained.
State/SymBuf production of the raw entry premises,
exact emitted accounting and the existing alias/Clone/ownership gaps remain open.

The next `symbol_tally::initialize` is used by actual State/SymBuf initialization.
Its checked tree/counter/storage reset establishes exact literal-history counts;
`symbol_tally::literal` preserves those counts via a per-byte discrepancy
conservation law, without narrowing its existing entry domain. The model
distinguishes distance-zero literals from match length bytes. Focus13/0,
native95 encoder/debug tests, five release storage tests, three reference
comparisons and quality gates pass. Fifteen focused controls pass4 equivalents13/0,
8 incorrect12/1 and3 incorrect11/2. Full qualification reaches1550/0 with277
bindings at a0b4/eff9:15 full controls,335 identities,5025 case hashes and196
unchanged paired proof hashes reconcile. The recursive occurrence specification
adds its own termination check (separate focus1/0); the initial session audit's
1549 expectation was corrected without changing any registered source/evidence.
Match symbol mapping and its
frequency ledger, raw store, owner/iterator and State induction remain open.

The next actual `match_tables` constants/factories and `match_codes` lookups
pass25/0 with independent RFC endpoint obligations. All827 original table cells
are unchanged. Native97 encoder/debug tests, exhaustive256-length/32768-distance
release checks, reference comparisons and quality gates pass. Thirteen focused
controls pass4 equivalents25/0,8 incorrect24/1 and1 incorrect23/2, including
four paired controls. Full qualification reaches1568/0 with290 bindings at
718f/4f33;340 identities,4420 case hashes and396 unchanged paired proof hashes
reconcile. The session audit count was corrected after reviewing actual
identities; genuine logs/source/evidence were unchanged.
Actual match-frequency composition now qualifies1575/0 with291 bindings at
4e4c/dfb5. Six interval uniqueness/order lemmas connect both native increments
to exact RFC-selected symbols and preserve every other field and EOB.
Fresh combined focus35/0, native98 encoder/debug tests,3 release tally tests,
3 reference comparisons and quality gates pass. Twelve full controls pass4
equivalents1575/0,6 incorrect1574/1 and2 paired1573/2;340 identities,4080 case
hashes and396 unchanged paired proof hashes reconcile. The cached widened
focus without a fresh summary is excluded. Raw store/owner, complete record
history and State/stream induction remain open.

The next actual initialized/literal/match histogram contracts qualify1579/0
with291 bindings at4839/1903. Recursive length/distance occurrence counters,
their append lemma and an independent mixed-record RFC fixture connect these
producers without changing executable bodies or entry domains. Combined focus
passes48/0. Eight full controls pass4 equivalents1579/0,2 model1577/2 and2
paired1576/3;340 identities,2720 case hashes and396 unchanged paired proof hashes
reconcile. Logical history preservation still does not verify the raw match
store, complete record validity, ownership/iteration or whole-State induction.

The actual post-store match-tally/flush suffix qualifies1580/0 with292 bindings
atb41d/713f. It derives tally headroom and alphabet/padded-distance bounds from
the record-count ledger and reserved-slot capacity, preserving histogram/frame
properties. Focus18/0,99 native encoder/debug tests,6 release storage tests,
3 reference comparisons and quality gates pass. Six full controls pass2
equivalents1580/0 and4 incorrect1579/1;340 identities and2040 case hashes
reconcile. The raw store and State must still establish its ledger premises.

The actual stored-record decoder qualifies1581/0 with293 bindings at a520/087b.
It exports exact little-endian distance/byte and stored-record-model identity.
The pinned unsupported `u16::from_le_bytes` is replaced by equivalent checked
arithmetic, not a trusted shim; raw storage is unchanged. Focus12/0,100 native
encoder/debug tests,7 release storage tests (all65536 distance values),3 reference
comparisons and quality gates pass. Four full controls pass2 equivalents1581/0
and2 incorrect1580/1;340 identities and1360 case hashes reconcile.
Iterator traversal/ownership and whole emission remain open.

Actual const length/distance word builders and dynamic match concatenation now
qualify1595/0 with298 bindings at2cd3/97bb. Their same-source contracts prove
exact supplied-tree prefixes, numeric RFC extras, clean high bits and
length-before-distance composition of at most48 bits. Readiness is required
only for selected nodes. Independent prefix/order requirements reject
coordinated code/model corruption. Combined focus60/0, native101 encoder/debug
tests, exhaustive field regressions, references and quality gates pass.
Twenty-three full controls pass9 equivalents and14 semantic rejections;
343 identities,7889 case hashes and600 unchanged proof hashes across6 pairs
reconcile. Records are under `evidence\2026-11-18-encoder-match-words-*`.
Static precomputation, constructed-tree readiness, actual bitwriter output,
State and ownership composition remain open.

The actual fixed-length precomputation factory/constant and optimized fixed
match caller subsequently qualify1604/0 with301 bindings at f99b/5795.
The constant's256 words retain checked `u16` narrowing; fixed-table readiness
is derived rather than required from callers. Full producer focus98/0,
native102 encoder/debug tests,4 release field/packing tests, references and
quality gates pass. Thirteen full controls pass5 equivalents1604/0,7
incorrect1603/1 and1 paired1602/2;343 identities,4459 case hashes and200
unchanged independent proof hashes reconcile. Records are under
`evidence\2026-11-18-encoder-fixed-words-*`. Actual physical emission and
dynamic constructed-tree readiness/State/ownership remain separate joins.

Constructed-tree readiness subsequently qualifies1607/0 with301 bindings at
17af/ee50. Actual build/descriptor/sequential contracts export clean, nonzero
codewords for positive original frequencies; logical-record occurrence and
histogram bridges derive selected-node readiness for dynamic match packing.
Ten full controls pass5 equivalents1607/0,2 incorrect1605/2,2
incorrect1604/3 and1 paired1606/1. All343 identities,3430 case hashes and200
unchanged independent proof hashes reconcile; retained records are under
`evidence\2026-11-18-encoder-readiness-*`. The exact history, physical output,
State and ownership joins remain open.

## Qualified Pending and encoder codeword foundations

The actual typed storage producers subsequently qualify1612/0 with303 bindings
at eab6/ff7c. `pending_storage::write`/`append` establish initialized byte
identity, the outside-range frame and logical prefix append. The existing
raw adapter uses these functions; its ownership/lifetime correspondence is
not verified. Official pinned vstd `MaybeUninit::write` specifications are
part of the standard-library TCB; no local trust adapter is added.
Eleven full controls pass5 equivalents1612/0 and6 incorrect1611/1, with344
identities,3784 case hashes and200 unchanged independent proof hashes.
Retained records are under `evidence\2026-11-18-pending-storage-*`.
Lifecycle/composed extension subsequently qualifies1615/0 with304 bindings.
Actual reset/drain/rewind preserve initialized views, while extension composes
capacity preparation, writing and metadata commit. Twelve full controls pass4
equivalents1615/0,6 incorrect1614/1,1 incorrect1611/4 and1 paired1613/2;
344 identities,4128 case hashes and200 unchanged proof hashes reconcile.
Records are under `evidence\2026-11-18-pending-lifecycle-*`.
Physical bit-writer composition and raw ownership remain separate.

The following actual flush/alignment producers pass30/0 in focused verification
and13 targeted controls. They compose the byte serializer, typed Pending
extension and post-emission register updates. Fresh qualification reaches1617/0
with306 bindings and13 full controls:5 equivalents1617/0,7 incorrect1616/1
and1 paired1612/5. All344 identities,4472 case hashes and400 unchanged
independent proof hashes reconcile; records are under
`evidence\2026-11-18-physical-output-*`.
Valid raw-to-borrow correspondence, sufficient
capacity and incoming register invariants remain explicit caller obligations.

The following actual overflow-emission join passes21/0 with preparation and
Pending dependencies, plus9 focused controls. Six bit-writer native regressions
pass in debug-counter and release configurations, with references and quality
gates. Fresh unrestricted qualification reaches1618/0 with307 bindings.
Nine full controls pass4 equivalents1618/0 and5 intended rejections1617/1;
344 source identities,3096 case hashes and200 unchanged independent proof
hashes across2 paired controls reconcile. Records are under
`evidence\2026-11-18-physical-overflow-*`.

The next integrated continuation passes50/0: actual fixed match words have
width at most31, and actual constructors export descriptor-specific weighted
cost bounds with dummy debits. Actual L/D descriptors establish maxima13/18;
the sequential caller exports a conditional `fixed <= 31 * literal_mass + 8`
without strengthening its entry domain. Eleven focused controls and targeted
constructor/match native regressions pass. Fresh qualification reaches1623/0
with307 bindings:11 controls pass4 equivalents1623/0 and7 intended rejections
1622/1;344 identities and3784 case hashes reconcile. Records are under
`evidence\2026-11-18-fixed-budget-*`. Record-slot, block-choice, incoming Pending-state and ownership joins
remain open, so this is not yet a physical capacity theorem.

The subsequent actual block-choice caller now uses shared `block_cost`
rounding, selection and stored/window-guard helpers. Combined with independent
rounding/capacity lemmas and the constructor's conditional record-budget
export, live focus passes10/0. Nine focused controls pass, including paired
rounding corruption rejected independently. Native debug-counter/release,
reference and quality gates pass. Fresh qualification reaches1631/0 with310
bindings:11 controls pass4 equivalents and7 intended rejections, with348
identities,3828 case hashes and202 unchanged independent proof hashes
reconciled. Records are under `evidence\2026-11-18-block-cost-*`. The arithmetic
bound does not establish available Pending space or emitted-stream length.

The actual match-record append now uses a typed two-byte `copy_from_slice`
under the pinned official vstd contract, without a local trust adapter.
Live focus passes13/0 with independent record proofs: exact three cells,
record append, count/frame and conditional zero-tail preservation. Nine
focused controls, eight native storage tests in both configurations,
reference comparisons and quality gates pass. Actual live/frozen-original
adapters retain the unaligned16-bit distance store on the observed optimized
Windows x86-64 build. Fresh6b7f/ec4f qualification passes1633/0 with311 bindings:
9 controls pass3 equivalents,5 incorrect1632/1 and1 paired1629/4. All348 source
identities,3132 case hashes and202 unchanged independent proof hashes reconcile.
Records are under `evidence\2026-11-18-match-storage-*`. Raw-to-borrow ownership,
initialization and full State induction are not established by this result.

The actual match-tally caller now composes storage, saturating counter,
original wide-input validation and frequency updates in their original order.
The literal contract also preserves unchanged distance histograms, completing
the three histogram-preservation steps for initialized typed storage. Live
focus passes28/0 with the lookahead constant producer;12 focused controls,
9 native storage regressions in both configurations, reference comparisons
and quality gates pass. Fresh97d5/ccfa qualification passes1635/0 with313 bindings:
14 controls pass4 equivalents,9 incorrect1634/1 and1 paired1631/4. All348
identities,4872 case hashes and202 unchanged independent proof hashes reconcile.
Records are under `evidence\2026-11-18-match-transition-*`. These are
normal-return contracts; panic ordering is covered by native regression,
not a formal unwind theorem.

The subsequent exact fixed-cost projection passes live19/0 through selected
leaves, archive permutation, canonical finishing and raw-tree construction,
retaining the dummy debit. Ten focused controls, five native constructor
regressions in both configurations and quality gates pass. Freshe2ca/bc36
qualification passes1638/0 with313 bindings:12 controls pass5 equivalents,
5 incorrect1637/1,1 incorrect1636/2 and1 paired1633/5. All348 identities,
4176 case hashes and202 unchanged independent proof hashes reconcile.
Records are under `evidence\2026-11-18-fixed-cost-prefix-*`. That result concerns constructed frequencies, not
yet the unpadded input histogram or emitted-stream bit length.

The subsequent dummy-cancellation continuation passes live36/0, forwarding exact
fixed cost from original unpadded L/D frequencies through the sequential caller.
Actual descriptors establish zero extra bits for every possible dummy symbol;
generic entry domains remain unchanged. Nine focused controls, five constructor
regressions in both configurations and quality gates pass. Fresh8710/54af
qualification passes1642/0 with313 bindings:11 controls pass4 equivalents,
3 incorrect1641/1,3 incorrect1640/2 and1 paired1637/5. All348 identities,
3828 case hashes and202 unchanged independent proof hashes reconcile.
Records are under `evidence\2026-11-18-fixed-padding-*`.
Record-word/emitted-bit equality and full State
ownership/capacity remain open.

An isolated exact fixed-match-size continuation passes34/0 using descending RFC
interval coverage, existing uniqueness and the actual word producer. Eleven
focused controls pass; promoted live34/0, four native packing regressions in both
configurations and quality gates pass. A fresh1647/0 run passes11 semantic
controls but fails the strict audit because paired definitions mutate a proof
contract. It is not qualified. The audit is unchanged; corrected pairs mutate
only model/producer contracts and preserve every independent proof file.
It is outside1642. Exact record
histogram/word-sum correspondence is the next cost join.

An independent continuation passes20/0 for predecessor histograms and exact
record-sum cost plus7-bit EOB, including actual descriptor and sequential
constructor contracts. Ten focused controls pass2 equivalents20/0,
5 incorrect19/1 and3 incorrect18/2. Promoted live54/0, six native constructor
regressions in both configurations and quality gates pass. Corrected paired
focus passes54/0 and51/3 without modifying proofs; fresh combined21-control
qualification passes. A separate check confirms202 unchanged independent
proof hashes across the corrected pair.
Fresh acceptance passes1651/0 with313 bindings;21 controls and the final source
audit pass. All348 identities,7308 case hashes and202 independent proof hashes
reconcile. Evidence is under `evidence\2026-11-18-fixed-record-cost-*`.
Entry domains and executable operations are unchanged; full State histories,
iterator correspondence and physical output/capacity are not established.

An isolated history-validity and record-budget continuation passes25/0.
Actual initialization and storage/tally preserve valid distances conditionally;
the sequential caller exports8*n+7..31*n+7 from normative record widths.
Ten focused controls pass2 equivalents25/0 and8 incorrect24/1. Promoted live25/0,
nine storage and six constructor tests in both configurations, and quality
gates pass. Fresh49a6/29fa qualifies1654/0 with313 bindings. Twelve controls
pass3 equivalents1654/0,8 incorrect1653/1 and1 incorrect1650/4.
All348 live/frozen identities,4176 case hashes and202 independent proof hashes
reconcile; records are retained under `evidence\2026-11-18-record-history-budget-*`.
Generic storage inputs
remain unchanged; full State/physical output ownership is still open.

Pinned compiler probes confirm unsupported `chunks_exact`; a separate custom
record iterator passes3/0 against official vstd iteration laws, including exact
size/count behavior. No local assumptions were added. This is unregistered
capability evidence, not a verified production iterator or raw ownership proof.

The isolated same-source iterator continuation now passes10/0 and ten native
adapter tests in debug and optimized builds. The private byte view, actual
decoder, precise size/count and official iterator laws are checked; four new
production bindings are now promoted. Ten focused controls pass2
equivalents10/0 and8 semantic rejections before promotion. Live10/0, ten storage
tests in both configurations, three reference-compression tests and lint/formats
pass. Fresh688c/4fa8 qualifies1658/0 with317 bindings. Twelve controls,
348 live/frozen identities,4176 case hashes and202 unchanged independent proof
hashes reconcile. Records are under `evidence\2026-11-18-record-iterator-*`.
Raw SymBuf ownership and whole
State emission remain open.

An isolated physical-send composition initially passes2/0 using actual checked
prepare/overflow-write operations. It exports initialized prefix/frame and
exact emitted/cache bit concatenation with overflow-only capacity premises.
Two helper regressions pass debug/optimized. The tuple-equivalent passes2/0;
an undischarged bitwise-identity equivalent was replaced by an arithmetic
identity, which passes2/0; eight negative controls reject1/1.
Eight actual BitWriter/helper regressions pass in the isolated native snapshot
in both configurations, with lint/formats. After the iterator audit, promotion
passes live2/0, eight BitWriter/helper tests in both configurations, three
reference-compression tests and quality gates. Freshb211/b38d qualifies1659/0
with318 bindings/349 inputs:12 controls,4188 case hashes and202 unchanged
independent proof hashes reconcile with live source. Records are under
`evidence\2026-11-18-bit-send-pending-*`; raw ownership is not covered.

The next isolated unified fixed-record producer passes5/0, exporting exact
record width, clean bits and RFC literal/match fields. Six native packing and
BitWriter regressions pass in both configurations, with lint/formats.
Twelve focused controls pass3 equivalents5/0 and9 incorrect4/1 after narrowing
two inherited ambiguous width anchors without changing their mutations.
All five promoted files match the candidate; live5/0, six packing/emission
tests in both configurations, three reference-compression tests and quality
gates pass. Fresh54a7/4f72 qualifies1660/0 with319 bindings/349 inputs:
14 controls,4886 case hashes and202 unchanged independent proof hashes
reconcile with live source. Records are under
`evidence\2026-11-18-fixed-record-word-*`. Raw State ownership and complete
record-loop induction remain separate.

The isolated record-cursor cost continuation passes26/0 for concatenation,
sum/head induction and actual `next` cost consumption and exhaustion.
Closed ghost validity/cost views preserve private model/storage boundaries,
without stronger entry premises or execution changes. Ten native storage/
iterator tests in both configurations and quality gates pass. Ten focused
controls pass2 equivalents26/0,4 incorrect25/1 and4 incorrect24/2.
All three promoted files match the candidate; live26/0 and native/quality gates
pass. Fresh acceptancebb1f passes1663/0 with319 bindings/349 inputs;
12 controls3394 pass3 equivalents1663/0,4 incorrect1662/1,4 incorrect1661/2
and1 paired incorrect1659/4. The completed audit reconciles349 live identities,
4188 case hashes and202 unchanged independent proof hashes. Qualified baseline
is1663; retained records are under `evidence\2026-11-18-record-cursor-cost-*`.
The isolated typed fixed-block loop now passes40/0 with its dependencies:
budget/count/frame, initialized output/prefix and exact RFC record-field/EOB
bit-sequence induction. Its actual candidate adapters pass seven packing/
emission tests in debug-counter and release, three reference comparisons and
quality gates. Thirteen focused controls pass2 equivalents40/0,
10 incorrect39/1 and1 incorrect37/3. Promotion passes live40/0 and native/quality
gates. Freshaa46/3ea4 qualifies1671/0 with320 bindings/350 inputs:8 controls,
2800 case hashes and404 unchanged independent proof hashes across4 multi-edit
controls reconcile with live source. Retained records are under
`evidence\2026-11-18-fixed-block-loop-*`.
The dynamic-record producer passes23/0, fourteen focused controls and nine
native tests in both configurations. Promotion passes live/native/quality
gates. Fresh31b8/3b0e qualifies1673/0 with321 bindings/350 inputs:8 controls,
2800 case hashes and202 unchanged independent proof hashes reconcile with live
source. Retained records are under `evidence\2026-11-18-dynamic-record-word-*`.
The isolated dynamic-block loop passes43/0 for budget/count/frame,
initialized-prefix and supplied-tree field/EOB correspondence; its actual
candidate adapters pass native/quality gates. Twelve focused controls pass;
promotion passes live43/0 and native/quality gates. Fresh acceptancee4fb
qualifies1679/0 with322 bindings/351 inputs: eight controls8f14 pass;351 source
identities,2808 case hashes and202 unchanged independent proof hashes reconcile.
Records are retained under `evidence\2026-11-18-dynamic-block-loop-*`.
The field theorems do not establish available
LZ history, original-input correspondence or dynamic header/codebook identity.
An isolated constructor-to-record-readiness join passes26/0, six native
constructor tests in both configurations and quality gates; eight focused
controls pass. Four exact files were promoted; live26/0 and native/quality gates
pass. Freshdc9c/1a51 qualifies1681/0 with322 bindings/351 inputs: ten controls,
3510 case hashes and202 unchanged independent proof hashes reconcile with live.
The next isolated constructor payload-cost join passes28/0, without promotion:
frequency-weighted final code lengths/extras equal EOB plus record cost.
Native gates and nine focused controls pass. Its dependent budget join passes57/0
and native gates; twelve focused controls pass. Actual constructor
`optimal` covers payload plus the14-bit/count-dependent header prefix, using
positive dummy lengths rather than assuming exact cancellation. Eight files
were promoted together; live57/0 and native/quality gates pass. Fresh62d3
and6c20 qualify1686/0 with322 bindings/351 inputs: twelve controls,4212 case
hashes and202 unchanged independent proof hashes reconcile with live source.
The isolated header-readiness13/0 candidate passes native gates/eight controls.
Its dependent deterministic-schedule join passes27/0, native gates and eleven
controls. Actual scans and schedule uniqueness derive nonvacuous
constructed-codeword readiness for every complete literal/distance schedule.
The dependent28/0 candidate derives complete scheduled header cost from the
BL histogram and includes it in the actual constructor budget. Native gates
pass; eleven focused controls pass2 equivalents28/0 and9 incorrect27/1.
Eight files were promoted; live28/0/native gates pass. Fresh51b9 acceptance
passes1691/0 with322 bindings; fourteen full controls and351-input live audit
pass at73d9, reconciling4914 case hashes and202 unchanged independent proof
hashes across2 multi-edit cases. This qualifies1691.
The next isolated actual header-token fields pass13/0 and twelve focused
controls, including paired producer/model corruption. Dependent physical
two-field emission passes2/0: exact initialized bytes/cache concatenation,
pending/count changes, capacity boundary and prefix/tail frames. Five native
scan tests both builds, three release references and quality gates pass;
nine focused emission controls pass2 equivalents2/0 and7 incorrect1/1.
Eight exact grouped files were promoted; live14/0/native gates pass.
Fresh2ac6/58e4 qualifies1693/0 with324 bindings/353 inputs: fourteen controls,
4942 case hashes and202 unchanged independent proof hashes reconcile.
The next isolated actual run planner passes17/0, eleven focused controls and
native gates. Its dependent physical RLE-run loop passes18/0 and six native
scan tests both builds, references and quality gates; ten focused controls
pass2 equivalents18/0,7 incorrect17/1 and1 bit-order16/2. Initial nested-item
placement was caught by native compilation; the corrected module-level sender
and test were rerun. Ten exact files were promoted; live18/0/native gates pass.
Fresh396d/735b qualifies1699/0 with326 bindings/354 inputs: fourteen controls,
4956 case hashes and202 unchanged independent proof hashes reconcile.
The next isolated actual whole-tree sender passes8/0 and ten focused controls:
cursor-boundary uniqueness composes physical run emission over a complete
schedule, with exact cumulative bytes/cache/capacity and RFC length expansion.
The dependent actual HLIT/HDIST/HCLEN field producer passes24/0 against existing
decoder-side header semantics. Seven native scan tests both builds, references
and quality gates pass. Ten count controls pass3 equivalents24/0,6 incorrect23/1
and1 paired22/2. Eight exact grouped files were promoted; live32/0/native gates
pass. Fresha9cc/8e28 qualifies1702/0 with328 bindings/356 inputs: fourteen
controls,4984 case hashes and202 unchanged independent proof hashes reconcile.
The physical prefix now qualifiesc08d/12ab at1710/0 with330 bindings/359
inputs. Its actual bounded sender emits separate count and BL fields and
exports exact initialized bytes/cache/count/frame/capacity plus decoder-side
count and padded-length reconstruction. Focus7/0, eight native header tests
both builds, references and quality gates pass. Fourteen full controls pass3
equivalents1710/0,9 incorrect1709/1 and2 incorrect1708/2;5026 case hashes and204
unchanged independent proof hashes reconcile. Retained records are under
`evidence\2026-11-18-header-prefix-*`.
The subsequent constructor/codebook chain passes59/0 and ten focused controls:
unused leaf frames and zero-suffix invariance extend actual canonical
assignment to the complete alphabet, tying stored BL codewords to decoded
prefix lengths. Twelve files are promoted; live/native gates pass and fresh
c98d/f6ff qualifies1715/0 with330 bindings/359 inputs. Ten full controls pass3
equivalents1715/0 and7 incorrect1714/1;3590 case hashes and204 unchanged
independent proof hashes reconcile. Records are under
`evidence\2026-11-18-header-codebook-*`. The next isolated canonical
length-stream refinement and exact prefix-field witness pass22/0; preceding
canonical-stream controls and native gates pass. The actual complete physical
header composer and constructor readiness now pass isolated25/0, with nine
native header tests in both configurations, three references and quality
gates. Fifteen focused controls pass;14 files are promoted and fresh acceptance
reports1718/0 with331 bindings/361 inputs. Fresh862f/e5f0 qualification passes
all15 controls, reconciling5415 case hashes and204 unchanged proof hashes.
Records are under `evidence\2026-11-19-header-stream-*`. The next
header/payload composer and constructor budget pass13/0, ten focused controls
and native gates;11 files are promoted and live gates pass. Its qualification
passes0997/8d9c at1720/0 with332 bindings/363 inputs: ten full controls,3630
case hashes and204 unchanged proof hashes reconcile. Records are under
`evidence\2026-11-19-dynamic-stream-*`. The next isolated canonical payload
identity and constructor-derived symbol domains pass9/0, ten focused controls
and native gates. Seven files are promoted; freshb1d5/8d60 qualifies1726/0
with332 bindings/365 inputs, ten full controls,3650 case hashes and206 unchanged
proof hashes. Records are under `evidence\2026-11-19-canonical-payload-*`.
The next decoder-prefix bridge passes13/0 and ten focused controls; three
proof/model/control files are promoted and live focus/formats pass.
Fresh3dfb/1faa qualifies1730/0 with332 bindings/365 inputs, ten full controls,
3650 case hashes and206 unchanged independent proof hashes. Records are under
`evidence\2026-11-19-payload-decoder-prefix-*`.
The next dynamic-frame composer passes14/0 and ten focused controls;
seven files are promoted and live native/quality gates pass, with ten
header tests in both configurations. Freshfec8/9b65 qualifies1731/0 with333
bindings/366 inputs, ten full controls,3660 case hashes and206 unchanged proof
hashes; records are under `evidence\2026-11-19-dynamic-frame-*`.
The next actual cost-selection capacity guarantee passes24/0,13 focused
controls and native gates; five files are promoted. Fresh8062/882c qualifies
1733/0 with333 bindings/366 inputs,13 full controls,4758 case hashes and206
unchanged proof hashes; records are under `evidence\2026-11-19-compressed-capacity-*`.
The isolated final-octet history composition passes39/0, ten focused controls
and native gates. Four files are promoted; live39/0 and native gates pass,
and fresh5c73/6f0c qualifies1734/0 with ten full controls,3660 case hashes and206
unchanged proof hashes; records are under `evidence\2026-11-19-alignment-history-*`.
The next isolated scalar match-prefix producer passes3/0,
eight focused controls and native gates; it is included in the joint promotion below.
The isolated fixed-frame composer passes13/0, combined45/0 and native gates;
ten controls pass. Scalar prefix and fixed framing share one guarded
promotion/qualification: eleven files are promoted against1734, live45/0 and
native gates pass. Freshba7a/8c42 qualifies1738/0 with335 bindings/371 inputs,
18 full controls,6678 case hashes and416 unchanged proof hashes; records are
under `evidence\2026-11-19-match-and-fixed-frame-*`.
The next isolated scalar-to-input-history bridge passes10/0 with decoder-copy
dependencies, twelve focused controls and native gates. It exports
conditional RFC overlap reproduction, not real State/window correspondence.
The next actual zero-byte-prefix helper used by match-search/RLE passes9/0,
coupled29/0 and native gates; all twenty word/history controls pass.
Seven guarded files are promoted, with live29/0 and native gates passing;
grouped unrestricted qualification passes1744/0 with336 bindings/372 inputs,
20 full controls,7440 case hashes and416 unchanged independent proof hashes.
Retained records are under `evidence\2026-11-19-match-word-history-*`.
The next isolated XOR-word-to-matching-prefix contract passes coupled33/0
and nine focused controls. Its additional original-input reproduction contract
passes33/0 and native gates; thirteen expanded focused controls pass.
Five exact files are promoted against qualified1744; live33/0 and native gates
pass. Unrestricted qualification passes1748/0 with13 full controls,372 source
identities,4836 case-input hashes and416 unchanged independent proof hashes.
The next isolated capacity extension covers fixed winners, ties and forced-fixed
selection with unchanged runtime code. Focus26/0 and native gates pass; fifteen
focused controls pass5 equivalents26/0 and10 incorrect25/1.
Four exact files are promoted against qualified1748; live26/0 and native gates
pass. Unrestricted qualification passes1749/0 with15 full controls,372 source
identities,5580 case-input hashes and208 unchanged independent proof hashes.
The complete scalar256-byte RLE search passes26/0 with exact maximal-prefix and
conditional distance-one input reproduction. Sixteen focused controls pass;
six guarded files are promoted, with live26/0 and all native gates passing.
Unrestricted qualification passes1757/0 with338 bindings, sixteen full controls,
372 source identities,5952 case-input hashes and208 unchanged independent proof hashes.
The next actual RLE prefix/tail/clipping path passes isolated28/0 and native gates;
thirteen focused controls pass. Seven guarded files are promoted; live28/0
and native gates pass. Unrestricted qualification passes1759/0 with339 bindings,
thirteen full controls,373 source identities,4849 case-input hashes and208
unchanged independent proof hashes.
Its exact original-input theorem remains
conditional on checked window correspondence; the State loop is not proved.
The next isolated composed probe removes the separate checked-prefix premise:
actual prefix comparison, tail production, clipping and retained failure result
pass29/0 and native gates. Fourteen focused controls pass; six guarded files
are promoted, with live29/0 and native gates passing. Unrestricted qualification
passes1760/0 with340 bindings, fourteen full controls,373 source identities,
5222 case-input hashes and208 unchanged independent proof hashes. The real State/window
correspondence and full loop remain open.
An isolated partial-input continuation passes30/0: the probe reconstructs
original input when only the preceding byte and `min(lookahead,258)` scan
bytes correspond to it, without treating scan padding as input. Thirteen
native tests per configuration and reference/quality gates pass; thirteen
focused controls pass. Five guarded files are promoted; live30/0 and native
gates pass. Unrestricted qualification passes1761/0 with340 bindings, thirteen
full controls,373 source identities,4849 case-input hashes and208 unchanged
independent proof hashes. Actual window
correspondence and ownership remain open.
The subsequent isolated physical-window caller passes32/0 and native gates;
its independent slice lemma bridges pointwise window/input equality to the
partial scan contract. Thirteen focused controls pass; seven guarded files are
promoted, with live32/0 and native gates passing. Unrestricted qualification
passes1763/0 with341 bindings, thirteen full controls,373 source identities,
4849 case-input hashes and416 unchanged independent proof hashes across four
paired controls. State must still establish bounds, initialized ownership
and the window/input relation.
An isolated actual window-copy producer now passes34/0 and native gates.
Exact copied-half/suffix frames bridge pre-slide input correspondence to
post-slide RLE scanning; twelve focused controls pass. Eight guarded files are
promoted; live34/0 and native gates pass. Unrestricted qualification passes1765/0
with342 bindings, twelve full controls,374 source identities,4488 case-input
hashes and416 unchanged independent proof hashes. Pinned official mutable
split/copy contracts are TCB dependencies. State cursor updates and ownership
remain open.
An isolated copy-plus-metadata caller passes35/0 and native boundary gates;
it ties post-slide input correspondence to the actual updated cursor.
Fourteen focused controls pass; five guarded files are promoted, with live35/0
and native gates passing. Unrestricted qualification passes1766/0 with343
bindings, fourteen full controls,374 source identities,5236 case-input hashes
and416 unchanged independent proof hashes. The unsupported `wrapping_sub_unsigned` call
uses the specified signed wrapping operation with an exactly representable
bounded offset instead; native tests compare against the original operation.
State premises, hash sliding and the complete fill loop remain open.
The next isolated sliding guard passes36/0 and native gates, deriving
branch-entry and unshifted input headroom from the exact threshold.
Ten focused controls pass, including paired threshold/contract corruption
rejected by the unchanged headroom guarantee. Five guarded files are promoted;
live36/0 and established native/quality gates pass. Fresh unrestricted
qualification passes1767/0 with344 bindings, ten full controls,374 source
identities,3740 case-input hashes and416 unchanged paired proof hashes.
State/reader progress remains open.
Isolated actual free-space subtraction/increment passes38/0 and native gates,
with ten focused controls passing, including paired numeric-contract
corruption rejected by capacity conservation. Six guarded files are promoted;
live38/0 and native/quality gates pass. Its unrestricted qualification passes
1769/0 with346 bindings, twelve full controls,374 source identities,4488
case-input hashes and416 unchanged proof hashes across four paired cases.
The next isolated actual reader-count/lookahead continuation passes40/0 and
native gates, with ten focused controls passing. Six guarded files are promoted;
live40/0 and native gates pass. Fresh unrestricted qualification passes1771/0
with348 bindings, twelve controls,375 source identities,4500 case-input hashes
and624 unchanged proof hashes across six paired cases. Raw-copy input identity and enclosing
State-loop progress remain open.
Isolated actual RLE consumption and full remaining-input preservation pass43/0
and native gates. Eleven focused controls pass; ten guarded files are promoted,
with live43/0 and native gates. Qualification passes1774/0 with349 bindings,
thirteen full controls,376 source identities,4888 case-input hashes and624
unchanged independent proof hashes across six paired controls.
Isolated full-input preservation through actual slide/shift passes44/0 and
native gates; thirteen focused controls pass. Three guarded files are promoted;
live44/0 and native gates pass. Qualification passes1775/0 with349 bindings,
thirteen controls,376 source identities,4888 case hashes and416 unchanged proof
hashes across four paired cases. Raw-reader/State producers remain open.
Isolated actual tally-to-input history composition passes49/0 and native gates;
twelve focused controls pass after a neutral XOR equivalent required explicit
byte-identity facts; promoted live focus passes51/0 and native gates pass.
Missing full-run source registrations were repaired; all378 candidate/live
identities match. Corrected qualification passes1782/0 with349 bindings, twelve
controls,378 source identities,4536 case hashes and420 unchanged paired proof
hashes. State and physical stream
composition remain open.
Isolated actual RLE literal and normalized-match producers pass85/0 with their
history/probe/consumer/tally dependencies and native gates. Eleven semantic
controls pass; seven guarded files are promoted, with live85/0 and native
gates. Qualification passes1784/0 with351 bindings, eleven controls,
379 source identities,4169 case hashes and630 unchanged independent proof
hashes across six paired cases. The next isolated actual discovery branch
passes86/0: exact minimum-run decision, retained prior on skipped probing,
bounded matches and original-input reconstruction. Explicit longest-tail
witness reasoning repaired the initial85/1 proof failure. Eleven focused
controls and live/native gates pass; five guarded files are promoted.
Qualification passes1785/0 with352 bindings, eleven controls,379 source
identities,4169 case hashes and420 unchanged proof hashes across four paired
controls. The next actual discovery/tally/consumption step passes
1/0 alone and87/0 with dependencies, preserving original-input history,
positive progress, prior<3, histograms and exact flush status. Native gates
pass; thirteen focused controls pass. Six guarded files are promoted;
live87/0 and native gates pass. Unrestricted step qualification runs.
Qualification passes1786/0 with353 bindings, thirteen controls,379 source
identities,4927 case hashes and630 unchanged proof hashes across six paired
controls. The next actual batching loop passes6/0 and combined89/0,
proving termination and repeated input-history preservation through the next
fill/flush boundary. Thirteen focused controls pass; six guarded files are
promoted. Live89/0 and native gates pass; unrestricted batch qualification runs.
Batch qualification passes1788/0 with354 bindings, thirteen controls,
379 source identities,4927 case hashes and630 unchanged proof hashes across
six paired controls. The next isolated decoder-backed payload-history join passes
combined25/0, connecting the actual dynamic stream's emitted field witness
to the original input prefix. A checked copy-output bridge and opaque history
predicates resolve resource-only failures without budget changes. All thirteen
focused controls pass. Six files are promoted against qualified1788; live25/0
and native gates pass. Payload-history qualification passes1798/0 with354
bindings, thirteen controls and381 source identities. Dynamic-frame propagation
passes fourteen focused controls after isolating its schedule/capacity assertion;
two guarded files are promoted. Live26/0 and native gates pass. Framed-history
qualification passes1798/0 with354 bindings, fourteen controls and381 source
identities. The fixed-code history bridge and actual fixed block/frame emitters
pass35/0, native gates and all fifteen focused controls. Six guarded files are
promoted; live35/0 and native gates pass. Fixed-history qualification passes1804/0
with354 bindings, fifteen controls and382 source identities;5730 case hashes
and214 unchanged independent proof hashes across two paired cases reconcile.
The next Huffman-only producer now composes literal loading, tallying
and cursor consumption through the next fill/flush boundary. Combined focus19/0
and native gates pass; all seventeen focused controls pass. Eight guarded files
are promoted; live19/0 and fresh native gates pass. An initial live run reused a
stale12-test package artifact; package-only cleanup reran all13 symbol-buffer
tests in each mode. Unrestricted Huffman-history qualification runs with384
inputs and356 production bindings. The first acceptance1807/0 stopped in controls
on a paired XOR-zero equivalent in the payload-history bridge; a checked scalar
normalization repairs it, with14/0 focus and paired14/0 versus12/2. Fresh exact-source
qualification now passes1808/0 with356 bindings, seventeen full controls and384
source identities;6528 case hashes and642 unchanged independent proof hashes
across six paired cases reconcile. This is the latest qualified snapshot.
An isolated stored-block/body/decoder-length join passes9/0; its physical
BFINAL/BTYPE/alignment composition passes combined11/0. Nine native unit-library
tests per mode, nineteen references and Clippy pass; all22 focused controls pass
(six equivalents11/0, sixteen incorrect10/1). The actual stored alignment/refill/
peek/parser caller and independent emitted-body bridge pass combined16/0 and
all11 controls, with eleven native tests per mode. A successor actual bounded
stored transfer passes combined20/0, thirteen native tests per mode, nineteen
references and Clippy; all ten controls pass. It joins input/output/block budgets,
typed initialized writes, exact output/tail and remaining length without a new
raw input cast. The original input-advance/remaining-assignment order is retained.
The final reader also proves count32/no surplus after a successful aligned header
under entry count at most32; the State caller must establish that bound.
Twenty-three guarded files are promoted. Live20/0, native13 per mode,2 public
integration tests (including48 mixed-block streaming schedules),19 references
and quality gates pass. Unrestricted acceptance passes1828/0 with364 bindings
and395 inputs. The initial45-control run stops because the stronger count32
assertion rejects the wrong refill width before the old expected precondition
diagnostic. After guarding every live identity for the registry-only correction
to the exact failed assertion, fresh qualification passes1828/0 with364 bindings
and395 inputs:11 equivalents1828/0,33 incorrect1827/1 and one incorrect1824/4.
All395 identities,17775 case-input hashes and218 unchanged independent proof
hashes across two pairs reconcile. Genuine records are retained under
`evidence\2026-11-19-stored-stream-repaired-*`. This boundary is now qualified;
raw ownership and whole stored-stream induction remain open. The typed copy loop
has no performance qualification.
The next isolated actual three-bit block reader and independent encoder-tag
bridge pass25/0 and all12 focused controls, including a paired BFINAL/model
change rejected by the unchanged independent proof. A successor's actual
scalar payload/dynamic-header cache-return induction passes joint111/0, with
the Huffman reader scope separately passing4/0 under function filtering.
Bulk alphabet refill may reach64 transient bits; the draining loop proves a
return bound of the entry count or7, while other new reader/caller contracts
bound it by the entry count or22. Native60 tests per mode, six public tests,
20 references, Clippy and formats pass. An off-by-one negative is inconclusive
at the unchanged solver limit; only the negative mutation claims are simplified
to false no-growth bounds. All eleven controls pass on unchanged proofs:
four equivalents111/0 and seven incorrect110/1.
The next actual public-priming guard/reset/append producer passes1/0 and
joint112/0. It preserves zero/error state, negative clearing, signed low-bit
semantics, request/capacity limits and the entry-count32 bound. The callback
decoder's separate general priming method is retained. Native62 tests per mode,
three public sync/priming tests,21 references and quality gates pass. All nine
function-focused priming controls pass (two equivalents1/0, seven incorrect0/1);
both context-reanchored existing fill controls pass2/0 versus0/2.
The exact26-file candidate delta is audited read-only. The later30-file promotion
below includes these successors; global State/fast-backend/raw ownership stays open.
An isolated successor extracts the actual RFC1950 header interpretation and
routes `Mode::Head` through its typed BitReader adapter. Parser plus independent
all-CMF/FLG byte theorem pass6/0; joint decoder/header/cache/priming focus passes
118/0, with four Huffman reader checks separately passing under function filtering.
FCHECK31, CM8, CINFO/window bounds, FDICT, legacy errors/window mutation and exact
zero/four-bit consumption are checked. Compatibility for arbitrary raw cached
words is preserved; only the separate RFC bridge uses an exactly two-octet word.
Header-prefix provenance and the following whole-cache reset are not proved.
Native64 tests per mode, twelve public tests across four suites,21 references,
Clippy and formats pass; standard zlib independently decodes the eight new empty
fixtures and preserves their sentinel. Fourteen controls pass three equivalents
6/0 and eleven incorrect5/1, including independent-proof rejection of paired
FDICT corruption;402 identities,5628 case hashes and222 unchanged independent
proof hashes reconcile. Thirty exact files are guarded against qualified1828
and promoted. Live118/0 plus four Huffman reader checks, native64 per mode,
public12, references21 and quality gates pass. Fresh unrestricted acceptance
passes1840/0 with367 bindings and402 inputs. Its48-control qualification fails
on an equivalent fill contract perturbing a downstream repeat-reader witness.
A ghost-only concrete-witness repair passes44/0; equivalent44/0 and false41/3
controls reconcile402 identities and804 case hashes. All402 live identities
guard its one-file promotion; exact unrestricted control replay runs before
fresh full qualification. Latest fully qualified remains1828.
The next isolated actual gzip marker/method/flag producer and independent
RFC1952 byte theorem pass4/0; joint decoder/header scope passes122/0. Full cached
magic equality and raw i32 flags on success/error are retained. Native65 tests
per mode, fourteen public tests (including318 valid gzip schedules and48 error
schedules),58 references, Clippy and formats pass. Seven fixtures are independently
decoded by standard zlib. Fifteen controls pass three equivalents4/0 and twelve
incorrect3/1;406 identities,6090 case hashes and336 unchanged independent proof
hashes across three pairs reconcile. Both paired corruptions fail in the
unchanged independent RFC proof.
This source is unpromoted; exact header provenance, subsequent resets, optional
field/checksum induction and complete wrapper/State/FFI ownership stay open.

The isolated actual const `zswap32` implementation now uses checked byte
operations because the pinned verifier rejects the original standard endian
conversions. No assumption wrapper is added. Actual implementation plus the
independent all-four-octet RFC1950 theorem pass3/0; joint scope125/0, native66
per mode, fifteen registered public tests,63 references and quality gates pass.
Eleven controls pass three equivalents3/0 and eight incorrect2/1;409 identities,
4499 case hashes and226 unchanged independent proof hashes across two pairs
reconcile. Coupled outer-octet corruption fails in the independent RFC theorem.

The subsequent actual header-state producer passes8/0, joining parsing,
distance/family/checksum initialization and reset with exact error frames.
Joint scope127/0, native67 per mode, public15, references63 and quality gates
pass. Twelve controls pass three equivalents8/0 and nine incorrect7/1;
409 identities and4908 case-input hashes reconcile. The successor is unpromoted.
An initial Windows linker path-length failure is not semantic evidence. The payload
frame requires exactly16 counted bits; exact header provenance, supplied
checksum-constant binding and full State ownership remain caller obligations.
The next actual dictionary-ID reader passes header/word scope13/0 and joint129/0;
a general counted-cache prefix theorem passes separate function focus1/0.
Native68 per mode, public15, references63 and quality gates pass. Twelve controls
pass three equivalents5/0 and nine incorrect4/1;409 identities and4908 case
hashes reconcile. Exact32-bit field provenance, dictionary validation
and full State ownership remain open; this successor is also unpromoted.
The next isolated actual trailer-word selector and independent RFC1950/RFC1952
bridges pass8/0, native69 per mode, public16, references63 and quality gates.
Signed nonzero family flags retain legacy gzip selection. The new independent
nonzero-CRC fixture covers212 streaming schedules. Controls/qualification remain open.
Whole State/window and
outer streaming induction remain open.
This is not yet a whole-decoder progress/accounting theorem.
State free-capacity and ownership remain open.
It uses the pinned official vstd `u64::trailing_zeros` contract; the native
standard/compiler implementation remains in the TCB. No local trust shim
or solver-budget increase was added.
State free-capacity/ownership and the
cross-call alignment join remain open.
Raw-ownership and complete State/stream obligations remain open.

Fresh05e4/d28d qualifies1165/0 with184 production bindings: actual Pending
metadata, canonical first-code recurrence and MSB-first Huffman reversal.
Eighteen controls pass5 equivalent1165/0,12 incorrect1164/1 and1 model1163/2.
All209 source identities,3762 case-input hashes and122 unchanged proof hashes
across2 paired cases reconcile. Three genuine records are retained as
`evidence\2026-11-17-encoder-codes-*`. Native47 encoder tests pass normally
and with debug counters; public reset/prime regressions pass debug/release.
Physical storage, raw ownership and whole-caller induction remain open.

The actual canonical assignment loop now qualifies2216/5d39 at1171/0 with185
bindings. Nine controls pass2 equivalent1171/0,6 incorrect1170/1 and1 model1169/2;
214 source identities/1926 case hashes/124 unchanged proof hashes across2
paired cases reconcile. Three genuine records are retained. Dependency
focus19/0,48 native encoder tests and lint pass. Its independent numeric
interpretation and frame theorem cover valid complete RFC alphabets;
tree construction remains unproved. Diagnostic logging is outside the
functional proof; no complete encoder or roundtrip theorem is claimed.

Actual active-symbol initialization and priority-heap sifting pass combined
focus22/0, including membership/maximum, lexicographic minimum, active multiset,
frame and termination. Native52 encoder tests, public reset/prime regressions,
three corpus comparisons against zlib-ng and lint pass. Joint222-input/
188-binding qualification35d7/e146 passes1192/0:21 controls pass4 equivalent
1192/0,15 incorrect1191/1 and2 incorrect1190/2. All222 identities/4662 case hashes
and256 unchanged independent proof hashes across4 paired cases reconcile;
three genuine records are retained. Whole Heap/State ownership,
forced leaves, merging, histogram production and encoder roundtrip remain open.

The subsequent actual minimum-removal and parent-write helpers are integrated:
dependency focus39/0 and54 native encoder tests pass, normally/with debug
counters, alongside lint and three corpus comparisons. Their228-input/
190-binding root qualifies06fc/e080 at1210/0;15 full-kernel controls pass3
equivalent1210/0,11 incorrect1209/1 and1 model1208/2. All228 identities,
3420 case hashes and132 unchanged independent proof hashes across2 pairs
reconcile; three genuine records are retained.
Conditional forest/mass/depth lemmas do not establish the real constructor's
incoming invariants. That tranche qualifies1210/0.

The subsequent actual merge and whole heap-collapse loop pass dependency
focus56/0, preserving exact root/count/archive position, conserved frequency,
depth bound, termination and frames under explicit entry premises. Native57
encoder tests, three zlib-ng corpus comparisons, public reset/prime regressions
and lint pass. The234-input/192-binding root qualifies1db0/f051 at1226/0:
19 controls pass3 equivalent1226/0,15 incorrect1225/1 and1 paired1224/2.
All234 identities/4446 case hashes/136 unchanged proof hashes across2 pairs
reconcile; three genuine records are retained. Initial/forced-leaf accounting, archived parent topology,
length balancing and full encoder correctness remain open.

The next live constructor/archive scope passes20/0, connecting archived parent
ordering, binary child counts, exact original-leaf/generated-parent inventory,
the final root store and independent concrete-child/path witnesses.
All57 encoder tests pass in ordinary/debug-counter configurations with stronger
graph assertions. All22 focused controls pass at1730; fresh acceptance293f is
1245/0 with193 bindings on239 inputs. Full controls/audit436f now qualify it:
4 equivalent1245/0,13 incorrect1244/1,3 incorrect1243/2 and2 incorrect1242/3,
with239 source identities/5258 case hashes/140 unchanged proof hashes across2
pairs reconciled and three genuine records retained. Frozen edit reconstruction
also checks same-file paired mutations. Preparation candidates remain unregistered
and pass9/0 with actual initialization/dummy forest and mass postconditions.
Unregistered root/length-assignment and field-reuse candidates pass11/0 and2
native tests in debug/optimized configurations. Padding-cost candidates pass2/0
and1 native test; conditional balancing candidates pass20/0 and2 native tests.
Tree-weight/histogram/increment candidates pass35/0 separately. They derive
overflow/weight and shorter-prefix bounds from actual binary links and exact
inventory under an exact leaf-histogram premise. The whole first-pass caller,
costs and final length reassignment remain open; the new increment is not yet
native-called. Archive traversal now proves that skipping internal nodes yields
the exact original-leaf histogram. Two standalone native integration tests pass
debug/optimized, with Clippy; all19 current candidate modules pass combined77/0.
Six focused histogram controls pass2 equivalent35/0,2 incorrect34/1 and2
incorrect33/2 with246 frozen inputs and unchanged proofs per case.
The subsequent executing first-pass candidate produces the exact histogram,
overflow and both cost totals under explicit graph/table/counter premises.
Its increment bound is derived from archive uniqueness. All24 candidate modules
pass combined86/0; the native integration tests also cover the first pass and
its cost totals. All seven first-pass controls pass atf54c, preserving251 frozen
inputs per case. The real `gen_bitlen` now calls the first pass and balancing
loop; live focus75/0,63 native encoder tests normally/with debug counters, corpus
comparisons, public regressions and lint pass. The expanded258-input/199-binding
root qualifies dd1c/7fd0 at1320/0. All20 full controls pass6 equivalent1320/0,
11 incorrect1319/1,1 incorrect1318/2 and2 incorrect1317/3. The audit reconciles
258 identities/5160 case hashes/304 unchanged proof hashes across4 pairs;
three genuine records are retained.
Unregistered readiness/pipeline/reassignment/cost-readiness candidates pass30/0.
They derive complete prefix counts and the reassignment flag from the first
pass, then prove reverse scanning, exact final assigned histogram, cost
conservation and node/frequency frames. Three pipeline/dispatch and seven
scan/reassignment native tests pass debug/optimized. The actual first-pass
cost derives the subtraction lower bound; native reassignment products and
State counter addition headroom remain explicit entry premises.
Those candidates have now been integrated into the real `gen_bitlen`.
Live dependency focus105/0,73 native encoder tests in both configurations,
lint, corpus comparisons and public regressions pass. All12 integrated
focused controls pass at7f68. Fresh9b31/6c81 qualifies1350/0 with204
production bindings on271 inputs. All12 full controls pass3 equivalent1350/0,
7 incorrect1349/1 and2 incorrect1347/3;271 identities/3252 case hashes/158
unchanged proof hashes across2 pairs reconcile and three genuine records
are retained. Nine unregistered canonical-readiness and nine frequency-order/
sibling-mass/product lemmas pass26/0 with the preparation dependency and local
arithmetic checks. Four frozen candidate controls pass; strengthened native
merge tests pass normally/with debug counters. Conditional original/clamped/
non-increasing length products now fit `u16`; increasing lengths remain open.
These candidates are outside
the1350 total. The frequency part is subsequently integrated into the actual
merge/constructor, with no stronger entry premises: initialization, transition,
descending archive order, sibling sums and root-distance products now pass
focus16/0. Fresh86be/3727 qualifies1364/0 with204 bindings on273 inputs.
All six full controls pass2 equivalent1364/0,1 incorrect1363/1,1
incorrect1361/3 and2 incorrect1362/2;1638 case-input hashes reconcile.
Three genuine frequency evidence records are retained. Native merge tests
pass in both configurations, with lint/formats. State/preparation budgets,
increasing-length products, canonical caller composition and whole-encoder
correctness remain open.

Actual preparation now qualifies35a2/2bf0 at1379/0 with209 bindings:
five same-source helpers compose initial selection, exact dummy-leaf/counter
updates and priority ordering. Focus31/0,76 native encoder tests in both
configurations, lint, corpus comparisons and public regressions pass.
Eight full controls pass2 equivalent1379/0,5 incorrect1378/1 and1 paired1376/3;
284 identities/2272 case hashes/164 unchanged proof hashes across2 pairs
reconcile. Three genuine preparation records are retained. Raw-tree composition
and canonical readiness remain unregistered candidates. The integrated15-bit
product continuation now produces strict-prefix/low-bucket/rank premises in
the actual pipeline; its combined dependency focus passes52/0 and five focused
semantic controls pass. Two native pipeline tests pass in normal/debug-counter
builds, with lint/formats. Freshf71a/ee3c qualifies1401/0 with209 bindings;
five controls and288 identities/1440 case hashes/172 unchanged paired proof
hashes reconcile. Three genuine product records are retained. State entry budgets,7-bit
frequency bounds and canonical caller composition remain open at that snapshot.

Raw-frequency heap construction subsequently qualifies8ba8/1ce4 at1406/0 with210
bindings. Its five full controls and291 identities/1455 case hashes/174 unchanged
paired proof hashes reconcile. The actual `build_tree` uses the composition.
Next, `length_complete` and `tree_finish` now integrate generation, reassignment
and canonical assignment. Live focus72/0,80 native encoder tests in both
configurations, reference/public regressions and lint/formats pass.
Fresh326b/7804 qualifies1424/0 with212 bindings; seven full controls and295
identities/2065 case hashes/178 unchanged paired proof hashes reconcile.
Three genuine completion records are retained. The next raw-tree caller and
entry-readiness candidate pass5/0 outside1424;7-bit scan frequency limits and
State budgets remain explicit unresolved joins.

Raw-tree composition now qualifies9829/8181 at1429/0 with213 bindings.
Five full controls and297 identities/1485 case hashes/180 unchanged paired
proof hashes reconcile. The actual `build_tree` calls this checked composition.
Zero-frequency reset and the two real code-length scans now pass focus10/0,
82 native encoder tests both configurations, reference/public and lint/formats.
They establish a316 total-frequency bound and safe products, not complete
run-length wire correspondence. Fresh a8bc/b1fe qualifies1439/0 with217 bindings:
six full controls pass2 equivalent1439/0 and4 incorrect1438/1. All301 identities
and1806 case hashes reconcile; no paired controls in this bounds-only tranche.
Enclosing State joins remain pending. The next integrated shared classifier,
exact scan expansion/histogram and two-alphabet composition pass23/0 focused
checks. Six controls pass2 equivalent23/0,3 incorrect22/1 and1 paired21/2;
84 native encoder tests both configurations and direct wire regressions pass.
Fresh3782/c71d qualifies1452/0 with219 bindings: ten full controls pass3
equivalent1452/0,6 incorrect1451/1 and1 paired1450/2;305 identities/3050 case
hashes/184 unchanged paired proof hashes reconcile. The actual emitter shares
the classifier, but complete emitter/bitstream correspondence remains open.
The next cursor/schedule producer now drives both actual loops; combined
focus32/0,85 native encoder tests both configs, seven release tree tests,
reference/lint/formats pass. Twelve focused controls pass4 equivalents32/0,
5 incorrect31/1 and3 incorrect30/2. Fresh f247/3a97 qualifies1461/0 with220
bindings: twelve full controls pass4 equivalents1461/0,5 incorrect1460/1 and3
incorrect1459/2. All309 identities/3708 case hashes/372 unchanged paired proof
hashes reconcile. The next actual tally/initial-EOB producer passes focus7/0
and87 native encoder tests both configs, with reference/lint/format gates.
Six focused controls passed2 equivalents7/0 and4 rejections6/1; these newer
sources are outside1461.

## Qualified encoder field dispatch

The actual `send_bits` calls `bit_send::prepare`, deriving the total from field
length, checking the exact below64/full-word branch, and composing append,
merge and byte serialization. The overflow result deliberately retains the
pre-Pending-write partial state; suffix commit remains after a successful
write. Canonical87/0,42 native encoder tests in normal/debug-counter builds
and lint/formats pass. Fresh2501/da68 qualifies1144/0 with177 bindings; seven
controls pass2 equivalent1144/0 and5 semantic rejections1143/1. All197
identities/1379 case hashes reconcile;3 genuine records are retained.
No full989-control/native191-test or performance replay. Pending ownership
and whole-method public-input induction remain open.

## Qualified RFC block-header producer

The actual enum and header arithmetic are shared in `deflate::block_header`;
the original enum path is re-exported. `emit_tree` calls the checked producer.
All variants/final flags yield exactly the clean three-bit RFC header, against
a named-case model and independent decoded-tag theorem. Canonical86/0,
all-six-tag/every-register-boundary native emission and lint/formats pass.
Fresh0192/6bd0 qualifies1143/0 with176 bindings. Eight controls pass2 equivalent
1143/0,4 code-only1142/1 and2 model/paired1141/2 rejections;196 identities/
1568 hashes/118 unchanged proof hashes across2 pairs reconcile, with3 genuine
records retained. No full982-control/native191-test or performance replay.
Pending ownership, complete methods and encoder roundtrip remain open.

## Qualified encoder word overflow

The actual overflow branch calls checked merge/serialization/suffix producers,
covering register/field widths0..64 and totals64..128. Exact first-word and
retained-bit contracts join an independent sequence-partition theorem, without
reordering writes relative to Pending capacity failure. Canonical81/0,
native41 encoder tests,2 release/debug-counter boundary tests, public priming
regressions and lint/formats pass. Fresh2548/d644 qualifies1138/0 with175
bindings; eight controls pass2 equivalent1138/0 and6 semantic rejections1137/1.
All192 identities/1536 case hashes reconcile;3 genuine records are retained.
No full974-control/native190-test or performance replay. Pending ownership,
complete enclosing methods and field-producer bounds remain open.

## Qualified encoder nonoverflow append

The actual `send_bits` nonoverflow branch calls checked `bit_append::append`.
Exact OR/count, preceding-bit preservation, low-first concatenation and clean
unused bits hold under explicit clean-field and below64 total-width premises.
Canonical77/0, the complete count/width native matrix in normal/`ZLIB_DEBUG`
builds and lint/formats pass. Freshbf1f/e56d qualifies1134/0 with173 bindings;
five controls pass1 equivalent1134/0 and4 semantic rejections1133/1.
All189 identities/945 case hashes reconcile;3 genuine records are retained.
No full966-control/native188-test or performance replay. Real field producers,
overflow emission and Pending ownership remain open.

## Qualified encoder byte flushing

The actual BitWriter flush/alignment methods call five checked same-source
helpers for serialization, byte selection and post-emission state updates.
They establish the emitted low-first prefix, residual register, zero padding
and final-octet usage without moving state mutation before `Pending::extend`.
Canonical focus75/0, native38 encoder tests,3 `ZLIB_DEBUG` boundary tests,
public priming regressions and lint/formats pass. Freshd2ab/4bdf qualifies
1132/0 with172 bindings. Eleven controls pass3 equivalent1132/0,7 direct
1131/1 and paired1127/5 rejections;186 identities/2046 hashes/112 unchanged
proof hashes across2 pairs reconcile, with3 genuine records retained.
The pinned verifier lacks `u8::div_ceil`; bounded arithmetic uses one documented
local Clippy allowance, not a new trusted contract. No full961-control,
native187-test or performance replay. Pending ownership, whole-method and
incoming-state induction remain open.

## Qualified encoder priming insertion

The actual priming loop calls `encoder_prime::insert`, proving exact masked
word/count results, low-first concatenation, preceding-bit preservation and
clean unused bits. Canonical dependency focus63/0, two public regressions in
debug/release and lint/formats pass. Fresh48d8/44ac qualifies1120/0 with167
bindings; seven controls pass2 equivalent1120/0 and5 semantic rejections1119/1.
All183 source identities/1281 case-input hashes reconcile;3 genuine records
are retained at `evidence\2026-11-16-encoder-prime-*`. No full950-control,
native-suite or performance replay. The complete public priming loop,
incoming state invariant and Pending ownership are not proved by this helper.

## Qualified scalar CRC word reduction

The actual word-table initializer and shared native table-XOR reducer are
checked against `raw_update(0, bytes)`, using a weighted-prefix consequence
of the independent byte recurrence. Canonical CRC focus108/0, nineteen native
CRC tests and qualified lint/formats pass. Fresh4f52/c71d qualifies1029/0
with154 bindings and nine controls:2 equivalent1029/0,6 incorrect1028/1,
paired high-byte OR1025/4. All162 identities/1458 case hashes/94 unchanged
independent proof hashes across two pairs reconcile;3 genuine records are
retained at `evidence\2026-11-16-crc-word-*`. An independent function-only
check rejects paired high-byte corruption0/1.

The pinned iterator library lacks a fold contract; the actual inner reduction
uses an indexed loop in both builds, retaining a borrowed table and inlining.
Target-selected word width has a native compile-time size assertion; only
Windows x86-64 is qualified. Outer word-state/seed and endian/alignment joins,
braid accumulation, dispatch and other platforms remain open. No performance,
full875-control or full178-test native replay is claimed.

The subsequent actual wide-XOR seed join qualifies72c4/0817 at1047/0 with155
bindings. Its result has the exact native numeric value and the canonical
raw-update meaning for arbitrary CRC/lane seeds. Six lemmas establish
one-byte transport, residual exhaustion, arbitrary-length induction and the
little-endian representation bridge. Focus126/0, native20 and qualified lint
pass. Nine controls pass2 equivalent1047/0,5 incorrect1046/1,
fourth-byte1045/2 and paired low-byte1043/4. All164 identities/1476 hashes/
96 unchanged proof hashes across two pairs reconcile;3 genuine records are
retained at `evidence\2026-11-16-crc-word-seed-*`. Independent word-byte
correspondence rejects paired corruption3/1. No full884-control or full179-test
native replay; actual byte conversion, outer fold and alignment remain open.

Actual byte production and complete single-word update subsequently qualify
4db8/e40e at1053/0 with157 bindings. The same-source bounded serializer and
wide-XOR/table-reduction composition return the exact raw byte recurrence.
Canonical132/0, native20 and qualified lint/formats pass. Seven controls pass
1 equivalent1053/0,4 incorrect1052/1 and2 paired1051/2. All166 identities/
1162 case hashes/147 unchanged proof hashes across three pairs reconcile;
3 genuine records are retained at `evidence\2026-11-16-crc-word-bytes-*`.
Paired byte-order and upper-word truncation mutations each pass producer-only
refinement1/0 but fail independent encoding3/1. No new trusted conversion stub.
No full891-control/179-test or performance replay. Outer word iteration,
native endian normalization/alignment and braid/dispatch remain open.

Actual outer word iteration now qualifies3d0c/5d0e at1070/0 with159 bindings.
Its unconditional typed-slice result combines canonical raw byte updating
with independently weighted lane seeds, including missing/excess lane rules.
Canonical focus147/0, separate model termination2/0, native21 CRC tests and
qualified lint/formats pass. Nine controls pass2 equivalent1070/0,
5 incorrect1069/1, weighting1067/3 and paired first-lane1068/2.
All169 identities/1521 hashes/100 unchanged proof hashes across two pairs
reconcile;3 genuine records are retained at
`evidence\2026-11-16-crc-word-stream-*`.
Paired first-lane reuse passes producer-only refinement1/0 but fails the
unchanged independent two-lane theorem1/1. Native little-endian normalization
is explicit and checked; the retained big-endian intrinsic is not qualified
or given an assumed contract. Aligned input, generic braid cache/accumulation,
dispatch and other platforms remain open. No full900-control/native180-test
or performance replay is claimed.

The actual braid row subsequently qualifies2eb1/21af at1074/0 with160 bindings.
Its table-row premise yields exact per-lane polynomial contributions,
preserved incoming CRCs, residual words, cross-lane frames and termination.
The native compiler-workaround attributes remain on the actual row boundary.
Canonical153/0, native22 and qualified lint/formats pass. Nine controls pass
2 equivalent1074/0 and7 incorrect1073/1;171 identities/1539 hashes reconcile.
Three genuine records are retained at `evidence\2026-11-16-crc-braid-row-*`.
The canonical model is unchanged; no paired edits, full909-control/native181-test
or performance replay. Actual cache supply, complete block accumulation and
outer braid composition remain open; the table premise is not a cache oracle.

The actual default five-lane cache/getter now qualifies2265/2e57 at1077/0
with161 bindings. Both public scalar routes pass it to the existing generic
algorithm; internal4/5/6 variants retain their cached generators and test
that same body. Canonical156/0, native22 and qualified lint/formats pass.
Five controls pass2 equivalent1077/0 and3 incorrect1076/1;172 identities/
860 hashes reconcile. Three genuine records are retained at
`evidence\2026-11-16-crc-braid-cache-*`.
No new trusted cache stub, runtime table recomputation or public API narrowing.
No paired edits, full914-control/native181-test or performance replay.
Complete block/outer braid, alignment ownership and dispatch remain open.

Complete actual braid blocks now qualify7e77/3748 at1090/0 with163 bindings.
Canonical169/0, native23 default and separate host-supported AVX2 tests,
lint/formats pass. Ten controls pass3 equivalent1090/0,6 incorrect1089/1 and
paired seven-bit corruption1087/3. All175 identities/1750 case hashes and104
unchanged proof hashes across2 pairs reconcile. Three genuine records are
retained at `evidence\2026-11-16-crc-braid-block-*`. The actual shared row
retains the original compiler-workaround boundary. No full924-control/native182-test
or performance replay. Outer iteration/merge, aligned ownership and dispatch
remain open.

Complete actual typed-word braid iteration and merging now qualify453b/a918
at1110/0 with164 bindings. Canonical189/0, native24 default/host-supported
AVX2 and lint/formats pass. Eleven controls pass3 equivalent1110/0,7
incorrect1109/1 and paired first-lane corruption1105/5;177 identities/1947
hashes/106 unchanged proof hashes across2 pairs reconcile. Three genuine
records are retained at `evidence\2026-11-16-crc-braid-stream-*`.
No full933-control/native183-test or performance replay. Prefix/suffix and
complements are next; `align_to` remains unsupported, not replaced by an
assumed contract. Physical ownership/representation and dispatch stay open.

Actual CRC fragment/complement/default-cache callers now qualifye25a/4271 at
1114/0 with166 bindings. Canonical193/0, native25 default/host-supported AVX2
and lint/formats pass. Ten controls pass3 equivalent1114/0,6 incorrect1113/1
and paired nonzero-seed corruption1112/2;179 identities/1790 hashes/108
unchanged proof hashes across2 pairs reconcile. Three genuine records are
retained at `evidence\2026-11-16-crc-braid-fragments-*`.
No full943-control/native184-test or performance replay. `align_to` remains a
separate unverified physical boundary; no local trusted adapter was introduced.

## Qualified actual distance composition

Both slow distance sites now call shared read/drop/counter/metadata composition.
Canonical2/0 and native167/public4+3+2 pass. The independent source-symbol
width theorem rejects paired reintroduction of B07 into executable and local
model1/1. Freshabb5 passes905/0 with131 bindings; eighta5b3 controls pass3
equivalent905/0 and5 semantic904/1. All124 identities/992 case hashes and70
unchanged proof hashes in two pairs reconcile, with3 genuine records retained
under `evidence\2026-11-16-payload-distance-*`. No full731 replay is claimed.
Both DistExt branches now use the same-source distance-extra/limit-policy
helper. Canonical focus passes9/0; native168/public4+3+2 and qualified lint/
formats pass. Fresh617e acceptance passes914/0 with132 bindings; nine997c
controls pass3 equivalents/6 semantic rejections. All127 identities/1143 hashes/
72 unchanged proof hashes in two pairs reconcile, with3 genuine records
retained under `evidence\2026-11-16-distance-extra-*`. No full740 replay.
Both native Match branches now use the checked segment planner: canonical7/0,
paired origin corruption4/3, native169/public4+3+2+1 and qualified lint/formats
pass. Freshaa1a acceptance passes921/0 with133 bindings; nine8adc controls pass3
equivalents/6 semantic rejections. All131 identities/1179 hashes/74 unchanged
proof hashes in two pairs reconcile;3 genuine records are retained under
`evidence\2026-11-16-match-segments-*`. No full749 replay.
Actual Writer::push now uses the checked literal-output helper: canonical4/0,
native170/public4+3+2+1 and qualified lint/formats pass. Independent byte and
storage-frame obligations reject paired corruptions2/1 and3/1. Fresh60a8
acceptance passes925/0 with134 bindings; nineb523 controls pass3 equivalents/
6 semantic rejections. All135 identities/1215 hashes/114 unchanged proof hashes
in three pairs reconcile, with3 genuine records retained under
`evidence\2026-11-16-literal-output-*`. No full758 replay. This newly exercises
pinned upstream vstd MaybeUninit contracts without project admissions; the
raw Writer adapter and capacity establishment remain unproved.
Both Writer scalar forward loops now use the checked helper: canonical6/0,
native171/public4+3+2+1 and qualified lint/formats pass. Fresh1078 passes931/0
with135 bindings. Ten9381 controls pass3 equivalent931/0,5 semantic930/1,
paired927/4 and928/3. All138 identities/1380 hashes/117 unchanged proof hashes
across three pairs reconcile;3 genuine records are retained under
`evidence\2026-11-16-match-copy-*`. No full768 replay.
The non-progress control specifically fails the decreases obligation.
The actual nonoverlap fallback now passes canonical3/0 and native172/public
4+3+2+1 plus qualified lint/formats. Fresh3648 passes934/0 with136 bindings;
nine8b0f controls pass3 equivalent934/0,4 semantic933/1 and paired929/5 plus931/3.
All140 identities/1260 hashes/120 unchanged proof hashes across three pairs
reconcile;3 genuine records are retained under
`evidence\2026-11-16-match-nonoverlap-*`. No full775 replay.
It reuses the existing RFC model and pinned upstream copy_within contract.
Both real borrowed-slice Writer sites now call the checked copy helper:
canonical4/0, native173/public4+3+2+1 and qualified lint/formats pass.
Initial6439 acceptance passes938/0, but e422 fails an equivalent association
control and remains unqualified. Checked upstream concatenation associativity
repairs the ghost proof without changing executable/model/control semantics.
Fresh95af passes938/0 with137 bindings; nine1e57 controls pass3 equivalent938/0,
4 semantic937/1 and2 paired936/2. All143 identities/1287 hashes/123 unchanged
proof hashes across three pairs reconcile;3 genuine records are retained under
`evidence\2026-11-16-output-copy-*`. No full784 replay.
A probe confirms the original slice fill is unsupported by the pinned verifier.
The subsequently qualified distance-one implementation below deliberately
replaces it in production with a checked loop, without a local trusted contract.
Chunk/vector paths remain unproved.
General State/ownership and history remain open.

## Qualified actual window append metadata

The three real Window::extend metadata operations now pass canonical7/0:
split bounds, full replacement, partial/wrapped updates, retained-byte counts
and circular cursor movement. Five targeted window tests, public match1 and
qualified lint/formats pass. Fresh693e passes945/0 with140 bindings;
elevena44a controls pass3 equivalent945/0,6 semantic944/1 and2 paired942/3.
All147 identities/1617 hashes/126 unchanged proof hashes across three pairs
reconcile;3 genuine records are retained under
`evidence\2026-11-16-window-metadata-*`. No full795 replay.
The native incoming-state/ownership boundary remains open.
The three unchecksummed native copy sites now use the checked byte helper:
canonical5/0, six named window tests/public match1 and qualified lint/formats
pass. Full and partial history are composed directly from copy/metadata
relations; each history theorem rejects paired source/model corruption0/1.
Fresh371f passes950/0 with141 bindings; ten7f51 controls pass3 equivalent950/0,
5 semantic949/1 and paired946/4 plus947/3. All150 identities/1500 hashes/129
unchanged proof hashes across three pairs reconcile;3 genuine records are
retained under `evidence\2026-11-16-window-copy-*`. No full805 replay.
Raw wrapper induction and checksum-copy backends remain open.
Both actual borrowed-copy callers now execute the copy-plus-counter composition.
Canonical and equivalent-source focus pass1/0; targeted Writer/public match
regressions and qualified lint/formats pass. Freshe016 qualifies951/0 with142
bindings; ninec151 controls pass3 equivalent951/0,4 semantic950/1 and paired
948/3 plus949/2. All151 identities/1359 hashes/129 unchanged proof hashes in
three pairs reconcile;3 genuine records are retained under
`evidence\2026-11-16-output-append-*`. Initialfdb4/9729 remains unqualified;
checked extensionality repairs the equivalent-source proof without runtime or
model changes. No full811 replay. Raw entry and other backends remain open.
Actual unchecksummed Window dispatch now uses the executing append composition.
Canonical and equivalent-paired focus pass1/0; seven named window tests/public
match1 and qualified lint/formats pass. Fresh7f3c qualifies952/0 with143 bindings;
nine5e74 controls pass3 equivalent952/0,4 semantic951/1 and paired948/4 plus949/3.
All152 identities/1368 hashes/129 unchanged proof hashes across three pairs
reconcile;3 genuine records are retained under `evidence\2026-11-16-window-append-*`.
Initial5080/ba93 remains unqualified; local history subproofs repair its
equivalent-case resource exhaustion without model/runtime/contract/budget changes.
No full817 replay. Constructor/raw ownership and checksum backends remain open.

Both actual scalar match callers now compose the original filled increment
with physical copying, and both actual copy-buffer extents use the checked
helper. Canonical3/0 and eleven focused controls pass. Fresh4023 qualifies955/0
with145 bindings; eleven65b3 controls pass3 equivalent955/0,6 semantic954/1
and paired950/5 plus952/3. All154 identities/1694 hashes/132 unchanged proof
hashes across three pairs reconcile;3 genuine records are retained under
`evidence\2026-11-16-match-append-*`. Seven named Writer tests/public match1
and qualified lint/formats pass; no full825 replay. Physical entry and
fill/chunk/nonoverlap accounting remain open.
Both actual Match branches now use the checked remaining-length/mode helper.
Canonical6/0 and fresh56d6961/0 with146 bindings pass. Twelve5b47 controls pass
4 equivalent961/0,4 semantic960/1 and paired954/7, two958/3 and959/2.
All156 identities/1872 hashes/270 unchanged proof hashes across six pairs
reconcile;3 genuine records are retained under `evidence\2026-11-16-match-progress-*`.
Public match1/mark2 and qualified lint/formats pass; no full831 replay.
Split and window-segment induction each independently reject paired
constant-source corruption0/1. Complete State/ownership induction stays open.

Both actual Writer distance-one branches now execute `match_fill::append`,
preserving the counter-before-copy order. Canonical3/0 and all twelve focused
controls pass, including a specifically decreasingness-failing unchanged-state
`continue`. Fresh2676 qualifies964/0 with148 bindings; twelvee654 controls pass
3 equivalent964/0,7 semantic963/1 and paired957/7 plus961/3.
All157 identities/1884 hashes/135 unchanged proof hashes across three pairs
reconcile;3 genuine records are retained under `evidence\2026-11-16-match-fill-*`.
Seven named Writer tests/public match1+mark2 and qualified lint/formats pass;
no full840-control or full176-test native replay. The actual replacement matches
the original count-plus-fill in6993 native cases and identical normalized48-line
optimized assembly bodies on Rust1.99.1 x86_64-pc-windows-msvc; both emit `memset`.
This is not a timing benchmark or cross-platform performance claim.
Other-platform performance, raw entry and remaining backends stay open.

Actual Window constructors and reset now use checked empty-metadata producers.
The independent empty-history theorem permits arbitrary stored bytes; the
native wrapped-reset/append test also checks that reset leaves storage unchanged.
Canonical10/0, ten focused controls, eight Window tests/public match1+mark2 and
qualified lint/formats pass. Fresh70a6 qualifies967/0 with150 bindings;
tene0e2 controls pass3 equivalent967/0,4 direct966/1, history-model963/4 and
two paired962/5. All157 identities/1570 hashes/135 unchanged independent proof
hashes across three pairs reconcile;3 genuine records are retained under
`evidence\2026-11-16-window-entry-*`. Initial71d8/9473 remains unqualified:
the history mutation failed at the intended proof but its diagnostic filename
defaulted to the model. Only the expected path was corrected, without weakening
the mutation or guard. No full847-control or full177-test native replay.
Unsafe setter/cloning, raw ownership and callback-state induction remain open.

CRC generator algebra now qualifies ed6a992/0 with150 production bindings.
Seventeen proof helpers derive shift composition, multiplication linearity/
shift transport, reflected identity, commutativity, universal monomial transport
and polynomial reduction without changing executable code or the canonical model.
Canonical proof61/0 and explicit CRC production/proof scope71/0 pass.
Tenb6b6 controls pass3 equivalent992/0, zero-seed986/6, sum/coefficient985/7 each,
high-shift990/2, paired OR-for-XOR984/8 and two native mutants991/1 each.
All157 identities/1570 hashes/90 unchanged independent proof hashes across two
pairs reconcile;3 genuine records are retained under
`evidence\2026-11-16-crc-generator-algebra-*`. Function-only linearity and shift
composition each independently reject the corresponding corruption0/1.
Three native CRC combine regressions and formats pass; no full855-control or
full177-test native replay. A broad base-XOR probe stopped in constant evaluation
without a summary and was not counted; qualified faults separately cover zero
seed and high-count shifting. Actual cached powers, binary generator and public
concatenation/backend joins remain open.

The subsequent actual-cache/generator tranche qualifies4110 at1025/0 with153
production bindings. Actual `X2N_TABLE` squares/wrap establish the32-index period;
the real binary loop proves residual-exponent conservation, termination and a
64-iteration/index budget. Actual `crc32_combine_gen` covers every `u64` length.
Actual Rust `crc32_combine` exports independent checksum concatenation with
arbitrary first seed and second seed zero. Native algorithm order is retained.
Canonical CRC scope104/0 and fourteen focused controls pass; full e0d5 controls
pass3 equivalent1025/0,8 rejections1024/1, wrong second-seed1023/2,
high-shift1022/3 and paired OR-for-XOR1016/9. All158 identities/2212 hashes/
92 unchanged independent proof hashes across two pairs reconcile;3 genuine
records are retained under `evidence\2026-11-16-crc-cache-*`.
Independent actual-table0/1 and wrong-concatenation-seed2/1 rejections pass.
Three native CRC combine regressions, qualified lint and formats pass;
no full866-control or full177-test native replay. Word/braid, ISA/dispatch
and C-ABI conversion/ownership remain outside this result.

## Qualified actual payload modes and length extras

The literal path uses shared read/drop/metadata composition, and both distance
sites use the checked metadata helper. Both LenExt sites now use checked
field reading and length/back/was updates. Canonical25/0 and native166/public
header4/sync3/mark2 pass; exact suspension frames and EOB priority are included. Initial889/0
acceptance was followed by an equivalent-control proof failure; checked
bitwise commutativity repairs it without changing models or controls.
Fresh7fe7891/0 and nineae71 controls pass, but the live-source audit rejects
the later caller-accounting change. Detailed findings are retained locally
and excluded from this checkpoint.
Fresh233f passes903/0 with130 bindings. All seventeen5d88 controls pass:
6 equivalent903/0 and11 semantic902/1. All121 live/acceptance/frozen/baseline
identities,2057 case hashes and136 unchanged proof hashes in four pairs reconcile.
Three genuine records are retained under `evidence\2026-11-16-payload-state-extra-*`.
No full723-control replay is claimed. Complete distance read/state composition,
invalid-hole rejection and general State/history/ownership remain open.

## Qualified actual bit consumption

The three slow decoder sites now use `payload_decode::read_and_consume`.
Canonical focus2/0 proves exact read/drop/cache/stream behavior and connects
non-hole leaves to the canonical source prefix, full code length and remaining
stream. Native162/public4+3 and qualified lint/formats pass. Freshb70c passes878/0
with125 bindings; eight51cd controls pass3 equivalent878/0 and5 semantic877/1.
All114 identities/912 hashes/64 unchanged proof hashes in two pairs reconcile;
3 genuine records are retained under `evidence\2026-11-16-payload-decode-*`.
No full706 replay is claimed. Subsequent state interpretation is integrated
as recorded above. Invalid-hole rejection and general State/ownership remain open.

## Qualified combined payload symbol reader

The three real slow call sites use shared `payload_symbol::read_symbol`.
It composes actual root/child readers with exact first-ready loading and
suspension, no bit dropping, canonical selected leaf, returned root-bit
contribution, total width<=15 and at most two total input octets.
Actual fixed/dynamic producers establish the combined readiness contract,
including empty-distance fallback. Native drop/back/error handling is preserved.

Fresh9acb passes876/0 with124 bindings. Nine0aa5 controls pass3 equivalent876/0
and6 intended875/1;111 identities/999 case hashes and62 unchanged independent
proof hashes in two pairs reconcile. Three genuine records are retained under
`evidence\2026-11-16-payload-symbol-*`. Native161/public4+3 and qualified
lint/formats pass. A statement-local manual-map allowance keeps exact variant
results visible without introducing a closure contract or different executables.
Actual bit consumption, native interpretation, history and State/ownership
induction remain open. No full698-control replay is claimed.

## Qualified actual child-table reader

The three real slow child loops use shared `payload_child::read_child`, preserving
branch predicates, no-drop suspension and native drop/back/error routing.
Proofs establish first-ready loading, stable counted root prefix, exact input
exhaustion, cache/stream conservation and canonical leaf selection. The actual
root reader exports child readiness; a separate counted-child theorem checks
one-octet completion independently of the executable loop.

Fresh0b5a passes866/0 with123 bindings. All ten c241 controls pass:3 equivalent866/0,
4 intended865/1 and3 intended864/2;108 source identities/1080 case hashes reconcile.
Three genuine records are retained hash-identically under
`evidence\2026-11-16-payload-child-*`. Native160/public4+3 and qualified lint/formats
pass. The earlier7e3e resource-only mutation failure remains unqualified.
A checked structural-link lemma isolates its counterexample from the entire
table/refill context, without changing models, mutations or budgets.
Combined symbol consumption, complete payload/history and State/ownership
induction remain open. No full689-control replay is claimed.

## Qualified actual payload root reader

The actual slow literal/distance root loops call shared `payload_root::read_root`.
It proves first-ready octet loading, exact exhaustion, no bit consumption,
cache/stream conservation and at most two added octets. Actual fixed getters
and dynamic installation establish root-cell bounds. A separate short-root
theorem rejects weakened minimality independently of the executable loop.
Child lookups, complete payload/history transitions and physical State/reader
ownership are not covered by this milestone.

Fresh1b6c passes860/0 with122 production bindings. Eight selected controls at1e92
pass:2 equivalent860/0,3 intended859/1 and3 intended858/2. All105 source identities
and840 final case-input hashes reconcile;3 genuine JSON records are retained
hash-identically under `evidence\2026-11-16-payload-root-*`.
Native158/public4+3, final focused2 payload tests and qualified lint/formats pass.
No full681-control replay is claimed.

## Qualified per-call wire-to-table export

The actual phase reader, native metadata routing and table installer now carry
the independent count/alphabet/length bitstream relations through to both
constructor results. `header_transition_specs` maps each phase and native mode;
the installation's intermediate workspace is tied to actual parser output.
The array/slice bridge uses checked extensional identities, not runtime clones
or a strengthened domain. Cross-call public streaming and physical ownership
remain open; the existing zlib count compatibility profile remains explicit.

Final three-module focus18/0 and fresha4da854/0 with121 bindings pass.
All eight selected controlscadc pass:2 equivalent854/0 and6 intended853/1.
The source audit reconciles102 identities/816 case hashes, and3 genuine records
are retained SHA256-identically under `evidence\2026-11-16-header-wire-*`.
The earlierb650 attempt failed closed on an incorrect diagnostic-file
registration despite the intended semantic rejection; registrations now name
the production callers, without relaxing the guard. Native23/public4+3,
qualified Clippy, formats and preflight673/742 anchors/45 pairs/102 inputs pass.
No full673 or full native replay is claimed.

## Qualified header-to-table installation

The actual State/BitReader path calls safe shared
`header_tables::read_header_and_tables`, composing header completion with
`install_header_tables`. Completed phase facts establish both constructor-entry
preconditions, without assuming accepted trees. The checked result preserves
literal-first errors and exact partial metadata, links both constructors through
their intermediate workspace, and establishes Len_/Len/Dist plus the used-cell
sum on success. Empty-distance fallback and Trees-flush behavior are preserved.

Both implementation function focuses pass1/0; fresh-target module focus passes
6/0. Fresh acceptance4ea4 passes854/0 with121 production bindings. All eight
selected controlsdcdbea pass:2 equivalent854/0 and6 intended853/1 rejections;
101 source identities/808 case hashes reconcile. Three genuine records are
retained SHA256-identically under `evidence\2026-11-16-header-install-*`.
Preflight665 controls/734 anchors/45 pairs/101 inputs, targeted native23/public4+3,
qualified Clippy and both formats pass. No full control/native-suite replay
is claimed. Six defects remain fixed.

This theorem is relative to parsed lengths and the initial header invariant.
Complete native wire-input-to-tree refinement, general saved-mode dispatch,
whole reset/copy, pointer ownership and payload/history transitions remain open.

## Qualified header persistence/reset

The actual saved-mode store on header NeedInput is now inside shared
`header_state::read_header_state`: suspension establishes the invariant over
saved `self.mode`, and other returns preserve the prior saved mode. Actual
`reset_keep` calls checked `reset_header_state`, producing Head/Fixed/zero
metadata without clearing unrelated count/table scratch. General dispatch exits,
whole-reset/copy composition and physical pointer ownership remain open.

Function focus1/0 and a fresh-target whole-module focus9/0 pass. A wider focus
request initially reused cached narrower output; no new module claim is based
on that cache hit. When changing focus scope, require a matching verification
summary; an explicit separate `--target-dir` resolves this observed cache case.
When reusing an explicitly owned target for multiple focused source variants,
the pinned command places application artifacts under its `verus-partial`
subdirectory. Cleaning only `zlib-rs-verification` with Cargo against that
subdirectory also forces fresh application checks while preserving dependencies.
Never count a cached command lacking the requested verification summary.
Targeted native22/public4+3 tests, qualified lint and both formats pass.
Preflight657 controls/726 anchors/45 pairs/99 inputs passes. Fresh70ee is848/0
with117 production bindings; all eight affected controls5dd4 pass:
2 equivalent848/0 and6 intended847/1 postcondition rejections. The source audit
reconciles99 identities/792 case hashes;3 genuine records are retained
SHA256-identically under `evidence\2026-11-16-header-persistence-*`.
No full657/native-suite replay is claimed. Six defects remain fixed.

## Qualified native header metadata

Production State/BitReader now call `header_state::read_header_state`, composing
phase reconstruction, the same-source phase reader and real native count/table/
local-Mode updates. Exact error strings and selector/root/used preservation are
checked, with constructor-ready EOB/count premises and reader/storage frames.
The original Mode/Codes/Table types are shared with Verus, with unchanged variants,
layout attributes and defaults; `inflate::Mode` remains publicly re-exported.
Persisted dispatch exits, reset/copy and raw-pointer ownership remain open.

Function focus1/0 and final two-module focus11/0 pass. Native21 targeted header
tests, public dynamic-header4/sync3, qualified lint and both formats pass.
Preflight650/719 anchors/45 pairs/99 inputs passes. Fresh acceptance46ab is
847/0 with116 production bindings; all ten affected controls5124 pass:
3 equivalent847/0 and7 intended846/1 postcondition rejections. The source audit
reconciles99 identities/990 case hashes; all3 genuine records are retained
SHA256-identically under `evidence\2026-11-16-header-state-*`.
No full650 or full native replay is claimed. Findings remain six, all fixed.

## Qualified actual header-phase dispatch

The production State header branch now uses shared
`huffman::header_phase::read_header_phase` through one BitReader adapter.
The checked transition carries count/wire-prefix/decoded-prefix phases,
root/used/cell bounds and the stable alphabet witness across suspension;
it also preserves saved resumption metadata, error storage frames and reader
cache/conservation guarantees. Native Mode/selector mapping, reset/copy and
physical reader ownership remain open.

Function focus passes1/0; final dynamic-start/header-phase module focus passes4/0.
Two new split/retry/error-frame tests, the four public dynamic-header tests,
three sync tests, qualified lint and both formatting roots pass.
Inventory642/711 anchors/45 pairs/98 inputs preflights. Fresh acceptance3a68
passes839/0 with112 production bindings. All twelve affected controlse5ed pass:
4 equivalent839/0,7 incorrect838/1 and1 incorrect837/2, with intended semantic
diagnostics. The exact-source audit reconciles98 identities and1176 case-input
hashes; all three genuine records are retained SHA256-identically under
`evidence\2026-11-16-header-phase-*`. No full control or native-suite replay is
claimed for this continuation. Findings remain six, all fixed.

## Qualified count-aware actual CodeLens resumption

State now passes its separate literal/distance counts through BitReader to
same-source `huffman::dynamic_resume::resume_dynamic_header`. It derives the
combined<=316 bound, exact completion/EOB/constructor-entry premises, storage
frames, reader conservation/cache guarantees and independent header result for
every compatible stable alphabet under explicit phase premises. It does not
assume an accepted tree or a successful result. Native State establishment of
these premises and pointer ownership remain open.

Focus1/0 and fresh unrestrictedfcb1836/0 pass;111 production bindings.
All six new controls ataeb1 qualify:2 equivalent836/0 and4 incorrect835/1.
All97 live/acceptance/frozen/baseline identities and582 case-input hashes
reconcile; no paired case. Three genuine records are retained hash-identically as
`evidence\2026-11-16-counted-resumption-{acceptance,focused-controls,focused-sources}.json`.
Inventory634 controls/
703 literal anchors/45 pairs/97 inputs preflights. Native150, FFI21/1 ignored,
qualified Clippy and both formatting roots pass. The previous835/628 milestone
below applies only to its ownbf63 source; no new full replay is claimed.

## Completed settled-kernel full qualification

The complete628-control milestone replay stopped at
`target\controls-reader-kernel-milestone-3b06c3d91f2a444e9f312618390ed950`.
Its exact-once guard caught two old fill-cache anchors also matching the new
priming contract. Anchors are now uniquely scoped to the fill-clause indentation,
preserving mutations and guard. All697 anchors preflight. New fresh7440835/0
passes; both affected controls pass at207f:1 equivalent835/0,1 incorrect832/3.
96 identities/192 case hashes reconcile; genuine records are retained
hash-identically as
`evidence\2026-11-15-reader-fill-anchor-{acceptance,focused-controls,focused-sources}.json`.
Full restartd405 checked all96 live hashes against7440, but failed on a
resource-contaminated834/1 suffix-control rejection. It and failed3b06 remain
preserved/unqualified. A checked local suffix assertion block cleanly rejects
the unchanged control834/1 in pilot742f without changing budgets or guards.
Fresh post-sync-repairbf63 passes835/0; all eighteen affected controls6a8f pass:
6 equivalent835/0,10 incorrect834/1,2 incorrect833/2.96 identities/1728 case
hashes and56 unchanged independent proof hashes in2 paired controls reconcile.
Three genuine records are retained hash-identically as
`evidence\2026-11-15-sync-null-suffix-isolation-{acceptance,focused-controls,focused-sources}.json`.
All697 anchors/96 live hashes preflight; full628 restartd23e passes against
the exactbf63 source at
`target\controls-reader-kernel-milestone-sync-fixed-d23e8f7e20904c50bb4fd8ddae8dc97c`.
All153 equivalent controls verify835/0;475 incorrect controls fail intended
semantic obligations without resource/compiler/timeout contamination.
All96 live/acceptance/frozen/baseline identities,60288 final case-input hashes
and1260 unchanged independent proof hashes in45 paired controls reconcile.
Full results and source records are retained hash-identically as
`evidence\2026-11-15-reader-kernel-milestone-full-{controls,sources}.json`;
the genuine acceptance is the retained sync-null-suffix-isolation acceptance above.
Latest completed full inventory is now835/628 atbf63, not820/594 at5d1e. Native State/pointer
and whole-library proofs remain open. Inner-loop development still uses focus
and affected controls, not a full replay per edit.

Native boundary validation passes149 native tests, FFI21/1 ignored, release3,
qualified lint and formatting. Detailed findings and standalone reproduction
artifacts are retained locally and excluded from this checkpoint.
Native pointer callers are not covered by the accepted kernel theorem.

## Qualified stable constructed alphabet exports

Actual alphabet/dynamic-header producers export a nineteen-length decoding-table
witness from the real pre-overwrite snapshot on every `Lengths` result.
No original precondition, runtime statement, model or budget changes.
Two unqualified control pilots (integer type mismatch, then failed equivalent
normalization) remain preserved. Checked root-cast identities resolve four
witness pilots:2 equivalent835/0,1 incorrect834/1,1 incorrect833/2.
Fresh def6835/0 passes, but its twelve-control run hit a resource limit on the
false alphabet-resume prefix and remains unqualified. Separating the unchanged
witness guarantee from phase-state postconditions restores clean834/1 in the
prefix pilot, without changing budgets or rejection guards. New fresh ae4f835/0
has110 production bindings; all twelve controls pass ate3db:
6 equivalent835/0,4 incorrect834/1 and2 incorrect833/2.96 identities/1152
case-input hashes reconcile, no paired case. Genuine records are retained
hash-identically as
`evidence\2026-11-15-stable-alphabet-{acceptance,focused-controls,focused-sources}.json`.
Native149/lint/formats pass. Inventory628/697
anchors/45 pairs/96 inputs is not fully replayed; native State/pointer joins remain open.

## Qualified completed-header constructor entries

Actual State calls use verified completed-header adapters deriving both source
slices and constructor value bounds from valid counts/combined decoded prefix.
Nonzero EOB is an explicit completion premise, not a tree-acceptance assumption.
Native construction/error/metadata order is unchanged; full State/pointer
establishment remains open. Focus2/0 is partial; fresh fd93835/0 has110 production
bindings. All six controls pass at8326:2 equivalent835/0,4 incorrect834/1.
96 identities/576 final case-input hashes reconcile; no paired case.
Three genuine records are retained hash-identically as
`evidence\2026-11-15-completed-header-entry-{acceptance,focused-controls,focused-sources}.json`.
Inventory624/693 anchors/45 pairs/96 inputs is not fully replayed. Native149, FFI20/1
ignored, qualified lint and formatting pass.

## Qualified actual reset continuation

Actual native reset callers use `buffer::reset_bits`, preserving both zero
assignments. Its verified body establishes an empty clean register for every
incoming word/count, compatible with arbitrary replacement input. Focus2/0
is partial; fresh f0fa833/0 has108 production bindings. All three controls pass
at5610:1 equivalent833/0 and2 incorrect832/1.96 identities/288 case-input hashes
reconcile; no paired case. Genuine records are retained hash-identically as
`evidence\2026-11-15-reader-reset-{acceptance,focused-controls,focused-sources}.json`.
Inventory618/687 anchors/45 pairs/96 inputs is not fully replayed.
Native148/lint/formats pass. Native State/pointer
induction remains open.

## Qualified actual priming continuation

The actual `BitReader::prime` arithmetic is now in verified `buffer::prime_bits`,
with the original mask/add/count statements and internal width domain preserved.
A clean-cache-bound induction proves its nonoverflow premise; the kernel proves
exact low-first append and clean-cache preservation. Internal clean-register/
count premises remain explicit: full native State/caller ownership is not proved.
Focused32/0 is partial; fresh unrestricted a40b passes831/0 with107 production
bindings. All six controls pass atd5ce:2 equivalent831/0,3 incorrect830/1,
1 incorrect829/2.96 identities/576 case-input hashes reconcile, no paired case.
Three genuine records are retained hash-identically as
`evidence\2026-11-15-reader-prime-{acceptance,focused-controls,focused-sources}.json`.
Inventory615/684 anchors/45 pairs/96 inputs is not fully replayed. Native148, FFI20/1
ignored, the release priming regression, qualified lint and both formatters pass.

## Qualified count/alphabet/header cache continuation

Five actual producers now conditionally preserve initially clean cache through
all partial/error/completion exits: `read_counts`, `read_lengths`,
`read_code_length_table`, `read_alphabet_header` and `read_dynamic_header`.
Preconditions, executable statements, models and budgets are unchanged.
Focused74/0 in14.89 seconds is partial; first fresh717e is821/0.
The initial14 controls stopped on a resource-contaminated false table export
and are not qualified. A local checked cache implication fixes the standalone
pilot to820/1; four wrapper pilots pass. Second fresh9ff7 passes821/0 but
its14 controls hit a resource-contaminated false resume-prefix rejection.
Localized prefix unfolding and a checked caller implication yield four clean
resume pilots:2 equivalent821/0 and2 incorrect820/1. New fresh fa74 is821/0;
all16 affected controls pass at00fb:7 equivalent821/0,6 incorrect820/1,
2 incorrect819/2 and1 incorrect818/3.96 identities/1536 final case-input
hashes reconcile, with no paired case. Three genuine records are retained
hash-identically as `evidence\2026-11-15-header-prefix-cache-{acceptance,focused-controls,focused-sources}.json`.
Failed runs are preserved.
Native147/lint/formats pass. Inventory is609/678 anchors/45 pairs/96 inputs;
no full609 replay is started. Actual State/pointer ownership remains open.

## Preceding primed fast-entry continuation

The checked `unused_byte_rewind_budget` proves
whole residual bytes cannot exceed bytes advanced under the exact bit-accounting
relation and a sub-byte initial count. It does not establish native pointer
provenance or the complete fast-loop accounting witness.

Focused development is1/0 in10.55 seconds, explicitly partial. Native147,
FFI20/1 ignored, the targeted release regression, qualified lint and both
formatters pass. Fresh unrestricted090c passes821/0 with106 production/
295 proof bindings. All nine affected controls pass at00c7:4 equivalent821/0,
3 incorrect820/1,1 incorrect819/2,1 incorrect818/3.96 source identities/
864 final case hashes reconcile, with no paired case; three genuine records
are retained hash-identically. Inventory is599/668 anchors/45 pairs/96 inputs.
No full599 replay
is started. Latest complete whole-inventory evidence remains820/594 at its
own frozen5d1e, not the changed source.

## Preceding bounded-fill cache extension

Actual `buffer::fill_from_slice` now conditionally preserves an initially clean
counted buffer on success and exhaustion, with unchanged preconditions and
executable body. Function-focused development passes2/0; fresh unrestricted
dde3820/0 checks96 inputs and106 production/294 proof bindings.
Native146/lint/both formatters pass. All twelve affected controls pass ate5a6:
4 equivalent820/0,7 incorrect819/1,1 incorrect818/2.96 source identities/
1152 final case hashes reconcile, with no paired case selected.
Three genuine records are retained hash-identically; preflight is596/665
anchors/45 pairs/96 inputs.

Use the cached, partial development loop rather than a full mutation replay:

```powershell
cargo +1.99.1 verus focus --manifest-path .\verus\Cargo.toml --offline --locked -- --verify-only-module buffer --verify-function fill_from_slice
```

The installed verifier requires `--verify-only-module` with `--verify-function`.
Partial/cached results are not fresh unrestricted acceptance and must not be
reported as such. Run selected affected controls while iterating; reserve full
replay for settled milestones/final qualification. No full596 is running.

## Completed canonical header-cache milestone

The preceding constructor/kernel snapshot completes814/586 at756d/e13c:
135 equivalent controls and451 intended rejections, with95 source identities,
55670 case-input hashes and1215 unchanged proof hashes in45 pairs audited.
Three genuine full records are retained hash-identically; this is the latest
completed whole-inventory qualification, not a whole-library theorem.

Six cache lemmas and conditional actual header-loop exports are now integrated
in canonical code, preserving newer link matcher corrections. Fresh5d1e820/0
checks96 inputs and106 production/294 proof bindings. Native146/FFI19 passed+
1 ignored, qualified lint and both formatting roots pass. Preflight is594/663
anchors/45 pairs/96 inputs. All36 focused controls pass atf62e:
10 equivalent820/0,21 incorrect819/1,2 incorrect817/3,2 incorrect813/7,
1 incorrect812/8. Their96 identities/3456 case hashes/112 unchanged proof hashes
in four pairs reconcile; three genuine records are retained hash-identically.
95 non-control-harness inputs match isolated719e, preserving newer link
matchers as the sole harness delta. Full594 ata8d1 completes139 equivalents
and455 intended rejections, with96 identities/57024 case hashes/1260 unchanged
proof hashes in45 pairs audited and three genuine full records retained
hash-identically. **820/594 at5d1e is the latest completed whole-inventory
qualification**, not assurance for the subsequent bounded-fill extension or
a whole-library/State/pointer theorem.

## Preceding qualified repeat-parser snapshot

Fresh unrestricted814/0 at
`target\acceptance-8a9279244a4840d299472ae0a9d9e673` checks95 inputs and
106 production/288 proof bindings. Full586 at2ebd stopped on the paired
equivalent repeat-width edit's resource-only813/1 in `read_repeat_extra`;
no qualified aggregate or45-pair audit exists. Function-local prover isolation
uses the existing pattern, with runtime, models, domains, original mutations
and solver budgets unchanged. The original paired pilot passes atad1e:
equivalent814/0 and incorrect807/7. All95 identities/190 final hashes and54
unchanged proof hashes in two paired cases reconcile; retained records are
hash-identical. All17 focused controls pass atc0f8:4 equivalent814/0,
12 incorrect813/1 and1 incorrect807/7. All95 live/acceptance/frozen/baseline
identities,1615 final hashes and54 unchanged proof hashes in two pairs
reconcile; retained records are hash-identical. Full58604fb stops after538
transcripts at `wrong-subtable-link-width`: genuine813/1 rejects the unchanged
bad width at a checked producer assertion, but its matcher still expects a
postcondition error. Genuine root-bits/prefix pilots also reject at the same
assertion with813/1. Only these three matchers change; guards, mutations and
all Rust sources remain unchanged. Fresh756d814/0 checks95 inputs and
106 production/288 proof bindings; all28 focused controls pass at7ad9:
6 equivalent814/0,19 incorrect813/1,2 incorrect807/7,1 incorrect806/8.
Their95 identities/2660 case hashes/108 unchanged proof hashes in four pairs
reconcile; three genuine records are retained hash-identically, and all94
non-harness inputs match native-checked8a92. Full586 has restarted ate13c.
No new whole-inventory aggregate exists.
This preceding snapshot now completes814/586 as recorded above.

The separate, unpromoted actual-header cache extension qualifies820/0 at719e
and all ten focused controls atc7e2:5 equivalent820/0,2 incorrect819/1,
2 incorrect817/3 and1 incorrect813/7. All96 source identities/960 final case
hashes/56 unchanged proof hashes in two pairs reconcile; live/accepted/archive
inputs match. Genuine records and harness copies are retained hash-identically.
This proves conditional cache exports on actual header-loop exits without
strengthening preconditions; it is not a State/pointer proof or canonical820.

## Preceding candidate checked active-key producer cutpoint

Fresh unrestricted814/0 at
`target\acceptance-216b7ff2142f481d99e29d0facd25214` checks95 inputs and
106 production/288 proof bindings. Full585 at6ad0 stopped on a resource-
contaminated active-key rejection. A checked ghost equality after the actual
assignment isolates that obligation. The unchanged bad mutation now gives
clean813/1 at the assertion; only its diagnostic matcher was updated from
the genuine41dd log. Compile/resource guards, runtime, models, domains and
budgets are unchanged. Preflight is586 controls/655 anchors/45 pairs/95 inputs
with a new equivalent active-key control. All17 focused controls pass at7795:
6 equivalent814/0,7 incorrect813/1,1 incorrect812/2,1 incorrect811/3 and
2 incorrect809/5. Their95 identities/1615 hashes/54 unchanged proof hashes in
two paired cases reconcile; retained records are hash-identical. All34
production inputs match the native-checked source.
Native146, qualified Clippy and both formatting roots pass.
Full586 at `controls-2ebd67d84245411ba688ba93ad64a32e` stopped on the paired
equivalent repeat-width edit:813/1 is resource-only in `read_repeat_extra`.
No qualified aggregate or45-pair audit exists. Function-local prover isolation
is being qualified without runtime, model, domain, mutation or budget changes.
Whole-inventory qualification remains637/434.

## Preceding candidate inductive sharp-histogram witnesses

Fresh unrestricted814/0 at
`target\acceptance-44b5435572f84ff6a4fca55867d2ba3c` checks95 inputs and
106 production/288 proof bindings. Full585 at8fbf stopped on a computed
histogram path simplifying to false alongside the intended frontier
postcondition failure; no application summary or qualified aggregate exists.
The unchanged sharp witnesses now use explicit nonnegative frontier
certificates and ordinary checked slot induction, followed by the existing
complete-path theorem. Independent1332/592 expectations, model, mutations,
runtime, domains and budgets are unchanged. All seven original focused
controls pass atd451:2 equivalent814/0,2 incorrect813/1,1 incorrect812/2
and2 incorrect809/5. Their95 identities/665 hashes reconcile; retained
records are hash-identical. All34 production inputs match native146/quality-
checked811/0. Preflight remains585 controls/654 anchors/45 pairs/95 inputs.
Full585 at `controls-6ad0ee52fd504f7f89864cc707f416a7` stopped on an active-key
invariant failure plus loop resource exhaustion at813/1; no qualified aggregate
or full audit exists. A local checked active-key cutpoint is being qualified.
Full qualification remains637/434.

## Preceding candidate zero-frontier closing proof

Fresh unrestricted812/0 at
`target\acceptance-81fc99cf8e0242e2bec2f4ca1300d39d` checks95 inputs and
106 production/286 proof bindings. Full585 atc7c2 stopped on equivalent
closing-rounding's809/2 independent-certificate/empty-forest failures, with
no aggregate. A universal explicit zero-frontier/quotient lemma repairs those
proofs without changing the rewrite, contracts, domains, runtime or budgets.
The079d pilot passes equivalent812/0 and incorrect809/3, with95 identities/
190 hashes audited and byte-identical retained records. All27 bound production
inputs remain identical to native146/quality-checked811/0.
Full585 stopped at `controls-8fbff9f8460741fe8d8157c46a713a5f` as described
above; no full aggregate or45-pair audit was completed.

## Preceding candidate suspended-alphabet producer

Fresh unrestricted811/0 at
`target\acceptance-ce1eac113eb541199b7a533447550134` checks95 inputs and
106 production/285 proof bindings. Actual alphabet/dynamic producers also
export the NeedAlphabet wire prefix and untouched table/workspace.
The existing prefix predicate is selectively opaque; a suspension-model
cutpoint and explicit unfolding/derived19-cell loop extents preserve all
proofs without changing predicate semantics, runtime bodies, contracts/
domains or solver budgets. Native146 and quality gates pass.
All585 controls/654 anchors/45 pairs/95 inputs preflight. Four unchanged
wire-prefix controls pass atbb32:2 equivalent811/0,1 incorrect810/1 and
1 incorrect809/2;95 identities/380 final hashes audited and retained records
byte-identical. Its585-case whole-inventory replay at
`controls-c7c20c73a71a4fbc82e8a623a14147d7` stopped as described above.
Two preceding runs had
resource-contaminated rejections and no qualified aggregate; unsupported
hide probes were removed. Actual State/reader joins are still open.

## Preceding candidate header-producer resumption exports

Fresh unrestricted810/0 at
`target\acceptance-d6539db23ffd4196a05be5afb1280778` checks95 inputs and
106 production/284 proof bindings. Actual alphabet/dynamic header contracts
now expose constructed root capacity/cell widths, decoded-prefix bounds and
exact Complete/MissingEob outcomes. Bodies, preconditions and solver budgets
are unchanged; the check count remains810 because existing contracts are
stronger. Native146, qualified Clippy and both formatting roots pass.
All581 controls/650 anchors/45 pairs/95 inputs preflight; all14 focused export/
count/EOB/model controls pass at949a:5 equivalent/9 incorrect,95 identities/
1330 hashes/54 unchanged proof hashes in2 pairs audited. Retained records
are byte-identical and qualifyd653, not later source edits.
Actual State resumption and raw-pointer reader wrapper joins remain open.

## Preceding candidate actual fixed-array dynamic-table callers

Fresh unrestricted810/0 at
`target\acceptance-b42a1ebddb5a4aa287ed1c95546917a2` checks95 inputs and
106 production/284 proof bindings. The actual decoder now calls verified
literal/distance adapters with fixed1332/592 arrays and288-cell workspace.
They retain requested10/9 roots and establish exact result/storage frames,
no capacity refusal and accepted-input success. The underlying constructor
retains conservative/root-only backing and generic288/32 domains.

All146 native tests,19 FFI tests (1 ignored), qualified Clippy and both
formatting roots pass. All577 controls/646 anchors/45 pairs/95 inputs preflight.
All29 caller/tight-buffer/critical-regression controls pass atab4a:
9 equivalent/20 intended rejections. All95 identities/2755 final hashes/
81 unchanged proof hashes in3 pairs reconcile; retained records are
byte-identical. That qualification coversb42a, not later header-contract edits.
Preceding807/0 analytic eighteen pass at4d2d:4 equivalent/14 incorrect,
94 identities/1692 final hashes/54 unchanged proof hashes in2 pairs audited.
The802/0 group eighteen similarly pass at1bdae on their own source.

The stopped ce1f ledger run had both the intended assertion and resource
exhaustion. An equality cutpoint repairs the unchanged mutation with no
contract or budget weakening. Fresh808/0 at26eb and its3202 pilot pass:
two incorrect807/1 and one incorrect801/7,94 identities/282 final hashes/
27 unchanged proof hashes in1 pair audited. Retained records are byte-identical.
The older full458 run stopped on an inspected wrong-link assertion matcher;
no stopped aggregate is qualified. Whole-inventory qualification remains
637/434 atc4be/c9d7, not the current581-case inventory.

Actual fixed-array dimensions/roots are no longer session-only adapters.
Decoder-state length/cardinality premises across resumptions and the complete
decoder/public theorem remain open. No new runtime bug was found.

## Preceding candidate analytic capacity bounds

Fresh unrestricted802/0 at
`target\acceptance-d016b0a45ef54811a417f705b129fec1` checks94 inputs and
104 production/279 proof bindings. Canonical `capacity_bound` proves a
universal analytic tail certificate, minimum short-prefix populations3/6,
even child-cost bounds308/80 and root-plus-child bounds1332/592 for286/30
leaf budgets at requested roots10/9. Independent complete histogram paths
attain the forest bounds. Root clamping/root-only and permitted incomplete
one-bit cases connect those bounds to the typed-result no-capacity-error model.
A pre-allocation ownership theorem bounds candidates without assuming they fit.

The generic288/32 domain, executable bodies and existing budgets are unchanged.
The actual loop still requires conservative linked-tree backing. Applying the
new storage theorem there and discharging actual supplied-slice caller premises
remain open; tight-buffer memory safety and the complete decoder are not proved.
All556 controls/625 anchors/45 pairs/94 inputs preflight; both formatting roots
pass. Eighteen group controls replay on this exact source. Analytic run3a8d
stopped on a matcher mismatch: the wrong-slack control genuinely rejects797/5
with `requires not satisfied`. The inspected matcher-only correction waits
for the concurrent source freeze. The later c1c6 run stopped on omitted
terminal coverage's genuine800/2 assertion diagnostics. A diagnostic-only probe
collects the twelve remaining controls without qualifying mismatches or
producing `results.json`. No stopped aggregate is claimed as qualification.
The previous group run00416 stopped because its purported weak-order negative
control genuinely verifies773/0: selected first groups exclude duplicate keys.
The case is reclassified as equivalent and a bad closed upper endpoint is added.
No stopped aggregate or additional runtime bug is claimed.

## Preceding candidate first-source to forest bound

Fresh unrestricted773/0 at
`target\acceptance-74a5922c672e435d9b9c278fb6ef5c7f` checks92 inputs and
104 production/259 proof bindings. Canonical `group_closing` partitions source
charges by chosen depth and injects distinct root keys into closing windows,
bounding every processed histogram prefix by forest cost. A supplied certificate
budget reaches the actual typed no-capacity-error result for complete trees;
a nonvacuous two-page witness has cost4. Large1332/592 certificates and actual
tight-buffer caller sufficiency remain unproved.
All537 controls/603 anchors/43 pairs/92 inputs preflight; both formatting roots
pass. Its seventeen-control runs stopped; corrected eighteen-control
qualification now uses the newer802/0 source above.

## Preceding candidate closing costs and attained widths

Fresh unrestricted744/0 at
`target\acceptance-e34ce8de2d6341d38cb82ec7c5d376f9` checks90 inputs and
104 production/245 proof bindings. Canonical closing charges count root
boundaries crossed by each depth's bucket. First long groups start on root
boundaries, and their chosen widths are attained by same-root leaves.
The sparse Bellman forest-bound framework, nonvacuous tiny certificate and
exact308/80 witness costs are integrated. The first-source/depth-closure
reindexing, large certificates and1332/592 caller sufficiency remain unproved.
All520 controls/584 anchors/41 pairs/90 inputs preflight; both formatting roots
pass. All15 closing/Bellman controls pass atcafa:6 equivalent744/0,
2 incorrect743/1,5 incorrect742/2 and2 incorrect741/3. All90 own identities,
1350 final hashes and50 unchanged proof hashes in2 pairs reconcile; retained
genuine records are byte-identical.
Earlier equivalent-weight witness failures stoppedf7f8/6b1a/5aab. Deriving
the same witness costs through quotient intervals repairs the unchanged pilot:
af7a passes744/0 with90 own identities/90 final hashes audited and genuine
records byte-identical. No stopped aggregate is claimed.
Separate773/0 development bounds every first-source histogram prefix by forest
cost through injective per-depth counting, with a nonvacuous cost4 witness.
It connects a supplied certificate budget to the actual typed no-capacity-error
result for complete trees. Those joins are now integrated into the newer773/0
candidate, with focused qualification running; large numerical
certificates and caller sufficiency remain open. Runtime bodies/domains/budgets
are unchanged.

## Preceding candidate histogram-only cost

Fresh unrestricted713/0 at
`target\acceptance-aef19eb498444085bfd73ddd6885c316` checks88 inputs and
104 production/230 proof bindings. The histogram-only cost joins canonical
source lengths, root groups and charges to the source-prefix sum, with adjacent
group detection and independent stopping-width existence. Complete-tree frontier/
path coverage and the minimum-depth leaf budget establish finite search premises
and non-raising root clamp; root-only child cost is zero. Inverse path soundness
and remaining-leaf capacity are now canonical too.

The typed-result no-refusal bridge requires a histogram cost budget; the
numerical1332/592 bounds and tight-buffer caller joins remain unproved.
All505 controls/567 anchors/39 pairs/88 inputs preflight; both formatting roots
pass. All21 histogram controls pass at
`target\controls-5e033820738d417693d3a4b16da5f70c`:8 equivalent713/0,
4 incorrect712/1,7 incorrect711/2 and2 incorrect710/3.
All88 own identities,1848 final hashes and48 unchanged independent proof hashes
in2 pairs reconcile; genuine records are retained byte-identically.
This does not qualify the full505-control inventory. A misclassified chained-bound
rewrite is retained as a negative control; the equivalent rewrite now preserves
the lower bound. A later exact first-group matcher was corrected after genuine
707/2 assertion diagnostics and fresh acceptance. No stopped aggregate was
fabricated. The709/0 run at5ea0 stopped on a preprocessing `compute` failure
without a proof summary. The713/0 SMT-derived fixture keeps the same contract
and unchanged mutation. Its weak-terminal pilot rejects711/2 at4afa, with88
own identities/88 case-input hashes audited. Existing runtime bodies/domains/
budgets are unchanged.
Earlier719/0 development added the Bellman framework and witnesses now integrated
and extended by the744/0 candidate above; the large bounds remain open.
A session-only DP/native
witness probe reproduces1332/592, but does not formally prove those maxima.

## Preceding candidate canonical source-prefix cost

Fresh unrestricted686/0 at
`target\acceptance-8f65eb48fa334b0f83ef57d7760b340f` checks86 inputs and
104 production/206 proof bindings. `constructor_cost` equates physical page
cells to the canonical source-prefix cost by induction over a cost-only
certificate. The actual typed-refusal bridge includes the rejected candidate
and derives the strict installed-opening frontier from its fresh empty key.
An independent two-page witness checks child cost4 and attempted extents6/8.
This does not establish numerical1332/592 bounds or the tight-buffer callers.

All484 controls/544 anchors/37 pairs/86 inputs preflight; both formatting roots
pass. All12 focused cost controls pass against this snapshot at
`target\controls-2db593957e2147aba8aea018024431a6`:5 equivalent686/0,
3 incorrect685/1,2 incorrect684/2,1 incorrect683/3 and1 incorrect681/5.
All86 own identities,1032 final hashes and46 unchanged proof hashes in two
pairs reconcile; genuine records are retained byte-identically. The first attempt's
weak-frontier mutation rejected683/3 with genuine assertion diagnostics; after
inspection, only its exact matcher changed and fresh acceptance was rerun.
No stopped-run aggregate was fabricated. The later709/0 candidate integrates the
histogram development, but is not qualified by this preceding control replay.
Runtime bodies, previous domains and solver budgets are unchanged.

## Preceding candidate canonical opening normalization

Fresh unrestricted676/0 at
`target\acceptance-5e4784bd037248f998cc892b565ed05e` checks84 inputs and
104 production/197 proof bindings. Six new proofs establish unique remaining
populations, stopping widths, first sources and complete window certificates.
Every valid retained window equals the independently derived population/width
at its original histogram/source position. The mathematical width choice is
justified on that valid-window domain, not assumed unconditionally.

A shared scalar prefix-join lemma stabilizes both mathematical fixtures.
Runtime bodies remain unchanged; both formatting roots and all472 controls/
530 literal anchors/35 pairs/84 inputs preflight pass. Nineteen focused
normalization/firstness/refusal controls pass at
`target\controls-4bbb6592f83b4bfd977494060162a12b`:8 equivalent676/0,
6 incorrect675/1,4 incorrect674/2 and1 incorrect673/3. All84 own identities,
1596 final hashes and44 unchanged proof hashes in two pairs reconcile.
The first attempt's equivalent
width-plus-zero rewrite exposed a choice-trigger mismatch. A stable named
candidate predicate and explicit existence/selection joins repair that same
case676/0; wrong start/width each reject675/1. Matchers were updated after
inspection and fresh acceptance rerun, with no budget/domain change.
Preceding670/0 focused
qualification below does not qualify these later changes.
The later686/0 candidate proves physical-to-canonical aggregate equality;
production1332/592 bounds remain open.

## Preceding candidate retained first-source provenance

Fresh unrestricted670/0 at
`target\acceptance-a0ab979bfe5140e094ae62fb2bb23925` checks84 inputs and
104 production/190 proof bindings. The actual general loop now retains that
every opening is its canonical wire-root group's first sorted long source.
Firstness is derived from processed assignment plus a fresh empty page slot,
not assumed. It is also exported for the committed and rejected refusal state.
An independent two-page witness rejects a same-key opening one source late.
The existing population/epoch ownership predicate and runtime code are unchanged.

The inventory is466 controls/524 anchors/35 pairs/84 inputs. All13 focused
firstness/refusal controls pass at `target\controls-a744e7dedf764939b32a927869e4c2fb`:
5 equivalent670/0,4 incorrect669/1 and4x668/2. All84 own identities,1092 final
hashes and44 unchanged proof hashes in two pairs reconcile; genuine records
are retained byte-identically.
The first attempt stopped on additional solver exhaustion under a bad-ledger
mutation. Explicit ledger identity/firstness cutpoints repair the same case:
669/1,84 identities/84 final hashes audited, without changing budgets or domains.
Native144, qualified Clippy and both formatting roots pass. Tight aggregate
chosen-width costs and production1332/592 buffers/caller premises remain open.
The older full458 replay below cannot qualify these later changes.

## Preceding actual general constructor

Fresh unrestricted664/0 at
`target\acceptance-fc559c6559044aac8c5ba4531a08fdf1`
checks84 inputs and104 production/187 proof bindings. The actual general loop
now maintains source-owned child pages and processed progress through real
emission, advancement and allocation, proving canonical linked lookup on
success, termination, empty/invalid behavior and typed capacity-refusal
partial states. Rejected pages are not installed; advanced local layout is
not rolled back. An independent theorem excludes spurious capacity errors
when the backing extent is within the alphabet limit.

The old small root-only buffers and legacy contracts remain covered.
New linked cases require conservative `2^root+2^max` backing; tighter1332/592
production capacities and public caller premises remain open. No executable
algorithm or ABI changed. Native144, FFI regressions, qualified Clippy and both
formatting roots pass. All five refusal controls pass againstfc55 (2 equivalent/
3 incorrect), with84 own identities,420 final hashes and44 unchanged proof
hashes in two pairs audited. All28 focused
controls pass against preceding660/0 snapshotc8c6 (9 equivalent/19 incorrect),
with84 own identities,2352 final hashes and22 unchanged proof hashes in one
pair audited. Those do not qualify laterfc55 result changes. Full458 replay/audit
runs against immutablefc55 at `target\controls-b42fea3c8db54b03b0a2cf8e6bbd6713`;
all84 frozen baseline hashes match acceptance. The superseded7244 full446
replay was stopped; partial transcripts remain without a completed aggregate.

## Accepted ownership and earlier completion continuation

The constructor ownership specs/proofs now have fresh canonical637/0 at
`target\acceptance-c4be0bc45c72445dae1d78821bc18e55`, with82 inputs and
104 production/166 proof bindings. Fifteen
lemmas cover paired opening/page ledgers, source order/provenance, fresh
slots, active width, conservative backing and actual-emitter-contract frames;
a mathematical two-page witness retains both opening populations.
All12 canonical focused controls pass, with82 identities and984 final
case-input hashes audited. All434 full controls pass at
`target\controls-c9d79a27cc1a4940933d7fe85b1467b9`:79 equivalent/355 incorrect
cases. All82 own identities,35588 final hashes and693 unchanged independent
proof hashes in33 paired controls reconcile. Live sources matched at that audit;
subsequent sources differ.
Genuine full records are retained byte-for-byte. The latest fully qualified
snapshot is c4be637/434; later edits are not automatically qualified.
Native144 and ordinary/verifier formatting pass.

The registered constructor-table specs/proofs now pass fresh unrestricted659/0
at `target\acceptance-724486ec90494109bd43801dd919a1f5`:
84 inputs and104 production/182 proof bindings. They establish processed-cell
initial/emission/allocation progress, prior-target preservation, tail frames,
the legacy root-only corollary and complete two-page mathematical witnesses.
The completion theorem joins ownership and complete processed progress to
independent canonical root/child semantics for every cached `u64` word.
The actual constructor maintains this invariant and derives linked semantics
on its unchanged root-only proof domain, preserving its legacy corollary.
Actual general emitter/allocator contracts now export processed-progress and
successful paired-ownership transitions; the real root-only caller consumes
the emitter contract. No executable bodies are copied or changed.
Native144, FFI regressions, qualified Clippy and both formatting roots pass.
All21 expanded focused controls pass against7a0b:7 equivalent/14 incorrect,
with84 own identities,1764 final hashes and22 unchanged independent proof
hashes in one pair audited. These do not qualify later7244 step contracts.
The superseded full446 replay against immutable7244 at
`target\controls-a5d8025e03fc402fae1e9d2d11faa6f4` was stopped without a completed
aggregate; its84-input baseline matched acceptance. That snapshot did not
establish general-loop induction. The later candidates above do so under
conservative backing; production-tight storage remains open.

## Established boundary

The checked theorem for `generic::adler32_rust` has **no preconditions**:
for every `u32` seed and byte slice, its result equals `scalar_update`.
On nonempty input that is the RFC's two modular sums extended from the seed;
on empty input it preserves the seed exactly, including noncanonical seeds.
Starting with 1 yields RFC 1950's Adler-32 checksum for every finite slice.
The proof includes arithmetic overflow/access safety and explicit termination
measures, not a latency or allocator guarantee.

`adler32_combine` refines the mathematical concatenation formula for all
canonical operands and every `u64` length, including zero and `u64::MAX`.
The separately checked `checksum_concatenation` theorem connects that formula
to the checksum of concatenated inputs. No equality with another encoder's
compressed bit patterns is claimed.

| Production source | Verifier identity suffix | Contract/caller boundary |
|---|---|---|
| `generic.rs` | `generic::adler32_rust` | All seeds/slices; actual scalar caller establishes all kernel preconditions |
| `generic.rs` | `generic::adler32_len_64` | At most 5552 bytes, initial components <=65535; exact modular output |
| `generic.rs` | `generic::adler32_chunk` | Sixteen bytes; exact unreduced sums within the specified arithmetic frontier |
| `generic.rs` | `generic::adler32_chunk8` | Eight bytes; exact unreduced sums and checked unchecked-index preconditions |
| `short.rs` | `short::adler32_len_1` | Exactly one byte, explicit addition frontiers; exact output |
| `short.rs` | `short::adler32_len_16` | Any slice within explicit addition frontiers, including empty; exact output |
| `combine.rs` | `combine::adler32_combine` | Canonical operands; exact combine result and canonical output |
| `crc32\combine.rs` | `crc32::combine::multmodp` | All `u32` operands, including zero; polynomial product and termination |
| `crc32\combine.rs` | `crc32::combine::crc32_combine_op` | All three `u32` inputs; actual product caller, no constructor premise |
| `crc32\tables.rs` | `crc32::tables::build_crc32_table` | Every cell equals the prescribed polynomial shift; explicit dimension/overflow premises |
| `crc32\byte.rs` | `crc32::byte::crc32_table_update` | All seeds/slices, **provided** the supplied table has the specified entries |
| `crc32\byte.rs` | `crc32::byte::get_crc_table` | Actual static table has the required polynomial entries |
| `crc32\byte.rs` | `crc32::byte::crc32_naive_inner` | All raw seeds/slices; actual static/getter/kernel chain discharges the table premise |
| `inflate\bitreader\sync_buffer.rs` | `bitreader::drain_sync_buffer` | At most 32 buffered bits; exact aligned octets, final count/word and bounds |
| `inflate\bitreader\buffer.rs` | `buffer::peek_bits` | Requested width below 64; exact low-bit projection, higher bits zero and bounded result; availability is not assumed |
| `inflate\bitreader\buffer.rs` | `buffer::consume_bits` | Count at most 64 and sufficient available bits; exact prefix removal, shifted word and final count |
| `inflate\bitreader\buffer.rs` | `buffer::align_to_byte` | Actual consume caller; exact partial-octet discard and byte-aligned count |
| `inflate\bitreader\buffer.rs` | `buffer::append_byte` | Exact raw word/count, conditional prefix concatenation and pending-input cache preservation |
| `inflate\bitreader\buffer.rs` | `buffer::refill_bits` | Exact raw word/count and `(63-count)/8` advance; available count 56..63 and pending-input cache preservation |
| `inflate\bitreader\buffer.rs` | `buffer::return_unused_bits` | Exact whole-byte count, retained low-bit prefix and cleared upper cache |
| `inflate\bitreader\buffer.rs` | `buffer::fill_from_slice` | Actual byte-input loop; exact success/exhaustion, minimal advance, complete register state, cache conservation and termination under capacity/input-cache premises |
| `inflate\bitreader\buffer.rs` | `buffer::read_word` | Actual safe eight-octet packer; all 64 bits agree with low-first input |
| `inflate\bitreader\buffer.rs` | `buffer::refill_from_slice` | Actual loader/refill join; exact raw registers, advance, cached suffix and unread stream conservation under slice/cache/count premises |
| `inflate\inftrees\slots.rs` | `huffman::slots::remaining_code_space` | All 16-entry `u16` histograms; exact available-prefix count or oversubscription failure |
| `inflate\inftrees\histogram.rs` | `huffman::histogram::length_histogram` | At most 65535 lengths, each <=15; exact counts/minimum/maximum and bounds |
| `inflate\inftrees\analysis.rs` | `huffman::analysis::analyze_lengths` | Actual histogram/code-space caller; exact empty, invalid or accepted classification |
| `inflate\inftrees\sorting.rs` | `huffman::sorting::build_offsets` | Exact sums of shorter positive-length buckets; sum fits `u16` |
| `inflate\inftrees\sorting.rs` | `huffman::sorting::sort_symbols` | Actual stable sorting loop; exact bucket ranks, bounded writes and untouched workspace suffix under the exact-histogram premise |
| `inflate\inftrees\analysis.rs` | `huffman::analysis::analyze_and_sort_lengths` | Actual classifier/sorter join; supplies the histogram premise, sorts every accepted input and preserves all workspace on empty/invalid input |
| `inflate\inftrees\codes.rs` | `huffman::codes::advance_reversed_code` | Every cursor and length 1..15; exact normalized increment modulo `2^32` |
| `inflate\inftrees\codes.rs` | `huffman::codes::reverse_word` | Every word and every bit position; exact `31-index` reversal |
| `inflate\inftrees\codes.rs` | `huffman::codes::next_code` | Actual successor/reversal caller; discharges both kernel premises and returns both exact representations |
| `inflate\inftrees\replicate.rs` | `huffman::replicate::replicate_entry` | Live-region state supplies base/width/space; exact copied cells, full unchanged slice frame, bounds and termination |
| `inflate\inftrees\progress.rs` | `huffman::progress::advance_symbol` | Actual successor/count/length transition; exact one-symbol consumption, remaining histogram, canonical next code and termination exactly at the assigned population |
| `inflate\inftrees\entries.rs` | `huffman::entries::table_parameters` | Actual production lookup arrays/selector refine independent RFC length/distance arithmetic, including reserved entries |
| `inflate\inftrees\entries.rs` | `huffman::entries::make_entry` | Under the selected-table and symbol-domain premises, exact direct/EOB/base/extra/invalid meaning and consumed code bits |
| `inflate\inftrees\lookahead.rs` | `huffman::lookahead::subtable_width` | Actual search returns the first filled candidate or maximum depth, with all signed/shift/index bounds and termination; original-source/current-population contract covers every same-root symbol, own08d4600/403 and native/package/focused/full exact-source gates pass |
| `inflate\inftrees\layout.rs` | `huffman::layout::root_layout` | Actual root allocation establishes the live-region end/used invariant |
| `inflate\inftrees\layout.rs` | `huffman::layout::advance_layout` | Actual lookahead/allocation caller; exact adjacent region, new used count and capacity acceptance/rejection |
| `inflate\inftrees\layout.rs` | `huffman::layout::advance_and_link` | Accepted actual allocation/root-link join; same produced absolute offset/width, exact rejection with no table write, full outside-cell frame and conditional successful root-slot ledger update; own47c1612/413 and native/package gates pass; general constructor premises remain open |
| `inflate\inftrees\preparation.rs` | `huffman::preparation::root_capacity_allowed` | Accepted actual scalar capacity-policy decision for every `usize` used count and all three alphabets; separate from array state and fixed-capacity sufficiency |
| `inflate\inftrees\preparation.rs` | `huffman::preparation::clamped_root` | Accepted actual scalar root clamp for every requested width and ordered minimum/maximum bounds; exact independent mathematical result and interval bounds |
| `inflate\inftrees\preparation.rs` | `huffman::preparation::prepare_table` | Accepted actual all-alphabet classifier/sorter/root/selector join; exact empty/invalid/capacity/ready and complete storage frames for every requested width; own454/295, native/extracted138 and package78; full-loop/containment/sufficiency remain open |
| `inflate\inftrees\emission.rs` | `huffman::emission::emit_entry` | Accepted actual entry-maker/replicator matrix join; source-aware child extension supplies exact canonical matching leaf and nonmatching selected-cell frame under original-source/same-root/contained-link premises; own0d47577/390, native/package gates and focused/full exact-source audits pass |
| `inflate\inftrees.rs` | `huffman::inflate_table` | Accepted actual all-alphabet root-only constructor, requested root>=maximum length<=15; exact outcomes, canonical leaf meaning, complete/one-bit-incomplete tables, bounds, termination and unused table/workspace frames; original exact CodeLengths result retained; own ee25 at478/322, native/extracted143 and all established package gates pass |
| `inflate\inftrees.rs` | `huffman::lookup_root_entry` | Accepted shared native root1..15 probe; exact selected cell for every raw word and conditional all-alphabet canonical meaning including holes; Codes wrapper and normal literal/distance probes share this kernel, public state/table/bounds premises remain open; own c3dd at481/327, native/package gates pass |
| `inflate\inftrees.rs` | `huffman::lookup_code_length` | Actual 64-bit peek/root-index/table-read composition; exact selected entry and conditional canonical meaning |
| `inflate\inffixed_tbl.rs` | `fixed_tables::code`, `fixed_tables::build_fixed_distance_table`, `fixed_tables::fixed_distance_table` | Accepted actual field constructor/unchanged32-cell const producer/exec-const/getter chain; independent fixed-distance cells and canonical root semantics, no availability/public-decoder claim; owna313504/352 and native/package gates pass |
| `inflate\inffixed_tbl.rs` | `fixed_tables::fixed_literal_000` through `fixed_literal_496`, `fixed_tables::build_fixed_literal_table`, `fixed_tables::fixed_literal_table` | Accepted32 real16-cell const producers preserve all512 original cells once; actual flattening loop/exec const/getter prove complete literal root semantics with native caller use, no full-decoder claim; own6aa5550/370, focused/full exact-source audits pass |
| `inflate\inftrees.rs` | `huffman::lookup_subtable_index` | Accepted actual distance-subtable peek/mask/shift/base kernel and linked-table extension; same-table/link conditional selected canonical leaf meaning and cumulative width, with no available-bit/public-constructor claim; owndab6567/380, focused/full exact-source audits pass |
| `inflate\inftrees.rs` | `huffman::read_code_length` | Actual lazy lookup/input producer; canonical meaning at the original source or no full source code, zero/one-byte advancement, no code-bit consumption, raw/cache/stream frames; source meaning is conditional on a nonempty canonical table relationship |
| `inflate\inftrees.rs` | `huffman::read_length_symbol` | Accepted actual lookup/direct/repeat caller; derives opcode/width from original source, composes minimum bytes and exact raw/cache/stream/output/error frames, with explicit empty-tree alternative |
| `inflate\inftrees\header_loop.rs` | `huffman::header_loop::read_length_symbols` | Accepted actual native-used bounded loop; same-state semantic/raw field paths, first-stop result, partial-prefix/tail frames, cumulative bytes/bits/cache/stream and decreasing remaining lengths |
| `inflate\inftrees\header_loop.rs` | `huffman::header_loop::read_length_header`, `HeaderOutcome::error_message` | Accepted actual loop/EOB caller and exact message selection; distinct suspension/repeat/EOB/completion outcomes, full accounting/frames and derived empty-alphabet rejection |
| `inflate\inftrees\header_start.rs` | `huffman::header_start::read_alphabet_header` | Accepted actual wire-alphabet/table-constructor/decoded-header join; typed phase outcomes, one produced alphabet and intermediate raw state, exact cumulative byte/drop/cache/stream and storage/table/work frames |
| `inflate\inftrees\dynamic_start.rs` | `huffman::dynamic_start::read_dynamic_header` | Accepted actual fourteen-bit counts/profile/alphabet/header join; exact typed phases, derived target/total, one actual intermediate state, reset/error precedence and cumulative byte/drop/cache/stream/storage frames |
| `inflate\inftrees.rs` | `huffman::finish_code_length_table` | Actual header-padding/constructor caller; exact padded lengths and all constructor outcomes under prefix/table/workspace premises |
| `inflate\inftrees.rs` | `huffman::read_code_length_table` | Actual byte/header/padding/constructor producer; exact readiness, minimal byte advance, complete partial/raw state, canonical wire lengths, table/workspace frames and every constructed outcome under entry premises |
| `inflate\header_lengths.rs` | `header_lengths::write_length` | Actual RFC wire-order write, complete storage frame and valid-prefix extension |
| `inflate\header_lengths.rs` | `header_lengths::read_counts` | Actual 5/5/4-bit raw count producer; exact tuple readiness, minimal byte advance, complete raw partial state and cache/stream conservation; reserved-value/profile validation remains separate |
| `inflate\header_lengths.rs` | `header_lengths::read_repeat_extra` | Actual repeat code/extra-bit producer; complete NeedInput/MissingPrevious/Value outcomes, first-error precedence, exact raw partial commits, minimal byte accounting and cache/stream conservation under opcode/code-width/cache premises |
| `inflate\header_lengths.rs` | `header_lengths::read_repeat_lengths` | Actual field-reader/expansion join; no assumed extra value, complete suspension/error/success and array/progress/raw/cache/stream frames, including missing previous versus overrun consumption |
| `inflate\header_lengths.rs` | `header_lengths::read_selected_length_symbol` | Accepted actual direct/repeat dispatcher; entry width already available, exact typed result and complete state frames; its actual lookup caller supplies the selected symbol/width |
| `inflate\header_lengths.rs` | `header_lengths::read_length` | Actual byte-fill/three-bit decode/wire-write/consume chain; exact success/exhaustion, progress, complete frames and unread stream conservation under cache/state premises |
| `inflate\header_lengths.rs` | `header_lengths::read_lengths` | Actual complete bounded header-input loop; every wire field, exact minimal byte advance, partial exhaustion, full raw registers/storage frames, cache/stream conservation and termination under entry premises |
| `inflate\header_lengths.rs` | `header_lengths::finish_length_header` | Actual zero-padding loop; exact read-prefix preservation, zero suffix and untouched storage beyond nineteen |
| `inflate\header_lengths.rs` | `header_lengths::push_decoded_length` | Actual direct append; exact value, progress and full storage frame under decoded-prefix and space premises |
| `inflate\header_lengths.rs` | `header_lengths::repeat_decoded_length` | Actual repeat expansion; exact count/value/progress, missing-previous/overrun rejection frames and termination under opcode/extra/target premises |

The frozen-opening-certificate candidate is frozen at
`target\acceptance-6f707047e914485e84905b55b7a8a7ac`:617/0,80 inputs and
104 production/151 proof bindings. `page_source` retains opening symbol/
position/length/population, exact normalized provenance and canonical wire
key; its recorded width covers all same-wire-root source symbols.
Actual successful allocation conditionally supplies the certificate while
preserving all original native inputs/bodies and numeric/link/ledger frames.
An independent complete six-source fixture and matching native two-page
constructor fixture pin source/key/width, other-root exclusion and exact
links/leaves/storage. They are kernel witnesses, not a public-stream or
general-loop proof. Native144/extracted144 and established package gates
pass;426 controls/482 anchors/33 paired cases preflight.
All17 focused controls pass at
`target\controls-971369b5ea204dbf9846c3a15cf48949`: seven equivalent617/0,
five incorrect616/1, three615/2 and one each614/3,612/5.
All80 identities,1360 final hashes and80 unchanged proof hashes in four
paired cases reconcile; genuine records are retained byte-for-byte.
Full426 passes at `target\controls-50a1e2d8596246e5b5087dd56b6b18ed`:
76 equivalent/350 incorrect cases. All80 identities,34080 final hashes and
660 unchanged independent proof hashes in33 paired cases reconcile;
genuine full records are retained. The opening-certificate snapshot is6f70617/426;
the ownership continuation above is now qualified at c4be637/434.
Actual context instantiation/retention, general construction and fixed-buffer
sufficiency remain open.

Accepted allocation-source coverage is frozen at
`target\acceptance-75ec6adbc2144eebbd7716c9d1756d4d`:612/0,78 inputs and
104 production/148 proof bindings. Existing actual `advance_layout` and
`advance_and_link` contracts now forward original-source/current-population
same-root width coverage on acceptance and rejection. Executable bodies,
preconditions and existing numeric/ledger/link/error contracts are unchanged.
Native143/extracted143 and established package gates pass. All417 controls/
473 anchors/33 paired cases preflight. All12 focused controls pass at
`target\controls-17730853e7ce427995b5c42c680b5658`: six equivalent612/0,
four incorrect611/1 and one each609/3,607/5. All78 identities,936 final
hashes and76 unchanged proof hashes in four paired cases reconcile;
genuine records are retained byte-for-byte. All417 full controls pass at
`target\controls-e99f214638e24c5d9a53039370664785`:73 equivalent612/0,
278 incorrect611/1,32x610/2,15x609/3,6x608/4, three607/5, five606/6,
two605/7 and one each604/8,578/34,576/36.
All78 identities,32526 final hashes and627 unchanged proof hashes in33
paired cases reconcile; genuine full records are retained byte-for-byte.
Native-prefix/wire-root correspondence remains a constructor premise.
Latest fully qualified snapshot is own75ec612/417; opening-certificate/
constructor/source/storage/capacity and fixed-buffer sufficiency joins remain open.

Accepted page ownership/native allocation is frozen at
`target\acceptance-47c14f9f3d9a457e8f9c4c85ec0021be`:612/0,78 inputs and
104 production/148 proof bindings. The independent root-slot ledger and
nine proof bindings cover cell sums/replacement, disjoint adjacent pages,
initial/root-only ownership and used<=49152 Code cells and `u16::MAX`.
Successful native allocation conditionally updates that ledger when the
old slot is empty; the original executable body/preconditions are preserved.
Private ghost fixtures are not accepted-source constructor witnesses.
Native143/extracted143 and established package gates pass. All413 controls/
469 anchors/33 paired cases preflight. Focused16 passes at
`target\controls-db28cb90b6a846c3973277ff04943a9d`: five equivalent612/0,
six incorrect611/1, two610/2 and one each609/3,607/5,605/7.
All78 identities,1248 final hashes and76 unchanged proof hashes in four
paired cases reconcile; genuine records are retained byte-for-byte.
All413 full controls pass at `target\controls-93cd462c467642f78cd232b29a30fbfeb`:
71 equivalent612/0;276 incorrect611/1,32x610/2,15x609/3,6x608/4,
three607/5, five606/6, two605/7 and one each604/8,578/34,576/36.
All78 identities,32214 final hashes and627 unchanged proof hashes in33
paired cases reconcile; genuine full records are retained byte-for-byte.
That own47c1612/413 snapshot is superseded by source coverage forwarding above.
Actual constructor provenance/progress/storage/capacity joins
and fixed1332/592 sufficiency remain open.

The accepted canonical subtable-width coverage is frozen at
`target\acceptance-08d41e327d654c23abae3da6b2815f49`:600/0,76 inputs and
104 production/139 proof bindings. The actual native width function adds
conditional original-source/root coverage from the current remaining
histogram, without changing its executable body, numeric contract, input
domain or termination. Canonical interval/lookahead algebra and checked
reversal prove root coverage and no old wire-root revisit in canonical order.
Independent fixtures pin first-filled depth, another-root exclusion and
non-numeric wire-root order0,2,1,3.
Native143/extracted143 and established package gates pass. All403 controls/
459 anchors/33 paired cases preflight. Preceding a4e4 focused20 at
`target\controls-81a9deaa898c4164b90ae176b5bd0530` aborted on a false computed
model expression before a formal summary; no aggregate is accepted.
Scalar-input-only fixture computation retains all model expectations,
contracts/domains/resources. Fresh08d4 remains600/0; the exact root-scale
challenge rejects cleanly594/6 at
`target\controls-f0dba44be3c14b68ac5e1fd92bf67557`.
All76 own identities/final hashes reconcile, and genuine acceptance/exact
records are retained byte-for-byte. All20 repaired focused controls pass at
`target\controls-f08765da7563486d8e40add8cbb151c6`: five equivalent600/0,
eight incorrect599/1, three598/2, two597/3 and one each595/5,594/6.
All76 own identities,1520 final hashes and72 unchanged proof hashes in four
paired cases reconcile. A formatting-only wrapper error after completed
proofs was recovered by auditing/copying the genuine records, not rerunning
or fabricating results. All403 full controls pass at
`target\controls-23fec8d052634ab6983871473a0d5bfa`:68 equivalent600/0,
272 incorrect599/1,30x598/2,14x597/3,6x596/4, three595/5,
five594/6, two593/7 and one each592/8,566/34,564/36.
All76 own identities,30628 final hashes and594 unchanged proof hashes in33
paired cases reconcile; genuine full records are retained byte-for-byte.
That own08d4600/403 snapshot is superseded by page ownership above.
General constructor page/progress/capacity/public joins remain open.

The accepted canonical child-emission bridge is frozen at
`target\acceptance-0d4700ebb093412ea5d21d66cb1b43b9`:577/0,74 inputs and
104 production/128 proof bindings. Checked prefix splitting, full-cache
projection and replica equivalence connect the actual emitter's unchanged
write matrix to original canonical source prefixes. Under same-root and
contained-link premises it supplies the matching leaf or exact nonmatching
selected-cell frame. Independent contexts/effects pin both children, wrong-root
rejection and high cached bits. The executable algorithm, preconditions and
original complete table frame remain unchanged.
Native143/extracted143 and established package gates pass. All390 controls/
439 anchors/31 paired cases preflight. All16 focused controls pass at
`target\controls-e27d3bf3ec3248d184250af6f2755dbd`: four equivalent577/0,
five incorrect576/1, five575/2 and two574/3.
The audit reconciles74 own identities,1184 final hashes and34 unchanged proof
hashes in two paired cases. Genuine primary records are retained byte-for-byte
as `evidence\2026-11-12-child-emission-*`.
All390 full controls pass at
`target\controls-c7379bff5f0f45bdafb6b7a1a8d999f7`:65 equivalent577/0,
268 incorrect576/1,28x575/2,11x574/3,6x573/4, three572/5,
four571/6, two570/7 and one each569/8,543/34,541/36.
All74 own identities,28860 final hashes and527 unchanged proof hashes in31
paired cases reconcile, without compiler/resource-contaminated rejections.
Genuine full records are retained byte-for-byte.
That child-emission snapshot was own0d47577/390; width coverage above supersedes it.
General page ownership/processed-prefix/capacity/public joins remain open.

The accepted linked-table semantics/native-index join is frozen at
`target\acceptance-dab6561f4d204b4d87477b38a38dc177`:567/0,73 inputs and
104 production/121 proof bindings. Its independent relation bounds root/child
regions and selects uniquely matching canonical leaves with exact cumulative
bits for every raw `u64` cache. A checked corollary preserves the old direct-root
predicate; independent empty/extent/full two-level fixtures establish
non-vacuity. The actual native-used index kernel now conditionally supplies
same-table/link selected-leaf meaning; executable behavior/preconditions are
unchanged. General constructor/capacity/public state premises remain open.
Native143/extracted143 and established package gates pass. All380 controls/
429 anchors/31 paired cases preflight. All14 focused controls pass at
`target\controls-7cae3758ecbd4cce860272419571ed30`: four equivalent567/0,
five incorrect566/1, three565/2, one563/4 and one561/6.
The audit reconciles73 own identities,1022 final hashes and64 unchanged proof
hashes in four paired cases. Genuine primary records are retained byte-for-byte
as `evidence\2026-11-12-linked-table-*`.
All380 full controls pass at
`target\controls-97506f93257b4b27948b10bc6cb1455f`:63 equivalent567/0,
267 incorrect566/1,24x565/2,9x564/3,7x563/4, two562/5,
four561/6 and one each560/7,559/8,533/34,531/36.
The audit reconciles73 own identities,27740 final hashes and496 unchanged
proof hashes in31 paired cases, without compiler/resource-contaminated
rejections. Genuine full records are retained byte-for-byte.
That linked-table snapshot was owndab6567/380; the child-emission continuation
above supersedes it.

The accepted actual fixed-literal source/getter join is frozen at
`target\acceptance-6aa5638f48bb466e944b1366aac65f3d`:550/0,71 inputs and
104 production/111 proof bindings, including all32 real block producers.
Independent reversal/source-range/prefix/uniqueness/metadata proofs and eleven
finite cells connect the literal model to the canonical relationship.
The original512 literal cells occur once in native const producers; the actual
verified flattening loop builds exec `LENFIX`, and both normal literal
selections use its checked getter. Only const-time production is reorganized;
native checks confirm every emitted cell and raw lookup.
Native143 and format/diff checks pass again for this ghost-only refinement;
preceding extracted143 and established package gates concern unchanged
executable code. All370 controls/419 anchors/31 paired cases preflight.
On preceding70ac all18 focused controls pass at
`target\controls-b9957992a6754df0b487db911511d5b1`: four equivalent550/0,
eight incorrect549/1, two548/2, one546/4, two544/6 and one516/34.
The exact-source audit reconciles71 own identities,1278 final hashes and30
unchanged independent proof hashes in two paired cases. Its full370 replay at
`target\controls-23e2e0a52a204f69a83a25f652e961c3` aborted on a resource-
contaminated wrong-first-width rejection in block448. No aggregate is accepted.
Current6aa5 checks sixteen independent cells per actual producer before full
sequence extensionality, without changing contracts/domains/resources.
The exact failed challenge now rejects cleanly514/36 at
`target\controls-fbc0a8ad49f24f1b9d623ecf48248239`.
All29 expanded focused controls pass at
`target\controls-e0a7cefaa3444ba0941078f89f5fd10f`: five equivalent550/0,
eleven incorrect549/1, five548/2, two547/3, one546/4, two544/6,
one542/8, one516/34 and one514/36.
The audit reconciles71 own identities,2059 final hashes and30 unchanged proof
hashes in two paired cases. Genuine current primary records are retained
byte-for-byte as `evidence\2026-11-12-fixed-literal-source-*`;
preceding70ac records have distinct `before-cellwise` names.
All370 full controls pass at
`target\controls-78acc1bb9a06437f96465e4265536c8c`:61 equivalent550/0,
262 incorrect549/1,21x548/2,12x547/3,6x546/4, one545/5,
three544/6 and one each543/7,542/8,516/34,514/36.
The audit reconciles71 own identities,26270 final hashes and465 unchanged
independent proof hashes in31 paired cases, without compiler/resource-
contaminated rejections. Genuine full result/source records are retained
byte-for-byte alongside current acceptance/focused records.
All aborted transcripts remain retained.
That continuation's qualified source is own6aa5550/370, superseded above.
The monolithic517/0 proof's bad-EOB control exhausted the solver; additional
subrange/macro/stack failures are preserved. Modular actual producers resolve
the proof-size boundary without trust or resource-limit changes.

The accepted actual fixed-distance source/getter join is frozen at
`target\acceptance-a313194cbb334921b94e940781358a96`:504/0,71 inputs and
70 production/107 proof bindings. Cargo uses the same unchanged literal cells
inside the checked const producer; `DISTFIX` remains a const. The getter reads
its real reference and supplies the canonical root relationship without an
assumption or a duplicated executable table. Normal distance selections use
this getter, but their public caller/state premises remain unproved.
Independent reversal/prefix/table proofs and five boundary/reserved cells are
checked. Native143/extracted143 and all established package gates pass.
All352 controls/393 anchors/29 paired cases preflight. Corrected focused14
passes at `target\controls-de7ea0382e0e4b3381e67e09f33e75e6`, with994 final
own-source hashes and30 unchanged proof hashes in two paired cases audited.
Full352 passes at `target\controls-98a52c1b12c54b62941781310ccec176`, with24992
final own-source hashes and435 unchanged proof hashes in29 paired cases
audited, without compiler/resource-contaminated rejections.
The first equivalent-field control used
`op | 0`, unsupported without additional bit-vector reasoning in that tiny
constructor; only the control now uses `op + 0`. Its failed transcript and
preceding8c99504/0 acceptance remain retained. The next concrete-false compute
fixture had no formal summary; independent expected-cell ghost locals now
preserve the same comparisons while routing failures through SMT. The5027
aborted transcript and preceding a35e504/0 acceptance are retained.
That continuation's qualified source is owna313504/352, superseded above.
Fixed literal sources are established separately; complete public decoding
and callback/fast paths are not established by this join.

The accepted fixed-tree mathematical foundation is frozen at
`target\acceptance-669fe641ed974aa7a59aad53207eb38f`:492/0,70 inputs and
67 production/103 proof bindings. RFC source ranges are connected to generic
canonical assignments and complete accepted distributions, not the actual
fixed constants/getters. There is no native-source change; existing two
fixed-table comparisons pass. All338 controls/375 anchors/27 paired cases
preflight. All11 focused controls pass with70 own identities and770 final
hashes audited. All338 full controls pass at
`target\controls-8ac4257c192d42a49eae47d5810cac97`;23660 final own-source
hashes and405 unchanged proof hashes in27 paired cases reconcile.
Latest fully qualified source is own669f at492/338.

The accepted native root-lookup source is frozen at
`target\acceptance-c3dd6353c65e43c7a574081267650d8e`:481/0,68 inputs and67
production/92 proof bindings. Native143 and the established package gates pass.
All327 controls/364 anchors/27 paired cases preflight. Focused19 pass with
1292 final own-source hashes and28 unchanged proof hashes in two paired
cases audited. All327 full controls pass at
`target\controls-23a02659af5f4721b992d3f4d244a795`;22236 final own-source
hashes and378 unchanged proof hashes in27 paired cases reconcile.
Preceding qualified lookup source is own c3dd at481/327. The raw lookup makes no
availability/stability promise and does
not verify its public state-machine callers, static tables or fast/back paths.

The accepted root-only source is frozen at
`target\acceptance-ee258ca466014caaa47ac668539e8894` with68 inputs and66
production/90 proof bindings. It changes no executing algorithm. Its322
controls,359 anchors and27 paired cases preflight. Focused16 and seven inherited
loop controls pass, with1564 final own-source hashes and98 unchanged proof
hashes in seven paired cases audited. All322 full controls pass at
`target\controls-294a6ba3acfa4adc86581539f53874a6`;68 own identities,
21896 final hashes and378 unchanged proof hashes in27 paired cases reconcile.
Preceding qualified snapshot is own ee25 at478/322; preceding463/311
entry-emission evidence remains preserved.
Private constructor tests include full fifteen-bit storage, capacity rejection
after sorting and one-bit leaf/hole frames; they are not public-stream
witnesses. Full subtable construction, static fixed-table and public decoder
joins remain unproved.

Full identities start with `zlib_rs_verification::`. Production constants are
also imported from `constants.rs`. Specs and internal lemmas are included in
the same consolidated root. Obligation counts include specification
well-formedness, constants, proofs and termination checks; they are not a
production coverage percentage or a count of RFC requirements.

The CRC table generator requires `A <= 256`, `N >= 1`, and
`W*N <= usize::MAX/8`; its proof covers the nested production loops and all
array accesses. The byte kernel's recurrence is proved using polynomial
linearity and the separation of the low byte from the remaining CRC bits.
The actual byte-table static initializer, getter and `crc32_naive_inner`
now close the table/kernel caller join. Eager `cfg_eval` before the const
function's Verus annotations, as in Argon2's annotation pattern, keeps nested
loop contracts out of Rust const evaluation. No assumed table was introduced.
CRC exponentiation/operator generation, word/braid composition and public
dispatch remain unproved.

The synchronization drain proves a conditional bit-reader leaf, not the
32-bit bound at every real caller or pointer/refill safety. The Huffman helper
proves code-space arithmetic and **both** success and failure outcomes.
The actual histogram producer and classifier now compose with that kernel,
including the complete-code policy and one-bit exception. The actual offset
and insertion loops now prove exact stable symbol ranks; independent lemmas
derive strict within-bucket order and coverage of every assigned input symbol.
The classifier/sorter caller supplies the histogram premise and covers all
classification outcomes without a success premise. Accepted input requires
workspace for its nonzero population; empty/invalid input leaves workspace
unchanged. The real parser must still establish the length/count/capacity
bounds. The canonical mathematical assignment, histogram agreement and code
width bound are checked independently, including the RFC's eight-symbol
example. Actual normalized successor and word reversal, and their caller,
are checked. The actual classifier also establishes the initial remaining
histogram, first nonempty bucket and zero normalized canonical cursor.
The actual `advance_symbol` composes `next_code` with the original count/
symbol/length update. It proves exact one-symbol progress, all updated counts,
the next sorted symbol and canonical cursor, including transitions across
empty length buckets. It returns `more` exactly when assigned symbols remain,
and does not read a next symbol after the final one. Its explicit premises
include sorted workspace, the original histogram, valid prefix space, and the
current bucket/canonical-cursor state. The actual constructor now maintains
that state around entry creation and replication in the root-only domain
below. General subtable construction and complete decoding remain open.

The actual successor also preserves normalized-cursor alignment, and its
actual composed caller returns bounded low-bit codes for aligned inputs.
Widening alignment and dropping a root prefix preserve the required bounds.
The actual replication loop is checked for any `Code` entry and fitting
region/prefix: precisely the matching-prefix cells change; every other cell
is preserved. The root-only constructor now discharges those cursor,
dimensions/capacity and entry premises; the general subtable caller does not.
Both proof and runtime
roots import the actual shared `Code` datatype, not a proof-only substitute.

The actual subtable-width search proves its first stopping depth, including
exact-fill and overfull candidates, maximum-depth exhaustion, arithmetic
bounds and termination. The actual allocation caller establishes its
preconditions and preserves `region_start + 2^region_width == used`. It places
the new region exactly after the previous one, chooses the actual proved
width, and accepts exactly according to the existing per-alphabet limits.
Its explicit arithmetic/offset premises remain caller obligations.
Replication now derives its region bounds from this state plus `used <=
table.len()`, instead of assuming independently supplied base/width capacity.
The actual table-limit constants are shared from `table_constants.rs`.
These results do not prove that the fixed limits suffice for every
parser-valid tree, or that the complete outer loop links/decodes every code.

The actual entry arrays and selector now refine independent grouped arithmetic
for RFC 1951 3.2.5's length/distance tables. The maker proves direct code-length
symbols, literal bytes, end-of-block, length/distance bases and extra-bit
counts, plus invalid-operation flags for reserved symbols. Entry bit counts
subtract the already-consumed root prefix. These are entry-field theorems,
not proofs of subsequent extra-bit parsing, reserved-symbol error propagation,
subtable links, or complete decoding. The root-only constructor establishes
the alphabet domain and zero root-drop premises using its actual selected
tables. The general constructor join remains open.

The proof root imports the real `inflate_table`, not a module-only adapter.
Its constructor theorem requires `CodeType::Codes`, at most nineteen lengths,
each at most seven, and `maximum_length <= bits <= 7`. The supplied table must
hold at least two cells and `2^maximum_length` cells; accepted nonempty input
requires workspace for the assigned population. These are explicit caller
obligations, not a proof of the parser.

Within this domain every classification outcome is covered. Empty input
returns the exact two invalid entries and preserves the remaining table and
all workspace. Invalid nonempty lengths return `InvalidCode` without writes.
Accepted nonempty input returns the exact root/used counts and the complete
canonical-replication model, preserving unused table and workspace suffixes.
`EnoughIsNotEnough` is excluded. The real outer loop composes classification,
sorting, entry creation, replication and canonical/count progress; complete
code-space arithmetic proves its final cursor wraps to zero. Subtable
construction is unreachable under these premises, not verified generally.
The constructor's verifier-only `spinoff_prover` attribute isolates its solver
context; it does not omit obligations or raise the resource limit. This keeps
an intentionally broken padding caller from contaminating the constructor
check with resource exhaustion. For repeat-value interpretation, selective
model opacity and scoped numeric/bound cuts control sequence expansion;
the model's meaning and independent fixtures are unchanged. Negative controls
still reject any run with
resource/compiler/unsupported failures, even alongside intended semantic errors.
The equivalent clamp expression uses the existing verified `Ord::min`/
`Ord::max` contracts with the classifier's ordered bounds.

The model's bit reversal is a mathematical choice constrained by independent
per-bit semantics. A uniqueness lemma connects an actual relation witness
to that choice; an independent fixture checks the RFC example's low-bit
prefixes. Opaque `root_codes_after` models sequential canonical writes;
zero/step/frame lemmas provide local induction without raising solver limits.
`canonical_intervals.rs` separately proves pairwise disjoint normalized
canonical intervals and their bounds. Given an exact histogram, bucket-ordered
workspace and zero remaining code space at depth fifteen, every integer in
`[0, 2^32)` belongs to exactly one assigned symbol's interval. Coverage is
proved by depth induction, quotient/remainder selection and the actual
sorted-workspace relation, not assumed from the RFC example.

`huffman_decode.rs` now connects those intervals to low-bit
`canonical_prefix`/`table_replica`. An erased width-inductive bit witness
establishes reversal existence for every word, independently of the actual
five-stage runtime permutation; symmetry and uniqueness establish the
truncation relation. Checked mask/modulus arithmetic and aligned canonical
words prove prefix matching equivalent to interval membership.

Prefix matches are unique, and complete trees cover every word. Induction
over the actual sorted workspace connects this result to the last canonical
writer of each table cell. The actual constructor now guarantees
`root_decoding_table` on accepted nonempty input in its root-only code-length
domain. Every used cell has the unique matching symbol, zero operation flag
and exact code-bit count. `root_word_decodes` proves that indexing this returned
table by any `u32` word's root-width low bits has that same meaning.

This proves the returned table's lookup meaning, not that the actual
bit-reader/parser performs the lookup and consumes those bits correctly.
Truncated input, the complete code-length reader/interpretation join, literal/length and
distance construction, subtable links and streaming/error joins remain open.
The incomplete single-distance-code exception is outside complete-tree
coverage.

`dynamic_header.rs` models the RFC 1951 3.2.7 wire permutation independently
using arithmetic and a proved inverse. The actual write/padding kernels and
constructor wrapper now compose, preserving the read prefix and all storage
outside the header. Returned nonempty root entries explicitly belong to
alphabet 0..18. Its `length_header` sequence also directly interprets actual
input fields and omitted zeros. The actual `read_code_length_table` producer
now composes the complete input loop with padding and construction, preserving
all partial/exhaustion/register/stream/table/workspace frames. `Mode::LenLens`
calls this combined helper through its native pointer adapter. That adapter,
parser-entry premises and the header snapshot during subsequent scratch
overwrites remain unverified.

The same module models direct decoded lengths and repeats 16/17/18 over the
combined literal/distance length sequence. Actual expansion proves exact
writes and progress, the 3..6/3..10/11..138 counts, valid repetition of a
previous zero, missing-previous rejection and complete failure frames on
overrun. Native parser bit drops and the earlier repeat-16 error check are
preserved. These are conditional kernels, not a proof of opcode provenance,
extra-field parsing or complete error/input accounting.

`huffman_lookahead.rs` proves that a root entry whose code bits are already
available is unchanged by any `u32` completion sharing the available low
bits. Actual pointer-based peek/refill/drop and streaming state remain open.

The actual register-only peek/drop/byte-alignment kernels now refine the
independent bit sequence in `bitreader.rs`. Their real `BitReader` methods
delegate to those same bodies. Counts may reach 64; shifts/requested widths
must remain below 64. Speculative peeking may exceed availability and the
buffer need not be zero above its available bits: fast refill caches an
extra input byte there. Actual `lookup_code_length` composes that peek with
canonical root indexing for any `u64` word. Actual `read_code_length` now
composes lookup with slice input: it never prefetches an already available
short code, otherwise exactly one byte suffices for a root of at most seven
bits. Readiness/exhaustion, the exact returned entry, full raw registers,
byte advancement and cache/unread-stream preservation are checked; no code
bits are consumed. `root_entry_bounds` derives positive bounded bit counts
from the canonical table. `constructed_root_bounds` derives the same domain
from every successful constructor result, including empty-tree invalid
entries. `Mode::CodeLens` now calls the shared body through a native adapter.
The new candidate joins subsequent direct/repeat consumption in the same-source
`read_length_symbol` used by `Mode::CodeLens`, not a supplied-symbol theorem
alone. Its `header_decoding_table` relationship includes both nonempty canonical
and successful empty-tree constructor outcomes; `constructed_header_table`
discharges that representation bridge. Source-dependent `symbol_input_transition`
selects its symbol from the independent alphabet/bit prefix, never the observed
table entry. Both raw fills and minimum-byte accounting compose before shifting.
This step is accepted at its own frozen 400/210 source.
The new native-used `read_length_symbols` loop composes these contracts and
verifies at 419/0, preserving one original alphabet through table meaning
and scratch overwrites. Each ghost semantic step requires the same exact raw
fill/shift and accounting, including cumulative consumption exceeding 64 bits.
Independent model fixtures distinguish completion, partial-prefix suspension
and overrun; an empty-path theorem forces a zero EOB length.
Native/package gates, sixteen focused controls and the complete 221-control
replay pass on the loop's own frozen 419/221 source. All 54 input and 11,934
final case-input identities reconcile; independent proof inputs remain
unchanged in all ten paired controls.
The actual missing-EOB caller and message selector now verify at 427/0;
native/package gates and sixteen focused controls pass on its own newer frozen
source. All 54 input and 864 case-input identities reconcile; independent proofs
remain unchanged in all five paired controls. A coupled code/model/local-contract
EOB defect rejects only through independent empty-alphabet/EOB properties.
The complete 233-control replay also passes; all 54 input and 12,582 final
case-input identities reconcile, with independent proofs unchanged in all
twelve paired controls. This caller is accepted at its own frozen 427/233
source. Independent completed and stopped fixtures pin EOB classification
and first-error precedence.
The native-used alphabet-constructor/decoded-header caller now verifies at
435/0 with 59 production and 66 proof/requirement bindings over 57 inputs.
One intermediate state connects actual wire fields and constructed table
meaning to the subsequent decoder, without a supplied table premise or runtime
alphabet clone. Native/package gates and all seventeen focused controls pass on
the fresh `cbb6` source. All 57 own identities and 969 final case-input hashes
reconcile; independent proofs remain unchanged in all six paired controls.
Explicit raw-fill witnesses and immediate canonical reset/actual byte-result
bridges repair trigger sensitivity and resource contamination without weakening
domains or limits. The wrong-reset pair rejects only in the independent fixture.
Earlier aborted runs are not qualification evidence. The complete 245-control
replay aborted on an older constructor-result mutation's resource contamination.
A local canonical zero-index entry/opcode proof at the real constructor return
now verifies at 434/0 on `ad1a`, with native/package gates and all eighteen
focused controls passing. All 57 own identities and 1,026 final case-input
hashes reconcile; independent proofs remain unchanged in all six paired cases.
Its next complete replay aborted on resource contamination in the constructor
termination mutation. The actual loop's identical ranking is now a named
internal specification with a separately checked arithmetic descent step.
The loop discharges its premises from real symbol advancement.
Fresh `3602` acceptance passes 435/0 and native/package gates pass; all twenty
focused controls pass. All 57 own identities and 1,140 final case-input hashes
reconcile; independent proofs remain unchanged in all six paired cases.
All 246 complete controls pass at
`controls-d3d232e2990749c69e27ad15322639f0`; all 57 own source identities and
14,022 final case-input hashes reconcile. All ten proof inputs remain unchanged
in each of the fourteen paired multi-file cases. **435/246 is accepted at its
own frozen `3602` source**; the complete public/count/profile/cross-call and
whole-library theorems remain open.

The newer count/profile/header producer verifies at 441/0. It executes the
real fourteen-bit reader, the explicit baseline count-profile check and the
accepted alphabet/header caller on the remaining input. Native Table/LenLens/
CodeLens handling consumes its typed count metadata and stage outcomes.
The raw RFC count interpretation is not narrowed by the separately modeled
compatibility policy. An independent bounded 13/14-buffered-bit fixture checks
phase/reset precedence. Native132 and all established native/reference/MSRV/
qualified lint/format/77-file package gates pass. All twenty focused controls
pass at `controls-f1239c1be13d4094b7ae2cd7a7f4f75f`; all 60 own source
identities and 1,200 final case-input hashes reconcile. All eleven independent
proof inputs remain unchanged in each of eight paired controls; the coupled
wrong profile fails only the independent fixed compatibility-boundary proof.
All 258 complete controls pass at
`controls-ce0ec6d3943044eba6ffa5b847b8bae2`; all 60 own source identities
and 15,480 final case-input hashes reconcile. All eleven independent proof
inputs remain unchanged in each of sixteen paired cases. **441/258 is accepted
at its own frozen `c4b2` source**, not as a whole-library theorem.
Native pointer/parser premises and retained alphabet/cache identity across
separate public calls remain unproved.

The newer native-used subtable allocation/root-link producer verifies at 445/0
on frozen `7049`, with 61 production/71 proof bindings over 60 inputs.
Its actual allocator supplies link fields and exact rejection state. A separate
mathematical index theorem bounds every selection by that same region; a fixed
sixteen-cell fixture pins absolute-versus-relative coordinates, wrap and
no-write rejection. This does not yet prove native second-level lookup,
full-buffer containment or general canonical constructor semantics. Native135/
extracted135 and all established reference/MSRV/qualified lint/format/77-file
package gates pass. All 269 names/294 anchors preflight uniquely; all twenty-one
focused controls pass at `controls-480e806e99d940efa4bd6931bfea04f1`. All 60
own identities and 1,260 final case-input hashes reconcile, with all eleven
independent proof inputs unchanged in each of four paired cases. The coupled
offset defect rejects only the independent index-bound and fixed-fixture
proofs. All 269 complete controls pass at
`controls-3692b57a4bb04413bcfd224ae9f285b4`; all 60 own source identities
and 16,140 final case-input hashes reconcile, with all eleven independent proof
inputs unchanged in each of eighteen paired cases. **445/269 is accepted
at its own frozen `7049` source**, not as a general-constructor theorem.

The newer distance-subtable index kernel verifies at 449/0 on frozen `ca8d`,
with 62 production/73 proof bindings over 60 inputs. Both slow distance paths
execute it; literal/length and fast-loop paths are unchanged. Actual peek,
mask/shift and absolute base agree with the independent mathematical index for
all raw words and valid link widths, without assuming available code bits.
The same produced link derives conditional region bounds. Mathematical
suffix bounds precede the machine cast and establish addition safety.
Independent unequal-width/high-word/full-offset properties and native
constructor/index regressions qualify coordinates, not complete stream decoding.
Native136/extracted136 and all established reference/MSRV/qualified lint/format/
77-file package gates pass. All 279 names/308 anchors preflight uniquely;
on the preceding `f44e` source all twenty-three focused controls pass at
`controls-e5e5584d698f4769abdafb6e55a0b345`. All 60 own identities and 1,380
final case-input hashes reconcile, with all eleven independent proof inputs
unchanged in each of four paired cases. The coupled missing-base defect rejects
only through unchanged independent link-bound and fixed-fixture proofs.
The first complete 279-control replay aborted on resource-contaminated omission
of the actual alphabet constructor. Immediate progress/padding/result
checkpoints and a function-local isolated prover now decompose the unchanged
constructor contract without execution/domain/contract/limit changes.
Fresh `ca8d` acceptance passes 449/0 and all native/package gates pass.
The original omission rejects 448/1 at
`controls-af188eabac8047c5849bc1c7095def71`; all 60 own identities and 60
final case-input hashes reconcile. All twenty-nine expanded focused controls
pass at `controls-dc4d27d4b4f443bb8540b93085baab7d`; all 60 own identities
and 1,740 final case-input hashes reconcile, with all eleven independent proof
inputs unchanged in each of four paired cases. All 279 complete controls pass
at `controls-9ba84c4bc72746ec8d0b35333685660a`; all 60 own identities and
16,740 final case-input hashes reconcile, with all eleven independent proof
inputs unchanged in each of twenty paired cases. **449/279 is accepted at its
own frozen `ca8d` source**; native table reads/general callers remain open.

The selected vstd does not specify the standard-library `reverse_bits`
intrinsic. Instead of assuming its behavior, the production caller now uses
a shared five-stage word permutation with an exact bit-position proof.
No instruction-selection or performance-parity claim is made for this
replacement; performance qualification remains separate.

The public CPU dispatch, SIMD implementations and their callers, copy/frame
helper, trailer checks, DEFLATE, complete CRC, gzip, streaming/public wrappers, allocation
and C FFI **are not verified by this package**. In particular a public call
can select SIMD instead of the verified scalar path. The whole-library target
in `..\docs\verification-plan.md` remains open.

## Pinned toolchain and setup

| Component | Pin |
|---|---|
| Official Verus release | `0.2026.11.02.8bf68ee` |
| Verus/vstd source | `8bf68ee741df833ea5d0fe6a2255126fdea87e47` |
| Verifier Rust | `1.99.1-x86_64-pc-windows-msvc` |
| Bundled solver | Z3 4.16.0 |
| Windows release ZIP SHA-256 | `221F471D5925C4B55362CBD20A1BB15333338962902C2283B3F2B4D4C8930456` |

Download the official `verus-0.2026.11.02.8bf68ee-x86-win.zip` asset from
<https://github.com/verus-lang/verus/releases/tag/release/0.2026.11.02.8bf68ee>.
Check its digest and extract it. In PowerShell, with `$bin` set to the absolute
extracted `verus-x86-win` directory:

```powershell
rustup toolchain install 1.99.1 --profile minimal --component rustc-dev,llvm-tools
$env:PATH = "$bin;$env:PATH"
$env:VERUS_Z3_PATH = Join-Path $bin 'z3.exe'
verus --version
& $env:VERUS_Z3_PATH --version
```

These settings are per shell; they do not configure other terminals or replace
the runtime Rust toolchain. The nested toolchain file only applies inside
this proof package. `Cargo.lock` pins the separate proof dependency graph.
The source revision differs from Argon2's example pin because the selected
official Windows release supplies matching binaries, compiler and vstd,
including the needed slice contracts.

## Commands and evidence

From the repository root:

```powershell
cargo +1.99.1 verus verify --manifest-path verus\Cargo.toml --locked
.\verus\verify.ps1
.\verus\check-negative-controls.ps1
```

`verify.ps1` freezes and hashes the complete listed source layout, then calls
the **real Cargo-Verus command** on that snapshot with an unused target
directory, unrestricted `--no-cheating --output-json`, and lifetime/erasure
checks enabled. It requires a positive whole-root summary and all375
expected executable identities plus753 explicit proof/requirement identities,
and retains stdout/stderr plus tool identities
and source/lockfile hashes in `verus\target\acceptance-<unique>\evidence.json`.
The exact sources are retained under `source`; changed live inputs cause
rejection rather than an acceptance claim about different files.
This is a binding check for the listed functions, **not** a cfg-aware
whole-production inventory. It neither weakens contracts nor invents proof
attestations from earlier output.

The negative-control script freezes one baseline, records its source hashes
and copies the same proof root/module layout into
fresh directories and verifies offline. It reuses only the unchanged pinned
dependency build; application artifacts are explicitly cleaned before every
case, so an application proof cache cannot supply a control's result.
It retains complete outputs and exits
for an equivalent arithmetic control, an incorrect executable byte update,
a non-decreasing production-loop measure, and a false independent RFC property.
Additional CRC controls reject an incorrect zero product, non-decreasing
multiplication loop, wrong table polynomial, wrong byte-update shift, and
false initial-checksum theorem.
Decoder controls restore the incorrect synchronization shift direction,
remove its decreasing measure, and return success for oversubscribed counts.
Histogram/classifier controls also reject omitted count increments and false
refusal of otherwise accepted lengths. Sorting controls accept an equivalent
symbol write and reject incorrect bucket offsets, wrong symbols,
nondecreasing iteration, omission of the actual sorting call, and a false
independent stability theorem. Canonical-code controls reject a wrong cursor
increment, omission of the bit-reversal result in the actual caller, and a
false declared-code-width theorem.
Replication controls accept an equivalent entry reconstruction and reject
incorrect entries/prefixes, nondecreasing fills and clobbered unrelated cells.
An additional control rejects a false reversed-prefix-width contract.
Progress controls accept an equivalent symbol increment and reject skipped
symbols, discarded bucket counts, premature termination and a wrong length
at the actual cursor caller.
Entry controls accept an equivalent end marker and reject incorrect RFC
length/distance bases, a reserved length marked valid, a wrong literal,
an invalid end marker, and a false consumed-bit contract.
Lookahead controls accept an equivalent counter increment and reject omitted
populations, missed exact fills and nondecreasing iteration. Allocation
controls accept an equivalent base increment and reject overlapping regions,
omitted lookahead composition, false refusal at an exact limit, acceptance
past the distance limit, and underreported region space.
Constructor controls accept an equivalent clamp and reject a wrong actual
replication prefix, lost actual successor, incorrect invalid-input outcome
and clobbered final table. A separate control rejects a false independent
RFC low-bit-prefix property.
Further controls reject a nondecreasing actual constructor loop, a false gap
between adjacent canonical buckets and omission of symbol zero from interval
coverage; an equivalent partition-word expression still verifies.
Low-bit decoding controls accept an equivalent constructive reversal witness
and reject an omitted witness bit, nondecreasing witness recursion, a shifted
normalized-word meaning, a missing matching last writer and division in place
of root-index remainder.
Header/input controls cover actual fill/field/loop/constructor composition,
input exhaustion, accounting, storage frames and progress. Paired header-order
controls edit both production `ORDER` and the modeled permutation/inverse,
while keeping the literal RFC-order obligation unchanged. The equivalent pair
must verify; the wrong pair must fail that independent obligation. Multiple
edits each bind exactly once, and `mutated_files_sha256` records every final
mutated file, including multiple edits to the same file. A case may name its
expected diagnostic file when that fixed obligation is outside the mutated
files; compiler/resource/unsupported-operation rejection filters still apply.
Raw-count controls cover equivalent arithmetic, incorrect HLIT/HCLEN widths,
HDIST offset, consumed bits and false success on input exhaustion. Independent
range/fixture controls and a paired production/model HCLEN-offset mutation
keep the fixed expected bounds and Boolean fixture unchanged.
Lazy code-length input controls cover exact readiness, exhaustion, advancement,
fresh lookup after append and absence of overreading. Separate controls
challenge the canonical/constructed entry bounds; equivalent returned-entry
arithmetic must still verify.
Compiler/unsupported-feature failures and solver exhaustion are not accepted
as semantic rejections. Accepted source is never mutated. An actual successful
proof run must populate the dependency cache first.

For focused iteration only:

```powershell
cargo +1.99.1 verus focus --manifest-path verus\Cargo.toml --locked --fwd-verus-args-to roots -- --verify-module generic
```

A focused or cached run is not fresh unrestricted acceptance evidence.
Individual mutation cases can be selected with
`.\verus\check-negative-controls.ps1 -Controls @('control-name')`;
this does not replace the complete control suite.
Do not pass `--no-lifetime`, add axioms/external bodies, raise resource limits
as a default repair, or silently remove production modules to get a green run.

Ordinary Rust gates require no verifier:

```powershell
cargo test -p zlib-rs --lib --features __internal-api --locked
cargo test -p libz-rs-sys --locked
cargo +stable fmt --all -- --check
cargo clippy -p zlib-rs --lib --tests --features __internal-api --locked -- -D warnings -A clippy::unnecessary_cast
```

The `__internal-api` feature exposes the internal API as a real consumer
(`libz-rs-sys`) does, avoiding baseline unused-private-API warnings.
The existing Linux/platform matrix remains separate from the new Windows proof
job. The qualified Clippy command permits inherited unnecessary casts; it is
not an unrestricted lint-clean claim. Native fixtures include frozen zlib
1.3.1 outputs and manually RFC-derived headers independently checked against
zlib. Tests do not require Python or runtime downloads.
Independent RFC/model review, supported-target/MSRV,
packaging, fuzzing and performance qualification remain distinct gates.

## Results

See `..\docs\verification-results.md` for the actual local acceptance outcome,
remaining gates, and findings. Review the semantic dependency map in
`..\specs\README.md` before expanding any assurance claim.
